//! Reads SOFA files, the standard format for measured ear filters.

use super::HrirSet;
use crate::math::Vec3;
use hdf5_reader::Hdf5File;
use std::collections::HashSet;
use std::fmt;
use std::path::Path;

/// Why a SOFA file could not be used.
#[derive(Debug)]
pub enum SofaError {
    /// The file is missing, damaged or not HDF5.
    Read(String),
    /// The file is readable but holds something we do not support.
    Unsupported(String),
}

impl fmt::Display for SofaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(why) => write!(f, "cannot read the SOFA file: {why}"),
            Self::Unsupported(why) => write!(f, "unsupported SOFA file: {why}"),
        }
    }
}

impl std::error::Error for SofaError {}

struct Variable {
    shape: Vec<usize>,
    values: Vec<f64>,
}

fn read(file: &Hdf5File, name: &str) -> Result<Variable, SofaError> {
    let explain = |e: hdf5_reader::error::Error| SofaError::Read(format!("{name}: {e}"));
    let dataset = file.dataset(name).map_err(explain)?;
    let array = dataset.read_array::<f64>().map_err(explain)?;
    Ok(Variable {
        shape: array.shape().to_vec(),
        values: array.iter().copied().collect(),
    })
}

fn unsupported<T>(why: impl Into<String>) -> Result<T, SofaError> {
    Err(SofaError::Unsupported(why.into()))
}

/// Loads a file that follows the `SimpleFreeFieldHRIR` convention.
///
/// When a direction was measured more than once, the first is kept.
pub fn load_sofa(path: &Path) -> Result<HrirSet, SofaError> {
    let file =
        Hdf5File::open(path).map_err(|e| SofaError::Read(format!("{}: {e}", path.display())))?;

    let responses = read(&file, "Data.IR")?;
    let &[count, ears, taps] = responses.shape.as_slice() else {
        return unsupported(format!("Data.IR has shape {:?}", responses.shape));
    };
    if ears != 2 || taps == 0 || count == 0 {
        return unsupported(format!("Data.IR has shape {:?}", responses.shape));
    }
    if responses.values.iter().any(|v| !v.is_finite()) {
        return unsupported("Data.IR contains values that are not numbers");
    }

    let rate = read(&file, "Data.SamplingRate")?.values;
    let sample_rate = match rate.as_slice() {
        [rate, ..] if *rate >= 8000.0 && *rate <= 768_000.0 && rate.fract() == 0.0 => *rate as u32,
        other => return unsupported(format!("sample rate {:?}", other.first())),
    };

    let positions = read(&file, "SourcePosition")?;
    if positions.shape != [count, 3] {
        return unsupported(format!("SourcePosition has shape {:?}", positions.shape));
    }
    let kind = file
        .dataset("SourcePosition")
        .and_then(|d| d.attribute("Type"))
        .and_then(|a| a.read_string())
        .unwrap_or_else(|_| "spherical".to_owned());
    let spherical = match kind.trim_end_matches('\0').trim() {
        "spherical" => true,
        "cartesian" => false,
        other => return unsupported(format!("positions of type {other:?}")),
    };

    // One row of delays may apply to all measurements.
    let delays = read(&file, "Data.Delay")?;
    if delays.shape != [1, 2] && delays.shape != [count, 2] {
        return unsupported(format!("Data.Delay has shape {:?}", delays.shape));
    }
    if delays.values.iter().any(|d| !d.is_finite() || *d < 0.0) {
        return unsupported("Data.Delay contains invalid delays");
    }

    let swapped = right_ear_comes_first(&file);
    let mut seen = HashSet::new();
    let mut set = HrirSet {
        sample_rate,
        directions: Vec::with_capacity(count),
        taps,
        samples: Vec::with_capacity(count * 2 * taps),
        delays: Vec::with_capacity(count),
    };
    for (m, p) in positions.values.chunks_exact(3).enumerate() {
        let position = if spherical {
            Vec3::from_spherical(p[0], p[1], 1.0)
        } else {
            Vec3::new(p[0], p[1], p[2])
        };
        let Some(direction) = position.normalized() else {
            return unsupported(format!("measurement {m} has no direction"));
        };
        let key = [direction.x, direction.y, direction.z].map(|v| (v * 1e5).round() as i32);
        if !seen.insert(key) {
            continue;
        }
        let row = if delays.shape[0] == 1 { 0 } else { m };
        let mut delay = [delays.values[row * 2], delays.values[row * 2 + 1]];
        let mut order = [0, 1];
        if swapped {
            delay.swap(0, 1);
            order.swap(0, 1);
        }
        for ear in order {
            let start = (m * 2 + ear) * taps;
            let response = &responses.values[start..start + taps];
            set.samples.extend(response.iter().map(|v| *v as f32));
        }
        set.directions.push(direction);
        set.delays.push(delay);
    }
    Ok(set)
}

/// The left ear normally comes first; the ear positions can say otherwise.
fn right_ear_comes_first(file: &Hdf5File) -> bool {
    match read(file, "ReceiverPosition") {
        // Rows are x, y, z of each ear; y points left.
        Ok(ears) if ears.values.len() == 6 => ears.values[1] < ears.values[4],
        _ => false,
    }
}
