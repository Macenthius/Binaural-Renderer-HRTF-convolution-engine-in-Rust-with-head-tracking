# Diagram: `tools/reference/generate_fixtures.py`

[Explanation](../../../files/tools/reference/generate_fixtures.py.md)

```mermaid
flowchart LR
    seeds["Fixed random seeds"] --> cases["Test inputs"]
    cases --> scipy["SciPy and NumPy"]
    scipy --> json["tests/fixtures/*.json"]
    cases --> h5py["h5py"]
    h5py --> sofa["tiny.sofa"]
    data["Measured file"] --> sample["Five measurements"]
    sample --> json
```
