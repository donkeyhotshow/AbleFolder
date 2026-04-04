// .als file parser — extracts BPM, key, plugins, and sample references from
// Ableton Live Set files. .als files are gzip-compressed XML.

use std::collections::HashSet;
use std::io::Read;
use std::path::Path;

use crate::db::models::{PluginInfo, ProjectMap, ProjectMapNode};

struct TempTrack {
    id: i32,
    group_id: i32,
    node: ProjectMapNode,
}

/// A sample reference extracted from the .als file.
pub struct SampleRef {
    pub path: String,
    pub filename: String,
}

pub struct Locator {
    pub name: String,
    pub time_beats: f64,
}

pub struct TrackDevice {
    pub track_name: String,
    pub track_type: String,
    pub device_type: String,
    pub device_name: String,
    pub chain_index: i32,
    pub device_index: i32,
}

pub struct AmxdUsage {
    pub device_path: String,
    pub device_name: String,
    pub track_name: String,
    pub track_type: String,
}

/// All metadata extracted from a single .als file.
pub struct AlsMetadata {
    pub bpm: Option<f64>,
    pub key_tonic: Option<String>,
    pub key_scale: Option<String>,
    pub time_signature_numerator: Option<i32>,
    pub time_signature_denominator: Option<i32>,
    pub plugins: Vec<PluginInfo>,
    pub samples: Vec<SampleRef>,
    pub locators: Vec<Locator>,
    pub live_version: Option<String>,
    pub audio_track_count: i32,
    pub midi_track_count: i32,
    pub group_track_count: i32,
    pub return_track_count: i32,
    pub arrangement_length_beats: f64,
    pub arrangement_length_bars: f64,
    pub has_tempo_automation: bool,
    pub devices: Vec<TrackDevice>,
    pub amxd_usage: Vec<AmxdUsage>,
    pub clip_count: i32,
    pub scene_count: i32,
    pub is_frozen: bool,
    pub camelot_key: Option<String>,
}

/// Tonic integer (0-11) to note name mapping used by Ableton's KeySignature node.
const TONIC_NAMES: [&str; 12] = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];

/// Parse an Ableton Live Set (.als) file and extract metadata.
/// Returns Err on I/O or XML parse failures — never panics.
pub fn parse_als(path: &Path) -> Result<AlsMetadata, String> {
    // Read and decompress the gzip file
    let file = std::fs::File::open(path)
        .map_err(|e| format!("Failed to open .als file: {}", e))?;
    let mut decoder = flate2::read::GzDecoder::new(file);
    let mut xml_string = String::new();
    decoder.read_to_string(&mut xml_string)
        .map_err(|e| format!("Failed to decompress .als file: {}", e))?;

    // Parse XML
    let doc = roxmltree::Document::parse(&xml_string)
        .map_err(|e| format!("Failed to parse .als XML: {}", e))?;

    let bpm = extract_bpm(&doc);
    let (key_tonic, key_scale) = extract_key(&doc);
    let (time_signature_numerator, time_signature_denominator) = extract_time_signature(&doc);
    let plugins = extract_plugins(&doc);
    let samples = extract_samples(&doc);
    let locators = extract_locators(&doc);
    let (audio_track_count, midi_track_count, group_track_count, return_track_count) =
        extract_track_counts(&doc);
    let (arrangement_length_beats, arrangement_length_bars, has_tempo_automation) =
        extract_arrangement_stats(&doc, bpm, time_signature_numerator);
    let devices = extract_track_devices(&doc);
    let amxd_usage = extract_amxd_usage(&doc);
    let clip_count = extract_clip_count(&doc);
    let scene_count = extract_scene_count(&doc);
    let is_frozen = extract_is_frozen(&doc);
    
    let camelot_key = if let (Some(t), Some(s)) = (&key_tonic, &key_scale) {
        Some(crate::utils::music::get_camelot_key(t, s))
    } else {
        None
    };
    
    // Extract live version from root node: <Ableton Creator="Ableton Live 11.3.10">
    let live_version = doc
        .root_element()
        .attribute("Creator")
        .map(|s| s.to_string());

    Ok(AlsMetadata {
        bpm,
        key_tonic,
        key_scale,
        time_signature_numerator,
        time_signature_denominator,
        plugins,
        samples,
        locators,
        live_version,
        audio_track_count,
        midi_track_count,
        group_track_count,
        return_track_count,
        arrangement_length_beats,
        arrangement_length_bars,
        has_tempo_automation,
        devices,
        amxd_usage,
        clip_count,
        scene_count,
        is_frozen,
        camelot_key,
    })
}

/// Find the first <Tempo> node and read its <Manual Value="..."/> child.
fn extract_bpm(doc: &roxmltree::Document) -> Option<f64> {
    for node in doc.descendants() {
        if node.has_tag_name("Tempo") {
            for child in node.children() {
                if child.has_tag_name("Manual") {
                    if let Some(val) = child.attribute("Value") {
                        return val.parse::<f64>().ok();
                    }
                }
            }
        }
    }
    None
}

/// Find <KeySignature> → <Tonic Value="N"/> and <Scale Value="N"/>.
/// Tonic 0-11 maps to note names; Scale 0=Major, 1=Minor.
fn extract_key(doc: &roxmltree::Document) -> (Option<String>, Option<String>) {
    for node in doc.descendants() {
        if node.has_tag_name("KeySignature") {
            let mut tonic: Option<String> = None;
            let mut scale: Option<String> = None;

            for child in node.descendants() {
                if child.has_tag_name("Tonic") {
                    if let Some(val) = child.attribute("Value") {
                        if let Ok(idx) = val.parse::<usize>() {
                            if idx < TONIC_NAMES.len() {
                                tonic = Some(TONIC_NAMES[idx].to_string());
                            }
                        }
                    }
                }
                if child.has_tag_name("Scale") {
                    if let Some(val) = child.attribute("Value") {
                        scale = Some(match val {
                            "0" => "Major".to_string(),
                            "1" => "Minor".to_string(),
                            _ => format!("Scale {}", val),
                        });
                    }
                }
            }

            if tonic.is_some() {
                return (tonic, scale);
            }
        }
    }
    (None, None)
}

/// Extract time signature from the first matching <TimeSignature ...> element.
/// Ableton stores Numerator/Denominator as attributes on the TimeSignature node.
fn extract_time_signature(doc: &roxmltree::Document) -> (Option<i32>, Option<i32>) {
    for node in doc.descendants() {
        let tag = node.tag_name().name();
        if tag.contains("TimeSignature") {
            let num = node
                .attribute("Numerator")
                .and_then(|v| v.parse::<i32>().ok());
            let den = node
                .attribute("Denominator")
                .and_then(|v| v.parse::<i32>().ok());
            if num.is_some() || den.is_some() {
                return (num, den);
            }
        }
    }
    (None, None)
}

/// Extract all unique plugins from the XML tree.
fn extract_plugins(doc: &roxmltree::Document) -> Vec<PluginInfo> {
    let mut seen = HashSet::new();
    let mut plugins = Vec::new();

    for node in doc.descendants() {
        let (name_tag, plugin_type) = match node.tag_name().name() {
            "VstPluginInfo" => ("PlugName", "vst2"),
            "Vst3PluginInfo" => ("Name", "vst3"),
            "AuPluginInfo" => ("Name", "au"),
            "MxDeviceInfo" => ("DisplayName", "max_for_live"),
            _ => continue,
        };

        // For Vst3PluginInfo, use direct children only (not descendants)
        // to avoid picking up the empty <Name> inside <Vst3Preset>
        let name_value = if node.tag_name().name() == "Vst3PluginInfo" {
            node.children()
                .find(|c| c.has_tag_name(name_tag))
                .and_then(|c| c.attribute("Value"))
        } else {
            node.descendants()
                .find(|c| c.has_tag_name(name_tag))
                .and_then(|c| c.attribute("Value"))
        };

        if let Some(name) = name_value {
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                let key = trimmed.to_lowercase();
                if seen.insert(key) {
                    plugins.push(PluginInfo {
                        name: trimmed.to_string(),
                        plugin_type: plugin_type.to_string(),
                        installed: false,
                    });
                }
            }
        }
    }

    plugins
}

/// Extract all unique sample file references from <SampleRef> → <FileRef> → <Path>.
fn extract_samples(doc: &roxmltree::Document) -> Vec<SampleRef> {
    let mut seen = HashSet::new();
    let mut samples = Vec::new();

    for node in doc.descendants() {
        if node.has_tag_name("SampleRef") {
            // Look for FileRef → Path child
            for child in node.descendants() {
                if child.has_tag_name("FileRef") {
                    for fc in child.children() {
                        if fc.has_tag_name("Path") {
                            if let Some(path_val) = fc.attribute("Value") {
                                let trimmed = path_val.trim();
                                if !trimmed.is_empty() && seen.insert(trimmed.to_string()) {
                                    let filename = Path::new(trimmed)
                                        .file_name()
                                        .map(|f| f.to_string_lossy().to_string())
                                        .unwrap_or_else(|| trimmed.to_string());
                                    samples.push(SampleRef {
                                        path: trimmed.to_string(),
                                        filename,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    samples
}

/// Extract timeline markers (locators) from <Locators> -> <Locator>
fn extract_locators(doc: &roxmltree::Document) -> Vec<Locator> {
    let mut locators = Vec::new();
    
    for node in doc.descendants() {
        if node.has_tag_name("Locator") {
            let mut name = String::new();
            let mut time_beats = 0.0;
            
            for child in node.children() {
                if child.has_tag_name("Name") {
                    if let Some(val) = child.attribute("Value") {
                        name = val.to_string();
                    }
                } else if child.has_tag_name("Time") {
                    if let Some(val) = child.attribute("Value") {
                        if let Ok(t) = val.parse::<f64>() {
                            time_beats = t;
                        }
                    }
                }
            }
            
            if !name.is_empty() {
                locators.push(Locator { name, time_beats });
            }
        }
    }
    
    locators
}

fn extract_track_counts(doc: &roxmltree::Document) -> (i32, i32, i32, i32) {
    let mut audio = 0;
    let mut midi = 0;
    let mut group = 0;
    let mut return_tracks = 0;

    for node in doc.descendants() {
        if node.has_tag_name("AudioTrack") {
            audio += 1;
        } else if node.has_tag_name("MidiTrack") {
            midi += 1;
        } else if node.has_tag_name("GroupTrack") {
            group += 1;
        } else if node.has_tag_name("ReturnTrack") {
            return_tracks += 1;
        }
    }

    (audio, midi, group, return_tracks)
}

fn extract_arrangement_stats(
    doc: &roxmltree::Document,
    bpm: Option<f64>,
    time_sig_numerator: Option<i32>,
) -> (f64, f64, bool) {
    let mut max_time_beats = 0.0;
    let mut has_tempo_automation = false;

    for node in doc.descendants() {
        if node.has_tag_name("Locator") {
            for child in node.children() {
                if child.has_tag_name("Time") {
                    if let Some(val) = child.attribute("Value") {
                        if let Ok(t) = val.parse::<f64>() {
                            if t > max_time_beats {
                                max_time_beats = t;
                            }
                        }
                    }
                }
            }
        }

        if node.has_tag_name("TempoAutomation") || node.has_tag_name("AutomationTarget") {
            has_tempo_automation = true;
        }
    }

    // Use time signature numerator for bars calculation (default 4 for 4/4)
    let beats_per_bar = time_sig_numerator.unwrap_or(4) as f64;
    let bars = if let Some(b) = bpm {
        if b > 0.0 && beats_per_bar > 0.0 {
            max_time_beats / beats_per_bar
        } else {
            0.0
        }
    } else {
        0.0
    };

    (max_time_beats, bars, has_tempo_automation)
}

fn extract_track_devices(doc: &roxmltree::Document) -> Vec<TrackDevice> {
    let mut devices = Vec::new();

    for track in doc.descendants() {
        let (track_type, track_name) = if track.has_tag_name("AudioTrack") {
            ("audio", extract_track_name(&track))
        } else if track.has_tag_name("MidiTrack") {
            ("midi", extract_track_name(&track))
        } else if track.has_tag_name("GroupTrack") {
            ("group", extract_track_name(&track))
        } else if track.has_tag_name("ReturnTrack") {
            ("return", extract_track_name(&track))
        } else {
            continue;
        };

        let mut chain_index = 0;
        for chain in track.descendants().filter(|n| n.has_tag_name("DeviceChain")) {
            let mut device_index = 0;
            for device in chain.children() {
                let (device_type, device_name) = if device.has_tag_name("InstrumentGroupDevice") {
                    ("instrument", extract_device_name(&device))
                } else if device.has_tag_name("AudioEffectGroupDevice")
                    || device.has_tag_name("AudioEffectRackDevice")
                {
                    ("audio_fx", extract_device_name(&device))
                } else if device.has_tag_name("MidiEffectGroupDevice") {
                    ("midi_fx", extract_device_name(&device))
                } else if device.has_tag_name("MxDevice") {
                    ("max_for_live", extract_device_name(&device))
                } else {
                    continue;
                };

                devices.push(TrackDevice {
                    track_name: track_name.clone(),
                    track_type: track_type.to_string(),
                    device_type: device_type.to_string(),
                    device_name,
                    chain_index,
                    device_index,
                });

                device_index += 1;
            }
            chain_index += 1;
        }
    }

    devices
}

fn extract_amxd_usage(doc: &roxmltree::Document) -> Vec<AmxdUsage> {
    let mut result = Vec::new();

    for node in doc.descendants() {
        if node.has_tag_name("MxDevice") {
            let device_name = extract_device_name(&node);
            let mut device_path = String::new();

            for child in node.descendants() {
                if child.has_tag_name("FileRef") {
                    for fc in child.children() {
                        if fc.has_tag_name("Path") {
                            if let Some(val) = fc.attribute("Value") {
                                device_path = val.to_string();
                                break;
                            }
                        }
                    }
                }
            }

            // Find parent track to get correct track_name and track_type
            let (track_name, track_type) = find_parent_track_info(&node);

            if !device_name.is_empty() || !device_path.is_empty() {
                result.push(AmxdUsage {
                    device_path,
                    device_name,
                    track_name,
                    track_type,
                });
            }
        }
    }

    result
}

/// Walk ancestors to find the containing track and return its name and type.
fn find_parent_track_info(node: &roxmltree::Node) -> (String, String) {
    let mut current = node.parent();
    while let Some(parent) = current {
        let tag = parent.tag_name().name();
        let track_type = match tag {
            "AudioTrack" => Some("audio"),
            "MidiTrack"  => Some("midi"),
            "GroupTrack" => Some("group"),
            "ReturnTrack" => Some("return"),
            _ => None,
        };
        if let Some(tt) = track_type {
            let name = extract_track_name(&parent);
            return (name, tt.to_string());
        }
        current = parent.parent();
    }
    (String::new(), "midi".to_string())
}

fn extract_track_name(track: &roxmltree::Node) -> String {
    for child in track.children() {
        if child.has_tag_name("Name") {
            if let Some(val) = child.attribute("Value") {
                return val.to_string();
            }
        }
    }
    String::new()
}

fn extract_device_name(device: &roxmltree::Node) -> String {
    for child in device.children() {
        if child.has_tag_name("Name") || child.has_tag_name("UserName") {
            if let Some(val) = child.attribute("Value") {
                return val.to_string();
            }
        }
    }
    String::new()
}

fn extract_clip_count(doc: &roxmltree::Document) -> i32 {
    let mut count = 0;
    for node in doc.descendants() {
        let tag = node.tag_name().name();
        // Ableton Live sets use AudioClip and MidiClip tags
        if tag == "AudioClip" || tag == "MidiClip" {
            count += 1;
        }
    }
    count
}

fn extract_scene_count(doc: &roxmltree::Document) -> i32 {
    let mut count = 0;
    for node in doc.descendants() {
        if node.has_tag_name("Scene") {
            count += 1;
        }
    }
    count
}

fn extract_is_frozen(doc: &roxmltree::Document) -> bool {
    for node in doc.descendants() {
        if node.has_tag_name("Freeze") {
            if let Some(val) = node.attribute("Value") {
                if val == "true" {
                    return true;
                }
            }
        }
    }
    false
}

/// Parse Project Map to extract hierarchical structure.
pub fn parse_project_map(path: &Path, project_id: i64) -> Result<ProjectMap, String> {
    let file = std::fs::File::open(path)
        .map_err(|e| format!("Failed to open .als file: {}", e))?;
    let mut decoder = flate2::read::GzDecoder::new(file);
    let mut xml_string = String::new();
    
    // We handle fallback just in case some are not compressed
    if let Err(_) = decoder.read_to_string(&mut xml_string) {
        let mut file_plain = std::fs::File::open(path).map_err(|e| format!("Failed to reopen file: {}", e))?;
        xml_string.clear();
        file_plain.read_to_string(&mut xml_string).map_err(|e| format!("Failed to read raw xml: {}", e))?;
    }

    let doc = roxmltree::Document::parse(&xml_string)
        .map_err(|e| format!("Failed to parse .als XML: {}", e))?;

    let mut temp_tracks: Vec<TempTrack> = Vec::new();

    let root = doc.root_element();
    if let Some(ls) = root.children().find(|n| n.has_tag_name("LiveSet")) {
        // Find Tracks
        if let Some(tn) = ls.children().find(|n| n.has_tag_name("Tracks")) {
            for track_node in tn.children().filter(|c| c.is_element()) {
                parse_and_add_track_map(track_node, &mut temp_tracks);
            }
        }
        
        // Find MasterTrack
        if let Some(mn) = ls.children().find(|n| n.has_tag_name("MasterTrack")) {
            parse_and_add_track_map(mn, &mut temp_tracks);
        }
    }

    // Build the tree manually inside here
    let mut top_level = Vec::new();
    let mut child_map: std::collections::HashMap<i32, Vec<ProjectMapNode>> = std::collections::HashMap::new();

    for tt in &temp_tracks {
        if tt.group_id != -1 {
            child_map.entry(tt.group_id).or_insert_with(Vec::new).push(tt.node.clone());
        }
    }

    fn populate_children(node: &mut ProjectMapNode, map: &std::collections::HashMap<i32, Vec<ProjectMapNode>>) {
        if let Some(children) = map.get(&node.id) {
            node.children = children.clone();
            for child in &mut node.children {
                populate_children(child, map);
            }
        }
    }

    for mut tt in temp_tracks {
        if tt.group_id == -1 {
            populate_children(&mut tt.node, &child_map);
            top_level.push(tt.node);
        }
    }

    Ok(ProjectMap {
        project_id,
        tracks: top_level,
    })
}

fn parse_and_add_track_map(track_node: roxmltree::Node, temp_tracks: &mut Vec<TempTrack>) {
    let tag = track_node.tag_name().name();
    let type_name = match tag {
        "AudioTrack" => "audio",
        "MidiTrack" => "midi",
        "GroupTrack" => "group",
        "ReturnTrack" => "return",
        "MasterTrack" => "master",
        _ => return, // Ignore pre-hear, locator tracks etc.
    };

    let id_attr = track_node.attribute("Id").unwrap_or("-1").parse::<i32>().unwrap_or(-1);
    let mut name = extract_track_name(&track_node);
    if name.is_empty() {
        name = format!("{} {}", type_name, id_attr);
    }

    let mut group_id = -1;
    if let Some(group_node) = track_node.children().find(|n| n.has_tag_name("TrackGroupId")) {
        group_id = group_node.attribute("Value").unwrap_or("-1").parse::<i32>().unwrap_or(-1);
    }

    let mut plugins = Vec::new();
    find_devices_map(track_node, &mut plugins);

    temp_tracks.push(TempTrack {
        id: id_attr,
        group_id,
        node: ProjectMapNode {
            id: id_attr,
            name,
            track_type: type_name.to_string(),
            plugins,
            children: Vec::new(),
        }
    });
}

fn find_devices_map(node: roxmltree::Node, plugins: &mut Vec<String>) {
    // Only drill down into DeviceChain -> Devices
    if node.has_tag_name("Devices") {
        for dev in node.children().filter(|c| c.is_element()) {
            let dev_type = dev.tag_name().name();
            if dev_type == "PluginDevice" || dev_type == "AuPluginDevice" {
                let plug_name = extract_plugin_name(&dev);
                if !plug_name.is_empty() {
                    plugins.push(plug_name);
                } else {
                    plugins.push("VST".to_string());
                }
            } else if dev_type == "MxDevice" {
                let plug_name = extract_device_name(&dev);
                if !plug_name.is_empty() {
                    plugins.push(plug_name);
                } else {
                    plugins.push("MaxForLive".to_string());
                }
            } else if dev_type.ends_with("Device") || dev_type.ends_with("Rack") || dev_type == "Eq8" {
                // E.g. AudioEffectGroupDevice, Eq8
                let mut p = extract_device_name(&dev);
                if p.is_empty() {
                    p = dev_type.to_string();
                }
                plugins.push(p);
            }
        }
    } else {
        for child in node.children().filter(|c| c.is_element()) {
            find_devices_map(child, plugins);
        }
    }
}

fn extract_plugin_name(dev: &roxmltree::Node) -> String {
    let mut plug_name = String::new();
    for pd in dev.descendants() {
        if pd.has_tag_name("PlugName") || pd.has_tag_name("Name") { // usually PlugName in VstPluginInfo
            if let Some(val) = pd.attribute("Value") {
                plug_name = val.to_string();
                break;
            }
        }
    }
    plug_name
}
