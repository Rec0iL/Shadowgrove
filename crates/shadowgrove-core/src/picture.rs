//! The picture whose shadow is wanted.

use std::f64::consts::TAU;

use crate::spec::{Layout, Placement};

/// Darkness per pixel, 0 (light) to 1 (shadow), rows from the top.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub ink: Vec<f32>,
}

impl Picture {
    /// From 8-bit darkness (255: shadow).
    pub fn from_bytes(w: usize, h: usize, bytes: &[u8]) -> Option<Picture> {
        (w > 0 && h > 0 && bytes.len() == w * h)
            .then(|| Picture { w, h, ink: bytes.iter().map(|&b| f32::from(b) / 255.0).collect() })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.ink.iter().map(|v| (v * 255.0).round() as u8).collect()
    }

    /// Inverted, blurred and shifted so that 0.5 is the outline.
    pub fn prepared(&self, p: &Placement) -> Picture {
        let mut ink = self.ink.clone();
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
        Picture { w: self.w, h: self.h, ink }
    }

    fn at(&self, x: i64, y: i64) -> f64 {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            0.0
        } else {
            f64::from(self.ink[y as usize * self.w + x as usize])
        }
    }

    /// `wrap`: the left edge follows the right one. Otherwise there is light outside.
    fn sample(&self, x: f64, y: f64, wrap: bool) -> f64 {
        let (x, y) = (x - 0.5, y - 0.5);
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let (x0, y0) = (x.floor() as i64, y.floor() as i64);
        let col = |x: i64| if wrap { x.rem_euclid(self.w as i64) } else { x };
        let (a, b) = (col(x0), col(x0 + 1));
        (self.at(a, y0) * (1.0 - fx) + self.at(b, y0) * fx) * (1.0 - fy)
            + (self.at(a, y0 + 1) * (1.0 - fx) + self.at(b, y0 + 1) * fx) * fy
    }

    /// Darkness wanted at a point of the wall. `inner`: where a ring starts.
    pub fn wanted(&self, p: &Placement, inner: f64, x: f64, y: f64) -> f64 {
        if self.ink.is_empty() {
            return 0.0;
        }
        let (w, h) = (self.w as f64, self.h as f64);
        match p.layout {
            Layout::Flat => {
                let (s, c) = p.rotation.to_radians().sin_cos();
                let (dx, dy) = (x - p.x, y - p.y);
                let k = w / p.width;
                self.sample(w / 2.0 + (dx * c + dy * s) * k, h / 2.0 - (dy * c - dx * s) * k, false)
            }
            Layout::Ring => {
                let out = (x.hypot(y) - inner) / p.ring_height;
                if out <= 0.0 {
                    return 1.0;
                }
                // Clockwise from the top, so a strip reads from left to right.
                let turn = (x.atan2(y) + p.rotation.to_radians()) / TAU * f64::from(p.ring_repeat);
                let v = (1.0 - out) * h;
                // The lowest row runs on down to the lamp.
                self.sample(turn.rem_euclid(1.0) * w, v.min(h - 0.5), true)
            }
        }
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
        // A quarter turn counter-clockwise brings it to the top left.
        at.rotation = 90.0;
        assert!(p.wanted(&at, 0.0, -40.0, 70.0) > 0.99);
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
