# Diagram: `src/dsp/mod.rs`

[Explanation](../../../files/src/dsp/mod.rs.md)

```mermaid
flowchart LR
    subgraph playing["While playing"]
        ramp["ramp"] --> delay["delay"] --> convolver["convolver"] --> limiter["limiter"]
    end
    subgraph loading["While loading"]
        resample["resample"] --> min_phase["min_phase"]
    end
    loading -->|filters and delays| playing
```
