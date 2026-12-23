# `tools/reference/generate_fixtures.py`

[Diagram](../../../diagrams/tools/reference/generate_fixtures.py.md)

**Job:** ask SciPy, NumPy and h5py for the right answers.

The answers are saved in `tests/fixtures`, so the tests need no Python. Run it again only to change the test cases. Numbers are rounded to 32 bits first, so both languages start from equal values.

`tiny_sofa` writes a small file with compression, extra delays and a repeated direction.
