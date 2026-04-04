use tauri::State;

use crate::db::DbState;
use crate::db::queries;
use crate::db::models::{HealthOverview, HealthIssue};

#[derive(serde::Serialize)]
pub struct ProjectHealthReport {
    pub missing_plugins: i64,
    pub missing_samples: i64,
    pub orphan_samples: i64,
    pub score: i64,
    pub level: String,
}

#[tauri::command]
pub fn recalculate_all_project_health(state: State<DbState>) -> Result<usize, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare("SELECT id FROM projects WHERE missing = 0")
        .map_err(|e| e.to_string())?;

    let ids: Vec<i64> = stmt
        .query_map([], |row| row.get(0))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();

    let mut updated = 0usize;
    for id in ids {
        if queries::calculate_project_health(&conn, id).is_ok() {
            updated += 1;
        }
    }

    Ok(updated)
}

#[tauri::command]
pub fn calculate_project_health(state: State<DbState>, id: i64) -> Result<(i64, String), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::calculate_project_health(&conn, id)
}

#[tauri::command]
pub fn get_project_health_report(state: State<DbState>, project_id: i64) -> Result<ProjectHealthReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let project_path: String = conn.query_row(
        "SELECT project_path FROM projects WHERE id = ?1",
        rusqlite::params![project_id],
        |row| row.get(0),
    ).map_err(|e| e.to_string())?;
    
    let (missing_plugins, missing_samples, orphan_samples) =
        queries::get_project_health_report(&conn, project_id, &project_path)?;
    
    let (score, level) = queries::calculate_project_health(&conn, project_id)?;

    Ok(ProjectHealthReport {
        missing_plugins,
        missing_samples,
        orphan_samples,
        score,
        level,
    })
}


#[tauri::command]
pub fn get_health_dashboard_summary(state: State<DbState>) -> Result<HealthOverview, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_health_overview(&conn)
}

#[tauri::command]
pub fn get_health_issues_breakdown(state: State<DbState>) -> Result<Vec<HealthIssue>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_health_issues(&conn)
}

