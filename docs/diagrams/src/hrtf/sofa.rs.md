# Diagram: `src/hrtf/sofa.rs`

[Explanation](../../../files/src/hrtf/sofa.rs.md)

```mermaid
flowchart TB
    file["SOFA file"] --> open{"Readable HDF5?"}
    open -->|no| read["SofaError::Read"]
    open -->|yes| shapes{"Expected shapes and units?"}
    shapes -->|no| unsupported["SofaError::Unsupported"]
    shapes -->|yes| each["Each measurement"]
    each --> seen{"Direction seen before?"}
    seen -->|yes| skip["Skip"]
    seen -->|no| set["Add to HrirSet"]
```
