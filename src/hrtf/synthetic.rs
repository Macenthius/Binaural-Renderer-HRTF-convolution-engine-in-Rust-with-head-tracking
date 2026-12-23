//! A calculated stand-in for measured ear filters: a ball with two ears.
//!
//! It gives left/right cues only. It cannot tell front from back or up from
//! down, because a ball has no outer ears.

use super::HrirSet;
use crate::math::Vec3;
use std::f64::consts::PI;

const HEAD_RADIUS: f64 = 0.0875;
const SPEED_OF_SOUND: f64 = 343.0;
const DIRECTIONS: usize = 1000;
const TAPS: usize = 128;
/// Leaves room before the earliest arrival.
const START: f64 = 16.0;

/// Calculates responses for directions spread evenly around the head.
pub fn spherical_head(sample_rate: u32) -> HrirSet {
    let directions = spread_directions(DIRECTIONS);
    let mut samples = Vec::with_capacity(DIRECTIONS * 2 * TAPS);
    for direction in &directions {
        // The ears are on the y axis: left at +1, right at -1.
        for side in [1.0, -1.0] {
            let angle = (direction.y * side).clamp(-1.0, 1.0).acos();
            samples.extend(ear_response(angle, f64::from(sample_rate)));
        }
    }
    HrirSet {
        sample_rate,
        delays: vec![[0.0; 2]; directions.len()],
        directions,
        taps: TAPS,
        samples,
    }
}

/// `angle` is between the sound and the ear, in radians.
fn ear_response(angle: f64, sample_rate: f64) -> Vec<f32> {
    // Woodworth's formula: straight to a near ear, around the ball to a far
    // one. Shifted so that the shortest path takes no time.
    let path = if angle < PI / 2.0 {
        1.0 - angle.cos()
    } else {
        1.0 + angle - PI / 2.0
    };
    let arrival = START + path * HEAD_RADIUS / SPEED_OF_SOUND * sample_rate;

    // Brown and Duda's head shadow: high notes are boosted on the near side
    // and dulled on the far side.
    let strength = 1.05 + 0.95 * (angle / 150f64.to_radians() * PI).cos();
    let beta = 2.0 * SPEED_OF_SOUND / HEAD_RADIUS;
    let k = 2.0 * sample_rate;
    let a0 = beta + k;
    let b0 = (beta + strength * k) / a0;
    let b1 = (beta - strength * k) / a0;
    let a1 = (beta - k) / a0;

    let (mut previous_in, mut previous_out) = (0.0, 0.0);
    (0..TAPS)
        .map(|n| {
            let x = n as f64 - arrival;
            let click = if x.abs() >= START {
                0.0
            } else {
                let window = 0.5 + 0.5 * (PI * x / START).cos();
                let sinc = if x.abs() < 1e-9 {
                    1.0
                } else {
                    (PI * x).sin() / (PI * x)
                };
                sinc * window
            };
            let out = b0 * click + b1 * previous_in - a1 * previous_out;
            (previous_in, previous_out) = (click, out);
            out as f32
        })
        .collect()
}

/// Points spread evenly over a sphere, on a spiral from top to bottom.
fn spread_directions(count: usize) -> Vec<Vec3> {
    let golden_angle = 180.0 * (3.0 - 5f64.sqrt());
    (0..count)
        .map(|i| {
            let z = 1.0 - 2.0 * i as f64 / (count - 1) as f64;
            let elevation = z.clamp(-1.0, 1.0).asin().to_degrees();
            Vec3::from_spherical(golden_angle * i as f64, elevation, 1.0)
        })
        .collect()
}
