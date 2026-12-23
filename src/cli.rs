//! Understands the command line.

use std::net::IpAddr;
use std::path::PathBuf;

pub const HELP: &str = "\
Places sounds around you on headphones and keeps them there as you turn.

Usage: binaural <command> [options]

Commands:
  live      Play through the default sound device
  render    Write a WAV file instead
  inspect   Show what a set of ear filters contains

Options for every command:
  --hrtf <file.sofa|synthetic>  Ear filters. Default: the downloaded SADIE II
                                set if present, else a calculated head

Options for live and render:
  --source <file.wav@azimuth,elevation,distance>
                         Add a sound (up to 16). Degrees, left and up are
                         positive; metres. Default: three demo sounds
  --tracker <keyboard|opentrack|sweep>
                         What turns the head. Default: keyboard
  --orbit <degrees>      Move all sounds around you, this far each second
  --gain <decibels>      Overall volume. Default: -12
  --smoothing <ms>       Steadiness of head movement. Default: 40
  --seconds <number>     Stop after this long. Default for render: 10

Options for live with --tracker opentrack:
  --bind <address>       Address to listen on. Default: 127.0.0.1
  --port <number>        Default: 4242
  --invert <axes>        Reverse axes, for example: yaw or yaw,roll

Options for render:
  --out <file.wav>       Default: out/render.wav
  --rate <hertz>         Default: 48000

Keys while live: arrows turn the head (keyboard tracker), C makes the current
direction forward, space pauses, Q quits.
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Live,
    Render,
    Inspect,
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackerKind {
    Keyboard,
    OpenTrack,
    Sweep,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HrtfChoice {
    /// The downloaded file if it is there, else the calculated head.
    Automatic,
    Synthetic,
    File(PathBuf),
}

/// A sound file and where to put it.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceOption {
    pub file: PathBuf,
    pub azimuth: f64,
    pub elevation: f64,
    pub distance: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub command: Command,
    pub hrtf: HrtfChoice,
    pub sources: Vec<SourceOption>,
    pub tracker: TrackerKind,
    /// Degrees per second.
    pub orbit: f64,
    pub gain_db: f64,
    pub smoothing_ms: f64,
    pub seconds: Option<f64>,
    pub bind: IpAddr,
    pub port: u16,
    /// Yaw, pitch, roll.
    pub invert: [bool; 3],
    pub out: PathBuf,
    pub rate: u32,
}

impl Options {
    /// Reads the arguments that follow the program's name.
    pub fn parse(arguments: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut arguments = arguments.into_iter();
        let command = match arguments.next().as_deref() {
            Some("live") => Command::Live,
            Some("render") => Command::Render,
            Some("inspect") => Command::Inspect,
            None | Some("help" | "--help" | "-h") => Command::Help,
            Some(other) => return Err(format!("unknown command {other:?}")),
        };
        let mut options = Self {
            command,
            hrtf: HrtfChoice::Automatic,
            sources: Vec::new(),
            tracker: TrackerKind::Keyboard,
            orbit: 0.0,
            gain_db: -12.0,
            smoothing_ms: 40.0,
            seconds: None,
            bind: IpAddr::from([127, 0, 0, 1]),
            port: 4242,
            invert: [false; 3],
            out: PathBuf::from("out/render.wav"),
            rate: 48_000,
        };
        while let Some(name) = arguments.next() {
            if name == "--help" || name == "-h" {
                options.command = Command::Help;
                return Ok(options);
            }
            let value = arguments
                .next()
                .ok_or_else(|| format!("{name} needs a value"))?;
            options.set(&name, &value)?;
        }
        Ok(options)
    }

    fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        let wrong = || format!("{name} cannot be {value:?}");
        let number = |lowest: f64, highest: f64| -> Result<f64, String> {
            let parsed: f64 = value.parse().map_err(|_| wrong())?;
            if (lowest..=highest).contains(&parsed) {
                Ok(parsed)
            } else {
                Err(format!("{name} must be from {lowest} to {highest}"))
            }
        };
        match name {
            "--hrtf" if value == "synthetic" => self.hrtf = HrtfChoice::Synthetic,
            "--hrtf" => self.hrtf = HrtfChoice::File(value.into()),
            "--source" => {
                if self.sources.len() == crate::engine::MAX_SOURCES {
                    return Err("too many sounds".to_owned());
                }
                self.sources.push(parse_source(value).ok_or_else(wrong)?);
            }
            "--tracker" => {
                self.tracker = match value {
                    "keyboard" => TrackerKind::Keyboard,
                    "opentrack" => TrackerKind::OpenTrack,
                    "sweep" => TrackerKind::Sweep,
                    _ => return Err(wrong()),
                }
            }
            "--orbit" => self.orbit = number(-3600.0, 3600.0)?,
            "--gain" => self.gain_db = number(-100.0, 20.0)?,
            "--smoothing" => self.smoothing_ms = number(0.0, 5000.0)?,
            "--seconds" => self.seconds = Some(number(0.0, 86_400.0)?),
            "--bind" => self.bind = value.parse().map_err(|_| wrong())?,
            "--port" => self.port = value.parse().map_err(|_| wrong())?,
            "--invert" => {
                for axis in value.split(',') {
                    let index = ["yaw", "pitch", "roll"].iter().position(|a| *a == axis);
                    self.invert[index.ok_or_else(wrong)?] = true;
                }
            }
            "--out" => self.out = value.into(),
            "--rate" => self.rate = number(8000.0, 192_000.0)? as u32,
            _ => return Err(format!("unknown option {name:?}")),
        }
        Ok(())
    }
}

/// Splits `file.wav@azimuth,elevation,distance`. The last `@` counts, so file
/// names may contain others.
fn parse_source(text: &str) -> Option<SourceOption> {
    let (file, place) = text.rsplit_once('@')?;
    let numbers: Vec<f64> = place
        .split(',')
        .map(|n| n.trim().parse().ok().filter(|v: &f64| v.is_finite()))
        .collect::<Option<_>>()?;
    let [azimuth, elevation, distance] = numbers[..] else {
        return None;
    };
    (!file.is_empty() && distance >= 0.0).then(|| SourceOption {
        file: file.into(),
        azimuth,
        elevation,
        distance,
    })
}
