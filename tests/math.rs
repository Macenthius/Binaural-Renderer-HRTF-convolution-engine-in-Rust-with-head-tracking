//! Angles and rotations, compared with SciPy.

mod common;

use binaural_renderer::math::{Quat, Vec3};
use common::load_fixture;
use serde::Deserialize;

#[derive(Deserialize)]
struct Rotations {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    yaw_pitch_roll: [f64; 3],
    vector: [f64; 3],
    rotated: [f64; 3],
}

fn assert_near(a: Vec3, b: Vec3) {
    assert!((a - b).length() < 1e-9, "{a:?} is not {b:?}");
}

#[test]
fn rotations_match_scipy_and_convert_back() {
    let fixture: Rotations = load_fixture("rotations");
    for case in fixture.cases {
        let [yaw, pitch, roll] = case.yaw_pitch_roll;
        let q = Quat::from_yaw_pitch_roll(yaw, pitch, roll);
        let [x, y, z] = case.vector;
        let v = Vec3::new(x, y, z);
        let [x, y, z] = case.rotated;
        assert_near(q.rotate(v), Vec3::new(x, y, z));
        assert_near(q.inverse().rotate(q.rotate(v)), v);

        let (y2, p2, r2) = q.to_yaw_pitch_roll();
        for (a, b) in [(yaw, y2), (pitch, p2), (roll, r2)] {
            assert!((a - b).abs() < 1e-6, "{a} became {b}");
        }
    }
}

#[test]
fn axes_and_signs() {
    assert_near(Vec3::from_spherical(0.0, 0.0, 1.0), Vec3::FRONT);
    // +90 degrees azimuth is the left; +90 elevation is overhead.
    let left = Vec3::new(0.0, 1.0, 0.0);
    let up = Vec3::new(0.0, 0.0, 1.0);
    assert_near(Vec3::from_spherical(90.0, 0.0, 1.0), left);
    assert_near(Vec3::from_spherical(0.0, 90.0, 1.0), up);

    let nose = |yaw, pitch| Quat::from_yaw_pitch_roll(yaw, pitch, 0.0).rotate(Vec3::FRONT);
    assert_near(nose(90.0, 0.0), left);
    assert_near(nose(0.0, 90.0), up);
    // Rolling right raises the left ear.
    let left_ear = Quat::from_yaw_pitch_roll(0.0, 0.0, 20.0).rotate(left);
    assert!(left_ear.z > 0.3);
}

#[test]
fn spherical_coordinates_convert_back() {
    for (azimuth, elevation) in [(0.0, 0.0), (135.0, 30.0), (-60.0, -45.0)] {
        let (a, e, d) = Vec3::from_spherical(azimuth, elevation, 2.5).to_spherical();
        assert!((a - azimuth).abs() < 1e-9);
        assert!((e - elevation).abs() < 1e-9);
        assert!((d - 2.5).abs() < 1e-9);
    }
    assert_eq!(Vec3::default().normalized(), None);
}

#[test]
fn slerp_moves_evenly_and_takes_the_short_way() {
    let yaw = |degrees| Quat::from_yaw_pitch_roll(degrees, 0.0, 0.0);
    let (middle, _, _) = yaw(10.0).slerp(yaw(70.0), 0.25).to_yaw_pitch_roll();
    assert!((middle - 25.0).abs() < 1e-6);
    // From 170 to -170 is 20 degrees through the back, not 340 round the front.
    let (middle, _, _) = yaw(170.0).slerp(yaw(-170.0), 0.25).to_yaw_pitch_roll();
    assert!((middle - 175.0).abs() < 1e-6);
}
