# `src/cli.rs`

[Diagram](../../diagrams/src/cli.rs.md)

**Job:** turn the words typed after `binaural` into an `Options` value.

`Options::parse` reads the command, then pairs of name and value. Anything unknown, missing or out of range becomes an error message instead of a guess. Numbers are range-checked, which also rejects `NaN`.

A sound is written `file.wav@azimuth,elevation,distance`. The split happens at the *last* `@`, so file names may contain one.

It lives in the library, not in the program, so that the tests can reach it.
