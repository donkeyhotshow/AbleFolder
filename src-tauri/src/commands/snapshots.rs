use std::fs;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, State};

use crate::db::DbState;
use crate::db::models::ProjectSnapshot;
use crate::db::queries;

const DEFAULT_SNAPSHOT_LIMIT: i64 = 50;

/// Create snapshot file in .AbleFolder/snapshots/<project_id>/ next to the original .als file.
fn create_snapshot_file(set_path: &str, project_id: i64) -> Result<(String, i64), String> {
    let set_path_buf = PathBuf::from(set_path);
    if !set_path_buf.exists() {
        return Err("Source .als file not found".to_string());
    }

    let parent_dir = set_path_buf.parent()
        .ok_or("Cannot get parent directory of .als file")?;
    let AbleFolder_dir = parent_dir.join(".AbleFolder");
    let snapshots_dir = AbleFolder_dir.join("snapshots").join(project_id.to_string());
    
    fs::create_dir_all(&snapshots_dir).map_err(|e| e.to_string())?;

    let timestamp = chrono::Utc::now().timestamp_millis();
    let snapshot_filename = format!("{}.als", timestamp);
    let snapshot_path = snapshots_dir.join(&snapshot_filename);
    
    fs::copy(&set_path_buf, &snapshot_path).map_err(|e| e.to_string())?;
    let size_bytes = fs::metadata(&snapshot_path).map_err(|e| e.to_string())?.len() as i64;
    
    Ok((snapshot_path.to_string_lossy().to_string(), size_bytes))
}

#[tauri::command]
pub fn snapshots_list(state: State<DbState>, project_id: i64) -> Result<Vec<ProjectSnapshot>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::list_snapshots_for_project(&conn, project_id)
}

/// Create snapshot using an Ableton set path (from fs_watcher or manual trigger).
/// This keeps the command surface stable even when project_id is unknown on the frontend.
/// Snapshots are stored in .AbleFolder/snapshots/<project_id>/ next to the original .als file.
#[tauri::command]
pub fn snapshots_create_for_set_path(app: AppHandle, state: State<DbState>, set_path: String) -> Result<Option<ProjectSnapshot>, String> {
    // Note: app parameter kept for signature compatibility but not used
    let _ = app;
    
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let project_id = queries::get_project_id_by_set_path(&conn, &set_path)?
        .ok_or("Project not found for set_path")?;

    let (snapshot_path, size_bytes) = create_snapshot_file(&set_path, project_id)?;

    let snapshot = queries::create_snapshot(&conn, project_id, &snapshot_path, Some(size_bytes))?;

    // Enforce limit: delete old non-milestones and remove files.
    let paths = queries::delete_old_non_milestones(&conn, project_id, DEFAULT_SNAPSHOT_LIMIT)?;
    for p in paths {
        if let Err(e) = fs::remove_file(&p) {
            log::warn!("Failed to delete old snapshot {}: {}", p, e);
        }
    }

    Ok(Some(snapshot))
}

/// Create snapshot manually by project_id (uses current_set_path).
#[tauri::command]
pub fn snapshots_create_by_project_id(app: AppHandle, state: State<DbState>, project_id: i64, label: Option<String>) -> Result<Option<ProjectSnapshot>, String> {
    let _ = app;
    
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    
    // Get current set path for the project
    let set_path = queries::get_project_current_set_path(&conn, project_id)?
        .ok_or("Project has no current set path")?;

    let (snapshot_path, size_bytes) = create_snapshot_file(&set_path, project_id)?;

    let snapshot = queries::create_snapshot_with_label(&conn, project_id, &snapshot_path, Some(size_bytes), label.as_deref())?;

    // Enforce limit: delete old non-milestones and remove files.
    let paths = queries::delete_old_non_milestones(&conn, project_id, DEFAULT_SNAPSHOT_LIMIT)?;
    for p in paths {
        if let Err(e) = fs::remove_file(&p) {
            log::warn!("Failed to delete old snapshot {}: {}", p, e);
        }
    }

    Ok(Some(snapshot))
}

#[derive(serde::Serialize)]
pub struct RestoreResult {
    pub success: bool,
    pub error: Option<String>,
}

#[tauri::command]
pub fn snapshots_restore(app: AppHandle, state: State<DbState>, snapshot_id: i64, backup_current: Option<bool>) -> Result<RestoreResult, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let snapshot = queries::get_snapshot_by_id(&conn, snapshot_id)?
        .ok_or("Snapshot not found")?;

    let current_set = queries::get_project_current_set_path(&conn, snapshot.project_id)?
        .ok_or("Project current_set_path not set")?;

    let backup = backup_current.unwrap_or(true);
    if backup && Path::new(&current_set).exists() {
        let backup_path = format!("{}.backup-{}", current_set, chrono::Utc::now().timestamp_millis());
        fs::copy(&current_set, &backup_path).map_err(|e| e.to_string())?;
    }

    fs::copy(&snapshot.snapshot_path, &current_set).map_err(|e| e.to_string())?;

    // Touch project updated_at for UI freshness (best-effort).
    conn.execute(
        "UPDATE projects SET updated_at = datetime('now') WHERE id = ?1",
        rusqlite::params![snapshot.project_id],
    ).ok();

    // Also create a snapshot of the restored set (optional, best-effort) - skipped to avoid recursion.
    let _ = app; // keep signature stable for future use

    Ok(RestoreResult { success: true, error: None })
}

#[tauri::command]
pub fn snapshots_set_milestone(state: State<DbState>, snapshot_id: i64, is_milestone: bool) -> Result<bool, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::set_snapshot_milestone(&conn, snapshot_id, is_milestone)?;
    Ok(true)
}

/// Snapshot diff result
#[derive(serde::Serialize)]
pub struct SnapshotDiff {
    pub snapshot1_id: i64,
    pub snapshot2_id: i64,
    pub size1_bytes: i64,
    pub size2_bytes: i64,
    pub size_delta_bytes: i64,
    pub created_at1: String,
    pub created_at2: String,
    pub time_diff_seconds: i64,
    pub plugins_added: Vec<String>,
    pub plugins_removed: Vec<String>,
    pub audio_tracks_added: i32,
    pub audio_tracks_removed: i32,
    pub midi_tracks_added: i32,
    pub midi_tracks_removed: i32,
}

/// Compare two snapshots
#[tauri::command]
pub fn snapshots_diff(state: State<DbState>, snapshot1_id: i64, snapshot2_id: i64) -> Result<SnapshotDiff, String> {
    use std::fs;
    use std::path::Path;

    let conn = state.0.lock().map_err(|e| e.to_string())?;
    
    let snap1 = queries::get_snapshot_by_id(&conn, snapshot1_id)?
        .ok_or("Snapshot 1 not found")?;
    let snap2 = queries::get_snapshot_by_id(&conn, snapshot2_id)?
        .ok_or("Snapshot 2 not found")?;

    let size1 = snap1.size_bytes.unwrap_or(0);
    let size2 = snap2.size_bytes.unwrap_or(0);
    
    // Parse time difference
    let time1 = chrono::DateTime::parse_from_rfc3339(&snap1.created_at)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .unwrap_or_else(|_| chrono::Utc::now());
    let time2 = chrono::DateTime::parse_from_rfc3339(&snap2.created_at)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .unwrap_or_else(|_| chrono::Utc::now());
    let time_diff_seconds = (time2 - time1).num_seconds();

    // Default empty diff if files don't exist
    if !Path::new(&snap1.snapshot_path).exists() || !Path::new(&snap2.snapshot_path).exists() {
        return Ok(SnapshotDiff {
            snapshot1_id,
            snapshot2_id,
            size1_bytes: size1,
            size2_bytes: size2,
            size_delta_bytes: size2 - size1,
            created_at1: snap1.created_at,
            created_at2: snap2.created_at,
            time_diff_seconds,
            plugins_added: vec![],
            plugins_removed: vec![],
            audio_tracks_added: 0,
            audio_tracks_removed: 0,
            midi_tracks_added: 0,
            midi_tracks_removed: 0,
        });
    }

    // Parse both .als files to extract plugins and tracks
    // This uses the existing als_parser module
    let parse_result1 = crate::als_parser::parse_als(std::path::Path::new(&snap1.snapshot_path));
    let parse_result2 = crate::als_parser::parse_als(std::path::Path::new(&snap2.snapshot_path));

    let (plugins1, audio_count1, midi_count1) = match parse_result1 {
        Ok(als_info) => (
            als_info.plugins.iter().map(|p| p.name.clone()).collect(),
            als_info.audio_track_count,
            als_info.midi_track_count,
        ),
        Err(_) => (vec![], 0, 0),
    };

    let (plugins2, audio_count2, midi_count2) = match parse_result2 {
        Ok(als_info) => (
            als_info.plugins.iter().map(|p| p.name.clone()).collect(),
            als_info.audio_track_count,
            als_info.midi_track_count,
        ),
        Err(_) => (vec![], 0, 0),
    };

    // Calculate plugin differences
    let plugins1_set: std::collections::HashSet<_> = plugins1.iter().collect();
    let plugins2_set: std::collections::HashSet<_> = plugins2.iter().collect();
    
    let plugins_added: Vec<String> = plugins2_set.difference(&plugins1_set).cloned().cloned().collect();
    let plugins_removed: Vec<String> = plugins1_set.difference(&plugins2_set).cloned().cloned().collect();

    Ok(SnapshotDiff {
        snapshot1_id,
        snapshot2_id,
        size1_bytes: size1,
        size2_bytes: size2,
        size_delta_bytes: size2 - size1,
        created_at1: snap1.created_at,
        created_at2: snap2.created_at,
        time_diff_seconds,
        plugins_added,
        plugins_removed,
        audio_tracks_added: audio_count2 - audio_count1,
        audio_tracks_removed: audio_count1 - audio_count2,
        midi_tracks_added: midi_count2 - midi_count1,
        midi_tracks_removed: midi_count1 - midi_count2,
    })
}


