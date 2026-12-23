//! Splitting responses into delay and minimum-phase filter.

mod common;

use binaural_renderer::dsp::MinimumPhase;
use common::{assert_close, energy, load_fixture};
use serde::Deserialize;

#[derive(Deserialize)]
struct Fixture {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    response: Vec<f32>,
    minimum: Vec<f64>,
}

#[test]
fn filters_match_the_reference() {
    let fixture: Fixture = load_fixture("min_phase");
    for case in &fixture.cases {
        let split = MinimumPhase::new(256, 48_000).split(&case.response);
        assert_close(&split.taps, &case.minimum, 1e-3);
        // Equal energy means no loudness was lost.
        let ratio = energy(&split.taps) / energy(&case.response);
        assert!((ratio - 1.0).abs() < 1e-3, "energy changed by {ratio}");
    }
}

#[test]
fn finds_a_known_delay() {
    let fixture: Fixture = load_fixture("min_phase");
    for case in &fixture.cases {
        // This is minimum phase already, so shifting it is a pure delay.
        let mut shifted = vec![0.0; 256];
        for (i, v) in case.minimum[..200].iter().enumerate() {
            shifted[i + 23] = *v as f32;
        }
        let split = MinimumPhase::new(256, 48_000).split(&shifted);
        assert!((split.delay - 23.0).abs() < 0.05, "{}", split.delay);
    }
}

#[test]
fn silence_is_allowed() {
    let split = MinimumPhase::new(64, 48_000).split(&[0.0; 64]);
    assert_eq!(split.delay, 0.0);
    assert!(split.taps.iter().all(|v| *v == 0.0));
}
