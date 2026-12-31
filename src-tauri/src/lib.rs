pub mod core;

#[cfg(feature = "desktop")]
mod commands;
#[cfg(feature = "desktop")]
mod hotkey;
#[cfg(feature = "desktop")]
mod platform;
#[cfg(feature = "desktop")]
mod updates;

#[cfg(feature = "desktop")]
use crate::core::config::AppConfig;
#[cfg(feature = "desktop")]
use crate::core::translator::TranslatorEngine;
#[cfg(feature = "desktop")]
use std::sync::atomic::{AtomicBool, AtomicI32};
#[cfg(feature = "desktop")]
use std::sync::{Arc, Mutex};
#[cfg(feature = "desktop")]
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
#[cfg(feature = "desktop")]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
#[cfg(feature = "desktop")]
use tauri::{Emitter, Manager};

#[cfg(feature = "desktop")]
pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub translator: TranslatorEngine,
    pub saved_hwnd: Mutex<isize>,
    pub saved_clipboard: Mutex<Option<String>>,
    pub paused: AtomicBool,
    pub initial_view_pending: AtomicBool,
    pub hold_first_window: AtomicBool,
    pub translation_activity: tokio::sync::RwLock<()>,
    pub last_hotkey: Mutex<String>,
    pub last_replace_hotkey: Mutex<String>,
    pub hotkey_error: Mutex<Option<String>>,
    pub last_window_height: AtomicI32,
}

#[cfg(feature = "desktop")]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_cfg = AppConfig::load();
    platform::repair_launch_at_startup_if_needed(initial_cfg.launch_at_startup);
    let initial_hotkey = initial_cfg.hotkey.clone();
    let initial_replace_hotkey = initial_cfg.replace_hotkey.clone();

    let initial_provider = initial_cfg.provider.clone();

    let state = Arc::new(AppState {
        config: Mutex::new(initial_cfg),
        translator: TranslatorEngine::new(),
        saved_hwnd: Mutex::new(0),
        saved_clipboard: Mutex::new(None),
        paused: AtomicBool::new(false),
        initial_view_pending: AtomicBool::new(true),
        hold_first_window: AtomicBool::new(false),
        translation_activity: tokio::sync::RwLock::new(()),
        last_hotkey: Mutex::new(String::new()),
        last_replace_hotkey: Mutex::new(String::new()),
        hotkey_error: Mutex::new(None),
        last_window_height: AtomicI32::new(0),
    });

    let shortcut_state = Arc::clone(&state);

    tauri::Builder::default()
        .manage(state)
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
                let _ = win.emit("open-view", "translate");
            }
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        hotkey::handle_shortcut_pressed(app, &shortcut_state, shortcut);
                    }
                })
                .build(),
        )
        .manage(updates::Updates::default())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .setup(move |app| {
            let handle = app.handle().clone();

            let tray_lang = app.state::<Arc<AppState>>().config.lock().unwrap().ui_lang.clone();
            let (lbl_open, lbl_settings, lbl_pause, lbl_resume, lbl_quit, lbl_tip) = match tray_lang.as_str() {
                "en" => ("Open Translator", "Settings", "Pause Shortcut", "Resume Shortcut", "Quit", "Werger — Smart Translator"),
                "ckb" => ("کردنەوەی وەرگێڕ", "ڕێکخستن", "وەستاندنی کاتی شۆرتکەت", "چالاککردنەوەی شۆرتکەت", "دەرچوون", "Werger — وەرگێڕی زیرەک"),
                "ku" => ("Wergerê veke", "Mîheng", "Kurterêyê rawestîne", "Kurterêyê çalak bike", "Derkeve", "Werger — Wergêrê jîr"),
                _ => ("باز کردن مترجم", "تنظیمات", "توقف موقت شورتکات", "فعال‌سازی دوباره شورتکات", "خروج", "Werger — مترجم هوشمند"),
            };

            let open_item = MenuItem::with_id(app, "open", lbl_open, true, None::<&str>)?;
            let settings_item = MenuItem::with_id(app, "settings", lbl_settings, true, None::<&str>)?;
            let pause_item = MenuItem::with_id(app, "pause", lbl_pause, true, None::<&str>)?;
            let update_item = MenuItem::with_id(app, "updates", updates::tray_label(&tray_lang), true, None::<&str>)?;
            app.manage(updates::TrayUpdateItem(update_item.clone()));
            let sep = PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(app, "quit", lbl_quit, true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &settings_item, &update_item, &pause_item, &sep, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip(lbl_tip)
                .on_menu_event(move |app, event| {
                    let state = app.state::<Arc<AppState>>();
                    match event.id.as_ref() {
                        "open" => {
                            commands::show_popup_near_cursor(app, "translate");
                        }
                        "settings" => {
                            commands::show_popup_near_cursor(app, "settings");
                        }
                        "updates" => {
                            commands::show_popup_near_cursor(app, "updates");
                        }
                        "pause" => {
                            use std::sync::atomic::Ordering;
                            let was_paused = state.paused.load(Ordering::Relaxed);
                            state.paused.store(!was_paused, Ordering::Relaxed);
                            let label = if !was_paused { lbl_resume } else { lbl_pause };
                            let _ = pause_item.set_text(label);
                        }
                        "quit" => {
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        commands::show_popup_near_cursor(tray.app_handle(), "settings");
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            let _tray = tray_builder.build(app)?;

            // Auto-hide popup smoothly when user clicks outside
            if let Some(win) = app.get_webview_window("main") {
                let win_clone = win.clone();
                let handle_clone = handle.clone();
                win.on_window_event(move |event| {
                    if let tauri::WindowEvent::Focused(false) = event {
                        let st = handle_clone.state::<Arc<AppState>>();
                        let auto_hide = st.config.lock().map(|c| c.auto_hide_on_blur).unwrap_or(true);
                        if auto_hide && !st.hold_first_window.load(std::sync::atomic::Ordering::Relaxed) {
                            let _ = win_clone.hide();
                        }
                    }
                });
            }

            // Register configured global shortcuts
            let st = app.state::<Arc<AppState>>();
            if let Err(error) = hotkey::register_hotkeys(&handle, &st, &initial_hotkey, &initial_replace_hotkey) {
                if !initial_replace_hotkey.is_empty() {
                    let _ = hotkey::register_hotkeys(&handle, &st, &initial_hotkey, "");
                }
                *st.hotkey_error.lock().unwrap() = Some(error);
            }

            // Pre-warm TLS connection in the background so first translation is fast
            let warm_translator = st.translator.clone();
            let warm_provider = initial_provider.clone();
            tauri::async_runtime::spawn(async move {
                warm_translator.warm_up(&warm_provider).await;
            });

            updates::start(handle);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::frontend_ready,
            commands::get_config,
            updates::get_update_status,
            updates::check_updates,
            updates::install_update,
            commands::save_config,
            commands::get_languages,
            commands::translate_text,
            commands::replace_in_source_app,
            commands::copy_to_clipboard,
            commands::hide_window,
            commands::get_hotkey_error,
            commands::clear_cache,
            commands::set_window_height,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Werger desktop application");
}
