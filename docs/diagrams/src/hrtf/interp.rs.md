# Diagram: `src/hrtf/interp.rs`

[Explanation](../../../files/src/hrtf/interp.rs.md)

```mermaid
flowchart TB
    start["Last used triangle"] --> weights["Three weights"]
    weights --> inside{"All positive?"}
    inside -->|yes| blend["Blend: corners and weights"]
    inside -->|no| step["Cross the edge of the most negative one"]
    step --> weights
    step -->|1000 steps| all["search_all"]
    all --> blend
```
