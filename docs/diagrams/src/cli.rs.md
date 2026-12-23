# Diagram: `src/cli.rs`

[Explanation](../../files/src/cli.rs.md)

```mermaid
flowchart LR
    words["Typed words"] --> command{"Known command?"}
    command -->|no| error["Error message"]
    command -->|yes| pair["Next name and value"]
    pair --> check{"Valid?"}
    check -->|no| error
    check -->|yes| store["Store in Options"]
    store --> pair
    pair -->|none left| done["Options"]
```
