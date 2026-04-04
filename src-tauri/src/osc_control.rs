use std::net::UdpSocket;

use rosc::{encoder, OscMessage, OscPacket, OscType};

fn send_packet(host: &str, port: u16, packet: OscPacket) -> Result<(), String> {
    let addr = format!("{}:{}", host, port);
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("OSC socket bind failed: {}", e))?;
    let buf = encoder::encode(&packet).map_err(|e| format!("OSC encode failed: {}", e))?;
    sock.send_to(&buf, &addr)
        .map_err(|e| format!("OSC send failed: {}", e))?;
    Ok(())
}

pub fn play(host: &str, port: u16) -> Result<(), String> {
    send_packet(
        host,
        port,
        OscPacket::Message(OscMessage {
            addr: "/live/play".to_string(),
            args: vec![],
        }),
    )
}

pub fn stop(host: &str, port: u16) -> Result<(), String> {
    send_packet(
        host,
        port,
        OscPacket::Message(OscMessage {
            addr: "/live/stop".to_string(),
            args: vec![],
        }),
    )
}

pub fn set_tempo(host: &str, port: u16, bpm: f64) -> Result<(), String> {
    send_packet(
        host,
        port,
        OscPacket::Message(OscMessage {
            addr: "/live/tempo".to_string(),
            args: vec![OscType::Float(bpm as f32)],
        }),
    )
}

pub fn toggle_click(host: &str, port: u16, enabled: bool) -> Result<(), String> {
    send_packet(
        host,
        port,
        OscPacket::Message(OscMessage {
            addr: "/live/click".to_string(),
            args: vec![OscType::Int(if enabled { 1 } else { 0 })],
        }),
    )
}
