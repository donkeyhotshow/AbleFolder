use tauri::State;

use crate::db::DbState;
use crate::exports;

/// Export project markers as a CUE file.
#[tauri::command]
pub fn export_cue(
    state: State<DbState>,
    project_id: i64,
    cue_path: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let path = std::path::Path::new(&cue_path);
    exports::export_cue(&conn, project_id, path)
}

/// Export project markers to CSV or TXT. format: "csv" or "txt".
#[tauri::command]
pub fn export_markers_text(
    state: State<DbState>,
    project_id: i64,
    out_path: String,
    format: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let path = std::path::Path::new(&out_path);
    exports::export_markers_text(&conn, project_id, path, &format)
}

