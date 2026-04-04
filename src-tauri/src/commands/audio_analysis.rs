//! Optional audio-sidecar for BPM/Key detection (e.g. Essentia).
//! Setting: audio_sidecar_path = path to executable that accepts --file <path> and prints JSON { "bpm": number?, "key": string? }.

use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

use tauri::State;

use crate::db::DbState;
use rusqlite::params;

#[derive(serde::Serialize, Default)]
pub struct AudioAnalysisResult {
    pub bpm: Option<f64>,
    pub key: Option<String>,
    pub confidence: Option<f64>,
}

#[tauri::command]
pub fn analyze_audio_bpm_key(state: State<DbState>, file_path: String) -> Result<AudioAnalysisResult, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let sidecar = crate::db::queries::get_setting(&conn, "audio_sidecar_path")
        .map_err(|e| e.to_string())?
        .flatten();
    let sidecar = sidecar.ok_or("Audio sidecar not configured. Set audio_sidecar_path in settings.")?;
    if sidecar.is_empty() {
        return Err("Audio sidecar path is empty.".to_string());
    }
    if !std::path::Path::new(&file_path).exists() {
        return Err(format!("File not found: {}", file_path));
    }

    // Стабильность: best-effort sidecar. Таймаут 30с, до 3 попыток с экспоненциальной задержкой.
    // Если sidecar не запускается/падает — возвращаем понятную ошибку (выше уровни решают, как деградировать).
    let mut last_err: Option<String> = None;
    for attempt in 0..3 {
        // Простейший backoff: 0ms, 250ms, 750ms.
        if attempt > 0 {
            let backoff_ms = 250u64 * (attempt as u64) * (attempt as u64);
            sleep(Duration::from_millis(backoff_ms));
        }

        let out = match run_sidecar_with_timeout(&sidecar, &file_path, Duration::from_secs(30)) {
            Ok(o) => o,
            Err(e) => {
                last_err = Some(e);
                continue;
            }
        };

        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            last_err = Some(format!("Sidecar failed: {}", stderr.trim()));
            continue;
        }

        let stdout = match String::from_utf8(out.stdout) {
            Ok(s) => s,
            Err(e) => {
                last_err = Some(e.to_string());
                continue;
            }
        };

        let json: serde_json::Value = match serde_json::from_str(stdout.trim()) {
            Ok(v) => v,
            Err(e) => {
                last_err = Some(format!("Invalid JSON from sidecar: {}", e));
                continue;
            }
        };

        let bpm = json.get("bpm").and_then(|v| v.as_f64());
        let key = json.get("key").and_then(|v| v.as_str()).map(String::from);
        let confidence = json.get("confidence").and_then(|v| v.as_f64());
        return Ok(AudioAnalysisResult { bpm, key, confidence });
    }

    Err(last_err.unwrap_or_else(|| "Sidecar failed".to_string()))
}

fn run_sidecar_with_timeout(
    sidecar_path: &str,
    file_path: &str,
    timeout: Duration,
) -> Result<std::process::Output, String> {
    let mut child = Command::new(sidecar_path)
        .args(["--file", file_path])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to run sidecar: {}", e))?;

    let start = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_status)) => {
                return child
                    .wait_with_output()
                    .map_err(|e| format!("Failed to read sidecar output: {}", e));
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    child.kill().ok();
                    let _ = child.wait();
                    return Err("Sidecar timeout (30s)".to_string());
                }
                sleep(Duration::from_millis(50));
            }
            Err(e) => {
                child.kill().ok();
                let _ = child.wait();
                return Err(format!("Failed to wait for sidecar: {}", e));
            }
        }
    }
}

#[tauri::command]
pub fn analyze_and_apply_audio_bpm_key(
    state: State<DbState>,
    project_id: i64,
    file_path: String,
) -> Result<AudioAnalysisResult, String> {
    let res = analyze_audio_bpm_key(state.clone(), file_path)?;
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    let now = chrono::Utc::now().timestamp();
    conn.execute(
        "UPDATE projects
         SET bpm_auto = COALESCE(?1, bpm_auto),
             key_auto = COALESCE(?2, key_auto),
             bpm_key_confidence = COALESCE(?3, bpm_key_confidence),
             bpm_key_analyzed_at = ?4,
             updated_at = datetime('now')
         WHERE id = ?5",
        params![res.bpm, res.key, res.confidence, now, project_id],
    )
    .map_err(|e| e.to_string())?;

    // Optional: if user hasn't set values manually, backfill the primary fields too.
    if let Some(bpm) = res.bpm {
        crate::db::queries::set_bpm_if_empty(&conn, project_id, bpm).ok();
    }
    if let Some(ref key) = res.key {
        crate::db::queries::set_key_if_empty(&conn, project_id, key).ok();
    }

    Ok(res)
}
