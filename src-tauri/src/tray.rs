//! The menu bar item: the icon that opens the panel, its menu with the readings, and the
//! low battery notification.
use std::sync::Mutex;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::summary::Summary;
use crate::worker::UiEvent;

pub struct Tray {
    summary: Mutex<Summary>,
    lines: Vec<MenuItem<tauri::Wry>>,
    action: MenuItem<tauri::Wry>,
    icon: TrayIcon<tauri::Wry>,
}

fn action_label(summary: &Summary) -> &'static str {
    if summary.connected() || summary.busy() {
        "Desconectar"
    } else {
        "Sincronizar"
    }
}

pub fn create(app: &AppHandle, name: Option<&str>) -> tauri::Result<()> {
    let mut summary = Summary::default();
    if let Some(name) = name {
        summary.set_name(name);
    }
    let lines = summary
        .lines()
        .iter()
        .enumerate()
        .map(|(i, text)| MenuItem::with_id(app, format!("line{i}"), text, true, None::<&str>))
        .collect::<tauri::Result<Vec<_>>>()?;
    let action = MenuItem::with_id(app, "action", action_label(&summary), true, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", "Abrir o MiBridge", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
    let first = PredefinedMenuItem::separator(app)?;
    let second = PredefinedMenuItem::separator(app)?;
    let menu = Menu::new(app)?;
    for line in &lines {
        menu.append(line)?;
    }
    menu.append_items(&[&first, &action, &open, &second, &quit])?;

    let icon = TrayIconBuilder::with_id("chronos")
        // a template image follows the light or dark menu bar
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .tooltip("MiBridge")
        .menu(&menu)
        // left click opens the panel; the menu stays on the right click
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|icon, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, rect, .. } = event {
                if let Err(error) = crate::popover::toggle(icon.app_handle(), &rect) {
                    eprintln!("Não consegui abrir o painel: {error}");
                }
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "action" => crate::bluetooth::toggle_connection(app),
            "quit" => crate::quit(app),
            // the information lines open the window too
            _ => crate::show_window(app),
        })
        .build(app)?;

    app.manage(Tray { summary: Mutex::new(summary), lines, action, icon });
    Ok(())
}

impl Tray {
    /// Whether there is a connection, finished or in progress.
    pub fn active(&self) -> bool {
        self.summary.lock().map(|s| s.connected() || s.busy()).unwrap_or(false)
    }

    /// Forgets everything, after the watch is removed.
    pub fn reset(&self) {
        self.change(|summary| {
            *summary = Summary::default();
            false
        });
    }

    pub fn set_name(&self, name: &str) {
        self.change(|summary| {
            summary.set_name(name);
            false
        });
    }

    /// Troca o ícone por uma variante com ponto vermelho quando há alarmes não lidos.
    pub fn set_alert(&self, active: bool) {
        if active {
            let _ = self.icon.set_icon(Some(tauri::include_image!("icons/tray-alert.png")));
            let _ = self.icon.set_tooltip(Some("MiBridge — novas notificações"));
        } else {
            let _ = self.icon.set_icon_templated(Some(tauri::include_image!("icons/tray.png")));
            let _ = self.icon.set_tooltip(Some("MiBridge"));
        }
    }

    /// What the interface read from its database, to show before any connection.
    pub fn history(&self, day: Option<(u32, u32)>, night: Option<(u32, u32)>) {
        self.change(|summary| {
            if let Some((time, steps)) = day {
                summary.set_day(time, steps);
            }
            if let Some((start, minutes)) = night {
                summary.set_night(start, minutes);
            }
            false
        });
    }

    /// Mirrors an event of the watch, and warns about a low battery.
    pub fn apply(&self, app: &AppHandle, event: &UiEvent) {
        let warn = self.change(|summary| {
            match *event {
                UiEvent::Status { state, .. } => summary.set_status(state),
                UiEvent::Battery { level, charging } => return summary.set_battery(level, charging),
                UiEvent::Stats { heart_rate: Some(bpm), .. } => summary.set_heart(bpm),
                UiEvent::Day { timestamp, steps: Some(steps), .. } => summary.set_day(timestamp, steps),
                UiEvent::Sleep { start, total, .. } => summary.set_night(start, total),
                _ => {}
            }
            false
        });
        if let (true, UiEvent::Battery { level, .. }) = (warn, event) {
            let sent = app
                .notification()
                .builder()
                .title("Bateria do relógio baixa")
                .body(format!("Restam {level}%. Coloque o relógio para carregar."))
                .show();
            if let Err(error) = sent {
                eprintln!("Não consegui mostrar a notificação: {error}");
            }
        }
    }

    /// Updates the summary and redraws only what changed.
    fn change(&self, edit: impl FnOnce(&mut Summary) -> bool) -> bool {
        // the lock is released before touching the menu, which waits for the main thread
        let (result, before, after) = {
            let Ok(mut summary) = self.summary.lock() else { return false };
            let snapshot = |s: &Summary| (s.lines(), action_label(s));
            let before = snapshot(&summary);
            let result = edit(&mut summary);
            (result, before, snapshot(&summary))
        };
        for ((item, old), new) in self.lines.iter().zip(&before.0).zip(&after.0) {
            if old != new {
                let _ = item.set_text(new);
            }
        }
        if before.1 != after.1 {
            let _ = self.action.set_text(after.1);
        }
        result
    }
}
