# Step 6: moving sounds

**Goal:** put the parts together, without clicks.

**Key code:** [`src/engine/source.rs`](../files/src/engine/source.rs.md), [`src/engine/renderer.rs`](../files/src/engine/renderer.rs.md), [`src/dsp/ramp.rs`](../files/src/dsp/ramp.rs.md).

## The idea

When you move, the filters change up to 375 times a second. Switching suddenly makes a small step in the signal, heard as crackling. So everything changes gradually over one block:

| What | How |
|---|---|
| Filter | both the old and the new one run, and the output fades across |
| Delay | the reading position glides |
| Volume | rises or falls in 128 small steps |

**Distance:** twice as far is half as strong. Closer than 25 cm the volume stops rising, or it would become endless.

## Testing for clicks

"Does it click?" can be measured. A click is a sharp bend in the signal, so the test looks for the sharpest one while the head turns at 720 degrees per second. It then *adds* a click and checks that the method would notice. Without that second part, a test that never fails would look like success.

## Try it

```powershell
cargo run --example orbit
```

Listen to `out/orbit.wav` on headphones.

## Questions

1. Why does a stopped sound have to be processed a little longer?
2. Why does the limiter turn *both* ears down when only one is too loud?
