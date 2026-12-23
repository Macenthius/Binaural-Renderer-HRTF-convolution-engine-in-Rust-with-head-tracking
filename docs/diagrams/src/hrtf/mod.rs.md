# Diagram: `src/hrtf/mod.rs`

[Explanation](../../../files/src/hrtf/mod.rs.md)

```mermaid
flowchart LR
    sofa["sofa: measured"] --> set["HrirSet"]
    synthetic["synthetic: calculated"] --> set
    set --> prepared["prepared: PreparedHrtf"]
    hull["hull: triangles"] --> interp["interp: which three, how much"]
    interp --> prepared
    prepared --> engine["engine"]
```
