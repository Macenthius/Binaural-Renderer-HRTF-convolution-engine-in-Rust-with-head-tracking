# Diagram: `src/dsp/resample.rs`

[Explanation](../../../files/src/dsp/resample.rs.md)

```mermaid
flowchart LR
    rates["Old and new rate"] --> ratio["Smallest whole-number ratio"]
    ratio --> table["One set of weights per position"]
    input["Old samples"] --> sum["Weighted sum around each new position"]
    table --> sum
    sum --> output["New samples"]
    output -->|"filters only: rescale"| filter["New filter"]
```
