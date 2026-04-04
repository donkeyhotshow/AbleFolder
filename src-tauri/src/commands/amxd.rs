use tauri::State;

use crate::db::queries;
use crate::db::DbState;
use crate::amxd;

#[tauri::command]
pub fn scan_amxd_library(state: State<DbState>) -> Result<amxd::AmxdScanResult, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    amxd::scan_amxd_library(&conn)
}

#[tauri::command]
pub fn get_amxd_devices(state: State<DbState>) -> Result<Vec<crate::db::models::AmxdDevice>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_amxd_devices(&conn)
}

#[tauri::command]
pub fn get_amxd_device_detail(
    state: State<DbState>,
    device_id: i64,
) -> Result<
    (
        crate::db::models::AmxdDevice,
        Vec<crate::db::models::AmxdPreset>,
    ),
    String,
> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_amxd_device_by_id(&conn, device_id)
}

#[tauri::command]
pub fn get_projects_using_amxd(
    state: State<DbState>,
    device_id: i64,
) -> Result<Vec<(i64, String)>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_projects_using_amxd(&conn, device_id)
}

#[tauri::command]
pub fn get_project_amxd_usage(
    state: State<DbState>,
    project_id: i64,
) -> Result<Vec<crate::db::models::AmxdUsage>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_project_amxd_usage(&conn, project_id)
}
