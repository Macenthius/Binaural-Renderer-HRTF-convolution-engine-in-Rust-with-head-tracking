# Diagram: `src/lib.rs`

[Explanation](../../files/src/lib.rs.md)

```mermaid
flowchart LR
    lib["lib.rs"] --> math & dsp & hrtf & engine & tracking & audio & cli
    engine -->|uses| dsp
    engine -->|uses| hrtf
    hrtf -->|uses| dsp
    hrtf -->|uses| math
    tracking -->|uses| math
    audio -->|uses| engine
```
