# Step 4: splitting time from tone

**Goal:** prepare responses so that they can be mixed.

**Key code:** [`src/dsp/min_phase.rs`](../files/src/dsp/min_phase.rs.md), [`src/dsp/delay.rs`](../files/src/dsp/delay.rs.md).

## The problem

We have measurements at 30 and 31 degrees and need 30.5. Take the average? Suppose the click arrives at sample 10 in one and at 12 in the other:

```text
average of the signals:  half a click at 10 and half a click at 12
what we want:            one click at 11
```

Two half-clicks cancel some frequencies and sound hollow. So we split each response into a **delay** (10 and 12, average 11: correct) and a **filter** without the delay.

## The method

Many filters share the same loudness per frequency; they differ in *when* the energy comes out. The minimum-phase one is the earliest possible, which makes it the natural "filter without delay".

## A mistake worth knowing

The first version found the delay by the best match over *all* frequencies. A test failed: rebuilt responses resembled the originals only 62%, not the expected 95%.

It was tempting to lower the limit. Looking into it showed two things:

1. The recordings contain a smear of about 13 samples from the equipment, equal in all directions. It says nothing about direction, so losing it does no harm. The expectation had been wrong for this data.
2. **But** the smear creates several nearly equal matches. The delay hopped between them, by up to 20 samples for one degree. Sounds would have jumped.

Using only frequencies below 2 kHz solved it: at most 2.2 samples per degree. The test that failed was replaced by one that checks smoothness directly.

**Lesson:** a failing test may be wrong about the reason and still be right that something is wrong.

## Fractional delays

One sample at 48 kHz is 21 microseconds; we can hear differences near 10. So the delay line must read *between* samples.

## Questions

1. Why is it fine to remove the delay that all responses share?
2. What would you hear if a delay jumped by 20 samples at once?
