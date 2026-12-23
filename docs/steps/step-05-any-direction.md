# Step 5: filters for any direction

**Goal:** fill the gaps between the measured directions.

**Key code:** [`src/hrtf/hull.rs`](../files/src/hrtf/hull.rs.md), [`src/hrtf/interp.rs`](../files/src/hrtf/interp.rs.md), [`src/hrtf/prepared.rs`](../files/src/hrtf/prepared.rs.md).

## The maths

The measured directions are points on a ball. Join them into triangles, and every direction falls inside one. Its three corners are mixed by *barycentric weights*, which add up to 1:

| Where in the triangle | Weights |
|---|---|
| exactly on corner A | 1, 0, 0 |
| halfway between A and B | 0.5, 0.5, 0 |
| in the middle | about 1/3 each |

Moving across an edge, the weight of the corner left behind has already reached 0. So the mix changes without a jump.

### Finding the triangle

A negative weight means "you are beyond this edge". So walk through that edge and look again. Starting from the last answer, this usually takes a step or two.

## Does it work?

Remove a tenth of the measurements, predict them from their neighbours, and compare: typically 0.04 dB and 0.01 samples off. This is much stronger evidence than checking only points that were given.

## Practice

Run `cargo test --test hrtf -- --nocapture` and find the measured errors in the output. Then change the test to leave out every *second* direction. What happens to the errors?

## Questions

1. Why would two measurements in the same direction break the triangles?
2. Why are the points moved by a millionth before building the hull?
