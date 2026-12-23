//! Receives head orientations from the OpenTrack program.
//!
//! OpenTrack's "UDP over network" output sends 48 bytes at a time: six
//! 64-bit little-endian numbers in the order x, y, z, yaw, pitch, roll.

use super::HeadTracker;
use crate::math::Quat;
use std::io::ErrorKind;
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};

pub const PACKET_SIZE: usize = 48;

/// Reads yaw, pitch and roll in degrees. Returns `None` for a packet of the
/// wrong size or with impossible numbers. The position is ignored.
pub fn parse_packet(packet: &[u8]) -> Option<[f64; 3]> {
    if packet.len() != PACKET_SIZE {
        return None;
    }
    let mut values = [0.0; 6];
    for (value, bytes) in values.iter_mut().zip(packet.chunks_exact(8)) {
        *value = f64::from_le_bytes(bytes.try_into().ok()?);
    }
    let [_, _, _, angles @ ..] = values;
    let sensible = angles.iter().all(|a| a.is_finite() && a.abs() <= 360.0);
    sensible.then_some(angles)
}

/// Listens for packets without ever waiting for one.
pub struct OpenTrackReceiver {
    socket: UdpSocket,
    /// -1 for each of yaw, pitch and roll that arrives reversed, else 1.
    signs: [f64; 3],
    accepted: u64,
    rejected: u64,
}

impl OpenTrackReceiver {
    /// Listens on `address`. Use a `127.0.0.1` address unless OpenTrack runs
    /// on another machine: anyone who can reach the port can move the head.
    pub fn bind(address: impl ToSocketAddrs, invert: [bool; 3]) -> std::io::Result<Self> {
        let socket = UdpSocket::bind(address)?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            signs: invert.map(|i| if i { -1.0 } else { 1.0 }),
            accepted: 0,
            rejected: 0,
        })
    }

    pub fn address(&self) -> std::io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// How many packets were used so far, and how many were unusable.
    pub fn packet_counts(&self) -> (u64, u64) {
        (self.accepted, self.rejected)
    }
}

impl HeadTracker for OpenTrackReceiver {
    fn poll(&mut self, _time: f64) -> Option<Quat> {
        // Stops a flood of packets from holding up the caller.
        const MOST_PER_POLL: usize = 256;
        let mut newest = None;
        // Larger than a valid packet, so that oversized ones are noticed.
        let mut buffer = [0; 256];
        for _ in 0..MOST_PER_POLL {
            match self.socket.recv(&mut buffer) {
                Ok(size) => match parse_packet(&buffer[..size]) {
                    Some(angles) => {
                        newest = Some(angles);
                        self.accepted += 1;
                    }
                    None => self.rejected += 1,
                },
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                // Windows reports a packet larger than the buffer this way.
                Err(_) => self.rejected += 1,
            }
        }
        let [yaw, pitch, roll] = newest?;
        let [a, b, c] = self.signs;
        Some(Quat::from_yaw_pitch_roll(yaw * a, pitch * b, roll * c))
    }
}
