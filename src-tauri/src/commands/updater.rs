use tauri::{AppHandle, command};
use crate::updater::{check_for_updates, download_and_install_update, restart_app, UpdateInfo, UpdateStatus};

#[command]
pub async fn check_for_app_updates(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    check_for_updates(&app).await
}

#[command]
pub async fn download_and_install_app_update(app: AppHandle) -> Result<(), String> {
    download_and_install_update(&app).await
}

#[command]
pub fn restart_application(app: AppHandle) -> Result<(), String> {
    restart_app(&app)
}

#[command]
pub fn get_current_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}