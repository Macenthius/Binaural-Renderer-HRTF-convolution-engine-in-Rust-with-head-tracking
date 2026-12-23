# Diagram: `src/engine/mod.rs`

[Explanation](../../../files/src/engine/mod.rs.md)

```mermaid
flowchart LR
    scene["Scene"] --> renderer["Renderer"]
    renderer -->|one per sound| voice["Voice, in source.rs"]
    voice --> renderer
    renderer --> ears["Two ear signals"]
```
