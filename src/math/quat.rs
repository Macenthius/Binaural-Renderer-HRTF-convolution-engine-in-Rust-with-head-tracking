//! Rotations, stored as unit quaternions.

use super::Vec3;
use std::ops::Mul;

/// A rotation. As a head orientation it turns "relative to the head" into
/// "relative to the room"; its inverse does the opposite.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    pub w: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Quat {
    /// No rotation.
    pub const IDENTITY: Quat = Quat {
        w: 1.0,
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    /// Rotates by `degrees` around a unit-length `axis` (right-hand rule).
    pub fn from_axis_angle(axis: Vec3, degrees: f64) -> Self {
        let (s, c) = (degrees.to_radians() * 0.5).sin_cos();
        Self {
            w: c,
            x: axis.x * s,
            y: axis.y * s,
            z: axis.z * s,
        }
    }

    /// Builds a head orientation from angles in degrees.
    ///
    /// Positive `yaw` turns left, positive `pitch` looks up and positive
    /// `roll` tilts towards the right shoulder. Yaw is applied outermost.
    pub fn from_yaw_pitch_roll(yaw: f64, pitch: f64, roll: f64) -> Self {
        let yaw = Self::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), yaw);
        // The right-hand rule around +y tips the nose down, hence the minus.
        let pitch = Self::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), -pitch);
        let roll = Self::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), roll);
        (yaw * pitch * roll).normalized()
    }

    /// The inverse of [`Quat::from_yaw_pitch_roll`], in degrees.
    pub fn to_yaw_pitch_roll(self) -> (f64, f64, f64) {
        let nose = self.rotate(Vec3::FRONT);
        let left = self.rotate(Vec3::new(0.0, 1.0, 0.0));
        let top = self.rotate(Vec3::new(0.0, 0.0, 1.0));
        let yaw = nose.y.atan2(nose.x).to_degrees();
        let pitch = nose.z.clamp(-1.0, 1.0).asin().to_degrees();
        let roll = left.z.atan2(top.z).to_degrees();
        (yaw, pitch, roll)
    }

    /// The opposite rotation.
    pub fn inverse(self) -> Self {
        Self {
            w: self.w,
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }

    pub fn dot(self, o: Self) -> f64 {
        self.w * o.w + self.x * o.x + self.y * o.y + self.z * o.z
    }

    /// Removes the rounding error that builds up over many multiplications.
    pub fn normalized(self) -> Self {
        let length = self.dot(self).sqrt();
        if !length.is_finite() || length < 1e-9 {
            return Self::IDENTITY;
        }
        self.scaled(1.0 / length)
    }

    /// Turns a vector.
    pub fn rotate(self, v: Vec3) -> Vec3 {
        let axis = Vec3::new(self.x, self.y, self.z);
        let t = axis.cross(v) * 2.0;
        v + t * self.w + axis.cross(t)
    }

    /// Goes a fraction `t` of the way to `target`, along the shortest path.
    pub fn slerp(self, target: Self, t: f64) -> Self {
        // `q` and `-q` are the same rotation; pick the nearer one.
        let mut cos = self.dot(target);
        let target = if cos < 0.0 {
            cos = -cos;
            target.scaled(-1.0)
        } else {
            target
        };
        let (a, b) = if cos > 0.9995 {
            // Almost equal: a straight line is accurate and avoids 0 / 0.
            (1.0 - t, t)
        } else {
            let angle = cos.acos();
            let s = angle.sin();
            (((1.0 - t) * angle).sin() / s, (t * angle).sin() / s)
        };
        Self {
            w: self.w * a + target.w * b,
            x: self.x * a + target.x * b,
            y: self.y * a + target.y * b,
            z: self.z * a + target.z * b,
        }
        .normalized()
    }

    fn scaled(self, s: f64) -> Self {
        Self {
            w: self.w * s,
            x: self.x * s,
            y: self.y * s,
            z: self.z * s,
        }
    }
}

/// `a * b` applies `b` first, then `a`.
impl Mul for Quat {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self {
            w: self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
            x: self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
            y: self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
            z: self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
        }
    }
}
