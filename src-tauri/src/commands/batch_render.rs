use crate::db::DbState;
use crate::db::queries;
use std::process::Command;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State, Emitter};
use serde::Serialize;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize)]
pub struct BatchRenderProgress {
    pub project_id: i64,
    pub project_name: String,
    pub current: usize,
    pub total: usize,
    pub status: String,
}

#[tauri::command]
pub async fn batch_render_projects(
    app: AppHandle,
    state: State<'_, DbState>,
    project_ids: Vec<i64>,
) -> Result<(), String> {
    let ids = project_ids.clone();
    let total = ids.len();

    tauri::async_runtime::spawn(async move {
        for (idx, &id) in ids.iter().enumerate() {
            let (name, set_path) = {
                let conn = state.0.lock().unwrap();
                let project = match queries::get_project_detail(&conn, id) {
                    Ok(p) => p.project,
                    Err(_) => continue,
                };
                (project.name.clone(), project.current_set_path.clone())
            };

            let set_path = match set_path {
                Some(p) => p,
                None => continue,
            };

            let _ = app.emit("batch-render-progress", BatchRenderProgress {
                project_id: id,
                project_name: name.clone(),
                current: idx + 1,
                total,
                status: "Opening project...".to_string(),
            });

            // 1. Open project in Ableton
            if let Err(e) = open_project(&state, &set_path) {
                 let _ = app.emit("batch-render-progress", BatchRenderProgress {
                    project_id: id,
                    project_name: name.clone(),
                    current: idx + 1,
                    total,
                    status: format!("Error: {}", e),
                });
                continue;
            }

            // 2. Wait for loading (empirical 30s or watch for window title)
            tokio::time::sleep(Duration::from_secs(30)).await;

            let _ = app.emit("batch-render-progress", BatchRenderProgress {
                project_id: id,
                project_name: name.clone(),
                current: idx + 1,
                total,
                status: "Triggering Export...".to_string(),
            });

            // 3. Trigger Export via PowerShell
            if let Err(e) = trigger_export_win() {
                 let _ = app.emit("batch-render-progress", BatchRenderProgress {
                    project_id: id,
                    project_name: name.clone(),
                    current: idx + 1,
                    total,
                    status: format!("Macro Error: {}", e),
                });
                continue;
            }

            // 4. Wait for render to finish (monitor Bounces folder)
            let bounces_path = Path::new(&set_path).parent().unwrap().join("Bounces");
            if !bounces_path.exists() {
                // If no Bounces folder, maybe it's in the project root
                let _ = monitor_render_completion(Path::new(&set_path).parent().unwrap(), Duration::from_secs(600)).await;
            } else {
                let _ = monitor_render_completion(&bounces_path, Duration::from_secs(600)).await;
            }

            let _ = app.emit("batch-render-progress", BatchRenderProgress {
                project_id: id,
                project_name: name.clone(),
                current: idx + 1,
                total,
                status: "Finished".to_string(),
            });
            
            // Wait a bit before next
            tokio::time::sleep(Duration::from_secs(5)).await;
        }

        let _ = app.emit("batch-render-complete", ());
    });

    Ok(())
}

fn open_project(state: &State<'_, DbState>, set_path: &str) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let ableton_path = queries::get_setting(&conn, "ableton_exe_path")?
        .ok_or("Ableton path not set")?;

    #[cfg(target_os = "windows")]
    Command::new(&ableton_path)
        .arg(set_path)
        .spawn()
        .map_err(|e| e.to_string())?;

    Ok(())
}

fn trigger_export_win() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        // PowerShell SendKeys macro
        let script = r#"
            $wshell = New-Object -ComObject WScript.Shell
            if ($wshell.AppActivate("Ableton Live")) {
                Sleep 1
                $wshell.SendKeys("^+r") # Ctrl+Shift+R
                Sleep 2
                $wshell.SendKeys("{ENTER}") # Confirm Export
                Sleep 2
                $wshell.SendKeys("{ENTER}") # Confirm Save As
            }
        "#;
        Command::new("powershell")
            .args(["-Command", script])
            .output()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

async fn monitor_render_completion(path: &Path, timeout: Duration) -> bool {
    let start = Instant::now();
    let interval = Duration::from_secs(10);
    
    // Get initial state (file count or max mtime)
    let get_max_mtime = || -> Option<SystemTime> {
        std::fs::read_dir(path).ok()?.flatten()
            .filter_map(|e| e.metadata().ok()?.modified().ok())
            .max()
    };

    use std::time::SystemTime;
    let initial_mtime = get_max_mtime();

    while start.elapsed() < timeout {
        tokio::time::sleep(interval).await;
        
        let current_mtime = get_max_mtime();
        if current_mtime != initial_mtime {
            // Something new appeared
            // Now wait for it to stop growing
            tokio::time::sleep(Duration::from_secs(5)).await;
            return true; 
        }
    }
    false
}
