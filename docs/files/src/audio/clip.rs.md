# `src/audio/clip.rs`

[Diagram](../../../diagrams/src/audio/clip.rs.md)

**Job:** load, save and invent recordings.

`load_wav` averages all channels into one, since a sound at one point has one signal, and converts it to the device's rate.

`demo_clips` calculates three sounds, so nothing has to be downloaded. Noise bursts are easiest to locate because they contain all frequencies; a pure tone is hardest.
