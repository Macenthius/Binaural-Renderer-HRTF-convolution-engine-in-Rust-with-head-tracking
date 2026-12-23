//! Plays the renderer's output through the sound device.

use crate::dsp::BLOCK;
use crate::engine::{Renderer, Scene};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, SupportedStreamConfig};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// Numbers the audio thread reports. Reading them never disturbs it.
#[derive(Debug, Default)]
pub struct PlaybackStats {
    pub blocks: AtomicU64,
    /// The longest time one block took, in nanoseconds.
    pub slowest_block: AtomicU64,
    /// Blocks that the limiter turned down.
    pub limited_blocks: AtomicU64,
    /// Times the device certainly ran out of sound. Counted here because on
    /// Windows the device does not report it.
    pub dropouts: AtomicU64,
    /// Set when the device stopped for good.
    pub failed: AtomicBool,
}

/// Runs on the audio thread. The device asks for any number of samples; the
/// renderer makes blocks of a fixed size. This sits between them.
pub struct BlockPlayer {
    renderer: Renderer,
    scene: triple_buffer::Output<Scene>,
    ears: [[f32; BLOCK]; 2],
    /// Samples of `ears` already played.
    used: usize,
    /// When the device buffer was last filled up.
    last_fill: Option<Instant>,
    /// The most samples the device ever asked for: the size of its buffer.
    device_buffer: usize,
    stats: Arc<PlaybackStats>,
}

impl BlockPlayer {
    /// Returns the player and the place to put new scenes.
    pub fn new(
        renderer: Renderer,
        scene: Scene,
    ) -> (Self, triple_buffer::Input<Scene>, Arc<PlaybackStats>) {
        let (input, output) = triple_buffer::triple_buffer(&scene);
        let stats = Arc::new(PlaybackStats::default());
        let player = Self {
            renderer,
            scene: output,
            ears: [[0.0; BLOCK]; 2],
            used: BLOCK,
            last_fill: None,
            device_buffer: 0,
            stats: stats.clone(),
        };
        (player, input, stats)
    }

    /// Fills a device buffer. Allocates nothing and never waits.
    pub fn fill<T: SizedSample + FromSample<f32>>(&mut self, output: &mut [T], channels: usize) {
        for frame in output.chunks_mut(channels) {
            if self.used == BLOCK {
                self.render_block();
            }
            let left = self.ears[0][self.used];
            let right = self.ears[1][self.used];
            self.used += 1;
            match frame {
                [single] => *single = T::from_sample((left + right) * 0.5),
                [l, r, others @ ..] => {
                    *l = T::from_sample(left);
                    *r = T::from_sample(right);
                    others.fill(T::from_sample(0.0));
                }
                [] => {}
            }
        }
        self.check_for_dropout(output.len() / channels);
    }

    /// A full buffer lasts only so long. If the next refill took longer than
    /// that, the listener heard a gap.
    fn check_for_dropout(&mut self, samples: usize) {
        let now = Instant::now();
        if let Some(last) = self.last_fill {
            let lasts = self.device_buffer as f64 / f64::from(self.renderer.sample_rate());
            if now.duration_since(last).as_secs_f64() > lasts {
                self.stats.dropouts.fetch_add(1, Relaxed);
            }
        }
        self.last_fill = Some(now);
        self.device_buffer = self.device_buffer.max(samples);
    }

    fn render_block(&mut self) {
        let start = Instant::now();
        let limited = self.renderer.process(self.scene.read(), &mut self.ears);
        self.used = 0;
        let nanoseconds = start.elapsed().as_nanos() as u64;
        self.stats.blocks.fetch_add(1, Relaxed);
        self.stats.slowest_block.fetch_max(nanoseconds, Relaxed);
        self.stats
            .limited_blocks
            .fetch_add(u64::from(limited), Relaxed);
    }
}

/// The system's default sound device.
pub struct OutputDevice {
    device: cpal::Device,
    config: SupportedStreamConfig,
}

impl OutputDevice {
    pub fn open_default() -> Result<Self, String> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("no sound output device found")?;
        let config = device.default_output_config().map_err(|e| e.to_string())?;
        Ok(Self { device, config })
    }

    /// The rate the renderer has to use.
    pub fn sample_rate(&self) -> u32 {
        self.config.sample_rate()
    }

    pub fn channels(&self) -> u16 {
        self.config.channels()
    }

    /// Starts playing. The sound stops when the returned stream is dropped.
    pub fn start(&self, player: BlockPlayer) -> Result<cpal::Stream, String> {
        match self.config.sample_format() {
            SampleFormat::F32 => self.start_as::<f32>(player),
            SampleFormat::F64 => self.start_as::<f64>(player),
            SampleFormat::I16 => self.start_as::<i16>(player),
            SampleFormat::I24 => self.start_as::<cpal::I24>(player),
            SampleFormat::I32 => self.start_as::<i32>(player),
            SampleFormat::U8 => self.start_as::<u8>(player),
            SampleFormat::U16 => self.start_as::<u16>(player),
            other => Err(format!("the device wants unsupported samples: {other}")),
        }
    }

    fn start_as<T>(&self, mut player: BlockPlayer) -> Result<cpal::Stream, String>
    where
        T: SizedSample + FromSample<f32>,
    {
        let config = self.config.config();
        let channels = usize::from(config.channels);
        let stats = player.stats.clone();
        let stream = self
            .device
            .build_output_stream(
                config,
                move |data: &mut [T], _| player.fill(data, channels),
                move |error| match error.kind() {
                    // Sound goes on after these.
                    ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied => {}
                    _ => stats.failed.store(true, Relaxed),
                },
                None,
            )
            .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(stream)
    }
}
