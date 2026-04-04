use std::path::Path;
use std::fs::File;
use std::io::Read;
use flate2::read::GzDecoder;

#[derive(Debug, Default)]
pub struct AsdMetadata {
    pub duration_seconds: f64,
    pub warp_marker_count: i32,
    pub is_warped: bool,
}

pub fn parse_asd(path: &Path) -> Result<AsdMetadata, String> {
    if !path.exists() {
        return Err("File does not exist".to_string());
    }

    let mut file = File::open(path).map_err(|e| e.to_string())?;
    
    // Check if it's GZiped (magic number 1f 8b)
    let mut magic = [0u8; 2];
    if file.read_exact(&mut magic).is_err() {
        return Err("Failed to read file magic".to_string());
    }

    let mut content = String::new();
    if magic == [0x1f, 0x8b] {
        // Reset file pointer and decode
        let file = File::open(path).map_err(|e| e.to_string())?;
        let mut decoder = GzDecoder::new(file);
        if let Err(e) = decoder.read_to_string(&mut content) {
            // Not a valid Gzip or not UTF-8
            return Err(format!("Failed to decompress ASD: {}", e));
        }
    } else {
        // Try reading as plain text (some ASDs might be plain XML in development?)
        // Standard ASDs are usually binary or gzipped.
        let mut file = File::open(path).map_err(|e| e.to_string())?;
        if let Err(_) = file.read_to_string(&mut content) {
            return Err("ASD file is not a recognized plain-text or Gzip-XML format".to_string());
        }
    }

    // Best-effort XML parsing if we got text
    if content.starts_with("<?xml") || content.contains("<Ableton") {
        return parse_asd_xml(&content);
    }

    Err("Unknown ASD format".to_string())
}

fn parse_asd_xml(content: &str) -> Result<AsdMetadata, String> {
    let mut meta = AsdMetadata::default();
    let doc = roxmltree::Document::parse(content).map_err(|e| e.to_string())?;

    // Try to find warp markers
    let mut marker_count = 0;
    for node in doc.descendants() {
        if node.has_tag_name("WarpMarker") {
            marker_count += 1;
        }
        
        // Duration extraction (rough estimate from last warp marker or analysis data)
        if node.has_tag_name("SampleDuration") {
            if let Some(val) = node.attribute("Value") {
                if let Ok(duration) = val.parse::<f64>() {
                    meta.duration_seconds = duration;
                }
            }
        }

        if node.has_tag_name("IsWarped") {
            if let Some(val) = node.attribute("Value") {
                meta.is_warped = val == "true";
            }
        }
    }
    
    meta.warp_marker_count = marker_count;
    
    Ok(meta)
}
