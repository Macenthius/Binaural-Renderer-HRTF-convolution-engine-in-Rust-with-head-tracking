# `src/dsp/resample.rs`

[Diagram](../../../diagrams/src/dsp/resample.rs.md)

**Job:** convert a recording to another sample rate.

Each new sample lies somewhere between old ones and is a weighted sum of its neighbours, as in `delay.rs` but with many more of them, because loading is not in a hurry.

For 44.1 to 48 kHz the positions repeat after 160 samples, so only 160 sets of weights are needed.

- When lowering the rate, frequencies that no longer fit are removed; otherwise they would return as false tones.
- `process_filter` also rescales: a filter with more taps per second needs smaller ones, or it would become louder.
