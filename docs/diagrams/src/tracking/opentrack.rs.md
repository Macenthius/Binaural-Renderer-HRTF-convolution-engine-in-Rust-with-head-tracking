# Diagram: `src/tracking/opentrack.rs`

[Explanation](../../../files/src/tracking/opentrack.rs.md)

```mermaid
flowchart LR
    camera["Webcam"] --> app["OpenTrack"]
    app -->|"48 bytes over UDP"| socket["Socket"]
    socket --> valid{"48 bytes, sensible angles?"}
    valid -->|no| count["Count as rejected"]
    valid -->|yes| newest["Keep the newest"]
    newest --> signs["Reverse chosen axes"]
    signs --> quat["Quat"]
```
