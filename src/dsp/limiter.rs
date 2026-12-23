//! Keeps the output below a ceiling, to protect the listener's ears.

/// Turns both channels down together when a peak would exceed the ceiling,
/// then recovers gradually.
pub struct Limiter {
    ceiling: f32,
    gain: f32,
    recovery: f32,
}

impl Limiter {
    /// `ceiling` is the largest allowed sample; full scale is 1.
    pub fn new(ceiling: f32, sample_rate: f64) -> Self {
        const RECOVERY_SECONDS: f64 = 0.1;
        Self {
            ceiling,
            gain: 1.0,
            recovery: (1.0 - (-1.0 / (RECOVERY_SECONDS * sample_rate)).exp()) as f32,
        }
    }

    /// Returns true if anything had to be turned down.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) -> bool {
        let mut limited = false;
        for (l, r) in left.iter_mut().zip(right) {
            // A broken number must never reach the headphones.
            if !l.is_finite() || !r.is_finite() {
                (*l, *r) = (0.0, 0.0);
                limited = true;
                continue;
            }
            self.gain += (1.0 - self.gain) * self.recovery;
            let peak = l.abs().max(r.abs());
            if peak * self.gain > self.ceiling {
                self.gain = self.ceiling / peak;
                limited = true;
            }
            *l = (*l * self.gain).clamp(-self.ceiling, self.ceiling);
            *r = (*r * self.gain).clamp(-self.ceiling, self.ceiling);
        }
        limited
    }
}
