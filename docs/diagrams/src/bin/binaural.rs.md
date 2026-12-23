# Diagram: `src/bin/binaural.rs`

[Explanation](../../../files/src/bin/binaural.rs.md)

```mermaid
flowchart TB
    subgraph control["Control loop, every 5 ms"]
        keys["Keys"] --> tracker["Ask the tracker"]
        tracker --> smooth["HeadFilter"]
        smooth --> scene["Build the Scene"]
    end
    scene -->|"triple buffer: newest wins"| player["BlockPlayer, on the audio thread"]
    player --> phones["Headphones"]
    player -->|PlaybackStats| control
```
