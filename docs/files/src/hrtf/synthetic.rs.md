# `src/hrtf/synthetic.rs`

[Diagram](../../../diagrams/src/hrtf/synthetic.rs.md)

**Job:** calculate ear filters for a simple ball-shaped head.

Used by the tests, and when no measured file was downloaded. Two known formulas are combined:

- **Woodworth:** how much longer the way around a ball is to the far ear.
- **Brown and Duda:** how the ball dulls high notes on the far side.

**Limit:** a ball looks the same from front and back, so it cannot tell them apart, nor up from down. Real outer ears can.
