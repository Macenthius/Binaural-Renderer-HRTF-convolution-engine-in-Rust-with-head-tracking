//! One sound on its way to both ears.

use super::SourceState;
use crate::dsp::{BLOCK, Convolver, DelayLine, FftPair, Ramp, crossfade};
use crate::hrtf::{EarFilters, PreparedHrtf};
use crate::math::{Quat, Vec3};
use std::sync::Arc;

/// Sounds nearer than this, in metres, get no louder.
pub const CLOSEST: f64 = 0.25;

/// Twice as far away is half as strong. At 1 metre the gain is 1.
pub fn distance_gain(distance: f64) -> f32 {
    (1.0 / distance.max(CLOSEST)) as f32
}

/// Plays one recording in a loop from a position in space.
pub(super) struct Voice {
    clip: Arc<[f32]>,
    next_sample: usize,
    gain: Ramp,
    delay_line: DelayLine,
    convolvers: [Convolver; 2],
    /// The filters in use, and room to prepare the next ones.
    current: EarFilters,
    upcoming: EarFilters,
    /// The direction `current` was made for; `None` before the first block.
    direction: Option<Vec3>,
    /// Where the mesh search starts.
    hint: u32,
    /// Blocks since the sound went silent.
    silent_blocks: usize,
}

impl Voice {
    pub fn new(hrtf: &PreparedHrtf, clip: Arc<[f32]>) -> Self {
        Self {
            clip,
            next_sample: 0,
            // Starting from zero makes the sound fade in.
            gain: Ramp::new(0.0),
            delay_line: DelayLine::new(hrtf.max_delay().ceil() as usize + 1),
            convolvers: [(); 2].map(|()| Convolver::new(hrtf.partitions())),
            current: hrtf.empty_filters(),
            upcoming: hrtf.empty_filters(),
            direction: None,
            hint: 0,
            silent_blocks: usize::MAX,
        }
    }

    /// Adds one block of this sound to `ears`.
    pub fn process(
        &mut self,
        hrtf: &PreparedHrtf,
        fft: &mut FftPair,
        state: &SourceState,
        head: Quat,
        ears: &mut [[f32; BLOCK]; 2],
    ) {
        if state.active {
            self.silent_blocks = 0;
        } else {
            // Continue until the last echo has left the delay and filters.
            let tail = hrtf.partitions() + hrtf.max_delay() as usize / BLOCK + 3;
            if self.silent_blocks > tail {
                return;
            }
            self.silent_blocks += 1;
        }

        let mut input = [0.0; BLOCK];
        if state.active || self.silent_blocks == 1 {
            self.read_clip(&mut input);
        }
        let target = if state.active {
            state.gain * distance_gain(state.position.length())
        } else {
            0.0
        };
        self.gain.apply(target, &mut input);
        self.delay_line.write(&input);

        // Undo the head's rotation: turning left moves sounds to the right.
        let direction = head
            .inverse()
            .rotate(state.position)
            .normalized()
            .or(self.direction)
            .unwrap_or(Vec3::FRONT);
        let moved = self
            .direction
            .is_none_or(|old| (old - direction).length() > 1e-6);
        let first = self.direction.is_none();
        if moved {
            hrtf.filters_for(direction, &mut self.hint, &mut self.upcoming);
            self.direction = Some(direction);
            if first {
                std::mem::swap(&mut self.current, &mut self.upcoming);
            }
        }
        let fading = moved && !first;

        for (ear, output) in ears.iter_mut().enumerate() {
            let from = self.current.delays[ear];
            let to = if fading {
                self.upcoming.delays[ear]
            } else {
                from
            };
            let mut delayed = [0.0; BLOCK];
            self.delay_line.read(from, to, &mut delayed);
            let convolver = &mut self.convolvers[ear];
            convolver.push(fft, &delayed);

            let mut filtered = [0.0; BLOCK];
            convolver.apply(fft, &self.current.spectra[ear], &mut filtered);
            if fading {
                let mut new = [0.0; BLOCK];
                convolver.apply(fft, &self.upcoming.spectra[ear], &mut new);
                crossfade(&filtered, &new, output);
            } else {
                for (out, sample) in output.iter_mut().zip(filtered) {
                    *out += sample;
                }
            }
        }
        if fading {
            std::mem::swap(&mut self.current, &mut self.upcoming);
        }
    }

    fn read_clip(&mut self, output: &mut [f32; BLOCK]) {
        if self.clip.is_empty() {
            return;
        }
        for sample in output {
            *sample = self.clip[self.next_sample];
            self.next_sample = (self.next_sample + 1) % self.clip.len();
        }
    }
}
