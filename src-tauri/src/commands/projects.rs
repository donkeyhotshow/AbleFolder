use tauri::State;
use crate::db::DbState;
use crate::db::models::*;
use crate::db::queries;

#[tauri::command]
pub fn get_projects(state: State<DbState>, filters: ProjectFilters) -> Result<Vec<Project>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_projects(&conn, &filters)
}

#[tauri::command]
pub fn get_project_detail(state: State<DbState>, id: i64) -> Result<ProjectDetail, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_project_detail(&conn, id)
}

#[tauri::command]
pub fn update_project(
    state: State<DbState>,
    id: i64,
    name: Option<String>,
    status: Option<String>,
    rating: Option<i64>,
    bpm: Option<f64>,
    in_rotation: Option<bool>,
    notes: Option<String>,
    genre_label: Option<String>,
    musical_key: Option<String>,
    archived: Option<bool>,
    progress: Option<i64>,
) -> Result<Project, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::update_project(&conn, id, name, status, rating, bpm, in_rotation, notes, genre_label, musical_key, archived, progress)
}

#[tauri::command]
pub fn get_all_genres(state: State<DbState>) -> Result<Vec<String>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_all_genres(&conn)
}

#[tauri::command]
pub fn get_similar_projects(state: State<DbState>, id: i64) -> Result<Vec<SimilarProject>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_similar_projects(&conn, id)
}



#[tauri::command]
pub fn get_unused_samples(state: State<DbState>, id: i64) -> Result<Vec<queries::CleanupItem>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_unused_samples(&conn, id)
}

#[tauri::command]
pub fn delete_unused_samples(state: State<DbState>, id: i64, paths: Vec<String>) -> Result<u64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::delete_unused_samples(&conn, id, paths)
}

#[tauri::command]
pub fn generate_song_name() -> String {
    queries::generate_song_name()
}

/// Bulk-update multiple projects with the same field values.
#[tauri::command]
pub fn bulk_update_projects(
    state: State<DbState>,
    ids: Vec<i64>,
    name: Option<String>,
    status: Option<String>,
    rating: Option<i64>,
    bpm: Option<f64>,
    in_rotation: Option<bool>,
    notes: Option<String>,
    genre_label: Option<String>,
    musical_key: Option<String>,
    archived: Option<bool>,
    progress: Option<i64>,
) -> Result<Vec<Project>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut updated = Vec::new();

    for id in ids {
        let project = queries::update_project(
            &conn,
            id,
            name.clone(),
            status.clone(),
            rating,
            bpm,
            in_rotation,
            notes.clone(),
            genre_label.clone(),
            musical_key.clone(),
            archived,
            progress,
        )?;
        updated.push(project);
    }

    Ok(updated)
}
