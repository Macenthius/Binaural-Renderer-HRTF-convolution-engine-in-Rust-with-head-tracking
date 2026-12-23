# Diagram: `tests/math.rs`

[Explanation](../../files/tests/math.rs.md)

```mermaid
flowchart LR
    scipy["SciPy answers"] --> compare["Compare"]
    ours["Quat"] --> compare
    hand["Hand-made cases"] --> signs["Signs and axes"]
```
