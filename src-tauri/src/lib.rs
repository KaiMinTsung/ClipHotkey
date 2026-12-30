pub mod buffer;
pub mod clip;
pub mod config;
pub mod error;
pub mod process;
pub mod stream;
pub mod twitch;

#[cfg(not(test))]
pub mod commands;
#[cfg(not(test))]
pub mod events;
#[cfg(not(test))]
pub mod hotkeys;
#[cfg(not(test))]
pub mod notifications;
#[cfg(not(test))]
pub mod tray;

#[cfg(not(test))]
use buffer::BufferManager;
#[cfg(not(test))]
use config::AppConfig;
#[cfg(not(test))]
use events::{emit, AppEvent};
#[cfg(not(test))]
use std::fs;
#[cfg(not(test))]
use std::path::PathBuf;
#[cfg(not(test))]
use std::sync::Mutex;
#[cfg(not(test))]
use tauri::Manager;

#[cfg(not(test))]
pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub buffers: Mutex<BufferManager>,
    pub config_path: PathBuf,
    pub app_data_dir: PathBuf,
}

#[cfg(not(test))]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_handle = app.handle().clone();
            let app_data_dir = app.path().app_data_dir()?;
            fs::create_dir_all(&app_data_dir)?;

            let config_path = AppConfig::config_path(&app_data_dir);
            let mut config = match AppConfig::load(&config_path) {
                Ok(config) => config,
                Err(error) => {
                    emit(
                        &app_handle,
                        AppEvent::Error(format!(
                            "Could not load settings ({error}). Using defaults."
                        )),
                    );
                    AppConfig::default()
                }
            };
            config.validate()?;
            if let Err(error) = fs::create_dir_all(&config.output_dir) {
                emit(
                    &app_handle,
                    AppEvent::Error(format!(
                        "Could not create the clips folder '{}': {error}",
                        config.output_dir.display()
                    )),
                );
            }
            let _ = config.save(&config_path);

            let hotkey_configs = config.hotkeys.clone();
            let buffers = BufferManager::new(app_handle.clone(), app_data_dir.clone(), &config);

            app.manage(AppState {
                config: Mutex::new(config.clone()),
                buffers: Mutex::new(buffers),
                config_path,
                app_data_dir,
            });

            {
                let state = app.state::<AppState>();
                let mut buffers = state.buffers.lock().map_err(|error| {
                    error::AppError::Other(format!("Buffer manager is unavailable: {error}"))
                })?;
                buffers.sync_channels(&config);
            }

            // A bad or duplicate hotkey must never stop the app from starting.
            match hotkeys::register_all(&app_handle, &hotkey_configs) {
                Ok(warnings) => {
                    for warning in warnings {
                        emit(&app_handle, AppEvent::Error(warning));
                    }
                }
                Err(error) => emit(
                    &app_handle,
                    AppEvent::Error(format!("Could not register hotkeys: {error}")),
                ),
            }

            if config.start_with_system {
                use tauri_plugin_autostart::ManagerExt;
                if let Err(error) = app_handle.autolaunch().enable() {
                    emit(
                        &app_handle,
                        AppEvent::Error(format!("Could not enable autostart: {error}")),
                    );
                }
            }

            tray::setup(&app_handle)?;
            tray::setup_close_handler(&app_handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::update_config,
            commands::update_settings,
            commands::trigger_clip,
            commands::test_dependencies,
            commands::get_status,
            commands::pause_buffering,
            commands::list_hotkeys,
            commands::check_hotkey_conflicts,
            commands::set_hotkey_binding,
            commands::set_hotkey_seconds,
            commands::set_hotkey_enabled,
            commands::add_hotkey,
            commands::remove_hotkey,
            commands::list_clips,
            commands::rename_clip,
            commands::delete_clip,
            commands::open_clips_folder,
            commands::play_clip,
            commands::preview_clip_sound,
            commands::twitch_login,
            commands::twitch_logout,
            commands::twitch_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ClipHotkey");
}
