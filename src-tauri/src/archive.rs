use std::fs::{self, File};
use std::io::{Seek, Write};
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use zip::write::FileOptions;

use crate::db::queries;

/// Create a ZIP archive for a single project.
/// The archive contains the entire project folder; callers can choose where
/// to place the resulting .zip via `target_dir`.
pub fn archive_project(
    conn: &Connection,
    project_id: i64,
    target_dir: &Path,
) -> Result<PathBuf, String> {
    let project = queries::get_project_by_id(conn, project_id)?;
    let project_path = PathBuf::from(&project.project_path);

    if !project_path.exists() || !project_path.is_dir() {
        return Err(format!(
            "Project folder does not exist: {}",
            project.project_path
        ));
    }

    fs::create_dir_all(target_dir)
        .map_err(|e| format!("Failed to create target dir: {}", e))?;

    let project_name = project_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project");

    let zip_name = format!("{}_archive.zip", project_name);
    let zip_path = target_dir.join(zip_name);

    let zip_file = File::create(&zip_path)
        .map_err(|e| format!("Failed to create zip file: {}", e))?;

    let mut zip = zip::ZipWriter::new(zip_file);
    let options = FileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);

    let base = project_path.clone();

    fn add_dir_rec(
        zip: &mut zip::ZipWriter<File>,
        base: &Path,
        path: &Path,
        options: FileOptions<()>,
    ) -> Result<(), String> {
        let rel = path
            .strip_prefix(base)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");

        if path.is_dir() {
            // Ensure directory entry exists (Zip format uses a trailing slash)
            if !rel.is_empty() {
                zip.add_directory(rel.clone() + "/", options)
                    .map_err(|e| format!("Failed to add dir to zip: {}", e))?;
            }
            for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
                let entry = entry.map_err(|e| e.to_string())?;
                add_dir_rec(zip, base, &entry.path(), options)?;
            }
        } else if path.is_file() {
            let mut f = File::open(path).map_err(|e| format!("Failed to open file: {}", e))?;
            zip.start_file(rel, options)
                .map_err(|e| format!("Failed to start file in zip: {}", e))?;
            std::io::copy(&mut f, zip)
                .map_err(|e| format!("Failed to write file to zip: {}", e))?;
        }
        Ok(())
    }

    add_dir_rec(&mut zip, &base, &base, options)?;

    zip.finish()
        .map_err(|e| format!("Failed to finalize zip: {}", e))?
        .flush()
        .map_err(|e| format!("Failed to flush zip file: {}", e))?;

    Ok(zip_path)
}

