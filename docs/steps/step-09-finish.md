# Step 9: measuring, and what is next

**Goal:** know how good it is, and where its limits are.

## Speed

`cargo run --release --example block_cost data/sadie_d1/D1_HRIR_SOFA/D1_48K_24bit_256tap_FIR_SOFA.sofa` gave, in microseconds, with 2,667 available:

| Moving sounds | Typical | Slowest, engine alone | Slowest, with interruptions |
|---|---|---|---|
| 1 | 11 | 12 | 846 |
| 4 | 42 | 43 | 582 |
| 16 | 110 | 173 | 5,227 |

The last column looks alarming. An empty loop on the same PC had pauses over 1 ms too, so other programs cause them. The live audio thread has a higher priority than this example and buffers a little, and showed no dropouts in 25 seconds with three sounds. On a busy computer, dropouts remain possible.

## Not tested by a machine

- Does it *sound* right to you?
- Do yaw, pitch and roll have the right signs with your camera and OpenTrack version?

## Ideas

1. **Easy:** add a demo sound in `src/audio/clip.rs`.
2. **Medium:** try other ears. The SADIE II page offers more people; pass a file with `--hrtf`. Which one fits you best?
3. **Medium:** predict the head's movement from its speed, to hide the camera's delay.
4. **Large:** add reflections from walls. Each is another, quieter source at a mirrored position, so much of the engine can be reused.

## Questions

1. Why take the *quickest* of 30 repeats to judge the engine?
2. Which numbers in the README would change on another computer?
