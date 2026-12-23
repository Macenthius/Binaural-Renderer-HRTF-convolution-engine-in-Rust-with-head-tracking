//! A point or direction in space.

use std::ops::{Add, Mul, Neg, Sub};

/// Three coordinates: x forward, y left, z up. Positions are in metres.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    /// Straight ahead.
    pub const FRONT: Vec3 = Vec3::new(1.0, 0.0, 0.0);

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Converts angles in degrees and a distance into a position.
    pub fn from_spherical(azimuth: f64, elevation: f64, distance: f64) -> Self {
        let (sin_az, cos_az) = azimuth.to_radians().sin_cos();
        let (sin_el, cos_el) = elevation.to_radians().sin_cos();
        Self::new(cos_el * cos_az, cos_el * sin_az, sin_el) * distance
    }

    /// Returns azimuth in (-180, 180] degrees, elevation in [-90, 90] degrees
    /// and distance.
    pub fn to_spherical(self) -> (f64, f64, f64) {
        let flat = self.x.hypot(self.y);
        let azimuth = self.y.atan2(self.x).to_degrees();
        let elevation = self.z.atan2(flat).to_degrees();
        (azimuth, elevation, self.length())
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// The cross product: at right angles to both inputs.
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    /// The same direction with length 1, or `None` when there is no usable
    /// direction (zero length, or not finite).
    pub fn normalized(self) -> Option<Self> {
        let length = self.length();
        (length.is_finite() && length > 1e-9).then(|| self * (1.0 / length))
    }
}

impl Add for Vec3 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Self;
    fn mul(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}

impl Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}
