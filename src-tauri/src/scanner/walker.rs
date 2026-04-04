use std::path::{Path, PathBuf};
use std::fs;
use std::io::Read;
use rusqlite::{params, Connection};
use tauri::AppHandle;
use tauri::Emitter;
use crate::db::models::{AmxdUsage, ScanSummary, TrackDevice};
use crate::db::queries;
use crate::cover_gen;
use sha2::{Digest, Sha256};

#[derive(Clone, serde::Serialize)]
pub struct ScanProgress {
    pub current: usize,
    pub total: usize,
    pub project_name: String,
    pub stage: String, // "scanning" | "generating_covers" | "complete"
}

fn is_backup_path(project_path: &str) -> bool {
    // Hub-style rule: a project is a "backup project" if the directory path contains
    // a component literally named "Backup" (case-insensitive). Keep it strict to avoid
    // false positives like "MyBackupProject" or "Project (2)".
    let p = Path::new(project_path);
    for comp in p.components() {
        let s = comp.as_os_str().to_string_lossy();
        if s.eq_ignore_ascii_case("backup") || s.eq_ignore_ascii_case("backups") {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::migrations;

    fn setup_in_memory_db() -> Connection {
        let conn = Connection::open_in_memory().expect("open in-memory db");
        conn.execute_batch("PRAGMA foreign_keys=ON;")
            .expect("set pragmas");
        migrations::run_migrations(&conn).expect("run migrations");
        conn
    }

    #[test]
    fn backup_path_detection_matches_backup_components() {
        // Positive cases – path component named Backup/Backups.
        assert!(is_backup_path("D:/Music/Backup/Project A"));
        assert!(is_backup_path("D:/Music/Projects/backups/Track1"));
        assert!(is_backup_path("/Users/me/Music/Backup/My Song"));

        // Negative cases – avoid substring/number heuristics.
        assert!(!is_backup_path("D:/Music/MyBackupProject"));
        assert!(!is_backup_path("D:/Music/Project (2)"));
        assert!(!is_backup_path("D:/Music/NotABackup/Project"));
    }

    #[test]
    fn recompute_backup_flags_respects_is_backup_path() {
        let conn = setup_in_memory_db();

        // Insert three projects: one inside Backup, one normal, one mis-flagged.
        conn.execute(
            "INSERT INTO projects (name, project_path, is_backup) VALUES (?1, ?2, 0)",
            params!["Normal", "D:/Music/Projects/Normal"],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO projects (name, project_path, is_backup) VALUES (?1, ?2, 0)",
            params!["Backuped", "D:/Music/Backup/Backuped"],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO projects (name, project_path, is_backup) VALUES (?1, ?2, 1)",
            params!["Wrong", "D:/Music/Projects/Wrong"],
        )
        .unwrap();

        let changed = recompute_backup_flags(&conn).expect("recompute ok");
        assert!(changed >= 2);

        let get_flag = |name: &str| -> i64 {
            conn.query_row(
                "SELECT is_backup FROM projects WHERE name = ?1",
                params![name],
                |row| row.get(0),
            )
            .unwrap()
        };

        assert_eq!(get_flag("Backuped"), 1, "project under Backup should be flagged");
        assert_eq!(get_flag("Normal"), 0, "normal project should not be flagged");
        assert_eq!(get_flag("Wrong"), 0, "non-backup project with stale flag should be cleared");
    }
}

fn recompute_backup_flags(conn: &Connection) -> Result<usize, String> {
    let mut stmt = conn
        .prepare("SELECT id, project_path, is_backup FROM projects")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            let id: i64 = row.get(0)?;
            let path: String = row.get(1)?;
            let is_backup: i64 = row.get(2)?;
            Ok((id, path, is_backup != 0))
        })
        .map_err(|e| e.to_string())?;

    let mut changed = 0usize;
    for r in rows.flatten() {
        let computed = is_backup_path(&r.1);
        if computed != r.2 {
            conn.execute(
                "UPDATE projects SET is_backup = ?1, updated_at = datetime('now') WHERE id = ?2",
                params![computed as i64, r.0],
            )
            .map_err(|e| e.to_string())?;
            changed += 1;
        }
    }

    Ok(changed)
}

fn find_project_dirs(dir: &Path, depth: usize, max_depth: usize, genre_label: Option<String>) -> Vec<(PathBuf, String)> {
    let mut results = Vec::new();
    if depth > max_depth {
        return results;
    }

    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return results,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let dir_name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
        if dir_name.starts_with('.') || dir_name.eq_ignore_ascii_case("backup") || dir_name.eq_ignore_ascii_case("backups") {
            continue;
        }

        if has_als_files(&path) {
            // Found a project
            results.push((path, genre_label.clone().unwrap_or_default()));
        } else {
            // Not a project, check subfolders
            // If we are at depth 0, the next level can be a genre label
            let next_genre = if depth == 0 { Some(dir_name) } else { genre_label.clone() };
            results.extend(find_project_dirs(&path, depth + 1, max_depth, next_genre));
        }
    }

    results
}

pub fn scan_library(conn: &Connection, root_folder: &str, bounce_folder_name: &str, app_data_dir: &Path, app: &AppHandle) -> Result<ScanSummary, String> {
    let root = Path::new(root_folder);
    if !root.exists() || !root.is_dir() {
        return Err(format!("Root folder does not exist: {}", root_folder));
    }

    let mut summary = ScanSummary {
        found: 0,
        new: 0,
        updated: 0,
        missing: 0,
        errors: Vec::new(),
    };

    // Collect all project directories recursively (up to 5 levels)
    let project_dirs = find_project_dirs(root, 0, 5, None);

    // Track found project paths
    let mut found_paths: Vec<String> = Vec::new();

    for (project_path, genre_label) in &project_dirs {
        summary.found += 1;
        let path_str = project_path.to_string_lossy().to_string();
        found_paths.push(path_str.clone());

        let project_name = project_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        app.emit("scan-progress", ScanProgress {
            current: summary.found,
            total: project_dirs.len(),
            project_name: project_name.clone(),
            stage: "scanning".to_string(),
        }).ok();

        match process_project(conn, &path_str, &project_name, genre_label, bounce_folder_name, app_data_dir) {
            Ok(is_new) => {
                if is_new {
                    summary.new += 1;
                } else {
                    summary.updated += 1;
                }
            }
            Err(e) => {
                summary.errors.push(format!("{}: {}", project_name, e));
            }
        }
    }

    // Flag missing projects (paths that no longer exist)
    match flag_missing_projects(conn, &found_paths) {
        Ok(count) => summary.missing = count,
        Err(e) => summary.errors.push(format!("Failed to flag missing projects: {}", e)),
    }

    // Recalculate duplicate flags based on sha256 hashes.
    if let Err(e) = queries::recalc_duplicate_flags(conn) {
        summary
            .errors
            .push(format!("Failed to recalculate duplicate flags: {}", e));
    }

    // Deterministically recompute backup flags from current paths.
    if let Err(e) = recompute_backup_flags(conn) {
        summary
            .errors
            .push(format!("Failed to recompute backup flags: {}", e));
    }

    log::info!(
        "Scan complete: {} found, {} new, {} updated, {} missing, {} errors",
        summary.found, summary.new, summary.updated, summary.missing, summary.errors.len()
    );

    Ok(summary)
}

pub(crate) fn has_als_files(dir: &Path) -> bool {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension() {
                    if ext.to_string_lossy().to_lowercase() == "als" {
                        return true;
                    }
                }
            }
        }
    }
    false
}

pub(crate) fn process_project(
    conn: &Connection,
    project_path: &str,
    project_name: &str,
    genre_label: &str,
    bounce_folder_name: &str,
    _app_data_dir: &Path,
) -> Result<bool, String> {
    let path = Path::new(project_path);

    // Find .als files (non-recursive, skip Backup folder)
    let mut als_files: Vec<(String, String)> = Vec::new(); // (path, modified_time)
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let file_path = entry.path();
            if file_path.is_file() {
                if let Some(ext) = file_path.extension() {
                    if ext.to_string_lossy().to_lowercase() == "als" {
                        let modified = get_modified_time(&file_path);
                        als_files.push((file_path.to_string_lossy().to_string(), modified));
                    }
                }
            }
        }
    }

    // Determine current set (newest .als by modified time)
    als_files.sort_by(|a, b| b.1.cmp(&a.1));
    let newest_set = als_files.first().map(|(p, _)| p.clone());
    let last_worked_on = als_files.first().map(|(_, t)| t.clone());

    // Upsert project: INSERT OR IGNORE then UPDATE technical fields only
    let is_new = {
        let existing: Option<i64> = conn.query_row(
            "SELECT id FROM projects WHERE project_path = ?1",
            params![project_path],
            |row| row.get(0),
        ).optional().map_err(|e| e.to_string())?;

        if let Some(_id) = existing {
            // Update only technical fields - don't overwrite user-editable fields (name, genre_label, etc.)
            conn.execute(
                "UPDATE projects SET missing = 0, last_worked_on = COALESCE(?1, last_worked_on), \
                 updated_at = datetime('now') WHERE project_path = ?2",
                params![last_worked_on, project_path],
            ).map_err(|e| e.to_string())?;

            // Update current_set_path only if not manually overridden
            if let Some(ref set_path) = newest_set {
                conn.execute(
                    "UPDATE projects SET current_set_path = ?1 WHERE project_path = ?2 \
                     AND (current_set_path IS NULL OR current_set_path NOT IN \
                     (SELECT set_path FROM ableton_sets WHERE project_id = (SELECT id FROM projects WHERE project_path = ?2)))",
                    params![set_path, project_path],
                ).ok(); // Ignore errors on this optional update
            }

            false
        } else {
            conn.execute(
                "INSERT INTO projects (name, project_path, genre_label, current_set_path, last_worked_on) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![project_name, project_path, genre_label, newest_set, last_worked_on],
            ).map_err(|e| e.to_string())?;

            // Populate FTS index for the new project (no auto-trigger in standalone FTS)
            let new_id: i64 = conn.query_row(
                "SELECT id FROM projects WHERE project_path = ?1",
                params![project_path],
                |row| row.get(0),
            ).map_err(|e| e.to_string())?;
            crate::db::queries::rebuild_fts_tags(conn, new_id)?;

            true
        }
    };

    // Get project ID
    let project_id: i64 = conn.query_row(
        "SELECT id FROM projects WHERE project_path = ?1",
        params![project_path],
        |row| row.get(0),
    ).map_err(|e| e.to_string())?;

    // Best-effort backup folder detection (only ever flips 0 -> 1, never unsets).
    if is_backup_path(project_path) {
        conn.execute(
            "UPDATE projects SET is_backup = 1, updated_at = datetime('now') WHERE id = ?1 AND is_backup = 0",
            params![project_id],
        )
        .ok();
    }

    // Upsert .als files
    for (set_path, modified_time) in &als_files {
        conn.execute(
            "INSERT INTO ableton_sets (project_id, set_path, modified_time) VALUES (?1, ?2, ?3) \
             ON CONFLICT(set_path) DO UPDATE SET modified_time = ?3",
            params![project_id, set_path, modified_time],
        ).map_err(|e| e.to_string())?;
    }

    // Remove sets that no longer exist on disk
    let existing_set_paths: Vec<String> = als_files.iter().map(|(p, _)| p.clone()).collect();
    if !existing_set_paths.is_empty() {
        let placeholders: Vec<String> = (0..existing_set_paths.len()).map(|i| format!("?{}", i + 2)).collect();
        let sql = format!(
            "DELETE FROM ableton_sets WHERE project_id = ?1 AND set_path NOT IN ({})",
            placeholders.join(",")
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
        param_values.push(Box::new(project_id));
        for p in &existing_set_paths {
            param_values.push(Box::new(p.clone()));
        }
        let params_refs: Vec<&dyn rusqlite::types::ToSql> = param_values.iter().map(|p| p.as_ref()).collect();
        stmt.execute(params_refs.as_slice()).map_err(|e| e.to_string())?;
    }

    // Scan bounces subfolder
    let bounces_dir = path.join(bounce_folder_name);
    if bounces_dir.exists() && bounces_dir.is_dir() {
        scan_bounces(conn, project_id, &bounces_dir)?;
    }

    // Parse .als file for metadata (BPM, key, plugins, samples)
    if let Some(ref als_path) = newest_set {
        // Compute sha256 for duplicate detection (best-effort, non-fatal).
        if let Err(e) = update_project_sha256(conn, project_id, als_path) {
            log::warn!("Failed to compute sha256 for project {}: {}", project_id, e);
        }

        parse_als_metadata(conn, project_id, als_path);
    }

    Ok(is_new)
}

/// Generate covers for all projects that need one (cover_type='none' and not locked).
/// Called separately from the scan to avoid holding the DB lock during image generation.
pub fn generate_missing_covers(conn: &Connection, app_data_dir: &Path, app: &AppHandle) {
    use crate::db::queries;

    // Collect project IDs needing covers
    let mut stmt = match conn.prepare(
        "SELECT id, cover_type, cover_locked, cover_seed, artwork_path FROM projects WHERE archived = 0"
    ) {
        Ok(s) => s,
        Err(_) => return,
    };

    struct CoverJob {
        project_id: i64,
        seed: String,
    }

    let rows: Vec<(i64, String, bool, Option<String>, Option<String>)> = match stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, bool>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
            ))
        }) {
            Ok(mapped) => mapped.filter_map(|r| r.ok()).collect(),
            Err(_) => return,
        };

    let jobs: Vec<CoverJob> = rows
        .into_iter()
        .filter_map(|(id, cover_type, locked, seed, artwork_path)| {
            if locked {
                return None;
            }
            if cover_type == "uploaded" || cover_type == "moodboard" {
                return None;
            }
            if cover_type == "generated" {
                // Only regenerate if file is missing
                if let Some(ref ap) = artwork_path {
                    if !std::path::Path::new(ap).exists() {
                        let s = seed.unwrap_or_else(|| format!("proj_{}", id));
                        return Some(CoverJob { project_id: id, seed: s });
                    }
                }
                return None;
            }
            // cover_type = 'none' → needs generation
            Some(CoverJob {
                project_id: id,
                seed: format!("proj_{}", id),
            })
        })
        .collect();

    drop(stmt);

    if jobs.is_empty() {
        return;
    }

    log::info!("Generating covers for {} projects...", jobs.len());
    let mut generated = 0;
    for job in &jobs {
        app.emit("scan-progress", ScanProgress {
            current: generated + 1,
            total: jobs.len(),
            project_name: format!("Cover {}", job.project_id),
            stage: "generating_covers".to_string(),
        }).ok();

        let cover_dir = app_data_dir.join("covers").join("generated").join(job.project_id.to_string());
        match cover_gen::generate_cover(&job.seed, &cover_dir, None) {
            Ok(thumb) => {
                let thumb_str = thumb.to_string_lossy().to_string();
                queries::set_cover(conn, job.project_id, "generated", Some(&thumb_str), Some(&job.seed), Some("default"), None).ok();
                generated += 1;
            }
            Err(e) => {
                log::warn!("Failed to generate cover for project {}: {}", job.project_id, e);
            }
        }
    }
    log::info!("Generated {} covers", generated);
}

fn scan_bounces(conn: &Connection, project_id: i64, bounces_dir: &Path) -> Result<(), String> {
    let mut bounce_paths: Vec<String> = Vec::new();

    if let Ok(entries) = fs::read_dir(bounces_dir) {
        for entry in entries.flatten() {
            let file_path = entry.path();
            if file_path.is_file() {
                if let Some(ext) = file_path.extension() {
                    if ext.to_string_lossy().to_lowercase() == "wav" {
                        let path_str = file_path.to_string_lossy().to_string();
                        let modified = get_modified_time(&file_path);
                        let duration = super::wav_parser::parse_wav_duration(&file_path).ok();

                        conn.execute(
                            "INSERT INTO bounces (project_id, bounce_path, modified_time, duration_seconds) \
                             VALUES (?1, ?2, ?3, ?4) \
                             ON CONFLICT(bounce_path) DO UPDATE SET modified_time = ?3, duration_seconds = ?4",
                            params![project_id, path_str, modified, duration],
                        ).map_err(|e| e.to_string())?;

                        bounce_paths.push(path_str);
                    }
                }
            }
        }
    }

    // Remove bounces that no longer exist
    if !bounce_paths.is_empty() {
        let placeholders: Vec<String> = (0..bounce_paths.len()).map(|i| format!("?{}", i + 2)).collect();
        let sql = format!(
            "DELETE FROM bounces WHERE project_id = ?1 AND bounce_path NOT IN ({})",
            placeholders.join(",")
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
        param_values.push(Box::new(project_id));
        for p in &bounce_paths {
            param_values.push(Box::new(p.clone()));
        }
        let params_refs: Vec<&dyn rusqlite::types::ToSql> = param_values.iter().map(|p| p.as_ref()).collect();
        stmt.execute(params_refs.as_slice()).map_err(|e| e.to_string())?;
    } else {
        // No bounces found - remove all existing
        conn.execute("DELETE FROM bounces WHERE project_id = ?1", params![project_id])
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

fn flag_missing_projects(conn: &Connection, found_paths: &[String]) -> Result<usize, String> {
    if found_paths.is_empty() {
        // If no projects found at all, mark all as missing
        let count = conn.execute("UPDATE projects SET missing = 1 WHERE missing = 0", [])
            .map_err(|e| e.to_string())?;
        return Ok(count);
    }

    let placeholders: Vec<String> = (0..found_paths.len()).map(|i| format!("?{}", i + 1)).collect();
    let sql = format!(
        "UPDATE projects SET missing = 1 WHERE project_path NOT IN ({}) AND missing = 0",
        placeholders.join(",")
    );
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let params: Vec<&dyn rusqlite::types::ToSql> = found_paths.iter().map(|p| p as &dyn rusqlite::types::ToSql).collect();
    let count = stmt.execute(params.as_slice()).map_err(|e| e.to_string())?;

    // Also unflag previously missing projects that are found again
    let sql2 = format!(
        "UPDATE projects SET missing = 0 WHERE project_path IN ({}) AND missing = 1",
        placeholders.join(",")
    );
    let mut stmt2 = conn.prepare(&sql2).map_err(|e| e.to_string())?;
    stmt2.execute(params.as_slice()).map_err(|e| e.to_string())?;

    Ok(count)
}

fn get_modified_time(path: &Path) -> String {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .map(|t| {
            let datetime: chrono::DateTime<chrono::Utc> = t.into();
            datetime.format("%Y-%m-%d %H:%M:%S").to_string()
        })
        .unwrap_or_else(|_| chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string())
}

fn update_project_sha256(conn: &Connection, project_id: i64, als_path: &str) -> Result<(), String> {
    let path = Path::new(als_path);
    if !path.exists() {
        return Ok(());
    }

    let mut file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];

    loop {
        let read = file.read(&mut buf).map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }

    let hash = hasher.finalize();
    let hash_hex = format!("{:x}", hash);

    conn.execute(
        "UPDATE projects SET sha256 = ?1 WHERE id = ?2",
        params![hash_hex, project_id],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

use rusqlite::OptionalExtension;
use crate::db::models::DiscoveredProject;

/// Refresh metadata for all non-archived projects already in the DB.
/// Does NOT discover new projects.
pub fn refresh_library(conn: &Connection, bounce_folder_name: &str, app_data_dir: &Path, app: &AppHandle) -> Result<ScanSummary, String> {
    let mut summary = ScanSummary {
        found: 0,
        new: 0,
        updated: 0,
        missing: 0,
        errors: Vec::new(),
    };

    // Get all non-archived projects from DB
    let mut stmt = conn.prepare(
        "SELECT id, project_path, name, genre_label FROM projects WHERE archived = 0"
    ).map_err(|e| e.to_string())?;

    let rows: Vec<(i64, String, String, String)> = stmt.query_map([], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
    }).map_err(|e| e.to_string())?
      .filter_map(|r| r.ok())
      .collect();

    for (_id, project_path, project_name, genre_label) in &rows {
        summary.found += 1;

        app.emit("scan-progress", ScanProgress {
            current: summary.found,
            total: rows.len(),
            project_name: project_name.clone(),
            stage: "scanning".to_string(),
        }).ok();

        let path = Path::new(project_path);

        if !path.exists() || !path.is_dir() {
            // Mark as missing
            conn.execute(
                "UPDATE projects SET missing = 1, updated_at = datetime('now') WHERE project_path = ?1",
                params![project_path],
            ).ok();
            summary.missing += 1;
            continue;
        }

        // Unflag missing if it was previously missing
        conn.execute(
            "UPDATE projects SET missing = 0 WHERE project_path = ?1 AND missing = 1",
            params![project_path],
        ).ok();

        match process_project(conn, project_path, project_name, &genre_label, bounce_folder_name, app_data_dir) {
            Ok(_) => {
                summary.updated += 1;
            }
            Err(e) => {
                summary.errors.push(format!("{}: {}", project_name, e));
            }
        }
    }

    // Recalculate duplicate flags after refresh.
    if let Err(e) = queries::recalc_duplicate_flags(conn) {
        summary
            .errors
            .push(format!("Failed to recalculate duplicate flags: {}", e));
    }

    // Deterministically recompute backup flags from current paths.
    if let Err(e) = recompute_backup_flags(conn) {
        summary
            .errors
            .push(format!("Failed to recompute backup flags: {}", e));
    }

    log::info!(
        "Refresh complete: {} checked, {} updated, {} missing, {} errors",
        summary.found, summary.updated, summary.missing, summary.errors.len()
    );

    Ok(summary)
}

/// Walk root folder 1-2 levels deep and return projects NOT already in DB.
pub fn discover_untracked_projects(conn: &Connection, root_folder: &str) -> Result<Vec<DiscoveredProject>, String> {
    let root = Path::new(root_folder);
    if !root.exists() || !root.is_dir() {
        return Err(format!("Root folder does not exist: {}", root_folder));
    }

    let mut discovered: Vec<DiscoveredProject> = Vec::new();
    let project_dirs = find_project_dirs(root, 0, 5, None);

    for (path, genre_label) in project_dirs {
        let path_str = path.to_string_lossy().to_string();
        if !project_exists_in_db(conn, &path_str)? {
            let name = path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            
            discovered.push(DiscoveredProject {
                path: path_str,
                name,
                genre_label,
            });
        }
    }

    Ok(discovered)
}

/// Add a single project folder (any folder, .als not required).
pub fn add_single_project(conn: &Connection, folder_path: &str, bounce_folder_name: &str, app_data_dir: &Path, _app: &AppHandle) -> Result<ScanSummary, String> {
    let path = Path::new(folder_path);
    if !path.exists() || !path.is_dir() {
        return Err(format!("Folder does not exist: {}", folder_path));
    }

    let project_name = path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    // Try to infer genre_label from parent directory name if it's not the root
    let genre_label = String::new();

    let mut summary = ScanSummary {
        found: 1,
        new: 0,
        updated: 0,
        missing: 0,
        errors: Vec::new(),
    };

    match process_project(conn, folder_path, &project_name, &genre_label, bounce_folder_name, app_data_dir) {
        Ok(is_new) => {
            if is_new { summary.new = 1; } else { summary.updated = 1; }
        }
        Err(e) => {
            summary.errors.push(format!("{}: {}", project_name, e));
        }
    }

    Ok(summary)
}

/// Import multiple discovered projects.
pub fn import_projects(conn: &Connection, projects: &[DiscoveredProject], bounce_folder_name: &str, app_data_dir: &Path, _app: &AppHandle) -> Result<ScanSummary, String> {
    let mut summary = ScanSummary {
        found: projects.len(),
        new: 0,
        updated: 0,
        missing: 0,
        errors: Vec::new(),
    };

    for project in projects {
        let path = Path::new(&project.path);
        if !path.exists() || !path.is_dir() {
            summary.errors.push(format!("{}: folder does not exist", project.name));
            continue;
        }

        match process_project(conn, &project.path, &project.name, &project.genre_label, bounce_folder_name, app_data_dir) {
            Ok(is_new) => {
                if is_new { summary.new += 1; } else { summary.updated += 1; }
            }
            Err(e) => {
                summary.errors.push(format!("{}: {}", project.name, e));
            }
        }
    }

    log::info!(
        "Import complete: {} processed, {} new, {} updated, {} errors",
        summary.found, summary.new, summary.updated, summary.errors.len()
    );

    Ok(summary)
}

/// Parse the newest .als file for a project, extracting BPM, key, plugins, and samples.
/// Skips parsing if the file hasn't changed since last parse (based on mtime).
fn parse_als_metadata(conn: &Connection, project_id: i64, als_path: &str) {
    use crate::als_parser;
    use crate::db::queries;
    use crate::db::models::SampleWithStatus;
    use std::time::UNIX_EPOCH;

    let als_file = Path::new(als_path);
    if !als_file.exists() {
        return;
    }

    // Get file mtime as Unix seconds
    let current_mtime = match fs::metadata(als_file)
        .and_then(|m| m.modified())
        .map(|t| t.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64)
    {
        Ok(t) => t,
        Err(_) => return,
    };

    // Check if already parsed at this mtime
    if let Ok(Some(parsed_at)) = queries::get_als_parsed_at(conn, project_id) {
        if parsed_at == current_mtime {
            return; // File unchanged, skip
        }
    }

    log::info!("Parsing .als metadata for project {}: {}", project_id, als_path);

    match als_parser::parse_als(als_file) {
        Err(e) => {
            log::warn!("Failed to parse .als for project {}: {}", project_id, e);
            // Record mtime anyway so we don't retry on every scan
            queries::set_als_parsed_at(conn, project_id, current_mtime).ok();
        }
        Ok(metadata) => {
            // Set BPM if not already set by user
            let final_bpm = if let Some(bpm) = metadata.bpm {
                queries::set_bpm_if_empty(conn, project_id, bpm).ok();
                bpm
            } else {
                // If .als doesn't have a bpm, maybe the DB has it, but default to 120.0 for duration calc
                120.0
            };

            // Set key if not already set by user
            if let (Some(tonic), Some(scale)) = (&metadata.key_tonic, &metadata.key_scale) {
                let key_str = format!("{} {}", tonic, scale);
                queries::set_key_if_empty(conn, project_id, &key_str).ok();
            }

            // Set live_version
            if let Some(version) = &metadata.live_version {
                queries::set_live_version(conn, project_id, version).ok();
            }

            // Store plugins
            queries::replace_project_plugins(conn, project_id, &metadata.plugins).ok();

            // Check sample existence and store
            let samples_with_status: Vec<SampleWithStatus> = metadata
                .samples
                .iter()
                .map(|s| {
                    let is_missing = !Path::new(&s.path).exists();
                    SampleWithStatus {
                        path: s.path.clone(),
                        filename: s.filename.clone(),
                        is_missing,
                    }
                })
                .collect();

            let any_missing = samples_with_status.iter().any(|s| s.is_missing);
            queries::replace_project_samples(conn, project_id, &samples_with_status).ok();
            queries::set_has_missing_deps(conn, project_id, any_missing).ok();

            // Store locators as markers
            if !metadata.locators.is_empty() {
                queries::replace_als_locators(conn, project_id, final_bpm, &metadata.locators).ok();
            }

            // Store deep ALS parsing stats on the project
            queries::set_project_arrangement_stats(
                conn,
                project_id,
                metadata.audio_track_count,
                metadata.midi_track_count,
                metadata.group_track_count,
                metadata.return_track_count,
                metadata.arrangement_length_beats,
                metadata.arrangement_length_bars,
                metadata.has_tempo_automation,
                metadata.clip_count,
                metadata.scene_count,
                metadata.is_frozen,
                metadata.camelot_key,
            )
            .ok();

            // Store time signature (best-effort, nullable columns)
            if let (Some(num), Some(den)) = (metadata.time_signature_numerator, metadata.time_signature_denominator) {
                queries::set_time_signature_if_empty(conn, project_id, num, den).ok();
            }

            // Store per-track devices (convert from als_parser::TrackDevice to db::models::TrackDevice)
            let devices: Vec<TrackDevice> = metadata
                .devices
                .iter()
                .map(|d| TrackDevice {
                    track_name: d.track_name.clone(),
                    track_type: d.track_type.clone(),
                    device_type: d.device_type.clone(),
                    device_name: d.device_name.clone(),
                    chain_index: d.chain_index,
                    device_index: d.device_index,
                })
                .collect();
            queries::replace_project_devices(conn, project_id, &devices).ok();

            // Store AMXD usage (if any)
            if !metadata.amxd_usage.is_empty() {
                let usage: Vec<AmxdUsage> = metadata
                    .amxd_usage
                    .iter()
                    .map(|u| AmxdUsage {
                        device_path: u.device_path.clone(),
                        device_name: u.device_name.clone(),
                        track_name: u.track_name.clone(),
                        track_type: u.track_type.clone(),
                        device_id: None,
                    })
                    .collect();
                queries::replace_project_amxd_usage(conn, project_id, &usage).ok();
            }

            // Record parse time
            queries::set_als_parsed_at(conn, project_id, current_mtime).ok();

            // Rebuild FTS to include plugin names in search index
            queries::rebuild_fts_tags(conn, project_id).ok();

            log::info!(
                "Parsed .als for project {}: {} plugins, {} samples ({} missing), {} devices, {} amxd entries",
                project_id,
                metadata.plugins.len(),
                samples_with_status.len(),
                samples_with_status.iter().filter(|s| s.is_missing).count(),
                metadata.devices.len(),
                metadata.amxd_usage.len()
            );
        }
    }
}

fn project_exists_in_db(conn: &Connection, path: &str) -> Result<bool, String> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM projects WHERE project_path = ?1",
        params![path],
        |row| row.get(0),
    ).map_err(|e| e.to_string())?;
    Ok(count > 0)
}
