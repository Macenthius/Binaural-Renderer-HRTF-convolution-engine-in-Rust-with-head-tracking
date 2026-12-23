# `tests/engine.rs`

[Diagram](../../diagrams/tests/engine.rs.md)

**Job:** check what the listener would hear.

The most important ones:

- A sound on the left reaches the left ear first and loudest.
- Turning the head 30 degrees towards a sound equals having it in front.
- Turning at 720 degrees per second makes no clicks. The test also plants a click and checks that it would be noticed.
- Every device buffer size gives exactly the same sound.
