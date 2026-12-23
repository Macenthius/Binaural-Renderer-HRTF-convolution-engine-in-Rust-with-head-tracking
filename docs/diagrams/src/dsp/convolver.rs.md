# Diagram: `src/dsp/convolver.rs`

[Explanation](../../../files/src/dsp/convolver.rs.md)

```mermaid
flowchart LR
    input["New block"] --> pair["Previous + new block"]
    pair -->|FFT| history["Kept spectra, newest first"]
    filter["Filter, cut into blocks"] -->|FFT, once| parts["Filter spectra"]
    history --> multiply["Multiply matching ages, add up"]
    parts --> multiply
    multiply -->|inverse FFT| halves["Two halves"]
    halves -->|second half| output["Output block"]
    halves -->|first half| discard["Thrown away"]
```
