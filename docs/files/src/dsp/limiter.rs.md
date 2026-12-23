# `src/dsp/limiter.rs`

[Diagram](../../../diagrams/src/dsp/limiter.rs.md)

**Job:** keep the output safe for ears.

If a sample would go above the ceiling, both channels are turned down at once by the same factor, so the sound does not shift sideways. The volume then recovers over about 0.1 seconds.

A value that is not a number becomes silence.
