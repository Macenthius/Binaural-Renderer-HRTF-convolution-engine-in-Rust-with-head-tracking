# Diagram: `src/audio/output.rs`

[Explanation](../../../files/src/audio/output.rs.md)

```mermaid
flowchart TB
    device["Device needs samples"] --> left{"Block used up?"}
    left -->|yes| newest["Read the newest Scene"]
    newest --> render["Renderer::process"]
    render --> copy["Copy to the device"]
    left -->|no| copy
    copy --> late{"Later than the buffer lasts?"}
    late -->|yes| count["Count a dropout"]
    late -->|no| done["Done"]
```
