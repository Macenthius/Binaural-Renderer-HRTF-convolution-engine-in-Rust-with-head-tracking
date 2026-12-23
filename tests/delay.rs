//! The delay line, ramps, limiter and resampler.

mod common;

use binaural_renderer::dsp::{BLOCK, DelayLine, Limiter, READ_LATENCY, Ramp, Resampler, crossfade};
use common::{assert_close, blocks};
use std::f64::consts::TAU;

const BLOCKS: usize = 12;

fn sine(frequency: f64, shift: f64) -> Vec<f64> {
    (0..BLOCKS * BLOCK)
        .map(|n| (TAU * frequency * (n as f64 - shift)).sin())
        .collect()
}

fn to_f32(signal: &[f64]) -> Vec<f32> {
    signal.iter().map(|v| *v as f32).collect()
}

/// Skips the start, where the delay still reaches back to silence.
const SETTLED: usize = 2 * BLOCK;

#[test]
fn fractional_delays_shift_a_sine_exactly() {
    // Frequencies as a fraction of the sample rate: 960 Hz and 9.6 kHz.
    for (frequency, tolerance) in [(0.02, 1e-4), (0.2, 2e-3)] {
        for delay in [0.0, 0.5, 7.25, 40.123, 100.0] {
            let input = to_f32(&sine(frequency, 0.0));
            let mut line = DelayLine::new(100);
            let mut result = Vec::new();
            for block in blocks(&input) {
                let mut output = [0.0; BLOCK];
                line.write(block);
                line.read(delay as f32, delay as f32, &mut output);
                result.extend(output);
            }
            let expected = sine(frequency, delay + READ_LATENCY as f64);
            assert_close(&result[SETTLED..], &expected[SETTLED..], tolerance);
        }
    }
}

#[test]
fn a_changing_delay_stays_smooth() {
    let frequency = 0.01;
    let input = to_f32(&sine(frequency, 0.0));
    let mut line = DelayLine::new(64);
    let mut result = Vec::new();
    let mut delay = 0.0;
    for (i, block) in blocks(&input).enumerate() {
        let next = [30.0, 5.5, 5.5, 41.0][i % 4];
        let mut output = [0.0; BLOCK];
        line.write(block);
        line.read(delay, next, &mut output);
        delay = next;
        result.extend(output);
    }
    let steepest = result
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max);
    // The delay moves by at most 41 / 128 samples per sample.
    let limit = TAU * frequency * (1.0 + 41.0 / 128.0) * 1.02;
    assert!(f64::from(steepest) < limit, "{steepest} exceeds {limit}");
}

#[test]
fn out_of_range_delays_are_limited() {
    let mut line = DelayLine::new(10);
    let mut output = [1.0; BLOCK];
    line.write(&[1.0; BLOCK]);
    line.read(-5.0, 1e9, &mut output);
    assert!(output.iter().all(|v| v.is_finite()));
}

#[test]
fn ramps_and_crossfades_end_on_target() {
    let mut ramp = Ramp::new(0.0);
    let mut block = [1.0; BLOCK];
    ramp.apply(1.0, &mut block);
    assert!(block[0] > 0.0 && block[0] < 0.01);
    assert!((block[BLOCK / 2 - 1] - 0.5).abs() < 1e-6);
    assert!((block[BLOCK - 1] - 1.0).abs() < 1e-6);

    let mut output = [10.0; BLOCK];
    crossfade(&[2.0; BLOCK], &[4.0; BLOCK], &mut output);
    assert!((output[0] - 12.0).abs() < 0.02);
    assert!((output[BLOCK - 1] - 14.0).abs() < 1e-5);
}

#[test]
fn limiter_leaves_quiet_sound_alone_and_caps_loud_sound() {
    let mut limiter = Limiter::new(0.9, 48_000.0);
    let quiet: Vec<f32> = to_f32(&sine(0.01, 0.0)).iter().map(|v| v * 0.5).collect();
    let (mut left, mut right) = (quiet.clone(), quiet.clone());
    assert!(!limiter.process(&mut left, &mut right));
    assert_eq!(left, quiet);

    let mut left: Vec<f32> = quiet.iter().map(|v| v * 20.0).collect();
    let mut right = quiet.clone();
    right[7] = f32::NAN;
    assert!(limiter.process(&mut left, &mut right));
    assert!(left.iter().chain(&right).all(|v| v.abs() <= 0.9));
}

#[test]
fn resampling_keeps_a_sine_in_place() {
    for (from, to) in [(44_100, 48_000), (48_000, 44_100), (96_000, 48_000)] {
        let tone = |rate: u32, length: usize| -> Vec<f64> {
            (0..length)
                .map(|n| (TAU * 1000.0 * n as f64 / f64::from(rate)).sin())
                .collect()
        };
        let output = Resampler::new(from, to).process(&to_f32(&tone(from, 4000)));
        let expected = tone(to, output.len());
        let inside = 200..output.len() - 200;
        assert_close(&output[inside.clone()], &expected[inside], 1e-3);
    }
}

#[test]
fn resampling_removes_what_the_new_rate_cannot_hold() {
    // 30 kHz fits in 96 kHz audio, but not in 48 kHz audio.
    let input: Vec<f32> = (0..4000)
        .map(|n| (TAU * 30_000.0 * f64::from(n) / 96_000.0).sin() as f32)
        .collect();
    let output = Resampler::new(96_000, 48_000).process(&input);
    let loudest = output[200..1800].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(loudest < 1e-3, "{loudest}");
}
