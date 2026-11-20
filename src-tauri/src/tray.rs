use crate::commands;
use crate::events::{emit, AppEvent};
use crate::AppState;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let pause = MenuItem::with_id(app, "pause", "Pause buffering", true, None::<&str>)?;
    let folder = MenuItem::with_id(app, "folder", "Open clips folder", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&pause, &folder, &settings, &separator, &quit])?;

    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| tauri::Error::AssetNotFound("No application icon for the tray".to_string()))?;

    let pause_item = pause.clone();
    TrayIconBuilder::with_id("main")
        .icon(icon)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "pause" => {
                let paused = app
                    .state::<AppState>()
                    .buffers
                    .lock()
                    .map(|buffers| !buffers.is_paused())
                    .unwrap_or(false);
                if let Ok(mut buffers) = app.state::<AppState>().buffers.lock() {
                    buffers.pause_all(paused);
                }
                let _ = pause_item.set_text(if paused {
                    "Resume buffering"
                } else {
                    "Pause buffering"
                });
            }
            "folder" => {
                if let Err(error) = commands::open_clips_folder_command(app) {
                    emit(app, AppEvent::Error(error.to_string()));
                }
            }
            "settings" => {
                show_main(app);
                emit(app, AppEvent::OpenSettings);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

pub fn setup_close_handler(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let app_handle = app.clone();
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            let minimize = app_handle
                .state::<AppState>()
                .config
                .lock()
                .map(|config| config.minimize_to_tray)
                .unwrap_or(false);
            if minimize {
                api.prevent_close();
                if let Some(window) = app_handle.get_webview_window("main") {
                    let _ = window.hide();
                }
            } else {
                app_handle.exit(0);
            }
        }
    });
}
