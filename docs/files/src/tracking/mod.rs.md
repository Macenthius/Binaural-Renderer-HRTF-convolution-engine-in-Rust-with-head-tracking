# `src/tracking/mod.rs`

[Diagram](../../../diagrams/src/tracking/mod.rs.md)

**Job:** define what a head tracker is.

The trait `HeadTracker` has one method, `poll`: "anything new?". It must not wait. A new kind of tracker only has to implement this.
