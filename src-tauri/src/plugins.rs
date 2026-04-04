use std::path::Path;

use chrono::Utc;
use rusqlite::{params, Connection};
use walkdir::WalkDir;

/// Known default plugin folders on Windows. macOS paths can be added later.
const DEFAULT_WINDOWS_VST2_DIRS: [&str; 5] = [
    r"C:\Program Files\VSTPlugins",
    r"C:\Program Files (x86)\VSTPlugins",
    r"C:\Program Files\Steinberg\VstPlugins",
    r"C:\Program Files (x86)\Steinberg\VstPlugins",
    r"C:\VSTPlugins",
];

const DEFAULT_WINDOWS_VST3_DIRS: [&str; 3] = [
    r"C:\Program Files\Common Files\VST3",
    r"C:\Program Files (x86)\Common Files\VST3",
    r"C:\VST3",
];

/// Installed plugin row for Plugin Library UI.
#[derive(Debug, serde::Serialize)]
pub struct InstalledPlugin {
    pub id: i64,
    pub name: String,
    pub vendor: Option<String>,
    pub format: String,
    pub path: Option<String>,
    pub is_installed: bool,
    pub last_seen_at: String,
}

/// Perform a best-effort scan of common VST/VST3 locations (recursive) and upsert
/// into the `plugins` registry. Custom paths from settings (vst_scan_paths, JSON array)
/// are merged with defaults. VST3 subdirs (e.g. Celemony/Melodyne) are scanned.
pub fn scan_installed_plugins(conn: &Connection) -> Result<(), String> {
    conn.execute("UPDATE plugins SET is_installed = 0", [])
        .map_err(|e| e.to_string())?;

    let now = Utc::now()
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true);

    for dir in DEFAULT_WINDOWS_VST2_DIRS {
        scan_dir_recursive(conn, Path::new(dir), "vst2", &now)?;
    }
    for dir in DEFAULT_WINDOWS_VST3_DIRS {
        scan_dir_recursive(conn, Path::new(dir), "vst3", &now)?;
    }

    // Custom paths from settings (optional)
    if let Ok(Some(json)) = crate::db::queries::get_setting(conn, "vst_scan_paths") {
        if let Ok(paths) = serde_json::from_str::<Vec<String>>(&json) {
            for p in paths {
                let path = Path::new(p.trim());
                if path.exists() && path.is_dir() {
                    // Infer format from path or scan both
                    scan_dir_recursive(conn, path, "vst2", &now).ok();
                    scan_dir_recursive(conn, path, "vst3", &now).ok();
                }
            }
        }
    }

    Ok(())
}

/// Recursively walk dir and upsert any .dll/.vst (VST2) or .vst3 (VST3) files.
fn scan_dir_recursive(conn: &Connection, dir: &Path, format: &str, now: &str) -> Result<(), String> {
    if !dir.exists() || !dir.is_dir() {
        return Ok(());
    }

    for entry in WalkDir::new(dir)
        .follow_links(false)
        .max_depth(10)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        let is_file = path.is_file();
        let is_dir = path.is_dir();

        let ext = match path.extension().and_then(|e| e.to_str()) {
            Some(e) => e.to_lowercase(),
            None => continue,
        };

        let is_vst2 = format == "vst2" && is_file && (ext == "dll" || ext == "vst");
        // On Windows, VST3 plugins are typically *directories* ending in .vst3 (bundles).
        let is_vst3 = format == "vst3" && (is_file || is_dir) && ext == "vst3";
        if !is_vst2 && !is_vst3 {
            continue;
        }

        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        if name.is_empty() {
            continue;
        }

        let path_str = path.to_string_lossy().to_string();
        let vendor = if is_vst3 && is_dir {
            read_vst3_vendor_from_moduleinfo(path)
        } else {
            None
        };
        conn.execute(
            "INSERT INTO plugins (name, vendor, format, path, is_installed, last_seen_at) \
             VALUES (?1, ?2, ?3, ?4, 1, ?5) \
             ON CONFLICT(name, format) DO UPDATE SET \
               vendor = COALESCE(excluded.vendor, plugins.vendor), \
                path = excluded.path, \
                is_installed = 1, \
                last_seen_at = excluded.last_seen_at",
            params![name, vendor, format, path_str, now],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(())
}

fn read_vst3_vendor_from_moduleinfo(bundle_dir: &Path) -> Option<String> {
    // Common moduleinfo.json locations (varies by vendor).
    let candidates = [
        bundle_dir.join("moduleinfo.json"),
        bundle_dir.join("Contents").join("moduleinfo.json"),
        bundle_dir.join("Contents").join("x86_64-win").join("moduleinfo.json"),
        bundle_dir.join("Contents").join("Resources").join("moduleinfo.json"),
    ];

    for p in &candidates {
        if !p.exists() || !p.is_file() {
            continue;
        }
        let txt = std::fs::read_to_string(p).ok()?;
        let v: serde_json::Value = serde_json::from_str(&txt).ok()?;
        if let Some(vendor) = json_find_vendor(&v) {
            let vendor = vendor.trim().to_string();
            if !vendor.is_empty() {
                return Some(vendor);
            }
        }
    }
    None
}

fn json_find_vendor(v: &serde_json::Value) -> Option<String> {
    match v {
        serde_json::Value::Object(map) => {
            for k in ["vendor", "Vendor", "manufacturer", "Manufacturer"] {
                if let Some(val) = map.get(k).and_then(|x| x.as_str()) {
                    return Some(val.to_string());
                }
            }
            // Common nested forms
            for k in ["factoryInfo", "FactoryInfo", "info", "Info"] {
                if let Some(nested) = map.get(k) {
                    if let Some(val) = json_find_vendor(nested) {
                        return Some(val);
                    }
                }
            }
            None
        }
        serde_json::Value::Array(arr) => arr.iter().find_map(json_find_vendor),
        _ => None,
    }
}

/// List all plugins from the registry (for Plugin Library UI).
pub fn get_installed_plugins(conn: &Connection) -> Result<Vec<InstalledPlugin>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, vendor, format, path, is_installed, last_seen_at \
             FROM plugins ORDER BY format, name",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(InstalledPlugin {
                id: row.get(0)?,
                name: row.get(1)?,
                vendor: row.get(2)?,
                format: row.get(3)?,
                path: row.get(4)?,
                is_installed: row.get::<_, i64>(5).unwrap_or(0) != 0,
                last_seen_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let out: Vec<InstalledPlugin> = rows.filter_map(|r| r.ok()).collect();
    Ok(out)
}

