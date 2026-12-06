#![cfg(desktop)]

use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, PhysicalPosition, Runtime};

pub const TRAY_ID: &str = "agentmeter-tray";

pub fn setup_tray<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let toggle_item = MenuItem::with_id(app, "toggle", "Show / Hide HUD (⌘⇧M)", true, None::<&str>)?;
    let mini_item = MenuItem::with_id(app, "mini_hud", "Toggle Mini Floating Bar", true, None::<&str>)?;
    let refresh_item = MenuItem::with_id(app, "refresh", "Refresh Telemetry Now", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit AgentMeter", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle_item, &mini_item, &refresh_item, &quit_item])?;

    let icon = Image::from_bytes(include_bytes!("../icons/tray-icon.png"))?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("AgentMeter — Antigravity & Codex Telemetry")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => toggle_popover_window(app, None),
            "mini_hud" => {
                let _ = toggle_mini_hud_window(app);
            }
            "refresh" => {
                let app_handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Some(state) = app_handle.try_state::<crate::state::AppState>() {
                        let (snap, new_alerts) = state.refresh_local().await;
                        update_tray_summary(&app_handle, &snap.tray_summary_text);
                        crate::notify_alerts(&app_handle, &new_alerts);
                    }
                });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } = event
            {
                toggle_popover_window(tray.app_handle(), Some(rect));
            }
        })
        .build(app)?;

    Ok(())
}

pub fn update_tray_summary<R: Runtime>(app: &AppHandle<R>, summary: &str) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        #[cfg(target_os = "macos")]
        {
            let _ = tray.set_title(Some(format!(" {}", summary)));
        }
        let _ = tray.set_tooltip(Some(format!("AgentMeter · {}", summary)));
    }
}

pub fn toggle_mini_hud_window<R: Runtime>(app: &AppHandle<R>) -> bool {
    let Some(win) = app.get_webview_window("mini-hud") else {
        return false;
    };
    if win.is_visible().unwrap_or(false) {
        let _ = win.hide();
        false
    } else {
        let _ = win.show();
        let _ = win.set_focus();
        true
    }
}

pub fn show_main_hud_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.set_focus();
    }
}

pub fn toggle_popover_window<R: Runtime>(app: &AppHandle<R>, tray_rect: Option<tauri::Rect>) {
    let Some(win) = app.get_webview_window("main") else {
        return;
    };

    if win.is_visible().unwrap_or(false) {
        let _ = win.hide();
        return;
    }

    if let Some(rect) = tray_rect {
        if let Ok(win_size) = win.outer_size() {
            let (tx, ty) = match rect.position {
                tauri::Position::Physical(p) => (p.x, p.y),
                tauri::Position::Logical(l) => (l.x as i32, l.y as i32),
            };
            let (tw, th) = match rect.size {
                tauri::Size::Physical(s) => (s.width as i32, s.height as i32),
                tauri::Size::Logical(l) => (l.width as i32, l.height as i32),
            };

            let x = (tx + tw / 2 - (win_size.width as i32) / 2).max(12);
            #[cfg(target_os = "macos")]
            let y = ty + th + 6;
            #[cfg(not(target_os = "macos"))]
            let y = if ty > (win_size.height as i32) + 24 {
                ty - (win_size.height as i32) - 8
            } else {
                ty + th + 8
            };

            let _ = win.set_position(PhysicalPosition::new(x, y));
        }
    }

    let _ = win.show();
    let _ = win.set_focus();
}
