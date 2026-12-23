# `src/dsp/min_phase.rs`

[Diagram](../../../diagrams/src/dsp/min_phase.rs.md)

**Job:** split a response into *when it arrives* and *how it sounds*.

Two neighbouring measurements contain the same click at slightly different times. Averaging them directly gives two half-clicks, which sounds hollow. So the arrival time is taken out, and time and tone are mixed separately.

**The filter.** Many filters have the same loudness at each frequency. The *minimum-phase* one delivers its energy as early as possible. It is found by taking the logarithm of the magnitudes, transforming back (the *cepstrum*), folding its second half onto the first, and undoing the logarithm.

**The delay.** The original is compared with the new filter at every shift; the best match is the delay. A parabola through the best three values gives the fraction.

**Why only below 2 kHz?** The first version compared all frequencies and failed a test. The SADIE recordings smear every click over about 13 samples, the same way in all directions, which leaves several equally good matches. The delay jumped by up to 20 samples between directions one degree apart. Below 2 kHz, where hearing mostly uses timing, the largest jump is 2.2.
