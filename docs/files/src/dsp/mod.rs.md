# `src/dsp/mod.rs`

[Diagram](../../../diagrams/src/dsp/mod.rs.md)

**Job:** gather the signal processing parts and fix the block size.

Sound is processed 128 samples at a time (`BLOCK`), which lasts 2.7 ms at 48 kHz. Smaller blocks react sooner but cost more. The transform covers two blocks (`FFT_SIZE`), and `BINS` is the number of frequencies it returns.

Nothing in this folder knows about ears or directions, so each part can be tested alone.
