# The whole project

## Project diagram

```mermaid
flowchart TB
    subgraph loading["Loading: may be slow"]
        sofa["hrtf/sofa<br/>measured ears"] --> prepared["hrtf/prepared<br/>filters, delays, triangles"]
        synthetic["hrtf/synthetic<br/>calculated ears"] --> prepared
        wav["audio/clip<br/>recordings"]
    end
    subgraph control["Control thread: every 5 ms"]
        opentrack["tracking/opentrack"] --> smoothing["tracking/smoothing"]
        manual["tracking/scripted"] --> smoothing
        smoothing --> scene["engine/scene<br/>head and sounds"]
    end
    subgraph audio["Audio thread: strict deadline"]
        player["audio/output<br/>BlockPlayer"] --> renderer["engine/renderer"]
        renderer --> source["engine/source<br/>one per sound"]
        source --> dsp["dsp<br/>delay, filter, crossfade"]
    end
    scene -->|"triple buffer"| player
    prepared --> source
    wav --> source
    player --> phones["Headphones"]
    file["binaural render"] -->|same engine| renderer
    file --> out["WAV file"]
```

## One sound, one block

1. The sound's position is turned into the head's view, by undoing the head's rotation.
2. The mesh finds the three measured directions around it, and their weights.
3. Three filters and three delays are mixed, for each ear.
4. The recording passes a delay line, read at one place per ear. This creates the timing difference.
5. Each ear's signal is filtered. This creates the differences in loudness and tone.
6. If the direction changed, the old and new filters both run, and the output fades between them.
7. All sounds are added, turned to the overall volume and limited.

## Decisions that shape the code

| Decision | Reason |
|---|---|
| Timing and tone are stored separately | Averaging responses that arrive at different times sounds hollow |
| Slow work happens while loading | The audio thread has 2.67 ms per block |
| The audio thread never requests memory, locks or prints | Each of those can wait for an unknown time |
| The newest scene replaces older ones | An old head position is of no use |
| Live and file output share one engine | Tests on files then also cover live sound |
| Distances and angles use `f64`, sound uses `f32` | Geometry needs accuracy; sound needs speed, and `f32` is far finer than hearing |

## Delay from head to ear

Added by this program: about 40 ms of smoothing (adjustable), up to 5 ms until the next control step, up to 2.7 ms per block, 2.7 ms of crossfade and 0.2 ms in the delay line. The camera, OpenTrack and the sound device add their own, which were not measured.

## Trust

- **Network:** head tracking accepts packets from this computer only, unless you change `--bind`. Contents are checked, and a packet can do nothing but turn the head.
- **Files:** shapes and values of SOFA and WAV files are checked before use.
- **Ears:** the default volume is -12 dB, sounds fade in, and a limiter caps the output. It cannot know how loud your headphones are, so start low.
