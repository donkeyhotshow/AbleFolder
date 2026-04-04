//! Project Merge Command
//! 
//! Provides Tauri commands for merging Ableton projects.

use crate::project_merge::{self, MergeOptions, MergeResult};

/// Merge multiple ALS projects
#[tauri::command]
pub fn merge_projects(
    inputs: Vec<String>,
    output: String,
    options: Option<MergeOptions>,
) -> Result<MergeResult, String> {
    let opts = options.unwrap_or_default();
    project_merge::merge_projects(&inputs, &output, &opts)
}

/// Get merge options (defaults)
#[tauri::command]
pub fn get_merge_options() -> MergeOptions {
    MergeOptions::default()
}
