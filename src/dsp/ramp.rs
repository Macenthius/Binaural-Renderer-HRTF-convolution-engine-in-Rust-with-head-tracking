//! Gradual changes. A sudden jump in a signal is heard as a click.

use super::BLOCK;

/// A value, such as a volume, that moves evenly to its target over one block.
#[derive(Debug, Clone, Copy)]
pub struct Ramp {
    current: f32,
}

impl Ramp {
    pub fn new(value: f32) -> Self {
        Self { current: value }
    }

    /// Multiplies `block` by a gain that ends exactly at `target`.
    pub fn apply(&mut self, target: f32, block: &mut [f32; BLOCK]) {
        let step = (target - self.current) / BLOCK as f32;
        for (i, sample) in block.iter_mut().enumerate() {
            *sample *= self.current + step * (i + 1) as f32;
        }
        self.current = target;
    }
}

/// Fades from `old` to `new` over one block, adding the result to `output`.
pub fn crossfade(old: &[f32; BLOCK], new: &[f32; BLOCK], output: &mut [f32; BLOCK]) {
    for (i, out) in output.iter_mut().enumerate() {
        let t = (i + 1) as f32 / BLOCK as f32;
        *out += old[i] + t * (new[i] - old[i]);
    }
}
