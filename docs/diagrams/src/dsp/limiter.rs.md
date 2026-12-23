# Diagram: `src/dsp/limiter.rs`

[Explanation](../../../files/src/dsp/limiter.rs.md)

```mermaid
flowchart LR
    sample["Left and right sample"] --> finite{"Real numbers?"}
    finite -->|no| silence["Silence"]
    finite -->|yes| recover["Volume recovers a little"]
    recover --> loud{"Above the ceiling?"}
    loud -->|yes| down["Turn both down"]
    loud -->|no| out["Output"]
    down --> out
```
