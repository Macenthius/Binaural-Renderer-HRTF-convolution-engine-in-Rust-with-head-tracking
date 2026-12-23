//! Makes tracker readings steady, and remembers which way is "forward".

use crate::math::Quat;

/// Cameras report 30 times a second, with some shaking. This glides between
/// the readings.
#[derive(Debug, Clone, Copy)]
pub struct HeadFilter {
    /// Seconds to cover about 63% of a movement. More is steadier but later.
    time_constant: f64,
    /// The newest reading, as the tracker gave it.
    reading: Quat,
    /// The reading that counts as facing forward.
    forward: Quat,
    smoothed: Quat,
}

impl HeadFilter {
    pub fn new(time_constant: f64) -> Self {
        Self {
            time_constant,
            reading: Quat::IDENTITY,
            forward: Quat::IDENTITY,
            smoothed: Quat::IDENTITY,
        }
    }

    /// Moves on by `elapsed` seconds. Without a new reading the head is
    /// assumed to stay where it was last seen.
    pub fn update(&mut self, reading: Option<Quat>, elapsed: f64) -> Quat {
        if let Some(reading) = reading {
            self.reading = reading;
        }
        let target = self.forward.inverse() * self.reading;
        let part = if self.time_constant > 0.0 {
            1.0 - (-elapsed.max(0.0) / self.time_constant).exp()
        } else {
            1.0
        };
        self.smoothed = self.smoothed.slerp(target, part);
        self.smoothed
    }

    /// Makes the direction the listener is facing now the new "forward".
    pub fn recentre(&mut self) {
        self.forward = self.reading;
    }
}
