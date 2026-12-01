pub mod alarms;
mod data;
pub mod bt;
pub mod popover;
pub mod protocol;
pub mod summary;
mod tray;
pub mod xiaomi;

use std::fs::File;
use std::io::Write;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use bt::BtEvent;
use protocol::activity::FileId;
use protocol::crypto::parse_auth_key;
use protocol::schedule::Schedule;
use protocol::{daily, pb, sleep};
use protocol::session::{self, hex, Output, Phase, Session};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const KEYCHAIN_SERVICE: &str = "local.relogiomac";
const KEYCHAIN_ACCOUNT: &str = "watch";

/// The only data persisted, in the macOS Keychain.
#[derive(Serialize, Deserialize, Clone)]
struct Saved {
    address: String,
    name: String,
    key: String,
}

fn keychain() -> keyring::Result<keyring::Entry> {
    keyring::Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_ACCOUNT)
}

fn load_saved() -> Option<Saved> {
    serde_json::from_str(&keychain().ok()?.get_password().ok()?).ok()
}

#[derive(Serialize, Clone)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum UiEvent {
    Found { address: String, name: String },
    ScanDone { error: Option<String> },
    Status { state: &'static str, error: Option<String> },
    Log { time: String, text: String },
    Command { time: String, sent: bool, command_type: u32, subtype: Option<u32>, fields: String },
    Battery { level: u32, charging: Option<bool> },
    Sleep { start: u32, end: u32, total: u32, awake: u32, light: u32, rem: u32, deep: u32, stages: Vec<(u8, u16)> },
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
    /// Old data was deleted: everything from before `before` and the log.
    Pruned { before: u32 },
    /// A file arrived after "Atualizar agora".
    Updated,
    /// A measurement taken on the watch, outside the daily summary.
    Spo2 { timestamp: u32, value: u32 },
    Stats { steps: Option<u32>, calories: Option<u32>, heart_rate: Option<u32>, standing_hours: Option<u32> },
    Alarm { id: String, rule_id: String, metric: alarms::Metric, message: String, timestamp: u64 },
}

enum Msg {
    Bt(u32, BtEvent),
    Connect { saved: Saved, key: [u8; 16] },
    /// `clean` also deletes the logs and the old data: it is the user's "Desconectar".
    Disconnect { clean: bool },
    /// "Atualizar agora": reconnect to get what is new.
    Refresh,
    Note(String),
    ShowSaved,
    /// Erase what was kept about the watch, and answer how it went.
    Erase(Sender<Result<(), String>>),
}

struct Commands(Mutex<Sender<Msg>>);

struct Link {
    id: u32,
    saved: Saved,
    key: [u8; 16],
    /// `None` until the RFCOMM channel opens.
    session: Option<Session>,
    started: Instant,
    /// A periodic reconnection: the windows keep showing the watch as connected.
    quiet: bool,
}

struct Worker {
    app: AppHandle,
    log: Option<File>,
    link: Option<Link>,
    last_id: u32,
    /// Saved files are being read again: old readings must not fire alarms.
    replaying: bool,
    schedule: Schedule,
    /// A reconnection that failed and will be tried again at this time.
    retry: Option<(Instant, Saved, [u8; 16])>,
    /// The user asked: the next connection brings today's totals, however recent they are.
    update_totals: bool,
    /// "Atualizar agora" is waiting: say so when a file arrives.
    confirm_update: bool,
}

/// The pause between closing the channel and opening it again.
const RECONNECT_PAUSE: Duration = Duration::from_millis(500);

fn now_text() -> String {
    chrono::Local::now().format("%H:%M:%S%.3f").to_string()
}

impl Worker {
    fn emit(&self, event: UiEvent) {
        if let Some(tray) = self.app.try_state::<tray::Tray>() {
            tray.apply(&self.app, &event);
        }
        if let (false, Some(alarms)) = (self.replaying, self.app.try_state::<alarms::Alarms>()) {
            alarms.apply(&self.app, &event);
        }
        let _ = self.app.emit("relogio", event);
    }

    fn file_log(&mut self, text: &str) {
        if let Some(file) = &mut self.log {
            let _ = writeln!(file, "{} {text}", now_text());
        }
    }

    fn log(&mut self, text: impl Into<String>) {
        let text = text.into();
        self.file_log(&text);
        self.emit(UiEvent::Log { time: now_text(), text });
    }

    fn status(&self, state: &'static str, error: Option<String>) {
        self.emit(UiEvent::Status { state, error });
    }

    fn close(&mut self, error: Option<String>) {
        if let Some(link) = self.link.take() {
            bt::close(link.id);
            // a reconnection that failed is tried again before the user hears of an error
            let reconnecting = link.quiet && !link.session.as_ref().is_some_and(Session::is_authenticated);
            if let (true, Some(error)) = (reconnecting, &error) {
                if let Some(wait) = self.schedule.retry_after() {
                    let notice = format!("Não consegui reconectar; tento de novo em {} s.", wait.as_secs());
                    self.log(format!("{notice} {error}"));
                    self.retry = Some((Instant::now() + wait, link.saved, link.key));
                    return self.status("negotiating", Some(notice));
                }
            }
        }
        match &error {
            Some(message) => self.log(format!("Erro: {message}")),
            None => self.log("Desconectado."),
        }
        self.status("disconnected", error);
    }

    fn run(mut self, inbox: Receiver<Msg>) {
        loop {
            match inbox.recv_timeout(Duration::from_millis(250)) {
                Ok(msg) => self.handle(msg),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            self.tick();
        }
    }

    fn tick(&mut self) {
        if self.retry.as_ref().is_some_and(|(at, ..)| Instant::now() >= *at) {
            self.retry_now();
        }
        let Some(link) = &mut self.link else { return };
        match &mut link.session {
            Some(session) => {
                let outputs = session.tick(Instant::now());
                self.apply(outputs);
                let session = self.link.as_ref().and_then(|l| l.session.as_ref());
                if session.is_some_and(|s| s.refresh_due(&mut self.schedule, Instant::now())) {
                    self.refresh();
                }
            }
            None if link.started.elapsed() > CONNECT_TIMEOUT => self.close(Some(
                "Tempo esgotado ao abrir a conexão. Confira se o relógio está perto e se o Bluetooth do celular está desligado.".into(),
            )),
            None => {}
        }
    }

    /// Stops the live readings before the channel closes.
    fn stop_session(&mut self) {
        let Some(session) = self.link.as_mut().and_then(|l| l.session.as_mut()) else { return };
        let outputs = session.stop(Instant::now());
        self.apply(outputs);
        // let the stop request leave before the channel closes
        thread::sleep(Duration::from_millis(300));
    }

    fn open(&mut self, saved: Saved, key: [u8; 16], quiet: bool) {
        self.last_id += 1;
        let id = self.last_id;
        bt::connect(id, &saved.address);
        self.link = Some(Link { id, saved, key, session: None, started: Instant::now(), quiet });
    }

    fn retry_now(&mut self) {
        if let Some((_, saved, key)) = self.retry.take() {
            self.log("Tentando reconectar...");
            self.open(saved, key, true);
        }
    }

    /// Connects again to fetch what is new, without clearing the screen.
    fn refresh(&mut self) {
        if self.link.is_none() {
            return;
        }
        self.log("Reconectando para buscar dados novos...");
        self.stop_session();
        let Some(old) = self.link.take() else { return };
        bt::close(old.id);
        thread::sleep(RECONNECT_PAUSE);
        self.open(old.saved, old.key, true);
    }

    fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Connect { saved, key } => {
                self.update_totals = true;
                self.confirm_update = false;
                self.schedule = Schedule::default();
                self.retry = None;
                if let Some(old) = self.link.take() {
                    bt::close(old.id);
                }
                self.log(format!("Conectando a {} ({})...", saved.name, saved.address));
                if let Some(tray) = self.app.try_state::<tray::Tray>() {
                    tray.set_name(&saved.name);
                }
                self.status("connecting", None);
                self.open(saved, key, false);
            }
            Msg::Refresh => {
                self.confirm_update = true;
                // a new round of reconnections for whatever is still missing
                self.schedule = Schedule::default();
                let session = self.link.as_ref().and_then(|l| l.session.as_ref());
                // one file per connection: what is missing comes before newer totals
                self.update_totals = !session.is_some_and(|s| s.missing().essential);
                if session.is_some_and(Session::is_authenticated) {
                    self.refresh();
                } else {
                    self.retry_now();
                }
            }
            Msg::Note(text) => self.log(text),
            Msg::ShowSaved => self.show_saved(),
            // handled here, after any pending disconnection, so nothing writes while erasing
            Msg::Erase(reply) => {
                let _ = reply.send(self.erase());
            }
            Msg::Disconnect { clean } => {
                if self.link.is_some() || self.retry.is_some() {
                    self.retry = None;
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
                        let nonce: [u8; 16] = rand::random();
                        let region = sys_locale::get_locale()
                            .and_then(|l| l.get(..2).map(str::to_uppercase))
                            .unwrap_or_else(|| "PT".into());
                        let mut new = Session::new(link.key, nonce, region);
                        if let Ok(dir) = self.app.path().app_data_dir() {
                            // looking from far enough ahead, the saved totals are already old
                            let ahead = if std::mem::take(&mut self.update_totals) { data::SUMMARY_MAX_AGE * 2 } else { Duration::ZERO };
                            new.set_saved_files(data::saved_files(&dir, SystemTime::now() + ahead));
                            new.set_need_spo2(!data::has_spo2(&dir));
                        }
                        new.set_oldest_file(data::oldest_kept(SystemTime::now()));
                        let outputs = new.start(Instant::now());
                        link.session = Some(new);
                        self.log("Canal RFCOMM aberto.");
                        self.apply(outputs);
                    }
                    BtEvent::Data(data) => {
                        let outputs = link.session.as_mut().map(|s| s.receive(&data, Instant::now()));
                        self.log(format!("<< {}", hex(&data)));
                        self.apply(outputs.unwrap_or_default());
                    }
                    BtEvent::Closed => self.close(Some("O relógio encerrou a conexão.".into())),
                    BtEvent::Error(message) => self.close(Some(message)),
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
                    bt::write(id, &data);
                }
                Output::Log(text) => self.log(text),
                Output::File(id, data) => self.store(id, &data),
                Output::Fatal(message) => self.close(Some(message)),
                // a quiet reconnection only reports its end
                Output::Phase(Phase::Negotiating | Phase::Authenticating) if self.link.as_ref().is_some_and(|l| l.quiet) => {}
                Output::Phase(Phase::Negotiating) => self.status("negotiating", None),
                Output::Phase(Phase::Authenticating) => self.status("authenticating", None),
                Output::Phase(Phase::Authenticated) => {
                    self.log("AUTENTICADO.");
                    self.status("authenticated", None);
                    self.schedule.connected();
                    self.save();
                    // what earlier sessions downloaded shows up now, not only on the next start
                    self.show_saved();
                }
                Output::Command { sent, command } => self.command(sent, *command),
            }
        }
    }

    /// Sends a file the app can read to the screen; other files are ignored.
    fn show_file(&mut self, id: FileId, data: &[u8]) {
        match (id.kind(), id.subtype(), id.detail()) {
            (0, 0, 1) => self.show_day(id, data),
            (0, 6, 0) => {
                for (timestamp, value) in protocol::manual::spo2(data) {
                    self.emit(UiEvent::Spo2 { timestamp, value });
                }
            }
            (0, 8, 0) => {
                for n in sleep::parse(data) {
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

    /// Shows the summaries downloaded in earlier sessions.
    fn show_saved(&mut self) {
        // without a watch in the app its history stays on disk, off the screen
        if load_saved().is_none() {
            return;
        }
        let Ok(dir) = self.app.path().app_data_dir() else { return };
        let Ok(entries) = std::fs::read_dir(dir.join("atividade")) else { return };
        self.replaying = true;
        for path in entries.flatten().map(|entry| entry.path()) {
            let Ok(data) = std::fs::read(path) else { continue };
            if let Some(id) = data.get(..7).and_then(|bytes| bytes.try_into().ok()) {
                self.show_file(FileId(id), &data);
            }
        }
        self.replaying = false;
    }

    /// Activity files, session logs and the notification history; the alarm rules stay.
    fn erase(&mut self) -> Result<(), String> {
        let data_dir = self.app.path().app_data_dir().map_err(|e| e.to_string())?;
        let log_dir = self.app.path().app_log_dir().map_err(|e| e.to_string())?;
        self.log = None;
        let erased = data::erase(&data_dir, &log_dir);
        // a new, empty log for whatever happens next
        self.log = open_log(&self.app);
        erased?;
        if let Some(alarms) = self.app.try_state::<alarms::Alarms>() {
            alarms.clear_history()?;
        }
        Ok(())
    }

    /// Deletes the session logs and the data older than `data::KEEP`.
    fn clean(&mut self) {
        let before = data::oldest_kept(SystemTime::now());
        let dirs = self.app.path().app_data_dir().and_then(|data| Ok((data, self.app.path().app_log_dir()?)));
        let (data_dir, log_dir) = match dirs {
            Ok(dirs) => dirs,
            Err(error) => return self.log(format!("Não consegui apagar os dados antigos: {error}")),
        };
        self.log = None;
        let cleaned = data::clean(&data_dir, &log_dir, before);
        // a new, empty log for whatever happens next
        self.log = open_log(&self.app);
        // the windows drop them too, along with the log lines in memory
        self.emit(UiEvent::Pruned { before });
        if let Err(error) = cleaned {
            self.log(error);
        }
    }

    /// Keeps the raw activity file for the readers (and for inspection).
    fn store(&mut self, id: FileId, data: &[u8]) {
        self.show_file(id, data);
        let saved = self.app.path().app_data_dir().map_err(|e| e.to_string()).and_then(|dir| {
            let dir = dir.join("atividade");
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            std::fs::write(dir.join(id.file_name()), data).map_err(|e| e.to_string())
        });
        match saved {
            Ok(()) => {
                self.log(format!("Arquivo salvo: {} ({} bytes).", id.file_name(), data.len()));
                if std::mem::take(&mut self.confirm_update) {
                    self.emit(UiEvent::Updated);
                }
            }
            Err(error) => self.log(format!("Não consegui salvar um arquivo de atividade: {error}")),
        }
    }

    /// Persists the key only after the watch accepted it.
    fn save(&mut self) {
        let Some(link) = &self.link else { return };
        let json = serde_json::to_string(&link.saved).unwrap_or_default();
        if let Err(error) = keychain().and_then(|entry| entry.set_password(&json)) {
            self.log(format!("Não consegui salvar a chave no Keychain: {error}"));
        }
    }

    fn command(&mut self, sent: bool, command: pb::Command) {
        let fields = format!("{command:?}");
        self.file_log(&format!("{} {fields}", if sent { ">>" } else { "<<" }));
        self.emit(UiEvent::Command {
            time: now_text(),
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

fn send(commands: &State<Commands>, msg: Msg) -> Result<(), String> {
    commands.0.lock().map_err(|e| e.to_string())?.send(msg).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_devices() {
    bt::list_paired();
}

#[tauri::command]
fn scan() {
    bt::scan();
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SavedInfo {
    address: String,
    name: String,
}

/// Never returns the key itself to the webview.
#[tauri::command]
fn saved_watch() -> Option<SavedInfo> {
    load_saved().map(|s| SavedInfo { address: s.address, name: s.name })
}

#[tauri::command]
fn forget_key(app: AppHandle, account: State<Account>, tray: State<tray::Tray>) -> Result<(), String> {
    tray.reset();
    tray.set_alert(false);
    // also drop keys fetched from the Xiaomi account in this run
    account.watches.lock().map_err(|e| e.to_string())?.clear();
    match keychain().and_then(|e| e.delete_credential()) {
        Ok(()) | Err(keyring::Error::NoEntry) => {
            let _ = app.emit("relogio-removido", ());
            Ok(())
        }
        Err(error) => Err(error.to_string()),
    }
}

/// Xiaomi login in progress and the keys it returned (memory only).
#[derive(Default)]
struct Account {
    login: Mutex<Option<xiaomi::Login>>,
    watches: Mutex<Vec<xiaomi::Watch>>,
}

/// Opens Xiaomi's login page; the same link is reused while one is pending.
#[tauri::command]
async fn xiaomi_open(account: State<'_, Account>) -> Result<(), String> {
    let pending = account.login.lock().map_err(|e| e.to_string())?.clone();
    let login = match pending {
        Some(login) => login,
        None => {
            let login = tauri::async_runtime::spawn_blocking(xiaomi::start).await.map_err(|e| e.to_string())??;
            *account.login.lock().map_err(|e| e.to_string())? = Some(login.clone());
            login
        }
    };
    xiaomi::open_in_browser(&login)
}

/// Waits for the authorization. Returns the watch names, never the keys.
#[tauri::command]
async fn xiaomi_wait(account: State<'_, Account>, commands: State<'_, Commands>) -> Result<Vec<String>, String> {
    let login = account.login.lock().map_err(|e| e.to_string())?.clone().ok_or("Abra o link da Xiaomi primeiro.")?;
    let log = commands.0.lock().map_err(|e| e.to_string())?.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let note = |text: String| drop(log.send(Msg::Note(format!("Login Xiaomi: {text}"))));
        let result = xiaomi::finish(&login, &note);
        match &result {
            Ok(watches) => note(format!("chave recebida para {} relógio(s).", watches.len())),
            Err(error) => note(format!("falhou. {error}")),
        }
        result
    })
    .await
    .map_err(|e| e.to_string());
    *account.login.lock().map_err(|e| e.to_string())? = None;
    let watches = result??;
    let names = watches.iter().map(|w| w.name.clone()).collect();
    *account.watches.lock().map_err(|e| e.to_string())? = watches;
    Ok(names)
}

/// An empty `key` means "use the one from the Xiaomi login, or the one in the Keychain".
#[tauri::command]
fn connect(commands: State<Commands>, account: State<Account>, address: String, name: String, key: String) -> Result<(), String> {
    let key = if key.trim().is_empty() {
        let fetched = xiaomi::pick(&account.watches.lock().map_err(|e| e.to_string())?, &address, &name).map(|w| w.key.clone());
        fetched
            .or_else(|| load_saved().filter(|s| s.address == address).map(|s| s.key))
            .ok_or("Cole a chave do relógio (não há chave salva para este aparelho).")?
    } else {
        key.trim().to_string()
    };
    let parsed = parse_auth_key(&key)?;
    send(&commands, Msg::Connect { saved: Saved { address, name, key }, key: parsed })
}

#[tauri::command]
fn disconnect(commands: State<Commands>) -> Result<(), String> {
    send(&commands, Msg::Disconnect { clean: true })
}

#[tauri::command]
fn refresh_watch(commands: State<Commands>) -> Result<(), String> {
    send(&commands, Msg::Refresh)
}

/// "Abrir o MiBridge" in the menu bar panel.
#[tauri::command]
fn open_main(app: AppHandle) {
    if let Some(panel) = app.get_webview_window("popover") {
        let _ = panel.hide();
    }
    show_window(&app);
}

/// Permanently deletes the data of the removed watch.
#[tauri::command]
async fn erase_watch_data(app: AppHandle, commands: State<'_, Commands>) -> Result<(), String> {
    let (reply, answer) = std::sync::mpsc::channel();
    send(&commands, Msg::Erase(reply))?;
    tauri::async_runtime::spawn_blocking(move || answer.recv())
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())??;
    app.state::<tray::Tray>().set_alert(false);
    alarms_changed(&app);
    Ok(())
}

#[tauri::command]
fn show_saved(commands: State<Commands>) -> Result<(), String> {
    send(&commands, Msg::ShowSaved)
}

#[tauri::command]
fn alarm_state(alarms: State<alarms::Alarms>) -> alarms::AlarmState {
    alarms.state()
}

/// A janela principal e o painel têm cada um o seu estado: avisa os dois para recarregar.
fn alarms_changed(app: &AppHandle) {
    let _ = app.emit("alarmes", ());
}

#[tauri::command]
fn save_alarm(app: AppHandle, alarms: State<alarms::Alarms>, rule: alarms::Rule) -> Result<(), String> {
    alarms.save_rule(rule)?;
    alarms_changed(&app);
    Ok(())
}

#[tauri::command]
fn delete_alarm(app: AppHandle, alarms: State<alarms::Alarms>, id: String) -> Result<(), String> {
    alarms.delete_rule(&id)?;
    alarms_changed(&app);
    Ok(())
}

#[tauri::command]
fn mark_alarms_read(app: AppHandle, alarms: State<alarms::Alarms>) -> Result<(), String> {
    alarms.mark_read()?;
    app.state::<tray::Tray>().set_alert(false);
    alarms_changed(&app);
    Ok(())
}

#[tauri::command]
fn clear_alarm_history(app: AppHandle, alarms: State<alarms::Alarms>) -> Result<(), String> {
    alarms.clear_history()?;
    app.state::<tray::Tray>().set_alert(false);
    alarms_changed(&app);
    Ok(())
}

#[tauri::command]
fn log_dir(app: AppHandle) -> Result<String, String> {
    Ok(app.path().app_log_dir().map_err(|e| e.to_string())?.display().to_string())
}

fn open_log(app: &AppHandle) -> Option<File> {
    let dir = app.path().app_log_dir().ok()?;
    std::fs::create_dir_all(&dir).ok()?;
    let name = format!("sessao-{}.log", chrono::Local::now().format("%Y%m%d-%H%M%S"));
    File::create(dir.join(name)).ok()
}

/// Native macOS glass behind the (transparent) page; older systems get the classic blur.
fn apply_glass(window: &tauri::WebviewWindow) {
    use window_vibrancy::{apply_liquid_glass, apply_vibrancy, LiquidGlassOptions, NSGlassEffectViewStyle, NSVisualEffectMaterial};

    let options = LiquidGlassOptions::new(NSGlassEffectViewStyle::Regular);
    if let Err(error) = apply_liquid_glass(window, options) {
        eprintln!("Liquid Glass indisponível: {error}");
        if let Err(error) = apply_vibrancy(window, NSVisualEffectMaterial::Sidebar, None, None) {
            eprintln!("Desfoque da janela indisponível: {error}");
        }
    }
}

fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// "Sincronizar" / "Desconectar" in the menu bar.
fn toggle_connection(app: &AppHandle) {
    let commands = app.state::<Commands>();
    if app.state::<tray::Tray>().active() {
        let _ = send(&commands, Msg::Disconnect { clean: true });
        return;
    }
    let saved = load_saved().and_then(|saved| parse_auth_key(&saved.key).ok().map(|key| (saved, key)));
    match saved {
        Some((saved, key)) => drop(send(&commands, Msg::Connect { saved, key })),
        // nothing to connect to yet: the window has the setup
        None => show_window(app),
    }
}

/// Stops the realtime stream before leaving.
fn quit(app: &AppHandle) {
    let _ = send(&app.state::<Commands>(), Msg::Disconnect { clean: false });
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(600));
        app.exit(0);
    });
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        // closing the window keeps the app (and the connection) alive in the menu bar
        .on_window_event(|window, event| {
            match event {
                tauri::WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    let _ = window.hide();
                }
                // the panel closes as soon as something else is clicked
                tauri::WindowEvent::Focused(false) if window.label() == "popover" => popover::hide(window),
                _ => {}
            }
        })
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                apply_glass(&window);
            }
            if let Some(panel) = app.get_webview_window("popover") {
                popover::style(&panel);
            }
            app.manage(popover::HiddenAt::default());
            let (messages, inbox) = channel();
            let (bt_sender, bt_events) = channel();
            bt::init(bt_sender);
            let forward = messages.clone();
            thread::spawn(move || {
                for (id, event) in bt_events {
                    if forward.send(Msg::Bt(id, event)).is_err() {
                        return;
                    }
                }
            });
            // the tray exists before the worker, which feeds it
            app.manage(Commands(Mutex::new(messages)));
            app.manage(alarms::Alarms::load(app.path().app_data_dir().map_err(|e| e.to_string())?.join("alarmes.json")));
            tray::create(app.handle(), load_saved().map(|s| s.name).as_deref())?;
            let handle = app.handle().clone();
            thread::spawn(move || {
                let log = open_log(&handle);
                Worker { app: handle, log, link: None, last_id: 0, replaying: false, schedule: Schedule::default(), retry: None, update_totals: false, confirm_update: false }.run(inbox);
            });
            app.manage(Account::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_devices,
            scan,
            saved_watch,
            forget_key,
            connect,
            disconnect,
            refresh_watch,
            xiaomi_open,
            xiaomi_wait,
            show_saved,
            erase_watch_data,
            open_main,
            log_dir,
            alarm_state,
            save_alarm,
            delete_alarm,
            mark_alarms_read,
            clear_alarm_history
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|app, event| {
            // clicking the Dock icon brings the hidden window back
            if let tauri::RunEvent::Reopen { .. } = event {
                show_window(app);
            }
        });
}
