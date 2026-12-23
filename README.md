# Binaural Renderer

Places sounds around you on headphones, and keeps them in place when you turn your head. Written in Rust.

Your ears locate sounds through small differences in timing, loudness and tone. This engine adds those differences to ordinary recordings, using filters measured on a real dummy head (HRTFs). Head tracking works with a webcam, through the free program OpenTrack.

## Start

Use headphones. Loudspeakers mix the two ear signals and spoil the effect.

```powershell
tools/fetch_hrtf.ps1          # once: 38 MB of measured ear filters
cargo run --release -- live
```

If Windows blocks the script, use `powershell -ExecutionPolicy Bypass -File tools/fetch_hrtf.ps1`. Without the download, a calculated head is used, which cannot tell front from back.

Three demo sounds play. **Arrow keys** turn your head, **C** makes the current direction forward, **space** pauses, **Q** quits.

## More

```powershell
# Your own recordings: azimuth, elevation, distance. Left and up are positive.
cargo run --release -- live --source voice.wav@45,0,1.5 --source rain.wav@-90,30,3

# Head tracking with a webcam
cargo run --release -- live --tracker opentrack

# Write a file instead; the sounds circle you
cargo run --release -- render --orbit 45 --out out/circle.wav

# All options
cargo run --release -- help
```

### Webcam setup

1. Install [OpenTrack](https://github.com/opentrack/opentrack/releases).
2. As **Input**, choose a face tracker, such as *neuralnet tracker*.
3. As **Output**, choose *UDP over network*. In its settings enter address `127.0.0.1` and port `4242`.
4. Press Start in OpenTrack, then run the command above.
5. Look at the screen and press **C**.
6. Turn your head left. The status line should say `left`. If it says `right`, add `--invert yaw`. Check `pitch` (up) and `roll` (tilt right) the same way, and combine them if needed: `--invert yaw,roll`.

OpenTrack can exaggerate movements, which is useful in games. In its **Mapping** window, check that the curves are straight and that 30 degrees stays 30 degrees. Otherwise the sounds move when you turn.

To try it without a camera, run `cargo run --example fake_opentrack` in a second terminal.

## How well it works

Measured on the development PC, at 48 kHz with the SADIE II filters:

| What | Result |
|---|---|
| Time per 2.67 ms block, 16 moving sounds | at most 0.17 ms for the engine alone |
| Live playback, three sounds, 25 s with simulated head tracking | no dropouts detected |
| Predicting measurements left out of the set | typically 0.04 dB and 0.01 samples off |
| Loading and preparing 8,802 directions | under 1 s, plus reading the file |

Not verified by the tests: how convincing it *sounds*, and OpenTrack with a real webcam. Both need a person.

## Limits

- Everyone's ears differ. With a dummy head's ears, sounds may seem too close, or front and back may swap. Turning your head helps.
- No room echo, so sounds can seem to be near or inside your head.
- Only the head's rotation counts, not its position.
- Webcams add delay. If sounds seem dragged along, lower `--smoothing`.

## Tests

```powershell
cargo test
```

Reference answers come from SciPy and are saved in `tests/fixtures`. Tests of the measured filters are skipped if those are not downloaded. To create the answers again, install [uv](https://docs.astral.sh/uv/) and run:

```powershell
uv run --project tools/reference python tools/reference/generate_fixtures.py
```

## Where to look

| Document | What it holds |
|---|---|
| [docs/steps/](docs/steps/) | One lesson per step. **Start here:** [step 0](docs/steps/step-00-setup.md) |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | The whole project, with its diagram |
| [docs/files/](docs/files/) | An explanation of each code file |
| [docs/diagrams/](docs/diagrams/) | A diagram of each code file |
| [docs/PLAN.md](docs/PLAN.md) | Design decisions, and what changed |
| [docs/SOURCES.md](docs/SOURCES.md) | Where facts and data come from |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | Short definitions |

The ear filters are from the [SADIE II Database](https://zenodo.org/records/12092466) by Cal Armstrong, Lewis Thresh and Gavin Kearney, University of York, under the Apache License 2.0. They are not part of this folder's code.
