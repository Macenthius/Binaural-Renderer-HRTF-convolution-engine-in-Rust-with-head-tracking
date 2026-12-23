# Step 1: loading ears

**Goal:** read measured ear filters.

**Key code:** [`src/hrtf/sofa.rs`](../files/src/hrtf/sofa.rs.md), [`src/hrtf/synthetic.rs`](../files/src/hrtf/synthetic.rs.md).

## The data

The University of York put a dummy head with microphones in its ears in a room, and played test sounds from 8,802 directions. Each measurement is 256 samples for each ear: about 5 ms.

Run `cargo run --release -- inspect` to see two of the clues:

```text
azimuth  left ear ahead by  left ear louder by
      0               3 us             -1.1 dB
     30             258 us             11.2 dB
     90             688 us             15.5 dB
```

## Why this step came first

Everything depends on reading this file, and it was the least certain part. If it had failed, the plan would have changed early and cheaply. The check compares our numbers with those from `h5py`, a well-tested Python library.

## The Rust

- `Result<T, E>` holds either a value or an error. `?` passes an error on to the caller.
- `let &[count, ears, taps] = ... else { ... }` takes a list apart, and handles any other length in the `else`.

## Questions

1. Why keep only one measurement when a direction occurs twice? (Step 5 has the answer.)
2. Why does the loader check that the values are finite?
