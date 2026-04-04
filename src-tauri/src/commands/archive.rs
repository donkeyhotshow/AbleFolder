use std::path::PathBuf;

use tauri::State;

use crate::archive;
use crate::db::DbState;

#[tauri::command]
pub fn archive_project(
    state: State<DbState>,
    project_id: i64,
    target_dir: String,
) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let dir = PathBuf::from(target_dir);
    let zip_path = archive::archive_project(&conn, project_id, &dir)?;
    Ok(zip_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn archive_projects(
    state: State<DbState>,
    project_ids: Vec<i64>,
    target_dir: String,
) -> Result<Vec<String>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let dir = PathBuf::from(target_dir);
    let mut paths = Vec::new();

    for id in project_ids {
        let zip_path = archive::archive_project(&conn, id, &dir)?;
        paths.push(zip_path.to_string_lossy().to_string());
    }

    Ok(paths)
}

