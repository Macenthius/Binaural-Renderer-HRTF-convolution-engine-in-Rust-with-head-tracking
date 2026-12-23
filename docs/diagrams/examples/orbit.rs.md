# Diagram: `examples/orbit.rs`

[Explanation](../../files/examples/orbit.rs.md)

```mermaid
flowchart LR
    head["spherical_head"] --> hrtf["PreparedHrtf"]
    hrtf --> renderer["Renderer"]
    clip["Noise bursts"] --> renderer
    scene["Scene, turned a little each block"] --> renderer
    renderer --> wav["out/orbit.wav"]
```
