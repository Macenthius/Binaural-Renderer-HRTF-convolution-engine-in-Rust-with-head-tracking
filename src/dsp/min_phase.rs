//! Splits a measured response into "when it arrives" and "how it sounds".

use realfft::num_complex::Complex64;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use std::sync::Arc;

/// A response as a pure delay followed by a minimum-phase filter.
#[derive(Debug, Clone)]
pub struct MinPhase {
    /// Arrival time in samples, with a fractional part.
    pub delay: f64,
    /// The filter whose energy arrives as early as possible while every
    /// frequency keeps its original strength.
    pub taps: Vec<f32>,
}

/// Only sound below this frequency (in hertz) decides the delay.
///
/// Hearing uses arrival times mostly in this range. It also avoids an error:
/// recording equipment can smear a click into several equal peaks, and a
/// full-range match then jumps from one to another between directions.
const TIMING_CUTOFF: f64 = 2000.0;

/// Does the splitting; reuse one for many responses.
pub struct MinimumPhase {
    size: usize,
    /// How much each frequency counts when finding the delay.
    timing_weights: Vec<f64>,
    forward: Arc<dyn RealToComplex<f64>>,
    backward: Arc<dyn ComplexToReal<f64>>,
}

impl MinimumPhase {
    /// Prepares for responses of up to `taps` samples.
    pub fn new(taps: usize, sample_rate: u32) -> Self {
        // Much longer than the response, so wrap-around in the cepstrum is
        // negligible.
        let size = (taps * 8).next_power_of_two().max(1024);
        let bin_width = f64::from(sample_rate) / size as f64;
        let timing_weights = (0..=size / 2)
            .map(|bin| 1.0 / (1.0 + (bin as f64 * bin_width / TIMING_CUTOFF).powi(8)))
            .collect();
        let mut planner = RealFftPlanner::new();
        Self {
            size,
            timing_weights,
            forward: planner.plan_fft_forward(size),
            backward: planner.plan_fft_inverse(size),
        }
    }

    pub fn split(&self, response: &[f32]) -> MinPhase {
        assert!(response.len() * 8 <= self.size, "the response is too long");
        let mut padded = vec![0.0; self.size];
        for (to, from) in padded.iter_mut().zip(response) {
            *to = f64::from(*from);
        }
        let spectrum = self.transform(padded);
        let loudest = spectrum.iter().map(|c| c.norm()).fold(0.0, f64::max);
        if loudest == 0.0 {
            return MinPhase {
                delay: 0.0,
                taps: vec![0.0; response.len()],
            };
        }

        // The logarithm of the magnitudes, back in time, is the "cepstrum".
        // The floor (-120 dB) keeps the logarithm finite.
        let floor = loudest * 1e-6;
        let logs = spectrum
            .iter()
            .map(|c| Complex64::new(c.norm().max(floor).ln(), 0.0))
            .collect();
        let mut cepstrum = self.inverse(logs);

        // Folding its second half onto the first gives minimum phase.
        let half = self.size / 2;
        for value in &mut cepstrum[1..half] {
            *value *= 2.0;
        }
        cepstrum[half + 1..].fill(0.0);
        let minimum: Vec<Complex64> = self.transform(cepstrum).iter().map(|c| c.exp()).collect();

        // The delay is where the original best lines up with the new filter.
        let product = spectrum
            .iter()
            .zip(&minimum)
            .zip(&self.timing_weights)
            .map(|((a, b), weight)| a * b.conj() * weight)
            .collect();
        let delay = peak_position(&self.inverse(product)[..response.len()]);

        let taps = self.inverse(minimum)[..response.len()]
            .iter()
            .map(|v| *v as f32)
            .collect();
        MinPhase { delay, taps }
    }

    fn transform(&self, mut time: Vec<f64>) -> Vec<Complex64> {
        let mut spectrum = self.forward.make_output_vec();
        self.forward
            .process(&mut time, &mut spectrum)
            .expect("buffer sizes are fixed");
        spectrum
    }

    fn inverse(&self, mut spectrum: Vec<Complex64>) -> Vec<f64> {
        spectrum[0].im = 0.0;
        spectrum[self.size / 2].im = 0.0;
        let mut time = self.backward.make_output_vec();
        self.backward
            .process(&mut spectrum, &mut time)
            .expect("buffer sizes are fixed");
        let scale = 1.0 / self.size as f64;
        time.iter_mut().for_each(|v| *v *= scale);
        time
    }
}

/// The place of the largest value, refined by fitting a parabola through it
/// and its two neighbours.
fn peak_position(values: &[f64]) -> f64 {
    let peak = (0..values.len())
        .max_by(|&a, &b| values[a].total_cmp(&values[b]))
        .unwrap_or(0);
    if peak == 0 || peak + 1 >= values.len() {
        return peak as f64;
    }
    let (before, at, after) = (values[peak - 1], values[peak], values[peak + 1]);
    let curve = before - 2.0 * at + after;
    if curve >= 0.0 {
        return peak as f64;
    }
    peak as f64 + 0.5 * (before - after) / curve
}
