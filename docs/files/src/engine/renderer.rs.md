# `src/engine/renderer.rs`

[Diagram](../../../diagrams/src/engine/renderer.rs.md)

**Job:** mix all sounds.

`process` makes one block: clear the output, let each `Voice` add itself, apply the overall volume, limit.

Live playback and file rendering both call it, so what you hear is what the tests check.
