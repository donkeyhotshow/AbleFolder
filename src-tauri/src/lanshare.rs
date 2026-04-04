use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;
use tauri::{AppHandle, Manager};
use crate::db::DbState;
use crate::db::queries;

pub struct LanshareState {
    pub token: String,
    pub port: u16,
}

pub fn start_lanshare_server(app: AppHandle, port: u16) -> String {
    // Generate random 8-char token
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let token: String = (0..8)
        .map(|_| {
            let idx = rng.gen_range(0..62);
            let chars = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
            chars[idx] as char
        })
        .collect();

    let app_clone = app.clone();
    let token_clone = token.clone();
    thread::spawn(move || {
        let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).expect("Failed to bind Lanshare port");
        log::info!("Lanshare server started on port {} with token {}", port, token_clone);

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let app_inner = app_clone.clone();
                    let t = token_clone.clone();
                    thread::spawn(move || {
                        if let Err(e) = handle_connection(stream, app_inner, &t) {
                            log::error!("Lanshare connection error: {}", e);
                        }
                    });
                }
                Err(e) => {
                    log::error!("Lanshare accept error: {}", e);
                }
            }
        }
    });

    token
}

fn handle_connection(mut stream: TcpStream, app: AppHandle, expected_token: &str) -> Result<(), String> {
    let mut buffer = [0; 1024];
    stream.read(&mut buffer).map_err(|e| e.to_string())?;

    let request = String::from_utf8_lossy(&buffer);
    let mut lines = request.lines();
    let first_line = lines.next().ok_or("Empty request")?;
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    if parts.len() < 2 {
        return Err("Invalid request".to_string());
    }

    let url_full = parts[1];
    let (url, query) = if let Some(idx) = url_full.find('?') {
        (&url_full[..idx], &url_full[idx + 1..])
    } else {
        (url_full, "")
    };

    // Simple token check
    let mut authorized = false;
    for param in query.split('&') {
        if param.starts_with("token=") && &param[6..] == expected_token {
            authorized = true;
            break;
        }
    }

    if !authorized {
        return serve_401(stream);
    }
    
    if url == "/" {
        serve_index(stream, app, expected_token)
    } else if url.starts_with("/audio/") {
        let file_path = &url[7..]; // Remove /audio/
        serve_audio(stream, file_path)
    } else {
        serve_404(stream)
    }
}

fn serve_index(mut stream: TcpStream, app: AppHandle, token: &str) -> Result<(), String> {
    let state = app.state::<DbState>();
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    
    let projects = queries::get_projects(&conn, &crate::db::models::ProjectFilters {
        has_export: Some(true),
        archived: Some(false),
        ..Default::default()
    })?;

    let mut html = String::from(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no">
    <title>AbleFolder Mobile</title>
    <style>
        :root {
            --bg: #0f172a;
            --surface: #1e293b;
            --accent: #3b82f6;
            --text: #f8fafc;
            --text-muted: #94a3b8;
            --border: rgba(255,255,255,0.1);
        }
        * { box-sizing: border-box; -webkit-tap-highlight-color: transparent; }
        body { 
            font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif; 
            background: var(--bg); 
            color: var(--text); 
            margin: 0; 
            padding-bottom: 40px;
            line-height: 1.5;
        }
        header {
            position: sticky;
            top: 0;
            background: rgba(15, 23, 42, 0.8);
            backdrop-filter: blur(12px);
            -webkit-backdrop-filter: blur(12px);
            padding: 20px;
            border-bottom: 1px solid var(--border);
            z-index: 100;
            display: flex;
            align-items: center;
            justify-content: space-between;
        }
        h1 { margin: 0; font-size: 1.25rem; font-weight: 700; letter-spacing: -0.025em; }
        .container { padding: 16px; max-width: 600px; margin: 0 auto; }
        .project-card {
            background: var(--surface);
            border-radius: 16px;
            padding: 16px;
            margin-bottom: 16px;
            border: 1px solid var(--border);
            box-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.1), 0 2px 4px -1px rgba(0, 0, 0, 0.06);
            transition: transform 0.2s;
        }
        .project-name { font-size: 1.1rem; font-weight: 600; margin-bottom: 4px; color: #fff; }
        .project-meta { font-size: 0.8rem; color: var(--text-muted); margin-bottom: 12px; display: flex; gap: 8px; flex-wrap: wrap; }
        .tag-pill {
            background: rgba(59, 130, 246, 0.15);
            color: #60a5fa;
            padding: 2px 8px;
            border-radius: 9999px;
            font-size: 0.7rem;
            font-weight: 600;
            text-transform: uppercase;
        }
        .genre-pill {
            background: rgba(16, 185, 129, 0.15);
            color: #34d399;
            padding: 2px 8px;
            border-radius: 9999px;
            font-size: 0.7rem;
            font-weight: 600;
            text-transform: uppercase;
        }
        .key-pill {
            background: rgba(245, 158, 11, 0.15);
            color: #fbbf24;
            padding: 2px 8px;
            border-radius: 9999px;
            font-size: 0.7rem;
            font-weight: 600;
        }
        audio {
            width: 100%;
            height: 36px;
            margin-top: 8px;
            border-radius: 8px;
            filter: invert(100%) hue-rotate(180deg) brightness(1.2);
        }
        .empty { text-align: center; color: var(--text-muted); margin-top: 100px; }
        .dot { 
            height: 8px; width: 8px; background-color: #10b981; border-radius: 50%; display: inline-block; margin-right: 8px;
            box-shadow: 0 0 10px #10b981;
        }
    </style>
</head>
<body>
    <header>
        <h1>AbleFolder Lanshare</h1>
        <div style="display: flex; align-items: center; font-size: 0.75rem; color: #10b981; font-weight: 600;">
            <span class="dot"></span> LIVE
        </div>
    </header>
    <div class="container">
"#);

    if projects.is_empty() {
        html.push_str("<div class='empty'>No projects with bounces found.</div>");
    }

    for p in projects {
        let bounces = queries::get_bounces_for_project(&conn, p.id)?;
        if let Some(b) = bounces.first() {
             html.push_str("<div class='project-card'>");
             html.push_str(&format!(
                "<div class='project-name'>{}</div>",
                p.name
            ));
            
            html.push_str("<div class='project-meta'>");
            if !p.genre_label.is_empty() {
                html.push_str(&format!("<span class='genre-pill'>{}</span>", p.genre_label));
            }
            if let Some(k) = p.camelot_key.as_ref() {
                html.push_str(&format!("<span class='key-pill'>{}</span>", k));
            } else if !p.musical_key.is_empty() {
                html.push_str(&format!("<span class='key-pill'>{}</span>", p.musical_key));
            }
            for tag in p.tags.iter().take(3) {
                 html.push_str(&format!("<span class='tag-pill'>{}</span>", tag.name));
            }
            html.push_str("</div>");

             html.push_str(&format!(
                "<audio controls preload='none' src='/audio/{}?token={}'></audio>",
                encode_url(&b.bounce_path.replace("\\", "/")),
                token
            ));
            html.push_str("</div>");
        }
    }

    html.push_str(r#"
    </div>
    <script>
        // Ensure only one audio plays at a time
        const audios = document.querySelectorAll('audio');
        audios.forEach(audio => {
            audio.addEventListener('play', () => {
                audios.forEach(other => {
                    if (other !== audio) {
                        other.pause();
                    }
                });
            });
        });
    </script>
</body>
</html>"#);

    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}",
        html.len(),
        html
    );
    stream.write_all(response.as_bytes()).map_err(|e| e.to_string())?;
    Ok(())
}

fn serve_401(mut stream: TcpStream) -> Result<(), String> {
    let msg = "HTTP/1.1 401 UNAUTHORIZED\r\n\r\nUnauthorized: Missing or invalid token";
    stream.write_all(msg.as_bytes()).map_err(|e| e.to_string())?;
    Ok(())
}

fn serve_audio(mut stream: TcpStream, path: &str) -> Result<(), String> {
    let decoded_path = decode_url(path);
    let file_path = Path::new(&decoded_path);
    
    if !file_path.exists() {
        return serve_404(stream);
    }

    let file_data = std::fs::read(file_path).map_err(|e| e.to_string())?;
    let response_header = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: audio/mpeg\r\nContent-Length: {}\r\n\r\n",
        file_data.len()
    );
    
    stream.write_all(response_header.as_bytes()).map_err(|e| e.to_string())?;
    stream.write_all(&file_data).map_err(|e| e.to_string())?;
    Ok(())
}

fn serve_404(mut stream: TcpStream) -> Result<(), String> {
    let msg = "HTTP/1.1 404 NOT FOUND\r\n\r\nNot Found";
    stream.write_all(msg.as_bytes()).map_err(|e| e.to_string())?;
    Ok(())
}

fn decode_url(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '%' {
            let h1 = chars.next().unwrap_or('0');
            let h2 = chars.next().unwrap_or('0');
            if let Ok(b) = u8::from_str_radix(&format!("{}{}", h1, h2), 16) {
                out.push(b as char);
            }
        } else if c == '+' {
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    out
}

fn encode_url(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(*b as char);
            }
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

#[tauri::command]
pub fn get_lanshare_status(state: tauri::State<'_, LanshareState>) -> Result<LanshareState, String> {
    Ok(LanshareState {
        token: state.token.clone(),
        port: state.port,
    })
}

// Implement Serialize for LanshareState
impl serde::Serialize for LanshareState {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("LanshareState", 2)?;
        state.serialize_field("token", &self.token)?;
        state.serialize_field("port", &self.port)?;
        state.end()
    }
}
