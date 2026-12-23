//! Pretends to be OpenTrack, for trying head tracking without a camera.
//!
//! Start `binaural live --tracker opentrack`, then in a second terminal run
//! `cargo run --example fake_opentrack [port] [seconds]`.

use std::f64::consts::TAU;
use std::net::UdpSocket;
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let port: u16 = arguments.next().map_or(Ok(4242), |p| p.parse())?;
    let seconds: f64 = arguments.next().map_or(Ok(30.0), |s| s.parse())?;

    let socket = UdpSocket::bind("127.0.0.1:0")?;
    println!("Sending head movements to port {port} for {seconds} s");
    let start = Instant::now();
    while start.elapsed().as_secs_f64() < seconds {
        let time = start.elapsed().as_secs_f64();
        let yaw = 45.0 * (TAU * time / 5.0).sin();
        let pitch = 10.0 * (TAU * time / 7.0).sin();
        // x, y, z, yaw, pitch, roll
        let packet: Vec<u8> = [0.0, 0.0, 0.0, yaw, pitch, 0.0]
            .iter()
            .flat_map(|v: &f64| v.to_le_bytes())
            .collect();
        // Nobody listening yet is not a reason to stop.
        let _ = socket.send_to(&packet, ("127.0.0.1", port));
        // As often as a webcam.
        std::thread::sleep(Duration::from_millis(33));
    }
    Ok(())
}
