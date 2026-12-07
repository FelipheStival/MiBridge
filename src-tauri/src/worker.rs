//! A máquina da conexão: abre o canal, conduz a sessão, entrega os arquivos, repete a busca e
//! decide quando confirmar. Não conhece o Tauri nem o macOS: tudo o que sai passa pelo [`Host`],
//! o que permite testá-la com um relógio simulado.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant, SystemTime};

use serde::{Deserialize, Serialize};

use crate::protocol::activity::FileId;
use crate::protocol::collect::{self, Collection};
use crate::protocol::session::{self, hex, Output, Phase, Session, UploadEvent, STAY_PATIENCE};
use crate::protocol::upload::Outcome;
use crate::protocol::{self, daily, pb, sleep, workout};
use crate::{data, export};

#[derive(Debug)]
pub enum BtEvent {
    Open,
    Data(Vec<u8>),
    Closed,
    Error(String),
    Info(String),
    Found { address: String, name: String },
    ScanDone(String),
}

const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// How `native/bt.m` starts the message of a write that failed.
const SEND_FAILED: &str = "Falha ao enviar dados";
const FACE_NOT_SENT: &str = "Não consegui enviar o mostrador. O relógio pode estar sem espaço: apague um na aba “No relógio” e tente de novo.";

/// While sleep or SpO2 are missing: the time disconnected between two attempts. Opening
/// the channel again right after closing it has frozen the app (see ARCHITECTURE.md).
const COLLECT_PAUSE: Duration = Duration::from_secs(30);
/// The only data persisted, in the macOS Keychain.
#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct Saved {
    pub(crate) address: String,
    pub(crate) name: String,
    pub(crate) key: String,
}

/// O que a máquina precisa do sistema.
pub(crate) trait Host {
    fn now(&self) -> Instant;
    fn time_text(&self) -> String;
    fn phone_nonce(&mut self) -> [u8; 16];
    fn region(&self) -> String;
    fn bt_connect(&mut self, id: u32, address: &str);
    fn bt_write(&mut self, id: u32, data: &[u8]);
    fn bt_close(&mut self, id: u32);
    /// Gives the last packet time to leave before the channel closes.
    fn flush_delay(&mut self);
    /// The windows and the menu bar.
    fn ui(&mut self, event: &UiEvent);
    fn activity_file(&mut self, file: &export::ActivityFile) -> Result<(), String>;
    fn file_log(&mut self, text: &str);
    fn save_key(&mut self, saved: &Saved) -> Result<(), String>;
    fn tray_name(&mut self, name: &str);
    fn tray_history(&mut self, day: Option<(u32, u32)>, night: Option<(u32, u32)>);
    /// Session logs and the folders of earlier versions.
    fn erase(&mut self) -> Result<(), String>;
    fn erase_logs(&mut self) -> Result<(), String>;
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FaceRow {
    id: String,
    name: String,
    active: bool,
    can_delete: bool,
}

#[derive(Serialize, Clone)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum UiEvent {
    Found { address: String, name: String },
    ScanDone { error: Option<String> },
    Status { state: &'static str, error: Option<String> },
    /// A watch face upload: `sending` (with the percentage), `installed`, `unconfirmed` or `failed`.
    Upload { state: &'static str, percent: u8, id: String, name: String, message: Option<String> },
    /// The faces on the watch.
    Faces { faces: Vec<FaceRow> },
    Log { time: String, text: String },
    Command { time: String, sent: bool, command_type: u32, subtype: Option<u32>, fields: String },
    Battery { level: u32, charging: Option<bool> },
    Sleep { start: u32, end: u32, total: u32, awake: u32, light: u32, rem: u32, deep: u32, stages: Vec<(u8, u16)> },
    /// A workout: when, the sport (the subtype of the file) and the heart rate of each second.
    Workout { start: u32, end: u32, sport: u8, heart: Vec<u8> },
    /// The summary of a workout: what the details do not have.
    WorkoutSummary {
        start: u32,
        end: u32,
        sport: u8,
        sport_code: u16,
        active_seconds: u32,
        calories: u16,
        calories_total: u16,
        heart_avg: u8,
        heart_max: u8,
        heart_min: u8,
    },
    /// A night the watch has not worked out yet: when it was, and nothing else.
    SleepPending { start: u32, end: u32 },
    #[serde(rename_all = "camelCase")]
    Day {
        timestamp: u32,
        steps: Option<u32>,
        active_calories: Option<u32>,
        calories: Option<u32>,
        standing_hours: Option<u32>,
        heart_resting: Option<u32>,
        heart_min: Option<u32>,
        heart_max: Option<u32>,
        heart_avg: Option<u32>,
        stress_avg: Option<u32>,
        spo2_avg: Option<u32>,
    },
    Device { model: String, firmware: String, serial: String },
    /// The session logs were deleted.
    LogsCleared,
    /// A measurement taken on the watch, outside the daily summary.
    Spo2 { timestamp: u32, value: u32 },
    Stats { steps: Option<u32>, calories: Option<u32>, heart_rate: Option<u32>, standing_hours: Option<u32> },
}

pub(crate) enum Msg {
    Bt(u32, BtEvent),
    Connect { saved: Saved, key: [u8; 16] },
    /// `clean` also deletes the session logs: it is the user's "Desconectar".
    Disconnect { clean: bool },
    Note(String),
    /// What the interface has in its database.
    Remember(data::Known),
    /// Erase what was kept about the watch, and answer how it went.
    Erase(Sender<Result<(), String>>),
    /// Send a watch face to the watch; the answer says whether it started, or why not.
    InstallFace { bytes: Vec<u8>, reply: Sender<Result<(), String>> },
    ListFaces(Sender<Result<(), String>>),
    DeleteFace { id: String, reply: Sender<Result<(), String>> },
    /// A interface gravou um arquivo no banco: pode ser confirmado ao relógio.
    ConfirmFile { file_id: Vec<u8>, reply: Sender<Result<(), String>> },
}

struct Link {
    id: u32,
    saved: Saved,
    key: [u8; 16],
    /// `None` until the RFCOMM channel opens.
    session: Option<Session>,
    started: Instant,
    /// Arquivos desta conexão entregues à interface e ainda não confirmados.
    awaiting: export::Awaiting,
}

pub(crate) struct Worker<H: Host> {
    host: H,
    link: Option<Link>,
    last_id: u32,
    /// Told by the interface, kept in memory only: what not to ask the watch for first.
    known: data::Known,
    /// The search for sleep and SpO2, while it is going on.
    collecting: Option<Collection>,
    /// The next attempt: when, and with which watch.
    pause: Option<(Instant, Saved, [u8; 16])>,
}

/// A session for a link that has just opened.
fn new_session(key: [u8; 16], nonce: [u8; 16], region: String, collecting: &Option<Collection>, known: &data::Known) -> Session {
    let mut session = Session::new(key, nonce, region);
    session.set_saved_files(data::saved_files(&known.files, SystemTime::now()));
    session.set_unfinished_files(data::unfinished_nights(&known.files, SystemTime::now()));
    session.set_oldest_file(data::oldest_downloaded(SystemTime::now()));
    if let Some(collection) = collecting {
        session.set_collecting(!known.has_spo2, collection.allowed());
        // the watch tends to answer one file and go quiet: the connection waits for the next
        // one, which the confirmation of each file (`acknowledge`) is meant to bring
        session.set_stay_after_file(Some(STAY_PATIENCE));
    }
    session
}

impl<H: Host> Worker<H> {
    pub(crate) fn new(host: H) -> Self {
        Worker { host, link: None, last_id: 0, known: Default::default(), collecting: None, pause: None }
    }

    fn emit(&mut self, event: UiEvent) {
        self.host.ui(&event);
    }

    fn log(&mut self, text: impl Into<String>) {
        let text = text.into();
        self.host.file_log(&text);
        let time = self.host.time_text();
        self.emit(UiEvent::Log { time, text });
    }

    fn status(&mut self, state: &'static str, error: Option<String>) {
        self.emit(UiEvent::Status { state, error });
    }

    /// A send that fails in the middle of an upload is what a watch with no room left does.
    fn bt_error(&mut self, message: String) {
        let uploading = self.link.as_ref().and_then(|l| l.session.as_ref()).is_some_and(Session::is_uploading);
        if !uploading || !message.starts_with(SEND_FAILED) {
            return self.close(Some(message));
        }
        // the code stays in the log, for whoever investigates
        self.log(format!("Erro: {message}"));
        let now = self.host.now();
        let outputs = self.link.as_mut().and_then(|l| l.session.as_mut()).map(|s| s.abort_upload(FACE_NOT_SENT, now)).unwrap_or_default();
        self.apply(outputs);
        self.close(Some(FACE_NOT_SENT.into()));
    }

    fn close(&mut self, error: Option<String>) {
        if let Some(link) = self.link.take() {
            self.host.bt_close(link.id);
            // once the watch has answered, a failure is repeated a few times; before that
            // it is probably the setup, such as a wrong key, and shows at once
            let answered = self.collecting.as_ref().is_some_and(|c| c.connections() > 0)
                || link.session.as_ref().is_some_and(Session::is_authenticated);
            if let (true, Some(error)) = (answered, &error) {
                if self.collecting.as_mut().is_some_and(Collection::failed) {
                    self.log(format!("Tentativa sem sucesso: {error}"));
                    return self.wait(link.saved, link.key);
                }
            }
        }
        self.collecting = None;
        self.pause = None;
        match &error {
            Some(message) => self.log(format!("Erro: {message}")),
            None => self.log("Desconectado."),
        }
        self.status("disconnected", error);
    }

    pub(crate) fn run(mut self, inbox: Receiver<Msg>) {
        loop {
            match inbox.recv_timeout(Duration::from_millis(250)) {
                Ok(msg) => self.handle(msg),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            self.tick();
        }
    }

    /// Stays disconnected until the next attempt.
    fn wait(&mut self, saved: Saved, key: [u8; 16]) {
        self.pause = Some((self.host.now() + COLLECT_PAUSE, saved, key));
        self.log(format!("Nova tentativa em {} s.", COLLECT_PAUSE.as_secs()));
        self.status("collecting", None);
    }

    fn open(&mut self, saved: Saved, key: [u8; 16]) {
        self.last_id += 1;
        let id = self.last_id;
        self.log(format!("Conectando a {} ({})...", saved.name, saved.address));
        self.host.bt_connect(id, &saved.address);
        let started = self.host.now();
        self.link = Some(Link { id, saved, key, session: None, started, awaiting: Default::default() });
    }

    /// The connection ended without all the wanted data: tries again, or gives up.
    fn not_collected(&mut self) {
        let (Some(collection), Some(session)) = (self.collecting.as_mut(), self.link.as_ref().and_then(|l| l.session.as_ref())) else {
            return;
        };
        let (requested, got_file) = session.attempt();
        if collection.connection_ended(requested, got_file) && session.still_searching(collection.allowed()) {
            self.stop_session();
            if let Some(link) = self.link.take() {
                self.host.bt_close(link.id);
                self.wait(link.saved, link.key);
            }
            return;
        }
        // enough: stay connected, with the live readings
        let now = self.host.now();
        let session = self.link.as_mut().and_then(|l| l.session.as_mut());
        let outputs = session.map(|s| s.stop_collecting(now)).unwrap_or_default();
        self.apply(outputs);
        self.collected();
    }

    /// Starts sending a watch face. Not while the search for sleep and SpO2 is going on: it may
    /// close the connection in the middle of the upload.
    fn install_face(&mut self, bytes: Vec<u8>) -> Result<(), String> {
        if self.collecting.is_some() {
            return Err("Espere a sincronização terminar para enviar um mostrador.".into());
        }
        let now = self.host.now();
        let session = self.link.as_mut().and_then(|l| l.session.as_mut()).ok_or("O relógio não está conectado.")?;
        let outputs = session.install_face(bytes, now)?;
        self.apply(outputs);
        Ok(())
    }

    /// Runs a session call that answers with outputs, and applies them.
    fn with_session(&mut self, call: impl FnOnce(&mut Session, Instant) -> Result<Vec<Output>, String>) -> Result<(), String> {
        let now = self.host.now();
        let session = self.link.as_mut().and_then(|l| l.session.as_mut()).ok_or("O relógio não está conectado.")?;
        let outputs = call(session, now)?;
        self.apply(outputs);
        Ok(())
    }

    fn upload_event(&mut self, event: UploadEvent) {
        let ui = match event {
            UploadEvent::Progress(percent) => UiEvent::Upload { state: "sending", percent, id: String::new(), name: String::new(), message: None },
            UploadEvent::Finished { outcome, id, name } => {
                let (state, message) = match outcome {
                    Outcome::Installed => ("installed", None),
                    Outcome::Unconfirmed => ("unconfirmed", Some("Enviei o arquivo inteiro, mas o relógio não confirmou a instalação. Confira se o mostrador apareceu na lista do relógio.".to_string())),
                    Outcome::Failed(why) => ("failed", Some(why)),
                };
                UiEvent::Upload { state, percent: 100, id, name, message }
            }
        };
        self.emit(ui);
    }

    /// The search is over: says what could not be fetched.
    fn collected(&mut self) {
        self.collecting = None;
        let missing = self.link.as_ref().and_then(|l| l.session.as_ref()).map(Session::missing).unwrap_or_default();
        let notice = collect::notice(missing);
        self.log(notice.clone().unwrap_or_else(|| "Busca concluída.".into()));
        self.status("authenticated", notice);
    }

    pub(crate) fn tick(&mut self) {
        let now = self.host.now();
        if self.pause.as_ref().is_some_and(|(at, ..)| now >= *at) {
            if let Some((_, saved, key)) = self.pause.take() {
                self.open(saved, key);
            }
        }
        let Some(link) = &mut self.link else { return };
        match &mut link.session {
            Some(session) => {
                let outputs = session.tick(now);
                self.apply(outputs);
            }
            None if now.saturating_duration_since(link.started) > CONNECT_TIMEOUT => self.close(Some(
                "Tempo esgotado ao abrir a conexão. Confira se o relógio está perto e se o Bluetooth do celular está desligado.".into(),
            )),
            None => {}
        }
    }

    /// Stops the live readings before the channel closes.
    fn stop_session(&mut self) {
        let now = self.host.now();
        let Some(session) = self.link.as_mut().and_then(|l| l.session.as_mut()) else { return };
        let outputs = session.stop(now);
        self.apply(outputs);
        // let the stop request leave before the channel closes
        self.host.flush_delay();
    }

    pub(crate) fn handle(&mut self, msg: Msg) {
        let now = self.host.now();
        match msg {
            Msg::Connect { saved, key } => {
                if let Some(old) = self.link.take() {
                    self.host.bt_close(old.id);
                }
                self.collecting = Some(Collection::default());
                self.pause = None;
                self.host.tray_name(&saved.name);
                self.status("connecting", None);
                self.open(saved, key);
            }
            Msg::Note(text) => self.log(text),
            Msg::InstallFace { bytes, reply } => {
                let _ = reply.send(self.install_face(bytes));
            }
            Msg::ListFaces(reply) => {
                let _ = reply.send(self.with_session(|s, now| s.list_faces(now)));
            }
            Msg::DeleteFace { id, reply } => {
                let _ = reply.send(self.with_session(|s, now| s.delete_face(&id, now)));
            }
            Msg::ConfirmFile { file_id, reply } => {
                let _ = reply.send(self.confirm_file(&file_id));
            }
            Msg::Remember(known) => {
                self.host.tray_history(known.day, known.night);
                self.known = known;
            }
            // handled here, after any pending disconnection, so nothing writes while erasing
            Msg::Erase(reply) => {
                let _ = reply.send(self.erase());
            }
            Msg::Disconnect { clean } => {
                if self.link.is_some() || self.pause.is_some() {
                    self.collecting = None;
                    self.stop_session();
                    self.close(None);
                    if clean {
                        self.clean();
                    }
                }
            }
            Msg::Bt(_, BtEvent::Found { address, name }) => self.emit(UiEvent::Found { address, name }),
            Msg::Bt(_, BtEvent::ScanDone(error)) => {
                self.emit(UiEvent::ScanDone { error: (!error.is_empty()).then_some(error) });
            }
            Msg::Bt(id, event) => {
                // ignore late callbacks from a previous connection
                let Some(link) = self.link.as_mut().filter(|l| l.id == id) else { return };
                match event {
                    BtEvent::Open => {
                        let mut new = new_session(link.key, self.host.phone_nonce(), self.host.region(), &self.collecting, &self.known);
                        let outputs = new.start(now);
                        link.session = Some(new);
                        self.log("Canal RFCOMM aberto.");
                        self.apply(outputs);
                    }
                    BtEvent::Data(data) => {
                        let outputs = link.session.as_mut().map(|s| s.receive(&data, now));
                        self.log(format!("<< {}", hex(&data)));
                        self.apply(outputs.unwrap_or_default());
                    }
                    BtEvent::Closed => self.close(Some("O relógio encerrou a conexão.".into())),
                    BtEvent::Error(message) => self.bt_error(message),
                    BtEvent::Info(text) => self.log(text),
                    BtEvent::Found { .. } | BtEvent::ScanDone(_) => {}
                }
            }
        }
    }

    fn apply(&mut self, outputs: Vec<Output>) {
        for output in outputs {
            let Some(id) = self.link.as_ref().map(|l| l.id) else { return };
            match output {
                Output::Write(data) => {
                    if data.len() > 400 {
                        self.log(format!(">> pacote de {} bytes", data.len()));
                    } else {
                        self.log(format!(">> {}", hex(&data)));
                    }
                    self.host.bt_write(id, &data);
                }
                Output::Log(text) => self.log(text),
                Output::File(id, data) => self.store(id, &data),
                Output::Fatal(message) => self.close(Some(message)),
                // between attempts the screen keeps saying it is collecting
                Output::Phase(Phase::Negotiating | Phase::Authenticating) if self.collecting.as_ref().is_some_and(|c| c.connections() > 0) => {}
                Output::Phase(Phase::Negotiating) => self.status("negotiating", None),
                Output::Phase(Phase::Authenticating) => self.status("authenticating", None),
                Output::Phase(Phase::Authenticated) => {
                    self.log("AUTENTICADO.");
                    self.status(if self.collecting.is_some() { "collecting" } else { "authenticated" }, None);
                    self.save();
                }
                Output::Command { sent, command } => self.command(sent, *command),
                Output::Collected(true) => self.collected(),
                Output::Collected(false) => self.not_collected(),
                Output::Upload(event) => self.upload_event(event),
                Output::Faces(faces) => self.emit(UiEvent::Faces {
                    faces: faces.into_iter().map(|f| FaceRow { id: f.id, name: f.name, active: f.active, can_delete: f.can_delete }).collect(),
                }),
            }
        }
    }


    /// Sends a file the app can read to the screen; other files are ignored.
    fn show_file(&mut self, id: FileId, data: &[u8]) {
        match (id.kind(), id.subtype(), id.detail()) {
            (1, _, 0) => match workout::parse_details(data) {
                Some(workout::Workout { start, end, sport, heart }) => self.emit(UiEvent::Workout { start, end, sport, heart }),
                None => self.log(format!("Treino em formato não suportado ({}, versão {}).", id.file_name(), id.version())),
            },
            (1, _, 1) => match workout::parse_summary(data) {
                Some(s) => self.emit(UiEvent::WorkoutSummary {
                    start: s.start,
                    end: s.end,
                    sport: s.sport,
                    sport_code: s.sport_code,
                    active_seconds: s.active_seconds,
                    calories: s.calories,
                    calories_total: s.calories_total,
                    heart_avg: s.heart_avg,
                    heart_max: s.heart_max,
                    heart_min: s.heart_min,
                }),
                None => self.log(format!("Resumo de treino em formato não suportado ({}, versão {}).", id.file_name(), id.version())),
            },
            (0, 0, 1) => self.show_day(id, data),
            (0, 6, 0) => {
                for (timestamp, value) in protocol::manual::spo2(data) {
                    self.emit(UiEvent::Spo2 { timestamp, value });
                }
            }
            (0, 8, 0) => {
                let nights = sleep::parse(data);
                if let (true, Some(sleep::Pending { start, end })) = (nights.is_empty(), sleep::pending(data)) {
                    self.emit(UiEvent::SleepPending { start, end });
                }
                for n in nights {
                    let sleep::Night { start, end, total, awake, light, rem, deep, stages } = n;
                    self.emit(UiEvent::Sleep { start, end, total, awake, light, rem, deep, stages });
                }
            }
            _ => {}
        }
    }

    fn show_day(&mut self, id: FileId, data: &[u8]) {
        let Some(day) = daily::parse(data) else {
            return self.log(format!("Resumo do dia em formato não suportado (versão {}).", id.version()));
        };
        self.emit(UiEvent::Day {
            timestamp: id.timestamp(),
            steps: day.steps,
            active_calories: day.active_calories,
            calories: day.calories,
            standing_hours: day.standing_hours,
            heart_resting: day.heart_resting,
            heart_min: day.heart_min,
            heart_max: day.heart_max,
            heart_avg: day.heart_avg,
            stress_avg: day.stress_avg,
            spo2_avg: day.spo2_avg,
        });
    }

    /// Session logs and the folders of earlier versions. The interface clears its database.
    fn erase(&mut self) -> Result<(), String> {
        self.known = Default::default();
        self.host.erase()
    }

    /// Deletes the session logs. The history stays: the watch no longer has what was confirmed.
    fn clean(&mut self) {
        let cleaned = self.host.erase_logs();
        // the windows drop the log lines in memory
        self.emit(UiEvent::LogsCleared);
        if let Err(error) = cleaned {
            self.log(error);
        }
    }

    /// Hands a file of the watch to the interface, which writes it to the database and only then
    /// asks for the confirmation (`confirm_file`). Nothing is written to disk here: until it is
    /// confirmed, the watch keeps the file.
    fn store(&mut self, id: FileId, data: &[u8]) {
        self.show_file(id, data);
        // the time since the connection tells how long the watch took to answer
        let now = self.host.now();
        let after = self.link.as_ref().map_or(0, |l| now.saturating_duration_since(l.started).as_secs());
        self.log(format!("Arquivo recebido: {} ({} bytes), {after} s depois de conectar.", id.file_name(), data.len()));
        let received_at = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let Some(file) = export::describe(data.to_vec(), received_at) else { return };
        if !file.ready {
            self.log(format!("{} ainda não está pronto no relógio: não vou confirmar, para pedir de novo.", id.file_name()));
        }
        // expected before it is sent, so the answer cannot arrive first
        if let Some(link) = &mut self.link {
            link.awaiting.expect(&file);
        }
        if let Err(error) = self.host.activity_file(&file) {
            self.log(format!("Não consegui entregar {} à interface: {error}", id.file_name()));
        }
    }

    /// Tells the watch the file is safe (8/5), as Gadgetbridge does. The watch then deletes it,
    /// and the official app no longer receives it. Only for a file that was handed to the
    /// interface in this connection and is finished.
    fn confirm_file(&mut self, file_id: &[u8]) -> Result<(), String> {
        let now = self.host.now();
        let link = self.link.as_mut().ok_or("O relógio não está conectado: o arquivo continua nele.")?;
        let id = link.awaiting.take(file_id).ok_or("Este arquivo não está aguardando confirmação.")?;
        let outputs = link.session.as_mut().map(|s| s.acknowledge_file(id, now)).unwrap_or_default();
        if outputs.is_empty() {
            return Err("Não consegui montar a confirmação: o arquivo continua no relógio.".into());
        }
        self.log(format!("Confirmei {} ao relógio.", id.file_name()));
        self.apply(outputs);
        Ok(())
    }

    /// Persists the key only after the watch accepted it.
    fn save(&mut self) {
        let Some(link) = &self.link else { return };
        if let Err(error) = self.host.save_key(&link.saved.clone()) {
            self.log(format!("Não consegui salvar a chave no Keychain: {error}"));
        }
    }

    fn command(&mut self, sent: bool, command: pb::Command) {
        let fields = format!("{command:?}");
        self.host.file_log(&format!("{} {fields}", if sent { ">>" } else { "<<" }));
        self.emit(UiEvent::Command {
            time: self.host.time_text(),
            sent,
            command_type: command.r#type,
            subtype: command.subtype,
            fields,
        });
        if sent {
            return;
        }
        if let Some(system) = command.system {
            if let Some(battery) = system.power.and_then(|p| p.battery) {
                if let Some(level) = battery.level {
                    // 1 = charging, 2/3 = on battery (XiaomiSystemService)
                    let charging = match battery.state {
                        Some(1) => Some(true),
                        Some(2 | 3) => Some(false),
                        _ => None,
                    };
                    self.emit(UiEvent::Battery { level, charging });
                }
            }
            if let Some(state) = system.basic_device_state {
                if let Some(level) = state.battery_level {
                    self.emit(UiEvent::Battery { level, charging: Some(state.is_charging) });
                }
            }
            if let Some(info) = system.device_info {
                self.emit(UiEvent::Device { model: info.model, firmware: info.firmware, serial: info.serial_number });
            }
        }
        if command.r#type == session::TYPE_HEALTH {
            if let Some(stats) = command.health.and_then(|h| h.real_time_stats) {
                self.emit(UiEvent::Stats {
                    steps: stats.steps,
                    calories: stats.calories,
                    heart_rate: stats.heart_rate,
                    standing_hours: stats.standing_hours,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use prost::Message;

    use super::*;
    use crate::protocol::packet::{v2, PacketV2, Parsed};
    use crate::protocol::testing::*;

    const NIGHT: [u8; 7] = [0x00, 0x40, 0x0c, 0x6b, 0xf4, 2, 0b0_01000_00];
    const SPOT: [u8; 7] = [0x00, 0x40, 0x0c, 0x6b, 0xf4, 1, 0b0_00110_00];

    /// Guarda o que a máquina mandou para fora; o tempo só anda quando o teste manda.
    struct Fake {
        now: Instant,
        connects: Vec<u32>,
        closed: Vec<u32>,
        writes: Vec<Vec<u8>>,
        events: Vec<UiEvent>,
        files: Vec<Vec<u8>>,
        saved_keys: usize,
        erased: usize,
        erased_logs: usize,
    }

    impl Host for Fake {
        fn now(&self) -> Instant {
            self.now
        }
        fn time_text(&self) -> String {
            "00:00:00".into()
        }
        fn phone_nonce(&mut self) -> [u8; 16] {
            PHONE
        }
        fn region(&self) -> String {
            "PT".into()
        }
        fn bt_connect(&mut self, id: u32, _: &str) {
            self.connects.push(id);
        }
        fn bt_write(&mut self, _: u32, data: &[u8]) {
            self.writes.push(data.to_vec());
        }
        fn bt_close(&mut self, id: u32) {
            self.closed.push(id);
        }
        fn flush_delay(&mut self) {}
        fn ui(&mut self, event: &UiEvent) {
            self.events.push(event.clone());
        }
        fn activity_file(&mut self, file: &export::ActivityFile) -> Result<(), String> {
            self.files.push(file.file_id.clone());
            Ok(())
        }
        fn file_log(&mut self, _: &str) {}
        fn save_key(&mut self, _: &Saved) -> Result<(), String> {
            self.saved_keys += 1;
            Ok(())
        }
        fn tray_name(&mut self, _: &str) {}
        fn tray_history(&mut self, _: Option<(u32, u32)>, _: Option<(u32, u32)>) {}
        fn erase(&mut self) -> Result<(), String> {
            self.erased += 1;
            Ok(())
        }
        fn erase_logs(&mut self) -> Result<(), String> {
            self.erased_logs += 1;
            Ok(())
        }
    }

    fn worker() -> Worker<Fake> {
        Worker::new(Fake {
            now: Instant::now(),
            connects: vec![],
            closed: vec![],
            writes: vec![],
            events: vec![],
            files: vec![],
            saved_keys: 0,
            erased: 0,
            erased_logs: 0,
        })
    }

    fn connect(w: &mut Worker<Fake>) {
        let saved = Saved { address: "AA:BB:CC:00:12:34".into(), name: "Teste".into(), key: "07".repeat(16) };
        w.handle(Msg::Connect { saved, key: SECRET });
    }

    /// Entrega à máquina algo da conexão mais nova.
    fn radio(w: &mut Worker<Fake>, event: BtEvent) {
        let id = *w.host.connects.last().expect("nenhuma conexão");
        w.handle(Msg::Bt(id, event));
    }

    fn authenticate(w: &mut Worker<Fake>) {
        radio(w, BtEvent::Open);
        for packet in [
            version_reply(3),
            PacketV2 { kind: v2::SESSION_CONFIG, seq: 0, payload: vec![2] }.encode(),
            v2_from_watch(0, 1, nonce_reply().encode_to_vec()),
            v2_from_watch(1, 1, auth_ok().encode_to_vec()),
        ] {
            radio(w, BtEvent::Data(packet));
        }
    }

    fn connected() -> Worker<Fake> {
        let mut w = worker();
        connect(&mut w);
        authenticate(&mut w);
        w
    }

    fn wait(w: &mut Worker<Fake>, time: Duration) {
        w.host.now += time;
        w.tick();
    }

    /// O último estado que a tela recebeu, com o erro.
    fn status(w: &Worker<Fake>) -> (&'static str, Option<String>) {
        w.host.events.iter().rev().find_map(|e| match e { UiEvent::Status { state, error } => Some((*state, error.clone())), _ => None }).expect("nenhum estado")
    }

    /// Os ids que a máquina confirmou ao relógio.
    fn acknowledged(w: &Worker<Fake>) -> Vec<Vec<u8>> {
        w.host
            .writes
            .iter()
            .filter_map(|frame| {
                let Parsed::Packet(p, _) = PacketV2::parse(frame) else { return None };
                if p.kind != v2::DATA || p.payload.get(1) != Some(&v2::OPCODE_ENCRYPTED) {
                    return None;
                }
                let command = pb::Command::decode(&keys().encrypt_ctr(&p.payload[2..])[..]).ok()?;
                command.health?.activity_sync_ack_file_ids
            })
            .collect()
    }

    fn confirm(w: &mut Worker<Fake>, id: &[u8]) -> Result<(), String> {
        let (reply, answer) = channel();
        w.handle(Msg::ConfirmFile { file_id: id.to_vec(), reply });
        answer.recv().unwrap()
    }

    fn deliver(w: &mut Worker<Fake>, id: [u8; 7]) {
        radio(w, BtEvent::Data(file_from_watch(id)));
    }

    #[test]
    fn connecting_authenticates_and_only_then_saves_the_key() {
        let mut w = worker();
        connect(&mut w);
        assert_eq!(status(&w).0, "connecting");
        assert_eq!((w.host.connects.len(), w.host.saved_keys), (1, 0));
        authenticate(&mut w);
        assert_eq!(status(&w).0, "collecting");
        assert_eq!(w.host.saved_keys, 1);
    }

    #[test]
    fn a_channel_that_never_opens_times_out() {
        let mut w = worker();
        connect(&mut w);
        wait(&mut w, CONNECT_TIMEOUT);
        assert!(w.host.closed.is_empty());
        wait(&mut w, Duration::from_secs(1));
        assert_eq!(w.host.closed, [1]);
        let (state, error) = status(&w);
        assert_eq!(state, "disconnected");
        assert!(error.unwrap().contains("Tempo esgotado"));
        // nothing is tried again by itself
        wait(&mut w, COLLECT_PAUSE * 2);
        assert_eq!(w.host.connects.len(), 1);
    }

    #[test]
    fn a_failure_before_the_watch_answers_shows_at_once_and_saves_nothing() {
        let mut w = worker();
        connect(&mut w);
        radio(&mut w, BtEvent::Error("Conexão RFCOMM recusada".into()));
        assert_eq!(status(&w), ("disconnected", Some("Conexão RFCOMM recusada".into())));
        wait(&mut w, COLLECT_PAUSE * 2);
        assert_eq!((w.host.connects.len(), w.host.saved_keys), (1, 0));
    }

    #[test]
    fn a_drop_while_collecting_is_retried_after_the_pause_and_then_given_up() {
        let mut w = connected();
        radio(&mut w, BtEvent::Closed);
        assert_eq!(status(&w).0, "collecting");
        wait(&mut w, COLLECT_PAUSE - Duration::from_secs(1));
        assert_eq!(w.host.connects.len(), 1);
        wait(&mut w, Duration::from_secs(1));
        assert_eq!(w.host.connects.len(), 2);

        // the next attempts fail without the watch answering: they still count
        for attempt in 3..=4 {
            radio(&mut w, BtEvent::Error("sem resposta".into()));
            assert_eq!(status(&w).0, "collecting");
            wait(&mut w, COLLECT_PAUSE);
            assert_eq!(w.host.connects.len(), attempt);
        }
        radio(&mut w, BtEvent::Error("sem resposta".into()));
        assert_eq!(status(&w), ("disconnected", Some("sem resposta".into())));
        wait(&mut w, COLLECT_PAUSE * 2);
        assert_eq!(w.host.connects.len(), 4);
    }

    #[test]
    fn disconnecting_during_the_pause_cancels_the_next_attempt() {
        let mut w = connected();
        radio(&mut w, BtEvent::Closed);
        w.handle(Msg::Disconnect { clean: true });
        assert_eq!(status(&w), ("disconnected", None));
        wait(&mut w, COLLECT_PAUSE * 2);
        assert_eq!(w.host.connects.len(), 1);
    }

    #[test]
    fn only_the_user_disconnect_cleans_the_logs() {
        for (clean, times) in [(true, 1), (false, 0)] {
            let mut w = connected();
            w.handle(Msg::Disconnect { clean });
            assert_eq!(w.host.closed, [1]);
            assert_eq!(w.host.erased_logs, times);
            assert_eq!(w.host.events.iter().filter(|e| matches!(e, UiEvent::LogsCleared)).count(), times);
        }
    }

    #[test]
    fn late_events_of_an_old_connection_are_ignored() {
        let mut w = connected();
        connect(&mut w);
        assert_eq!(w.host.closed, [1]);
        w.handle(Msg::Bt(1, BtEvent::Error("da conexão antiga".into())));
        assert_eq!(status(&w).0, "connecting");
    }

    #[test]
    fn a_file_goes_to_the_interface_and_is_acknowledged_only_when_it_asks() {
        let mut w = connected();
        deliver(&mut w, SPOT);
        assert_eq!(w.host.files, [SPOT.to_vec()]);
        assert!(acknowledged(&w).is_empty());
        assert_eq!(confirm(&mut w, &SPOT), Ok(()));
        assert_eq!(acknowledged(&w), [SPOT.to_vec()]);
        // only once
        assert!(confirm(&mut w, &SPOT).is_err());
        assert_eq!(acknowledged(&w).len(), 1);
    }

    #[test]
    fn what_was_not_delivered_cannot_be_confirmed() {
        let mut w = connected();
        assert!(confirm(&mut w, &SPOT).unwrap_err().contains("não está aguardando"));
        assert!(acknowledged(&w).is_empty());
    }

    /// The interface was still saving when the link dropped.
    #[test]
    fn a_drop_between_delivery_and_confirmation_leaves_the_file_on_the_watch() {
        let mut w = connected();
        deliver(&mut w, SPOT);
        radio(&mut w, BtEvent::Closed);
        assert!(confirm(&mut w, &SPOT).unwrap_err().contains("continua nele"));

        // a new connection does not inherit what the old one delivered
        wait(&mut w, COLLECT_PAUSE);
        authenticate(&mut w);
        assert!(confirm(&mut w, &SPOT).is_err());
        assert!(acknowledged(&w).is_empty());
    }

    #[test]
    fn a_night_that_is_not_finished_is_delivered_but_cannot_be_confirmed() {
        let mut w = connected();
        deliver(&mut w, NIGHT);
        assert_eq!(w.host.files, [NIGHT.to_vec()]);
        assert!(confirm(&mut w, &NIGHT).is_err());
        assert!(acknowledged(&w).is_empty());
    }

    /// Conectado e com a busca de sono e SpO2 já encerrada: dá para enviar mostradores.
    fn idle() -> Worker<Fake> {
        let mut w = connected();
        w.collecting = None;
        w
    }

    /// O envio de um mostrador fictício, já aceito pelo worker.
    fn sending_face() -> Worker<Fake> {
        let mut bytes = vec![0; 0x250];
        bytes[..4].copy_from_slice(&[0x5a, 0xa5, 0x34, 0x12]);
        bytes[0x28..0x34].copy_from_slice(b"123456789012");
        bytes[0x68..0x6c].copy_from_slice(b"Test");
        let mut w = idle();
        let (reply, answer) = channel();
        w.handle(Msg::InstallFace { bytes, reply });
        answer.recv().unwrap().unwrap();
        w
    }

    fn failed_upload(w: &Worker<Fake>) -> Option<(String, String)> {
        w.host.events.iter().find_map(|e| match e {
            UiEvent::Upload { state: "failed", name, message, .. } => Some((name.clone(), message.clone().unwrap_or_default())),
            _ => None,
        })
    }

    #[test]
    fn a_send_failure_during_an_upload_says_the_watch_may_be_full() {
        let mut w = sending_face();
        radio(&mut w, BtEvent::Error("Falha ao enviar dados (0xe00002e7)".into()));
        let (name, message) = failed_upload(&w).expect("o envio deveria falhar");
        assert_eq!(name, "Test");
        assert!(message.contains("sem espaço"), "{message}");
        assert_eq!(status(&w), ("disconnected", Some(message)));
    }

    #[test]
    fn a_send_failure_outside_an_upload_keeps_its_own_message() {
        let mut w = idle();
        radio(&mut w, BtEvent::Error("Falha ao enviar dados (0xe00002e7)".into()));
        assert_eq!(status(&w), ("disconnected", Some("Falha ao enviar dados (0xe00002e7)".into())));
        assert!(failed_upload(&w).is_none());
    }

    #[test]
    fn a_face_is_not_sent_while_searching_or_without_a_connection() {
        let send = |w: &mut Worker<Fake>| {
            let (reply, answer) = channel();
            w.handle(Msg::InstallFace { bytes: vec![0; 16], reply });
            answer.recv().unwrap().unwrap_err()
        };
        assert!(send(&mut worker()).contains("não está conectado"));
        assert!(send(&mut connected()).contains("sincronização"));
    }

    #[test]
    fn erasing_forgets_what_the_interface_had_told() {
        let mut w = worker();
        w.handle(Msg::Remember(data::Known { has_spo2: true, ..Default::default() }));
        let (reply, answer) = channel();
        w.handle(Msg::Erase(reply));
        assert_eq!(answer.recv().unwrap(), Ok(()));
        assert!(!w.known.has_spo2);
        assert_eq!(w.host.erased, 1);
    }
}
