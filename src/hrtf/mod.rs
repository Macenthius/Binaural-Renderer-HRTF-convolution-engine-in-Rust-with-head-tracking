//! Ear filters: loading them, and finding the right one for any direction.
//!
//! An HRIR (head-related impulse response) is the recording an ear makes of a
//! click from one direction. "HRTF" is the same thing seen as frequencies.

mod hull;
mod interp;
mod prepared;
mod sofa;
mod synthetic;

pub use hull::{HullError, Triangle, convex_hull};
pub use interp::{Blend, SphereMesh};
pub use prepared::{EarFilters, PreparedHrtf};
pub use sofa::{SofaError, load_sofa};
pub use synthetic::spherical_head;

use crate::dsp::Resampler;
use crate::math::Vec3;

/// The left ear's place in every pair.
pub const LEFT: usize = 0;
/// The right ear's place in every pair.
pub const RIGHT: usize = 1;

/// Measured responses for many directions, as loaded.
#[derive(Debug, Clone)]
pub struct HrirSet {
    pub sample_rate: u32,
    /// Unit vectors from the head towards each measured sound.
    pub directions: Vec<Vec3>,
    /// Samples per response.
    pub taps: usize,
    /// All samples: direction by direction, left ear then right ear.
    pub samples: Vec<f32>,
    /// Extra delays in samples, on top of those inside the responses.
    pub delays: Vec<[f64; 2]>,
}

impl HrirSet {
    /// One response.
    pub fn response(&self, direction: usize, ear: usize) -> &[f32] {
        &self.samples[(direction * 2 + ear) * self.taps..][..self.taps]
    }

    /// Converts every response to another sample rate.
    pub fn resampled(self, sample_rate: u32) -> Self {
        if sample_rate == self.sample_rate {
            return self;
        }
        let resampler = Resampler::new(self.sample_rate, sample_rate);
        let ratio = f64::from(sample_rate) / f64::from(self.sample_rate);
        let samples: Vec<f32> = self
            .samples
            .chunks_exact(self.taps)
            .flat_map(|response| resampler.process_filter(response))
            .collect();
        Self {
            sample_rate,
            taps: samples.len() / (2 * self.directions.len()),
            samples,
            delays: self.delays.iter().map(|d| d.map(|v| v * ratio)).collect(),
            directions: self.directions,
        }
    }
}
