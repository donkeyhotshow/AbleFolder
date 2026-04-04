use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tauri::{AppHandle, Emitter, Manager};

use crate::db::DbState;
use crate::session_tracker;

/// Start a background filesystem watcher on the configured root folder.
///
/// Behaviour:
/// - отслеживает изменения `.als` и `.alc` файлов
/// - дебаунсит события по конкретному файлу (≈500ms)
/// - эмитит события:
///   - `als-file-changed` с `{ path }` для пересканирования проекта
///   - `alc-file-changed` с `{ path }` для пересканирования клипа
///   - суммарный `library-changed` для простого обновления списка
pub fn start(app: AppHandle, root_folder: String) {
    if root_folder.is_empty() {
        return;
    }

    let root_path = PathBuf::from(root_folder);
    if !root_path.exists() || !root_path.is_dir() {
        log::warn!(
            "fs_watcher: root path does not exist or is not a directory, skipping watcher"
        );
        return;
    }

    log::info!("fs_watcher: starting watcher on {}", root_path.display());

    thread::spawn(move || {
        let (tx, rx) = channel();

        let mut watcher: RecommendedWatcher =
            match notify::recommended_watcher(move |res: notify::Result<Event>| {
                if let Ok(event) = res {
                    if let Some(kind) = classify_event(&event) {
                        if let Err(e) = tx.send((kind, event.paths.clone())) {
                            log::warn!("fs_watcher: failed to send change signal: {}", e);
                        }
                    }
                }
            }) {
                Ok(w) => w,
                Err(e) => {
                    log::warn!("fs_watcher: failed to create watcher: {}", e);
                    return;
                }
            };

        if let Err(e) = watcher.watch(&root_path, RecursiveMode::Recursive) {
            log::warn!("fs_watcher: failed to watch {}: {}", root_path.display(), e);
            return;
        }

        // Per-path debounce (500ms) + coarse library-changed signal.
        let debounce_window = Duration::from_millis(500);
        let mut last_emit: HashMap<(String, String), Instant> = HashMap::new();

        while let Ok((_kind, paths)) = rx.recv() {
            let now = Instant::now();
            let mut any_project = false;
            let mut any_clip = false;

            for path in paths {
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    let ext_lower = ext.to_lowercase();
                    if ext_lower != "als" && ext_lower != "alc" {
                        continue;
                    }

                    let key = (ext_lower.clone(), path.to_string_lossy().to_string());
                    let should_fire = match last_emit.get(&key) {
                        Some(prev) => now.duration_since(*prev) >= debounce_window,
                        None => true,
                    };

                    if !should_fire {
                        continue;
                    }
                    last_emit.insert(key, now);

                    if ext_lower == "als" {
                        any_project = true;
                        if let Err(e) =
                            app.emit("als-file-changed", path.to_string_lossy().to_string())
                        {
                            log::warn!("fs_watcher: failed to emit als-file-changed: {}", e);
                        }

                        // Stage 3: best-effort auto sessions based on ALS activity.
                        // Do not block watcher thread.
                        let app_handle = app.clone();
                        let set_path = path.to_string_lossy().to_string();
                        tauri::async_runtime::spawn_blocking(move || {
                            let db_state = app_handle.state::<DbState>();
                            let Ok(conn) = db_state.0.lock() else {
                                return;
                            };
                            let Ok(project_id_opt) =
                                crate::db::queries::get_project_id_by_set_path(&conn, &set_path)
                            else {
                                return;
                            };
                            let Some(project_id) = project_id_opt else {
                                return;
                            };

                            session_tracker::on_als_activity(&conn, project_id, &set_path);
                            session_tracker::close_expired_with_default_timeout(&conn);

                            // Auto-create snapshot on .als change
                            drop(conn); // Release lock before calling snapshot command
                            let db_state = app_handle.state::<DbState>();
                            let Ok(conn) = db_state.0.lock() else {
                                return;
                            };
                            if let Err(e) = crate::db::queries::create_snapshot_for_set_path(&conn, &set_path) {
                                log::warn!("fs_watcher: auto-snapshot failed: {}", e);
                            }
                        });
                    } else if ext_lower == "alc" {
                        any_clip = true;
                        if let Err(e) =
                            app.emit("alc-file-changed", path.to_string_lossy().to_string())
                        {
                            log::warn!("fs_watcher: failed to emit alc-file-changed: {}", e);
                        }
                    }
                }
            }

            if any_project || any_clip {
                if let Err(e) = app.emit("library-changed", ()) {
                    log::warn!("fs_watcher: failed to emit library-changed event: {}", e);
                }
            }
        }
    });
}

fn classify_event(event: &Event) -> Option<String> {
    match event.kind {
        EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(_) | EventKind::Any => {}
        _ => return None,
    }

    if event.paths.is_empty() {
        return None;
    }

    Some("file".to_string())
}
