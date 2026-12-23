# `src/audio/output.rs`

[Diagram](../../../diagrams/src/audio/output.rs.md)

**Job:** play through the sound device.

The device calls `BlockPlayer::fill` whenever it needs samples, on a thread of its own with a strict deadline. A late answer is a gap in the sound. So `fill` never requests memory, locks, or prints.

- The device asks for any number of samples; leftovers of a block are kept for the next call.
- Scenes arrive through a *triple buffer*: one copy being written, one being read, one in between. Neither side ever waits.
- `PlaybackStats` uses atomics, numbers that two threads can share safely.

**Dropouts** are counted here. On Windows the `cpal` crate reports gaps only for recording, so its count would always be 0. Instead: a device buffer lasts a known time, and if the next refill comes later than that, it ran dry. This finds certain gaps; a borderline one could be missed.
