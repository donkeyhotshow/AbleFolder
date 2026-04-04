use crate::db::DbState;
use crate::db::models::Project;
use tauri::State;
use serde::Serialize;
use rusqlite::params;

#[derive(Serialize)]
pub struct PluginUsage {
    pub name: String,
    pub plugin_type: String, // "vst", "au", etc.
    pub usage_count: i64,
}

#[tauri::command]
pub fn get_plugin_usage_stats(state: State<DbState>) -> Result<Vec<PluginUsage>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    
    let mut stmt = conn.prepare(
        "SELECT name, plugin_type, COUNT(*) as cnt 
         FROM project_plugins 
         GROUP BY name, plugin_type 
         ORDER BY cnt DESC"
    ).map_err(|e| e.to_string())?;
    
    let rows = stmt.query_map([], |row| {
        Ok(PluginUsage {
            name: row.get(0)?,
            plugin_type: row.get(1)?,
            usage_count: row.get(2)?,
        })
    }).map_err(|e| e.to_string())?;
    
    let stats: Vec<PluginUsage> = rows.filter_map(|r| r.ok()).collect();
    Ok(stats)
}

#[tauri::command]
pub fn find_projects_with_plugin(state: State<DbState>, plugin_name: String) -> Result<Vec<Project>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    
    // We need to fetch full project objects. 
    // This is a simplified version, ideally we'd use crate::db::queries::get_projects 
    // but with a custom filter.
    
    let mut stmt = conn.prepare(
        "SELECT p.id FROM projects p 
         JOIN project_plugins pp ON pp.project_id = p.id 
         WHERE pp.name LIKE ?1"
    ).map_err(|e| e.to_string())?;
    
    let project_ids: Vec<i64> = stmt.query_map(params![format!("%{}%", plugin_name)], |row| row.get(0))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    
    let mut result = Vec::new();
    for id in project_ids {
        if let Ok(p) = crate::db::queries::get_project_by_id(&conn, id) {
            result.push(p);
        }
    }
    
    Ok(result)
}
