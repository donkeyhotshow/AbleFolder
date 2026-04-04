use std::net::UdpSocket;
use rosc::{OscPacket, OscType};
use std::sync::Arc;
use rusqlite::Connection;
use std::sync::Mutex;
use crate::db::DbState;
use tauri::{AppHandle, Manager};
use std::path::Path;
use crate::db::queries;

pub fn start_tracker(app: AppHandle) {
    let port = 5005;
    let addr = format!("127.0.0.1:{}", port);

    std::thread::spawn(move || {
        let socket = match UdpSocket::bind(&addr) {
            Ok(s) => s,
            Err(e) => {
                log::error!("M4L Tracker: Failed to bind to {}: {}", addr, e);
                return;
            }
        };
        log::info!("M4L Tracker: Listening on {}", addr);

        // Start auto-close loop in another thread
        let app_auto = app.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(60));
                let db_state = match app_auto.try_state::<DbState>() {
                    Some(s) => s,
                    None => continue,
                };
                if let Ok(conn) = db_state.0.lock() {
                    let _ = queries::close_expired_m4l_sessions(&conn, 300); // 5 minutes timeout
                }
            }
        });

        let mut buf = [0u8; rosc::decoder::MTU];

        loop {
            match socket.recv_from(&mut buf) {
                Ok((size, _addr)) => {
                    let (_, packet) = match rosc::decoder::decode_at(&buf, size) {
                        Ok(p) => p,
                        Err(e) => {
                            log::warn!("M4L Tracker: Failed to decode OSC packet: {}", e);
                            continue;
                        }
                    };

                    handle_packet(packet, &app);
                }
                Err(e) => {
                    log::error!("M4L Tracker: Socket receive error: {}", e);
                    break;
                }
            }
        }
    });
}

fn handle_packet(packet: OscPacket, app: &AppHandle) {
    match packet {
        OscPacket::Message(msg) => {
            if msg.addr == "/ablefolder/session" {
                // Expected args: [event: string, als_path: string, bpm: float]
                if msg.args.len() >= 2 {
                    let event = match &msg.args[0] {
                        OscType::String(s) => s.as_str(),
                        _ => return,
                    };
                    let als_path = match &msg.args[1] {
                        OscType::String(s) => s.as_str(),
                        _ => return,
                    };

                    process_event(app, event, als_path);
                }
            }
        }
        OscPacket::Bundle(bundle) => {
            for packet in bundle.content {
                handle_packet(packet, app);
            }
        }
    }
}

fn process_event(app: &AppHandle, event: &str, als_path: &str) {
    let db_state = match app.try_state::<DbState>() {
        Some(s) => s,
        None => return,
    };
    let conn = match db_state.0.lock() {
        Ok(c) => c,
        Err(_) => return,
    };

    // 1. Resolve project by ALS path
    // M4L usually sends the path to the current set. We need to find which project folder contains it.
    // Actually, projects table has project_path (the folder).
    // Let's find the project where project_path is a prefix of als_path or query for set_path.
    
    let project_id: Option<i64> = match conn.query_row(
        "SELECT project_id FROM ableton_sets WHERE set_path = ?1",
        [als_path],
        |row| row.get(0)
    ) {
        Ok(id) => Some(id),
        Err(_) => {
            // Fallback: try to find project by parent directory
            let parent = Path::new(als_path).parent();
            if let Some(p) = parent {
                let p_str = p.to_string_lossy();
                conn.query_row(
                    "SELECT id FROM projects WHERE project_path = ?1",
                    [p_str],
                    |row| row.get(0)
                ).ok()
            } else {
                None
            }
        }
    };

    let project_id = match project_id {
        Some(id) => id,
        None => return, // Project not in DB yet or not found
    };

    let now = chrono::Utc::now().naive_utc();
    let now_unix = now.timestamp();

    match event {
        "heartbeat" | "play" => {
            // Update or create M4L session
            let _ = queries::upsert_m4l_session(&conn, project_id, als_path, now_unix);
        }
        "stop" | "close" => {
            // Close active M4L session for this project
            let _ = queries::close_m4l_session(&conn, project_id, now_unix);
        }
        _ => {}
    }
}
