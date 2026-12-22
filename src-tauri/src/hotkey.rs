use crate::commands;
use crate::core::translator::TranslateRequest;
use crate::platform;
use crate::AppState;
use std::str::FromStr;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

/// Dynamically unregisters old shortcuts and registers the new primary + optional replace shortcut.
pub fn register_hotkeys(
    app: &AppHandle,
    state: &Arc<AppState>,
    primary: &str,
    replace_only: &str,
) -> Result<(), String> {
    let gs = app.global_shortcut();

    let prev_primary = state.last_hotkey.lock().unwrap().clone();
    if !prev_primary.is_empty() {
        if let Ok(sc) = Shortcut::from_str(&prev_primary) {
            let _ = gs.unregister(sc);
        }
    }
    let prev_replace = state.last_replace_hotkey.lock().unwrap().clone();
    if !prev_replace.is_empty() {
        if let Ok(sc) = Shortcut::from_str(&prev_replace) {
            let _ = gs.unregister(sc);
        }
    }

    let trimmed_primary = primary.trim();
    if !trimmed_primary.is_empty() {
        let sc = Shortcut::from_str(trimmed_primary)
            .map_err(|e| format!("فرمت شورتکات اصلی نامعتبر است ({trimmed_primary}): {e}"))?;
        gs.register(sc)
            .map_err(|e| format!("امکان ثبت شورتکات {trimmed_primary} نیست (شاید برنامه دیگری از آن استفاده می‌کند): {e}"))?;
        *state.last_hotkey.lock().unwrap() = trimmed_primary.to_string();
    } else {
        *state.last_hotkey.lock().unwrap() = String::new();
    }

    let trimmed_replace = replace_only.trim();
    if !trimmed_replace.is_empty() && !trimmed_replace.eq_ignore_ascii_case(trimmed_primary) {
        let sc = Shortcut::from_str(trimmed_replace)
            .map_err(|e| format!("فرمت شورتکات جایگزینی نامعتبر است ({trimmed_replace}): {e}"))?;
        gs.register(sc)
            .map_err(|e| format!("امکان ثبت شورتکات {trimmed_replace} نیست: {e}"))?;
        *state.last_replace_hotkey.lock().unwrap() = trimmed_replace.to_string();
    } else {
        *state.last_replace_hotkey.lock().unwrap() = String::new();
    }

    Ok(())
}

pub fn handle_shortcut_pressed(app: &AppHandle, state: &Arc<AppState>, pressed: &Shortcut) {
    if state.paused.load(Ordering::Relaxed) {
        return;
    }

    let primary_str = state.last_hotkey.lock().unwrap().clone();
    let replace_str = state.last_replace_hotkey.lock().unwrap().clone();

    let is_replace_hotkey = !replace_str.is_empty()
        && Shortcut::from_str(&replace_str)
            .map(|sc| sc == *pressed)
            .unwrap_or(false);
    let is_primary_hotkey = !primary_str.is_empty()
        && Shortcut::from_str(&primary_str)
            .map(|sc| sc == *pressed)
            .unwrap_or(false);

    if !is_primary_hotkey && !is_replace_hotkey {
        return;
    }

    let app_handle = app.clone();
    let st = Arc::clone(state);

    // Run capture & translation off the shortcut callback thread so OS hook stays responsive.
    tauri::async_runtime::spawn(async move {
        let cfg = st.config.lock().unwrap().clone();
        let captured = tauri::async_runtime::spawn_blocking(move || {
            platform::capture_selection(cfg.preserve_clipboard)
        })
        .await
        .ok();

        let Some(captured) = captured else {
            commands::show_popup_near_cursor(&app_handle, "translate");
            return;
        };

        *st.saved_hwnd.lock().unwrap() = captured.foreground_hwnd;
        *st.saved_clipboard.lock().unwrap() = captured.original_clipboard.clone();

        let selected = captured.selected_text.trim().to_string();
        if selected.is_empty() {
            // Nothing selected -> pop up quick input box ready to type immediately!
            if let Some(win) = app_handle.get_webview_window("main") {
                commands::position_window_at(&win, captured.cursor);
                let _ = win.show();
                let _ = win.set_focus();
                let _ = win.emit(
                    "hotkey-triggered",
                    serde_json::json!({
                        "text": "",
                        "instant_replace": false,
                    }),
                );
            }
            return;
        }

        // Silent instant replace if user pressed the secondary replace hotkey
        if is_replace_hotkey && cfg.enable_replace_action {
            let req = TranslateRequest {
                text: selected.clone(),
                source_lang: "auto".to_string(),
                target_lang: "auto".to_string(),
                tone: None,
            };
            if let Ok(res) = st.translator.translate(req, &cfg).await {
                let _ = platform::paste_replacement(
                    captured.foreground_hwnd,
                    &res.translated_text,
                    captured.original_clipboard,
                    cfg.preserve_clipboard,
                );
                return;
            }
        }

        // Smart Mode Check:
        // Translate immediately and decide whether to auto-replace (Mode 2) or display popup!
        let req = TranslateRequest {
            text: selected.clone(),
            source_lang: "auto".to_string(),
            target_lang: "auto".to_string(),
            tone: None,
        };

        // Show popup instantly with loading state so UI feels 0ms responsive!
        let will_maybe_auto_replace = cfg.enable_replace_action && cfg.auto_replace_when_native;
        if !will_maybe_auto_replace {
            if let Some(win) = app_handle.get_webview_window("main") {
                commands::position_window_at(&win, captured.cursor);
                let _ = win.show();
                let _ = win.set_focus();
                let _ = win.emit(
                    "hotkey-triggered",
                    serde_json::json!({
                        "text": selected,
                        "instant_replace": false,
                    }),
                );
            }
            return;
        }

        // When auto_replace_when_native is ON, resolve smart mode first:
        // - Mode 2 (native -> target): paste directly without popping up!
        // - Mode 1 (foreign -> native): pop up nicely to read & optionally change target language!
        match st.translator.translate(req, &cfg).await {
            Ok(res) if res.should_auto_replace => {
                let _ = platform::paste_replacement(
                    captured.foreground_hwnd,
                    &res.translated_text,
                    captured.original_clipboard,
                    cfg.preserve_clipboard,
                );
            }
            Ok(res) => {
                if let Some(win) = app_handle.get_webview_window("main") {
                    commands::position_window_at(&win, captured.cursor);
                    let _ = win.show();
                    let _ = win.set_focus();
                    let _ = win.emit(
                        "hotkey-result",
                        serde_json::json!({
                            "text": selected,
                            "result": res,
                        }),
                    );
                }
            }
            Err(err) => {
                if let Some(win) = app_handle.get_webview_window("main") {
                    commands::position_window_at(&win, captured.cursor);
                    let _ = win.show();
                    let _ = win.set_focus();
                    let _ = win.emit(
                        "hotkey-error",
                        serde_json::json!({
                            "text": selected,
                            "error": err.to_string(),
                        }),
                    );
                }
            }
        }
    });
}
