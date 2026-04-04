use tauri::command;
use crate::crash_reporter::{report_crash, cleanup_old_crash_reports};

#[command]
pub async fn report_crash_command(
    error: String,
    stack: Option<String>,
    component_stack: Option<String>,
) -> Result<(), String> {
    report_crash(error, stack, component_stack).await
}

#[command]
pub fn cleanup_crash_reports() -> Result<(), String> {
    cleanup_old_crash_reports()
}