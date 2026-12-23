# Glossary

## Hearing

- **Binaural:** for two ears.
- **HRIR (head-related impulse response):** what one ear picks up from a click in one direction.
- **HRTF (head-related transfer function):** the same information, by frequency.
- **ITD (interaural time difference):** how much earlier a sound reaches one ear. At most about 0.7 ms.
- **ILD (interaural level difference):** how much louder it is in one ear.
- **Azimuth:** the angle around you. 0 is ahead, +90 left.
- **Elevation:** the angle up or down. +90 is overhead.
- **Yaw, pitch, roll:** turning, nodding and tilting the head.
- **Free field:** without walls, so without echo.

## Sound processing

- **Sample:** one number of a recording. There are 48,000 per second at 48 kHz.
- **Block:** 128 samples, handled together.
- **Filter:** something that changes the strength and timing of frequencies.
- **Taps:** the numbers that make up a filter.
- **Convolution:** applying a filter: each output is a weighted sum of recent inputs.
- **FFT (fast Fourier transform):** converts samples into frequencies, quickly.
- **Spectrum:** the result: one complex number per frequency, holding strength and phase.
- **Bin:** one frequency in a spectrum.
- **Phase:** where in its cycle a wave is.
- **Minimum phase:** the version of a filter that responds as early as possible.
- **Cepstrum:** the transform of a spectrum's logarithm.
- **Sinc:** the curve that ideally fills in between samples.
- **Overlap-save:** filtering in blocks and discarding the spoilt half.
- **Crossfade:** one signal fades out while another fades in.
- **Decibel (dB):** a scale for ratios. 6 dB is about twice the strength; -12 dB about a quarter.
- **Dropout:** a gap because samples came too late.

## Geometry

- **Unit vector:** an arrow of length 1; a pure direction.
- **Quaternion:** four numbers describing a rotation.
- **Convex hull:** the shape you get by shrink-wrapping points.
- **Barycentric weights:** how much of each corner makes a point inside a triangle.

## Rust and computers

- **Trait:** a set of abilities a type can have.
- **`Arc`:** shared ownership between threads; the value is freed with its last owner.
- **`Copy`:** a type that is duplicated by simply copying its bytes.
- **Atomic:** a number that threads can share safely without a lock.
- **Triple buffer:** three copies, so writer and reader never wait for each other.
- **Allocation:** asking the system for memory. It can take an unknown time.
- **UDP:** sending single packets without checking that they arrive.
- **Port:** a number that tells a computer which program a packet is for.
