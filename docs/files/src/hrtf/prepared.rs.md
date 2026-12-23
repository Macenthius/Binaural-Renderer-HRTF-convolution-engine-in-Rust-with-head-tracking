# `src/hrtf/prepared.rs`

[Diagram](../../../diagrams/src/hrtf/prepared.rs.md)

**Job:** do all slow work in advance, so playing needs only a weighted sum.

`PreparedHrtf::new` converts the sample rate, splits all responses into delay and filter (on all processor cores), removes the waiting time they share, and transforms the filters.

`filters_for` is what the audio thread calls. It finds the triangle and mixes three filters and three delays into memory that already exists.

The spectra of 8,802 directions take about 36 MB.
