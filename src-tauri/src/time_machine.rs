use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use git2::{Repository, Signature, IndexAddOption};
use flate2::read::GzDecoder;
use quick_xml::reader::Reader;
use quick_xml::writer::Writer;

#[derive(serde::Serialize, Clone)]
pub struct ProjectVersion {
    pub hash: String,
    pub timestamp: i64,
    pub message: String,
}

pub fn get_history_dir(project_id: i64) -> Result<PathBuf, String> {
    let home = dirs_next::document_dir()
        .ok_or_else(|| "Could not find Documents directory".to_string())?;
    let history_root = home.join("AbleFolder").join("History").join(project_id.to_string());
    
    if !history_root.exists() {
        fs::create_dir_all(&history_root).map_err(|e| e.to_string())?;
    }
    
    Ok(history_root)
}

pub fn init_or_open_repo(project_id: i64) -> Result<Repository, String> {
    let path = get_history_dir(project_id)?;
    match Repository::open(&path) {
        Ok(repo) => Ok(repo),
        Err(_) => Repository::init(&path).map_err(|e| format!("Failed to init git: {}", e)),
    }
}

pub fn commit_version(project_id: i64, als_path: &Path, message: &str) -> Result<String, String> {
    let repo = init_or_open_repo(project_id)?;
    let history_dir = get_history_dir(project_id)?;
    let xml_path = history_dir.join("project.xml");

    // 1. Unzip .als to XML string
    let file = File::open(als_path).map_err(|e| format!("Failed to open .als: {}", e))?;
    let mut decoder = GzDecoder::new(file);
    let mut xml_string = String::new();
    if let Err(_) = decoder.read_to_string(&mut xml_string) {
        // Fallback to raw if not compressed
        let mut file_plain = File::open(als_path).map_err(|e| format!("Reopen error: {}", e))?;
        xml_string.clear();
        file_plain.read_to_string(&mut xml_string).map_err(|e| format!("Read raw error: {}", e))?;
    }

    // 2. Pretty print XML for better diffs
    let pretty_xml = pretty_print_xml(&xml_string)?;
    fs::write(&xml_path, pretty_xml).map_err(|e| format!("Failed to write project.xml: {}", e))?;

    // 3. Git Add & Commit
    let mut index = repo.index().map_err(|e| e.to_string())?;
    index.add_all(["project.xml"].iter(), IndexAddOption::DEFAULT, None).map_err(|e| e.to_string())?;
    index.write().map_err(|e| e.to_string())?;
    
    let tree_id = index.write_tree().map_err(|e| e.to_string())?;
    let tree = repo.find_tree(tree_id).map_err(|e| e.to_string())?;
    
    let sig = Signature::now("AbleFolder", "internal@ablefolder.local").map_err(|e| e.to_string())?;
    
    let parent_commit = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
    
    let commit_id = if let Some(parent) = parent_commit {
        repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &[&parent])
    } else {
        repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &[])
    }.map_err(|e| format!("Commit error: {}", e))?;

    Ok(commit_id.to_string())
}

pub fn get_project_versions(project_id: i64) -> Result<Vec<ProjectVersion>, String> {
    let repo = init_or_open_repo(project_id)?;
    let mut revwalk = repo.revwalk().map_err(|e| e.to_string())?;
    revwalk.push_head().map_err(|e| e.to_string())?;
    
    let mut versions = Vec::new();
    for id in revwalk {
        let oid = id.map_err(|e| e.to_string())?;
        let commit = repo.find_commit(oid).map_err(|e| e.to_string())?;
        versions.push(ProjectVersion {
            hash: oid.to_string(),
            timestamp: commit.time().seconds(),
            message: commit.message().unwrap_or("No message").to_string(),
        });
    }
    
    Ok(versions)
}

fn pretty_print_xml(xml: &str) -> Result<String, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    
    let mut writer = Writer::new_with_indent(Vec::new(), b' ', 2);
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(quick_xml::events::Event::Eof) => break,
            Ok(e) => {
                writer.write_event(e).map_err(|e| e.to_string())?;
            }
            Err(e) => return Err(format!("XML Error: {}", e)),
        }
        buf.clear();
    }

    let result = writer.into_inner();
    String::from_utf8(result).map_err(|e| e.to_string())
}
