# `src/hrtf/sofa.rs`

[Diagram](../../../diagrams/src/hrtf/sofa.rs.md)

**Job:** read measured ear filters from a SOFA file.

SOFA is the standard format for this data, and is an HDF5 file inside. Four things are read: the responses, their extra delays, the directions and the sample rate.

Each shape is checked before use, so a file of another kind gives a clear error, not nonsense. Handled along the way:

- Positions may be angles or coordinates.
- One row of delays may apply to all measurements.
- The same direction may occur twice, typically straight up; the first is kept, because the mesh needs distinct points.
- The right ear may come first; the ear positions tell.
