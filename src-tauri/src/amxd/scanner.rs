//! Scan filesystem for .amxd files, parse header+JSON, upsert into amxd_devices/amxd_params/amxd_presets.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use chrono::Utc;
use rusqlite::{params, Connection};
use serde_json::Value;
use walkdir::WalkDir;

use super::parser::{extract_metadata, AmxdMetadata, AmxdParam};

const AMXD_HEADER_LEN: usize = 32;
const MAX_JSON_LEN: u32 = 50 * 1024 * 1024; // 50 MB cap

/// Result of a full AMXD library scan.
#[derive(Debug, Default, serde::Serialize)]
pub struct AmxdScanResult {
    pub scanned: u32,
    pub added: u32,
    pub updated: u32,
    pub errors: u32,
}

/// Get scan paths from settings (amxd_scan_paths, JSON array). Empty if unset.
fn get_scan_paths(conn: &Connection) -> Vec<PathBuf> {
    let json = match crate::db::queries::get_setting(conn, "amxd_scan_paths") {
        Ok(Some(s)) => s,
        _ => return Vec::new(),
    };
    match serde_json::from_str::<Vec<String>>(&json) {
        Ok(paths) => paths
            .into_iter()
            .map(|p| PathBuf::from(p.trim()))
            .filter(|p| p.exists() && p.is_dir())
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// Scan configured paths for .amxd files and upsert into amxd_devices (and params/presets).
/// After scan, links project_amxd_usage.device_id to amxd_devices by path.
pub fn scan_amxd_library(conn: &Connection) -> Result<AmxdScanResult, String> {
    let paths = get_scan_paths(conn);
    let mut result = AmxdScanResult::default();
    let now_ts = Utc::now().timestamp();

    for root in paths {
        for entry in WalkDir::new(&root)
            .follow_links(false)
            .max_depth(10)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_lowercase());
            if ext.as_deref() != Some("amxd") {
                continue;
            }

            // Инкрементальный рескан: пропускаем, если файл не менялся.
            if !needs_rescan(conn, path) {
                continue;
            }

            result.scanned += 1;
            match process_one_amxd(conn, path, now_ts) {
                Ok(upserted) => {
                    if upserted {
                        result.updated += 1;
                    } else {
                        result.added += 1;
                    }
                }
                Err(e) => {
                    log::warn!("AMXD parse error {}: {}", path.display(), e);
                    result.errors += 1;
                }
            }
        }
    }

    crate::db::queries::link_project_amxd_usage_to_devices(conn)?;
    Ok(result)
}

/// Process one .amxd file: parse, upsert device; optionally params and presets.
/// Returns true if device already existed (updated), false if inserted.
fn process_one_amxd(conn: &Connection, path: &Path, now_ts: i64) -> Result<bool, String> {
    let path_str = path.to_string_lossy().to_string();
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();
    if name.is_empty() {
        return Err("empty filename".to_string());
    }

    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    let file_modified_at = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64);

    let amxd_meta = parse_amxd_file(path)?;

    let updated_at = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);

    // Upsert amxd_devices (path UNIQUE)
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM amxd_devices WHERE path = ?1",
            params![path_str],
            |row| row.get(0),
        )
        .ok();

    let already_existed = existing.is_some();
    if let Some(id) = existing {
        conn.execute(
            "UPDATE amxd_devices SET name = ?1, device_type = ?2, is_frozen = ?3, param_count = ?4, \
             description = COALESCE(?5, description), vendor = COALESCE(?6, vendor), \
             max_version = COALESCE(?7, max_version), \
             file_modified_at = ?8, last_scanned_at = ?9, updated_at = ?10 WHERE id = ?11",
            params![
                name,
                amxd_meta.device_type,
                amxd_meta.is_frozen as i32,
                amxd_meta.params.len() as i32,
                amxd_meta.description,
                amxd_meta.vendor,
                amxd_meta.max_version,
                file_modified_at,
                now_ts,
                updated_at,
                id
            ],
        )
        .map_err(|e| e.to_string())?;
    } else {
        conn.execute(
            "INSERT INTO amxd_devices (name, path, device_type, is_frozen, param_count, \
             description, vendor, max_version, file_modified_at, last_scanned_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                name,
                path_str,
                amxd_meta.device_type,
                amxd_meta.is_frozen as i32,
                amxd_meta.params.len() as i32,
                amxd_meta.description,
                amxd_meta.vendor,
                amxd_meta.max_version,
                file_modified_at,
                now_ts,
                updated_at
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    let device_id: i64 = conn
        .query_row("SELECT id FROM amxd_devices WHERE path = ?1", params![path_str], |row| row.get(0))
        .map_err(|e| e.to_string())?;

    // Параметры: пересобираем состояние amxd_params для устройства.
    conn.execute("DELETE FROM amxd_params WHERE device_id = ?1", params![device_id])
        .map_err(|e| e.to_string())?;
    insert_amxd_params(conn, device_id, &amxd_meta.params)?;

    // Зависимости: пересобираем состояние amxd_dependencies.
    conn.execute(
        "DELETE FROM amxd_dependencies WHERE device_id = ?1",
        params![device_id],
    )
    .map_err(|e| e.to_string())?;
    insert_amxd_dependencies(conn, device_id, &amxd_meta.dependencies)?;

    // Presets: .adv файлы в той же директории и в поддиректории Presets/.
    upsert_amxd_presets(conn, device_id, path)?;

    Ok(already_existed)
}

/// Read .amxd: 32-byte header, last 4 bytes = JSON length (u32 LE), then JSON,
/// then delegate JSON interpretation to parser::extract_metadata.
fn parse_amxd_file(path: &Path) -> Result<AmxdMetadata, String> {
    let mut f = File::open(path).map_err(|e| e.to_string())?;
    let mut header = [0u8; AMXD_HEADER_LEN];
    f.read_exact(&mut header).map_err(|e| e.to_string())?;

    let json_len = u32::from_le_bytes([
        header[28],
        header[29],
        header[30],
        header[31],
    ]) as usize;

    if json_len == 0 || json_len > MAX_JSON_LEN as usize {
        return Err(format!("invalid JSON length {}", json_len));
    }

    let mut json_bytes = vec![0u8; json_len];
    f.read_exact(&mut json_bytes).map_err(|e| e.to_string())?;

    let json_str = String::from_utf8(json_bytes).map_err(|e| e.to_string())?;
    let value: Value = serde_json::from_str(&json_str).map_err(|e| e.to_string())?;

    Ok(extract_metadata(path, &value))
}

/// Decide if a given .amxd file needs to be rescanned based on file_modified_at.
fn needs_rescan(conn: &Connection, path: &Path) -> bool {
    use std::time::UNIX_EPOCH;

    let path_str = path.to_string_lossy().to_string();
    let fs_modified = std::fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64);

    let db_modified: Option<i64> = conn
        .query_row(
            "SELECT file_modified_at FROM amxd_devices WHERE path = ?1",
            params![path_str],
            |row| row.get(0),
        )
        .ok();

    match (fs_modified, db_modified) {
        (Some(fs), Some(db)) if db >= fs => false,
        _ => true,
    }
}

fn insert_amxd_params(
    conn: &Connection,
    device_id: i64,
    params_list: &[AmxdParam],
) -> Result<(), String> {
    for p in params_list {
        conn.execute(
            "INSERT INTO amxd_params (device_id, name, param_type, min_val, max_val, default_val, unit) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                device_id,
                p.name,
                p.param_type,
                p.min_val,
                p.max_val,
                p.default_val,
                p.unit
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn insert_amxd_dependencies(
    conn: &Connection,
    device_id: i64,
    deps: &[super::parser::AmxdDependency],
) -> Result<(), String> {
    for d in deps {
        conn.execute(
            "INSERT INTO amxd_dependencies (device_id, dep_name, dep_type, expected_path) \
             VALUES (?1, ?2, ?3, ?4)",
            params![device_id, d.name, d.dep_type, d.expected_path],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn upsert_amxd_presets(conn: &Connection, device_id: i64, amxd_path: &Path) -> Result<(), String> {
    conn.execute("DELETE FROM amxd_presets WHERE device_id = ?1", params![device_id])
        .map_err(|e| e.to_string())?;

    let stem = amxd_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();

    let parent = match amxd_path.parent() {
        Some(p) => p,
        None => return Ok(()),
    };

    let mut search_dirs = Vec::new();
    search_dirs.push(parent.to_path_buf());
    let presets_dir = parent.join("Presets");
    if presets_dir.is_dir() {
        search_dirs.push(presets_dir);
    }

    for dir in search_dirs {
        if !dir.is_dir() {
            continue;
        }
        for entry in std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok())
        {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_lowercase());
            if ext.as_deref() != Some("adv") {
                continue;
            }
            let preset_stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            if preset_stem != stem {
                continue;
            }
            let preset_name = p
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let preset_path = p.to_string_lossy().to_string();
            conn.execute(
                "INSERT OR IGNORE INTO amxd_presets (device_id, name, path) VALUES (?1, ?2, ?3)",
                params![device_id, preset_name, preset_path],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    Ok(())
}
