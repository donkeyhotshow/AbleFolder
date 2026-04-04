pub fn get_camelot_key(tonic: &str, scale: &str) -> String {
    let is_minor = scale.to_lowercase().contains("minor") || scale == "1";
    
    match (tonic, is_minor) {
        ("Ab", true)  => "1A".to_string(),
        ("B", false)  => "1B".to_string(),
        ("Eb", true)  => "2A".to_string(),
        ("F#", false)  => "2B".to_string(),
        ("Bb", true)  => "3A".to_string(),
        ("Db", false)  => "3B".to_string(),
        ("F", true)   => "4A".to_string(),
        ("Ab", false) => "4B".to_string(),
        ("C", true)   => "5A".to_string(),
        ("Eb", false) => "5B".to_string(),
        ("G", true)   => "6A".to_string(),
        ("Bb", false) => "6B".to_string(),
        ("D", true)   => "7A".to_string(),
        ("F", false)  => "7B".to_string(),
        ("A", true)   => "8A".to_string(),
        ("C", false)  => "8B".to_string(),
        ("E", true)   => "9A".to_string(),
        ("G", false)  => "9B".to_string(),
        ("B", true)   => "10A".to_string(),
        ("D", false)  => "10B".to_string(),
        ("F#", true)  => "11A".to_string(),
        ("A", false)  => "11B".to_string(),
        ("Db", true)  => "12A".to_string(),
        ("E", false)  => "12B".to_string(),
        
        // Aliases / Fallbacks
        ("G#", true)  => "1A".to_string(),
        ("Gb", false) => "2B".to_string(),
        ("A#", true)  => "3A".to_string(),
        ("C#", false) => "3B".to_string(),
        ("D#", true)  => "2A".to_string(),
        
        _ => "".to_string(),
    }
}

pub fn parse_musical_key(key: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = key.split_whitespace().collect();
    if parts.len() >= 2 {
        Some((parts[0].to_string(), parts[1].to_string()))
    } else {
        None
    }
}
