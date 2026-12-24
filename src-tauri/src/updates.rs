use crate::{core::config::AppConfig, AppState};
use serde::Serialize;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_updater::{Update, UpdaterExt};
use tokio::sync::Mutex as AsyncMutex;

#[derive(Clone, Default, Serialize)]
pub struct Status {
    phase: &'static str,
    version: Option<String>,
    notes: Option<String>,
    progress: Option<u64>,
}

#[derive(Default)]
pub struct Updates {
    status: Mutex<Status>,
    pending: AsyncMutex<Option<(String, Update)>>,
}

pub struct TrayUpdateItem(pub tauri::menu::MenuItem<tauri::Wry>);

pub fn tray_label(language: &str) -> &str {
    match language {
        "fa" => "به‌روزرسانی",
        "ckb" => "نوێکردنەوە",
        "ku" => "Rojanekirin",
        _ => "Updates",
    }
}

const GITHUB_FEED: &str =
    "https://github.com/soranseywan/Werger/releases/latest/download/latest.json";

pub fn endpoint(config: &AppConfig) -> &str {
    if config.update_endpoint.trim().is_empty() {
        option_env!("WERGER_UPDATE_ENDPOINT").unwrap_or(GITHUB_FEED)
    } else {
        config.update_endpoint.trim()
    }
}

pub fn update_url(value: &str) -> Option<reqwest::Url> {
    let url = reqwest::Url::parse(value).ok()?;
    (url.scheme() == "https"
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none())
    .then_some(url)
}

fn publish(app: &AppHandle, service: &Updates, status: Status) {
    *service.status.lock().unwrap() = status.clone();
    let _ = app.emit("update-status", status);
}

#[tauri::command]
pub fn get_update_status(app: AppHandle, service: State<'_, Updates>) -> (String, Status) {
    let mut status = service.status.lock().unwrap().clone();
    if status.phase.is_empty() {
        status.phase = "idle";
    }
    (app.package_info().version.to_string(), status)
}

fn available(update: &Update) -> Status {
    Status {
        phase: "available",
        version: Some(update.version.clone()),
        notes: update.body.clone(),
        ..Default::default()
    }
}

fn notify(app: &AppHandle, version: &str) {
    let path = AppConfig::config_path().with_file_name("last-update-notification");
    if std::fs::read_to_string(&path).as_deref().ok() == Some(version) {
        return;
    }
    let state = app.state::<Arc<AppState>>();
    let (title, body) = match state.config.lock().unwrap().ui_lang.as_str() {
        "fa" => (
            "نسخهٔ جدید Werger آماده است",
            "برای دیدن تغییرات، بخش به‌روزرسانی را از منوی کنار ساعت باز کنید.",
        ),
        "ckb" => (
            "وەشانی نوێی Werger ئامادەیە",
            "بۆ بینینی گۆڕانکارییەکان، لە مێنیوی لای کاتژمێر نوێکردنەوە بکەرەوە.",
        ),
        "ku" => (
            "Guhertoya nû ya Werger amade ye",
            "Ji bo dîtina guhertinan, ji pêşeka li kêleka saetê Rojanekirinê veke.",
        ),
        _ => (
            "A Werger update is available",
            "Open Updates from the tray menu to see what changed.",
        ),
    };
    if app
        .notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .is_ok()
    {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, version);
    }
}

async fn discover(app: &AppHandle, feed: &str) -> Result<Option<Update>, &'static str> {
    let url = update_url(feed).ok_or("invalid_url")?;
    let update = app
        .updater_builder()
        .timeout(Duration::from_secs(30))
        .endpoints(vec![url])
        .map_err(|_| "error")?
        .build()
        .map_err(|_| "error")?
        .check()
        .await
        .map_err(|_| "error")?;
    if update
        .as_ref()
        .is_some_and(|update| update_url(update.download_url.as_str()).is_none())
    {
        return Err("error");
    }
    Ok(update)
}

async fn run_check(app: &AppHandle, background: bool) {
    let service = app.state::<Updates>();
    let Ok(mut pending) = service.pending.try_lock() else {
        return;
    };
    let state = app.state::<Arc<AppState>>();
    let feed = endpoint(&state.config.lock().unwrap()).to_owned();
    if pending.as_ref().is_some_and(|(source, _)| source != &feed) {
        *pending = None;
    }
    if feed.is_empty() && background {
        if !service.status.lock().unwrap().phase.eq("unconfigured") {
            publish(
                app,
                &service,
                Status {
                    phase: "unconfigured",
                    ..Default::default()
                },
            );
        }
        return;
    }
    publish(
        app,
        &service,
        Status {
            phase: "checking",
            ..Default::default()
        },
    );
    let (update, phase) = match discover(app, &feed).await {
        Ok(update) => (update, "current"),
        Err(phase) => (None, phase),
    };
    if endpoint(&state.config.lock().unwrap()) != feed {
        *pending = None;
        publish(
            app,
            &service,
            Status {
                phase: "idle",
                ..Default::default()
            },
        );
        return;
    }
    *pending = update.map(|update| (feed.clone(), update));
    let Some((_, update)) = pending.as_ref() else {
        publish(
            app,
            &service,
            Status {
                phase,
                ..Default::default()
            },
        );
        return;
    };
    publish(app, &service, available(update));
    notify(app, &update.version);
    if background && state.config.lock().unwrap().auto_install_updates && !window_is_visible(app) {
        download_and_install(app, &service, update, &feed, true).await;
    }
}

fn window_is_visible(app: &AppHandle) -> bool {
    app.get_webview_window("main")
        .and_then(|window| window.is_visible().ok())
        .unwrap_or(true)
}

async fn download_and_install(
    app: &AppHandle,
    service: &Updates,
    update: &Update,
    feed: &str,
    automatic: bool,
) {
    publish(
        app,
        service,
        Status {
            phase: "downloading",
            ..available(update)
        },
    );
    let mut downloaded = 0u64;
    let mut last_progress = None;
    let download = tokio::time::timeout(
        Duration::from_secs(300),
        update.download(
            |chunk, total| {
                downloaded += chunk as u64;
                let progress = total
                    .filter(|total| *total > 0)
                    .map(|total| (downloaded.saturating_mul(100) / total).min(100));
                if progress != last_progress {
                    last_progress = progress;
                    publish(
                        app,
                        service,
                        Status {
                            phase: "downloading",
                            progress,
                            ..available(update)
                        },
                    );
                }
            },
            || {},
        ),
    )
    .await;
    let Ok(Ok(bytes)) = download else {
        publish(
            app,
            service,
            Status {
                phase: "error",
                ..available(update)
            },
        );
        return;
    };
    let state = app.state::<Arc<AppState>>();
    let _install = state.translation_activity.write().await;
    let still_selected = {
        let cfg = state.config.lock().unwrap();
        endpoint(&cfg) == feed && (!automatic || cfg.auto_install_updates)
    };
    if !still_selected || (automatic && window_is_visible(app)) {
        publish(
            app,
            service,
            Status {
                phase: "idle",
                ..Default::default()
            },
        );
        return;
    }
    publish(
        app,
        service,
        Status {
            phase: "installing",
            ..available(update)
        },
    );
    if update.install(bytes).is_err() {
        publish(
            app,
            service,
            Status {
                phase: "error",
                ..available(update)
            },
        );
    }
}

#[tauri::command]
pub async fn check_updates(app: AppHandle) {
    run_check(&app, false).await;
}

#[tauri::command]
pub async fn install_update(app: AppHandle) {
    let service = app.state::<Updates>();
    let Ok(pending) = service.pending.try_lock() else {
        return;
    };
    if let Some((feed, update)) = pending.as_ref() {
        let state = app.state::<Arc<AppState>>();
        if endpoint(&state.config.lock().unwrap()) == feed {
            download_and_install(&app, &service, update, feed, false).await;
        } else {
            publish(
                &app,
                &service,
                Status {
                    phase: "idle",
                    ..Default::default()
                },
            );
        }
    }
}

pub fn start(app: AppHandle) {
    let wake = Arc::new(tokio::sync::Notify::new());
    app.manage(wake.clone());
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(25)).await;
        loop {
            run_check(&app, true).await;
            let service = app.state::<Updates>();
            let auto_pending = service
                .pending
                .try_lock()
                .ok()
                .is_some_and(|pending| pending.is_some())
                && app
                    .state::<Arc<AppState>>()
                    .config
                    .lock()
                    .unwrap()
                    .auto_install_updates;
            let delay = if auto_pending { 120 } else { 6 * 60 * 60 };
            let _ = tokio::time::timeout(Duration::from_secs(delay), wake.notified()).await;
        }
    });
}
