//! Loading, meshing and mixing ear filters.

mod common;

use binaural_renderer::dsp::{BINS, BLOCK, DelayLine, MinimumPhase, READ_LATENCY};
use binaural_renderer::hrtf::{
    EarFilters, HrirSet, HullError, LEFT, PreparedHrtf, RIGHT, SphereMesh, convex_hull, load_sofa,
    spherical_head,
};
use binaural_renderer::math::Vec3;
use common::{Random, energy, fixture_path, load_fixture, sadie};
use realfft::num_complex::Complex32;
use serde::Deserialize;
use std::collections::BTreeSet;

fn vectors(points: &[[f64; 3]]) -> Vec<Vec3> {
    points.iter().map(|p| Vec3::new(p[0], p[1], p[2])).collect()
}

fn random_direction(random: &mut Random) -> Vec3 {
    let z = random.next() * 2.0 - 1.0;
    Vec3::from_spherical(random.next() * 360.0, z.asin().to_degrees(), 1.0)
}

#[test]
fn hull_matches_scipy() {
    #[derive(Deserialize)]
    struct Hull {
        points: Vec<[f64; 3]>,
        triangles: BTreeSet<[u32; 3]>,
    }
    let fixture: Hull = load_fixture("hull");
    let ours: BTreeSet<[u32; 3]> = convex_hull(&vectors(&fixture.points))
        .unwrap()
        .iter()
        .map(|t| {
            let mut corners = t.corners;
            corners.sort();
            corners
        })
        .collect();
    assert_eq!(ours, fixture.triangles);
}

/// Checks that the triangles form one closed surface using every point, and
/// that any direction gets a correct mix.
fn check_mesh(mesh: &SphereMesh) {
    let points = mesh.directions();
    // Euler's formula for a closed surface made of triangles.
    assert_eq!(mesh.triangles().len(), 2 * points.len() - 4);
    let used: BTreeSet<u32> = mesh.triangles().iter().flat_map(|t| t.corners).collect();
    assert_eq!(used.len(), points.len());

    let mut random = Random(42);
    let mut hint = 0;
    let poles = [Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, -1.0)];
    let directions = (0..5000).map(|_| random_direction(&mut random));
    for direction in directions.chain(poles) {
        let blend = mesh.locate(direction, &mut hint);
        assert!(blend.weights.iter().all(|w| (0.0..=1.0).contains(w)));
        assert!((blend.weights.iter().sum::<f32>() - 1.0).abs() < 1e-5);
        // Mixing the corners by these weights must point the right way.
        let mixed = (0..3)
            .map(|i| points[blend.corners[i] as usize] * f64::from(blend.weights[i]))
            .fold(Vec3::default(), |a, b| a + b)
            .normalized()
            .unwrap();
        assert!((mixed - direction).length() < 1e-5, "{direction:?}");
        // The answer cannot depend on where the search started.
        let again = mesh.locate(direction, &mut 0);
        for (corner, weight) in blend.corners.iter().zip(blend.weights) {
            let same = again.corners.iter().position(|c| c == corner);
            let other = same.map_or(0.0, |i| again.weights[i]);
            assert!((weight - other).abs() < 1e-4);
        }
    }

    for (i, point) in points.iter().enumerate() {
        let blend = mesh.locate(*point, &mut hint);
        let own = blend.corners.iter().position(|c| *c == i as u32);
        let weight = own.map_or(0.0, |k| blend.weights[k]);
        assert!(weight > 0.9999, "measurement {i} has weight {weight}");
    }
}

#[test]
fn synthetic_mesh_covers_every_direction() {
    check_mesh(&SphereMesh::new(spherical_head(48_000).directions).unwrap());
}

#[test]
fn regular_grids_are_no_problem() {
    // Every grid square has its four corners in one plane.
    let mut directions = vec![Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, -1.0)];
    for ring in 1..12 {
        for step in 0..24 {
            let (azimuth, elevation) = (step as f64 * 15.0, ring as f64 * 15.0 - 90.0);
            directions.push(Vec3::from_spherical(azimuth, elevation, 1.0));
        }
    }
    check_mesh(&SphereMesh::new(directions).unwrap());
}

#[test]
fn unusable_direction_sets_are_reported() {
    let ring = |elevation: f64| {
        (0..12).map(move |i| Vec3::from_spherical(f64::from(i) * 30.0, elevation, 1.0))
    };
    let flat: Vec<Vec3> = ring(0.0).collect();
    assert_eq!(convex_hull(&flat), Err(HullError::Flat));
    let above: Vec<Vec3> = ring(20.0).chain(ring(60.0)).collect();
    assert_eq!(convex_hull(&above), Err(HullError::NotSurrounding));
    assert_eq!(convex_hull(&[]), Err(HullError::Flat));
}

#[test]
fn sofa_file_is_read_like_h5py_reads_it() {
    #[derive(Deserialize)]
    struct Tiny {
        positions: Vec<[f64; 3]>,
        responses: Vec<Vec<f32>>,
        delays: Vec<[f64; 2]>,
    }
    let expected: Tiny = load_fixture("tiny_sofa");
    let set = load_sofa(&fixture_path("tiny.sofa")).unwrap();
    assert_eq!((set.sample_rate, set.taps), (44_100, 16));
    // Measurement 5 repeats the direction of 4 and is left out.
    assert_eq!(set.directions.len(), 6);
    for (ours, theirs) in [0, 1, 2, 3, 4, 6].into_iter().enumerate() {
        let [azimuth, elevation, _] = expected.positions[theirs];
        let direction = Vec3::from_spherical(azimuth, elevation, 1.0);
        assert!((set.directions[ours] - direction).length() < 1e-9);
        assert_eq!(set.delays[ours], expected.delays[theirs]);
        let (left, right) = expected.responses[theirs].split_at(16);
        assert_eq!(set.response(ours, LEFT), left);
        assert_eq!(set.response(ours, RIGHT), right);
    }
}

#[test]
fn bad_files_give_errors() {
    assert!(load_sofa(&fixture_path("does_not_exist.sofa")).is_err());
    assert!(load_sofa(&fixture_path("hull.json")).is_err());
}

/// Sounds on the left must reach the left ear first and loudest.
fn check_sides(set: &HrirSet) {
    let prepared = PreparedHrtf::new(set.clone(), 48_000).unwrap();
    let mut filters = prepared.empty_filters();
    let mut measure = |azimuth: f64| {
        let direction = Vec3::from_spherical(azimuth, 0.0, 1.0);
        prepared.filters_for(direction, &mut 0, &mut filters);
        let power = |ear: usize| -> f32 {
            let spectrum = &filters.spectra[ear];
            spectrum.iter().map(|c| c.norm_sqr()).sum()
        };
        let lag = filters.delays[RIGHT] - filters.delays[LEFT];
        (lag, power(LEFT) / power(RIGHT))
    };
    // A head is roughly 0.6 to 0.85 ms wide: 29 to 41 samples.
    let (lag, ratio) = measure(90.0);
    assert!((25.0..45.0).contains(&lag), "left: {lag}");
    assert!(ratio > 4.0, "left: {ratio}");
    let (lag, ratio) = measure(-90.0);
    assert!((-45.0..-25.0).contains(&lag), "right: {lag}");
    assert!(ratio < 0.25, "right: {ratio}");
    let (lag, ratio) = measure(0.0);
    assert!(lag.abs() < 3.0, "front: {lag}");
    assert!((0.6..1.6).contains(&ratio), "front: {ratio}");
}

#[test]
fn synthetic_head_has_correct_sides() {
    check_sides(&spherical_head(48_000));
}

#[test]
fn preparing_at_another_rate_scales_the_delays() {
    let lag = |rate| {
        let prepared = PreparedHrtf::new(spherical_head(48_000), rate).unwrap();
        assert_eq!(prepared.sample_rate(), rate);
        let mut filters = prepared.empty_filters();
        prepared.filters_for(Vec3::from_spherical(60.0, 0.0, 1.0), &mut 0, &mut filters);
        let loudness = filters.spectra[LEFT][5].norm();
        (filters.delays[RIGHT] - filters.delays[LEFT], loudness)
    };
    let (at_48k, loudness_48k) = lag(48_000);
    let (at_44k, loudness_44k) = lag(44_100);
    assert!((at_44k / at_48k - 44_100.0 / 48_000.0).abs() < 0.02);
    // Bin 5 is close to 900 Hz at both rates, where the response is flat.
    assert!((loudness_44k / loudness_48k - 1.0).abs() < 0.05);
}

#[test]
fn measured_file_matches_h5py() {
    #[derive(Deserialize)]
    struct Sadie {
        count: usize,
        sum_of_squares: f64,
        indices: Vec<usize>,
        positions: Vec<[f64; 3]>,
        responses: Vec<Vec<f64>>,
    }
    let Some(set) = sadie() else { return };
    let expected: Sadie = load_fixture("sadie");
    assert_eq!((set.sample_rate, set.taps), (48_000, 256));
    assert_eq!(set.directions.len(), expected.count);
    assert!((energy(&set.samples) / expected.sum_of_squares - 1.0).abs() < 1e-9);
    for (k, &i) in expected.indices.iter().enumerate() {
        let [azimuth, elevation, _] = expected.positions[k];
        let direction = Vec3::from_spherical(azimuth, elevation, 1.0);
        assert!((set.directions[i] - direction).length() < 1e-9);
        let ours = &set.samples[i * 512..][..512];
        common::assert_close(ours, &expected.responses[k], 1e-7);
    }
}

#[test]
fn measured_mesh_covers_every_direction() {
    let Some(set) = sadie() else { return };
    check_mesh(&SphereMesh::new(set.directions).unwrap());
}

#[test]
fn measured_head_has_correct_sides() {
    let Some(set) = sadie() else { return };
    check_sides(&set);
}

#[test]
fn delay_and_filter_rebuild_the_synthetic_response() {
    let set = spherical_head(48_000);
    let splitter = MinimumPhase::new(set.taps, set.sample_rate);
    for direction in (0..set.directions.len()).step_by(37) {
        for ear in [LEFT, RIGHT] {
            let original = set.response(direction, ear);
            let split = splitter.split(original);
            // Delay the filter with the engine's own delay line.
            let mut padded = split.taps.clone();
            padded.resize(4 * BLOCK, 0.0);
            let mut line = DelayLine::new(BLOCK);
            let mut rebuilt = Vec::new();
            for block in common::blocks(&padded) {
                let mut output = [0.0; BLOCK];
                line.write(block);
                line.read(split.delay as f32, split.delay as f32, &mut output);
                rebuilt.extend(output);
            }
            let shared: f64 = original
                .iter()
                .zip(&rebuilt[READ_LATENCY..])
                .map(|(a, b)| f64::from(*a) * f64::from(*b))
                .sum();
            let similarity = shared / (energy(original) * energy(&rebuilt)).sqrt();
            assert!(similarity > 0.98, "direction {direction}: {similarity}");
        }
    }
}

/// The average difference in tone between two filters, in decibels, from
/// 375 Hz to 15 kHz. Both ears count.
fn tone_difference(a: &EarFilters, b: &EarFilters, partitions: usize) -> f64 {
    let loudness = |filters: &EarFilters, ear: usize, bin: usize| {
        // Put the partitions back together: each starts one block later,
        // which flips the sign of every odd bin.
        let mut sum = Complex32::default();
        for part in 0..partitions {
            let sign = if (part * bin).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            sum += filters.spectra[ear][part * BINS + bin] * sign;
        }
        20.0 * f64::from(sum.norm().max(1e-9)).log10()
    };
    let mut total = 0.0;
    for ear in [LEFT, RIGHT] {
        for bin in 2..=80 {
            total += (loudness(a, ear, bin) - loudness(b, ear, bin)).abs();
        }
    }
    total / (2 * 79) as f64
}

#[test]
fn measured_delays_change_smoothly() {
    let Some(set) = sadie() else { return };
    let prepared = PreparedHrtf::new(set, 48_000).unwrap();
    let points = prepared.mesh().directions();
    let mut worst = 0.0f64;
    for triangle in prepared.mesh().triangles() {
        let [a, b, _] = triangle.corners.map(|c| c as usize);
        let angle = points[a].dot(points[b]).clamp(-1.0, 1.0).acos();
        for ear in [LEFT, RIGHT] {
            let change = (prepared.delays(a)[ear] - prepared.delays(b)[ear]).abs();
            // Neighbours can be a fraction of a degree apart.
            worst = worst.max(f64::from(change) / angle.to_degrees().max(1.0));
        }
    }
    eprintln!("largest delay change: {worst:.2} samples per degree");
    assert!(worst < 4.0, "{worst}");
}

#[test]
fn mixing_predicts_measurements_that_were_left_out() {
    let Some(set) = sadie() else { return };
    let complete = PreparedHrtf::new(set.clone(), 48_000).unwrap();
    // Build a second set without every tenth direction.
    let mut thinned = HrirSet {
        directions: Vec::new(),
        samples: Vec::new(),
        delays: Vec::new(),
        ..set
    };
    let mut left_out = Vec::new();
    for (i, direction) in set.directions.iter().enumerate() {
        if i % 10 == 5 {
            left_out.push(*direction);
            continue;
        }
        thinned.directions.push(*direction);
        thinned.delays.push(set.delays[i]);
        thinned
            .samples
            .extend(&set.samples[i * 2 * set.taps..][..2 * set.taps]);
    }
    let thinned = PreparedHrtf::new(thinned, 48_000).unwrap();
    let (mut truth, mut guess) = (complete.empty_filters(), thinned.empty_filters());
    let (mut tone, mut timing) = (Vec::new(), Vec::new());
    for direction in left_out {
        complete.filters_for(direction, &mut 0, &mut truth);
        thinned.filters_for(direction, &mut 0, &mut guess);
        tone.push(tone_difference(&truth, &guess, complete.partitions()));
        let gap = |f: &EarFilters| f64::from(f.delays[RIGHT] - f.delays[LEFT]);
        timing.push((gap(&truth) - gap(&guess)).abs());
    }
    tone.sort_by(f64::total_cmp);
    timing.sort_by(f64::total_cmp);
    let at = |v: &[f64], part: f64| v[(v.len() as f64 * part) as usize];
    eprintln!(
        "tone error: middle {:.2} dB, 95% below {:.2} dB; timing error: middle {:.2}, 95% below {:.2} samples",
        at(&tone, 0.5),
        at(&tone, 0.95),
        at(&timing, 0.5),
        at(&timing, 0.95)
    );
    assert!(at(&tone, 0.5) < 1.0 && at(&tone, 0.95) < 3.0);
    assert!(at(&timing, 0.5) < 0.5 && at(&timing, 0.95) < 2.0);
}
