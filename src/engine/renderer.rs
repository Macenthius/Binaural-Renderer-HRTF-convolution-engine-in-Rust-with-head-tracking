//! Mixes all sounds into the two ear signals.

use super::source::Voice;
use super::{MAX_SOURCES, Scene};
use crate::dsp::{BLOCK, FftPair, Limiter, Ramp};
use crate::hrtf::{LEFT, PreparedHrtf, RIGHT};
use std::sync::Arc;

/// The loudest sample the renderer lets through; full scale is 1.
const CEILING: f32 = 0.95;

/// The complete engine. Live playback and file rendering both use it.
///
/// Creating one allocates memory; [`Renderer::process`] never does.
pub struct Renderer {
    hrtf: Arc<PreparedHrtf>,
    fft: FftPair,
    voices: Vec<Voice>,
    gain: Ramp,
    limiter: Limiter,
}

impl Renderer {
    /// `clips[i]` is played by `scene.sources[i]`. The recordings must
    /// already be at the sample rate of `hrtf`.
    ///
    /// # Panics
    /// If there are more than [`MAX_SOURCES`] recordings.
    pub fn new(hrtf: Arc<PreparedHrtf>, clips: Vec<Arc<[f32]>>) -> Self {
        assert!(clips.len() <= MAX_SOURCES, "too many sounds");
        Self {
            fft: FftPair::new(),
            voices: clips.into_iter().map(|c| Voice::new(&hrtf, c)).collect(),
            gain: Ramp::new(0.0),
            limiter: Limiter::new(CEILING, f64::from(hrtf.sample_rate())),
            hrtf,
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.hrtf.sample_rate()
    }

    /// Produces the next block: left ear, right ear. Returns true if the
    /// limiter had to turn it down.
    pub fn process(&mut self, scene: &Scene, ears: &mut [[f32; BLOCK]; 2]) -> bool {
        *ears = [[0.0; BLOCK]; 2];
        for (voice, state) in self.voices.iter_mut().zip(&scene.sources) {
            voice.process(&self.hrtf, &mut self.fft, state, scene.head, ears);
        }
        // Both ears need the same ramp, so the right one uses a copy.
        let mut same_gain = self.gain;
        self.gain.apply(scene.gain, &mut ears[LEFT]);
        same_gain.apply(scene.gain, &mut ears[RIGHT]);
        let [left, right] = ears;
        self.limiter.process(left, right)
    }
}
