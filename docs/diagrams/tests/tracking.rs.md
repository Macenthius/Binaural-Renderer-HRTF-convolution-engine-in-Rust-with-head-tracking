# Diagram: `tests/tracking.rs`

[Explanation](../../files/tests/tracking.rs.md)

```mermaid
flowchart LR
    sender["Test socket"] -->|good and broken packets| receiver["OpenTrackReceiver"]
    receiver --> angles["Expected angles"]
    receiver --> counts["Expected counts"]
    filter["HeadFilter"] --> speed["63% after one time constant"]
    words["Command lines"] --> options["Options or an error"]
```
