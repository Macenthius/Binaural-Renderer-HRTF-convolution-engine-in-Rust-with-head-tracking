//! Signal processing building blocks. None of them knows about heads or ears.

mod convolver;
mod delay;
mod limiter;
mod min_phase;
mod ramp;
mod resample;

pub use convolver::{Convolver, FftPair, filter_spectra, partitions_for};
pub use delay::{DelayLine, READ_LATENCY};
pub use limiter::Limiter;
pub use min_phase::{MinPhase, MinimumPhase};
pub use ramp::{Ramp, crossfade};
pub use resample::Resampler;

/// Samples processed at once: 2.7 ms at 48 kHz.
pub const BLOCK: usize = 128;
/// Transform length. Overlap-save needs two blocks.
pub const FFT_SIZE: usize = 2 * BLOCK;
/// Complex values in the transform of a real signal of `FFT_SIZE` samples.
pub const BINS: usize = BLOCK + 1;
