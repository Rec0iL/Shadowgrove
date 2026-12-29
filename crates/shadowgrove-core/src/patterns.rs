//! Pictures without a picture: ornaments for a wall, and strips for a ring round the lamp.
//!
//! Each is drawn as signed distances (negative inside) on a square or a strip.

use std::f64::consts::{PI, TAU};

use serde::{Deserialize, Serialize};

use crate::picture::Picture;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Tree,
    Mandala,
    Stars,
    Cells,
    Leaves,
    Skyline,
    Forest,
    Mountains,
}

impl Kind {
    /// Made to run round the lamp.
    pub fn ring(self) -> bool {
        matches!(self, Kind::Skyline | Kind::Forest | Kind::Mountains)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pattern {
    pub kind: Kind,
    pub seed: u32,
    /// How much there is in it, 0 to 1.
    pub detail: f64,
}

/// Small, repeatable random numbers (splitmix64).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}

/// Coordinates: height 0 to `1`, y up; width `w / h`.
struct Sheet {
    p: Picture,
    /// A strip whose ends meet.
    wraps: bool,
}

impl Sheet {
    fn new(w: usize, h: usize, wraps: bool) -> Sheet {
        Sheet { p: Picture { w, h, ink: vec![0.0; w * h], round: 0.0 }, wraps }
    }

    /// Adds (`dark`) or takes away what `sd` is negative for within the box.
    fn draw(&mut self, lo: [f64; 2], hi: [f64; 2], dark: bool, sd: impl Fn(f64, f64) -> f64) {
        let (w, h) = (self.p.w as i64, self.p.h as i64);
        let k = h as f64;
        for r in ((1.0 - hi[1]) * k - 1.0).max(0.0) as i64..(((1.0 - lo[1]) * k + 2.0) as i64).clamp(0, h) {
            for c in (lo[0] * k - 1.0).floor() as i64..=(hi[0] * k + 1.0).ceil() as i64 {
                let ci = if self.wraps { c.rem_euclid(w) } else { c };
                if ci < 0 || ci >= w {
                    continue;
                }
                let d = sd((c as f64 + 0.5) / k, 1.0 - (r as f64 + 0.5) / k) * k;
                let a = (0.5 - d).clamp(0.0, 1.0) as f32;
                let v = &mut self.p.ink[(r * w + ci) as usize];
                *v = if dark { v.max(a) } else { v.min(1.0 - a) };
            }
        }
    }

    /// A bar getting thinner from `ra` to `rb`.
    fn limb(&mut self, a: [f64; 2], b: [f64; 2], ra: f64, rb: f64) {
        let r = ra.max(rb);
        let d = [b[0] - a[0], b[1] - a[1]];
        let len2 = (d[0] * d[0] + d[1] * d[1]).max(1e-12);
        self.draw([a[0].min(b[0]) - r, a[1].min(b[1]) - r], [a[0].max(b[0]) + r, a[1].max(b[1]) + r], true, |x, y| {
            let t = (((x - a[0]) * d[0] + (y - a[1]) * d[1]) / len2).clamp(0.0, 1.0);
            (x - a[0] - d[0] * t).hypot(y - a[1] - d[1] * t) - (ra + (rb - ra) * t)
        });
    }

    /// A pointed leaf from `at` in direction `dir`.
    fn leaf(&mut self, at: [f64; 2], dir: f64, len: f64, width: f64, dark: bool) {
        let (s, c) = dir.sin_cos();
        let r = len.max(width);
        self.draw([at[0] - r, at[1] - r], [at[0] + r, at[1] + r], dark, |x, y| {
            let (dx, dy) = (x - at[0], y - at[1]);
            lens(dx * c + dy * s - len / 2.0, dy * c - dx * s, len, width)
        });
    }
}

/// Distance to a lens (two arcs), long along x, centred.
fn lens(x: f64, y: f64, len: f64, width: f64) -> f64 {
    let (a, b) = (len / 2.0, (width / 2.0).min(len / 2.0 * 0.999));
    let r = (a * a + b * b) / (2.0 * b);
    x.hypot(y.abs() + r - b) - r
}

pub fn make(p: &Pattern) -> Picture {
    let mut rng = Rng(u64::from(p.seed) * 7919 + p.kind as u64);
    let detail = if p.detail.is_finite() { p.detail.clamp(0.0, 1.0) } else { 0.5 };
    let mut s = if p.kind.ring() { Sheet::new(2400, 460, true) } else { Sheet::new(1000, 1000, false) };
    match p.kind {
        Kind::Tree => tree(&mut s, &mut rng, detail),
        Kind::Mandala => mandala(&mut s, &mut rng, detail),
        Kind::Stars => stars(&mut s, &mut rng, detail),
        Kind::Cells => cells(&mut s, &mut rng, detail),
        Kind::Leaves => leaves(&mut s, &mut rng, detail),
        Kind::Skyline => skyline(&mut s, &mut rng, detail),
        Kind::Forest => forest(&mut s, &mut rng, detail),
        Kind::Mountains => mountains(&mut s, &mut rng, detail),
    }
    if !p.kind.ring() {
        // Drawn round the middle: the picture ends where its ink does.
        let mid = |i: usize, n: usize| i as f64 + 0.5 - n as f64 / 2.0;
        let dark = s.p.ink.iter().enumerate().filter(|(_, v)| **v > 0.5);
        s.p.round = dark.map(|(i, _)| mid(i % s.p.w, s.p.w).hypot(mid(i / s.p.w, s.p.h))).fold(0.0, f64::max);
    }
    s.p
}

fn tree(s: &mut Sheet, rng: &mut Rng, detail: f64) {
    // A tree of life: crown and roots reach the ring that holds them.
    let ring = 0.475;
    s.draw([0.0, 0.0], [1.0, 1.0], true, |x, y| ((x - 0.5).hypot(y - 0.5) - ring).abs() - 0.014);
    let inside = |p: [f64; 2]| (p[0] - 0.5).hypot(p[1] - 0.5) < ring - 0.012;
    s.limb([0.5, 0.3], [0.49, 0.6], 0.05, 0.036);
    let depth = 5 + (detail * 3.0).round() as u32;
    // (from, direction, length, radius, levels left, root?)
    let mut todo = Vec::new();
    for k in 0..5 {
        let a = PI * (0.5 + (f64::from(k) - 2.0) * 0.2) + rng.range(-0.08, 0.08);
        todo.push(([0.49, 0.56 + 0.012 * f64::from(k % 2)], a, rng.range(0.13, 0.17), 0.024, depth, false));
    }
    for k in 0..6 {
        let a = -PI * (0.5 + (f64::from(k) - 2.5) * 0.17) + rng.range(-0.06, 0.06);
        todo.push(([0.5, 0.32], a, rng.range(0.1, 0.14), 0.024, 4, true));
    }
    while let Some((a, dir, len, r, left, root)) = todo.pop() {
        let b = [a[0] + dir.cos() * len, a[1] + dir.sin() * len];
        let tip = r * 0.72;
        if !inside(b) {
            // Grown into the ring.
            s.limb(a, [a[0] + dir.cos() * len, a[1] + dir.sin() * len], r, tip.max(0.005));
            continue;
        }
        s.limb(a, b, r, tip);
        if left == 0 {
            if !root {
                for turn in [-0.9, 0.0, 0.9] {
                    s.leaf([b[0] - dir.cos() * 0.004, b[1] - dir.sin() * 0.004], dir + turn, 0.045, 0.02, true);
                }
            }
            continue;
        }
        if !root && left < depth - 1 {
            s.leaf([a[0] + (b[0] - a[0]) * 0.6, a[1] + (b[1] - a[1]) * 0.6], dir + if rng.next() < 0.5 { 1.1 } else { -1.1 }, 0.042, 0.019, true);
        }
        let spread = rng.range(0.32, 0.55);
        let lean = rng.range(-0.12, 0.12);
        for side in [-1.0, 1.0] {
            todo.push((b, dir + side * spread + lean, len * rng.range(0.68, 0.86), tip, left - 1, root));
        }
    }
    s.draw([0.0, 0.0], [1.0, 1.0], false, |x, y| ring + 0.014 - (x - 0.5).hypot(y - 0.5));
}

fn mandala(s: &mut Sheet, rng: &mut Rng, detail: f64) {
    // A lotus: rings of petals laid over each other from the outside in, so each holds the next.
    let n = 8 + 2 * (rng.next() * 3.0) as u32;
    let half = PI / f64::from(n);
    let web = 0.0085;
    let rings = 3 + (detail * 2.0).round() as u32;
    let style = (rng.next() * 3.0) as u32;
    for ring in 0..rings {
        let f = f64::from(ring) / f64::from(rings);
        let r0 = 0.2 * (1.0 - f) + 0.03;
        let len = 0.475 - r0 - 0.3 * f;
        let shift = if ring % 2 == 0 { 0.0 } else { half };
        let width = (2.2 * (r0 + len * 0.52) * half.tan()).min(len * 0.8);
        for k in 0..n {
            let a = f64::from(k) * 2.0 * half + shift + PI / 2.0;
            let at = |r: f64| [0.5 + r * a.cos(), 0.5 + r * a.sin()];
            s.leaf(at(r0), a, len, width, true);
            s.leaf(at(r0 + web * 2.0), a, len - web * 4.5, width - web * 2.6, false);
            // The heart of the petal grows from its foot.
            match (style + ring) % 3 {
                0 => {
                    s.leaf(at(r0), a, len * 0.74, width * 0.5, true);
                    s.leaf(at(r0 + len * 0.36), a, len * 0.3, width * 0.24, false);
                }
                1 => {
                    for side in [-1.0, 0.0, 1.0] {
                        s.leaf(at(r0 + len * 0.06), a + side * 0.2, len * (0.76 - 0.12 * f64::abs(side)), width * 0.15, true);
                    }
                }
                _ => {
                    s.limb(at(r0), at(r0 + len * 0.62), 0.006, 0.005);
                    let (c, r) = (at(r0 + len * 0.62), width * 0.15);
                    s.draw([c[0] - r, c[1] - r], [c[0] + r, c[1] + r], true, |x, y| (x - c[0]).hypot(y - c[1]) - r);
                }
            }
        }
    }
    s.draw([0.35, 0.35], [0.65, 0.65], true, |x, y| (x - 0.5).hypot(y - 0.5) - 0.09);
}

fn stars(s: &mut Sheet, rng: &mut Rng, detail: f64) {
    s.draw([0.0, 0.0], [1.0, 1.0], true, |x, y| (x - 0.5).hypot(y - 0.5) - 0.48);
    let mut taken: Vec<([f64; 2], f64)> = Vec::new();
    let moon = [0.5 + rng.range(-0.05, 0.05), 0.76];
    taken.push((moon, 0.12));
    s.draw([moon[0] - 0.12, moon[1] - 0.12], [moon[0] + 0.12, moon[1] + 0.12], false, |x, y| {
        let full = (x - moon[0]).hypot(y - moon[1]) - 0.1;
        full.max(0.088 - (x - moon[0] - 0.045).hypot(y - moon[1] - 0.02))
    });
    let want = 24 + (detail * 90.0) as usize;
    for _ in 0..4000 {
        if taken.len() > want {
            break;
        }
        let big = rng.next().powi(3);
        let r = 0.012 + big * 0.045;
        let (a, d) = (rng.range(0.0, TAU), rng.next().sqrt() * (0.46 - r));
        let c = [0.5 + d * a.cos(), 0.5 + d * a.sin()];
        if taken.iter().any(|(q, t)| (q[0] - c[0]).hypot(q[1] - c[1]) < t + r + 0.01) {
            continue;
        }
        taken.push((c, r));
        let turn = rng.range(-0.3, 0.3);
        let points = if big > 0.25 { 5.0 } else { 4.0 };
        let dip = if points > 4.5 { 0.45 } else { 0.32 };
        s.draw([c[0] - r, c[1] - r], [c[0] + r, c[1] + r], false, |x, y| {
            let (dx, dy) = (x - c[0], y - c[1]);
            // One half ray of the star, from its tip to the dent beside it.
            let half = PI / points;
            let t = ((dx.atan2(dy) + turn).rem_euclid(2.0 * half) - half).abs();
            let (px, py) = (dx.hypot(dy) * (half - t).cos(), dx.hypot(dy) * (half - t).sin());
            let (ex, ey) = (r * dip * half.cos() - r, r * dip * half.sin());
            ((px - r) * -ey + py * ex) / -ex.hypot(ey)
        });
    }
}

fn cells(s: &mut Sheet, rng: &mut Rng, detail: f64) {
    let gap = 0.13 - 0.07 * detail;
    let mut pts: Vec<[f64; 2]> = Vec::new();
    for _ in 0..12000 {
        let p = [rng.range(-0.1, 1.1), rng.range(-0.1, 1.1)];
        if pts.iter().all(|q| (q[0] - p[0]).hypot(q[1] - p[1]) > gap) {
            pts.push(p);
        }
    }
    let web = gap * 0.11;
    // Points by square of `gap`: the two nearest are never further than two squares away.
    let across = (1.2 / gap).ceil() as i64 + 1;
    let square = |v: f64| ((v + 0.1) / gap).floor() as i64;
    let mut grid = vec![Vec::new(); (across * across) as usize];
    for (i, q) in pts.iter().enumerate() {
        grid[(square(q[1]) * across + square(q[0])) as usize].push(i);
    }
    s.draw([0.0, 0.0], [1.0, 1.0], true, |x, y| {
        let mut near = [(f64::INFINITY, 0); 2];
        let (cx, cy) = (square(x), square(y));
        for gy in (cy - 2).max(0)..=(cy + 2).min(across - 1) {
            for gx in (cx - 2).max(0)..=(cx + 2).min(across - 1) {
                for &i in &grid[(gy * across + gx) as usize] {
                    let d = (pts[i][0] - x).hypot(pts[i][1] - y);
                    if d < near[0].0 {
                        near = [(d, i), near[0]];
                    } else if d < near[1].0 {
                        near[1] = (d, i);
                    }
                }
            }
        }
        let (a, b) = (pts[near[0].1], pts[near[1].1]);
        // Leaded glass in a round frame.
        let r = (x - 0.5).hypot(y - 0.5);
        if r > 0.462 {
            return r - 0.48;
        }
        // Distance to the line between the two nearest points; thicker towards the lamp.
        let d = (near[1].0 * near[1].0 - near[0].0 * near[0].0) / (2.0 * (a[0] - b[0]).hypot(a[1] - b[1]));
        d - web * (1.5 - r)
    });
}

fn leaves(s: &mut Sheet, rng: &mut Rng, detail: f64) {
    // Twigs turning out from the middle, all the same way.
    let n = 6 + (detail * 3.0).round() as u32;
    let swirl = rng.range(0.5, 1.1) * if rng.next() < 0.5 { 1.0 } else { -1.0 };
    let gap = TAU / f64::from(n);
    for k in 0..n {
        let start = f64::from(k) * gap;
        let place = |r: f64| {
            let a = start + swirl * r / 0.47;
            [0.5 + r * a.cos(), 0.5 + r * a.sin()]
        };
        let dir = |r: f64| {
            let (a, b) = (place(r), place(r + 0.001));
            (b[1] - a[1]).atan2(b[0] - a[0])
        };
        let end = 0.385;
        for i in 0..24 {
            let at = |i: i32| f64::from(i) / 24.0 * end;
            let thick = |i: i32| 0.013 - 0.008 * f64::from(i) / 24.0;
            s.limb(place(at(i)), place(at(i + 1)), thick(i), thick(i + 1));
        }
        s.leaf(place(end - 0.004), dir(end), 0.095, 0.036, true);
        let mut r = 0.13;
        while r < end - 0.02 {
            // As long as the space to the next twig allows.
            let size = (r * gap * 0.62).clamp(0.05, 0.13);
            for side in [-1.0, 1.0] {
                let (at, d) = (place(r + if side > 0.0 { size * 0.16 } else { 0.0 }), dir(r) + side * rng.range(0.78, 0.95));
                s.leaf([at[0] - d.cos() * 0.003, at[1] - d.sin() * 0.003], d, size, size * 0.4, true);
                // The rib as a line of light, open neither at the twig nor at the tip.
                s.leaf([at[0] + d.cos() * size * 0.25, at[1] + d.sin() * size * 0.25], d, size * 0.5, size * 0.07, false);
            }
            r += size * 0.52;
        }
    }
}

fn skyline(s: &mut Sheet, rng: &mut Rng, detail: f64) {
    let total = s.p.w as f64 / s.p.h as f64;
    let ground = 0.08;
    s.draw([0.0, 0.0], [total - 1e-9, ground], true, |_, y| y - ground);
    let mut x = 0.0;
    while x < total - 0.05 {
        let w = rng.range(0.09, 0.2).min(total - x);
        let tall = rng.next();
        let h = 0.28 + 0.52 * tall * tall + rng.range(0.0, 0.1);
        let c = x + w / 2.0;
        s.draw([x, 0.0], [x + w, h], true, |px, py| ((px - c).abs() - w / 2.0 - 0.002).max(py - h));
        match (rng.next() * 5.0) as u32 {
            0 => {
                // A spire.
                let up = h + rng.range(0.08, 0.16);
                s.draw([x, h - 0.01], [x + w, up], true, |px, py| {
                    ((px - c).abs() - w * 0.36 * ((up - py) / (up - h)).clamp(0.0, 1.0)).max(h - 0.01 - py)
                });
            }
            1 => s.limb([c, h - 0.02], [c, (h + rng.range(0.08, 0.15)).min(0.98)], 0.009, 0.006),
            2 => {
                let (w2, h2) = (w * 0.55, h + 0.06);
                s.draw([c - w2 / 2.0, h - 0.01], [c + w2 / 2.0, h2], true, |px, py| {
                    ((px - c).abs() - w2 / 2.0).max(py - h2).max(h - 0.01 - py)
                });
            }
            3 => s.draw([x, h - 0.01], [x + w, h + w / 2.0], true, |px, py| {
                (px - c).hypot(py - h) - w * 0.42
            }),
            _ => {}
        }
        // Lit windows.
        let pitch = 0.05 - 0.014 * detail;
        let cols = ((w - 0.02) / pitch).floor().max(1.0);
        let rows = ((h - ground - 0.03) / (pitch * 1.25)).floor();
        let lit = 0.35 + 0.4 * detail;
        for r in 0..rows as u32 {
            for k in 0..cols as u32 {
                if rng.next() > lit {
                    continue;
                }
                let cx = c + (f64::from(k) - (cols - 1.0) / 2.0) * pitch;
                let cy = ground + 0.03 + (f64::from(r) + 0.5) * pitch * 1.25;
                let (a, b) = (pitch * 0.29, pitch * 0.4);
                s.draw([cx - a, cy - b], [cx + a, cy + b], false, |px, py| {
                    ((px - cx).abs() - a).max((py - cy).abs() - b)
                });
            }
        }
        x += w;
    }
}

fn forest(s: &mut Sheet, rng: &mut Rng, detail: f64) {
    let total = s.p.w as f64 / s.p.h as f64;
    let hill = rng.range(0.0, TAU);
    let ground = move |x: f64| 0.13 + 0.035 * (x / total * TAU * 3.0 + hill).sin();
    s.draw([0.0, 0.0], [total - 1e-9, 0.2], true, |x, y| y - ground(x));
    let n = 26 + (detail * 26.0) as u32;
    for k in 0..n {
        let x = (f64::from(k) + rng.range(0.1, 0.9)) / f64::from(n) * total;
        let h = rng.range(0.3, 0.8);
        let base = ground(x) - 0.02;
        s.limb([x, base], [x, base + h * 0.5], 0.011, 0.008);
        let tiers = 5 + (h * 5.0) as u32;
        for t in 0..tiers {
            let f = f64::from(t) / f64::from(tiers);
            let y0 = base + h * (0.16 + 0.8 * f);
            let th = h * 1.5 / f64::from(tiers);
            let half = h * 0.23 * (1.0 - f) + 0.01;
            // A drooping skirt of branches.
            s.draw([x - half, y0 - 0.02], [x + half, y0 + th], true, |px, py| {
                let u = (px - x).abs();
                let up = ((py - y0) / th).clamp(0.0, 1.0);
                (u - half * (1.0 - up).powf(1.25)).max((y0 + 0.3 * (half - u) * 0.35 - py) * 0.9) * 0.7
            });
        }
    }
}

fn mountains(s: &mut Sheet, rng: &mut Rng, detail: f64) {
    let total = s.p.w as f64 / s.p.h as f64;
    let peaks = 7 + (detail * 5.0) as u32;
    let mut tops = Vec::new();
    for k in 0..peaks {
        tops.push([(f64::from(k) + rng.range(0.25, 0.75)) / f64::from(peaks) * total, rng.range(0.42, 0.9)]);
    }
    let waves: Vec<(f64, f64)> = (0..6).map(|k| (rng.range(0.0, TAU), 0.02 / f64::from(k + 1))).collect();
    let rough = move |x: f64| {
        waves.iter().enumerate().map(|(k, (p, a))| a * (x / total * TAU * (11.0 * (k + 1) as f64) + p).sin()).sum::<f64>()
    };
    let away = move |x: f64, t: f64| {
        let d = (x - t).rem_euclid(total);
        d.min(total - d)
    };
    let slope = 1.15;
    let tops2 = tops.clone();
    let rough2 = rough.clone();
    let line = move |x: f64| tops2.iter().map(|t| t[1] - slope * away(x, t[0])).fold(0.16, f64::max) + rough2(x) * 0.8;
    s.draw([0.0, 0.0], [total - 1e-9, 1.0], true, |x, y| (y - line(x)) * 0.6);
    for t in tops.iter().filter(|t| t[1] > 0.5) {
        // Snow below the ridge, with a ragged lower edge; the ridge line itself stays.
        let r = t[1] * 0.2;
        s.draw([t[0] - r, t[1] - r * 1.6], [t[0] + r, t[1]], false, |x, y| {
            let u = x - t[0];
            let ragged = 0.3 * r * ((u / r * 9.0).sin().abs() + 0.6 * (u / r * 17.0).sin().abs());
            (y - line(x) + 0.03).max(t[1] - r * 1.3 + ragged - y) * 0.6
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, Pattern, make};

    fn check(kind: Kind) {
        for seed in 1..4 {
            let p = Pattern { kind, seed, detail: 0.5 };
            let a = make(&p);
            let dark = a.ink.iter().filter(|&&v| v > 0.5).count() as f64 / a.ink.len() as f64;
            assert!((0.08..0.92).contains(&dark), "{kind:?} {seed}: {dark}");
            assert_eq!(a, make(&p), "the same seed draws the same");
        }
    }

    macro_rules! draws {
        ($($name:ident $kind:ident),*) => { $(#[test] fn $name() { check(Kind::$kind) })* };
    }
    draws!(tree Tree, mandala Mandala, stars Stars, cells Cells, leaves Leaves, skyline Skyline, forest Forest, mountains Mountains);
}
