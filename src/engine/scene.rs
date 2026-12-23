//! What the listener should hear right now.

use crate::math::{Quat, Vec3};

/// The most sounds that can play at once.
pub const MAX_SOURCES: usize = 16;

/// One sound's place in the room.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SourceState {
    /// In metres from the listener, along the room's axes.
    pub position: Vec3,
    /// Volume at 1 metre; 1 leaves the recording unchanged.
    pub gain: f32,
    /// An inactive sound fades out and pauses.
    pub active: bool,
}

impl Default for SourceState {
    fn default() -> Self {
        Self {
            position: Vec3::FRONT,
            gain: 1.0,
            active: false,
        }
    }
}

/// The whole situation at one moment.
///
/// It has a fixed size and owns no memory elsewhere, so it can be copied to
/// the audio thread without allocating.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scene {
    /// Which way the listener faces in the room.
    pub head: Quat,
    /// Overall volume.
    pub gain: f32,
    pub sources: [SourceState; MAX_SOURCES],
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            head: Quat::IDENTITY,
            gain: 1.0,
            sources: [SourceState::default(); MAX_SOURCES],
        }
    }
}

impl Scene {
    /// The same scene with all sounds moved around the listener, to the left
    /// for positive angles.
    pub fn orbited(mut self, degrees: f64) -> Self {
        let turn = Quat::from_yaw_pitch_roll(degrees, 0.0, 0.0);
        for source in &mut self.sources {
            source.position = turn.rotate(source.position);
        }
        self
    }
}
