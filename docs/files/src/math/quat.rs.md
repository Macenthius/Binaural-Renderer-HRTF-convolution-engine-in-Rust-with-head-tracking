# `src/math/quat.rs`

[Diagram](../../../diagrams/src/math/quat.rs.md)

**Job:** a rotation, such as the way a head is turned.

A quaternion is four numbers describing "turn by this angle around this axis". Compared with three separate angles, quaternions combine by multiplication and can be blended evenly.

- `a * b` means: first `b`, then `a`.
- `inverse` is the opposite turn. If `q` takes "relative to the head" to "relative to the room", its inverse goes from room to head, which is what the engine needs.
- `slerp` goes part of the way from one rotation to another at an even speed. `q` and `-q` are the same rotation, so it first picks the nearer one; otherwise it could take the long way round.
