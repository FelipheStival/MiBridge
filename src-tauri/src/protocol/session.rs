//! Connection state machine: version negotiation, session setup, authentication and
//! the initial data requests. Ported from `XiaomiSppSupport.java`,
//! `XiaomiSppProtocolV1/V2.java` and `XiaomiAuthService.java`. It does no I/O: bytes and
//! time go in, `Output`s come out.
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use prost::Message;

use super::activity::{Fetcher, FileId, Step};
use super::collect::{Requested, Wanted};
use super::crypto::{derive_block, hmac_sha256, Keys};
use super::packet::{v1, v2, PacketV1, PacketV2, Parsed};
use super::pb;
use super::upload::{Outcome, Step as UploadStep, Upload, TYPE_WATCHFACE, WATCHFACE_DELETE, WATCHFACE_LIST};

pub const TYPE_AUTH: u32 = 1;
pub const TYPE_SYSTEM: u32 = 2;
pub const TYPE_HEALTH: u32 = 8;
pub const AUTH_NONCE: u32 = 26;
pub const AUTH_STEP3: u32 = 27;
pub const SYSTEM_BATTERY: u32 = 1;
pub const SYSTEM_DEVICE_INFO: u32 = 2;
pub const SYSTEM_STATE_GET: u32 = 78;
pub const HEALTH_FETCH_TODAY: u32 = 1;
pub const HEALTH_FETCH_PAST: u32 = 2;
pub const HEALTH_FETCH_FILE: u32 = 3;
pub const HEALTH_FETCH_ACK: u32 = 5;
pub const HEALTH_REALTIME_START: u32 = 45;
pub const HEALTH_REALTIME_STOP: u32 = 46;

const VERSION_TIMEOUT: Duration = Duration::from_secs(5);
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(15);
const RESEND_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_RESENDS: u32 = 3;
const BATTERY_INTERVAL: Duration = Duration::from_secs(60);
/// How long a connection made to collect data waits for a file.
pub const COLLECT_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a collecting connection that stays open waits for the next file.
pub const STAY_PATIENCE: Duration = Duration::from_secs(180);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    Negotiating,
    Authenticating,
    Authenticated,
}

#[derive(Debug)]
pub enum Output {
    Write(Vec<u8>),
    Phase(Phase),
    Command { sent: bool, command: Box<pb::Command> },
    Log(String),
    /// Only while collecting, and always last. `true`: the wanted data is here and the live
    /// readings were started. `false`: this connection has nothing more to give.
    Collected(bool),
    /// A downloaded activity file.
    File(crate::protocol::activity::FileId, Vec<u8>),
    /// The session cannot continue; the caller must close the link.
    Fatal(String),
    /// How a watch face upload is going.
    Upload(UploadEvent),
    /// The watch faces installed on the watch (the answer to `list_faces`).
    Faces(Vec<FaceInfo>),
}

#[derive(Debug, PartialEq, Clone)]
pub struct FaceInfo {
    pub id: String,
    pub name: String,
    pub active: bool,
    /// Faces that came with the watch cannot be deleted.
    pub can_delete: bool,
}

#[derive(Debug, PartialEq)]
pub enum UploadEvent {
    /// 0 to 100.
    Progress(u8),
    /// The upload ended; the face's id and name go along.
    Finished { outcome: Outcome, id: String, name: String },
}

pub struct Session {
    secret: [u8; 16],
    phone_nonce: [u8; 16],
    region: String,
    phase: Phase,
    v2: bool,
    awaiting_version: bool,
    keys: Option<Keys>,
    buffer: Vec<u8>,
    out: Vec<Output>,
    frame_serial: u8,
    encryption_counter: u16,
    sequence: u8,
    unacked: VecDeque<(u8, Vec<u8>)>,
    resend_at: Option<Instant>,
    resends: u32,
    deadline: Option<Instant>,
    next_battery: Option<Instant>,
    activity: Fetcher,
    /// Looking for sleep and SpO2, in the background of the live readings.
    collecting: bool,
    /// The data the search may still ask for.
    allowed: Wanted,
    collect_deadline: Option<Instant>,
    /// Keep the connection open after a file, waiting this long for the next one, while data
    /// is still missing. `None`: the connection ends and the caller decides what comes next.
    stay: Option<Duration>,
    /// The live readings were asked for.
    live: bool,
    /// The first file asked for, and whether any file arrived.
    attempt: (Requested, bool),
    /// A watch face being sent.
    upload: Option<Upload>,
    dead: bool,
}

impl Session {
    pub fn new(secret: [u8; 16], phone_nonce: [u8; 16], region: String) -> Self {
        Session {
            secret,
            phone_nonce,
            region,
            phase: Phase::Negotiating,
            v2: false,
            awaiting_version: false,
            keys: None,
            buffer: Vec::new(),
            out: Vec::new(),
            frame_serial: 0,
            encryption_counter: 0,
            sequence: 0,
            unacked: VecDeque::new(),
            resend_at: None,
            resends: 0,
            deadline: None,
            next_battery: None,
            activity: Fetcher::default(),
            collecting: false,
            allowed: Wanted::default(),
            collect_deadline: None,
            stay: None,
            live: false,
            attempt: (Requested::Nothing, false),
            upload: None,
            dead: false,
        }
    }

    pub fn is_authenticated(&self) -> bool {
        self.phase == Phase::Authenticated
    }

    pub fn is_uploading(&self) -> bool {
        self.upload.is_some()
    }

    /// Starts sending a watch face (`.bin`) to the watch.
    pub fn install_face(&mut self, bytes: Vec<u8>, now: Instant) -> Result<Vec<Output>, String> {
        if !self.is_authenticated() || self.dead {
            return Err("O relógio ainda não está conectado e autenticado.".into());
        }
        if self.upload.is_some() {
            return Err("Já há um mostrador sendo enviado.".into());
        }
        let mut upload = Upload::new(bytes)?;
        let steps = upload.start(now);
        self.upload = Some(upload);
        self.on_upload_steps(steps, now);
        Ok(self.drain())
    }

    /// Gives up the upload in progress, if any, saying why.
    pub fn abort_upload(&mut self, reason: &str, now: Instant) -> Vec<Output> {
        if let Some(upload) = self.upload.as_mut() {
            let steps = upload.abort(reason);
            self.on_upload_steps(steps, now);
        }
        self.drain()
    }

    /// Asks the watch which faces it has; the answer comes as `Output::Faces`.
    pub fn list_faces(&mut self, now: Instant) -> Result<Vec<Output>, String> {
        if !self.is_authenticated() || self.dead {
            return Err("O relógio ainda não está conectado e autenticado.".into());
        }
        self.request(TYPE_WATCHFACE, WATCHFACE_LIST, now);
        Ok(self.drain())
    }

    /// Deletes a face from the watch; the list is asked again when the watch answers.
    pub fn delete_face(&mut self, id: &str, now: Instant) -> Result<Vec<Output>, String> {
        if !self.is_authenticated() || self.dead {
            return Err("O relógio ainda não está conectado e autenticado.".into());
        }
        if self.upload.is_some() {
            return Err("Espere o envio do mostrador terminar.".into());
        }
        if id.is_empty() || id.len() > 40 {
            return Err("Identificador de mostrador inválido.".into());
        }
        let command = pb::Command {
            r#type: TYPE_WATCHFACE,
            subtype: Some(WATCHFACE_DELETE),
            watchface: Some(pb::Watchface { watchface_id: Some(id.to_string()), ..Default::default() }),
            ..Default::default()
        };
        self.send(command, now);
        Ok(self.drain())
    }

    /// Activity files this Mac already has: the missing ones are downloaded first.
    pub fn set_saved_files(&mut self, saved: Vec<[u8; 7]>) {
        self.activity.set_saved(saved);
    }

    /// Night files this Mac has but the watch had not finished: the last night is not one of them.
    pub fn set_unfinished_files(&mut self, unfinished: Vec<[u8; 7]>) {
        self.activity.set_unfinished(unfinished);
    }

    /// Activity files from before this Unix time are not downloaded.
    pub fn set_oldest_file(&mut self, oldest: u32) {
        self.activity.set_oldest(oldest);
    }

    /// Makes this connection one that looks for the last night and an SpO2 measurement.
    /// Call before the authentication.
    pub fn set_collecting(&mut self, need_spo2: bool, allowed: Wanted) {
        self.collecting = true;
        self.allowed = allowed;
        self.activity.set_need_spo2(need_spo2);
        self.activity.search(allowed);
    }

    /// While collecting, keeps the connection open after a file, waiting `patience` for the next.
    pub fn set_stay_after_file(&mut self, patience: Option<Duration>) {
        self.stay = patience;
    }

    /// Tells the watch that a file was saved (command 8/5). The watch then deletes it, and the
    /// official app no longer receives it: call it only once the file is on disk.
    pub fn acknowledge_file(&mut self, id: FileId, now: Instant) -> Vec<Output> {
        let health = pb::Health { activity_sync_ack_file_ids: Some(id.0.to_vec()), ..Default::default() };
        self.send_health(HEALTH_FETCH_ACK, Some(health), now);
        self.drain()
    }

    /// The wanted data the watch has and this Mac does not.
    pub fn missing(&self) -> Wanted {
        self.activity.missing()
    }

    /// Whether there is missing data that may still be asked for.
    pub fn still_searching(&self, allowed: Wanted) -> bool {
        let missing = self.missing();
        (missing.night && allowed.night) || (missing.spo2 && allowed.spo2)
    }

    pub fn attempt(&self) -> (Requested, bool) {
        self.attempt
    }

    /// Gives up the collection and starts the live readings.
    pub fn stop_collecting(&mut self, now: Instant) -> Vec<Output> {
        if std::mem::take(&mut self.collecting) {
            self.collect_deadline = None;
        } else if self.live {
            return vec![];
        }
        self.start_live(now);
        self.drain()
    }

    fn start_live(&mut self, now: Instant) {
        if !std::mem::replace(&mut self.live, true) {
            self.request(TYPE_HEALTH, HEALTH_REALTIME_START, now);
        }
    }

    fn finish_collecting(&mut self, found: bool, now: Instant) {
        self.collecting = false;
        self.collect_deadline = None;
        if found {
            self.start_live(now);
        }
        self.out.push(Output::Collected(found));
    }

    /// Call once the RFCOMM channel is open: asks for the protocol version.
    pub fn start(&mut self, now: Instant) -> Vec<Output> {
        self.awaiting_version = true;
        self.deadline = Some(now + VERSION_TIMEOUT);
        self.out.push(Output::Phase(Phase::Negotiating));
        let request = PacketV1 {
            channel: v1::CHANNEL_VERSION,
            flags: v1::FLAG | v1::NEEDS_RESPONSE,
            opcode: v1::OPCODE_READ,
            serial: 0,
            data_type: v1::DATA_PLAIN,
            payload: vec![],
        };
        self.out.push(Output::Write(request.encode()));
        self.drain()
    }

    pub fn receive(&mut self, bytes: &[u8], now: Instant) -> Vec<Output> {
        self.buffer.extend_from_slice(bytes);
        // the protocol version can change between two packets of the same buffer
        while !self.dead && !self.buffer.is_empty() {
            let used = if self.v2 {
                match PacketV2::parse(&self.buffer) {
                    Parsed::Incomplete => break,
                    Parsed::Skip(n) => self.skipped(n),
                    Parsed::Packet(packet, n) => {
                        self.buffer.drain(..n);
                        self.on_v2(packet, now);
                        0
                    }
                }
            } else {
                match PacketV1::parse(&self.buffer) {
                    Parsed::Incomplete => break,
                    Parsed::Skip(n) => self.skipped(n),
                    Parsed::Packet(packet, n) => {
                        self.buffer.drain(..n);
                        self.on_v1(packet, now);
                        0
                    }
                }
            };
            self.buffer.drain(..used);
        }
        self.drain()
    }

    pub fn tick(&mut self, now: Instant) -> Vec<Output> {
        if self.upload.is_some() {
            let steps = self.upload.as_mut().map(|u| u.poll(now)).unwrap_or_default();
            self.on_upload_steps(steps, now);
        }
        if self.dead {
            return vec![];
        }
        if self.deadline.is_some_and(|d| now >= d) {
            if self.awaiting_version {
                self.log("O relógio não respondeu a versão; seguindo com o protocolo V1.");
                self.on_version(&[], now);
            } else {
                let step = match self.phase {
                    Phase::Negotiating => "a abertura da sessão",
                    _ => "a autenticação",
                };
                self.fail(format!("O relógio não respondeu durante {step}. Confira se o Bluetooth do celular está desligado e se a chave é a atual."));
            }
        }
        if self.resend_at.is_some_and(|d| now >= d) {
            self.resends += 1;
            if self.resends >= MAX_RESENDS {
                self.fail("O relógio parou de confirmar os pacotes.".into());
            } else {
                self.resend(now);
            }
        }
        if !self.dead && self.next_battery.is_some_and(|d| now >= d) {
            self.next_battery = Some(now + BATTERY_INTERVAL);
            self.request(TYPE_SYSTEM, SYSTEM_BATTERY, now);
        }
        if !self.dead {
            let steps = self.activity.tick(now);
            self.on_activity(steps, now);
        }
        if !self.dead && !self.activity.receiving() && self.collect_deadline.is_some_and(|d| now >= d) {
            self.finish_collecting(false, now);
        }
        self.drain()
    }

    /// Stops the realtime stream before disconnecting.
    pub fn stop(&mut self, now: Instant) -> Vec<Output> {
        if self.is_authenticated() && !self.dead {
            self.request(TYPE_HEALTH, HEALTH_REALTIME_STOP, now);
        }
        self.drain()
    }

    fn drain(&mut self) -> Vec<Output> {
        std::mem::take(&mut self.out)
    }

    fn log(&mut self, text: impl Into<String>) {
        self.out.push(Output::Log(text.into()));
    }

    fn fail(&mut self, message: String) {
        if let Some(upload) = self.upload.as_mut() {
            let steps = upload.abort(&message);
            self.on_upload_steps(steps, Instant::now());
        }
        self.dead = true;
        self.out.push(Output::Fatal(message));
    }

    fn skipped(&mut self, n: usize) -> usize {
        self.log(format!("Descartando {n} byte(s) que não formam um pacote válido."));
        n
    }

    fn on_v1(&mut self, packet: PacketV1, now: Instant) {
        match packet.channel {
            v1::CHANNEL_VERSION if self.awaiting_version => self.on_version(&packet.payload, now),
            v1::CHANNEL_PROTO_RX | v1::CHANNEL_PROTO_TX => {
                let payload = match (&self.keys, packet.data_type) {
                    (Some(keys), v1::DATA_ENCRYPTED) => match keys.decrypt_ccm(&packet.payload) {
                        Some(plain) => plain,
                        None => return self.log("Falha ao descriptografar um pacote (MAC inválido)."),
                    },
                    _ => packet.payload,
                };
                self.on_command_bytes(&payload, now);
            }
            v1::CHANNEL_ACTIVITY => {
                let payload = match (&self.keys, packet.data_type) {
                    (Some(keys), v1::DATA_ENCRYPTED) => keys.decrypt_ccm(&packet.payload),
                    _ => Some(packet.payload),
                };
                let Some(payload) = payload else { return self.log("Falha ao descriptografar dados de atividade.") };
                let steps = self.activity.chunk(&payload, now);
                self.on_activity(steps, now);
            }
            other => self.log(format!("Pacote V1 ignorado no canal {other}.")),
        }
    }

    fn on_version(&mut self, version: &[u8], now: Instant) {
        self.awaiting_version = false;
        if !version.is_empty() {
            self.log(format!("Versão do protocolo SPP: {}", hex(version)));
        }
        // same test as the Java code
        if version.first().is_some_and(|&v| v >= 2) {
            self.v2 = true;
            self.deadline = Some(now + HANDSHAKE_TIMEOUT);
            self.log("Usando o protocolo V2; abrindo sessão.");
            let config = PacketV2 { kind: v2::SESSION_CONFIG, seq: 0, payload: v2::SESSION_START.to_vec() };
            self.out.push(Output::Write(config.encode()));
        } else {
            self.log("Usando o protocolo V1.");
            self.start_auth(now);
        }
    }

    fn on_v2(&mut self, packet: PacketV2, now: Instant) {
        match packet.kind {
            v2::SESSION_CONFIG if self.phase == Phase::Negotiating => self.start_auth(now),
            v2::DATA => {
                let ack = PacketV2 { kind: v2::ACK, seq: packet.seq, payload: vec![] };
                let [channel, opcode, body @ ..] = packet.payload.as_slice() else {
                    return self.log("Pacote de dados V2 curto demais.");
                };
                self.out.push(Output::Write(ack.encode()));
                let channel = channel & 0x0f;
                if channel != v2::CHANNEL_PROTOBUF && channel != v2::CHANNEL_ACTIVITY {
                    return self.log(format!("Dados no canal {channel} ({} bytes) ignorados.", body.len()));
                }
                let payload = match (*opcode, &self.keys) {
                    (v2::OPCODE_ENCRYPTED, Some(keys)) => keys.decrypt_ctr(body),
                    (v2::OPCODE_ENCRYPTED, None) => return self.log("Pacote criptografado antes da autenticação."),
                    _ => body.to_vec(),
                };
                if channel == v2::CHANNEL_ACTIVITY {
                    let steps = self.activity.chunk(&payload, now);
                    self.on_activity(steps, now);
                } else {
                    self.on_command_bytes(&payload, now);
                }
            }
            v2::ACK => {
                self.on_ack(packet.seq, now);
            }
            v2::NACK => {
                self.on_ack(packet.seq.wrapping_sub(1), now);
                if self.unacked.front().is_some_and(|(seq, _)| *seq == packet.seq) {
                    self.resend(now);
                }
            }
            other => self.log(format!("Pacote V2 ignorado (tipo {other}).")),
        }
    }

    /// Acks are cumulative.
    fn on_ack(&mut self, sequence: u8, now: Instant) {
        if let Some(position) = self.unacked.iter().position(|(seq, _)| *seq == sequence) {
            self.unacked.drain(..=position);
            self.resends = 0;
            self.resend_at = (!self.unacked.is_empty()).then(|| now + RESEND_TIMEOUT);
        }
    }

    fn resend(&mut self, now: Instant) {
        for (_, frame) in &self.unacked {
            self.out.push(Output::Write(frame.clone()));
        }
        self.resend_at = (!self.unacked.is_empty()).then(|| now + RESEND_TIMEOUT);
    }

    fn start_auth(&mut self, now: Instant) {
        self.phase = Phase::Authenticating;
        self.deadline = Some(now + HANDSHAKE_TIMEOUT);
        self.out.push(Output::Phase(Phase::Authenticating));
        let command = pb::Command {
            r#type: TYPE_AUTH,
            subtype: Some(AUTH_NONCE),
            auth: Some(pb::Account {
                app_verify: Some(pb::auth::AppVerify { nonce: self.phone_nonce.to_vec(), ..Default::default() }),
                ..Default::default()
            }),
            ..Default::default()
        };
        self.send(command, now);
    }

    fn request(&mut self, kind: u32, subtype: u32, now: Instant) {
        self.send(pb::Command { r#type: kind, subtype: Some(subtype), ..Default::default() }, now);
    }

    fn send(&mut self, command: pb::Command, now: Instant) {
        let bytes = command.encode_to_vec();
        let is_auth = command.r#type == TYPE_AUTH;
        self.out.push(Output::Command { sent: true, command: Box::new(command) });
        if self.v2 {
            let opcode = if is_auth { v2::OPCODE_PLAINTEXT } else { v2::OPCODE_ENCRYPTED };
            let body = match &self.keys {
                Some(keys) if !is_auth => keys.encrypt_ctr(&bytes),
                _ => bytes,
            };
            let mut payload = vec![v2::CHANNEL_PROTOBUF, opcode];
            payload.extend(body);
            self.send_frame(payload, now);
        } else {
            let (data_type, payload) = match &self.keys {
                Some(keys) if !is_auth => {
                    self.encryption_counter = self.encryption_counter.wrapping_add(1);
                    let counter = self.encryption_counter;
                    let mut payload = counter.to_le_bytes().to_vec();
                    payload.extend(keys.encrypt_ccm(counter.into(), &bytes));
                    (v1::DATA_ENCRYPTED, payload)
                }
                _ => (v1::DATA_AUTH, bytes),
            };
            let packet = PacketV1 {
                channel: v1::CHANNEL_PROTO_TX,
                flags: v1::FLAG,
                opcode: v1::OPCODE_SEND,
                serial: self.frame_serial,
                data_type,
                payload,
            };
            self.frame_serial = self.frame_serial.wrapping_add(1);
            self.out.push(Output::Write(packet.encode()));
        }
    }

    /// Bulk data for the watch (a part of a watch face).
    fn send_data(&mut self, chunk: Vec<u8>, now: Instant) {
        if self.v2 {
            // not encrypted on this channel
            let mut payload = vec![v2::CHANNEL_DATA, v2::OPCODE_PLAINTEXT];
            payload.extend(chunk);
            self.send_frame(payload, now);
        } else if let Some(keys) = &self.keys {
            // encrypted with counter 0 and no counter prefix, unlike the commands
            let packet = PacketV1 {
                channel: v1::CHANNEL_MASS,
                flags: v1::FLAG,
                opcode: v1::OPCODE_SEND,
                serial: self.frame_serial,
                data_type: v1::DATA_ENCRYPTED,
                payload: keys.encrypt_ccm(0, &chunk),
            };
            self.frame_serial = self.frame_serial.wrapping_add(1);
            self.out.push(Output::Write(packet.encode()));
        }
    }

    fn on_upload_steps(&mut self, steps: Vec<UploadStep>, now: Instant) {
        for step in steps {
            match step {
                UploadStep::Command(command) => self.send(*command, now),
                UploadStep::Data(chunk) => self.send_data(chunk, now),
                UploadStep::Progress(percent) => self.out.push(Output::Upload(UploadEvent::Progress(percent))),
                UploadStep::Log(text) => self.log(text),
                UploadStep::Finished(outcome) => {
                    let Some(upload) = self.upload.take() else { continue };
                    let face = upload.face().clone();
                    if outcome == Outcome::Installed {
                        // the face is on the watch: make it the one on the screen
                        let command = upload.activate_command();
                        self.send(command, now);
                    }
                    self.out.push(Output::Upload(UploadEvent::Finished { outcome, id: face.id, name: face.name }));
                }
            }
        }
    }

    fn send_frame(&mut self, payload: Vec<u8>, now: Instant) {
        let sequence = self.sequence;
        self.sequence = self.sequence.wrapping_add(1);
        let frame = PacketV2 { kind: v2::DATA, seq: sequence, payload }.encode();
        self.unacked.push_back((sequence, frame.clone()));
        self.resend_at.get_or_insert(now + RESEND_TIMEOUT);
        self.out.push(Output::Write(frame));
    }

    fn on_command_bytes(&mut self, bytes: &[u8], now: Instant) {
        let command = match pb::Command::decode(bytes) {
            Ok(command) => command,
            Err(error) => return self.log(format!("Comando protobuf ilegível ({error}): {}", hex(bytes))),
        };
        self.out.push(Output::Command { sent: false, command: Box::new(command.clone()) });
        if command.r#type == TYPE_HEALTH && self.is_authenticated() {
            return self.on_health(command, now);
        }
        if self.is_authenticated() && command.r#type == TYPE_WATCHFACE {
            match command.subtype {
                Some(WATCHFACE_LIST) => {
                    let list = command.watchface.and_then(|w| w.watchface_list).map(|l| l.watchface).unwrap_or_default();
                    let faces = list
                        .into_iter()
                        .map(|f| FaceInfo {
                            id: f.id.unwrap_or_default(),
                            name: f.name.unwrap_or_default(),
                            active: f.active.unwrap_or(false),
                            can_delete: f.can_delete.unwrap_or(false),
                        })
                        .collect();
                    return self.out.push(Output::Faces(faces));
                }
                Some(WATCHFACE_DELETE) => return self.request(TYPE_WATCHFACE, WATCHFACE_LIST, now),
                _ => {}
            }
        }
        if self.is_authenticated() && Upload::wants(&command) {
            if let Some(upload) = self.upload.as_mut() {
                let steps = upload.on_command(&command, now);
                return self.on_upload_steps(steps, now);
            }
        }
        if command.r#type != TYPE_AUTH || self.phase != Phase::Authenticating {
            return;
        }
        match command.subtype {
            Some(AUTH_NONCE) => self.on_watch_nonce(command, now),
            Some(AUTH_STEP3) if self.keys.is_some() => {
                self.phase = Phase::Authenticated;
                self.deadline = None;
                self.next_battery = Some(now + BATTERY_INTERVAL);
                self.out.push(Output::Phase(Phase::Authenticated));
                self.request(TYPE_SYSTEM, SYSTEM_DEVICE_INFO, now);
                self.request(TYPE_SYSTEM, SYSTEM_STATE_GET, now);
                self.request(TYPE_SYSTEM, SYSTEM_BATTERY, now);
                // the live readings do not wait for the search: it can take minutes
                self.start_live(now);
                if self.collecting {
                    self.collect_deadline = Some(now + COLLECT_TIMEOUT);
                }
                self.request_today(now);
            }
            _ => {}
        }
    }

    /// Lists today's activity files; the answer leads to the older ones.
    fn request_today(&mut self, now: Instant) {
        let health = pb::Health {
            activity_sync_request_today: Some(pb::ActivitySyncRequestToday { unknown1: Some(0) }),
            ..Default::default()
        };
        self.send_health(HEALTH_FETCH_TODAY, Some(health), now);
    }

    fn send_health(&mut self, subtype: u32, health: Option<pb::Health>, now: Instant) {
        self.send(pb::Command { r#type: TYPE_HEALTH, subtype: Some(subtype), health, ..Default::default() }, now);
    }

    fn on_health(&mut self, command: pb::Command, now: Instant) {
        let Some(subtype @ (HEALTH_FETCH_TODAY | HEALTH_FETCH_PAST)) = command.subtype else { return };
        let ids = command.health.and_then(|h| h.activity_request_file_ids).unwrap_or_default();
        self.log(format!("O relógio listou {} arquivo(s) de atividade ({}).", ids.len() / 7, if subtype == HEALTH_FETCH_TODAY { "hoje" } else { "anteriores" }));
        self.activity.add_ids(&ids);
        if subtype == HEALTH_FETCH_TODAY {
            self.send_health(HEALTH_FETCH_PAST, None, now);
        } else {
            let steps = self.activity.start(now);
            self.on_activity(steps, now);
            if self.collecting && !self.still_searching(self.allowed) {
                self.finish_collecting(true, now);
            }
        }
    }

    fn on_activity(&mut self, steps: Vec<Step>, now: Instant) {
        let received = steps.iter().any(|step| matches!(step, Step::File(..)));
        for step in steps {
            match step {
                Step::Request(id) => {
                    if self.attempt.0 == Requested::Nothing {
                        self.attempt.0 = self.activity.purpose(id);
                    }
                    let health = pb::Health { activity_request_file_ids: Some(id.0.to_vec()), ..Default::default() };
                    self.send_health(HEALTH_FETCH_FILE, Some(health), now);
                }
                Step::File(id, data) => self.out.push(Output::File(id, data)),
                Step::Problem(text) => self.log(text),
                Step::Done { received, failed } => self.log(format!("Histórico baixado: {received} arquivo(s), {failed} falha(s).")),
            }
        }
        if received {
            self.attempt.1 = true;
            if self.collecting {
                let done = !self.still_searching(self.allowed);
                match self.stay {
                    // more is wanted: the next file is already being asked for, and the
                    // connection waits for it instead of ending
                    Some(patience) if !done => {
                        self.collect_deadline = Some(now + patience);
                        self.log(format!("Esperando o próximo arquivo na mesma conexão (até {} s).", patience.as_secs()));
                    }
                    _ => self.finish_collecting(done, now),
                }
            }
        }
    }

    fn on_watch_nonce(&mut self, command: pb::Command, now: Instant) {
        if self.keys.is_some() {
            return;
        }
        let Some(verify) = command.auth.and_then(|a| a.device_verify) else {
            return self.fail(format!("O relógio recusou o início da autenticação (status {:?}).", command.status));
        };
        let keys = Keys::from_block(&derive_block(&self.secret, &self.phone_nonce, &verify.nonce));
        if hmac_sha256(&keys.decryption_key, &[&verify.nonce, &self.phone_nonce])[..] != verify.hmac[..] {
            return self.fail("Chave inválida: ela não confere com este relógio. Teste outra chave.".into());
        }
        let info = pb::CompanionDevice {
            unknown1: 0,
            phone_api_level: 34.0,
            phone_name: "Mac".into(),
            unknown3: 224,
            region: self.region.clone(),
        };
        let confirm = pb::auth::AppConfirm {
            encrypted_nonces: hmac_sha256(&keys.encryption_key, &[&self.phone_nonce, &verify.nonce]).to_vec(),
            encrypted_device_info: keys.encrypt_ccm(0, &info.encode_to_vec()),
        };
        self.keys = Some(keys);
        self.deadline = Some(now + HANDSHAKE_TIMEOUT);
        let reply = pb::Command {
            r#type: TYPE_AUTH,
            subtype: Some(AUTH_STEP3),
            auth: Some(pb::Account { app_confirm: Some(confirm), ..Default::default() }),
            ..Default::default()
        };
        self.send(reply, now);
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::testing::*;

    fn writes(out: &[Output]) -> Vec<Vec<u8>> {
        out.iter().filter_map(|o| match o { Output::Write(b) => Some(b.clone()), _ => None }).collect()
    }
    fn fatal(out: &[Output]) -> Option<&str> {
        out.iter().find_map(|o| match o { Output::Fatal(m) => Some(m.as_str()), _ => None })
    }
    fn v1_from_watch(command: &pb::Command) -> Vec<u8> {
        PacketV1 { channel: 1, flags: 0, opcode: 2, serial: 0, data_type: 2, payload: command.encode_to_vec() }.encode()
    }
    /// Brings a V2 session up to the point where the watch must send its nonce.
    fn v2_awaiting_nonce(now: Instant) -> Session {
        let mut session = Session::new(SECRET, PHONE, "PT".into());
        session.start(now);
        let out = session.receive(&version_reply(3), now);
        assert_eq!(v2_sent(&writes(&out)[0]).kind, v2::SESSION_CONFIG);
        let config = PacketV2 { kind: v2::SESSION_CONFIG, seq: 0, payload: vec![2] }.encode();
        let nonce = v2_sent(&writes(&session.receive(&config, now))[0]);
        assert_eq!((nonce.seq, &nonce.payload[..2]), (0, &[1, 1][..]));
        session
    }

    #[test]
    fn v2_full_handshake_then_encrypted_requests() {
        let now = Instant::now();
        let mut session = v2_awaiting_nonce(now);

        let out = session.receive(&v2_from_watch(0, 1, nonce_reply().encode_to_vec()), now);
        let sent = writes(&out);
        assert_eq!(v2_sent(&sent[0]).kind, v2::ACK);
        let step3 = pb::Command::decode(&v2_sent(&sent[1]).payload[2..]).unwrap();
        let confirm = step3.auth.unwrap().app_confirm.unwrap();
        assert_eq!(confirm.encrypted_nonces, hmac_sha256(&keys().encryption_key, &[&PHONE, &WATCH]));
        assert!(!session.is_authenticated());

        let out = session.receive(&v2_from_watch(1, 1, auth_ok().encode_to_vec()), now);
        assert!(session.is_authenticated());
        let requests: Vec<_> = writes(&out)[1..]
            .iter()
            .map(|f| {
                let p = v2_sent(f);
                assert_eq!(p.payload[1], v2::OPCODE_ENCRYPTED);
                // CTR is symmetric: applying the app's encryption again recovers the command
                let c = pb::Command::decode(&keys().encrypt_ctr(&p.payload[2..])[..]).unwrap();
                (p.seq, c.r#type, c.subtype.unwrap())
            })
            .collect();
        assert_eq!(requests, [(2, 2, 2), (3, 2, 78), (4, 2, 1), (5, 8, 45), (6, 8, 1)]);

        // an encrypted answer from the watch is decoded
        let battery = pb::Command {
            r#type: 2,
            subtype: Some(1),
            system: Some(pb::System { power: Some(pb::Power { battery: Some(pb::Battery { level: Some(81), ..Default::default() }) }), ..Default::default() }),
            ..Default::default()
        };
        let encrypted = ctr_from_watch(&battery.encode_to_vec());
        let out = session.receive(&v2_from_watch(2, 2, encrypted), now);
        assert!(out.iter().any(|o| matches!(o, Output::Command { sent: false, command } if **command == battery)));
    }

    #[test]
    fn v1_handshake_encrypts_with_increasing_counter() {
        let now = Instant::now();
        let mut session = Session::new(SECRET, PHONE, "PT".into());
        session.start(now);
        session.receive(&version_reply(1), now);
        session.receive(&v1_from_watch(&nonce_reply()), now);
        let out = session.receive(&v1_from_watch(&auth_ok()), now);
        assert!(session.is_authenticated());
        let counters: Vec<_> = writes(&out)
            .iter()
            .map(|f| {
                let Parsed::Packet(p, _) = PacketV1::parse(f) else { panic!() };
                assert_eq!(p.data_type, v1::DATA_ENCRYPTED);
                u16::from_le_bytes([p.payload[0], p.payload[1]])
            })
            .collect();
        assert_eq!(counters, [1, 2, 3, 4, 5]);
    }

    /// Today's list, then the past one, then each file. The session never acknowledges by
    /// itself: whoever saves the file does (`acknowledge_file`).
    #[test]
    fn the_session_does_not_acknowledge_files_by_itself() {
        let now = Instant::now();
        let mut session = Session::new(SECRET, PHONE, "PT".into());
        session.start(now);
        session.receive(&version_reply(2), now);
        session.receive(&PacketV2 { kind: v2::SESSION_CONFIG, seq: 0, payload: vec![2] }.encode(), now);
        session.receive(&v2_from_watch(0, 1, nonce_reply().encode_to_vec()), now);
        session.receive(&v2_from_watch(1, 1, auth_ok().encode_to_vec()), now);

        let sent = |out: &[Output]| -> Vec<pb::Command> {
            out.iter()
                .filter_map(|o| match o { Output::Command { sent: true, command } => Some((**command).clone()), _ => None })
                .collect()
        };
        let list = |subtype: u32, ids: Vec<u8>| pb::Command {
            r#type: 8,
            subtype: Some(subtype),
            health: Some(pb::Health { activity_request_file_ids: Some(ids), ..Default::default() }),
            ..Default::default()
        };
        let id = [0x00, 0x40, 0x0c, 0x6b, 0xf4, 5, 1];
        let out = session.receive(&v2_from_watch(2, 2, ctr_from_watch(&list(1, id.to_vec()).encode_to_vec())), now);
        assert_eq!(sent(&out).iter().map(|c| c.subtype.unwrap()).collect::<Vec<_>>(), [2]);
        let out = session.receive(&v2_from_watch(3, 2, ctr_from_watch(&list(2, vec![]).encode_to_vec())), now);
        let request = &sent(&out)[0];
        assert_eq!(request.subtype, Some(3));
        assert_eq!(request.health.as_ref().unwrap().activity_request_file_ids.as_deref(), Some(&id[..]));

        let mut data = id.to_vec();
        data.extend([0, 42]);
        data.extend(crate::protocol::activity::crc32(&data).to_le_bytes());
        let mut block = vec![1, 0, 1, 0];
        block.extend(&data);
        let mut payload = vec![5, 2];
        payload.extend(ctr_from_watch(&block));
        let out = session.receive(&PacketV2 { kind: v2::DATA, seq: 4, payload }.encode(), now);
        assert!(out.iter().any(|o| matches!(o, Output::File(_, bytes) if *bytes == data)));
        assert!(sent(&out).is_empty());
    }

    const NIGHT: [u8; 7] = [0x00, 0x40, 0x0c, 0x6b, 0xf4, 2, 0b0_01000_00];

    /// A session looking for sleep and SpO2, past the handshake.
    fn collecting(need_spo2: bool, now: Instant) -> (Session, Vec<Output>) {
        let mut session = Session::new(SECRET, PHONE, "PT".into());
        session.set_collecting(need_spo2, Wanted { night: true, spo2: true });
        session.start(now);
        session.receive(&version_reply(2), now);
        session.receive(&PacketV2 { kind: v2::SESSION_CONFIG, seq: 0, payload: vec![2] }.encode(), now);
        session.receive(&v2_from_watch(0, 1, nonce_reply().encode_to_vec()), now);
        let out = session.receive(&v2_from_watch(1, 1, auth_ok().encode_to_vec()), now);
        (session, out)
    }

    /// Subtypes of the health commands the app sent.
    fn health_sent(out: &[Output]) -> Vec<u32> {
        out.iter()
            .filter_map(|o| match o { Output::Command { sent: true, command } if command.r#type == TYPE_HEALTH => command.subtype, _ => None })
            .collect()
    }

    /// The watch answers a file list request (1 today, 2 past).
    fn file_list(session: &mut Session, seq: u8, subtype: u32, ids: &[u8], now: Instant) -> Vec<Output> {
        let list = pb::Command {
            r#type: TYPE_HEALTH,
            subtype: Some(subtype),
            health: Some(pb::Health { activity_request_file_ids: Some(ids.to_vec()), ..Default::default() }),
            ..Default::default()
        };
        let out = session.receive(&v2_from_watch(seq, 2, ctr_from_watch(&list.encode_to_vec())), now);
        // the watch confirms what was sent, so nothing is resent during long waits
        let last = session.sequence.wrapping_sub(1);
        session.receive(&PacketV2 { kind: v2::ACK, seq: last, payload: vec![] }.encode(), now);
        out
    }

    fn send_file(session: &mut Session, id: [u8; 7], now: Instant) -> Vec<Output> {
        let mut data = id.to_vec();
        data.extend([0, 42]);
        data.extend(crate::protocol::activity::crc32(&data).to_le_bytes());
        let mut block = vec![1, 0, 1, 0];
        block.extend(&data);
        let mut payload = vec![5, 2];
        payload.extend(ctr_from_watch(&block));
        session.receive(&PacketV2 { kind: v2::DATA, seq: 4, payload }.encode(), now)
    }

    fn collected(out: &[Output]) -> Vec<bool> {
        out.iter().filter_map(|o| match o { Output::Collected(done) => Some(*done), _ => None }).collect()
    }

    #[test]
    fn while_collecting_the_live_readings_run_and_one_file_ends_the_connection() {
        let now = Instant::now();
        let (mut session, out) = collecting(true, now);
        // the live readings start with the session: the search does not wait for them
        assert_eq!(health_sent(&out), [HEALTH_REALTIME_START, HEALTH_FETCH_TODAY]);
        let spot = [0x00, 0x40, 0x0c, 0x6b, 0xf4, 1, 0b0_00110_00];
        file_list(&mut session, 2, HEALTH_FETCH_TODAY, &[NIGHT, spot].concat(), now);
        file_list(&mut session, 3, HEALTH_FETCH_PAST, &[], now);
        let out = send_file(&mut session, NIGHT, now);
        // still no SpO2: the caller should disconnect, and the live readings are not asked twice
        assert_eq!(collected(&out), [false]);
        assert!(!health_sent(&out).contains(&HEALTH_REALTIME_START));
        assert!(matches!(out.last(), Some(Output::Collected(false))));
    }

    /// The last night on the watch came back unfinished before: the search is for the one before.
    #[test]
    fn an_unfinished_last_night_sends_the_search_to_the_night_before() {
        let now = Instant::now();
        let newest = [0x10, 0x40, 0x0c, 0x6b, 0xf4, 2, 0b0_01000_00];
        let (mut session, _) = collecting(false, now);
        session.set_unfinished_files(vec![newest]);
        file_list(&mut session, 2, HEALTH_FETCH_TODAY, &[newest, NIGHT].concat(), now);
        let out = file_list(&mut session, 3, HEALTH_FETCH_PAST, &[], now);
        let asked: Vec<Vec<u8>> = out
            .iter()
            .filter_map(|o| match o {
                Output::Command { sent: true, command } => command.health.as_ref()?.activity_request_file_ids.clone(),
                _ => None,
            })
            .collect();
        assert_eq!(asked, [NIGHT.to_vec()]);
        assert_eq!(session.attempt(), (Requested::Night, false));
        assert_eq!(collected(&out), Vec::<bool>::new());
    }

    /// Staying: a file does not end the connection while data is missing, and the wait for the
    /// next one starts over with each file.
    #[test]
    fn a_collecting_connection_can_stay_open_for_the_next_file() {
        let now = Instant::now();
        let (mut session, _) = collecting(true, now);
        session.set_stay_after_file(Some(STAY_PATIENCE));
        let spot = [0x00, 0x40, 0x0c, 0x6b, 0xf4, 1, 0b0_00110_00];
        file_list(&mut session, 2, HEALTH_FETCH_TODAY, &[NIGHT, spot].concat(), now);
        file_list(&mut session, 3, HEALTH_FETCH_PAST, &[], now);
        let later = now + Duration::from_secs(10);
        let out = send_file(&mut session, NIGHT, later);
        // the spot readings are still wanted: no end, and the next file is asked for
        assert_eq!(collected(&out), Vec::<bool>::new());
        assert!(health_sent(&out).contains(&HEALTH_FETCH_FILE));
        // the old limit of the collection no longer applies; the new one counts from the file
        assert!(collected(&session.tick(later + COLLECT_TIMEOUT * 2)).is_empty());
        assert_eq!(collected(&session.tick(later + STAY_PATIENCE)), [false]);
        assert!(collected(&session.tick(later + STAY_PATIENCE * 2)).is_empty());
    }

    #[test]
    fn staying_open_still_ends_when_everything_wanted_is_here() {
        let now = Instant::now();
        let (mut session, _) = collecting(false, now);
        session.set_stay_after_file(Some(STAY_PATIENCE));
        file_list(&mut session, 2, HEALTH_FETCH_TODAY, &NIGHT, now);
        file_list(&mut session, 3, HEALTH_FETCH_PAST, &[], now);
        let out = send_file(&mut session, NIGHT, now);
        assert_eq!(collected(&out), [true]);
        assert!(!health_sent(&out).contains(&HEALTH_REALTIME_START));
    }

    #[test]
    fn a_file_is_acknowledged_to_the_watch_when_asked() {
        let now = Instant::now();
        let (mut session, _) = collecting(false, now);
        let id = [0x10, 0x40, 0x0c, 0x6b, 0xf4, 5, 1];
        let out = session.acknowledge_file(FileId(id), now);
        let acks: Vec<_> = out
            .iter()
            .filter_map(|o| match o {
                Output::Command { sent: true, command } => Some((command.r#type, command.subtype, command.health.as_ref()?.activity_sync_ack_file_ids.clone())),
                _ => None,
            })
            .collect();
        assert_eq!(acks, [(TYPE_HEALTH, Some(HEALTH_FETCH_ACK), Some(id.to_vec()))]);
        assert_eq!(writes(&out).len(), 1);
    }

    #[test]
    fn collecting_ends_once_the_data_is_here_without_asking_for_the_live_readings_again() {
        let now = Instant::now();
        let (mut session, _) = collecting(false, now);
        file_list(&mut session, 2, HEALTH_FETCH_TODAY, &NIGHT, now);
        file_list(&mut session, 3, HEALTH_FETCH_PAST, &[], now);
        let out = send_file(&mut session, NIGHT, now);
        assert_eq!(collected(&out), [true]);
        assert!(!health_sent(&out).contains(&HEALTH_REALTIME_START));
    }

    #[test]
    fn nothing_to_collect_ends_the_search_at_once() {
        let now = Instant::now();
        let (mut session, _) = collecting(false, now);
        session.set_saved_files(vec![NIGHT]);
        file_list(&mut session, 2, HEALTH_FETCH_TODAY, &NIGHT, now);
        let out = file_list(&mut session, 3, HEALTH_FETCH_PAST, &[], now);
        assert_eq!(collected(&out), [true]);
    }

    #[test]
    fn collecting_gives_up_on_a_silent_connection() {
        let now = Instant::now();
        let (mut session, _) = collecting(true, now);
        file_list(&mut session, 2, HEALTH_FETCH_TODAY, &NIGHT, now);
        file_list(&mut session, 3, HEALTH_FETCH_PAST, &[], now);
        assert!(collected(&session.tick(now + COLLECT_TIMEOUT - Duration::from_secs(1))).is_empty());
        assert_eq!(collected(&session.tick(now + COLLECT_TIMEOUT)), [false]);
        assert!(collected(&session.tick(now + COLLECT_TIMEOUT * 2)).is_empty());
    }

    #[test]
    fn abandoning_the_collection_does_not_ask_for_the_live_readings_again() {
        let now = Instant::now();
        let (mut session, _) = collecting(true, now);
        assert!(session.stop_collecting(now).is_empty());
        assert!(session.stop_collecting(now).is_empty());
    }

    #[test]
    fn tells_what_the_connection_tried() {
        let now = Instant::now();
        let (mut session, _) = collecting(true, now);
        assert_eq!(session.attempt(), (Requested::Nothing, false));
        file_list(&mut session, 2, HEALTH_FETCH_TODAY, &NIGHT, now);
        file_list(&mut session, 3, HEALTH_FETCH_PAST, &[], now);
        assert_eq!(session.attempt(), (Requested::Night, false));
        send_file(&mut session, NIGHT, now);
        assert_eq!(session.attempt(), (Requested::Night, true));
    }

    /// Data given up is not waited for.
    #[test]
    fn what_was_given_up_does_not_keep_the_search_going() {
        let now = Instant::now();
        let (mut session, _) = collecting(false, now);
        session.set_collecting(false, Wanted { night: false, spo2: false });
        file_list(&mut session, 2, HEALTH_FETCH_TODAY, &NIGHT, now);
        let out = file_list(&mut session, 3, HEALTH_FETCH_PAST, &[], now);
        assert_eq!(collected(&out), [true]);
        assert!(session.missing().night);
    }

    #[test]
    fn wrong_key_is_reported() {
        let now = Instant::now();
        let mut session = Session::new([9; 16], PHONE, "PT".into());
        session.start(now);
        session.receive(&version_reply(1), now);
        let out = session.receive(&v1_from_watch(&nonce_reply()), now);
        assert!(fatal(&out).unwrap().starts_with("Chave inválida"));
        assert!(writes(&out).is_empty());
    }

    #[test]
    fn bytes_split_one_at_a_time_across_the_version_switch() {
        let now = Instant::now();
        let mut session = Session::new(SECRET, PHONE, "PT".into());
        session.start(now);
        let mut stream = version_reply(2);
        stream.extend(PacketV2 { kind: v2::SESSION_CONFIG, seq: 0, payload: vec![2] }.encode());
        let mut out = vec![];
        for byte in stream {
            out.extend(session.receive(&[byte], now));
        }
        assert_eq!(writes(&out).len(), 2);
        assert!(out.iter().any(|o| matches!(o, Output::Phase(Phase::Authenticating))));
    }

    #[test]
    fn timeouts_fall_back_to_v1_then_fail() {
        let now = Instant::now();
        let mut session = Session::new(SECRET, PHONE, "PT".into());
        session.start(now);
        assert!(session.tick(now + Duration::from_secs(4)).is_empty());
        let out = session.tick(now + Duration::from_secs(5));
        assert_eq!(writes(&out).len(), 1);
        assert!(fatal(&session.tick(now + Duration::from_secs(21))).is_some());
        assert!(session.tick(now + Duration::from_secs(60)).is_empty());
    }

    #[test]
    fn nack_resends_and_ack_stops_resending() {
        let now = Instant::now();
        let mut session = v2_awaiting_nonce(now);
        let nack = PacketV2 { kind: v2::NACK, seq: 0, payload: vec![] }.encode();
        assert_eq!(writes(&session.receive(&nack, now)).len(), 1);
        let ack = PacketV2 { kind: v2::ACK, seq: 0, payload: vec![] }.encode();
        session.receive(&ack, now);
        assert!(writes(&session.tick(now + Duration::from_secs(11))).is_empty());
    }

    /// A face-shaped file for the upload tests.
    fn face_file(len: usize) -> Vec<u8> {
        let mut bytes = vec![7u8; len];
        bytes[..4].copy_from_slice(&[0x5a, 0xa5, 0x34, 0x12]);
        bytes[0x28..0x34].copy_from_slice(b"123456789012");
        bytes[0x68..0xa8].fill(0);
        bytes[0x68..0x6c].copy_from_slice(b"Test");
        bytes
    }

    fn v2_authenticated(now: Instant) -> Session {
        let mut session = v2_awaiting_nonce(now);
        session.receive(&v2_from_watch(0, 1, nonce_reply().encode_to_vec()), now);
        session.receive(&v2_from_watch(1, 1, auth_ok().encode_to_vec()), now);
        session
    }

    /// An answer from the watch, encrypted as in V2.
    fn v2_answer(seq: u8, command: &pb::Command) -> Vec<u8> {
        v2_from_watch(seq, 2, ctr_from_watch(&command.encode_to_vec()))
    }

    fn upload_events(out: &[Output]) -> Vec<&UploadEvent> {
        out.iter().filter_map(|o| match o { Output::Upload(e) => Some(e), _ => None }).collect()
    }

    /// The commands the app sent, decrypted (V2).
    fn v2_commands(out: &[Output]) -> Vec<pb::Command> {
        writes(out)
            .iter()
            .filter_map(|f| {
                let p = v2_sent(f);
                (p.kind == v2::DATA && p.payload[0] == v2::CHANNEL_PROTOBUF)
                    .then(|| pb::Command::decode(&keys().encrypt_ctr(&p.payload[2..])[..]).unwrap())
            })
            .collect()
    }

    #[test]
    fn lists_and_deletes_faces() {
        let now = Instant::now();
        let mut session = v2_authenticated(now);
        let out = session.list_faces(now).unwrap();
        let sent = v2_commands(&out);
        assert_eq!((sent[0].r#type, sent[0].subtype), (4, Some(0)));

        let list = pb::Command {
            r#type: 4,
            subtype: Some(0),
            watchface: Some(pb::Watchface {
                watchface_list: Some(pb::WatchfaceList {
                    watchface: vec![
                        pb::WatchfaceInfo { id: Some("111".into()), name: Some("De fábrica".into()), active: Some(true), can_delete: Some(false), ..Default::default() },
                        pb::WatchfaceInfo { id: Some("222".into()), name: Some("Meu".into()), active: Some(false), can_delete: Some(true), ..Default::default() },
                    ],
                }),
                ..Default::default()
            }),
            ..Default::default()
        };
        let out = session.receive(&v2_answer(2, &list), now);
        let faces: Vec<&Vec<FaceInfo>> = out.iter().filter_map(|o| match o { Output::Faces(f) => Some(f), _ => None }).collect();
        assert_eq!(faces.len(), 1);
        assert_eq!(faces[0][1], FaceInfo { id: "222".into(), name: "Meu".into(), active: false, can_delete: true });

        let out = session.delete_face("222", now).unwrap();
        let sent = v2_commands(&out);
        assert_eq!((sent[0].r#type, sent[0].subtype), (4, Some(2)));
        assert_eq!(sent[0].watchface.as_ref().unwrap().watchface_id.as_deref(), Some("222"));

        // the watch confirms: the app asks for the list again
        let done = pb::Command { r#type: 4, subtype: Some(2), watchface: Some(pb::Watchface { ack: Some(1), ..Default::default() }), ..Default::default() };
        let out = session.receive(&v2_answer(3, &done), now);
        assert!(v2_commands(&out).iter().any(|c| (c.r#type, c.subtype) == (4, Some(0))));
    }

    #[test]
    fn deleting_needs_a_session_and_no_upload() {
        let now = Instant::now();
        let mut early = Session::new(SECRET, PHONE, "PT".into());
        assert!(early.delete_face("1", now).is_err());
        assert!(early.list_faces(now).is_err());
        let mut session = v2_authenticated(now);
        assert!(session.delete_face("", now).is_err());
        session.install_face(face_file(1000), now).unwrap();
        assert!(session.delete_face("222", now).unwrap_err().contains("envio"));
    }

    #[test]
    fn an_upload_needs_an_authenticated_session_and_only_one_at_a_time() {
        let now = Instant::now();
        let mut early = Session::new(SECRET, PHONE, "PT".into());
        assert!(early.install_face(face_file(1000), now).unwrap_err().contains("autenticado"));

        let mut session = v2_authenticated(now);
        assert!(session.install_face(vec![1, 2, 3], now).is_err());
        assert!(!session.is_uploading());
        session.install_face(face_file(1000), now).unwrap();
        assert!(session.is_uploading());
        assert!(session.install_face(face_file(1000), now).unwrap_err().contains("Já há"));
    }

    /// The whole thing in V2 against a watch that agrees: 4/4, 22/0, plain data parts on
    /// channel 2, the installed notice, and the face made active.
    #[test]
    fn v2_upload_from_request_to_installed() {
        let now = Instant::now();
        let mut session = v2_authenticated(now);
        let bytes = face_file(5000);

        let out = session.install_face(bytes.clone(), now).unwrap();
        let sent = v2_commands(&out);
        assert_eq!((sent[0].r#type, sent[0].subtype), (4, Some(4)));

        let accept = pb::Command {
            r#type: 4,
            subtype: Some(4),
            watchface: Some(pb::Watchface { install_status: Some(0), ..Default::default() }),
            ..Default::default()
        };
        let out = session.receive(&v2_answer(2, &accept), now);
        assert_eq!(v2_commands(&out).iter().map(|c| (c.r#type, c.subtype)).collect::<Vec<_>>(), [(22, Some(0))]);

        let ack = pb::Command {
            r#type: 22,
            subtype: Some(0),
            data_upload: Some(pb::DataUpload {
                data_upload_ack: Some(pb::DataUploadAck { errno: Some(0), resume_position: Some(0), chunk_size: Some(1024), ..Default::default() }),
                ..Default::default()
            }),
            ..Default::default()
        };
        let out = session.receive(&v2_answer(3, &ack), now);
        let mut data: Vec<Vec<u8>> = writes(&out)
            .iter()
            .map(|f| v2_sent(f))
            .filter(|p| p.kind == v2::DATA && p.payload[0] == v2::CHANNEL_DATA)
            .map(|p| {
                assert_eq!(p.payload[1], v2::OPCODE_PLAINTEXT);
                p.payload[2..].to_vec()
            })
            .collect();
        let mut done = out;
        while data.len() < (2 + 16 + 4 + 5000 + 4usize).div_ceil(1020) {
            done = session.tick(now);
            data.extend(writes(&done).iter().map(|f| v2_sent(f)).filter(|p| p.payload[0] == v2::CHANNEL_DATA).map(|p| p.payload[2..].to_vec()));
        }
        assert!(data.iter().all(|p| p.len() <= 1024));
        assert!(upload_events(&done).iter().any(|e| matches!(e, UploadEvent::Progress(100))));

        let finish = pb::Command {
            r#type: 4,
            subtype: Some(5),
            watchface: Some(pb::Watchface {
                watchface_install_finish: Some(pb::WatchfaceInstallFinish { id: Some("123456789012".into()), unknown2: Some(3), ..Default::default() }),
                ..Default::default()
            }),
            ..Default::default()
        };
        let out = session.receive(&v2_answer(4, &finish), now);
        assert!(matches!(upload_events(&out)[..], [UploadEvent::Finished { outcome: Outcome::Installed, id, name }] if id == "123456789012" && name == "Test"));
        let set = v2_commands(&out);
        assert_eq!((set[0].r#type, set[0].subtype), (4, Some(1)));
        assert_eq!(set[0].watchface.as_ref().unwrap().watchface_id.as_deref(), Some("123456789012"));
        assert!(!session.is_uploading());
    }

    #[test]
    fn v1_data_parts_are_encrypted_with_counter_zero_and_no_prefix() {
        let now = Instant::now();
        let mut session = Session::new(SECRET, PHONE, "PT".into());
        session.start(now);
        session.receive(&version_reply(1), now);
        session.receive(&v1_from_watch(&nonce_reply()), now);
        session.receive(&v1_from_watch(&auth_ok()), now);
        session.install_face(face_file(3000), now).unwrap();

        // the watch's side of the keys; the app decrypts what comes in with counter 0, as the Java code does
        let watch = Keys { encryption_key: keys().decryption_key, encryption_nonce: keys().decryption_nonce, ..keys() };
        let accept = pb::Command {
            r#type: 4,
            subtype: Some(4),
            watchface: Some(pb::Watchface { install_status: Some(0), ..Default::default() }),
            ..Default::default()
        };
        let payload0 = watch.encrypt_ccm(0, &accept.encode_to_vec());
        let out = session.receive(&PacketV1 { channel: 1, flags: 0, opcode: 2, serial: 0, data_type: 1, payload: payload0 }.encode(), now);
        assert!(!writes(&out).is_empty(), "the 22/0 request goes out");

        let ack = pb::Command {
            r#type: 22,
            subtype: Some(0),
            data_upload: Some(pb::DataUpload {
                data_upload_ack: Some(pb::DataUploadAck { errno: Some(0), resume_position: Some(0), chunk_size: None, ..Default::default() }),
                ..Default::default()
            }),
            ..Default::default()
        };
        let out = session.receive(&PacketV1 { channel: 1, flags: 0, opcode: 2, serial: 1, data_type: 1, payload: watch.encrypt_ccm(0, &ack.encode_to_vec()) }.encode(), now);
        let parts: Vec<PacketV1> = writes(&out)
            .iter()
            .filter_map(|f| match PacketV1::parse(f) { Parsed::Packet(p, _) => Some(p), _ => None })
            .filter(|p| p.channel == v1::CHANNEL_MASS)
            .collect();
        assert!(!parts.is_empty());
        for part in &parts {
            assert_eq!((part.opcode, part.data_type), (v1::OPCODE_SEND, v1::DATA_ENCRYPTED));
            // counter 0 and nothing before the ciphertext: the watch's decryption recovers the part
            let plain = Keys { decryption_key: keys().encryption_key, decryption_nonce: keys().encryption_nonce, ..keys() }.decrypt_ccm(&part.payload).unwrap();
            assert!(plain.len() <= 2048);
            assert_eq!(u16::from_le_bytes([plain[2], plain[3]]), 1 + parts.iter().position(|p| std::ptr::eq(p, part)).unwrap() as u16);
        }
    }

    #[test]
    fn a_fatal_error_fails_the_upload() {
        let now = Instant::now();
        let mut session = v2_authenticated(now);
        session.install_face(face_file(1000), now).unwrap();
        session.fail("caiu".into());
        let out = session.drain();
        assert!(matches!(upload_events(&out)[..], [UploadEvent::Finished { outcome: Outcome::Failed(m), .. }] if m == "caiu"));
        assert!(!session.is_uploading());
    }
}
