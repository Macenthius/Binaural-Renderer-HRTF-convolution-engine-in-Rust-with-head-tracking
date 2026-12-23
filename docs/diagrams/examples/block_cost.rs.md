# Diagram: `examples/block_cost.rs`

[Explanation](../../files/examples/block_cost.rs.md)

```mermaid
flowchart LR
    turn["One turn: 750 blocks"] -->|30 times| times["All times"]
    times --> quick["Quickest of each block"]
    quick --> alone["Engine alone"]
    times --> sorted["Slowest of all"]
    sorted --> real["With interruptions"]
```
