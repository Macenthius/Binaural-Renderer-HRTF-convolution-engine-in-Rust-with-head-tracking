# Diagram: `src/hrtf/hull.rs`

[Explanation](../../../files/src/hrtf/hull.rs.md)

```mermaid
flowchart TB
    nudge["Nudge points, shuffle"] --> four["Start with four points"]
    four --> next["Next point"]
    next --> see["Remove the faces it sees"]
    see --> rim["Join it to the rim"]
    rim --> next
    next -->|none left| around{"Listener inside?"}
    around -->|no| error["HullError::NotSurrounding"]
    around -->|yes| connect["Find each triangle's neighbours"]
```
