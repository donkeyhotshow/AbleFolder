use tauri::State;

use crate::db::{queries, DbState};
use crate::osc_control;

fn assert_osc_enabled(state: &State<DbState>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let enabled = queries::get_setting(&conn, "experimental_osc_enabled")?
        .unwrap_or_else(|| "false".to_string());
    if enabled != "true" {
        return Err("OSC is disabled. Enable Experimental OSC in Settings.".to_string());
    }
    Ok(())
}

#[tauri::command]
pub fn osc_play(state: State<DbState>, host: String, port: u16) -> Result<(), String> {
    assert_osc_enabled(&state)?;
    osc_control::play(&host, port)
}

#[tauri::command]
pub fn osc_stop(state: State<DbState>, host: String, port: u16) -> Result<(), String> {
    assert_osc_enabled(&state)?;
    osc_control::stop(&host, port)
}

#[tauri::command]
pub fn osc_set_tempo(state: State<DbState>, host: String, port: u16, bpm: f64) -> Result<(), String> {
    assert_osc_enabled(&state)?;
    osc_control::set_tempo(&host, port, bpm)
}

#[tauri::command]
pub fn osc_toggle_click(
    state: State<DbState>,
    host: String,
    port: u16,
    enabled: bool,
) -> Result<(), String> {
    assert_osc_enabled(&state)?;
    osc_control::toggle_click(&host, port, enabled)
}
