# Diagram: `src/dsp/delay.rs`

[Explanation](../../../files/src/dsp/delay.rs.md)

```mermaid
flowchart LR
    input["Input block"] -->|write| ring["Ring of recent samples"]
    delay["Delay, from and to"] --> split["Whole part + fraction"]
    split -->|whole| place["Where to read"]
    split -->|fraction| weights["16 weights from the table"]
    ring --> place
    place --> sum["Weighted sum"]
    weights --> sum
    sum --> output["Delayed block"]
```
