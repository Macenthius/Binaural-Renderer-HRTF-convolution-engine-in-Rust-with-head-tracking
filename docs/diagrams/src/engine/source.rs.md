# Diagram: `src/engine/source.rs`

[Explanation](../../../files/src/engine/source.rs.md)

```mermaid
flowchart TB
    clip["Recording"] --> gain["Volume and distance"]
    gain --> line["DelayLine"]
    position["Position"] --> relative["Direction as the head sees it"]
    head["Head"] --> relative
    relative --> moved{"Changed?"}
    moved -->|yes| new["Get new filters"]
    line -->|"left and right delay"| old_c["Old filter"]
    line --> new_c["New filter"]
    new --> new_c
    old_c --> fade["Crossfade"]
    new_c --> fade
    fade --> ears["Added to both ears"]
```
