use std::net::UdpSocket;
use std::sync::{Arc, Mutex};
use std::thread;
use tauri::{AppHandle, Manager, Emitter};
use serde::Serialize;
use std::time::Duration;

#[derive(Clone, Serialize, Debug)]
pub struct LinkState {
    pub bpm: f64,
    pub peers: u32,
    pub active: bool,
    pub status: String,
    pub latency_ms: u32,
}

pub struct LinkManager {
    pub state: Arc<Mutex<LinkState>>,
}

impl LinkManager {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(LinkState {
                bpm: 120.0,
                peers: 0,
                active: false,
                status: "idle".to_string(),
                latency_ms: 0,
            })),
        }
    }
}

pub fn start_monitor(app: AppHandle) {
    let state = app.state::<LinkManager>().state.clone();
    
    thread::spawn(move || {
        // Link discovery port
        let socket = match UdpSocket::bind("0.0.0.0:20808") {
            Ok(s) => s,
            Err(e) => {
                log::error!("Failed to bind Link discovery socket: {}", e);
                return;
            }
        };
        
        socket.set_nonblocking(true).ok();
        let mut buf = [0u8; 1024];
        let mut last_packet_time = std::time::Instant::now();
        loop {
            let mut status_emitted = false;
            let mut found_packet = false;
            while let Ok((amt, _src)) = socket.recv_from(&mut buf) {
                if amt > 0 {
                    found_packet = true;
                    // In a real implementation we'd parse the Link packet here.
                    // For now, seeing traffic on this port is our discovery trigger.
                }
            }
            
            if found_packet {
                last_packet_time = std::time::Instant::now();
                let mut s = state.lock().unwrap();
                if !s.active || s.peers == 0 || s.status != "connected" {
                    s.active = true;
                    s.peers = 1; // Generic 'at least one peer'
                    s.status = "connected".to_string();
                    s.latency_ms = 10;
                    app.emit("link-status", s.clone()).ok();
                    #[allow(unused_assignments)]
                    {
                        status_emitted = true;
                    }
                }
            } else if last_packet_time.elapsed() > Duration::from_secs(5) {
                // Timeout: no Link packets for 5 seconds.
                let mut s = state.lock().unwrap();
                if s.active || s.status != "offline" {
                    s.active = false;
                    s.peers = 0;
                    s.status = "offline".to_string();
                    s.latency_ms = 0;
                    app.emit("link-status", s.clone()).ok();
                    #[allow(unused_assignments)]
                    {
                        status_emitted = true;
                    }
                }
            } else if !status_emitted {
                // We are waiting for first packets after startup.
                let mut s = state.lock().unwrap();
                if s.status != "waiting" {
                    s.status = "waiting".to_string();
                    app.emit("link-status", s.clone()).ok();
                    #[allow(unused_assignments)]
                    {
                        status_emitted = true;
                    }
                }
            }
            
            thread::sleep(Duration::from_millis(500));
        }
    });
}
