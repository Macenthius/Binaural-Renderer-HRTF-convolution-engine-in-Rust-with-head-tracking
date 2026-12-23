# Diagram: `src/math/mod.rs`

[Explanation](../../../files/src/math/mod.rs.md)

```mermaid
flowchart LR
    mod["math"] --> vec3["Vec3: a place or direction"]
    mod --> quat["Quat: a rotation"]
    quat -->|rotates| vec3
```
