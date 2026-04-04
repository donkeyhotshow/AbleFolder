//! Live Launcher - launches Ableton Live and opens projects
//! Based on Ableton-Hub's live_launcher.py

use std::process::Command;
use serde::{Deserialize, Serialize};

use super::live_detector::LiveVersion;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchResult {
    pub success: bool,
    pub pid: Option<u32>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchOptions {
    pub project_path: Option<String>,
    pub live_path: Option<String>,
    pub remember_window_size: bool,
    pub disable_gpusmoothing: bool,
}

/// Launch Ableton Live with optional project
#[tauri::command]
pub fn launch_live(options: LaunchOptions) -> Result<LaunchResult, String> {
    let live_path = options.live_path.clone();
    
    // If no path provided, try to detect Live
    let live_exe = if let Some(path) = live_path {
        path
    } else {
        // Detect Live versions
        let detection = super::live_detector::detect_live_versions()?;
        
        if let Some(default) = detection.default_path {
            default
        } else {
            return Ok(LaunchResult {
                success: false,
                pid: None,
                error: Some("No Ableton Live installation found".to_string()),
            });
        }
    };
    
    // Build arguments
    let mut args = Vec::new();
    
    if options.remember_window_size {
        args.push("--remember-window-size".to_string());
    }
    
    if options.disable_gpusmoothing {
        args.push("--disable-gpu-smoothing".to_string());
    }
    
    // Add project path if provided
    if let Some(project) = options.project_path {
        args.push(project);
    }
    
    // Launch Live
    #[cfg(target_os = "windows")]
    {
        let output = Command::new(&live_exe)
            .args(&args)
            .spawn();
            
        match output {
            Ok(child) => {
                Ok(LaunchResult {
                    success: true,
                    pid: Some(child.id()),
                    error: None,
                })
            }
            Err(e) => {
                Ok(LaunchResult {
                    success: false,
                    pid: None,
                    error: Some(format!("Failed to launch: {}", e)),
                })
            }
        }
    }
    
    #[cfg(target_os = "macos")]
    {
        let mut cmd = Command::new("open");
        cmd.arg("-a");
        
        // Extract app name from path
        let app_name = std::path::Path::new(&live_exe)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Ableton Live");
        
        cmd.arg(app_name);
        
        if let Some(project) = options.project_path {
            cmd.arg(project);
        }
        
        let output = cmd.output();
        
        match output {
            Ok(out) => {
                if out.status.success() {
                    // Get PID of running Live (this is approximate)
                    Ok(LaunchResult {
                        success: true,
                        pid: None, // macOS doesn't easily give us the PID
                        error: None,
                    })
                } else {
                    Ok(LaunchResult {
                        success: false,
                        pid: None,
                        error: Some(String::from_utf8_lossy(&out.stderr).to_string()),
                    })
                }
            }
            Err(e) => {
                Ok(LaunchResult {
                    success: false,
                    pid: None,
                    error: Some(format!("Failed to launch: {}", e)),
                })
            }
        }
    }
    
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let output = Command::new(&live_exe)
            .args(&args)
            .spawn();
            
        match output {
            Ok(child) => {
                Ok(LaunchResult {
                    success: true,
                    pid: Some(child.id()),
                    error: None,
                })
            }
            Err(e) => {
                Ok(LaunchResult {
                    success: false,
                    pid: None,
                    error: Some(format!("Failed to launch: {}", e)),
                })
            }
        }
    }
}

/// Open a project in already running Ableton Live (via Live's internal protocol)
#[tauri::command]
pub fn open_project_in_running_live(project_path: String) -> Result<LaunchResult, String> {
    // This would require OSC or other IPC mechanism
    // For now, just use regular launch
    launch_live(LaunchOptions {
        project_path: Some(project_path),
        live_path: None,
        remember_window_size: false,
        disable_gpusmoothing: false,
    })
}

/// Check if Live is currently running
#[tauri::command]
pub fn is_live_running() -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("tasklist")
            .args(&["/FI", "IMAGENAME eq Ableton Live*.exe"])
            .output();
            
        match output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                Ok(stdout.contains("Ableton"))
            }
            Err(_) => Ok(false),
        }
    }
    
    #[cfg(target_os = "macos")]
    {
        let output = Command::new("pgrep")
            .arg("-f")
            .arg("Ableton Live")
            .output();
            
        match output {
            Ok(out) => Ok(!out.stdout.is_empty()),
            Err(_) => Ok(false),
        }
    }
    
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let output = Command::new("pgrep")
            .arg("-f")
            .arg("Ableton")
            .output();
            
        match output {
            Ok(out) => Ok(!out.stdout.is_empty()),
            Err(_) => Ok(false),
        }
    }
}
