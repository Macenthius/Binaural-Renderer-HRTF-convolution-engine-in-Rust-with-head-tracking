# Diagram: `src/math/quat.rs`

[Explanation](../../../files/src/math/quat.rs.md)

```mermaid
flowchart LR
    ypr["Yaw, pitch, roll"] -->|from_yaw_pitch_roll| q["Quat"]
    q -->|to_yaw_pitch_roll| ypr
    q -->|"rotate(v)"| turned["Head direction to room direction"]
    q -->|inverse| back["Room direction to head direction"]
    q -->|"slerp(target, t)"| part["Part of the way there"]
```
