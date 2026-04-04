use tauri::State;

use crate::db::DbState;
use crate::samples;

#[derive(serde::Serialize)]
pub struct SampleRepairCandidate {
    pub path: String,
    pub filename: String,
    pub is_missing: bool,
    pub candidates: Vec<String>,
}

#[tauri::command]
pub fn get_sample_repair_candidates(
    state: State<DbState>,
    project_id: i64,
) -> Result<Vec<SampleRepairCandidate>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let project_path: String = conn
        .query_row(
            "SELECT project_path FROM projects WHERE id = ?1",
            rusqlite::params![project_id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    let samples_list = crate::db::queries::get_project_samples(&conn, project_id)?;
    let mut out = Vec::new();
    for s in samples_list {
        let candidates = if s.is_missing {
            samples::find_repair_candidates(&project_path, &s.filename)
        } else {
            Vec::new()
        };
        out.push(SampleRepairCandidate {
            path: s.path,
            filename: s.filename,
            is_missing: s.is_missing,
            candidates,
        });
    }
    Ok(out)
}

#[tauri::command]
pub fn apply_sample_repair(
    state: State<DbState>,
    project_id: i64,
    old_path: String,
    new_path: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    samples::apply_sample_repair(&conn, project_id, &old_path, &new_path)
}

#[tauri::command]
pub fn consolidate_project_samples(state: State<DbState>, project_id: i64) -> Result<usize, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    samples::consolidate_project_samples(&conn, project_id)
}

#[tauri::command]
pub fn scan_directory_for_audio(path: String) -> Result<Vec<String>, String> {
    Ok(samples::scan_directory_for_audio(&path))
}

#[tauri::command]
pub fn get_sample_info(path: String) -> Result<samples::FileInfo, String> {
    samples::get_file_info(&path)
}
