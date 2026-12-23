# Diagram: `tools/fetch_hrtf.ps1`

[Explanation](../../files/tools/fetch_hrtf.ps1.md)

```mermaid
flowchart LR
    have{"Already downloaded?"} -->|no| get["Download 38 MB"]
    have -->|yes| check{"Checksum right?"}
    get --> check
    check -->|no| stop["Stop with an error"]
    check -->|yes| unpack["Unpack to data/sadie_d1"]
```
