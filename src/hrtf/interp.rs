//! Finds which measurements surround a direction, and how to mix them.

use super::hull::{HullError, Triangle, convex_hull};
use crate::math::Vec3;

/// Three measurements and how much of each to use. The weights add up to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blend {
    pub corners: [u32; 3],
    pub weights: [f32; 3],
}

/// The measured directions, joined into triangles that cover the sphere.
pub struct SphereMesh {
    directions: Vec<Vec3>,
    triangles: Vec<Triangle>,
}

impl SphereMesh {
    pub fn new(directions: Vec<Vec3>) -> Result<Self, HullError> {
        let triangles = convex_hull(&directions)?;
        Ok(Self {
            directions,
            triangles,
        })
    }

    pub fn triangles(&self) -> &[Triangle] {
        &self.triangles
    }

    pub fn directions(&self) -> &[Vec3] {
        &self.directions
    }

    /// Finds the triangle that `direction` passes through.
    ///
    /// `hint` is where the search starts. It is updated to the answer, so
    /// following a moving sound takes only a step or two each time.
    pub fn locate(&self, direction: Vec3, hint: &mut u32) -> Blend {
        // Small negative weights are rounding, on an edge.
        const TOLERANCE: f64 = -1e-9;
        const MAX_STEPS: usize = 1000;
        let mut current = (*hint as usize).min(self.triangles.len() - 1);
        for _ in 0..MAX_STEPS {
            let weights = self.weights(current, direction);
            let (worst, value) = smallest(weights);
            if value >= TOLERANCE {
                *hint = current as u32;
                return self.blend(current, weights);
            }
            // Outside that edge: go through it.
            current = self.triangles[current].neighbours[worst] as usize;
        }
        self.search_all(direction, hint)
    }

    /// Slow but certain: takes the triangle that fits best.
    fn search_all(&self, direction: Vec3, hint: &mut u32) -> Blend {
        let mut best = (0, f64::NEG_INFINITY);
        for i in 0..self.triangles.len() {
            let (_, value) = smallest(self.weights(i, direction));
            if value > best.1 {
                best = (i, value);
            }
        }
        *hint = best.0 as u32;
        self.blend(best.0, self.weights(best.0, direction))
    }

    /// How much of each corner is needed to reach `direction`, not yet
    /// scaled to add up to 1. All are positive only inside the triangle.
    fn weights(&self, triangle: usize, direction: Vec3) -> [f64; 3] {
        let [a, b, c] = self.triangles[triangle]
            .corners
            .map(|i| self.directions[i as usize]);
        [
            direction.dot(b.cross(c)),
            direction.dot(c.cross(a)),
            direction.dot(a.cross(b)),
        ]
    }

    fn blend(&self, triangle: usize, weights: [f64; 3]) -> Blend {
        let weights = weights.map(|w| w.max(0.0));
        let sum: f64 = weights.iter().sum();
        Blend {
            corners: self.triangles[triangle].corners,
            weights: if sum > 0.0 {
                weights.map(|w| (w / sum) as f32)
            } else {
                [1.0, 0.0, 0.0]
            },
        }
    }
}

fn smallest(weights: [f64; 3]) -> (usize, f64) {
    let mut best = (0, weights[0]);
    for (i, w) in weights.into_iter().enumerate().skip(1) {
        if w < best.1 {
            best = (i, w);
        }
    }
    best
}
