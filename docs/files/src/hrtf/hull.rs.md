# `src/hrtf/hull.rs`

[Diagram](../../../diagrams/src/hrtf/hull.rs.md)

**Job:** connect the measured directions into triangles.

Imagine shrink-wrapping the points: the flat faces of the wrapping are the triangles. This shape is the *convex hull*.

It starts from four points and adds the others one at a time. A new point removes every face it can "see" and is joined to the rim of the hole.

**Points in one plane.** Measurement grids have many squares whose four corners are level, so either diagonal is right. Rounding could pick half of each and tear the surface. Moving each point by about a millionth settles it. Only the triangles come from the moved points; the mixing uses the true directions.

If the directions do not surround the listener there is no closed mesh, and an error says so.
