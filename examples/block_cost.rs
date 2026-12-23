//! Measures how long one block takes, with every sound moving.
//!
//! Run with `cargo run --release --example block_cost [file.sofa]`.

use binaural_renderer::audio::demo_clips;
use binaural_renderer::dsp::BLOCK;
use binaural_renderer::engine::{MAX_SOURCES, Renderer, Scene, SourceState};
use binaural_renderer::hrtf::{PreparedHrtf, load_sofa, spherical_head};
use binaural_renderer::math::{Quat, Vec3};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

const RATE: u32 = 48_000;
/// Blocks in one full turn of the head, at 180 degrees per second.
const TURN: usize = 750;
/// Each turn does the same work again. Other programs interrupt at random, so
/// the quickest of many repeats shows what the engine itself needs.
const TURNS: usize = 30;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let set = match std::env::args().nth(1) {
        Some(path) => load_sofa(Path::new(&path))?,
        None => spherical_head(RATE),
    };
    let start = Instant::now();
    let hrtf = Arc::new(PreparedHrtf::new(set, RATE)?);
    println!("Prepared in {:.2} s", start.elapsed().as_secs_f64());
    let budget = BLOCK as f64 / f64::from(RATE) * 1e6;
    println!("Time available per block: {budget:.0} us\n");
    println!("           engine alone       with interruptions");
    println!("sounds  typical  slowest     99.9%  slowest  (us)");

    for count in [1, 4, MAX_SOURCES] {
        let clips = demo_clips(RATE).into_iter().cycle().take(count).collect();
        let mut renderer = Renderer::new(hrtf.clone(), clips);
        let mut scene = Scene::default();
        for (i, source) in scene.sources[..count].iter_mut().enumerate() {
            *source = SourceState {
                position: Vec3::from_spherical(i as f64 * 22.5, i as f64 * 5.0 - 40.0, 1.0),
                gain: 0.1,
                active: true,
            };
        }
        let mut ears = [[0.0; BLOCK]; 2];
        let mut times: Vec<f64> = (0..TURN * TURNS)
            .map(|block| {
                let yaw = 360.0 * block as f64 / TURN as f64;
                scene.head = Quat::from_yaw_pitch_roll(yaw, 0.0, 0.0);
                let start = Instant::now();
                renderer.process(&scene, &mut ears);
                std::hint::black_box(&ears);
                start.elapsed().as_secs_f64() * 1e6
            })
            .collect();
        let mut quickest: Vec<f64> = (0..TURN)
            .map(|i| {
                times[i..]
                    .iter()
                    .step_by(TURN)
                    .copied()
                    .fold(f64::MAX, f64::min)
            })
            .collect();
        quickest.sort_by(f64::total_cmp);
        times.sort_by(f64::total_cmp);
        println!(
            "{count:6} {:8.1} {:8.1}  {:8.1} {:8.1}",
            quickest[TURN / 2],
            quickest[TURN - 1],
            times[times.len() - times.len() / 1000],
            times[times.len() - 1]
        );
    }
    Ok(())
}
