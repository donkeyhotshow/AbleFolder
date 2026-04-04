//! Plugin Fix Service - fixes plugin references in Ableton projects
//! Based on Ableton-Hub's plugin_fix_service.py

use std::process::Command;
use serde::{Deserialize, Serialize};
use crate::db::DbState;
use tauri::State;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginFixResult {
    pub status: String,
    pub project_path: String,
    pub fixed_count: i32,
    pub dry_run: bool,
    pub message: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginFixOptions {
    pub project_path: String,
    pub dry_run: bool,
    pub use_abletoolz: bool,
}

/// Fix plugins in a project using abletoolz or built-in methods
#[tauri::command]
pub fn fix_project_plugins(
    options: PluginFixOptions,
    state: State<DbState>,
) -> Result<PluginFixResult, String> {
    let project_path = &options.project_path;
    
    // Check if abletoolz is available
    if options.use_abletoolz {
        let result = fix_with_abletoolz(project_path, options.dry_run);
        if result.is_ok() {
            return result;
        }
        // Fall through to built-in method
    }
    
    // Use built-in plugin fix (database-based)
    fix_with_database(project_path, options.dry_run, state)
}

/// Try to fix plugins using abletoolz
fn fix_with_abletoolz(project_path: &str, dry_run: bool) -> Result<PluginFixResult, String> {
    // Try to find abletoolz
    let abletoolz_path = find_abletoolz();
    
    if let Some(path) = abletoolz_path {
        let mut cmd = Command::new(&path);
        cmd.arg("fix-plugins")
            .arg(project_path);
            
        if dry_run {
            cmd.arg("--dry-run");
        }
        
        match cmd.output() {
            Ok(output) => {
                if output.status.success() {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    // Parse output for fixed count
                    let fixed_count = parse_fixed_count(&stdout);
                    
                    return Ok(PluginFixResult {
                        status: "fixed".to_string(),
                        project_path: project_path.to_string(),
                        fixed_count,
                        dry_run,
                        message: Some(stdout.to_string()),
                        error: None,
                    });
                } else {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    return Ok(PluginFixResult {
                        status: "error".to_string(),
                        project_path: project_path.to_string(),
                        fixed_count: 0,
                        dry_run,
                        message: None,
                        error: Some(stderr.to_string()),
                    });
                }
            }
            Err(e) => {
                return Ok(PluginFixResult {
                    status: "error".to_string(),
                    project_path: project_path.to_string(),
                    fixed_count: 0,
                    dry_run,
                    message: None,
                    error: Some(format!("Failed to run abletoolz: {}", e)),
                });
            }
        }
    }
    
    Ok(PluginFixResult {
        status: "unavailable".to_string(),
        project_path: project_path.to_string(),
        fixed_count: 0,
        dry_run,
        message: Some("abletoolz not found".to_string()),
        error: None,
    })
}

/// Find abletoolz executable
fn find_abletoolz() -> Option<String> {
    // Check common locations
    let paths_to_check = vec![
        "abletoolz",
        "abletoolz.exe",
        "abletoolz.cmd",
    ];
    
    // Check if it's in PATH
    for path in paths_to_check {
        if Command::new("where").arg(path).output().is_ok() {
            return Some(path.to_string());
        }
    }
    
    None
}

/// Parse fixed count from abletoolz output
fn parse_fixed_count(output: &str) -> i32 {
    // Look for patterns like "Fixed 5 plugins" or similar
    for line in output.lines() {
        if line.to_lowercase().contains("fixed") {
            // Try to extract number
            let words: Vec<&str> = line.split_whitespace().collect();
            for (i, word) in words.iter().enumerate() {
                if word.to_lowercase() == "fixed" && i + 1 < words.len() {
                    if let Ok(num) = words[i + 1].parse::<i32>() {
                        return num;
                    }
                }
            }
        }
    }
    0
}

/// Fix plugins using database (built-in method)
fn fix_with_database(
    project_path: &str,
    dry_run: bool,
    state: State<DbState>,
) -> Result<PluginFixResult, String> {
    // This would involve:
    // 1. Loading the project ALS file
    // 2. Finding plugin references
    // 3. Checking against known plugins in database
    // 4. Fixing missing/broken references
    
    // For now, return a placeholder
    Ok(PluginFixResult {
        status: "not_implemented".to_string(),
        project_path: project_path.to_string(),
        fixed_count: 0,
        dry_run,
        message: Some("Built-in plugin fix not yet implemented. Use abletoolz.".to_string()),
        error: None,
    })
}

/// Get plugin fix settings
#[tauri::command]
pub fn get_plugin_fix_settings(state: State<DbState>) -> Result<serde_json::Value, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    
    let abletoolz_path = crate::db::queries::get_setting(&conn, "abletoolz_path")
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    
    Ok(serde_json::json!({
        "abletoolz_path": abletoolz_path,
        "available": find_abletoolz().is_some()
    }))
}

/// Set plugin fix settings
#[tauri::command]
pub fn set_plugin_fix_settings(
    state: State<DbState>,
    abletoolz_path: Option<String>,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    
    if let Some(path) = abletoolz_path {
        crate::db::queries::set_setting(&conn, "abletoolz_path", Some(&path))
            .map_err(|e| e.to_string())?;
    }
    
    Ok(())
}
