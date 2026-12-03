//! O Bluetooth como módulo nativo: um plugin do Tauri com os comandos `plugin:bluetooth|…`,
//! usado em JavaScript por `watchService` e `xiaomiService`. Aqui ficam a conexão, a
//! chave do relógio (Keychain e memória) e o `Worker` que conduz a sessão. A interface recebe os
//! eventos `relogio` e `activity-file` e responde com `confirm_file`.

use std::fs::File;
use std::io::Write;
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Emitter, Manager, State, Wry};

use crate::bt;
use crate::protocol::crypto::parse_auth_key;
use crate::worker::{Host, Msg, Saved, UiEvent, Worker};
use crate::{data, export, tray, xiaomi};

const KEYCHAIN_SERVICE: &str = "local.relogiomac";
const KEYCHAIN_ACCOUNT: &str = "watch";

fn keychain() -> keyring::Result<keyring::Entry> {
    keyring::Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_ACCOUNT)
}

fn load_saved() -> Option<Saved> {
    serde_json::from_str(&keychain().ok()?.get_password().ok()?).ok()
}

struct Commands(Mutex<Sender<Msg>>);

/// O sistema de verdade por trás da máquina da conexão.
struct MacHost {
    app: AppHandle,
    log: Option<File>,
}

impl Host for MacHost {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn time_text(&self) -> String {
        chrono::Local::now().format("%H:%M:%S%.3f").to_string()
    }

    fn phone_nonce(&mut self) -> [u8; 16] {
        rand::random()
    }

    fn region(&self) -> String {
        sys_locale::get_locale().and_then(|l| l.get(..2).map(str::to_uppercase)).unwrap_or_else(|| "PT".into())
    }

    fn bt_connect(&mut self, id: u32, address: &str) {
        bt::connect(id, address);
    }

    fn bt_write(&mut self, id: u32, data: &[u8]) {
        bt::write(id, data);
    }

    fn bt_close(&mut self, id: u32) {
        bt::close(id);
    }

    fn flush_delay(&mut self) {
        thread::sleep(Duration::from_millis(300));
    }

    fn ui(&mut self, event: &UiEvent) {
        if let Some(tray) = self.app.try_state::<tray::Tray>() {
            tray.apply(&self.app, event);
        }
        let _ = self.app.emit("relogio", event);
    }

    fn activity_file(&mut self, file: &export::ActivityFile) -> Result<(), String> {
        self.app.emit("activity-file", file).map_err(|e| e.to_string())
    }

    fn file_log(&mut self, text: &str) {
        let time = self.time_text();
        if let Some(file) = &mut self.log {
            let _ = writeln!(file, "{time} {text}");
        }
    }

    fn save_key(&mut self, saved: &Saved) -> Result<(), String> {
        let json = serde_json::to_string(saved).unwrap_or_default();
        keychain().and_then(|entry| entry.set_password(&json)).map_err(|e| e.to_string())
    }

    fn tray_name(&mut self, name: &str) {
        if let Some(tray) = self.app.try_state::<tray::Tray>() {
            tray.set_name(name);
        }
    }

    fn tray_history(&mut self, day: Option<(u32, u32)>, night: Option<(u32, u32)>) {
        if let Some(tray) = self.app.try_state::<tray::Tray>() {
            tray.history(day, night);
        }
    }

    fn erase(&mut self) -> Result<(), String> {
        let data_dir = self.app.path().app_data_dir().map_err(|e| e.to_string())?;
        let log_dir = self.app.path().app_log_dir().map_err(|e| e.to_string())?;
        self.log = None;
        let erased = data::erase(&data_dir, &log_dir);
        // a new, empty log for whatever happens next
        self.log = open_log(&self.app);
        erased
    }

    fn erase_logs(&mut self) -> Result<(), String> {
        let log_dir = self.app.path().app_log_dir().map_err(|e| format!("Não consegui apagar os logs: {e}"))?;
        self.log = None;
        let cleaned = data::erase_logs(&log_dir);
        self.log = open_log(&self.app);
        cleaned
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

/// Permanently deletes the data of the removed watch.
#[tauri::command]
async fn erase_watch_data(commands: State<'_, Commands>) -> Result<(), String> {
    let (reply, answer) = std::sync::mpsc::channel();
    send(&commands, Msg::Erase(reply))?;
    tauri::async_runtime::spawn_blocking(move || answer.recv())
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())??;
    Ok(())
}

/// The interface wrote the file to the database: confirm it to the watch.
#[tauri::command]
async fn confirm_file(file_id: Vec<u8>, commands: State<'_, Commands>) -> Result<(), String> {
    let (reply, answer) = std::sync::mpsc::channel();
    send(&commands, Msg::ConfirmFile { file_id, reply })?;
    tauri::async_runtime::spawn_blocking(move || answer.recv()).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?
}

/// Sends a face to the watch (progress on the `relogio` event, `upload`).
#[tauri::command]
async fn install_watchface(bin: Vec<u8>, commands: State<'_, Commands>) -> Result<(), String> {
    let (reply, answer) = std::sync::mpsc::channel();
    send(&commands, Msg::InstallFace { bytes: bin, reply })?;
    tauri::async_runtime::spawn_blocking(move || answer.recv()).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())??;
    Ok(())
}

/// Asks the watch for its faces; the list comes on the `relogio` event (`faces`).
#[tauri::command]
async fn list_watchfaces(commands: State<'_, Commands>) -> Result<(), String> {
    let (reply, answer) = std::sync::mpsc::channel();
    send(&commands, Msg::ListFaces(reply))?;
    tauri::async_runtime::spawn_blocking(move || answer.recv()).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())??;
    Ok(())
}

/// Deletes a face from the watch (the list is refreshed afterwards).
#[tauri::command]
async fn delete_watchface(id: String, commands: State<'_, Commands>) -> Result<(), String> {
    let (reply, answer) = std::sync::mpsc::channel();
    send(&commands, Msg::DeleteFace { id, reply })?;
    tauri::async_runtime::spawn_blocking(move || answer.recv()).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())??;
    Ok(())
}

/// What the interface has in its database. It says so on opening and after every change.
#[tauri::command]
fn remember(commands: State<Commands>, known: data::Known) -> Result<(), String> {
    send(&commands, Msg::Remember(known))
}

fn open_log(app: &AppHandle) -> Option<File> {
    let dir = app.path().app_log_dir().ok()?;
    std::fs::create_dir_all(&dir).ok()?;
    let name = format!("sessao-{}.log", chrono::Local::now().format("%Y%m%d-%H%M%S"));
    File::create(dir.join(name)).ok()
}

/// "Sincronizar" / "Desconectar" in the menu bar.
pub(crate) fn toggle_connection(app: &AppHandle) {
    let commands = app.state::<Commands>();
    if app.state::<tray::Tray>().active() {
        let _ = send(&commands, Msg::Disconnect { clean: true });
        return;
    }
    let saved = load_saved().and_then(|saved| parse_auth_key(&saved.key).ok().map(|key| (saved, key)));
    match saved {
        Some((saved, key)) => drop(send(&commands, Msg::Connect { saved, key })),
        // nothing to connect to yet: the window has the setup
        None => crate::show_window(app),
    }
}

/// Há uma conexão salva? O nome aparece na barra de menus antes de conectar.
pub(crate) fn saved_name() -> Option<String> {
    load_saved().map(|s| s.name)
}

/// Antes de sair do app: para a leitura ao vivo.
pub(crate) fn stop(app: &AppHandle) {
    let _ = send(&app.state::<Commands>(), Msg::Disconnect { clean: false });
}

pub fn init() -> TauriPlugin<Wry> {
    Builder::new("bluetooth")
        .setup(|app, _| {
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
            app.manage(Commands(Mutex::new(messages)));
            app.manage(Account::default());
            let handle = app.clone();
            thread::spawn(move || {
                let log = open_log(&handle);
                Worker::new(MacHost { app: handle, log }).run(inbox);
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_devices,
            scan,
            saved_watch,
            forget_key,
            connect,
            disconnect,
            xiaomi_open,
            xiaomi_wait,
            remember,
            erase_watch_data,
            list_watchfaces,
            install_watchface,
            delete_watchface,
            confirm_file
        ])
        .build()
}
