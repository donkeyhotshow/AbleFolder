use tauri::State;
use crate::db::{queries, models::{Collection, Project}};
use crate::DbState;

#[tauri::command]
pub fn get_collections(state: State<'_, DbState>) -> Result<Vec<Collection>, String> {
    let conn = state.0.lock().map_err(|_| "Failed to lock database")?;
    queries::get_collections(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_collection(state: State<'_, DbState>, name: &str, description: &str) -> Result<Collection, String> {
    let conn = state.0.lock().map_err(|_| "Failed to lock database")?;
    queries::create_collection(&conn, name, description).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_collection(state: State<'_, DbState>, id: i64, name: &str, description: &str) -> Result<Collection, String> {
    let conn = state.0.lock().map_err(|_| "Failed to lock database")?;
    queries::update_collection(&conn, id, name, description).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_collection(state: State<'_, DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "Failed to lock database")?;
    queries::delete_collection(&conn, id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_collection_projects(state: State<'_, DbState>, collection_id: i64) -> Result<Vec<Project>, String> {
    let conn = state.0.lock().map_err(|_| "Failed to lock database")?;
    queries::get_collection_projects(&conn, collection_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_project_to_collection(state: State<'_, DbState>, collection_id: i64, project_id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "Failed to lock database")?;
    queries::add_project_to_collection(&conn, collection_id, project_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_project_from_collection(state: State<'_, DbState>, collection_id: i64, project_id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "Failed to lock database")?;
    queries::remove_project_from_collection(&conn, collection_id, project_id).map_err(|e| e.to_string())
}
