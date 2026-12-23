//! Head movements that need no camera.

use super::HeadTracker;
use crate::math::Quat;
use std::f64::consts::TAU;

/// Turns the head left and right, over and over.
#[derive(Debug, Clone, Copy)]
pub struct SweepingHead {
    /// The largest angle to each side, in degrees.
    pub angle: f64,
    /// Seconds for one complete sweep.
    pub period: f64,
}

impl HeadTracker for SweepingHead {
    fn poll(&mut self, time: f64) -> Option<Quat> {
        let yaw = self.angle * (TAU * time / self.period).sin();
        Some(Quat::from_yaw_pitch_roll(yaw, 0.0, 0.0))
    }
}

/// A head that is turned by key presses.
#[derive(Debug, Clone, Copy, Default)]
pub struct ManualHead {
    yaw: f64,
    pitch: f64,
}

impl ManualHead {
    /// Turns by the given degrees: left and up are positive.
    pub fn turn(&mut self, yaw: f64, pitch: f64) {
        self.yaw = (self.yaw + yaw + 180.0).rem_euclid(360.0) - 180.0;
        self.pitch = (self.pitch + pitch).clamp(-90.0, 90.0);
    }
}

impl HeadTracker for ManualHead {
    fn poll(&mut self, _time: f64) -> Option<Quat> {
        Some(Quat::from_yaw_pitch_roll(self.yaw, self.pitch, 0.0))
    }
}
