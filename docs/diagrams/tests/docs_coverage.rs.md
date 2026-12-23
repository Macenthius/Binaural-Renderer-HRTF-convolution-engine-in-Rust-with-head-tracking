# Diagram: `tests/docs_coverage.rs`

[Explanation](../../files/tests/docs_coverage.rs.md)

```mermaid
flowchart LR
    code["Code files"] --> compare["Compare names"]
    files["docs/files"] --> compare
    diagrams["docs/diagrams"] --> compare
    compare -->|difference| fail["List the problems"]
```
