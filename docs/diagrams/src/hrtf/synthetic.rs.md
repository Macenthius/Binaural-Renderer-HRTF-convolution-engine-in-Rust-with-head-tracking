# Diagram: `src/hrtf/synthetic.rs`

[Explanation](../../../files/src/hrtf/synthetic.rs.md)

```mermaid
flowchart LR
    spiral["1000 directions on a spiral"] --> angle["Angle between sound and ear"]
    angle --> path["Woodworth: arrival time"]
    angle --> shadow["Brown and Duda: head shadow"]
    path --> pulse["Click at that time"]
    pulse --> filter["Shadow filter"]
    shadow --> filter
    filter --> set["HrirSet"]
```
