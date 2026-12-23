# Diagram: `src/engine/scene.rs`

[Explanation](../../../files/src/engine/scene.rs.md)

```mermaid
flowchart TB
    scene["Scene"] --> head["head: Quat"]
    scene --> gain["gain"]
    scene --> sources["sources: 16 places"]
    sources --> state["position, gain, active"]
    scene -->|"orbited(degrees)"| moved["Same scene, sounds turned"]
```
