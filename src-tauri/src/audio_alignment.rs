//! Native Rust Audio Alignment
//! 
//! Provides FFT-based cross-correlation for audio alignment.
//! This replaces the Python-based alignment with native Rust for better performance.

use rustfft::{FftPlanner, num_complex::Complex};
use std::f32::consts::PI;

/// Alignment result
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AlignmentResult {
    pub status: String,
    pub reference: Option<String>,
    pub delayed: Option<String>,
    pub output: Option<String>,
    pub offset_samples: i32,
    pub offset_seconds: f64,
    pub sample_rate: u32,
    pub method: String,
    pub correlation: f64,
    pub error: Option<String>,
}

/// Find best alignment offset between two audio signals
/// Uses FFT-based cross-correlation for O(n log n) performance.
pub fn find_alignment_offset(
    reference: &[f32],
    delayed: &[f32],
    max_offset_samples: usize,
    sample_rate: u32,
) -> Result<AlignmentResult, String> {
    if reference.len() != delayed.len() {
        return Err("Reference and delayed signals must have the same length".to_string());
    }

    let max_offset = max_offset_samples.min(reference.len() / 2);
    
    // Convert stereo to mono
    let ref_mono = to_mono(reference);
    let del_mono = to_mono(delayed);
    
    // Apply Hann window
    let ref_windowed = apply_hann_window(&ref_mono);
    let del_windowed = apply_hann_window(&del_mono);
    
    // FFT cross-correlation
    let correlation = fft_cross_correlation(&ref_windowed, &del_windowed)?;
    
    // Find peak
    let center = correlation.len() / 2;
    let search_start = center.saturating_sub(max_offset);
    let search_end = (center + max_offset).min(correlation.len() - 1);
    
    let mut max_idx = search_start;
    let mut max_val = f32::MIN;
    
    for i in search_start..=search_end {
        if correlation[i] > max_val {
            max_val = correlation[i];
            max_idx = i;
        }
    }
    
    let offset_samples = max_idx as i32 - center as i32;
    let offset_seconds = offset_samples as f64 / sample_rate as f64;
    
    // Calculate confidence
    let mean_corr: f32 = correlation.iter().map(|x| x.abs()).sum::<f32>() / correlation.len() as f32;
    let confidence = if mean_corr > 0.0 { max_val.abs() / mean_corr } else { 0.0 };
    
    Ok(AlignmentResult {
        status: "success".to_string(),
        reference: None,
        delayed: None,
        output: None,
        offset_samples,
        offset_seconds,
        sample_rate,
        method: "rust_fft".to_string(),
        correlation: confidence as f64,
        error: None, // Ensure error is explicitly set to None on success
    })
}

fn to_mono(samples: &[f32]) -> Vec<f32> {
    // Stereo interleaved: even count = pairs of (L, R)
    // Odd count or single channel: treat as already mono
    if samples.len() % 2 != 0 || samples.len() < 2 {
        return samples.to_vec();
    }
    
    let num_samples = samples.len() / 2;
    let mut mono = Vec::with_capacity(num_samples);
    
    for i in 0..num_samples {
        mono.push((samples[i * 2] + samples[i * 2 + 1]) / 2.0);
    }
    
    mono
}

fn apply_hann_window(signal: &[f32]) -> Vec<f32> {
    let n = signal.len();
    signal.iter()
        .enumerate()
        .map(|(i, &s)| s * (0.5 * (1.0 - (2.0 * PI * i as f32 / (n - 1) as f32).cos())))
        .collect()
}

fn fft_cross_correlation(signal1: &[f32], signal2: &[f32]) -> Result<Vec<f32>, String> {
    let n = signal1.len();
    let fft_size = next_power_of_2(n * 2);
    
    let mut input1 = vec![Complex::new(0.0, 0.0); fft_size];
    let mut input2 = vec![Complex::new(0.0, 0.0); fft_size];
    
    for i in 0..n {
        input1[i] = Complex::new(signal1[i], 0.0);
        input2[i] = Complex::new(signal2[i], 0.0);
    }
    
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(fft_size);
    
    // In rustfft v6.1+, process() does not return a Result and is panic-free if buffers match.
    // We already ensured buffers match fft_size above.
    fft.process(&mut input1);
    fft.process(&mut input2);
    
    for i in 0..fft_size {
        input1[i] = input1[i] * input2[i].conj();
    }
    
    let mut output = input1;
    let ifft = planner.plan_fft_inverse(fft_size);
    ifft.process(&mut output);
    
    Ok(output.iter().map(|c| c.re / fft_size as f32).collect())
}

fn next_power_of_2(n: usize) -> usize {
    let mut v = n;
    v -= 1;
    v |= v >> 1;
    v |= v >> 2;
    v |= v >> 4;
    v |= v >> 8;
    v |= v >> 16;
    v + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alignment() {
        let reference = vec![0.0f32; 1000];
        let mut delayed = reference.clone();
        delayed.rotate_left(100);
        
        let result = find_alignment_offset(&reference, &delayed, 500, 44100).unwrap();
        
        assert!((result.offset_samples - 100).abs() < 50);
    }
}
