//! Ear filters in the form the audio thread needs.

use super::{Blend, HrirSet, HullError, SphereMesh};
use crate::dsp::{BINS, FftPair, MinPhase, MinimumPhase, filter_spectra, partitions_for};
use crate::math::Vec3;
use realfft::num_complex::Complex32;
use std::thread;

/// Everything calculated in advance, so playing needs only a weighted sum.
pub struct PreparedHrtf {
    sample_rate: u32,
    partitions: usize,
    mesh: SphereMesh,
    /// Filter spectra: direction by direction, left then right.
    spectra: Vec<Complex32>,
    delays: Vec<[f32; 2]>,
    max_delay: f32,
}

/// The filters and delays for one exact direction.
#[derive(Clone)]
pub struct EarFilters {
    /// Left ear, then right ear.
    pub spectra: [Vec<Complex32>; 2],
    /// In samples.
    pub delays: [f32; 2],
}

impl PreparedHrtf {
    /// Converts `set` to `sample_rate` and prepares it. Takes a moment for
    /// large sets, so it uses all processor cores.
    pub fn new(set: HrirSet, sample_rate: u32) -> Result<Self, HullError> {
        let mesh = SphereMesh::new(set.directions.clone())?;
        let set = set.resampled(sample_rate);
        let splits = split_all(&set);

        let mut delays: Vec<[f32; 2]> = splits
            .chunks_exact(2)
            .zip(&set.delays)
            .map(|(pair, extra)| {
                [
                    (pair[0].delay + extra[0]) as f32,
                    (pair[1].delay + extra[1]) as f32,
                ]
            })
            .collect();
        // Time that every response shares only adds lag, so remove it.
        let shared = delays.iter().flatten().copied().fold(f32::MAX, f32::min);
        delays.iter_mut().flatten().for_each(|d| *d -= shared);
        let max_delay = delays.iter().flatten().copied().fold(0.0, f32::max);

        let partitions = partitions_for(set.taps);
        let size = partitions * BINS;
        let mut spectra = vec![Complex32::default(); splits.len() * size];
        let mut fft = FftPair::new();
        for (split, output) in splits.iter().zip(spectra.chunks_exact_mut(size)) {
            filter_spectra(&mut fft, &split.taps, output);
        }
        Ok(Self {
            sample_rate,
            partitions,
            mesh,
            spectra,
            delays,
            max_delay,
        })
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn partitions(&self) -> usize {
        self.partitions
    }

    /// The longest delay of any ear, in samples.
    pub fn max_delay(&self) -> f32 {
        self.max_delay
    }

    /// The left and right delay of one measurement, in samples.
    pub fn delays(&self, measurement: usize) -> [f32; 2] {
        self.delays[measurement]
    }

    pub fn mesh(&self) -> &SphereMesh {
        &self.mesh
    }

    /// Makes room for one result of [`PreparedHrtf::filters_for`].
    pub fn empty_filters(&self) -> EarFilters {
        let spectrum = vec![Complex32::default(); self.partitions * BINS];
        EarFilters {
            spectra: [spectrum.clone(), spectrum],
            delays: [0.0; 2],
        }
    }

    /// Mixes the filters for `direction`, relative to the head, into
    /// `output`. Allocates nothing.
    pub fn filters_for(&self, direction: Vec3, hint: &mut u32, output: &mut EarFilters) {
        let blend = self.mesh.locate(direction, hint);
        self.mix(&blend, output);
    }

    fn mix(&self, blend: &Blend, output: &mut EarFilters) {
        let size = self.partitions * BINS;
        for ear in 0..2 {
            let [a, b, c] = blend
                .corners
                .map(|corner| &self.spectra[(corner as usize * 2 + ear) * size..][..size]);
            let [wa, wb, wc] = blend.weights;
            for (i, out) in output.spectra[ear].iter_mut().enumerate() {
                *out = a[i] * wa + b[i] * wb + c[i] * wc;
            }
            output.delays[ear] = blend
                .corners
                .iter()
                .zip(blend.weights)
                .map(|(corner, weight)| self.delays[*corner as usize][ear] * weight)
                .sum();
        }
    }
}

/// Splits every response into delay and filter, sharing the work out.
fn split_all(set: &HrirSet) -> Vec<MinPhase> {
    let splitter = MinimumPhase::new(set.taps, set.sample_rate);
    let responses: Vec<&[f32]> = set.samples.chunks_exact(set.taps).collect();
    let workers = thread::available_parallelism().map_or(1, |n| n.get());
    let share = responses.len().div_ceil(workers).max(1);
    thread::scope(|scope| {
        let handles: Vec<_> = responses
            .chunks(share)
            .map(|part| {
                let splitter = &splitter;
                scope.spawn(move || part.iter().map(|r| splitter.split(r)).collect::<Vec<_>>())
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("splitting does not panic"))
            .collect()
    })
}
