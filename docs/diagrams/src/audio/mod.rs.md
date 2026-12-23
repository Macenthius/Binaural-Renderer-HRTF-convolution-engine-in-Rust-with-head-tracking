# Diagram: `src/audio/mod.rs`

[Explanation](../../../files/src/audio/mod.rs.md)

```mermaid
flowchart LR
    wav["WAV files"] <--> clip["clip"]
    clip --> renderer["Renderer"]
    renderer --> output["output: BlockPlayer"]
    output --> device["Sound device"]
```
