# `src/hrtf/interp.rs`

[Diagram](../../../diagrams/src/hrtf/interp.rs.md)

**Job:** find the three measurements around a direction and how much of each to use.

Each direction passes through one triangle. The weights say how to reach that direction from its three corners. They are all positive only *inside* the triangle; a negative one tells which edge the direction lies beyond.

That gives a quick search: start at the last triangle, step across the edge with the most negative weight, and repeat. A moving head needs a step or two. With 17,600 triangles even a jump to the other side was measured below 10 microseconds. If the walk ever got lost, `search_all` checks every triangle.
