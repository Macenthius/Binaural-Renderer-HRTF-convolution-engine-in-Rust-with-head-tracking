# `src/engine/scene.rs`

[Diagram](../../../diagrams/src/engine/scene.rs.md)

**Job:** describe the situation at one moment.

A `Scene` holds the head's direction, the overall volume and up to 16 sounds. It has a fixed size and is `Copy`, so handing it to the audio thread needs no memory request.

Positions are in *room* coordinates. Turning the head changes only `head`.
