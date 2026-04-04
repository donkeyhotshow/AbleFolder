use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use rusqlite::Connection;
use walkdir::WalkDir;

use crate::db::queries;

/// Find candidate paths for a missing sample by filename (project dir + Samples subdir).
pub fn find_repair_candidates(project_path: &str, filename: &str) -> Vec<String> {
    let project_dir = PathBuf::from(project_path);
    if !project_dir.exists() || !project_dir.is_dir() {
        return Vec::new();
    }
    let mut candidates = Vec::new();
    for entry in WalkDir::new(&project_dir).max_depth(6).into_iter().filter_map(|e| e.ok()) {
        let p = entry.path();
        if p.is_file() {
            if p.file_name().and_then(|n| n.to_str()) == Some(filename) {
                candidates.push(p.to_string_lossy().to_string());
            }
        }
    }
    candidates
}

/// Replace one sample path in .als XML (gzip). Creates .als.bak before writing.
pub fn repair_sample_in_als(als_path: &Path, old_path: &str, new_path: &str) -> Result<(), String> {
    let content = fs::read(als_path).map_err(|e| format!("Read .als: {}", e))?;
    let mut decoder = GzDecoder::new(&content[..]);
    let mut xml = String::new();
    decoder.read_to_string(&mut xml).map_err(|e| format!("Decompress: {}", e))?;
    if !xml.contains(old_path) {
        return Err("Old path not found in .als".to_string());
    }
    let new_xml = xml.replace(old_path, new_path);

    let backup = als_path.with_extension("als.bak");
    fs::copy(als_path, &backup).map_err(|e| format!("Backup: {}", e))?;

    let file = fs::File::create(als_path).map_err(|e| format!("Create: {}", e))?;
    let mut encoder = GzEncoder::new(file, Compression::default());
    encoder.write_all(new_xml.as_bytes()).map_err(|e| format!("Write: {}", e))?;
    encoder.finish().map_err(|e| format!("Finish: {}", e))?;
    Ok(())
}

/// Apply sample repair: update DB and rewrite .als with new path (with backup).
pub fn apply_sample_repair(
    conn: &Connection,
    project_id: i64,
    old_path: &str,
    new_path: &str,
) -> Result<(), String> {
    queries::update_project_sample_path_by_old(conn, project_id, old_path, new_path)?;
    let project = queries::get_project_by_id(conn, project_id)?;
    let als_path = match &project.current_set_path {
        Some(p) if Path::new(p).exists() => p.clone(),
        _ => {
            let dir = Path::new(&project.project_path);
            fs::read_dir(dir).ok()
                .and_then(|entries| {
                    entries.filter_map(|e| e.ok())
                        .find(|e| e.path().extension().map(|x| x == "als").unwrap_or(false))
                        .map(|e| e.path().to_string_lossy().to_string())
                })
                .ok_or("No .als path for project")?
        }
    };
    let als = PathBuf::from(&als_path);
    if als.exists() {
        repair_sample_in_als(&als, old_path, new_path)?;
    }
    let any_missing = queries::get_project_samples(conn, project_id)?
        .into_iter()
        .any(|s| s.is_missing);
    queries::set_has_missing_deps(conn, project_id, any_missing).ok();
    Ok(())
}

fn unique_target_path(base_dir: &Path, filename: &str) -> PathBuf {
    let candidate = base_dir.join(filename);
    if !candidate.exists() {
        return candidate;
    }
    let stem = Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("sample");
    let ext = Path::new(filename).extension().and_then(|s| s.to_str()).unwrap_or("");
    let mut idx = 1usize;
    loop {
        let named = if ext.is_empty() {
            format!("{}_{}", stem, idx)
        } else {
            format!("{}_{}.{}", stem, idx, ext)
        };
        let next = base_dir.join(named);
        if !next.exists() {
            return next;
        }
        idx += 1;
    }
}

/// Consolidate external sample files into `<project>/Samples/Consolidated`.
/// Returns number of files copied.
pub fn consolidate_project_samples(conn: &Connection, project_id: i64) -> Result<usize, String> {
    let project = queries::get_project_by_id(conn, project_id)?;
    let project_dir = PathBuf::from(&project.project_path);
    if !project_dir.exists() || !project_dir.is_dir() {
        return Err(format!("Project folder not found: {}", project.project_path));
    }

    let samples = queries::get_project_samples(conn, project_id)?;
    if samples.is_empty() {
        return Ok(0);
    }

    let target_dir = project_dir.join("Samples").join("Consolidated");
    fs::create_dir_all(&target_dir).map_err(|e| format!("Failed to create consolidated dir: {}", e))?;

    let mut copied = 0usize;
    for s in samples {
        if s.is_missing {
            continue;
        }
        let src = PathBuf::from(&s.path);
        if !src.exists() || !src.is_file() {
            continue;
        }
        let file_name = src.file_name().and_then(|n| n.to_str()).unwrap_or(&s.filename);
        let dst = unique_target_path(&target_dir, file_name);
        fs::copy(&src, &dst).map_err(|e| format!("Failed to copy sample '{}': {}", src.display(), e))?;
        copied += 1;
    }

    Ok(copied)
}

#[derive(serde::Serialize)]
pub struct FileInfo {
    pub name: String,
    pub size: u64,
    pub modified: u64,
}

pub fn get_file_info(path: &str) -> Result<FileInfo, String> {
    let p = Path::new(path);
    let meta = fs::metadata(p).map_err(|e| e.to_string())?;
    let modified = meta.modified()
        .map_err(|e| e.to_string())?
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis() as u64;

    Ok(FileInfo {
        name: p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string(),
        size: meta.len(),
        modified,
    })
}

pub fn scan_directory_for_audio(dir_path: &str) -> Vec<String> {
    let audio_extensions = ["wav", "aif", "aiff", "mp3", "flac", "ogg", "m4a"];
    let mut files = Vec::new();
    
    for entry in WalkDir::new(dir_path).into_iter().filter_map(|e| e.ok()) {
        let p = entry.path();
        if p.is_file() {
            if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                if audio_extensions.contains(&ext.to_lowercase().as_str()) {
                    files.push(p.to_string_lossy().to_string());
                }
            }
        }
    }
    files
}

pub fn load_sample_db(app_data_dir: &Path) -> Result<String, String> {
    let db_path = app_data_dir.join("sample-database.json");
    if !db_path.exists() {
        return Ok("{}".to_string());
    }
    fs::read_to_string(db_path).map_err(|e| e.to_string())
}

pub fn save_sample_db(app_data_dir: &Path, content: &str) -> Result<(), String> {
    let db_path = app_data_dir.join("sample-database.json");
    if let Some(parent) = db_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(db_path, content).map_err(|e| e.to_string())
}
