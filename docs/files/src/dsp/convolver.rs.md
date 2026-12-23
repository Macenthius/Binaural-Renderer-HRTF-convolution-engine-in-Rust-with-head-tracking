# `src/dsp/convolver.rs`

[Diagram](../../../diagrams/src/dsp/convolver.rs.md)

**Job:** filter a sound quickly.

Filtering means: every output sample is a weighted sum of the last 256 input samples. Done directly that is 256 multiplications per sample, per ear, per sound. In the *frequency* view the same job is one multiplication per frequency.

- `filter_spectra` cuts a filter into blocks and transforms each one.
- `Convolver::push` transforms the newest input (previous block + new block) and keeps it.
- `Convolver::apply` multiplies each kept input by the filter part of the matching age, adds them up and transforms back once.

The transform treats time as a circle, so the first half of the result is spoilt by wrap-around. Only the second half is used. This is called *overlap-save*.

`push` and `apply` are separate so that one input can go through an old and a new filter during a crossfade.
