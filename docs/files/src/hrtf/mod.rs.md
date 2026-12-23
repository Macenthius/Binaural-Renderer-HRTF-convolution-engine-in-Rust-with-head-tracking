# `src/hrtf/mod.rs`

[Diagram](../../../diagrams/src/hrtf/mod.rs.md)

**Job:** hold a loaded set of ear responses (`HrirSet`).

An HRIR is what an ear picks up when a click sounds in one direction. A set has two per direction, left and right. All samples sit in one long list: direction by direction, left then right.

`LEFT` and `RIGHT` name the places 0 and 1, so the order is written down once.
