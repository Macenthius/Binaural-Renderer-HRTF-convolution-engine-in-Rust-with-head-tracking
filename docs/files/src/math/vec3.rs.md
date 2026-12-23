# `src/math/vec3.rs`

[Diagram](../../../diagrams/src/math/vec3.rs.md)

**Job:** a point or direction in space.

`from_spherical` turns azimuth, elevation and distance into x, y, z; `to_spherical` goes back.

- The **dot product** measures how much two directions agree: 1 for the same, 0 at right angles, -1 for opposite.
- The **cross product** gives a direction at right angles to both inputs. The hull uses it to find which way a triangle faces.

`normalized` returns `None` for a vector of length zero, which has no direction. The compiler then forces callers to decide what to do.
