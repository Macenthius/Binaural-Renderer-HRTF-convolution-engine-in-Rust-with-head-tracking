# Sources

Checked on 2026-12-23. "Read" means the page or code itself was opened. "Found" means a search confirmed that it exists and what it is about, but it was not read in full.

## Data and formats

| Source | Used for | Checked |
|---|---|---|
| [SADIE II Database](https://zenodo.org/records/12092466) | Measured ear filters, their licence, and azimuth direction | Read |
| [SADIE II paper, DOI 10.3390/app8112029](https://www.mdpi.com/2076-3417/8/11/2029) | How they were measured | Found |
| [OpenTrack UDP output](https://github.com/opentrack/opentrack/blob/master/proto-udp/ftnoir_protocol_ftn.cpp) | Packet layout | Read |
| [OpenTrack axis order](https://github.com/opentrack/opentrack/blob/master/api/plugin-api.hpp) | x, y, z, yaw, pitch, roll | Read |
| [SOFA in MATLAB's documentation](https://www.mathworks.com/help/audio/ug/read-analyze-and-process-sofa-files.html) | Meaning of the file's fields | Found |

## Methods

| Source | Use it for | Checked |
|---|---|---|
| [Gamper 2013, DOI 10.1121/1.4828983](https://doi.org/10.1121/1.4828983) | Mixing measurements by barycentric weights, finding the cell by walking | Found |
| Wefers 2014, *Partitioned convolution algorithms for real-time auralization*, RWTH Aachen | Partitioned convolution | Found |
| [Carty, PhD thesis](https://mural.maynoothuniversity.ie/id/eprint/2580/1/Brian_Carty_Thesis_Volume1.pdf) | Minimum phase and moving sounds | Found |

The formulas of Woodworth (path around a ball) and of Brown and Duda (head shadow), and the hearing facts in the lessons, are textbook knowledge, written from memory and not checked against the original publications. The shadow formula is used only for the calculated head.

## Our own measurements

Numbers about the SADIE data (smearing over about 13 samples, jumps of up to 20 samples) and about speed were measured in this project. `cargo test --test hrtf -- --nocapture` and `examples/block_cost.rs` repeat the ones that matter.
