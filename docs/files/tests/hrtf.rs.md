# `tests/hrtf.rs`

[Diagram](../../diagrams/tests/hrtf.rs.md)

**Job:** check loading, the mesh and the mixing.

- The triangles must match SciPy's.
- The mesh must be closed: a closed surface of triangles has exactly `2 x points - 4` of them.
- For 5,000 random directions, the weights must lead back to that direction.
- **Held-out test:** a tenth of the measured directions is removed and predicted from the rest. The typical error is 0.04 dB in tone and 0.01 samples in timing. The grid is very dense, so sparser data would do worse.
- Delays must change smoothly between neighbours. This guards the fix described in [`min_phase.rs`](../src/dsp/min_phase.rs.md).
