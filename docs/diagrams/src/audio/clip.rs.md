# Diagram: `src/audio/clip.rs`

[Explanation](../../../files/src/audio/clip.rs.md)

```mermaid
flowchart LR
    file["WAV file"] --> samples["Samples as -1 to 1"]
    samples --> mono["Average the channels"]
    mono --> rate["Convert the rate"]
    rate --> clip["Shared recording"]
    demo["demo_clips"] --> clip
    ears["Ear signals"] -->|write_wav| out["24-bit WAV"]
```
