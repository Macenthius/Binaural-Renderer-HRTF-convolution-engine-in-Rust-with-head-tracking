# Diagram: `tests/convolver.rs`

[Explanation](../../files/tests/convolver.rs.md)

```mermaid
flowchart LR
    signal["1024 random samples"] --> ours["Convolver"]
    signal --> scipy["scipy fftconvolve"]
    ours --> compare["Difference below 0.00002"]
    scipy --> compare
```
