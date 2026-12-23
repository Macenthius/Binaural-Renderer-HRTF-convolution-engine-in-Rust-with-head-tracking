//! Proves that the audio thread's work never asks for memory. Doing so could
//! make it wait, and the listener would hear a gap.

mod common;

use assert_no_alloc::{AllocDisabler, assert_no_alloc};
use binaural_renderer::audio::{BlockPlayer, demo_clips};
use binaural_renderer::engine::{MAX_SOURCES, Renderer, Scene, SourceState};
use binaural_renderer::math::{Quat, Vec3};
use common::synthetic;

// Ends the test program at once if memory is requested where it must not be.
#[global_allocator]
static CHECKER: AllocDisabler = AllocDisabler;

#[test]
fn playing_allocates_nothing() {
    let clips = demo_clips(48_000).into_iter().cycle().take(MAX_SOURCES);
    let renderer = Renderer::new(synthetic(), clips.collect());
    let (mut player, mut scenes, _) = BlockPlayer::new(renderer, Scene::default());
    let mut floats = vec![0.0f32; 2 * 480];
    let mut integers = vec![0i16; 2 * 333];
    for step in 0..300 {
        let mut scene = Scene {
            head: Quat::from_yaw_pitch_roll(step as f64 * 7.0, step as f64 % 40.0, 0.0),
            ..Scene::default()
        };
        for (i, source) in scene.sources.iter_mut().enumerate() {
            // Jumps, stops and restarts are included.
            let azimuth = (step / 20 * 137 + i * 23) as f64;
            *source = SourceState {
                position: Vec3::from_spherical(azimuth, 20.0, 1.0),
                gain: 1.0,
                active: (step / 30 + i) % 3 != 0,
            };
        }
        scenes.write(scene);
        assert_no_alloc(|| {
            player.fill(&mut floats, 2);
            player.fill(&mut integers, 2);
        });
    }
}
