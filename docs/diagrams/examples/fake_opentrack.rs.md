# Diagram: `examples/fake_opentrack.rs`

[Explanation](../../files/examples/fake_opentrack.rs.md)

```mermaid
flowchart LR
    time["Time"] --> pose["Yaw and pitch from sine waves"]
    pose --> packet["48 bytes"]
    packet -->|UDP| live["binaural live --tracker opentrack"]
```
