# `src/dsp/ramp.rs`

[Diagram](../../../diagrams/src/dsp/ramp.rs.md)

**Job:** change things gradually.

A sudden step in a signal is heard as a click. `Ramp` moves a volume evenly to its target over one block. `crossfade` fades from one signal to another and *adds* the result, because the output already holds other sounds.
