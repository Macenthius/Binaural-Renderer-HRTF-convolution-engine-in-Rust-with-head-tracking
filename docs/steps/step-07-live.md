# Step 7: live sound

**Goal:** deliver every block in time.

**Key code:** [`src/audio/output.rs`](../files/src/audio/output.rs.md), [`src/bin/binaural.rs`](../files/src/bin/binaural.rs.md).

## The idea

The sound device takes samples at a fixed pace. If they are late, there is a gap. Being fast *on average* is not enough: every single block has to be in time.

So the audio thread avoids everything that may take an unknown time:

| Avoided | Why |
|---|---|
| Requesting memory | the system may have to search or tidy up |
| Locks | another thread may be holding it |
| Files, network, printing | they wait for devices |

`tests/realtime_safety.rs` proves the first point: the program ends if memory is requested.

### Passing data without locks

The control thread writes scenes, the audio thread reads them. With a **triple buffer** there are three copies: one being written, one being read, and the newest finished one in between. Both sides only swap; nobody waits.

## Never trust a zero

The first live test reported "0 dropouts". But on Windows the sound library never reports playback gaps, so it would *always* have said 0. Now the program compares the time between two refills with what the device buffer holds, and a test checks that a late refill is counted.

## The Rust

- `Arc` lets threads share ownership.
- `move |data, _| ...` is a closure that takes its variables with it, here onto the audio thread.
- `Send` marks types that may move to another thread. The compiler checks it.

## Questions

1. Why three buffers and not two?
2. The device asks for 480 samples and we make blocks of 128. What happens to the remainder?
