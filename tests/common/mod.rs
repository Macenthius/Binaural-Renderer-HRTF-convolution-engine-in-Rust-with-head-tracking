//! Helpers shared by the integration tests.

// Each test program includes this file but may use only part of it.
#![allow(dead_code)]

use binaural_renderer::dsp::BLOCK;
use binaural_renderer::hrtf::{HrirSet, PreparedHrtf, load_sofa, spherical_head};
use serde::de::DeserializeOwned;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

/// A file in `tests/fixtures`.
pub fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Loads reference answers from `tests/fixtures/<name>.json`.
pub fn load_fixture<T: DeserializeOwned>(name: &str) -> T {
    let path = fixture_path(&format!("{name}.json"));
    let text = std::fs::read_to_string(&path).expect("fixture should exist");
    serde_json::from_str(&text).expect("fixture should have the expected layout")
}

/// The measured ear filters, or `None` (with a message) if not downloaded.
pub fn sadie() -> Option<HrirSet> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data/sadie_d1/D1_HRIR_SOFA/D1_48K_24bit_256tap_FIR_SOFA.sofa");
    if !path.exists() {
        eprintln!("SKIPPED: run tools/fetch_hrtf.ps1 to include the measured filters");
        return None;
    }
    Some(load_sofa(&path).expect("the measured filters should load"))
}

/// The calculated head at 48 kHz, prepared once per test program.
pub fn synthetic() -> Arc<PreparedHrtf> {
    static SHARED: OnceLock<Arc<PreparedHrtf>> = OnceLock::new();
    SHARED
        .get_or_init(|| Arc::new(PreparedHrtf::new(spherical_head(48_000), 48_000).unwrap()))
        .clone()
}

/// Repeatable random numbers from 0 up to 1.
pub struct Random(pub u64);

impl Random {
    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Fails with the position of the first difference above `tolerance`.
pub fn assert_close(actual: &[f32], expected: &[f64], tolerance: f64) {
    assert_eq!(actual.len(), expected.len(), "lengths differ");
    for (i, (a, e)) in actual.iter().zip(expected).enumerate() {
        let error = (f64::from(*a) - e).abs();
        assert!(error <= tolerance, "at {i}: got {a}, expected {e}");
    }
}

/// Cuts a signal whose length is a multiple of `BLOCK` into blocks.
pub fn blocks(signal: &[f32]) -> impl Iterator<Item = &[f32; BLOCK]> {
    signal.chunks_exact(BLOCK).map(|b| b.try_into().unwrap())
}

pub fn energy(signal: &[f32]) -> f64 {
    signal.iter().map(|v| f64::from(*v).powi(2)).sum()
}

/// How many samples `b` arrives after `a`, by best match.
pub fn lag(a: &[f32], b: &[f32], range: isize) -> isize {
    let score = |shift: isize| -> f64 {
        a.iter()
            .enumerate()
            .filter_map(|(i, x)| {
                let y = b.get(usize::try_from(i as isize + shift).ok()?)?;
                Some(f64::from(*x) * f64::from(*y))
            })
            .sum()
    };
    (-range..=range)
        .max_by(|&i, &j| score(i).total_cmp(&score(j)))
        .unwrap()
}
