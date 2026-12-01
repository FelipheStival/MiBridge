//! The small panel that opens under the menu bar icon.
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, Rect, WebviewWindow, Window};

const GAP: f64 = 6.0;

/// Top left corner of a panel of `width`, centered under the icon and kept on the screen.
/// All values are in the same unit; the icon and the screen are given by their left edge.
pub fn place(icon_x: f64, icon_width: f64, icon_bottom: f64, width: f64, screen_x: f64, screen_width: f64) -> (f64, f64) {
    let centered = icon_x + icon_width / 2.0 - width / 2.0;
    let last = screen_x + screen_width - width - GAP;
    (centered.min(last).max(screen_x + GAP), icon_bottom + GAP)
}

const LABEL: &str = "popover";
/// A click on the icon blurs the open panel first; this keeps that click from reopening it.
const REOPEN_GUARD: Duration = Duration::from_millis(250);

#[derive(Default)]
pub struct HiddenAt(Mutex<Option<Instant>>);

/// Glass with rounded corners behind the panel's transparent page.
pub fn style(window: &WebviewWindow) {
    use window_vibrancy::{apply_liquid_glass, apply_vibrancy, LiquidGlassOptions, NSGlassEffectViewStyle, NSVisualEffectMaterial, NSVisualEffectState};

    const RADIUS: f64 = 18.0;
    let options = LiquidGlassOptions::new(NSGlassEffectViewStyle::Regular).radius(RADIUS);
    if apply_liquid_glass(window, options).is_err() {
        let state = Some(NSVisualEffectState::Active);
        if let Err(error) = apply_vibrancy(window, NSVisualEffectMaterial::Popover, state, Some(RADIUS)) {
            eprintln!("Desfoque do painel indisponível: {error}");
        }
    }
}

pub fn hide(window: &Window) {
    let _ = window.hide();
    if let Ok(mut hidden) = window.state::<HiddenAt>().0.lock() {
        *hidden = Some(Instant::now());
    }
}

/// Opens the panel under the clicked icon, or closes it.
pub fn toggle(app: &AppHandle, icon: &Rect) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(LABEL) else { return Ok(()) };
    if window.is_visible()? {
        return window.hide();
    }
    let just_hidden = app.state::<HiddenAt>().0.lock().is_ok_and(|h| h.is_some_and(|at| at.elapsed() < REOPEN_GUARD));
    if just_hidden {
        return Ok(());
    }
    let scale = window.scale_factor()?;
    let position: PhysicalPosition<f64> = icon.position.to_physical(scale);
    let size: PhysicalSize<f64> = icon.size.to_physical(scale);
    let width = f64::from(window.outer_size()?.width);
    let screen = app.monitor_from_point(position.x, position.y)?.or(window.primary_monitor()?);
    let (screen_x, screen_width) = screen
        .map(|m| (f64::from(m.position().x), f64::from(m.size().width)))
        .unwrap_or((0.0, position.x + width * 2.0));
    let (x, y) = place(position.x, size.width, position.y + size.height, width, screen_x, screen_width);
    window.set_position(PhysicalPosition::new(x, y))?;
    window.show()?;
    window.set_focus()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centers_under_the_icon() {
        assert_eq!(place(1000.0, 40.0, 48.0, 340.0, 0.0, 3000.0), (850.0, 54.0));
    }

    #[test]
    fn stays_inside_the_screen_it_was_clicked_on() {
        assert_eq!(place(2970.0, 30.0, 48.0, 340.0, 0.0, 3000.0).0, 2654.0);
        // a second screen to the left has negative coordinates
        assert_eq!(place(-1910.0, 20.0, 24.0, 340.0, -1920.0, 1920.0).0, -1914.0);
    }
}
