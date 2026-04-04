use std::process::Command;
use std::path::{Path, PathBuf};
use tauri::State;
use crate::db::DbState;
use crate::db::{models::LiveInstallation, queries};

fn extract_live_version(path: &Path) -> String {
    let name = path
        .file_stem()
        .or_else(|| path.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown");
    let lower = name.to_lowercase();
    if let Some(idx) = lower.find("ableton live") {
        name[idx..].trim().to_string()
    } else {
        name.to_string()
    }
}

#[cfg(target_os = "windows")]
fn candidate_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let roots = [
        std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".to_string()),
        std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".to_string()),
    ];

    for root in roots {
        let root_path = PathBuf::from(root);
        if !root_path.exists() {
            continue;
        }
        for major in [12, 11, 10, 9] {
            let p = root_path.join(format!("Ableton\\Live {} Suite\\Program\\Ableton Live {} Suite.exe", major, major));
            if p.exists() {
                out.push(p);
            }
            let p = root_path.join(format!("Ableton\\Live {} Standard\\Program\\Ableton Live {} Standard.exe", major, major));
            if p.exists() {
                out.push(p);
            }
            let p = root_path.join(format!("Ableton\\Live {} Intro\\Program\\Ableton Live {} Intro.exe", major, major));
            if p.exists() {
                out.push(p);
            }
        }
    }
    out
}

#[cfg(target_os = "macos")]
fn candidate_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let apps = PathBuf::from("/Applications");
    if !apps.exists() {
        return out;
    }
    if let Ok(entries) = std::fs::read_dir(apps) {
        for e in entries.flatten() {
            let p = e.path();
            let is_live = p
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with("Ableton Live") && n.ends_with(".app"))
                .unwrap_or(false);
            if is_live {
                out.push(p);
            }
        }
    }
    out
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn candidate_paths() -> Vec<PathBuf> {
    Vec::new()
}

#[tauri::command]
pub fn open_in_ableton(state: State<DbState>, set_path: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let ableton_path = queries::get_setting(&conn, "ableton_exe_path")?
        .ok_or("Ableton exe path not configured. Please set it in Settings.")?;

    // On macOS, Ableton is a .app bundle — use `open -a` to launch it
    #[cfg(target_os = "macos")]
    Command::new("open")
        .args(["-a", &ableton_path, &set_path])
        .spawn()
        .map_err(|e| format!("Failed to launch Ableton: {}", e))?;

    // On Windows, run the .exe directly
    #[cfg(target_os = "windows")]
    Command::new(&ableton_path)
        .arg(&set_path)
        .spawn()
        .map_err(|e| format!("Failed to launch Ableton: {}", e))?;

    log::info!("Launched Ableton with set: {}", set_path);
    Ok(())
}

#[tauri::command]
pub fn scan_live_installations(state: State<DbState>) -> Result<Vec<LiveInstallation>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let candidates = candidate_paths();
    let platform = std::env::consts::OS.to_string();

    for p in &candidates {
        let version = extract_live_version(p);
        queries::upsert_live_installation(&conn, &version, &p.to_string_lossy(), &platform)?;
    }

    let installs = queries::get_live_installations(&conn)?;
    if installs.iter().all(|x| !x.is_default) {
        if let Some(first) = installs.first() {
            queries::set_default_live_installation(&conn, first.id)?;
            queries::set_setting(&conn, "ableton_exe_path", &first.install_path)?;
        }
    }
    queries::get_live_installations(&conn)
}

#[tauri::command]
pub fn get_live_installations(state: State<DbState>) -> Result<Vec<LiveInstallation>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    queries::get_live_installations(&conn)
}

#[tauri::command]
pub fn set_default_live_installation(state: State<DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let installs = queries::get_live_installations(&conn)?;
    let selected = installs
        .into_iter()
        .find(|x| x.id == id)
        .ok_or_else(|| "Installation not found".to_string())?;
    if !Path::new(&selected.install_path).exists() {
        return Err("Selected installation path does not exist".to_string());
    }
    queries::set_default_live_installation(&conn, id)?;
    queries::set_setting(&conn, "ableton_exe_path", &selected.install_path)?;
    Ok(())
}

#[tauri::command]
pub fn open_bounces_folder(path: String) -> Result<(), String> {
    // Use platform-native file manager
    #[cfg(target_os = "windows")]
    Command::new("explorer.exe")
        .arg(&path)
        .spawn()
        .map_err(|e| format!("Failed to open folder: {}", e))?;

    #[cfg(target_os = "macos")]
    Command::new("open")
        .arg(&path)
        .spawn()
        .map_err(|e| format!("Failed to open folder: {}", e))?;

    Ok(())
}

#[tauri::command]
pub fn reveal_in_explorer(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .args(["/select,", &path])
            .spawn()
            .map_err(|e| format!("Failed to reveal in explorer: {}", e))?;
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .args(["-R", &path])
            .spawn()
            .map_err(|e| format!("Failed to reveal in finder: {}", e))?;
    }

    Ok(())
}
