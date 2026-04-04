//! alm.json interop — read/write tags and metadata next to .als for Ableton-Live-Manager compatibility.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Data stored in alm.json (compatible with Ableton-Live-Manager).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AlmJsonData {
    pub tags: Option<Vec<String>>,
    pub genre: Option<String>,
    pub bpm: Option<f64>,
    pub key: Option<String>,
    pub rating: Option<i64>,
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
}

/// Path to alm.json for a project (project_path is the project folder).
fn alm_path(project_path: &str) -> std::path::PathBuf {
    Path::new(project_path).join("alm.json")
}

/// Read alm.json from project folder. Returns None if file does not exist or is invalid.
pub fn read_alm_json(project_path: &str) -> Result<Option<AlmJsonData>, String> {
    let path = alm_path(project_path);
    if !path.exists() {
        return Ok(None);
    }
    let content = fs::read_to_string(&path).map_err(|e| format!("Failed to read alm.json: {}", e))?;
    let data: AlmJsonData =
        serde_json::from_str(&content).map_err(|e| format!("Invalid alm.json: {}", e))?;
    Ok(Some(data))
}

/// Write alm.json to project folder. Merges with existing file if present.
pub fn write_alm_json(project_path: &str, payload: &AlmJsonData) -> Result<(), String> {
    let path = alm_path(project_path);
    let parent = path.parent().ok_or("Invalid alm path")?;
    fs::create_dir_all(parent).map_err(|e| format!("Failed to create dir: {}", e))?;

    let mut merged = read_alm_json(project_path)?.unwrap_or_default();
    if let Some(ref t) = payload.tags {
        merged.tags = Some(t.clone());
    }
    if payload.genre.is_some() {
        merged.genre = payload.genre.clone();
    }
    if payload.bpm.is_some() {
        merged.bpm = payload.bpm;
    }
    if payload.key.is_some() {
        merged.key = payload.key.clone();
    }
    if payload.rating.is_some() {
        merged.rating = payload.rating;
    }
    if payload.notes.is_some() {
        merged.notes = payload.notes.clone();
    }
    merged.modified = Some(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true));
    if merged.created.is_none() {
        merged.created = merged.modified.clone();
    }

    let content = serde_json::to_string_pretty(&merged).map_err(|e| format!("Serialize alm.json: {}", e))?;
    fs::write(&path, content).map_err(|e| format!("Failed to write alm.json: {}", e))?;
    Ok(())
}
