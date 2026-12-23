# `src/dsp/delay.rs`

[Diagram](../../../diagrams/src/dsp/delay.rs.md)

**Job:** delay a sound by any amount, even 7.3 samples.

The brain hears a difference of about 10 microseconds between the ears: half a sample. So whole-sample delays are too coarse.

To read *between* two samples, 16 neighbours are combined with weights from a sinc curve, the ideal way to fill in between samples. The weights are calculated once for 256 positions; nearby positions are blended.

`read` moves evenly from one delay to another during a block, so movement makes no clicks.

The reader needs samples on both sides of its position, which adds a constant 8 samples (0.17 ms) for both ears alike.
