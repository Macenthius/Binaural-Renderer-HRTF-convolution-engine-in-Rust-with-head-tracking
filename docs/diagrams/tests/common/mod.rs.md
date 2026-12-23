# Diagram: `tests/common/mod.rs`

[Explanation](../../../files/tests/common/mod.rs.md)

```mermaid
flowchart LR
    json["fixtures/*.json"] --> load["load_fixture"]
    data["data/, if downloaded"] --> sadie["sadie"]
    load --> tests["All tests"]
    sadie --> tests
    helpers["assert_close, energy, lag, Random"] --> tests
```
