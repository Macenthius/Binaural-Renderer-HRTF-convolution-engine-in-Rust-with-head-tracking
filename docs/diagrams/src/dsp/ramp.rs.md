# Diagram: `src/dsp/ramp.rs`

[Explanation](../../../files/src/dsp/ramp.rs.md)

```mermaid
flowchart LR
    target["Target volume"] --> ramp["Ramp: 128 small steps"]
    ramp --> block["Block, multiplied"]
    old["Old filter's output"] --> fade["crossfade"]
    new["New filter's output"] --> fade
    fade -->|added to| out["Ear signal"]
```
