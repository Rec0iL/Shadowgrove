//! The picture whose shadow is wanted.

use std::f64::consts::TAU;

use crate::spec::{Layout, Placement};

/// Darkness per pixel, 0 (light) to 1 (shadow), rows from the top.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub ink: Vec<f32>,
    /// Pixels from the middle to the edge of a round picture; 0 for one that fills its rectangle.
    pub round: f64,
}

impl Picture {
    /// From 8-bit darkness (255: shadow).
    pub fn from_bytes(w: usize, h: usize, bytes: &[u8]) -> Option<Picture> {
        (w > 0 && h > 0 && bytes.len() == w * h)
            .then(|| Picture { w, h, ink: bytes.iter().map(|&b| f32::from(b) / 255.0).collect(), round: 0.0 })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.ink.iter().map(|v| (v * 255.0).round() as u8).collect()
    }

    /// Inverted, blurred and shifted so that 0.5 is the outline.
    pub fn prepared(&self, p: &Placement) -> Picture {
        let mut ink = if p.surround { self.run_on(p.layout == Layout::Ring) } else { self.ink.clone() };
        if p.invert {
            for v in &mut ink {
                *v = 1.0 - *v;
            }
        }
        let r = p.smooth.round() as usize;
        if r > 0 {
            let round = p.layout == Layout::Ring;
            for _ in 0..2 {
                blur(&mut ink, self.w, self.h, 1, self.w, r, round);
                blur(&mut ink, self.h, self.w, self.w, 1, r, false);
            }
        }
        let shift = 0.5 - p.threshold as f32;
        for v in &mut ink {
            *v = (*v + shift).clamp(0.0, 1.0);
        }
        Picture { ink, ..*self }
    }

    /// The ink with what lies just inside its edge going on past it. The edge itself is soft: made darker or
    /// blurred, it would leave a thin line of light before the shadow that surrounds the picture.
    /// The preview does the same (picture.ts). `ring`: left and right are no edges.
    fn run_on(&self, ring: bool) -> Vec<f32> {
        let (w, h) = (self.w, self.h);
        let inside = |i: usize, n: usize| i.clamp(2.min((n - 1) / 2), n - 1 - 2.min((n - 1) / 2));
        let (mx, my) = (w as f64 / 2.0, h as f64 / 2.0);
        let from = |x: usize, y: usize| {
            if ring || self.round <= 2.0 {
                return (if ring { x } else { inside(x, w) }, inside(y, h));
            }
            let (dx, dy) = (x as f64 + 0.5 - mx, y as f64 + 0.5 - my);
            let far = dx.hypot(dy);
            if far <= self.round - 1.0 {
                return (x, y);
            }
            let k = (self.round - 2.0) / far;
            ((mx + dx * k) as usize, (my + dy * k) as usize)
        };
        (0..w * h).map(|i| from(i % w, i / w)).map(|(x, y)| self.ink[y * w + x]).collect()
    }

    fn at(&self, x: i64, y: i64, outside: f64) -> f64 {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            outside
        } else {
            f64::from(self.ink[y as usize * self.w + x as usize])
        }
    }

    /// `wrap`: the left edge follows the right one. Otherwise it is as dark as `outside` there.
    #[inline]
    fn sample(&self, x: f64, y: f64, wrap: bool, outside: f64) -> f64 {
        let (x, y) = (x - 0.5, y - 0.5);
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let (x0, y0) = (x.floor() as i64, y.floor() as i64);
        if x0 >= 0 && y0 >= 0 && x0 + 1 < self.w as i64 && y0 + 1 < self.h as i64 {
            let i = y0 as usize * self.w + x0 as usize;
            let [a, b, c, d] = [i, i + 1, i + self.w, i + self.w + 1].map(|i| f64::from(self.ink[i]));
            return (a * (1.0 - fx) + b * fx) * (1.0 - fy) + (c * (1.0 - fx) + d * fx) * fy;
        }
        let col = |x: i64| if wrap { x.rem_euclid(self.w as i64) } else { x };
        let (a, b) = (col(x0), col(x0 + 1));
        let at = |x, y| self.at(x, y, outside);
        (at(a, y0) * (1.0 - fx) + at(b, y0) * fx) * (1.0 - fy) + (at(a, y0 + 1) * (1.0 - fx) + at(b, y0 + 1) * fx) * fy
    }

    /// Darkness wanted at a point of the wall. `inner`: where a ring starts.
    pub fn wanted(&self, p: &Placement, inner: f64, x: f64, y: f64) -> f64 {
        self.placed(p, inner).at(x, y)
    }

    pub fn placed(&self, p: &Placement, inner: f64) -> Placed<'_> {
        let (s, c) = p.rotation.to_radians().sin_cos();
        let k = self.w as f64 / p.width;
        Placed { p: self, on: p.clone(), inner, s: s * k, c: c * k, outside: f64::from(u8::from(p.surround)) }
    }
}

/// A picture on the wall, worked out as far as it is the same for every point.
pub struct Placed<'a> {
    p: &'a Picture,
    on: Placement,
    inner: f64,
    s: f64,
    c: f64,
    outside: f64,
}

impl Placed<'_> {
    #[inline]
    pub fn at(&self, x: f64, y: f64) -> f64 {
        if self.on.layout == Layout::Ring {
            return self.round(x.hypot(y), self.turn(x, y));
        }
        if self.p.ink.is_empty() {
            return 0.0;
        }
        let (dx, dy) = (x - self.on.x, y - self.on.y);
        let (w, h) = (self.p.w as f64, self.p.h as f64);
        let (px, py) = (dx * self.c + dy * self.s, dy * self.c - dx * self.s);
        // What surrounds a round picture begins at its circle, not at the rectangle round it.
        let (far, round) = (px * px + py * py, self.p.round);
        if round > 0.0 && far >= (round + 0.5).powi(2) {
            return self.outside;
        }
        let ink = self.p.sample(w / 2.0 + px, h / 2.0 - py, false, self.outside);
        if round > 0.0 && far > (round - 0.5).powi(2) { ink + (self.outside - ink) * (far.sqrt() - round + 0.5) } else { ink }
    }

    /// The column of a ring picture in the direction of a point.
    pub fn turn(&self, x: f64, y: f64) -> f64 {
        // Clockwise from the top, so a strip reads from left to right.
        let turn = (x.atan2(y) + self.on.rotation.to_radians()) / TAU * f64::from(self.on.ring_repeat);
        turn.rem_euclid(1.0) * self.p.w as f64
    }

    /// A ring picture `far` from the lamp's axis.
    pub fn round(&self, far: f64, turn: f64) -> f64 {
        let out = (far - self.inner) / self.on.ring_height;
        if self.p.ink.is_empty() {
            return 0.0;
        }
        if out <= 0.0 {
            return 1.0;
        }
        // The lowest row runs on down to the lamp.
        let h = self.p.h as f64;
        self.p.sample(turn, ((1.0 - out) * h).min(h - 0.5), true, self.outside)
    }
}

/// Running mean over `2r + 1` along lines of `n` values `step` apart; `lines` lines `stride` apart.
fn blur(v: &mut [f32], n: usize, lines: usize, step: usize, stride: usize, r: usize, round: bool) {
    let mut src = vec![0.0f32; n];
    let size = (2 * r + 1) as f32;
    for l in 0..lines {
        for (i, s) in src.iter_mut().enumerate() {
            *s = v[l * stride + i * step];
        }
        let get = |i: i64| {
            let n = n as i64;
            src[if round { i.rem_euclid(n) } else { i.clamp(0, n - 1) } as usize]
        };
        let mut sum: f32 = (-(r as i64)..=r as i64).map(get).sum();
        for i in 0..n {
            v[l * stride + i * step] = sum / size;
            sum += get(i as i64 + r as i64 + 1) - get(i as i64 - r as i64);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placement_moves_scales_and_turns() {
        // Only the top right quarter is dark.
        let p = Picture::from_bytes(2, 2, &[0, 255, 0, 0]).unwrap();
        let mut at = Placement { width: 200.0, x: 10.0, y: 20.0, ..Default::default() };
        assert!(p.wanted(&at, 0.0, 60.0, 70.0) > 0.99);
        assert!(p.wanted(&at, 0.0, 60.0, -30.0) < 0.01);
        assert!(p.wanted(&at, 0.0, 200.0, 70.0) < 0.01);
        at.surround = true;
        assert!(p.wanted(&at, 0.0, 200.0, 70.0) > 0.99 && p.wanted(&at, 0.0, 60.0, -30.0) < 0.01);
        // A quarter turn counter-clockwise brings it to the top left.
        at.rotation = 90.0;
        assert!(p.wanted(&at, 0.0, -40.0, 70.0) > 0.99);
    }

    #[test]
    fn no_light_between_a_dark_edge_and_the_dark_around_it() {
        use crate::patterns::{Kind, Pattern, make};
        // A disc, and a square with the soft border a picture of the user's has.
        let n = 60;
        let soft = |i: usize| i % n == 0 || i % n == n - 1 || i / n == 0 || i / n == n - 1;
        let square = Picture::from_bytes(n, n, &(0..n * n).map(|i| if soft(i) { 0 } else { 255 }).collect::<Vec<_>>()).unwrap();
        for (p, edge) in [(make(&Pattern { kind: Kind::Stars, seed: 1, detail: 0.4 }), 480.0), (square, 30.0)] {
            for (threshold, smooth) in [(0.5, 0.0), (0.95, 0.0), (0.7, 5.0), (0.5, 20.0)] {
                let at = Placement { width: p.w as f64, surround: true, threshold, smooth, ..Default::default() };
                let q = p.prepared(&at);
                // Towards 20 degrees neither has anything but dark at its edge.
                let (s, c) = 20f64.to_radians().sin_cos();
                let far = if p.round > 0.0 { edge } else { edge / c };
                for k in -30..30 {
                    let d = far + f64::from(k) * 0.1;
                    assert!(q.wanted(&at, 0.0, d * c, d * s) > 0.5, "{edge} {threshold} {smooth}: {k}");
                }
            }
        }
    }

    #[test]
    fn a_ring_reads_clockwise_with_its_ground_at_the_lamp() {
        // Left half of the strip is dark only at the bottom, the right half all the way up.
        let p = Picture::from_bytes(4, 2, &[0, 0, 255, 255, 255, 255, 255, 255]).unwrap();
        let at = Placement { layout: Layout::Ring, ring_height: 100.0, ..Default::default() };
        assert_eq!(p.wanted(&at, 50.0, 0.0, 30.0), 1.0);
        assert!(p.wanted(&at, 50.0, 130.0, 0.0) < 0.01, "first half of the strip: right of the lamp");
        assert!(p.wanted(&at, 50.0, -110.0, 0.0) > 0.99);
        assert!(p.wanted(&at, 50.0, -200.0, 0.0) < 0.01);
    }
}
