# Diagram: `src/dsp/min_phase.rs`

[Explanation](../../../files/src/dsp/min_phase.rs.md)

```mermaid
flowchart TB
    response["Measured response"] -->|FFT| spectrum["Spectrum"]
    spectrum -->|"log of magnitude, back in time"| cepstrum["Cepstrum"]
    cepstrum -->|"fold, FFT, exp"| minimum["Minimum-phase spectrum"]
    minimum -->|inverse FFT| taps["taps: how it sounds"]
    spectrum --> compare["Compare at every shift, below 2 kHz"]
    minimum --> compare
    compare -->|best match| delay["delay: when it arrives"]
```
