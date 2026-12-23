//! Finds out which way the listener is facing.

mod opentrack;
mod scripted;
mod smoothing;

pub use opentrack::{OpenTrackReceiver, PACKET_SIZE, parse_packet};
pub use scripted::{ManualHead, SweepingHead};
pub use smoothing::HeadFilter;

use crate::math::Quat;

/// Anything that can report a head orientation.
pub trait HeadTracker {
    /// Returns the newest orientation, or `None` if there is nothing new.
    /// Must not wait. `time` is in seconds since the start.
    fn poll(&mut self, time: f64) -> Option<Quat>;
}
