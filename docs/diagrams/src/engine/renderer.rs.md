# Diagram: `src/engine/renderer.rs`

[Explanation](../../../files/src/engine/renderer.rs.md)

```mermaid
flowchart LR
    scene["Scene"] --> voices["Each Voice adds itself"]
    voices --> gain["Overall volume"]
    gain --> limiter["Limiter"]
    limiter --> ears["Left and right block"]
```
