# Step 0: setup, and how you hear direction

**Goal:** know what the engine has to imitate.

## The idea

You have only two ears, yet you know where a sound comes from. Three clues do most of the work:

| Clue | Example: a sound on your left | Works best for |
|---|---|---|
| **Time** | reaches the left ear up to 0.7 ms sooner | low notes |
| **Loudness** | the head shades the right ear | high notes |
| **Tone** | the folds of the outer ear strengthen some frequencies and weaken others | up/down, front/back |

If headphones deliver the same clues, the sound seems to come from outside. All three are contained in one recording: play a click from some direction and record it *inside* the ear. That is an HRIR. Applying it to any other sound gives that sound the same direction.

**Why track the head?** With plain headphones, everything turns with you. In reality, turning left moves a sound in front of you towards your right ear. Your brain uses exactly this to tell front from back.

## The project

`Cargo.toml` optimises debug builds too, because sound has deadlines. `tests/docs_coverage.rs` fails if a code file has no explanation.

## Try it

```powershell
tools/fetch_hrtf.ps1
cargo run --release -- live
```

Close your eyes and use the arrow keys.

## Questions

1. A sound straight ahead and one straight behind reach both ears at the same time. Which clue is left?
2. Which two clues can a perfect ball with two holes not provide properly?
