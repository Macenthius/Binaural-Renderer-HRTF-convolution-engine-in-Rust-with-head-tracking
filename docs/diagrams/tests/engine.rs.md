# Diagram: `tests/engine.rs`

[Explanation](../../files/tests/engine.rs.md)

```mermaid
flowchart LR
    scene["Scene for each block"] --> render["Renderer"]
    render --> sides["Correct side first and louder"]
    render --> equal["Head turn = opposite sound turn"]
    render --> smooth["No clicks"]
    render --> player["BlockPlayer: any buffer size"]
```
