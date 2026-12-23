# Diagram: `tests/min_phase.rs`

[Explanation](../../files/tests/min_phase.rs.md)

```mermaid
flowchart LR
    response["Random response"] --> ours["MinimumPhase"]
    response --> long["NumPy, very long transform"]
    ours --> compare["Compare"]
    long --> compare
    shift["Shift by 23"] --> delay["Expect delay 23"]
```
