# `tests/convolver.rs`

[Diagram](../../diagrams/tests/convolver.rs.md)

**Job:** check fast filtering against SciPy.

Filter lengths around the block size (1, 100, 128, 129, 256, 300, 700) catch errors at the boundaries.
