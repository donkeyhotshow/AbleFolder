//! Audio alignment command for AbleFolder.
//! Provides native Rust cross-correlation for audio alignment.

use std::process::Command;
use tauri::State;

use crate::db::DbState;
use crate::audio_alignment::{self, AlignmentResult};

/// Batch alignment result
#[derive(serde::Serialize, Default)]
pub struct BatchAlignmentResult {
    pub status: String,
    pub results: Vec<AlignmentResult>,
    pub error: Option<String>,
}

/// Align two audio files using native Rust cross-correlation
#[tauri::command]
pub fn align_audio_files(
    reference: String,
    delayed: String,
    output: Option<String>,
    state: State<DbState>,
) -> Result<AlignmentResult, String> {
    // Check if external aligner is configured (fallback)
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let aligner_path = crate::db::queries::get_setting(&conn, "audio_alignment_path")
        .map_err(|e| e.to_string())?
        .flatten();

    // Use native Rust alignment by default
    align_with_rust(&reference, &delayed, output.as_deref())
        .or_else(|_| {
            // Fallback to external aligner if configured
            if let Some(aligner) = aligner_path {
                if !aligner.is_empty() {
                    return align_with_external(&aligner, &reference, &delayed, output.as_deref());
                }
            }
            // Fallback to Python
            align_with_python(&reference, &delayed, output.as_deref())
        })
}

/// Align using native Rust implementation
fn align_with_rust(
    reference: &str,
    delayed: &str,
    output: Option<&str>,
) -> Result<AlignmentResult, String> {
    // Load audio files
    let ref_data = load_audio_wav(reference)?;
    let del_data = load_audio_wav(delayed)?;
    
    // Find alignment
    let mut result = audio_alignment::find_alignment_offset(
        &ref_data.0,
        &del_data.0,
        44100, // Max 1 second offset
        ref_data.1,
    )?;
    
    result.reference = Some(reference.to_string());
    result.delayed = Some(delayed.to_string());
    result.output = output.map(|s| s.to_string());
    
    Ok(result)
}

/// Load WAV file as mono f32 samples
fn load_audio_wav(path: &str) -> Result<(Vec<f32>, u32), String> {
    let file = std::fs::File::open(path)
        .map_err(|e| format!("Failed to open {}: {}", path, e))?;
    
    let reader = hound::WavReader::new(file)
        .map_err(|e| format!("Failed to read WAV: {}", e))?;
    
    let spec = reader.spec();
    let sample_rate = spec.sample_rate;
    
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Int => {
            reader.into_samples::<i32>()
                .filter_map(|s| s.ok())
                .map(|s| s as f32 / i32::MAX as f32)
                .collect()
        }
        hound::SampleFormat::Float => {
            reader.into_samples::<f32>()
                .filter_map(|s| s.ok())
                .collect()
        }
    };
    
    // Convert to mono
    let mono: Vec<f32> = if spec.channels == 2 {
        samples.chunks(2)
            .map(|c| (c[0] + c[1]) / 2.0)
            .collect()
    } else {
        samples
    };
    
    Ok((mono, sample_rate))
}

/// Align with external tool (fallback)
fn align_with_external(
    aligner: &str,
    reference: &str,
    delayed: &str,
    output: Option<&str>,
) -> Result<AlignmentResult, String> {
    let mut cmd = Command::new(aligner);
    cmd.arg("--reference").arg(reference)
        .arg("--delayed").arg(delayed);

    if let Some(out) = output {
        cmd.arg("--output").arg(out);
    }

    let output = cmd.output().map_err(|e| e.to_string())?;

    if output.status.success() {
        let result: AlignmentResult = serde_json::from_slice(&output.stdout)
            .map_err(|e| e.to_string())?;
        Ok(result)
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

/// Align with Python (legacy fallback)
fn align_with_python(
    reference: &str,
    delayed: &str,
    output: Option<&str>,
) -> Result<AlignmentResult, String> {
    Ok(AlignmentResult {
        status: "error".to_string(),
        reference: Some(reference.to_string()),
        delayed: Some(delayed.to_string()),
        output: output.map(|s| s.to_string()),
        offset_samples: 0,
        offset_seconds: 0.0,
        sample_rate: 44100,
        method: "python_unavailable".to_string(),
        correlation: 0.0,
    })
}

/// Batch align multiple audio file pairs
#[tauri::command]
pub fn align_audio_batch(
    pairs: Vec<(String, String, Option<String>)>,  // (reference, delayed, output)
    state: State<DbState>,
) -> Result<BatchAlignmentResult, String> {
    let mut results = Vec::new();

    for (reference, delayed, output) in pairs {
        match align_audio_files(reference, delayed, output, state.clone()) {
            Ok(result) => results.push(result),
            Err(e) => results.push(AlignmentResult {
                status: "error".to_string(),
                error: Some(e),
                ..Default::default()
            }),
        };
    }

    Ok(BatchAlignmentResult {
        status: "completed".to_string(),
        results,
        error: None,
    })
}

/// Get alignment settings
#[tauri::command]
pub fn get_alignment_settings(state: State<DbState>) -> Result<serde_json::Value, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    let aligner_path = crate::db::queries::get_setting(&conn, "audio_alignment_path")
        .map_err(|e| e.to_string())?
        .unwrap_or_default();

    Ok(serde_json::json!({
        "audio_alignment_path": aligner_path
    }))
}

/// Set alignment settings
#[tauri::command]
pub fn set_alignment_settings(
    state: State<DbState>,
    audio_alignment_path: Option<String>,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    if let Some(path) = audio_alignment_path {
        crate::db::queries::set_setting(&conn, "audio_alignment_path", Some(&path))
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

