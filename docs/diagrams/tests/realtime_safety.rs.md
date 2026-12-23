# Diagram: `tests/realtime_safety.rs`

[Explanation](../../files/tests/realtime_safety.rs.md)

```mermaid
flowchart LR
    checker["Checking allocator"] --> guard["assert_no_alloc"]
    guard --> fill["BlockPlayer::fill, 600 times"]
    fill -->|memory requested| abort["Test program ends"]
    fill -->|never| pass["Pass"]
```
