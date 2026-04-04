use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use walkdir::WalkDir;
use std::collections::HashMap;

use crate::als_parser;

#[derive(serde::Serialize, Clone)]
pub struct MissingSampleInfo {
    pub original_path: String,
    pub filename: String,
}

pub fn scan_missing_samples(als_path: &Path) -> Result<Vec<MissingSampleInfo>, String> {
    let metadata = als_parser::parse_als(als_path)?;
    let mut missing = Vec::new();

    for sr in metadata.samples {
        if !Path::new(&sr.path).exists() {
            missing.push(MissingSampleInfo {
                original_path: sr.path.clone(),
                filename: sr.filename.clone(),
            });
        }
    }

    Ok(missing)
}

pub fn fix_missing_samples(als_path: &Path, search_dir: &str) -> Result<usize, String> {
    let missing_samples = scan_missing_samples(als_path)?;
    if missing_samples.is_empty() {
        return Ok(0); // Nothing to fix
    }

    // Read full XML
    let file = File::open(als_path).map_err(|e| format!("Failed to open .als file: {}", e))?;
    let mut decoder = GzDecoder::new(file);
    let mut xml_string = String::new();
    
    if let Err(_) = decoder.read_to_string(&mut xml_string) {
        // Fallback to plain read if it's not compressed
        let mut file_plain = File::open(als_path).map_err(|e| format!("Failed to reopen file: {}", e))?;
        xml_string.clear();
        file_plain.read_to_string(&mut xml_string).map_err(|e| format!("Failed to read raw xml: {}", e))?;
    }

    // Build map of filename -> missing path
    let mut filename_to_missing = HashMap::new();
    for ms in &missing_samples {
        filename_to_missing.insert(ms.filename.clone(), ms.original_path.clone());
    }

    // Walk the directory once to find replacements
    let mut filename_to_new_path = HashMap::new();
    let search_path = Path::new(search_dir);
    if search_path.exists() {
        for entry in WalkDir::new(search_path).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let fname = entry.file_name().to_string_lossy().to_string();
                if filename_to_missing.contains_key(&fname) {
                    filename_to_new_path.insert(fname, entry.path().to_string_lossy().to_string());
                }
            }
        }
    }

    let mut fixed_count = 0;
    // Perform string replacements
    for ms in &missing_samples {
        if let Some(new_path) = filename_to_new_path.get(&ms.filename) {
            let old_pattern = format!("Value=\"{}\"", escape_xml_attr(&ms.original_path));
            let new_pattern = format!("Value=\"{}\"", escape_xml_attr(new_path));
            
            // Wait, standard Ableton XML might have ampersands escaped or something? 
            // We just use the raw string, but it's risky if the parser returned an unescaped value. 
            // In our `als_parser` we parse it, so it's unescaped. We should construct the raw pattern exactly.
            let old_pattern_raw = format!("Value=\"{}\"", ms.original_path);
            let new_pattern_raw = format!("Value=\"{}\"", new_path);

            if xml_string.contains(&old_pattern_raw) {
                xml_string = xml_string.replace(&old_pattern_raw, &new_pattern_raw);
                fixed_count += 1;
            } else if xml_string.contains(&old_pattern) {
                // Try escaped version
                xml_string = xml_string.replace(&old_pattern, &new_pattern);
                fixed_count += 1;
            }
        }
    }

    if fixed_count > 0 {
        // We will create a backup of the original
        let backup_path = als_path.with_extension("als.backup");
        if !backup_path.exists() {
            std::fs::copy(als_path, &backup_path).map_err(|e| format!("Failed to create backup: {}", e))?;
        }

        // Compress and write back
        let new_file = File::create(als_path).map_err(|e| format!("Failed to create output file: {}", e))?;
        let mut encoder = GzEncoder::new(new_file, Compression::default());
        encoder.write_all(xml_string.as_bytes()).map_err(|e| format!("Failed to write: {}", e))?;
        encoder.finish().map_err(|e| format!("Failed to finish gzip: {}", e))?;
    }

    Ok(fixed_count)
}

fn escape_xml_attr(val: &str) -> String {
    val.replace("&", "&amp;")
       .replace("<", "&lt;")
       .replace(">", "&gt;")
       .replace("\"", "&quot;")
       .replace("'", "&apos;")
}
