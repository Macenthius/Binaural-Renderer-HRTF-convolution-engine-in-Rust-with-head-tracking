//! The whole engine: positions, head rotation, smoothness and playback.

mod common;

use binaural_renderer::audio::{BlockPlayer, demo_clips, load_wav, write_wav};
use binaural_renderer::dsp::BLOCK;
use binaural_renderer::engine::{MAX_SOURCES, Renderer, Scene, SourceState, distance_gain};
use binaural_renderer::math::{Quat, Vec3};
use common::{Random, energy, lag, synthetic};
use std::f64::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;

fn noise(length: usize) -> Arc<[f32]> {
    let mut random = Random(7);
    (0..length)
        .map(|_| (random.next() * 0.4 - 0.2) as f32)
        .collect()
}

fn tone(length: usize, frequency: f64) -> Arc<[f32]> {
    (0..length)
        .map(|n| (0.2 * (TAU * frequency * n as f64 / 48_000.0).sin()) as f32)
        .collect()
}

fn at(azimuth: f64, elevation: f64, distance: f64) -> SourceState {
    SourceState {
        position: Vec3::from_spherical(azimuth, elevation, distance),
        gain: 1.0,
        active: true,
    }
}

/// Renders `blocks` blocks; `scene` gives the situation for each one.
fn render(clips: Vec<Arc<[f32]>>, blocks: usize, scene: impl Fn(usize) -> Scene) -> [Vec<f32>; 2] {
    let mut renderer = Renderer::new(synthetic(), clips);
    let mut result = [Vec::new(), Vec::new()];
    let mut ears = [[0.0; BLOCK]; 2];
    for block in 0..blocks {
        renderer.process(&scene(block), &mut ears);
        for (all, ear) in result.iter_mut().zip(&ears) {
            all.extend(ear);
        }
    }
    result
}

fn one_source(source: SourceState, head: Quat) -> Scene {
    let mut scene = Scene {
        head,
        ..Scene::default()
    };
    scene.sources[0] = source;
    scene
}

fn yaw(degrees: f64) -> Quat {
    Quat::from_yaw_pitch_roll(degrees, 0.0, 0.0)
}

#[test]
fn a_sound_on_the_left_reaches_the_left_ear_first_and_loudest() {
    for (azimuth, sign) in [(90.0, 1.0), (-90.0, -1.0)] {
        let scene = one_source(at(azimuth, 0.0, 1.0), Quat::IDENTITY);
        let [left, right] = render(vec![noise(48_000)], 60, |_| scene);
        let (left, right) = (&left[1000..], &right[1000..]);
        let ahead = lag(left, right, 60) as f64 * sign;
        assert!((25.0..45.0).contains(&ahead), "{azimuth}: {ahead}");
        let louder = (energy(left) / energy(right)).log10() * sign;
        assert!(louder > 0.5, "{azimuth}: {louder}");
    }
}

#[test]
fn turning_the_head_equals_moving_the_sound_the_other_way() {
    let clip = noise(20_000);
    // Looking 30 degrees left at a sound 30 degrees left: it is in front.
    let turned = one_source(at(30.0, 0.0, 1.0), yaw(30.0));
    let ahead = one_source(at(0.0, 0.0, 1.0), Quat::IDENTITY);
    let a = render(vec![clip.clone()], 40, |_| turned);
    let b = render(vec![clip.clone()], 40, |_| ahead);
    for ear in 0..2 {
        for (x, y) in a[ear].iter().zip(&b[ear]) {
            assert!((x - y).abs() < 1e-4);
        }
    }
    // Turning left leaves a sound in front on the right.
    let scene = one_source(at(0.0, 0.0, 1.0), yaw(60.0));
    let [left, right] = render(vec![clip], 40, |_| scene);
    assert!(energy(&right) > 2.0 * energy(&left));
}

/// The largest second difference: how sharply the signal bends. A click
/// stands out here even when a loud tone hides it in the plain signal.
fn sharpest_bend(signal: &[f32]) -> f32 {
    signal
        .windows(3)
        .map(|w| (w[2] - 2.0 * w[1] + w[0]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn fast_movement_makes_no_clicks() {
    // The clip holds a whole number of cycles, so it loops seamlessly.
    let clip = tone(48_000, 500.0);
    let still = |azimuth: f64| {
        let scene = one_source(at(azimuth, 0.0, 1.0), Quat::IDENTITY);
        let [left, right] = render(vec![clip.clone()], 300, |_| scene);
        sharpest_bend(&left[2000..]).max(sharpest_bend(&right[2000..]))
    };
    let reference = still(90.0).max(still(0.0));
    let source = at(20.0, 0.0, 1.0);
    // 720 degrees per second is faster than anyone turns their head.
    let step = 720.0 * BLOCK as f64 / 48_000.0;
    let turning = render(vec![clip.clone()], 600, |block| {
        one_source(source, yaw(step * block as f64))
    });
    for ear in &turning {
        let bend = sharpest_bend(&ear[2000..]);
        assert!(bend < 1.5 * reference, "{bend} against {reference}");
    }

    // The same check must notice a real click, or it proves nothing.
    let mut broken = turning[0][2000..4000].to_vec();
    broken[1000..].iter_mut().for_each(|v| *v += 0.05);
    assert!(sharpest_bend(&broken) > 3.0 * reference);
}

#[test]
fn starting_stopping_and_volume_changes_are_gradual() {
    let clip = tone(48_000, 200.0);
    let [left, _] = render(vec![clip], 120, |block| {
        let mut scene = one_source(at(0.0, 0.0, 1.0), Quat::IDENTITY);
        scene.sources[0].active = !(40..80).contains(&block);
        scene.gain = if block < 100 { 1.0 } else { 0.2 };
        scene
    });
    // The longest delay and filter end well within ten blocks.
    assert!(left[50 * BLOCK..80 * BLOCK].iter().all(|v| *v == 0.0));
    assert!(energy(&left[90 * BLOCK..100 * BLOCK]) > 1.0);
    let jump = left
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max);
    assert!(jump < 0.02, "{jump}");
}

#[test]
fn distance_makes_sounds_quieter() {
    assert_eq!(distance_gain(1.0), 1.0);
    assert_eq!(distance_gain(4.0), 0.25);
    // Very close sounds have a limit.
    assert_eq!(distance_gain(0.0), 4.0);

    let level = |distance| {
        let scene = one_source(at(0.0, 0.0, distance), Quat::IDENTITY);
        energy(&render(vec![noise(9000)], 40, |_| scene)[0])
    };
    assert!((level(1.0) / level(2.0) - 4.0).abs() < 0.01);
}

#[test]
fn a_sound_inside_the_head_is_not_a_problem() {
    let mut source = at(90.0, 0.0, 1.0);
    let [left, right] = render(vec![noise(9000)], 40, |block| {
        if block == 20 {
            source_at_centre(source)
        } else {
            one_source(source, Quat::IDENTITY)
        }
    });
    source.position = Vec3::default();
    let only_centre = render(vec![noise(9000)], 10, |_| {
        one_source(source, Quat::IDENTITY)
    });
    for signal in [&left, &right, &only_centre[0]] {
        assert!(signal.iter().all(|v| v.is_finite()));
        assert!(energy(signal) > 0.0);
    }
}

fn source_at_centre(mut source: SourceState) -> Scene {
    source.position = Vec3::default();
    one_source(source, Quat::IDENTITY)
}

#[test]
fn sounds_mix_by_adding_up() {
    let clips = [noise(9000), tone(9600, 700.0)];
    let places = [at(70.0, 10.0, 1.0), at(-20.0, -30.0, 2.0)];
    let mut both = Scene::default();
    both.sources[..2].copy_from_slice(&places);
    let mixed = render(clips.to_vec(), 30, |_| both);
    let alone = [0, 1].map(|i| {
        let scene = one_source(places[i], Quat::IDENTITY);
        render(vec![clips[i].clone()], 30, |_| scene)
    });
    for ear in 0..2 {
        for (i, sample) in mixed[ear].iter().enumerate() {
            let sum = alone[0][ear][i] + alone[1][ear][i];
            assert!((sample - sum).abs() < 1e-5);
        }
    }
}

#[test]
fn many_loud_sounds_stay_below_the_ceiling() {
    let scene = Scene {
        sources: [at(30.0, 0.0, 0.3); MAX_SOURCES],
        ..Scene::default()
    };
    let [left, right] = render(vec![noise(9000); MAX_SOURCES], 60, |_| scene);
    assert!(left.iter().chain(&right).all(|v| v.abs() <= 0.95));
}

#[test]
fn any_device_buffer_size_gives_the_same_sound() {
    let scene = one_source(at(40.0, 0.0, 1.0), Quat::IDENTITY);
    let play = |sizes: &[usize], channels: usize| {
        let renderer = Renderer::new(synthetic(), vec![noise(9000)]);
        let (mut player, _scenes, stats) = BlockPlayer::new(renderer, scene);
        let mut result = Vec::new();
        for size in sizes.iter().cycle() {
            let mut buffer = vec![9.0f32; size * channels];
            player.fill(&mut buffer, channels);
            result.extend(buffer);
            if result.len() >= 6000 * channels {
                break;
            }
        }
        result.truncate(6000 * channels);
        assert!(stats.blocks.load(Relaxed) >= 6000 / BLOCK as u64);
        result
    };
    let stereo = play(&[BLOCK], 2);
    assert_eq!(stereo, play(&[1, 480, 77, 129], 2));

    // Extra speakers stay silent; a single one gets the average.
    let surround = play(&[480], 6);
    let mono = play(&[480], 1);
    for (i, frame) in surround.chunks_exact(6).enumerate() {
        let pair = &stereo[2 * i..][..2];
        assert_eq!(&frame[..2], pair);
        assert_eq!(frame[2..], [0.0; 4]);
        assert!((mono[i] - (pair[0] + pair[1]) / 2.0).abs() < 1e-6);
    }
}

#[test]
fn the_player_uses_the_newest_scene() {
    let renderer = Renderer::new(synthetic(), vec![noise(9000)]);
    let (mut player, mut scenes, _) = BlockPlayer::new(renderer, Scene::default());
    let mut buffer = [0.0f32; 20 * BLOCK];
    player.fill(&mut buffer, 2);
    assert_eq!(energy(&buffer), 0.0);
    scenes.write(one_source(at(0.0, 0.0, 1.0), Quat::IDENTITY));
    player.fill(&mut buffer, 2);
    assert!(energy(&buffer) > 0.1);
}

#[test]
fn wav_files_survive_a_round_trip() {
    let folder = std::env::temp_dir().join(format!("binaural_test_{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("round_trip.wav");
    let (left, right) = (tone(4800, 440.0), tone(4800, 440.0));
    write_wav(&path, 48_000, &left, &right).unwrap();
    let same = load_wav(&path, 48_000).unwrap();
    assert_eq!(same.len(), left.len());
    for (a, b) in same.iter().zip(left.iter()) {
        assert!((a - b).abs() < 1e-6);
    }
    let converted = load_wav(&path, 44_100).unwrap();
    assert_eq!(converted.len(), 4410);

    write_wav(&path, 48_000, &[], &[]).unwrap();
    assert!(load_wav(&path, 48_000).is_err());
    std::fs::write(&path, "not a sound").unwrap();
    assert!(load_wav(&path, 48_000).is_err());
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn demo_sounds_are_audible_and_loop_cleanly() {
    for clip in demo_clips(48_000) {
        assert!(energy(&clip) > 1.0);
        assert!(clip.iter().all(|v| v.abs() < 1.0));
        let seam = (clip[0] - clip[clip.len() - 1]).abs();
        assert!(seam < 0.01, "{seam}");
    }
}

#[test]
fn late_refills_are_counted_as_dropouts() {
    let renderer = Renderer::new(synthetic(), vec![noise(9000)]);
    let (mut player, _scenes, stats) = BlockPlayer::new(renderer, Scene::default());
    // A second of sound per refill leaves plenty of time.
    let mut second = vec![0.0f32; 2 * 48_000];
    player.fill(&mut second, 2);
    player.fill(&mut second, 2);
    assert_eq!(stats.dropouts.load(Relaxed), 0);

    let renderer = Renderer::new(synthetic(), vec![noise(9000)]);
    let (mut player, _scenes, stats) = BlockPlayer::new(renderer, Scene::default());
    // Ten milliseconds of sound cannot cover a pause of fifty.
    let mut short = [0.0f32; 2 * 480];
    player.fill(&mut short, 2);
    std::thread::sleep(std::time::Duration::from_millis(50));
    player.fill(&mut short, 2);
    assert_eq!(stats.dropouts.load(Relaxed), 1);
}
