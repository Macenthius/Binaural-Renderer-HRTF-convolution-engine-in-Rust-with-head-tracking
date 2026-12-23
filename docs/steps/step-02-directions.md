# Step 2: directions and rotations

**Goal:** know where a sound is, seen from a turned head.

**Key code:** [`src/math/vec3.rs`](../files/src/math/vec3.rs.md), [`src/math/quat.rs`](../files/src/math/quat.rs.md).

## The maths

x points forward, y left, z up. A direction is an arrow of length 1.

Let `q` be the head's rotation. It answers: "the nose points along x *for the head*; where is that in the room?" We need the opposite: "the sound is there in the room; where is it for the head?" So we use the inverse:

```text
direction for the ears = inverse(q) applied to the position in the room
```

**Example.** A sound is 30 degrees to the left. You turn 30 degrees to the left. For your head it is now straight ahead: 30 - 30 = 0.

### Why not simply subtract angles?

That works for turning alone. Once you also nod or tilt, the angles affect each other. Quaternions handle all of it with one multiplication.

## The Rust

Implementing the trait `Mul` makes `a * b` work for our own types.

## Questions

1. You look 60 degrees left. Where is a sound that was straight ahead?
2. `a * b` and `b * a` differ. Try it with a book: turn it, then tip it; then the other way round.
