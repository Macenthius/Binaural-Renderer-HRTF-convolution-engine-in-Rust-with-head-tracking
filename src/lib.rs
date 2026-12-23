//! A binaural renderer: it places sounds around a listener on headphones and
//! keeps them in place while the head turns.
//!
//! The path of the sound: a recording enters a [`dsp::DelayLine`], is
//! filtered once per ear by a [`dsp::Convolver`], and is mixed with the
//! others by the [`engine::Renderer`]. The filters come from
//! [`hrtf::PreparedHrtf`]; the head's direction from a
//! [`tracking::HeadTracker`].

pub mod audio;
pub mod cli;
pub mod dsp;
pub mod engine;
pub mod hrtf;
pub mod math;
pub mod tracking;
