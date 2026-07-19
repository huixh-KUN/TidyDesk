use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::{mpsc, Arc};
use std::time::Duration;

use super::start_menu::{resolve_lnk_native, ShortcutInfo};

#[derive(Debug, Clone)]
pub enum WatchEvent {
    Created(ShortcutInfo),
    Modified(ShortcutInfo),
    Deleted(PathBuf),
}

pub struct StartMenuWatcher {
    _watcher: RecommendedWatcher,
    pub receiver: mpsc::Receiver<WatchEvent>,
}

impl StartMenuWatcher {
    pub fn start() -> Self {
        let (tx, rx) = mpsc::channel();
        let tx = Arc::new(tx);

        let tx_cb = tx.clone();
        let mut watcher = RecommendedWatcher::new(
            move |result: Result<Event, notify::Error>| {
                if let Ok(event) = result {
                    let _ = handle_notify_event(event, &tx_cb);
                }
            },
            Config::default().with_poll_interval(Duration::from_secs(2)),
        )
        .expect("Failed to create file watcher");

        if let Some(user_start_menu) = dirs::data_dir() {
            let user_programs = user_start_menu.join("Microsoft\\Windows\\Start Menu\\Programs");
            if user_programs.exists() {
                let _ = watcher.watch(&user_programs, RecursiveMode::Recursive);
                tracing::info!("Watching Start Menu: {:?}", user_programs);
            }
        }

        let common_programs = PathBuf::from(r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs");
        if common_programs.exists() {
            let _ = watcher.watch(&common_programs, RecursiveMode::Recursive);
            tracing::info!("Watching Start Menu: {:?}", common_programs);
        }

        // Keep Arc alive in a detached thread so the sender is never dropped
        let _keep_alive = tx;
        std::mem::forget(_keep_alive);

        StartMenuWatcher {
            _watcher: watcher,
            receiver: rx,
        }
    }
}

fn handle_notify_event(event: Event, tx: &mpsc::Sender<WatchEvent>) -> Result<(), ()> {
    let is_lnk = |path: &PathBuf| -> bool {
        path.extension().map(|e| e.to_str().unwrap_or("")) == Some("lnk")
    };

    match event.kind {
        EventKind::Create(_) => {
            for path in event.paths {
                if is_lnk(&path) {
                    if let Some(info) = resolve_lnk_native(&path) {
                        let _ = tx.send(WatchEvent::Created(info));
                    }
                }
            }
        }
        EventKind::Modify(_) => {
            for path in event.paths {
                if path.exists() && is_lnk(&path) {
                    if let Some(info) = resolve_lnk_native(&path) {
                        let _ = tx.send(WatchEvent::Modified(info));
                    }
                }
            }
        }
        EventKind::Remove(_) => {
            for path in event.paths {
                if is_lnk(&path) {
                    let _ = tx.send(WatchEvent::Deleted(path));
                }
            }
        }
        _ => {}
    }
    Ok(())
}
