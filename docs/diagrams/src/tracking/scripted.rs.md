# Diagram: `src/tracking/scripted.rs`

[Explanation](../../../files/src/tracking/scripted.rs.md)

```mermaid
flowchart LR
    time["Time"] --> sweep["SweepingHead: sine wave"]
    keys["Arrow keys"] --> manual["ManualHead: add to yaw or pitch"]
    sweep --> quat["Quat"]
    manual --> quat
```
