# Diagram: `src/hrtf/prepared.rs`

[Explanation](../../../files/src/hrtf/prepared.rs.md)

```mermaid
flowchart TB
    subgraph once["Once: new"]
        set["HrirSet"] --> resample["Convert the rate"]
        resample --> split["Split into delay and filter"]
        split --> spectra["Filter spectra"]
        split --> delays["Delays"]
        set --> mesh["SphereMesh"]
    end
    subgraph often["Each block: filters_for"]
        direction["Direction"] --> locate["Three corners and weights"]
        locate --> mix["Weighted sum"]
    end
    mesh --> locate
    spectra --> mix
    delays --> mix
    mix --> ears["EarFilters"]
```
