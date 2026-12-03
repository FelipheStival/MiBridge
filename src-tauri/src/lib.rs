mod bluetooth;
mod data;
pub mod database;
pub mod export;
pub mod bt;
pub mod face;
pub mod popover;
pub mod protocol;
pub mod summary;
mod tray;
mod worker;
pub mod xiaomi;

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager, State};

/// "Abrir o MiBridge" in the menu bar panel.
#[tauri::command]
fn open_main(app: AppHandle) {
    if let Some(panel) = app.get_webview_window("popover") {
        let _ = panel.hide();
    }
    show_window(&app);
}

/// The SQLite database, or why it could not be opened: the app still starts without it.
struct Db(Result<Arc<database::Database>, String>);

/// Runs on a blocking thread: a statement may wait for the disk.
async fn with_database<T: Send + 'static>(db: State<'_, Db>, call: impl FnOnce(&database::Database) -> Result<T, String> + Send + 'static) -> Result<T, String> {
    let database = db.0.clone()?;
    tauri::async_runtime::spawn_blocking(move || call(&database)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn db_query(db: State<'_, Db>, sql: String, params: Vec<serde_json::Value>) -> Result<database::Rows, String> {
    with_database(db, move |database| database.query(&sql, &params)).await
}

#[tauri::command]
async fn db_batch(db: State<'_, Db>, statements: Vec<database::Statement>) -> Result<Vec<database::Rows>, String> {
    with_database(db, move |database| database.batch(&statements)).await
}

/// Where earlier versions kept the faces drawn in the app.
fn faces_dir(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("mostradores"))
}

/// What is kept in folders, for the interface to copy into the database.
#[tauri::command]
async fn export_activity_files(app: AppHandle) -> Result<Vec<export::ActivityFile>, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || export::activity_files(&dir)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn export_saved_faces(app: AppHandle) -> Result<Vec<export::Face>, String> {
    let dir = faces_dir(&app)?;
    tauri::async_runtime::spawn_blocking(move || export::saved_faces(&dir)).await.map_err(|e| e.to_string())?
}

/// Builds the face from the editor. The interface keeps it in the database.
#[tauri::command]
async fn build_watchface(spec: face::compose::Spec) -> Result<Vec<u8>, String> {
    tauri::async_runtime::spawn_blocking(move || face::compose::build(&spec)).await.map_err(|e| e.to_string())?
}

/// The faces that were kept in folders are in the database now.
#[tauri::command]
fn archive_saved_faces(app: AppHandle) -> Result<(), String> {
    export::archive(&faces_dir(&app)?)
}

/// The activity files that were kept in a folder are in the database now.
#[tauri::command]
fn archive_activity_files(app: AppHandle) -> Result<(), String> {
    export::archive(&app.path().app_data_dir().map_err(|e| e.to_string())?.join("atividade"))
}

/// The red dot on the menu bar icon: on while there are unread alarms.
#[tauri::command]
fn set_tray_alert(tray: State<tray::Tray>, active: bool) {
    tray.set_alert(active);
}

#[tauri::command]
fn log_dir(app: AppHandle) -> Result<String, String> {
    Ok(app.path().app_log_dir().map_err(|e| e.to_string())?.display().to_string())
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

/// Stops the realtime stream before leaving.
fn quit(app: &AppHandle) {
    bluetooth::stop(app);
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(600));
        app.exit(0);
    });
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(bluetooth::init())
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
            // the plugin is already running: its worker feeds the tray as soon as it exists
            tray::create(app.handle(), bluetooth::saved_name().as_deref())?;
            let database = app.path().app_data_dir().map_err(|e| e.to_string()).and_then(|dir| database::Database::open(&dir.join("mibridge.db")));
            app.manage(Db(database.map(Arc::new)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            build_watchface,
            archive_saved_faces,
            archive_activity_files,
            open_main,
            log_dir,
            set_tray_alert,
            db_query,
            db_batch,
            export_activity_files,
            export_saved_faces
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
