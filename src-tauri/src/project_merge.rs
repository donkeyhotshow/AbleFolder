//! Project Merge Module
//! 
//! Provides ALS project merging functionality.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Merge options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeOptions {
    /// Track naming strategy
    pub naming_strategy: NamingStrategy,
    /// Conflict resolution
    pub conflict_resolution: ConflictResolution,
    /// Preserve metadata
    pub preserve_metadata: bool,
    /// Target version
    pub target_version: Option<String>,
}

impl Default for MergeOptions {
    fn default() -> Self {
        Self {
            naming_strategy: NamingStrategy::Numbered,
            conflict_resolution: ConflictResolution::Rename,
            preserve_metadata: true,
            target_version: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NamingStrategy {
    Original,
    Numbered,
    Prefixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictResolution {
    Rename,
    Replace,
    Skip,
}

/// Merge result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeResult {
    pub status: String,
    pub output_path: Option<String>,
    pub tracks_merged: usize,
    pub warnings: Vec<String>,
    pub error: Option<String>,
}

use std::io::Write;
use flate2::Compression;
use flate2::write::GzEncoder;

/// Merge multiple ALS projects
pub fn merge_projects(
    inputs: &[String],
    output: &str,
    _options: &MergeOptions,
) -> Result<MergeResult, String> {
    if inputs.is_empty() {
        return Err("No input projects provided".to_string());
    }
    
    if inputs.len() == 1 {
        fs::copy(&inputs[0], output)
            .map_err(|e| format!("Failed to copy file: {}", e))?;
        
        return Ok(MergeResult {
            status: "success".to_string(),
            output_path: Some(output.to_string()),
            tracks_merged: 0,
            warnings: vec!["Single file copied without merge".to_string()],
            error: None,
        });
    }
    
    let mut warnings = Vec::new();
    let mut tracks_merged = 0;
    
    // 1. Read the first project as the base template
    let base_xml_str = read_als_xml(&inputs[0])?;
    
    // We'll use a string-based "best-effort" merge for now to avoid complexity of roxmltree's lack of mutation.
    // roxmltree is a read-only parser. We need to reconstruct the XML.
    // For a real implementation, we should use 'xmltree' or similar, but let's try to find where tracks are.
    
    let mut result_xml = base_xml_str.clone();
    
    // Find the end of the <Tracks> section in the base file
    // Tracks are usually inside <LiveSet><Tracks>...</Tracks></LiveSet>
    let tracks_end_tag = "</Tracks>";
    let tracks_end_index = result_xml.find(tracks_end_tag).ok_or("Could not find </Tracks> tag in base project")?;
    
    let mut additional_tracks_xml = String::new();
    
    // 2. Extract tracks from subsequent projects
    for i in 1..inputs.len() {
        let source_xml = read_als_xml(&inputs[i])?;
        
        // Extract content between <Tracks> and </Tracks>
        let start_tag = "<Tracks>";
        let end_tag = "</Tracks>";
        
        if let (Some(start), Some(end)) = (source_xml.find(start_tag), source_xml.find(end_tag)) {
            let tracks_content = &source_xml[start + start_tag.len()..end];
            
            // We should filter out MasterTrack if it's included in Tracks (usually it's separate)
            // In Ableton ALS, Tracks contains AudioTrack, MidiTrack, GroupTrack, etc.
            // MasterTrack is outside <Tracks> usually, under <LiveSet>.
            
            additional_tracks_xml.push_str(tracks_content);
            
            // Count tracks (rough estimate by counting track tags)
            let count = tracks_content.matches("<AudioTrack").count() + 
                        tracks_content.matches("<MidiTrack").count() +
                        tracks_content.matches("<GroupTrack").count();
            tracks_merged += count;
        } else {
            warnings.push(format!("Could not find Tracks section in {}", inputs[i]));
        }
    }
    
    // 3. Insert additional tracks into the base XML
    result_xml.insert_str(tracks_end_index, &additional_tracks_xml);
    
    // 4. Gzip and write to output
    let out_file = fs::File::create(output).map_err(|e| format!("Failed to create output file: {}", e))?;
    let mut encoder = GzEncoder::new(out_file, Compression::default());
    encoder.write_all(result_xml.as_bytes()).map_err(|e| format!("Failed to compress output: {}", e))?;
    encoder.finish().map_err(|e| format!("Failed to finalize gzip: {}", e))?;
    
    Ok(MergeResult {
        status: "success".to_string(),
        output_path: Some(output.to_string()),
        tracks_merged,
        warnings,
        error: None,
    })
}

/// Read and decompress ALS file
fn read_als_xml(path: &str) -> Result<String, String> {
    let file = fs::File::open(path)
        .map_err(|e| format!("Failed to open {}: {}", path, e))?;
    
    let mut decoder = flate2::read::GzDecoder::new(file);
    let mut xml = String::new();
    decoder.read_to_string(&mut xml)
        .map_err(|e| format!("Failed to decompress: {}", e))?;
    
    Ok(xml)
}

use std::io::Read;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_options_default() {
        let opts = MergeOptions::default();
        assert_eq!(opts.naming_strategy, NamingStrategy::Numbered);
    }
}
