//! Live Detector - detects installed Ableton Live versions
//! Based on Ableton-Hub's live_detector.py

use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveVersion {
    pub version: String,
    pub path: String,
    pub build: Option<String>,
    pub is_suite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveDetectionResult {
    pub versions: Vec<LiveVersion>,
    pub default_path: Option<String>,
}

/// Get all detected Live versions
#[tauri::command]
pub fn detect_live_versions() -> Result<LiveDetectionResult, String> {
    let mut versions = Vec::new();
    
    #[cfg(target_os = "windows")]
    {
        versions = detect_windows();
    }
    
    #[cfg(target_os = "macos")]
    {
        versions = detect_macos();
    }
    
    #[cfg(target_os = "linux")]
    {
        versions = detect_linux();
    }
    
    // Sort by version (newest first)
    versions.sort_by(|a, b| b.version.cmp(&a.version));
    
    let default_path = versions.first().map(|v| v.path.clone());
    
    Ok(LiveDetectionResult {
        versions,
        default_path,
    })
}

#[cfg(target_os = "windows")]
fn detect_windows() -> Vec<LiveVersion> {
    let mut versions = Vec::new();
    
    // Common installation paths on Windows
    let paths_to_check = vec![
        PathBuf::from(r"C:\Program Files\Ableton"),
        PathBuf::from(r"C:\Program Files (x86)\Ableton"),
    ];
    
    for base_path in paths_to_check {
        if !base_path.exists() {
            continue;
        }
        
        if let Ok(entries) = std::fs::read_dir(&base_path) {
            for entry in entries.flatten() {
                let dir_path = entry.path();
                if !dir_path.is_dir() {
                    continue;
                }
                
                let dir_name = dir_path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                
                // Look for Live X.X.X folders
                if dir_name.starts_with("Live ") {
                    let version = dir_name.trim_start_matches("Live ").to_string();
                    
                    // Find the executable - try known names in order
                    let candidate_names = [
                        "Ableton Live Standard.exe",
                        "Ableton Live Suite.exe",
                        "Ableton Live 11 Standard.exe",
                        "Ableton Live 11 Suite.exe",
                        "Ableton Live 12 Standard.exe",
                        "Ableton Live 12 Suite.exe",
                    ];
                    
                    let exe_path_buf = dir_path.join("Program");
                    
                    // First try known exact names
                    let mut found_exe: Option<std::path::PathBuf> = None;
                    for name in &candidate_names {
                        let candidate = exe_path_buf.join(name);
                        if candidate.exists() {
                            found_exe = Some(candidate);
                            break;
                        }
                    }
                    
                    // If not found, scan the Program directory for any Ableton exe
                    if found_exe.is_none() {
                        if let Ok(sub_entries) = std::fs::read_dir(&exe_path_buf) {
                            for sub in sub_entries.flatten() {
                                let sub_path = sub.path();
                                let sub_name = sub_path.file_name()
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("");
                                if sub_name.starts_with("Ableton Live") && sub_name.ends_with(".exe") && sub_path.exists() {
                                    found_exe = Some(sub_path);
                                    break;
                                }
                            }
                        }
                    }
                    
                    if let Some(final_exe) = found_exe {
                        versions.push(LiveVersion {
                            version,
                            path: final_exe.to_string_lossy().to_string(),
                            build: None,
                            is_suite: final_exe.to_string_lossy().contains("Suite"),
                        });
                    }

                }
            }
        }
    }
    
    versions
}

#[cfg(target_os = "macos")]
fn detect_macos() -> Vec<LiveVersion> {
    let mut versions = Vec::new();
    
    let paths_to_check = vec![
        PathBuf::from("/Applications"),
        dirs::home_dir().map(|h| h.join("Applications")),
    ];
    
    for base_path in paths_to_check.into_iter().flatten() {
        if !base_path.exists() {
            continue;
        }
        
        if let Ok(entries) = std::fs::read_dir(&base_path) {
            for entry in entries.flatten() {
                let dir_path = entry.path();
                let dir_name = dir_path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                
                if dir_name.starts_with("Ableton Live") {
                    // Extract version
                    let version = dir_name
                        .trim_start_matches("Ableton Live ")
                        .trim_end_matches(".app")
                        .to_string();
                    
                    versions.push(LiveVersion {
                        version,
                        path: dir_path.to_string_lossy().to_string(),
                        build: None,
                        is_suite: dir_name.contains("Suite"),
                    });
                }
            }
        }
    }
    
    versions
}

#[cfg(target_os = "linux")]
fn detect_linux() -> Vec<LiveVersion> {
    let mut versions = Vec::new();
    
    let paths_to_check = vec![
        PathBuf::from("/opt"),
        PathBuf::from("/usr/share"),
    ];
    
    for base_path in paths_to_check {
        if !base_path.exists() {
            continue;
        }
        
        if let Ok(entries) = std::fs::read_dir(&base_path) {
            for entry in entries.flatten() {
                let dir_path = entry.path();
                let dir_name = dir_path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                
                if dir_name.starts_with("Ableton Live") {
                    let version = dir_name
                        .trim_start_matches("Ableton Live ")
                        .to_string();
                    
                    versions.push(LiveVersion {
                        version,
                        path: dir_path.to_string_lossy().to_string(),
                        build: None,
                        is_suite: dir_name.contains("Suite"),
                    });
                }
            }
        }
    }
    
    versions
}
