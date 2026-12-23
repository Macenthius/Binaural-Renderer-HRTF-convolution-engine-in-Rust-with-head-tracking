//! Sample-rate conversion, used only while loading.

use std::f64::consts::PI;

/// Zero crossings of the sinc curve on each side of the centre.
const CROSSINGS: f64 = 24.0;

/// Converts between two whole-number sample rates without shifting in time.
pub struct Resampler {
    up: usize,
    down: usize,
    reach: isize,
    /// One set of weights per possible position between two input samples.
    kernels: Vec<Vec<f32>>,
}

impl Resampler {
    pub fn new(from: u32, to: u32) -> Self {
        assert!(from > 0 && to > 0, "sample rates must be positive");
        let divisor = greatest_common_divisor(from, to);
        let up = (to / divisor) as usize;
        let down = (from / divisor) as usize;
        // When lowering the rate, remove what the new rate cannot represent.
        let cutoff = (up as f64 / down as f64).min(1.0) * 0.97;
        let reach = (CROSSINGS / cutoff).ceil();
        let kernels = (0..up)
            .map(|phase| {
                let fraction = phase as f64 / up as f64;
                let raw: Vec<f64> = (-(reach as isize)..=reach as isize)
                    .map(|k| windowed_sinc(k as f64 - fraction, cutoff, reach + 1.0))
                    .collect();
                let sum: f64 = raw.iter().sum();
                raw.iter().map(|w| (w / sum) as f32).collect()
            })
            .collect();
        Self {
            up,
            down,
            reach: reach as isize,
            kernels,
        }
    }

    /// Converts a recording. Its level stays the same.
    pub fn process(&self, input: &[f32]) -> Vec<f32> {
        if self.up == self.down {
            return input.to_vec();
        }
        let length = (input.len() * self.up).div_ceil(self.down);
        (0..length)
            .map(|n| {
                let position = n * self.down;
                let base = (position / self.up) as isize;
                let kernel = &self.kernels[position % self.up];
                kernel
                    .iter()
                    .enumerate()
                    .filter_map(|(k, weight)| {
                        let index = base + k as isize - self.reach;
                        let sample = input.get(usize::try_from(index).ok()?)?;
                        Some(sample * weight)
                    })
                    .sum()
            })
            .collect()
    }

    /// Converts a filter. With more taps per second each must be smaller, or
    /// the filter would become louder.
    pub fn process_filter(&self, taps: &[f32]) -> Vec<f32> {
        let scale = self.down as f32 / self.up as f32;
        let mut output = self.process(taps);
        output.iter_mut().for_each(|v| *v *= scale);
        output
    }
}

fn windowed_sinc(x: f64, cutoff: f64, width: f64) -> f64 {
    let u = x / width;
    if u.abs() >= 1.0 {
        return 0.0;
    }
    let window = 0.42 + 0.5 * (PI * u).cos() + 0.08 * (2.0 * PI * u).cos();
    let angle = PI * x * cutoff;
    let sinc = if angle.abs() < 1e-9 {
        1.0
    } else {
        angle.sin() / angle
    };
    sinc * window
}

fn greatest_common_divisor(a: u32, b: u32) -> u32 {
    if b == 0 {
        a
    } else {
        greatest_common_divisor(b, a % b)
    }
}
