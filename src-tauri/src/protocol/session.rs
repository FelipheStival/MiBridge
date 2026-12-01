//! Connection state machine: version negotiation, session setup, authentication and
//! the initial data requests. Ported from `XiaomiSppSupport.java`,
//! `XiaomiSppProtocolV1/V2.java` and `XiaomiAuthService.java`. It does no I/O: bytes and
//! time go in, `Output`s come out.
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use prost::Message;

use super::activity::{Fetcher, Step};
use super::collect::{Requested, Wanted};
use super::crypto::{derive_block, hmac_sha256, Keys};
use super::packet::{v1, v2, PacketV1, PacketV2, Parsed};
use super::pb;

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
pub const HEALTH_REALTIME_START: u32 = 45;
pub const HEALTH_REALTIME_STOP: u32 = 46;

const VERSION_TIMEOUT: Duration = Duration::from_secs(5);
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(15);
const RESEND_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_RESENDS: u32 = 3;
const BATTERY_INTERVAL: Duration = Duration::from_secs(60);
/// How long a connection made to collect data waits for a file.
pub const COLLECT_TIMEOUT: Duration = Duration::from_secs(30);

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
    /// Looking for sleep and SpO2: the live readings wait, to keep the watch free.
    collecting: bool,
    /// The data the search may still ask for.
    allowed: Wanted,
    collect_deadline: Option<Instant>,
    /// The live readings were asked for.
    live: bool,
    /// The first file asked for, and whether any file arrived.
    attempt: (Requested, bool),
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
            live: false,
            attempt: (Requested::Nothing, false),
            dead: false,
        }
    }

    pub fn is_authenticated(&self) -> bool {
        self.phase == Phase::Authenticated
    }

    /// Activity files this Mac already has: the missing ones are downloaded first.
    pub fn set_saved_files(&mut self, saved: Vec<[u8; 7]>) {
        self.activity.set_saved(saved);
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
                if self.collecting {
                    self.collect_deadline = Some(now + COLLECT_TIMEOUT);
                } else {
                    self.start_live(now);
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
                self.finish_collecting(!self.still_searching(self.allowed), now);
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

    const SECRET: [u8; 16] = [7; 16];
    const PHONE: [u8; 16] = [1; 16];
    const WATCH: [u8; 16] = [2; 16];

    fn writes(out: &[Output]) -> Vec<Vec<u8>> {
        out.iter().filter_map(|o| match o { Output::Write(b) => Some(b.clone()), _ => None }).collect()
    }
    fn fatal(out: &[Output]) -> Option<&str> {
        out.iter().find_map(|o| match o { Output::Fatal(m) => Some(m.as_str()), _ => None })
    }
    fn version_reply(version: u8) -> Vec<u8> {
        PacketV1 { channel: 0, flags: 0, opcode: 0, serial: 0, data_type: 0, payload: vec![version, 0, 0] }.encode()
    }
    /// Keys as the watch sees them (same derivation; directions are the app's).
    fn keys() -> Keys {
        Keys::from_block(&derive_block(&SECRET, &PHONE, &WATCH))
    }
    fn nonce_reply() -> pb::Command {
        let hmac = hmac_sha256(&keys().decryption_key, &[&WATCH, &PHONE]).to_vec();
        pb::Command {
            r#type: 1,
            subtype: Some(26),
            auth: Some(pb::Account { device_verify: Some(pb::auth::DeviceVerify { nonce: WATCH.to_vec(), hmac }), ..Default::default() }),
            ..Default::default()
        }
    }
    fn auth_ok() -> pb::Command {
        pb::Command { r#type: 1, subtype: Some(27), ..Default::default() }
    }
    fn v1_from_watch(command: &pb::Command) -> Vec<u8> {
        PacketV1 { channel: 1, flags: 0, opcode: 2, serial: 0, data_type: 2, payload: command.encode_to_vec() }.encode()
    }
    fn v2_from_watch(seq: u8, opcode: u8, body: Vec<u8>) -> Vec<u8> {
        let mut payload = vec![1, opcode];
        payload.extend(body);
        PacketV2 { kind: v2::DATA, seq, payload }.encode()
    }
    fn v2_sent(frame: &[u8]) -> PacketV2 {
        match PacketV2::parse(frame) { Parsed::Packet(p, _) => p, other => panic!("{other:?}") }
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

    fn ctr_from_watch(data: &[u8]) -> Vec<u8> {
        let k = keys();
        let watch = Keys { encryption_key: k.decryption_key, ..k };
        watch.encrypt_ctr(data)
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

    /// Today's list, then the past one, then each file; the watch never gets an ack (8/5).
    #[test]
    fn activity_files_are_downloaded_without_acknowledging_them() {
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
    fn while_collecting_the_live_readings_wait_and_one_file_ends_the_connection() {
        let now = Instant::now();
        let (mut session, out) = collecting(true, now);
        assert_eq!(health_sent(&out), [HEALTH_FETCH_TODAY]);
        let spot = [0x00, 0x40, 0x0c, 0x6b, 0xf4, 1, 0b0_00110_00];
        file_list(&mut session, 2, HEALTH_FETCH_TODAY, &[NIGHT, spot].concat(), now);
        file_list(&mut session, 3, HEALTH_FETCH_PAST, &[], now);
        let out = send_file(&mut session, NIGHT, now);
        // still no SpO2: nothing live, and the caller should disconnect
        assert_eq!(collected(&out), [false]);
        assert!(!health_sent(&out).contains(&HEALTH_REALTIME_START));
        assert!(matches!(out.last(), Some(Output::Collected(false))));
    }

    #[test]
    fn collecting_ends_with_the_live_readings_once_the_data_is_here() {
        let now = Instant::now();
        let (mut session, _) = collecting(false, now);
        file_list(&mut session, 2, HEALTH_FETCH_TODAY, &NIGHT, now);
        file_list(&mut session, 3, HEALTH_FETCH_PAST, &[], now);
        let out = send_file(&mut session, NIGHT, now);
        assert_eq!(collected(&out), [true]);
        assert!(health_sent(&out).contains(&HEALTH_REALTIME_START));
    }

    #[test]
    fn nothing_to_collect_starts_the_live_readings_at_once() {
        let now = Instant::now();
        let (mut session, _) = collecting(false, now);
        session.set_saved_files(vec![NIGHT]);
        file_list(&mut session, 2, HEALTH_FETCH_TODAY, &NIGHT, now);
        let out = file_list(&mut session, 3, HEALTH_FETCH_PAST, &[], now);
        assert_eq!(collected(&out), [true]);
        assert!(health_sent(&out).contains(&HEALTH_REALTIME_START));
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
    fn live_readings_can_be_started_when_the_collection_is_abandoned() {
        let now = Instant::now();
        let (mut session, _) = collecting(true, now);
        assert_eq!(health_sent(&session.stop_collecting(now)), [HEALTH_REALTIME_START]);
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
}
