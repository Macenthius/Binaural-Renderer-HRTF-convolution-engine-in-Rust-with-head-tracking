//! The library in a few lines: one sound circles the listener once.
//!
//! Run with `cargo run --example orbit`, then listen on headphones.

use binaural_renderer::audio::{demo_clips, write_wav};
use binaural_renderer::dsp::BLOCK;
use binaural_renderer::engine::{Renderer, Scene};
use binaural_renderer::hrtf::{PreparedHrtf, spherical_head};
use std::path::Path;
use std::sync::Arc;

const RATE: u32 = 48_000;
const SECONDS: f64 = 8.0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let hrtf = Arc::new(PreparedHrtf::new(spherical_head(RATE), RATE)?);
    let [bursts, ..] = demo_clips(RATE);
    let mut renderer = Renderer::new(hrtf, vec![bursts]);

    // Straight ahead, 1 metre away, to begin with.
    let mut scene = Scene {
        gain: 0.5,
        ..Scene::default()
    };
    scene.sources[0].active = true;

    let (mut left, mut right) = (Vec::new(), Vec::new());
    let mut ears = [[0.0; BLOCK]; 2];
    let blocks = (SECONDS * f64::from(RATE)) as usize / BLOCK;
    for block in 0..blocks {
        let turned = 360.0 * block as f64 / blocks as f64;
        renderer.process(&scene.orbited(turned), &mut ears);
        left.extend(ears[0]);
        right.extend(ears[1]);
    }

    std::fs::create_dir_all("out")?;
    write_wav(Path::new("out/orbit.wav"), RATE, &left, &right)?;
    println!("Wrote out/orbit.wav: front, left, behind, right, front.");
    Ok(())
}
