//! The shade's outline as seen from the front: a circle or flat sides, regular or stretched.
//!
//! `tall` stretches it up and down. Seen from the axis that changes nothing about which ray meets
//! which side, so everything that only follows rays works on the squeezed, regular outline. What has
//! a thickness or a gap of its own is moved square to the sides instead.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use manifold_rust::linalg::Vec2;

use crate::spec::Spec;

/// Flat pieces a stretched circle is made of.
const FACETS: u32 = 360;

/// One flat piece of the outline.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Side {
    /// Outwards, and along it counter-clockwise.
    pub n: [f64; 2],
    pub t: [f64; 2],
    /// From the axis, square to it.
    pub d: f64,
    /// Where it begins and ends along `t`, measured from the point nearest the axis.
    pub from: f64,
    pub to: f64,
}

impl Side {
    pub fn long(&self) -> f64 {
        self.to - self.from
    }

    fn between(a: [f64; 2], b: [f64; 2]) -> Side {
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        let t = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        let n = [t[1], -t[0]];
        let along = |p: [f64; 2]| p[0] * t[0] + p[1] * t[1];
        Side { n, t, d: a[0] * n[0] + a[1] * n[1], from: along(a), to: along(b) }
    }
}

impl Spec {
    /// Not stretched: all sides are equal.
    pub fn regular(&self) -> bool {
        self.tall == 1.0
    }

    /// The one corner lamp there was before there were other shapes.
    pub(crate) fn diamond(&self) -> bool {
        self.sides == 4 && self.pointed && self.regular()
    }

    /// Corners of the shade's inside, counter-clockwise; side `k` runs from corner `k` to the next.
    pub(crate) fn corners(&self) -> Vec<[f64; 2]> {
        let (n, r, first) = if self.round() {
            (FACETS, self.half, 0.0)
        } else {
            (self.sides, self.half / self.half_angle().cos(), self.turned() - FRAC_PI_2 - self.half_angle())
        };
        (0..n)
            .map(|k| {
                let a = first + f64::from(k) / f64::from(n) * TAU;
                [r * a.cos(), r * a.sin() * self.tall]
            })
            .collect()
    }

    /// `turn` for the bed: what stands on a corner lies along its edge there, which takes less room.
    pub(crate) fn laid(&self, turn: [[f64; 4]; 3]) -> [[f64; 4]; 3] {
        if !self.pointed || self.cornered() {
            return turn;
        }
        let (sin, cos) = self.tall.atan().sin_cos();
        let [x, y, z] = turn;
        [[0, 1, 2, 3].map(|k| x[k] * cos + y[k] * sin), [0, 1, 2, 3].map(|k| y[k] * cos - x[k] * sin), z]
    }

    pub(crate) fn flats(&self) -> Vec<Side> {
        let c = self.corners();
        (0..c.len()).map(|k| Side::between(c[k], c[(k + 1) % c.len()])).collect()
    }

    /// From the axis to the nearest and to the furthest point of the shade's inside.
    pub fn nearest(&self) -> f64 {
        if self.round() {
            self.half * self.tall.min(1.0)
        } else if self.regular() {
            self.half
        } else {
            self.flats().iter().map(|s| s.d).fold(f64::INFINITY, f64::min)
        }
    }

    pub fn furthest(&self) -> f64 {
        if self.regular() {
            self.half / self.half_angle().cos()
        } else {
            self.corners().iter().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max)
        }
    }

    /// Width and height of the shade's inside from the front.
    pub fn size(&self) -> [f64; 2] {
        if self.round() {
            return [2.0 * self.half, 2.0 * self.half * self.tall];
        }
        let c = self.corners();
        [0, 1].map(|k| c.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max) - c.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min))
    }

    /// Distance from the axis in units where the shade's inside is at `half`.
    pub fn apothem(&self, x: f64, y: f64) -> f64 {
        let y = y / self.tall;
        if self.round() {
            x.hypot(y)
        } else {
            (0..self.sides).map(|k| self.axes(k).0).map(|n| x * n[0] + y * n[1]).fold(f64::NEG_INFINITY, f64::max)
        }
    }

    /// Outward and sideways direction of flat side `k` before it is stretched; side 0 faces down, or to
    /// the lower right if the lamp stands on a corner.
    pub(crate) fn axes(&self, k: u32) -> ([f64; 2], [f64; 2]) {
        let a = self.turned() - FRAC_PI_2 + f64::from(k) * 2.0 * self.half_angle();
        ([a.cos(), a.sin()], [-a.sin(), a.cos()])
    }

    /// How far a point is inside the outline whose sides are at `half` (the shade's: at `self.half`).
    pub(crate) fn inside(&self, half: f64) -> impl Fn(f64, f64) -> f64 + use<> {
        let (round, regular, by) = (self.round(), self.regular(), half - self.half);
        // Of regular sides only the directions count.
        let sides: Vec<([f64; 2], f64)> = if !regular {
            self.flats().iter().map(|s| (s.n, s.d)).collect()
        } else {
            (0..self.sides).map(|k| (self.axes(k).0, 0.0)).collect()
        };
        move |x, y| {
            if !regular {
                return sides.iter().map(|(n, d)| d - n[0] * x - n[1] * y).fold(f64::INFINITY, f64::min) + by;
            }
            half - if round { x.hypot(y) } else { sides.iter().map(|(n, _)| x * n[0] + y * n[1]).fold(f64::NEG_INFINITY, f64::max) }
        }
    }

    /// How far out the flat side is that a point of the shade's inside lies on.
    pub(crate) fn flat_at(&self, p: [f64; 2]) -> Option<f64> {
        let off = |s: &Side| (s.d - s.n[0] * p[0] - s.n[1] * p[1]).abs();
        (!self.round()).then(|| self.flats().iter().min_by(|a, b| off(a).total_cmp(&off(b))).map(|s| s.d))?
    }

    /// The outline with its flat sides (or the circle) at `half` from the axis; a stretched one with
    /// all of them moved as far as that is from the shade's inside.
    pub(crate) fn outline(&self, half: f64) -> Vec<Vec2> {
        if !self.regular() {
            return self.moved(half - self.half).into_iter().map(|p| Vec2::new(p[0], p[1])).collect();
        }
        let (n, r, turn) = if self.round() {
            (180, half, 0.0)
        } else {
            (self.sides, half / self.half_angle().cos(), -FRAC_PI_2 - self.half_angle() + self.turned())
        };
        (0..n)
            .map(|k| {
                let a = turn + f64::from(k) / f64::from(n) * TAU;
                Vec2::new(r * a.cos(), r * a.sin())
            })
            .collect()
    }

    /// The corners with every side `by` further out.
    fn moved(&self, by: f64) -> Vec<[f64; 2]> {
        let (c, sides) = (self.corners(), self.flats());
        (0..c.len())
            .map(|k| {
                let (a, b) = (sides[(k + c.len() - 1) % c.len()].n, sides[k].n);
                let far = by / (1.0 + a[0] * b[0] + a[1] * b[1]);
                [c[k][0] + far * (a[0] + b[0]), c[k][1] + far * (a[1] + b[1])]
            })
            .collect()
    }

    /// Where the magnets sit: in the corners, or four round the circle. In a corner of the room the
    /// fold runs through the middle: what would lie there moves to the middle of the next sides.
    pub(crate) fn magnet_spots(&self) -> Vec<[f64; 2]> {
        let half = self.base_half() - self.magnet_d / 2.0 - 2.6;
        if self.cornered() && self.diamond() {
            return (0..4).map(|k| self.axes(k).0.map(|v| v * half)).collect();
        }
        if self.cornered() && !self.round() {
            let (c, n) = (self.moved(half - self.half), self.sides as usize);
            let off = |p: &[f64; 2]| p[0].abs() > self.magnet_d + 4.0;
            let mut spots: Vec<[f64; 2]> = c.iter().copied().filter(off).collect();
            if spots.len() < 4 {
                spots.extend((0..n).map(|k| [0, 1].map(|i| (c[k][i] + c[(k + 1) % n][i]) / 2.0)).filter(off));
            }
            return spots;
        }
        if !self.regular() {
            let c = self.moved(half - self.half);
            let quarter = c.len() / 4;
            return if self.round() { (0..4).map(|k| c[quarter / 2 + k * quarter]).collect() } else { c };
        }
        let (n, r, turn) = if self.round() {
            (4, half, PI / 4.0)
        } else {
            (self.sides, half / self.half_angle().cos(), -FRAC_PI_2 - self.half_angle() + self.turned())
        };
        (0..n)
            .map(|k| {
                let a = turn + f64::from(k) / f64::from(n) * TAU;
                [r * a.cos(), r * a.sin()]
            })
            .collect()
    }

    /// Direction, middle along the side and half width of each glue tab: one per side, or four round
    /// the circle.
    pub(crate) fn tabs(&self) -> Vec<[f64; 3]> {
        let w = self.tab_width / 2.0;
        if self.round() {
            let w = w / self.slant();
            return (0..4).map(|k| [-FRAC_PI_2 + f64::from(k) / 4.0 * TAU, 0.0, w]).collect();
        }
        if self.regular() && (self.diamond() || !self.cornered()) {
            let n = f64::from(self.sides);
            return (0..self.sides).map(|k| [-FRAC_PI_2 + self.turned() + f64::from(k) / n * TAU, 0.0, w / self.slant()]).collect();
        }
        self.flats().iter().map(|s| [s.n[1].atan2(s.n[0]), (s.from + s.to) / 2.0, (w / self.along(s)).min(s.long() / 2.0)]).collect()
    }

    /// How much longer a side is along its lower edge than seen from the front: in a corner it goes up
    /// the walls.
    fn along(&self, s: &Side) -> f64 {
        if self.cornered() { 1.0f64.hypot(s.t[0]) } else { 1.0 }
    }

    /// The same for the diamond's sides and for the most of a circle.
    fn slant(&self) -> f64 {
        if self.cornered() { 1.5f64.sqrt() } else { 1.0 }
    }

    /// The widest glue tab: a whole side, or a quarter of a round lamp.
    pub fn tab_room(&self) -> f64 {
        if self.round() {
            return self.nearest() * self.slant() * std::f64::consts::SQRT_2;
        }
        if self.regular() && (self.diamond() || !self.cornered()) {
            return self.half * self.slant() * 2.0 * self.half_angle().tan();
        }
        self.flats().iter().map(|s| s.long() * self.along(s)).fold(0.0, f64::max)
    }

    /// How far the outline at `half` reaches up (1) or down (-1) at `x` beside the middle.
    pub(crate) fn reaches(&self, half: f64, x: f64, way: f64) -> f64 {
        let by = half - self.half;
        let rest = |s: &Side| (s.d + by - s.n[0].abs() * x) / (s.n[1] * way);
        self.flats().iter().filter(|s| s.n[1] * way > 1e-9).map(rest).fold(f64::INFINITY, f64::min)
    }
}
