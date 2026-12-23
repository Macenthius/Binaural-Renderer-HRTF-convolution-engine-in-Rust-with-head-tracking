# `src/engine/source.rs`

[Diagram](../../../diagrams/src/engine/source.rs.md)

**Job:** take one sound to both ears.

For each block, a `Voice`:

1. reads the next part of its recording and applies the volume, which falls with distance;
2. turns the sound's direction into the head's view: `head.inverse().rotate(position)`;
3. asks for new filters, but only if that direction changed;
4. delays and filters the sound once per ear. While moving, it runs the old and the new filter and crossfades.

A stopped sound continues until its last echo has left the filters, then costs nothing. A sound exactly at the listener has no direction, so the last one is kept.
