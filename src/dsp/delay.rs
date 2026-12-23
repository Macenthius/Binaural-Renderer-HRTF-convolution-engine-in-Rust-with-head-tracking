//! A delay that need not be a whole number of samples and may change smoothly.

use super::BLOCK;
use std::f64::consts::PI;

/// Neighbouring samples combined to read between two samples.
const TAPS: usize = 16;
/// Precomputed positions between two samples.
const PHASES: usize = 256;
/// Constant extra delay: the reader needs samples on both sides.
pub const READ_LATENCY: usize = TAPS / 2;

/// Remembers recent input so it can be read back later.
pub struct DelayLine {
    memory: Vec<f32>,
    mask: usize,
    /// Total samples written; the place in memory is this modulo its length.
    written: usize,
    max_delay: f32,
    kernels: Vec<[f32; TAPS]>,
}

impl DelayLine {
    /// Allows delays from 0 to `max_delay` samples.
    pub fn new(max_delay: usize) -> Self {
        let length = (max_delay + BLOCK + 2 * TAPS).next_power_of_two();
        Self {
            memory: vec![0.0; length],
            mask: length - 1,
            written: 0,
            max_delay: max_delay as f32,
            kernels: (0..=PHASES)
                .map(|p| kernel(p as f64 / PHASES as f64))
                .collect(),
        }
    }

    pub fn write(&mut self, input: &[f32; BLOCK]) {
        for (i, sample) in input.iter().enumerate() {
            self.memory[(self.written + i) & self.mask] = *sample;
        }
        self.written = self.written.wrapping_add(BLOCK);
    }

    /// Reads the block written last, delayed by `from` samples at its start,
    /// moving evenly to `to` at its end. [`READ_LATENCY`] is always added.
    pub fn read(&self, from: f32, to: f32, output: &mut [f32; BLOCK]) {
        let from = from.clamp(0.0, self.max_delay);
        let to = to.clamp(0.0, self.max_delay);
        let step = (to - from) / BLOCK as f32;
        let block_start = self.written.wrapping_sub(BLOCK);
        for (i, out) in output.iter_mut().enumerate() {
            let delay = from + step * (i + 1) as f32;
            let whole = delay as usize;
            let position = (delay - whole as f32) * PHASES as f32;
            let phase = (position as usize).min(PHASES - 1);
            let blend = position - phase as f32;
            let (near, far) = (&self.kernels[phase], &self.kernels[phase + 1]);
            // Tap 0 is the newest sample used.
            let newest = block_start.wrapping_add(i).wrapping_sub(whole + 1);
            let mut sum = 0.0;
            for tap in 0..TAPS {
                let sample = self.memory[newest.wrapping_sub(tap) & self.mask];
                sum += sample * (near[tap] + blend * (far[tap] - near[tap]));
            }
            *out = sum;
        }
    }
}

/// Weights that read `fraction` of a sample further back in time: a sinc
/// curve, faded out by a Blackman window.
fn kernel(fraction: f64) -> [f32; TAPS] {
    let centre = (READ_LATENCY - 1) as f64 + fraction;
    let mut weights = [0.0f64; TAPS];
    for (tap, weight) in weights.iter_mut().enumerate() {
        let x = tap as f64 - centre;
        let sinc = if x.abs() < 1e-9 {
            1.0
        } else {
            (PI * x).sin() / (PI * x)
        };
        let u = x / READ_LATENCY as f64;
        let window = if u.abs() >= 1.0 {
            0.0
        } else {
            0.42 + 0.5 * (PI * u).cos() + 0.08 * (2.0 * PI * u).cos()
        };
        *weight = sinc * window;
    }
    let sum: f64 = weights.iter().sum();
    weights.map(|w| (w / sum) as f32)
}
