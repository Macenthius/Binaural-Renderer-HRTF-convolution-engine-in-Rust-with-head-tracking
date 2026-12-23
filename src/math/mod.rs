//! Directions and rotations in three dimensions.
//!
//! Axes follow the SOFA standard: **x points forward, y left, z up**.
//! Azimuth runs anti-clockwise seen from above, so +90 degrees is the left.

mod quat;
mod vec3;

pub use quat::Quat;
pub use vec3::Vec3;
