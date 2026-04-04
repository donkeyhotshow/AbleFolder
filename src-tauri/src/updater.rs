use tauri_plugin_updater::UpdaterExt;
use tauri::{AppHandle, Manager};
use log::{info, warn, error};

/// Check for updates and return update info if available
pub async fn check_for_updates(app: &AppHandle) -> Result<Option<UpdateInfo>, String> {
    let updater = app.updater_builder().build()
        .map_err(|e| format!("Failed to build updater: {}", e))?;

    match updater.check().await {
        Ok(Some(update)) => {
            info!("Update available: {} -> {}", 
                  app.package_info().version, 
                  update.version);
            
            Ok(Some(UpdateInfo {
                version: update.version.to_string(),
                notes: update.body.unwrap_or_default(),
                date: update.date.map(|d| d.to_string()),
                download_url: update.download_url.to_string(),
            }))
        }
        Ok(None) => {
            info!("No updates available");
            Ok(None)
        }
        Err(e) => {
            error!("Failed to check for updates: {}", e);
            Err(format!("Update check failed: {}", e))
        }
    }
}

/// Download and install an update
pub async fn download_and_install_update(app: &AppHandle) -> Result<(), String> {
    let updater = app.updater_builder().build()
        .map_err(|e| format!("Failed to build updater: {}", e))?;

    match updater.check().await {
        Ok(Some(update)) => {
            info!("Downloading update: {}", update.version);
            
            // Download and install the update
            update.download_and_install(|chunk_length, content_length| {
                if let Some(total) = content_length {
                    let progress = (chunk_length as f64 / total as f64) * 100.0;
                    info!("Download progress: {:.1}%", progress);
                }
            }).await
            .map_err(|e| format!("Failed to download and install update: {}", e))?;

            info!("Update installed successfully. Restart required.");
            Ok(())
        }
        Ok(None) => {
            Err("No updates available".to_string())
        }
        Err(e) => {
            error!("Failed to check for updates: {}", e);
            Err(format!("Update check failed: {}", e))
        }
    }
}

/// Restart the application to apply updates
pub fn restart_app(app: &AppHandle) -> Result<(), String> {
    info!("Restarting application to apply updates");
    app.restart();
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub notes: String,
    pub date: Option<String>,
    pub download_url: String,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct UpdateStatus {
    pub checking: bool,
    pub available: bool,
    pub downloading: bool,
    pub ready_to_install: bool,
    pub error: Option<String>,
    pub update_info: Option<UpdateInfo>,
}

impl Default for UpdateStatus {
    fn default() -> Self {
        Self {
            checking: false,
            available: false,
            downloading: false,
            ready_to_install: false,
            error: None,
            update_info: None,
        }
    }
}