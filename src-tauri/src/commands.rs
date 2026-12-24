use crate::core::config::AppConfig;
use crate::core::languages::{LanguageInfo, SUPPORTED_LANGUAGES};
use crate::core::translator::{TranslateRequest, TranslateResponse};
use crate::hotkey;
use crate::platform::{self, CursorPoint};
use crate::AppState;
use std::sync::{atomic::Ordering, Arc};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, State, WebviewWindow};

const POPUP_WIDTH: i32 = 384;
const POPUP_ESTIMATED_HEIGHT: i32 = 292;

pub fn show_popup_near_cursor(app: &AppHandle, view: &str) {
    if let Some(win) = app.get_webview_window("main") {
        let cursor = None;
        position_window_at(&win, cursor);
        let _ = win.show();
        let _ = win.set_focus();
        let _ = win.emit("open-view", view);
    }
}

pub fn position_window_at(win: &WebviewWindow, cursor: Option<CursorPoint>) {
    let Some(pt) = cursor else {
        let _ = win.center();
        return;
    };

    // Place popup neatly right below/beside cursor, clamped to monitor bounds.
    let mut x = pt.x - POPUP_WIDTH / 2;
    let mut y = pt.y + 18;

    if let Ok(Some(monitor)) = win.current_monitor() {
        let size = monitor.size();
        let pos = monitor.position();
        let min_x = pos.x + 12;
        let max_x = pos.x + size.width as i32 - POPUP_WIDTH - 12;
        let min_y = pos.y + 12;
        let max_y = pos.y + size.height as i32 - POPUP_ESTIMATED_HEIGHT - 12;

        x = x.clamp(min_x, max_x.max(min_x));
        if y > max_y {
            y = (pt.y - POPUP_ESTIMATED_HEIGHT - 14).max(min_y);
        } else {
            y = y.clamp(min_y, max_y.max(min_y));
        }
    }

    let _ = win.set_position(PhysicalPosition::new(x, y));
}

// Wait until the webview has subscribed to open-view before showing the popup.
#[tauri::command]
pub fn frontend_ready(app: AppHandle, state: State<'_, Arc<AppState>>) {
    if !state.initial_view_pending.swap(false, Ordering::Relaxed)
        || std::env::args_os().any(|arg| arg == "--background")
    {
        return;
    }
    let marker = AppConfig::config_path().with_file_name("first-launch-completed");
    let first_launch = !marker.exists();
    state.hold_first_window.store(first_launch, Ordering::Relaxed);
    show_popup_near_cursor(&app, if first_launch { "settings" } else { "translate" });
    if first_launch {
        if let Some(parent) = marker.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(marker, "");
    }
}

#[tauri::command]
pub fn get_config(state: State<'_, Arc<AppState>>) -> AppConfig {
    let mut cfg = state.config.lock().unwrap().clone();
    #[cfg(windows)]
    {
        cfg.launch_at_startup = platform::is_launch_at_startup_enabled();
    }
    cfg
}

#[tauri::command]
pub fn save_config(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    mut new_config: AppConfig,
) -> Result<AppConfig, String> {
    new_config.ensure_valid();
    new_config.update_endpoint = new_config.update_endpoint.trim().to_owned();
    if !new_config.update_endpoint.is_empty() && crate::updates::update_url(&new_config.update_endpoint).is_none() {
        return Err("update_invalid_url".into());
    }
    let update_settings_changed = {
        let current = state.config.lock().unwrap();
        current.update_endpoint != new_config.update_endpoint || current.auto_install_updates != new_config.auto_install_updates
    };

    let old_startup = {
        let cfg = state.config.lock().unwrap();
        cfg.launch_at_startup
    };

    hotkey::register_hotkeys(&app, &state, &new_config.hotkey, &new_config.replace_hotkey)?;

    if old_startup != new_config.launch_at_startup {
        platform::set_launch_at_startup(new_config.launch_at_startup)?;
    }

    new_config.save()?;
    *state.config.lock().unwrap() = new_config.clone();
    state.hold_first_window.store(false, Ordering::Relaxed);
    if update_settings_changed {
        app.state::<Arc<tokio::sync::Notify>>().notify_one();
    }
    let _ = app.state::<crate::updates::TrayUpdateItem>().0.set_text(crate::updates::tray_label(&new_config.ui_lang));
    let _ = app.emit("config-updated", &new_config);
    Ok(new_config)
}

#[tauri::command]
pub fn get_languages() -> &'static [LanguageInfo] {
    SUPPORTED_LANGUAGES
}

#[tauri::command]
pub async fn translate_text(
    state: State<'_, Arc<AppState>>,
    request: TranslateRequest,
) -> Result<TranslateResponse, String> {
    let _activity = state.translation_activity.read().await;
    let cfg = state.config.lock().unwrap().clone();
    state
        .translator
        .translate(request, &cfg)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn replace_in_source_app(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    text: String,
) -> Result<(), String> {
    let _activity = state.translation_activity.try_read().map_err(|e| e.to_string())?;
    let cfg = state.config.lock().unwrap().clone();
    if !cfg.enable_replace_action {
        return Err("قابلیت جایگزینی متن در تنظیمات غیرفعال است.".to_string());
    }

    let hwnd = *state.saved_hwnd.lock().unwrap();
    let original_clipboard = state.saved_clipboard.lock().unwrap().clone();

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }

    platform::paste_replacement(hwnd, &text, original_clipboard, cfg.preserve_clipboard)
}

#[tauri::command]
pub fn copy_to_clipboard(text: String) -> Result<(), String> {
    platform::set_clipboard_text(&text)
}

#[tauri::command]
pub fn hide_window(app: AppHandle, state: State<'_, Arc<AppState>>) {
    state.hold_first_window.store(false, Ordering::Relaxed);
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
}

#[tauri::command]
pub fn get_hotkey_error(state: State<'_, Arc<AppState>>) -> Option<String> {
    state.hotkey_error.lock().unwrap().clone()
}

#[tauri::command]
pub async fn clear_cache(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.translator.clear_cache().await;
    Ok(())
}

#[tauri::command]
pub fn set_window_height(app: AppHandle, state: State<'_, Arc<AppState>>, height: f64) {
    let clamped = height.clamp(200.0, 740.0).round() as i32;
    let prev = state.last_window_height.load(Ordering::Relaxed);
    if prev > 0 && (clamped - prev).abs() < 2 {
        return;
    }
    if let Some(win) = app.get_webview_window("main") {
        state.last_window_height.store(clamped, Ordering::Relaxed);
        let _ = win.set_size(LogicalSize::new(384.0, clamped as f64));
        if let (Ok(Some(monitor)), Ok(position)) = (win.current_monitor(), win.outer_position()) {
            let work_area = monitor.work_area();
            let height_px = (clamped as f64 * monitor.scale_factor()).ceil() as i32;
            let top = work_area.position.y;
            let bottom = top + work_area.size.height as i32;
            let y = position.y.clamp(top, (bottom - height_px).max(top));
            if y != position.y {
                let _ = win.set_position(PhysicalPosition::new(position.x, y));
            }
        }
    }
}
