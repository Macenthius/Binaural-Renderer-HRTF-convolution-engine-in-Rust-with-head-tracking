# `src/tracking/opentrack.rs`

[Diagram](../../../diagrams/src/tracking/opentrack.rs.md)

**Job:** receive head movements from the OpenTrack program.

OpenTrack watches the webcam and sends 48 bytes per reading over UDP: x, y, z, yaw, pitch, roll. The layout comes from [its source code](https://github.com/opentrack/opentrack/blob/master/proto-udp/ftnoir_protocol_ftn.cpp).

- `poll` reads everything waiting and keeps the newest; old head positions are useless.
- Wrong sizes and impossible numbers are counted and ignored.
- It listens on `127.0.0.1` by default, which only programs on this computer can reach.
- Trackers disagree on which way is positive, so each axis can be reversed.
