//! Recordings, sound files and the headphones.

mod clip;
mod output;

pub use clip::{ClipError, demo_clips, load_wav, write_wav};
pub use output::{BlockPlayer, OutputDevice, PlaybackStats};
