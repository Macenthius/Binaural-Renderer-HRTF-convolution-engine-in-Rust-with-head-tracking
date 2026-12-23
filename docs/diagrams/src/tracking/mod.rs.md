# Diagram: `src/tracking/mod.rs`

[Explanation](../../../files/src/tracking/mod.rs.md)

```mermaid
flowchart LR
    trait["HeadTracker::poll"]
    open["OpenTrackReceiver"] -->|implements| trait
    sweep["SweepingHead"] -->|implements| trait
    manual["ManualHead"] -->|implements| trait
    trait --> filter["HeadFilter"]
    filter --> scene["Scene.head"]
```
