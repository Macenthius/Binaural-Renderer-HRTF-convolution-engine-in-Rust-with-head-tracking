# Diagram: `src/tracking/smoothing.rs`

[Explanation](../../../files/src/tracking/smoothing.rs.md)

```mermaid
flowchart LR
    reading["New reading, or none"] --> latest["Latest reading"]
    latest --> relative["Relative to forward"]
    forward["forward"] --> relative
    relative --> slerp["Go part of the way"]
    slerp --> out["Smoothed head"]
    key["recentre"] -->|latest becomes| forward
```
