//! Fast filtering by uniformly partitioned overlap-save convolution.

use super::{BINS, BLOCK, FFT_SIZE};
use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use std::sync::Arc;

/// The forward and backward transforms with their working memory, so that
/// using them allocates nothing.
pub struct FftPair {
    forward: Arc<dyn RealToComplex<f32>>,
    backward: Arc<dyn ComplexToReal<f32>>,
    scratch: Vec<Complex32>,
    time: Vec<f32>,
    spectrum: Vec<Complex32>,
}

impl Default for FftPair {
    fn default() -> Self {
        Self::new()
    }
}

impl FftPair {
    pub fn new() -> Self {
        let mut planner = RealFftPlanner::new();
        let forward = planner.plan_fft_forward(FFT_SIZE);
        let backward = planner.plan_fft_inverse(FFT_SIZE);
        let scratch = forward.get_scratch_len().max(backward.get_scratch_len());
        Self {
            scratch: vec![Complex32::default(); scratch],
            time: vec![0.0; FFT_SIZE],
            spectrum: vec![Complex32::default(); BINS],
            forward,
            backward,
        }
    }

    fn forward(&mut self, output: &mut [Complex32]) {
        self.forward
            .process_with_scratch(&mut self.time, output, &mut self.scratch)
            .expect("buffer sizes are fixed");
    }
}

/// How many blocks a filter of `taps` samples is cut into.
pub fn partitions_for(taps: usize) -> usize {
    taps.div_ceil(BLOCK).max(1)
}

/// Cuts a filter into blocks and transforms each one.
///
/// `output` holds `BINS` values per partition; unused partitions become zero.
pub fn filter_spectra(fft: &mut FftPair, taps: &[f32], output: &mut [Complex32]) {
    assert_eq!(output.len() % BINS, 0, "output must hold whole partitions");
    assert!(
        partitions_for(taps.len()) * BINS <= output.len(),
        "the filter does not fit"
    );
    output.fill(Complex32::default());
    // The transforms do not scale their results, so do it once, here.
    let scale = 1.0 / FFT_SIZE as f32;
    for (part, spectrum) in taps.chunks(BLOCK).zip(output.chunks_exact_mut(BINS)) {
        fft.time.fill(0.0);
        for (to, from) in fft.time.iter_mut().zip(part) {
            *to = from * scale;
        }
        fft.forward(spectrum);
    }
}

/// The recent input of one filter, kept as spectra.
///
/// The filter itself is passed to [`Convolver::apply`], so one input can be
/// run through an old and a new filter during a crossfade.
pub struct Convolver {
    partitions: usize,
    /// Spectra of the latest inputs, a ring of `partitions` entries.
    history: Vec<Complex32>,
    newest: usize,
    previous: [f32; BLOCK],
}

impl Convolver {
    pub fn new(partitions: usize) -> Self {
        assert!(partitions > 0, "a filter has at least one partition");
        Self {
            partitions,
            history: vec![Complex32::default(); partitions * BINS],
            newest: 0,
            previous: [0.0; BLOCK],
        }
    }

    /// Takes in the next block of input.
    pub fn push(&mut self, fft: &mut FftPair, input: &[f32; BLOCK]) {
        self.newest = (self.newest + 1) % self.partitions;
        fft.time[..BLOCK].copy_from_slice(&self.previous);
        fft.time[BLOCK..].copy_from_slice(input);
        self.previous = *input;
        let start = self.newest * BINS;
        fft.forward(&mut self.history[start..start + BINS]);
    }

    /// Writes the filtered version of the block pushed last.
    pub fn apply(&self, fft: &mut FftPair, filter: &[Complex32], output: &mut [f32; BLOCK]) {
        assert_eq!(filter.len(), self.history.len(), "filter length differs");
        fft.spectrum.fill(Complex32::default());
        for (age, part) in filter.chunks_exact(BINS).enumerate() {
            let slot = (self.newest + self.partitions - age) % self.partitions;
            let input = &self.history[slot * BINS..][..BINS];
            for ((sum, x), h) in fft.spectrum.iter_mut().zip(input).zip(part) {
                *sum += x * h;
            }
        }
        // These two are real by definition; rounding may leave a trace.
        fft.spectrum[0].im = 0.0;
        fft.spectrum[BINS - 1].im = 0.0;
        fft.backward
            .process_with_scratch(&mut fft.spectrum, &mut fft.time, &mut fft.scratch)
            .expect("buffer sizes are fixed");
        // The first half is spoilt by wrap-around; the second half is exact.
        output.copy_from_slice(&fft.time[BLOCK..]);
    }
}
