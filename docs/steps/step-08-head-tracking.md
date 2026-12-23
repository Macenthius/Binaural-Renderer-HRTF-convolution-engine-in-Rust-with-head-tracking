# Step 8: head tracking

**Goal:** sounds that stay in place while you turn.

**Key code:** [`src/tracking/opentrack.rs`](../files/src/tracking/opentrack.rs.md), [`src/tracking/smoothing.rs`](../files/src/tracking/smoothing.rs.md).

## The idea

OpenTrack finds your face in the webcam picture and sends six numbers about 30 times a second. We use the last three: yaw, pitch and roll.

Setup instructions are in the [README](../../README.md#webcam-setup).

## Smoothing

Readings shake a little and arrive in steps. Every 5 ms we move part of the remaining way to the latest one:

```text
part = 1 - exp(-elapsed / time constant)
```

**Example.** With a time constant of 40 ms, 63% of a turn is done after 40 ms and 95% after 120 ms. More smoothing is calmer but later. If the sound follows too late, it no longer seems to stand still.

## Untrusted input

Anything on the computer can send a packet to this port. So the size and the values are checked, and by default the port cannot be reached from other computers.

## Try it without a camera

```powershell
cargo run --release -- live --tracker opentrack
# in a second terminal:
cargo run --example fake_opentrack
```

## Questions

1. Several packets are waiting. Why use only the last?
2. The tracker loses your face. Why is staying put better than returning to the middle?
