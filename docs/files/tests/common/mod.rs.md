# `tests/common/mod.rs`

[Diagram](../../../diagrams/tests/common/mod.rs.md)

**Job:** helpers for the other tests.

Loading reference answers, comparing numbers, repeatable random numbers, and `lag`, which finds how much later one signal is than another.

`sadie` returns `None` and prints `SKIPPED` if the measured filters were not downloaded.
