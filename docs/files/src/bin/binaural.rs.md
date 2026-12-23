# `src/bin/binaural.rs`

[Diagram](../../../diagrams/src/bin/binaural.rs.md)

**Job:** the program itself: `live`, `render` and `inspect`.

- **`prepare`** loads the ear filters and recordings, and builds the starting `Scene`.
- **`render`** steps through time one block at a time and saves the result. Time is counted in blocks, not read from a clock, so the same options always give the same file.
- **`live`** starts the sound device, then loops every 5 ms: read keys, ask the tracker, smooth, publish a new `Scene`. The sound itself is made on another thread, by `BlockPlayer`.
- **`inspect`** prints the timing and loudness differences between the ears.

`RawKeys` switches the terminal to single key presses. Because it implements `Drop`, the terminal is restored however the function ends.
