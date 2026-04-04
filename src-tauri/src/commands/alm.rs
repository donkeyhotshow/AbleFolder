//! alm.json interop commands — Ableton-Live-Manager tag compatibility.

use rusqlite::OptionalExtension;
use tauri::State;

use crate::alm_json::{read_alm_json, write_alm_json, AlmJsonData};
use crate::db::queries;
use crate::db::DbState;

/// Read alm.json from project folder. Returns null if file does not exist.
#[tauri::command]
pub fn read_alm_json_for_project(
    state: State<DbState>,
    project_id: i64,
) -> Result<Option<AlmJsonData>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let project_path = queries::get_project_path(&conn, project_id)?
        .ok_or_else(|| "Project not found".to_string())?;
    read_alm_json(&project_path)
}

/// Write alm.json to project folder. If sync_to_db is true, also updates project metadata and tags in the database.
#[tauri::command]
pub fn write_alm_json_for_project(
    state: State<DbState>,
    project_id: i64,
    payload: AlmJsonData,
    sync_to_db: bool,
) -> Result<(), String> {
    let project_path = {
        let conn = state.0.lock().map_err(|e| e.to_string())?;
        queries::get_project_path(&conn, project_id)?
            .ok_or_else(|| "Project not found".to_string())?
    };

    write_alm_json(&project_path, &payload)?;

    if sync_to_db {
        let conn = state.0.lock().map_err(|e| e.to_string())?;
        if let Some(ref genre) = payload.genre {
            conn.execute("UPDATE projects SET genre_label = ?1, updated_at = datetime('now') WHERE id = ?2", rusqlite::params![genre, project_id])
                .map_err(|e| e.to_string())?;
        }
        if payload.bpm.is_some() {
            conn.execute("UPDATE projects SET bpm = ?1, updated_at = datetime('now') WHERE id = ?2", rusqlite::params![payload.bpm, project_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(ref key) = payload.key {
            conn.execute("UPDATE projects SET musical_key = ?1, updated_at = datetime('now') WHERE id = ?2", rusqlite::params![key, project_id])
                .map_err(|e| e.to_string())?;
        }
        if payload.rating.is_some() {
            conn.execute("UPDATE projects SET rating = ?1, updated_at = datetime('now') WHERE id = ?2", rusqlite::params![payload.rating, project_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(ref notes) = payload.notes {
            conn.execute("UPDATE projects SET notes = ?1, updated_at = datetime('now') WHERE id = ?2", rusqlite::params![notes, project_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(ref tag_names) = payload.tags {
            conn.execute("DELETE FROM project_tags WHERE project_id = ?1", rusqlite::params![project_id])
                .map_err(|e| e.to_string())?;
            for name in tag_names {
                let name = name.trim();
                if name.is_empty() {
                    continue;
                }
                let tag_id: Option<i64> = conn.query_row(
                    "SELECT id FROM tags WHERE name = ?1",
                    rusqlite::params![name],
                    |row| row.get(0),
                ).optional().map_err(|e| e.to_string())?;
                let tag_id = match tag_id {
                    Some(id) => id,
                    None => {
                        conn.execute("INSERT INTO tags (name) VALUES (?1)", rusqlite::params![name])
                            .map_err(|e| e.to_string())?;
                        conn.last_insert_rowid()
                    }
                };
                conn.execute(
                    "INSERT OR IGNORE INTO project_tags (project_id, tag_id) VALUES (?1, ?2)",
                    rusqlite::params![project_id, tag_id],
                ).map_err(|e| e.to_string())?;
            }
        }
    }

    Ok(())
}
