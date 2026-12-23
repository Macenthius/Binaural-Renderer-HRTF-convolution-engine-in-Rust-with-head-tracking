# `tests/realtime_safety.rs`

[Diagram](../../diagrams/tests/realtime_safety.rs.md)

**Job:** prove that the audio thread never asks for memory.

The normal memory allocator is replaced by one that ends the program if it is used inside `assert_no_alloc`. All 16 sounds move, jump, stop and restart meanwhile.

It works in debug builds only, which `cargo test` uses. It was tried with a planted allocation and did fail.
