//! The command-line program. Run `binaural help` for its options.

use binaural_renderer::audio::{
    BlockPlayer, OutputDevice, PlaybackStats, demo_clips, load_wav, write_wav,
};
use binaural_renderer::cli::{Command, HELP, HrtfChoice, Options, TrackerKind};
use binaural_renderer::dsp::BLOCK;
use binaural_renderer::engine::{Renderer, Scene, SourceState};
use binaural_renderer::hrtf::{HrirSet, LEFT, PreparedHrtf, RIGHT, load_sofa, spherical_head};
use binaural_renderer::math::{Quat, Vec3};
use binaural_renderer::tracking::{
    HeadFilter, HeadTracker, ManualHead, OpenTrackReceiver, SweepingHead,
};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal;
use std::error::Error;
use std::io::{IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

type Outcome<T> = Result<T, Box<dyn Error>>;

const DOWNLOADED: &str = "data/sadie_d1/D1_HRIR_SOFA/D1_48K_24bit_256tap_FIR_SOFA.sofa";

fn main() -> ExitCode {
    let options = match Options::parse(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(why) => {
            eprintln!("error: {why}\nRun `binaural help` to see the options.");
            return ExitCode::from(2);
        }
    };
    let outcome = match options.command {
        Command::Live => live(&options),
        Command::Render => render(&options),
        Command::Inspect => inspect(&options),
        Command::Help => {
            print!("{HELP}");
            Ok(())
        }
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("error: {why}");
            ExitCode::FAILURE
        }
    }
}

fn load_filters(choice: &HrtfChoice, sample_rate: u32) -> Outcome<HrirSet> {
    let file = match choice {
        HrtfChoice::File(path) => path,
        HrtfChoice::Automatic if Path::new(DOWNLOADED).exists() => Path::new(DOWNLOADED),
        other => {
            if *other == HrtfChoice::Automatic {
                println!("Using a calculated head, which cannot tell front from back.");
                println!("For measured ears, run: tools/fetch_hrtf.ps1");
            }
            return Ok(spherical_head(sample_rate));
        }
    };
    println!("Ear filters: {}", file.display());
    Ok(load_sofa(file)?)
}

/// Loads everything and describes the starting situation.
fn prepare(options: &Options, sample_rate: u32) -> Outcome<(Renderer, Scene)> {
    let set = load_filters(&options.hrtf, sample_rate)?;
    let hrtf = Arc::new(PreparedHrtf::new(set, sample_rate)?);
    let mut scene = Scene {
        gain: 10f64.powf(options.gain_db / 20.0) as f32,
        ..Scene::default()
    };
    let mut place = |index: usize, azimuth, elevation, distance| {
        scene.sources[index] = SourceState {
            position: Vec3::from_spherical(azimuth, elevation, distance),
            gain: 1.0,
            active: true,
        };
    };
    let mut clips = Vec::new();
    if options.sources.is_empty() {
        println!("Demo sounds: noise 45 left, melody 60 right, drum behind.");
        clips.extend(demo_clips(sample_rate));
        place(0, 45.0, 0.0, 1.5);
        place(1, -60.0, 20.0, 1.5);
        place(2, 180.0, 0.0, 1.5);
    }
    for (i, source) in options.sources.iter().enumerate() {
        let clip = load_wav(&source.file, sample_rate)
            .map_err(|e| format!("{}: {e}", source.file.display()))?;
        clips.push(clip);
        place(i, source.azimuth, source.elevation, source.distance);
    }
    Ok((Renderer::new(hrtf, clips), scene))
}

fn render(options: &Options) -> Outcome<()> {
    if options.tracker == TrackerKind::OpenTrack {
        return Err("render cannot use opentrack; try --tracker sweep".into());
    }
    let (mut renderer, scene) = prepare(options, options.rate)?;
    let mut tracker: Box<dyn HeadTracker> = match options.tracker {
        TrackerKind::Sweep => Box::new(SWEEP),
        _ => Box::new(ManualHead::default()),
    };
    let mut filter = HeadFilter::new(options.smoothing_ms / 1000.0);
    let block_seconds = BLOCK as f64 / f64::from(options.rate);
    let blocks = (options.seconds.unwrap_or(10.0) / block_seconds).ceil() as usize;

    let mut output = [Vec::new(), Vec::new()];
    let mut ears = [[0.0; BLOCK]; 2];
    let mut limited = 0;
    for block in 0..blocks {
        let time = block as f64 * block_seconds;
        let mut now = scene.orbited(options.orbit * time);
        now.head = filter.update(tracker.poll(time), block_seconds);
        limited += usize::from(renderer.process(&now, &mut ears));
        for (all, ear) in output.iter_mut().zip(&ears) {
            all.extend(ear);
        }
    }
    if let Some(folder) = options.out.parent() {
        std::fs::create_dir_all(folder)?;
    }
    write_wav(&options.out, options.rate, &output[LEFT], &output[RIGHT])
        .map_err(|e| format!("{}: {e}", options.out.display()))?;
    println!("Wrote {}", options.out.display());
    if limited > 0 {
        println!("The limiter turned down {limited} blocks; try a lower --gain.");
    }
    Ok(())
}

const SWEEP: SweepingHead = SweepingHead {
    angle: 60.0,
    period: 6.0,
};

/// What currently turns the head in live mode.
enum Tracker {
    Keyboard(ManualHead),
    OpenTrack(OpenTrackReceiver),
    Sweep(SweepingHead),
}

impl Tracker {
    fn new(options: &Options) -> Outcome<Self> {
        Ok(match options.tracker {
            TrackerKind::Keyboard => Self::Keyboard(ManualHead::default()),
            TrackerKind::Sweep => Self::Sweep(SWEEP),
            TrackerKind::OpenTrack => {
                let address = (options.bind, options.port);
                let receiver = OpenTrackReceiver::bind(address, options.invert)
                    .map_err(|e| format!("cannot listen on port {}: {e}", options.port))?;
                println!("Waiting for OpenTrack on {}", receiver.address()?);
                Self::OpenTrack(receiver)
            }
        })
    }

    fn poll(&mut self, time: f64) -> Option<Quat> {
        match self {
            Self::Keyboard(head) => head.poll(time),
            Self::OpenTrack(receiver) => receiver.poll(time),
            Self::Sweep(sweep) => sweep.poll(time),
        }
    }
}

/// Lets the program see single key presses, and undoes that at the end.
struct RawKeys;

impl RawKeys {
    fn start() -> Option<Self> {
        let usable = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
        (usable && terminal::enable_raw_mode().is_ok()).then_some(Self)
    }
}

impl Drop for RawKeys {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}

fn live(options: &Options) -> Outcome<()> {
    let device = OutputDevice::open_default()?;
    let rate = device.sample_rate();
    println!("Sound device: {rate} Hz, {} channels", device.channels());
    let mut tracker = Tracker::new(options)?;
    let (renderer, base) = prepare(options, rate)?;
    let (player, mut scenes, stats) = BlockPlayer::new(renderer, base);
    let stream = device.start(player)?;
    println!("Playing. Arrows turn, C centres, space pauses, Q quits.");

    let keys = RawKeys::start();
    let mut filter = HeadFilter::new(options.smoothing_ms / 1000.0);
    let start = Instant::now();
    let mut previous = 0.0;
    let mut last_status = f64::NEG_INFINITY;
    let mut orbit = 0.0;
    let mut paused = false;
    let outcome = loop {
        if keys.is_some() {
            match read_keys(&mut tracker, &mut filter, &mut paused) {
                Ok(false) => {}
                Ok(true) => break Ok(()),
                Err(e) => break Err(e.into()),
            }
        }
        let time = start.elapsed().as_secs_f64();
        let elapsed = time - previous;
        previous = time;
        if options.seconds.is_some_and(|limit| time >= limit) {
            break Ok(());
        }
        if stats.failed.load(Relaxed) {
            break Err("the sound device stopped working".into());
        }

        if !paused {
            orbit += options.orbit * elapsed;
        }
        let mut scene = base.orbited(orbit);
        scene.head = filter.update(tracker.poll(time), elapsed);
        if paused {
            scene.sources.iter_mut().for_each(|s| s.active = false);
        }
        scenes.write(scene);

        if keys.is_some() && time - last_status > 0.1 {
            last_status = time;
            show_status(scene.head, &tracker, &stats);
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    drop(keys);
    drop(stream);
    println!();
    print_summary(&tracker, &stats, rate);
    outcome
}

/// Handles waiting key presses. Returns true to quit.
fn read_keys(
    tracker: &mut Tracker,
    filter: &mut HeadFilter,
    paused: &mut bool,
) -> std::io::Result<bool> {
    const STEP: f64 = 5.0;
    while event::poll(Duration::ZERO)? {
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        let mut turn = |yaw, pitch| {
            if let Tracker::Keyboard(head) = tracker {
                head.turn(yaw, pitch);
            }
        };
        match key.code {
            // Raw mode turns Ctrl+C into an ordinary key.
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return Ok(true),
            KeyCode::Char('q') | KeyCode::Esc => return Ok(true),
            KeyCode::Char('c') => filter.recentre(),
            KeyCode::Char(' ') => *paused = !*paused,
            KeyCode::Left => turn(STEP, 0.0),
            KeyCode::Right => turn(-STEP, 0.0),
            KeyCode::Up => turn(0.0, STEP),
            KeyCode::Down => turn(0.0, -STEP),
            _ => {}
        }
    }
    Ok(false)
}

fn show_status(head: Quat, tracker: &Tracker, stats: &PlaybackStats) {
    let (yaw, pitch, roll) = head.to_yaw_pitch_roll();
    let side = |value: f64, positive: &str, negative: &str| {
        let name = if value >= 0.0 { positive } else { negative };
        format!("{:3.0} {name:5}", value.abs())
    };
    let packets = match tracker {
        Tracker::OpenTrack(receiver) => format!(" packets {}", receiver.packet_counts().0),
        _ => String::new(),
    };
    print!(
        "\rfacing {} {} tilt {} dropouts {}{packets}   ",
        side(yaw, "left", "right"),
        side(pitch, "up", "down"),
        side(roll, "right", "left"),
        stats.dropouts.load(Relaxed),
    );
    let _ = std::io::stdout().flush();
}

fn print_summary(tracker: &Tracker, stats: &PlaybackStats, rate: u32) {
    let budget = BLOCK as f64 / f64::from(rate) * 1000.0;
    println!(
        "Played {:.1} s, {} dropouts, {} limited blocks",
        stats.blocks.load(Relaxed) as f64 * budget / 1000.0,
        stats.dropouts.load(Relaxed),
        stats.limited_blocks.load(Relaxed),
    );
    println!(
        "Slowest block: {:.3} ms of the {budget:.3} ms available",
        stats.slowest_block.load(Relaxed) as f64 / 1e6,
    );
    if let Tracker::OpenTrack(receiver) = tracker {
        let (accepted, rejected) = receiver.packet_counts();
        println!("Head tracking: {accepted} packets used, {rejected} rejected");
    }
}

fn inspect(options: &Options) -> Outcome<()> {
    let set = load_filters(&options.hrtf, options.rate)?;
    println!(
        "{} directions, {} samples each at {} Hz",
        set.directions.len(),
        set.taps,
        set.sample_rate
    );
    let rate = set.sample_rate;
    let start = Instant::now();
    let hrtf = PreparedHrtf::new(set, rate)?;
    println!(
        "{} triangles, prepared in {:.2} s\n",
        hrtf.mesh().triangles().len(),
        start.elapsed().as_secs_f64()
    );
    println!("azimuth  left ear ahead by  left ear louder by");
    let mut filters = hrtf.empty_filters();
    for azimuth in (-180..180).step_by(30) {
        let direction = Vec3::from_spherical(f64::from(azimuth), 0.0, 1.0);
        hrtf.filters_for(direction, &mut 0, &mut filters);
        let power = |ear: usize| -> f32 { filters.spectra[ear].iter().map(|c| c.norm_sqr()).sum() };
        println!(
            "{azimuth:7}  {:14.0} us  {:15.1} dB",
            f64::from(filters.delays[RIGHT] - filters.delays[LEFT]) / f64::from(rate) * 1e6,
            10.0 * (power(LEFT) / power(RIGHT)).log10()
        );
    }
    Ok(())
}
