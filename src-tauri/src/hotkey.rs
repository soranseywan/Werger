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

    let previous = [
        state.last_hotkey.lock().unwrap().clone(),
        state.last_replace_hotkey.lock().unwrap().clone(),
    ];
    let previous: Vec<_> = previous.iter().filter_map(|value| value.parse::<Shortcut>().ok()).collect();
    let primary = primary.trim();
    let mut replace_only = replace_only.trim();
    let mut requested = Vec::new();
    for value in [primary, replace_only].into_iter().filter(|value| !value.is_empty()) {
        let shortcut = Shortcut::from_str(value).map_err(|error| format!("{value}: {error}"))?;
        if requested.iter().any(|(_, existing)| *existing == shortcut) {
            replace_only = "";
        } else {
            requested.push((value, shortcut));
        }
    }

    let mut added = Vec::new();
    for (value, shortcut) in &requested {
        if !gs.is_registered(*shortcut) {
            if let Err(error) = gs.register(*shortcut) {
                for new_shortcut in added {
                    let _ = gs.unregister(new_shortcut);
                }
                return Err(format!("{value}: {error}"));
            }
            added.push(*shortcut);
        }
    }
    for shortcut in previous {
        if !requested.iter().any(|(_, requested)| *requested == shortcut) {
            let _ = gs.unregister(shortcut);
        }
    }
    *state.last_hotkey.lock().unwrap() = primary.to_string();
    *state.last_replace_hotkey.lock().unwrap() = replace_only.to_string();
    *state.hotkey_error.lock().unwrap() = None;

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
        let _activity = st.translation_activity.read().await;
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
