# Diagram: `tests/delay.rs`

[Explanation](../../files/tests/delay.rs.md)

```mermaid
flowchart LR
    sine["Sine wave"] --> part["Delay line or resampler"]
    formula["The same sine, shifted by formula"] --> compare["Compare"]
    part --> compare
```
