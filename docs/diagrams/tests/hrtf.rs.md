# Diagram: `tests/hrtf.rs`

[Explanation](../../files/tests/hrtf.rs.md)

```mermaid
flowchart TB
    tiny["tiny.sofa"] --> loading["Loading matches h5py"]
    points["Random points"] --> hull["Triangles match SciPy"]
    sadie["Measured set"] --> thin["Remove every tenth"]
    thin --> predict["Predict the removed ones"]
    sadie --> compare["Compare"]
    predict --> compare
```
