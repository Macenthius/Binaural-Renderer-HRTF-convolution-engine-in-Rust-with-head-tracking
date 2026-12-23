# Diagram: `src/math/vec3.rs`

[Explanation](../../../files/src/math/vec3.rs.md)

```mermaid
flowchart LR
    angles["Azimuth, elevation, distance"] -->|from_spherical| v["x, y, z"]
    v -->|to_spherical| angles
    v -->|normalized| unit["Length 1, or None"]
    v -->|dot| agree["How much two directions agree"]
    v -->|cross| right["Direction at right angles to both"]
```
