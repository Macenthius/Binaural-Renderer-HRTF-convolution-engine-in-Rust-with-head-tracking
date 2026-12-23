"""Writes the reference answers that the Rust tests compare against.

Run from the project folder:
    uv run --project tools/reference python tools/reference/generate_fixtures.py
"""

import json
from pathlib import Path

import h5py
import numpy as np
import scipy
from scipy.signal import fftconvolve
from scipy.spatial import ConvexHull
from scipy.spatial.transform import Rotation

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "tests" / "fixtures"
SADIE = ROOT / "data/sadie_d1/D1_HRIR_SOFA/D1_48K_24bit_256tap_FIR_SOFA.sofa"


def save(name, data):
    data = {"scipy_version": scipy.__version__, **data}
    (FIXTURES / f"{name}.json").write_text(json.dumps(data) + "\n", newline="\n")
    print("wrote", name)


def as_f32(values):
    """Rounds to 32 bits first, so Python and Rust start from equal numbers."""
    return np.asarray(values, dtype=np.float32).astype(np.float64)


def rotations(rng):
    cases = []
    for _ in range(50):
        yaw, pitch, roll = rng.uniform([-180, -89, -180], [180, 89, 180])
        vector = rng.normal(size=3)
        # Our positive pitch looks up, which is negative around the y axis.
        rotation = Rotation.from_euler("ZYX", [yaw, -pitch, roll], degrees=True)
        cases.append(
            {
                "yaw_pitch_roll": [yaw, pitch, roll],
                "vector": vector.tolist(),
                "rotated": rotation.apply(vector).tolist(),
            }
        )
    save("rotations", {"cases": cases})


def convolutions(rng):
    signal = as_f32(rng.uniform(-1, 1, 1024))
    cases = []
    for taps in [1, 100, 128, 129, 256, 300, 700]:
        kernel = as_f32(rng.uniform(-1, 1, taps))
        output = fftconvolve(signal, kernel)[: len(signal)]
        cases.append({"filter": kernel.tolist(), "output": output.tolist()})
    save("convolution", {"input": signal.tolist(), "cases": cases})


def minimum_phase(response, size=2**17):
    """The textbook method with a very long transform."""
    log = np.log(np.maximum(np.abs(np.fft.fft(response, size)), 1e-12))
    cepstrum = np.fft.ifft(log).real
    cepstrum[1 : size // 2] *= 2
    cepstrum[size // 2 + 1 :] = 0
    return np.fft.ifft(np.exp(np.fft.fft(cepstrum))).real[: len(response)]


def minimum_phases(rng):
    cases = []
    for _ in range(8):
        response = np.zeros(256)
        decay = np.exp(-np.arange(200) / 12)
        response[40:240] = rng.normal(size=200) * decay
        response[40] += 2
        response = as_f32(response)
        cases.append(
            {"response": response.tolist(), "minimum": minimum_phase(response).tolist()}
        )
    save("min_phase", {"cases": cases})


def hull(rng):
    points = rng.normal(size=(300, 3))
    points /= np.linalg.norm(points, axis=1, keepdims=True)
    triangles = sorted(sorted(map(int, t)) for t in ConvexHull(points).simplices)
    save("hull", {"points": points.tolist(), "triangles": triangles})


def tiny_sofa(rng):
    """A small file with the features real ones have, and awkward ones."""
    positions = np.array(
        [[0, 0, 1.2], [90, 0, 1.2], [180, 0, 1.2], [270, 0, 1.2]]
        + [[0, 90, 1.2], [123, 90, 1.2], [0, -90, 1.2]],  # the top appears twice
        dtype=float,
    )
    count, taps = len(positions), 16
    responses = as_f32(rng.uniform(-1, 1, (count, 2, taps)))
    delays = rng.integers(0, 5, (count, 2)).astype(float)
    packed = {"compression": "gzip", "shuffle": True}
    with h5py.File(FIXTURES / "tiny.sofa", "w", track_order=False) as file:
        file.attrs["Conventions"] = np.bytes_("SOFA")
        file.attrs["SOFAConventions"] = np.bytes_("SimpleFreeFieldHRIR")
        file.create_dataset("Data.IR", data=responses, chunks=(4, 1, 8), **packed)
        file.create_dataset("Data.Delay", data=delays)
        file.create_dataset("Data.SamplingRate", data=np.array([44100.0]))
        source = file.create_dataset("SourcePosition", data=positions)
        source.attrs["Type"] = np.bytes_("spherical")
        ears = np.array([[0, 0.09, 0], [0, -0.09, 0]])[:, :, None]
        file.create_dataset("ReceiverPosition", data=ears)
    save(
        "tiny_sofa",
        {
            "positions": positions.tolist(),
            "responses": responses.reshape(count, -1).tolist(),
            "delays": delays.tolist(),
        },
    )


def sadie():
    """A few measurements from the real file, as h5py reads them."""
    if not SADIE.exists():
        print("skipped sadie: run tools/fetch_hrtf.ps1 first")
        return
    with h5py.File(SADIE) as file:
        positions = file["SourcePosition"][...]
        responses = file["Data.IR"][...]
    picked = [0, 1, 4000, 4401, 8801]
    save(
        "sadie",
        {
            "count": len(positions),
            "sum_of_squares": float((as_f32(responses) ** 2).sum()),
            "indices": picked,
            "positions": positions[picked].tolist(),
            "responses": responses[picked].reshape(len(picked), -1).tolist(),
        },
    )


if __name__ == "__main__":
    FIXTURES.mkdir(parents=True, exist_ok=True)
    # Each part has its own seed, so changing one leaves the others alone.
    for seed, part in enumerate(
        [rotations, convolutions, minimum_phases, hull, tiny_sofa]
    ):
        part(np.random.default_rng(seed))
    sadie()
