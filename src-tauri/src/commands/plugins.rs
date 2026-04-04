use tauri::State;

use crate::db::DbState;
use crate::plugins;

#[tauri::command]
pub fn scan_installed_plugins(state: State<DbState>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    plugins::scan_installed_plugins(&conn)
}

#[tauri::command]
pub fn get_installed_plugins(state: State<DbState>) -> Result<Vec<plugins::InstalledPlugin>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    plugins::get_installed_plugins(&conn)
}

