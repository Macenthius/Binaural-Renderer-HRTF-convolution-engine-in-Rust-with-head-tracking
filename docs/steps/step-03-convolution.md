# Step 3: fast filtering

**Goal:** apply a 256-tap filter without using much time.

**Key code:** [`src/dsp/convolver.rs`](../files/src/dsp/convolver.rs.md).

## The maths

Applying a filter `h` to a sound `x`:

```text
y[n] = h[0]*x[n] + h[1]*x[n-1] + h[2]*x[n-2] + ...
```

**Example.** With `h = [1, 0.5]`, the sound `[4, 2, 0]` becomes `[4, 2 + 2, 0 + 1]` = `[4, 4, 1]`: the original plus a quieter echo one sample later.

With 256 taps, 2 ears, 16 sounds and 48,000 samples a second, that is almost 400 million multiplications a second, and double while crossfading.

### The shortcut

After a Fourier transform, the whole sum becomes *one multiplication per frequency*. The transform is fast, so this wins.

Two complications:

1. **Waiting.** Transforming 256 samples at once would mean collecting them first. So the filter is cut into parts of 128, each applied to input of the right age.
2. **Wrap-around.** The transform treats its input as a circle, so the end leaks into the beginning. We transform two blocks and keep only the clean second half.

## The Rust

`FftPair` owns all working memory. Methods take `&mut FftPair` and so never create any.

## Practice

Work out `[1, 0.5]` applied to `[0, 8, 4]`, then check your answer with a small test in `tests/convolver.rs`.

## Questions

1. Why does the test use filter lengths 128 and 129?
2. What would you hear if the spoilt half were used?
