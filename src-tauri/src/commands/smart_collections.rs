use tauri::State;

use crate::db::{DbState, models::{SmartCollection, ProjectFilters, Project}};
use crate::db::queries;

#[tauri::command]
pub fn get_smart_collections(state: State<DbState>) -> Result<Vec<SmartCollection>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_smart_collections(&conn)
}

#[tauri::command]
pub fn create_smart_collection(
    state: State<DbState>,
    name: String,
    rules: ProjectFilters,
    is_pinned: bool,
) -> Result<SmartCollection, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let rules_json = serde_json::to_string(&rules).map_err(|e| e.to_string())?;
    queries::create_smart_collection(&conn, &name, &rules_json, is_pinned)
}

#[tauri::command]
pub fn update_smart_collection(
    state: State<DbState>,
    id: i64,
    name: String,
    rules: ProjectFilters,
    is_pinned: bool,
) -> Result<SmartCollection, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let rules_json = serde_json::to_string(&rules).map_err(|e| e.to_string())?;
    queries::update_smart_collection(&conn, id, &name, &rules_json, is_pinned)
}

#[tauri::command]
pub fn delete_smart_collection(state: State<DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::delete_smart_collection(&conn, id)
}

#[tauri::command]
pub fn evaluate_smart_collection(
    state: State<DbState>,
    id: i64,
) -> Result<Vec<Project>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::evaluate_smart_collection(&conn, id)
}

