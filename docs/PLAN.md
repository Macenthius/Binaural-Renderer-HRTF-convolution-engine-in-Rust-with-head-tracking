# Plan and decisions

| Choice | Decision |
|---|---|
| Head tracking | Webcam through OpenTrack, plus keyboard and scripted motion |
| Dependencies | Our own signal processing; crates for the FFT, sound device and files |
| Who codes | Claude writes everything; the lessons explain it |
| Scope | Live, several sounds, no room echo, plus WAV output |

**Finished means:** live playback without dropouts, sounds that stay put when the head turns, signal processing that matches SciPy, and one engine for live and file output.

**Out of scope:** room echo, head position, Doppler effect, movement prediction, headphone correction, personal ear filters, a graphical interface.

## Steps

| Step | Result |
|---|---|
| [0](steps/step-00-setup.md) | Project, and how hearing locates sounds |
| [1](steps/step-01-loading-ears.md) | Reading measured ear filters |
| [2](steps/step-02-directions.md) | Directions and rotations |
| [3](steps/step-03-convolution.md) | Fast filtering |
| [4](steps/step-04-time-and-tone.md) | Splitting time from tone |
| [5](steps/step-05-any-direction.md) | Filters for any direction |
| [6](steps/step-06-engine.md) | Moving sounds and the full engine |
| [7](steps/step-07-live.md) | Live sound |
| [8](steps/step-08-head-tracking.md) | Head tracking |
| [9](steps/step-09-finish.md) | Measuring, and what is left to try |

## What changed along the way

- **Our own resampler.** The plan used the `rubato` crate. It is made for streams, while we convert 17,604 very short responses that must not shift in time. `dsp/resample.rs` does that in about 100 lines.
- **Delays are matched below 2 kHz.** Matching all frequencies made neighbouring directions differ by up to 20 samples with the SADIE data. See [step 4](steps/step-04-time-and-tone.md).
- **Our own dropout count.** `cpal` does not report playback gaps on Windows.
- **One control loop** asks the tracker and reads keys. Separate threads were not needed.
- **Added:** `examples/fake_opentrack.rs`, to try tracking without a camera.
