//! Shadowgrove's engine: a picture and a lamp in, printable parts out.

pub mod base;
mod corner;
pub mod export;
mod hold;
pub mod mesh;
mod outline;
pub mod patterns;
pub mod picture;
mod place;
pub mod raster;
pub mod shade;
pub mod spec;
mod symmetry;
pub mod trace;

use serde::Serialize;

pub use mesh::TriMesh;
pub use patterns::Pattern;
pub use picture::Picture;
pub use shade::Report;
pub use spec::Spec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Base,
    /// The base's front, usually in a light colour.
    Cover,
    Shade,
    Test,
    /// Hangs in the air: shown, never exported.
    Loose,
}

#[derive(Debug, Clone)]
pub struct Part {
    pub name: String,
    pub file: String,
    pub group: Group,
    pub count: u32,
    /// Where the part sits in the finished lamp.
    pub mesh: TriMesh,
    /// Turns it as it is printed (rows of a 3x4 matrix, no mirroring); its corner goes to 0.
    pub turn: [[f64; 4]; 3],
    /// Printed inside the part before it: that one's corner goes to 0 instead of its own.
    pub inside: Option<[f64; 3]>,
}

impl Part {
    /// The mesh turned as it is printed.
    fn laid(&self) -> TriMesh {
        let mut m = self.mesh.clone();
        m.map(|p| self.turn.map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3]));
        m
    }

    /// The mesh as it lies on the printer's bed.
    pub fn printed(&self) -> TriMesh {
        let mut m = self.laid();
        let lo = self.inside.unwrap_or_else(|| m.bbox().0);
        m.map(|p| [p[0] - lo[0], p[1] - lo[1], p[2] - lo[2]]);
        m
    }

    pub fn size(&self) -> [f64; 3] {
        let (lo, hi) = self.printed().bbox();
        [0, 1, 2].map(|k| hi[k] - lo[k])
    }

    /// Whether a size fits the bed, straight or turned by 45 degrees.
    pub fn fits(size: [f64; 3], bed: [f64; 3]) -> bool {
        let straight = size[0] <= bed[0] && size[1] <= bed[1] || size[1] <= bed[0] && size[0] <= bed[1];
        let turned = (size[0] + size[1]) * std::f64::consts::FRAC_1_SQRT_2 <= bed[0].min(bed[1]);
        size[2] <= bed[2] && (straight || turned)
    }
}

/// The shade for a picture, with its frame and housing. `spec` must be sanitized.
pub fn build_shade(spec: &Spec, picture: &Picture) -> (Vec<Part>, Report) {
    let (mut parts, report) = shade::Shade::new(spec, picture).build();
    parts.extend(base::build_shade_extras(spec));
    (parts, report)
}
