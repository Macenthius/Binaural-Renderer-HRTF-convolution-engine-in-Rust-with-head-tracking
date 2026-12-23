//! Loads, saves and invents recordings.

use crate::dsp::Resampler;
use std::f64::consts::TAU;
use std::fmt;
use std::path::Path;
use std::sync::Arc;

/// Why a sound file could not be used.
#[derive(Debug)]
pub enum ClipError {
    Wav(hound::Error),
    /// The file has no usable sound in it.
    Unusable(&'static str),
}

impl fmt::Display for ClipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wav(e) => write!(f, "{e}"),
            Self::Unusable(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for ClipError {}

impl From<hound::Error> for ClipError {
    fn from(e: hound::Error) -> Self {
        Self::Wav(e)
    }
}

/// Loads a WAV file as one channel at `sample_rate`. Several channels are
/// averaged, because a sound at one point in space has only one signal.
pub fn load_wav(path: &Path, sample_rate: u32) -> Result<Arc<[f32]>, ClipError> {
    let reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    if spec.channels == 0 || spec.sample_rate == 0 {
        return Err(ClipError::Unusable("the file has no channels or no rate"));
    }
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader.into_samples().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            let full_scale = (1u64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .into_samples::<i32>()
                .map(|s| s.map(|v| v as f32 / full_scale))
                .collect::<Result<_, _>>()?
        }
    };
    if samples.iter().any(|s| !s.is_finite()) {
        return Err(ClipError::Unusable("the file contains invalid samples"));
    }
    let channels = usize::from(spec.channels);
    let mono: Vec<f32> = samples
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect();
    if mono.is_empty() {
        return Err(ClipError::Unusable("the file is empty"));
    }
    Ok(Resampler::new(spec.sample_rate, sample_rate)
        .process(&mono)
        .into())
}

/// Saves two channels as a 24-bit WAV file.
pub fn write_wav(
    path: &Path,
    sample_rate: u32,
    left: &[f32],
    right: &[f32],
) -> Result<(), ClipError> {
    const FULL_SCALE: f32 = 8_388_607.0;
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec)?;
    for (l, r) in left.iter().zip(right) {
        for sample in [l, r] {
            writer.write_sample((sample.clamp(-1.0, 1.0) * FULL_SCALE).round() as i32)?;
        }
    }
    Ok(writer.finalize()?)
}

/// Three sounds that are easy to locate and to tell apart: noise bursts, a
/// plucked melody and a slow drum. All of them repeat without a click.
pub fn demo_clips(sample_rate: u32) -> [Arc<[f32]>; 3] {
    let rate = f64::from(sample_rate);
    [bursts(rate), melody(rate), drum(rate)]
}

/// Noise holds all frequencies, which gives the ears the most to work with.
fn bursts(rate: f64) -> Arc<[f32]> {
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    (0..rate as usize)
        .map(|n| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let noise = (state >> 40) as f64 / (1u64 << 23) as f64 - 1.0;
            let time = (n as f64 / rate) % 0.25;
            (0.35 * noise * pluck(time, 0.03)) as f32
        })
        .collect()
}

fn melody(rate: f64) -> Arc<[f32]> {
    const NOTES: [f64; 8] = [
        523.25, 659.25, 783.99, 1046.5, 880.0, 783.99, 659.25, 587.33,
    ];
    const NOTE_SECONDS: f64 = 0.4;
    let length = (NOTE_SECONDS * NOTES.len() as f64 * rate) as usize;
    (0..length)
        .map(|n| {
            let time = n as f64 / rate;
            let note = NOTES[(time / NOTE_SECONDS) as usize % NOTES.len()];
            let time = time % NOTE_SECONDS;
            let tone: f64 = (1..=6)
                .map(|k| (TAU * note * f64::from(k) * time).sin() / f64::from(k * k))
                .sum();
            (0.3 * tone * pluck(time, 0.07)) as f32
        })
        .collect()
}

fn drum(rate: f64) -> Arc<[f32]> {
    (0..(1.2 * rate) as usize)
        .map(|n| {
            let time = n as f64 / rate;
            // The pitch drops quickly from 180 to 60 hertz.
            let cycles = 60.0 * time + 120.0 * 0.04 * (1.0 - (-time / 0.04).exp());
            let click = (TAU * 2500.0 * time).sin() * pluck(time, 0.004);
            (0.6 * (TAU * cycles).sin() * pluck(time, 0.12) + 0.2 * click) as f32
        })
        .collect()
}

/// A loudness curve: up within 2 ms, then fading.
fn pluck(time: f64, fade: f64) -> f64 {
    (time / 0.002).min(1.0) * (-time / fade).exp()
}
