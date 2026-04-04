use crate::db::DbState;
use crate::db::{models::LiveInstallation, queries};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State};
use std::collections::HashMap;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct AbletonOption {
    pub key: String,
    pub description: String,
    pub enabled: bool,
}

fn get_prefs_base_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        dirs_next::data_dir().map(|p| p.join("Ableton"))
    }
    #[cfg(target_os = "macos")]
    {
        dirs_next::home_dir().map(|p| p.join("Library/Preferences/Ableton"))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    None
}

fn get_options_txt_path(app: &AppHandle) -> Result<PathBuf, String> {
    let state = app.state::<DbState>();
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    
    let installs = queries::get_live_installations(&conn)?;
    let default_install = installs.iter().find(|i| i.is_default)
        .ok_or_else(|| "No default Ableton installation found. Please configure it in Settings.".to_string())?;

    let base_dir = get_prefs_base_dir().ok_or("Could not find Ableton Preferences directory.")?;
    
    // Version in DB is e.g. "Ableton Live 12 Suite"
    // Folder name is "Live 12.0.2" or similar.
    // Actually, Live versions are usually stored like "Live 12.0.2" in the Preferences folder.
    // Let's try to match the version from the install path or version string.
    
    let version_parts: Vec<&str> = default_install.version.split_whitespace().collect();
    let version_num = version_parts.iter().find(|p| p.chars().next().unwrap_or(' ').is_numeric())
        .ok_or_else(|| format!("Could not parse version number from '{}'", default_install.version))?;

    // On Windows, there might be multiple folders like "Live 11.3.21", "Live 12.0.2"
    // We should find the folder that starts with "Live {version_num}"
    
    if !base_dir.exists() {
        return Err(format!("Ableton path does not exist: {:?}", base_dir));
    }

    let entries = fs::read_dir(&base_dir).map_err(|e| e.to_string())?;
    let mut best_folder = None;
    
    for entry in entries.flatten() {
        if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with(&format!("Live {}", version_num)) {
                best_folder = Some(entry.path().join("Preferences/Options.txt"));
            }
        }
    }

    best_folder.ok_or_else(|| format!("Could not find Preferences folder for version {}", version_num))
}

#[tauri::command]
pub fn get_ableton_options(app: AppHandle) -> Result<Vec<AbletonOption>, String> {
    let path = get_options_txt_path(&app)?;
    
    let mut current_options = HashMap::new();
    if path.exists() {
        let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('-') {
                current_options.insert(line.to_string(), true);
            }
        }
    }

    let known_options = vec![
        ("-EnableMapToSiblings", "Adds 'Map to all siblings' to context menus for similar devices."),
        ("-ShowDeviceSlots", "Displays track device slots in Session view mixer."),
        ("-EnableArmOnSelection", "Automatically arms a track when it is selected."),
        ("-PluginAutoPopulateThreshold=-1", "Always show parameters for any loaded plugin."),
        ("-ThinningAggressiveness=0", "High resolution automation (no thinning)."),
        ("-NoVstStartupScan", "Don't scan VSTs at startup."),
    ];

    let mut result = Vec::new();
    for (key, desc) in known_options {
        result.push(AbletonOption {
            key: key.to_string(),
            description: desc.to_string(),
            enabled: current_options.contains_key(key),
        });
    }

    Ok(result)
}

#[tauri::command]
pub fn set_ableton_option(app: AppHandle, key: String, enabled: bool) -> Result<(), String> {
    let path = get_options_txt_path(&app)?;
    
    let mut options = Vec::new();
    if path.exists() {
        let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line == &key {
                continue;
            }
            options.push(line.to_string());
        }
    }

    if enabled {
        options.push(key);
    }

    // Ensure directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    fs::write(&path, options.join("\n")).map_err(|e| e.to_string())?;
    
    Ok(())
}
