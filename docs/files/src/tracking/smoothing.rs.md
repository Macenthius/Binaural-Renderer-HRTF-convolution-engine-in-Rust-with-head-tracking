# `src/tracking/smoothing.rs`

[Diagram](../../../diagrams/src/tracking/smoothing.rs.md)

**Job:** steady the readings and remember which way is forward.

A webcam gives about 30 readings a second, with some shaking. The filter moves a fraction of the remaining way each time. The fraction depends on the time that passed, so its speed does not depend on how often it is called.

**The trade-off:** more smoothing is steadier but later. If the sound lags behind the head, it seems to be dragged along. The default is 40 ms.

`recentre` stores the current reading as "forward". When the tracker loses the face, the head stays where it was.
