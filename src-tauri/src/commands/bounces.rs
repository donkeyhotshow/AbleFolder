use tauri::State;
use crate::db::DbState;
use crate::db::models::Bounce;
use crate::db::queries;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[tauri::command]
pub fn get_bounces_for_project(state: State<DbState>, project_id: i64) -> Result<Vec<Bounce>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_bounces_for_project(&conn, project_id)
}

#[tauri::command]
pub fn set_pinned_bounce(state: State<DbState>, project_id: i64, bounce_id: Option<i64>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::set_pinned_bounce(&conn, project_id, bounce_id)
}

#[derive(Debug, Serialize)]
pub struct OutdatedBounceExample {
    pub name: String,
    pub warning: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct OutdatedBounceAnalysis {
    pub project_id: i64,
    pub newest_set_modified_time: Option<String>,
    pub total_files: usize,
    pub outdated_count: usize,
    pub examples: Vec<OutdatedBounceExample>,
}

fn parse_modified_time(s: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    let naive = chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").ok()?;
    Some(chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(naive, chrono::Utc))
}

fn file_modified_utc(path: &Path) -> Option<chrono::DateTime<chrono::Utc>> {
    fs::metadata(path).ok()?.modified().ok().map(|t| {
        let dt: chrono::DateTime<chrono::Utc> = t.into();
        dt
    })
}

fn should_consider(ext: &str) -> bool {
    matches!(ext, "wav" | "aif" | "aiff" | "mp3")
}

fn scan_dir_for_bounces(dir: &Path, out: &mut Vec<PathBuf>, max_files: usize) {
    if out.len() >= max_files {
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        if out.len() >= max_files {
            break;
        }
        let p = entry.path();
        if p.is_file() {
            if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                let ext_l = ext.to_lowercase();
                if should_consider(ext_l.as_str()) {
                    out.push(p);
                }
            }
        }
    }
}

/// Phase 4: detect outdated bounce-like exports by scanning filesystem.
/// Compares file mtime with newest Ableton set modified_time.
#[tauri::command]
pub fn analyze_outdated_bounces(state: State<DbState>, project_id: i64) -> Result<OutdatedBounceAnalysis, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    let project_path = queries::get_project_path(&conn, project_id)?
        .ok_or("Project not found")?;
    let newest_set = queries::get_newest_set_modified_time(&conn, project_id)?;
    let newest_dt = newest_set.as_deref().and_then(parse_modified_time);

    // If we can't parse newest set time, we still return empty analysis (predictable behavior).
    if newest_dt.is_none() {
        return Ok(OutdatedBounceAnalysis {
            project_id,
            newest_set_modified_time: newest_set,
            total_files: 0,
            outdated_count: 0,
            examples: vec![],
        });
    }
    let newest_dt = newest_dt.unwrap();

    let root = PathBuf::from(&project_path);
    let mut files: Vec<PathBuf> = Vec::new();
    let max_files = 2000usize;

    // Scan root + common export folders
    let folders = [
        root.clone(),
        root.join("Bounces"),
        root.join("bounces"),
        root.join("Export"),
        root.join("export"),
        root.join("Audio Export"),
        root.join("audio export"),
        root.join("Rendered"),
        root.join("rendered"),
    ];
    for d in folders {
        if d.exists() && d.is_dir() {
            scan_dir_for_bounces(&d, &mut files, max_files);
        }
    }

    let mut outdated_count = 0usize;
    let mut examples: Vec<OutdatedBounceExample> = Vec::new();
    for p in &files {
        let mtime = file_modified_utc(p);
        if let Some(mt) = mtime {
            if mt < newest_dt {
                outdated_count += 1;
                if examples.len() < 5 {
                    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
                    let warning = Some(format!("Export older than set ({})", newest_set.clone().unwrap_or_default()));
                    examples.push(OutdatedBounceExample { name, warning });
                }
            }
        }
    }

    Ok(OutdatedBounceAnalysis {
        project_id,
        newest_set_modified_time: newest_set,
        total_files: files.len(),
        outdated_count,
        examples,
    })
}
