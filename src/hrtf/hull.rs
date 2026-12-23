//! Connects points on a sphere into triangles, with a convex hull.
//!
//! Imagine shrink-wrapping the points: the wrapping's flat faces are the
//! triangles. On a sphere this is also the Delaunay triangulation, which
//! avoids long thin triangles.

use crate::math::Vec3;
use std::collections::HashMap;
use std::fmt;

/// Three points, anti-clockwise seen from outside, and its neighbours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangle {
    pub corners: [u32; 3],
    /// `neighbours[i]` is the triangle across the edge opposite `corners[i]`.
    pub neighbours: [u32; 3],
}

/// Why no closed mesh could be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HullError {
    /// Fewer than four points, or all of them in one plane.
    Flat,
    /// The points leave more than half a sphere empty.
    NotSurrounding,
}

impl fmt::Display for HullError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Flat => "the measured directions all lie in one plane",
            Self::NotSurrounding => "the measured directions do not surround the listener",
        })
    }
}

impl std::error::Error for HullError {}

struct Face {
    corners: [u32; 3],
    normal: Vec3,
    offset: f64,
}

impl Face {
    fn new(points: &[Vec3], corners: [u32; 3]) -> Self {
        let [a, b, c] = corners.map(|i| points[i as usize]);
        let normal = (b - a).cross(c - a);
        Self {
            corners,
            normal,
            offset: normal.dot(a),
        }
    }

    fn sees(&self, point: Vec3) -> bool {
        self.normal.dot(point) > self.offset
    }

    fn edges(&self) -> [(u32, u32); 3] {
        let [a, b, c] = self.corners;
        [(a, b), (b, c), (c, a)]
    }
}

/// Builds the mesh around the origin. `directions` must be distinct unit
/// vectors.
pub fn convex_hull(directions: &[Vec3]) -> Result<Vec<Triangle>, HullError> {
    let mut random = 0x9E37_79B9_7F4A_7C15u64;
    let points: Vec<Vec3> = directions.iter().map(|d| nudge(*d, &mut random)).collect();

    // Adding points in random order keeps each change small.
    let mut order: Vec<u32> = (0..points.len() as u32).collect();
    for i in (1..order.len()).rev() {
        order.swap(i, (next_random(&mut random) % (i as u64 + 1)) as usize);
    }

    let start = starting_tetrahedron(&points, &order)?;
    let [a, b, c, d] = start;
    let mut faces: Vec<Face> = [[a, b, c], [a, d, b], [b, d, c], [c, d, a]]
        .map(|corners| Face::new(&points, corners))
        .into();

    let mut rim: Vec<(u32, u32)> = Vec::new();
    for index in order.into_iter().filter(|i| !start.contains(i)) {
        let point = points[index as usize];
        // Remove every face the new point can see...
        rim.clear();
        let mut i = 0;
        while i < faces.len() {
            if faces[i].sees(point) {
                rim.extend(faces.swap_remove(i).edges());
            } else {
                i += 1;
            }
        }
        // ...and connect the rim of the hole to the point. Edges between two
        // removed faces occur once in each direction; rim edges only once.
        for &(from, to) in &rim {
            if !rim.contains(&(to, from)) {
                faces.push(Face::new(&points, [from, to, index]));
            }
        }
    }

    if faces.iter().any(|f| f.offset <= 0.0) {
        return Err(HullError::NotSurrounding);
    }
    Ok(connect(&faces))
}

/// Finds each triangle's neighbours through shared edges.
fn connect(faces: &[Face]) -> Vec<Triangle> {
    let mut owner = HashMap::with_capacity(faces.len() * 3);
    for (i, face) in faces.iter().enumerate() {
        for edge in face.edges() {
            owner.insert(edge, i as u32);
        }
    }
    faces
        .iter()
        .map(|face| {
            let [ab, bc, ca] = face.edges().map(|(from, to)| owner[&(to, from)]);
            Triangle {
                corners: face.corners,
                neighbours: [bc, ca, ab],
            }
        })
        .collect()
}

/// Picks four points that are far from lying in one plane, ordered so that
/// the first three are anti-clockwise seen from outside.
fn starting_tetrahedron(points: &[Vec3], order: &[u32]) -> Result<[u32; 4], HullError> {
    const FLAT: f64 = 1e-3;
    let at = |i: u32| points[i as usize];
    let best = |score: &dyn Fn(Vec3) -> f64| {
        order
            .iter()
            .copied()
            .max_by(|&i, &j| score(at(i)).total_cmp(&score(at(j))))
    };
    let a = *order.first().ok_or(HullError::Flat)?;
    let b = best(&|p| (p - at(a)).length()).ok_or(HullError::Flat)?;
    let ab = at(b) - at(a);
    let c = best(&|p| ab.cross(p - at(a)).length()).ok_or(HullError::Flat)?;
    let normal = ab.cross(at(c) - at(a));
    let d = best(&|p| normal.dot(p - at(a)).abs()).ok_or(HullError::Flat)?;
    let height = normal.dot(at(d) - at(a));
    if height.abs() < FLAT {
        return Err(HullError::Flat);
    }
    // The fourth point has to be behind the first triangle.
    Ok(if height > 0.0 {
        [a, c, b, d]
    } else {
        [a, b, c, d]
    })
}

/// Moves a point by about a millionth. Measurement grids put four or more
/// points in one plane, where several answers are equally right; this makes
/// one of them the winner.
fn nudge(direction: Vec3, random: &mut u64) -> Vec3 {
    let mut offset = || (next_random(random) >> 11) as f64 / (1u64 << 53) as f64 - 0.5;
    let moved = direction + Vec3::new(offset(), offset(), offset()) * 2e-6;
    moved.normalized().unwrap_or(direction)
}

/// The xorshift generator: always the same sequence, so always the same mesh.
fn next_random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}
