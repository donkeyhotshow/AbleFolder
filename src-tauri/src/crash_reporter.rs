use serde_json::json;
use std::collections::HashMap;
use log::{info, warn, error};

/// Crash report data structure
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct CrashReport {
    pub timestamp: String,
    pub version: String,
    pub platform: String,
    pub error_message: String,
    pub stack_trace: Option<String>,
    pub component_stack: Option<String>,
    pub user_agent: Option<String>,
    pub additional_context: HashMap<String, String>,
}

/// Report a crash to the crash reporting service
pub async fn report_crash(
    error: String,
    stack: Option<String>,
    component_stack: Option<String>,
) -> Result<(), String> {
    let report = CrashReport {
        timestamp: chrono::Utc::now().to_rfc3339(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        platform: std::env::consts::OS.to_string(),
        error_message: error,
        stack_trace: stack,
        component_stack,
        user_agent: Some(format!("AbleFolder/{}", env!("CARGO_PKG_VERSION"))),
        additional_context: get_system_context(),
    };

    // Log locally first
    error!("Crash reported: {}", report.error_message);
    
    // Try to send to crash reporting service (if configured)
    if let Some(endpoint) = get_crash_reporting_endpoint() {
        match send_crash_report(&endpoint, &report).await {
            Ok(_) => {
                info!("Crash report sent successfully");
            }
            Err(e) => {
                warn!("Failed to send crash report: {}", e);
                // Still save locally as fallback
                save_crash_report_locally(&report)?;
            }
        }
    } else {
        // No remote endpoint configured, save locally
        save_crash_report_locally(&report)?;
    }

    Ok(())
}

/// Get crash reporting endpoint from environment or config
fn get_crash_reporting_endpoint() -> Option<String> {
    // Check for Sentry DSN or other crash reporting service
    std::env::var("CRASH_REPORTING_ENDPOINT").ok()
        .or_else(|| option_env!("CRASH_REPORTING_ENDPOINT").map(String::from))
}

/// Send crash report to remote service
async fn send_crash_report(endpoint: &str, report: &CrashReport) -> Result<(), String> {
    let client = reqwest::Client::new();
    
    let response = client
        .post(endpoint)
        .header("Content-Type", "application/json")
        .header("User-Agent", &report.user_agent.as_ref().unwrap_or(&"AbleFolder".to_string()))
        .json(report)
        .send()
        .await
        .map_err(|e| format!("Failed to send crash report: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Crash reporting service returned: {}", response.status()));
    }

    Ok(())
}

/// Save crash report to local file as fallback
fn save_crash_report_locally(report: &CrashReport) -> Result<(), String> {
    let app_data_dir = dirs_next::data_dir()
        .ok_or("Failed to get app data directory")?
        .join("AbleFolder")
        .join("crash_reports");

    std::fs::create_dir_all(&app_data_dir)
        .map_err(|e| format!("Failed to create crash reports directory: {}", e))?;

    let filename = format!("crash_{}.json", 
        chrono::Utc::now().format("%Y%m%d_%H%M%S"));
    let filepath = app_data_dir.join(filename);

    let json_content = serde_json::to_string_pretty(report)
        .map_err(|e| format!("Failed to serialize crash report: {}", e))?;

    std::fs::write(&filepath, json_content)
        .map_err(|e| format!("Failed to write crash report to {}: {}", filepath.display(), e))?;

    info!("Crash report saved locally: {}", filepath.display());
    Ok(())
}

/// Collect system context for crash reports
fn get_system_context() -> HashMap<String, String> {
    let mut context = HashMap::new();
    
    context.insert("os".to_string(), std::env::consts::OS.to_string());
    context.insert("arch".to_string(), std::env::consts::ARCH.to_string());
    context.insert("family".to_string(), std::env::consts::FAMILY.to_string());
    
    if let Ok(hostname) = hostname::get() {
        if let Some(hostname_str) = hostname.to_str() {
            // Only include first part of hostname for privacy
            let hostname_part = hostname_str.split('.').next().unwrap_or("unknown");
            context.insert("hostname".to_string(), hostname_part.to_string());
        }
    }
    
    // Add memory info if available
    #[cfg(target_os = "windows")]
    {
        // Windows-specific memory info could be added here
        context.insert("platform_specific".to_string(), "windows".to_string());
    }
    
    #[cfg(target_os = "macos")]
    {
        // macOS-specific info could be added here
        context.insert("platform_specific".to_string(), "macos".to_string());
    }
    
    #[cfg(target_os = "linux")]
    {
        // Linux-specific info could be added here
        context.insert("platform_specific".to_string(), "linux".to_string());
    }
    
    context
}

/// Clean up old crash reports (keep only last 10)
pub fn cleanup_old_crash_reports() -> Result<(), String> {
    let app_data_dir = dirs_next::data_dir()
        .ok_or("Failed to get app data directory")?
        .join("AbleFolder")
        .join("crash_reports");

    if !app_data_dir.exists() {
        return Ok(());
    }

    let mut crash_files: Vec<_> = std::fs::read_dir(&app_data_dir)
        .map_err(|e| format!("Failed to read crash reports directory: {}", e))?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if path.extension()? == "json" && 
               path.file_name()?.to_str()?.starts_with("crash_") {
                Some((path, entry.metadata().ok()?.modified().ok()?))
            } else {
                None
            }
        })
        .collect();

    // Sort by modification time (newest first)
    crash_files.sort_by(|a, b| b.1.cmp(&a.1));

    // Remove files beyond the first 10
    for (path, _) in crash_files.into_iter().skip(10) {
        if let Err(e) = std::fs::remove_file(&path) {
            warn!("Failed to remove old crash report {}: {}", path.display(), e);
        } else {
            info!("Removed old crash report: {}", path.display());
        }
    }

    Ok(())
}
