//! From picture to shade: which rays the shade must stop, and the solid that stops them.
//!
//! Every point of the shade is only ever moved along its own ray from the light, so neither the
//! wall's thickness nor the folds of a hidden picture change the shadow.

use std::f64::consts::{FRAC_PI_2, TAU};

use serde::Serialize;

use crate::mesh::TriMesh;
use crate::picture::Picture;
use crate::raster::{Field, Ties};
use crate::spec::{Layout, Mode, Power, Side, Spec};
use crate::trace::outlines;
use crate::{Group, Part};

/// The picture disc of a ceiling lamp: closed rim, and play in the shade.
pub const RIM: f64 = 4.0;
pub const DISC_PLAY: f64 = 0.25;
/// Loose bits below this (mm²) are not worth a bridge.
const CRUMB: f64 = 1.2;

#[derive(Debug, Clone, Default, Serialize)]
pub struct Report {
    /// Bits that would have fallen out, and how many still would.
    pub islands: usize,
    pub loose: usize,
    pub crumbs: usize,
    /// Bridges as they run on the shade.
    pub bridges: Vec<[[f64; 3]; 2]>,
    /// Shares of the picture's dark area the lamp cannot show.
    pub behind_base: f64,
    pub out_of_reach: f64,
    /// Outlines on the wall (unfolded round a corner): what the base covers, how far light reaches.
    pub dead_zone: Vec<[f64; 2]>,
    pub reach: Vec<[f64; 2]>,
    pub shade_height: f64,
    pub strip: f64,
}

pub struct Shade<'a> {
    s: &'a Spec,
    p: Picture,
}

impl<'a> Shade<'a> {
    pub fn new(s: &'a Spec, picture: &Picture) -> Self {
        Shade { s, p: picture.prepared(&s.placement) }
    }

    /// Length of the shade's inside, once round.
    fn around(&self) -> f64 {
        if self.s.round() { TAU * self.s.half } else { self.side() * f64::from(self.s.sides) }
    }

    fn side(&self) -> f64 {
        2.0 * self.s.half * self.s.half_angle().tan()
    }

    /// Outward and sideways direction of flat side `k`; side 0 faces down.
    fn axes(&self, k: u32) -> ([f64; 2], [f64; 2]) {
        let a = -FRAC_PI_2 + f64::from(k) * 2.0 * self.s.half_angle();
        ([a.cos(), a.sin()], [-a.sin(), a.cos()])
    }

    /// The inside of the shade, `u` along it (counter-clockwise from the front) and `v` up.
    fn surface(&self, u: f64, v: f64) -> [f64; 3] {
        let d = self.s.half;
        if self.s.round() {
            let a = FRAC_PI_2 + u / d;
            return [d * a.cos(), d * a.sin(), v];
        }
        let side = self.side();
        let k = (u / side).floor().clamp(0.0, f64::from(self.s.sides) - 1.0);
        let (n, t) = self.axes(k as u32);
        let x = u - (k + 0.5) * side;
        [n[0] * d + t[0] * x, n[1] * d + t[1] * x, v]
    }

    /// Where the ray through `p` lands: on the wall or ceiling as seen by someone looking at it;
    /// a second wall is folded flat beside the first.
    pub fn lands(&self, p: [f64; 3]) -> Option<[f64; 2]> {
        let h = self.s.led_height;
        let up = p[2] - h;
        if self.s.mode == Mode::Ceiling {
            let k = (self.s.ceiling - h) / up;
            // Seen from below, left and right change places.
            return (up > 1e-6).then(|| [-p[0] * k, p[1] * k]);
        }
        let wall = if up < -1e-6 { h / -up } else { f64::INFINITY };
        if self.s.mode == Mode::Corner {
            let way = if self.s.corner_side == Side::Right { 1.0 } else { -1.0 };
            let k = self.s.corner / (p[0] * way);
            if p[0] * way > 1e-9 && k < wall {
                return Some([way * (self.s.corner + h + up * k), p[1] * k]);
            }
        }
        wall.is_finite().then(|| [p[0] * wall, p[1] * wall])
    }

    /// Distance from the axis in units where the shade's inside is at `half`.
    fn apothem(&self, x: f64, y: f64) -> f64 {
        if self.s.round() {
            x.hypot(y)
        } else {
            (0..self.s.sides).map(|k| self.axes(k).0).map(|n| x * n[0] + y * n[1]).fold(f64::NEG_INFINITY, f64::max)
        }
    }

    /// Radius on the wall where a ring picture has its ground.
    fn ground(&self) -> f64 {
        let s = self.s;
        if s.mode == Mode::Ceiling {
            (s.half - DISC_PLAY - RIM) * (s.ceiling - s.led_height) / (s.disc_height - s.led_height)
        } else {
            s.half / s.half_angle().cos() * s.led_height / (s.led_height - s.strip())
        }
    }

    fn wanted(&self, at: Option<[f64; 2]>, ground: f64) -> f64 {
        let Some([x, y]) = at else { return 0.0 };
        if self.s.mode == Mode::Ceiling && self.s.placement.layout == Layout::Ring {
            // Looking up from below: the ground runs along the rim, everything grows inwards.
            let r = x.hypot(y).max(1e-9);
            let k = (2.0 * ground - r).max(0.0) / r;
            return self.p.wanted(&self.s.placement, ground, -x * k, y * k);
        }
        self.p.wanted(&self.s.placement, ground, x, y)
    }

    /// Tallest the shade may get.
    fn limit(&self) -> f64 {
        let s = self.s;
        // In a corner the rays level with the light still meet the second wall.
        if s.mode == Mode::Corner { s.led_height } else { (s.led_height * s.reach).max(s.strip() + 2.0) }
    }

    /// Openings the switch and the USB plug need at the shade's lower edge: middle, half width,
    /// top of the straight part.
    fn notches(&self) -> Vec<(f64, f64, f64)> {
        let s = self.s;
        let at = |k: u32, angle: f64| {
            if s.round() { (angle - FRAC_PI_2).rem_euclid(TAU) * s.half } else { (f64::from(k) + 0.5) * self.side() }
        };
        let mut n = vec![(at(s.switch_side(), s.switch_angle()), s.switch_head / 2.0 + 0.9, s.switch_z())];
        if s.power == Power::UsbC {
            n.push((at(0, -FRAC_PI_2), 7.0, crate::base::USB_Z));
        }
        n
    }

    fn band(&self, from: f64, to: f64, wraps: bool) -> Field {
        let s = self.s;
        let strip = s.strip();
        let nu = ((to - from) / s.cell).round().max(8.0) as usize;
        let nv = ((self.limit() / s.cell).ceil() as usize).max(8);
        let (dx, dy) = ((to - from) / nu as f64, self.limit() / nv as f64);
        let ground = self.ground();
        let mut f = Field { w: nu + 1, h: nv + 1, dx, dy, v: Vec::with_capacity((nu + 1) * (nv + 1)), wraps };
        let margin = ((s.min_width + s.bridge_width) / dy).ceil() as usize + 2;
        let mut top = 0;
        for j in 0..=nv {
            let v = j as f64 * dy;
            let mut any = v <= strip;
            for i in 0..=nu {
                // The far edge belongs to this side, not to the next one.
                let u = (from + i as f64 * dx).min(to - 1e-9);
                let ink = if v <= strip { 1.0 } else { self.wanted(self.lands(self.surface(u, v)), ground) };
                any |= ink > 0.5;
                f.v.push(ink as f32);
            }
            if any {
                top = j;
            }
        }
        f.h = (top + margin).min(nv) + 1;
        f.v.truncate(f.w * f.h);
        f.close_seam();
        f
    }

    fn cut_notches(&self, f: &mut Field, from: f64) {
        for (u, r, z) in self.notches() {
            let mid = (u - from) / f.dx;
            for j in 0..((z + r) / f.dy) as usize + 2 {
                let up = (j as f64 * f.dy - z).max(0.0);
                for i in 0..f.w {
                    let d = ((i as f64 - mid) * f.dx).hypot(up) - r;
                    let v = &mut f.v[j.min(f.h - 1) * f.w + i];
                    *v = v.min((0.5 + d / f.dx).clamp(0.0, 1.0) as f32);
                }
            }
        }
    }

    /// Thin lines thickened, loose bits tied. What still hangs loose comes back as its own field.
    fn settle(&self, f: &mut Field, anchored: impl Fn(usize) -> bool + Copy) -> (Ties, Option<Field>) {
        f.thicken(self.s.min_width);
        f.close_seam();
        let ties = f.tie(anchored, CRUMB, self.s.bridges.then_some(self.s.bridge_width));
        if ties.loose == 0 {
            return (ties, None);
        }
        let (label, n) = f.components();
        let mut held = vec![false; n + 1];
        for (i, &l) in label.iter().enumerate() {
            held[l as usize] |= anchored(i);
        }
        let mut loose = f.clone();
        for (i, &l) in label.iter().enumerate() {
            if l != 0 {
                if held[l as usize] { loose.v[i] = 0.0 } else { f.v[i] = 0.0 }
            }
        }
        (ties, Some(loose))
    }

    fn folds(&self) -> Folds {
        let s = self.s;
        let nu = (self.around() / 13.0).round().max(6.0);
        Folds { du: self.around() / nu, dv: 11.0, nu: nu as i64, seed: s.seed, depth: 0.42 * s.hidden, strip: s.strip() }
    }

    /// Bends the flat band round the lamp: `(u, v, w)`, w from the inside (0) to the outside (1).
    fn bend(&self, folds: &Folds, [u, v, w]: [f64; 3]) -> [f64; 3] {
        let s = self.s;
        let (h, strip) = (s.led_height, s.strip());
        let p = self.surface(u, v);
        let wall = 1.0 + w * s.thickness / s.half;
        let mut fold = 1.0 + folds.at(u, v);
        // Never down to the wall behind the lamp.
        let level = v.max(strip);
        if level < h {
            fold = fold.min((h - 1.5) / ((h - level) * (1.0 + s.thickness / s.half))).max(1.0);
        }
        let k = wall * fold;
        let z = h + (level - h) * k;
        // The closed band below is stretched so its lower edge stays flat.
        [p[0] * k, p[1] * k, if v < strip { z * v / strip } else { z }]
    }

    fn solid(&self, f: &Field, from: f64, whole: bool) -> TriMesh {
        let mut loops = outlines(f);
        for p in loops.iter_mut().flatten() {
            p[0] += from;
        }
        let mut m = TriMesh::prism(&loops);
        if m.triangles.is_empty() {
            return m;
        }
        let folds = self.folds();
        if self.s.hidden > 0.0 {
            m.cut(|p| p[0] / folds.du);
            m.cut(|p| p[1] / folds.dv);
            m.cut(|p| p[0] / folds.du + p[1] / folds.dv);
        }
        if self.s.round() {
            let step = self.around() / if self.s.cell > 0.25 { 96.0 } else { 180.0 };
            m.cut(|p| p[0] / step);
        } else if whole {
            let side = self.side();
            m.cut(|p| p[0] / side);
        }
        if whole {
            m.join_ends(self.around());
        }
        // A point on an edge between two sides belongs to both; either gives the same place.
        m.map(|p| self.bend(&folds, p));
        m.compact();
        m
    }

    pub fn build(&self) -> (Vec<Part>, Report) {
        let mut report = Report { strip: self.s.strip(), ..Default::default() };
        let mut parts = if self.s.mode == Mode::Ceiling { self.disc(&mut report) } else { self.bands(&mut report) };
        parts.retain(|p| !p.mesh.triangles.is_empty());
        self.survey(&mut report);
        (parts, report)
    }

    fn bands(&self, report: &mut Report) -> Vec<Part> {
        let s = self.s;
        let around = self.around();
        let pieces: Vec<(f64, f64)> = if s.standing() {
            vec![(0.0, around)]
        } else {
            (0..s.sides).map(|k| (f64::from(k) * self.side(), f64::from(k + 1) * self.side())).collect()
        };
        let whole = s.standing();
        let mut parts = Vec::new();
        for (k, &(from, to)) in pieces.iter().enumerate() {
            let mut f = self.band(from, to, whole);
            let rows = (s.strip() / f.dy) as usize;
            let w = f.w;
            let (ties, loose) = self.settle(&mut f, |i| i / w <= rows);
            let folds = self.folds();
            report.islands += ties.islands;
            report.loose += ties.loose;
            report.crumbs += ties.crumbs;
            report.bridges.extend(ties.bars.iter().map(|b| b.map(|p| self.bend(&folds, [p[0] + from, p[1], 0.5]))));
            self.cut_notches(&mut f, from);
            f.close_seam();
            let mesh = self.solid(&f, from, whole);
            report.shade_height = report.shade_height.max(mesh.bbox().1[2]);
            let (name, file, turn) = if whole {
                ("Shade".to_string(), "shade".to_string(), IDENTITY)
            } else {
                let (n, t) = self.axes(k as u32);
                // Outer face on the bed: the mitred edges then lean inwards.
                let turn = [
                    [-t[0], -t[1], 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [-n[0], -n[1], 0.0, s.half + s.thickness],
                ];
                (format!("Side {}", k + 1), format!("side-{}", k + 1), turn)
            };
            parts.push(Part { name, file, group: Group::Shade, count: 1, mesh, turn });
            if let Some(l) = loose {
                let mesh = self.solid(&l, from, whole);
                parts.push(Part { name: "Loose".into(), file: "loose".into(), group: Group::Loose, count: 0, mesh, turn: IDENTITY });
            }
        }
        parts
    }

    /// The picture disc of a ceiling lamp.
    fn disc(&self, report: &mut Report) -> Vec<Part> {
        let s = self.s;
        let edge = s.half - DISC_PLAY;
        let span = edge / s.half_angle().cos() + s.cell;
        let n = (2.0 * span / s.cell).round() as usize;
        let d = 2.0 * span / n as f64;
        let place = |i: usize| i as f64 * d - span;
        let ground = self.ground();
        let mut f = Field { w: n + 1, h: n + 1, dx: d, dy: d, v: Vec::with_capacity((n + 1) * (n + 1)), wraps: false };
        for j in 0..=n {
            for i in 0..=n {
                let (x, y) = (place(i), place(j));
                let a = self.apothem(x, y) - edge;
                f.v.push(if a > -RIM { 1.0 } else { self.wanted(self.lands([x, y, s.disc_height]), ground) as f32 });
            }
        }
        let w = f.w;
        let (ties, loose) = self.settle(&mut f, |i| self.apothem(place(i % w), place(i / w)) - edge > -RIM);
        report.islands = ties.islands;
        report.loose = ties.loose;
        report.crumbs = ties.crumbs;
        report.bridges =
            ties.bars.iter().map(|b| b.map(|p| [p[0] - span, p[1] - span, s.disc_height + s.thickness / 2.0])).collect();
        report.shade_height = s.disc_height + s.thickness;
        for j in 0..=n {
            for i in 0..=n {
                let a = self.apothem(place(i), place(j)) - edge;
                let v = &mut f.v[j * w + i];
                *v = v.min((0.5 - a / d).clamp(0.0, 1.0) as f32);
            }
        }
        let solid = |f: &Field| {
            let mut m = TriMesh::prism(&outlines(f));
            m.map(|[x, y, t]| {
                let (x, y) = (x - span, y - span);
                let up = s.disc_height + t * s.thickness;
                let k = if self.apothem(x, y) - edge > -RIM / 2.0 {
                    1.0
                } else {
                    (up - s.led_height) / (s.disc_height - s.led_height)
                };
                [x * k, y * k, up]
            });
            m.compact();
            m
        };
        let part = |name: &str, file: &str, group, count, mesh| Part {
            name: name.into(),
            file: file.into(),
            group,
            count,
            mesh,
            turn: IDENTITY,
        };
        let mut parts = vec![part("Picture disc", "picture-disc", Group::Shade, 1, solid(&f))];
        if let Some(l) = loose {
            parts.push(part("Loose", "loose", Group::Loose, 0, solid(&l)));
        }
        parts
    }

    /// What the lamp can show, and how much of the picture that leaves out.
    fn survey(&self, report: &mut Report) {
        let s = self.s;
        let ceiling = s.mode == Mode::Ceiling;
        let limit = self.limit();
        let ring = |z: f64, half: f64| -> Vec<[f64; 2]> {
            let n = 144;
            (0..n)
                .filter_map(|i| {
                    let p = self.surface((f64::from(i) + 0.5) / f64::from(n) * self.around(), z);
                    self.lands([p[0] * half / s.half, p[1] * half / s.half, z])
                })
                .collect()
        };
        if ceiling {
            report.reach = ring(s.disc_height, s.half - DISC_PLAY - RIM);
        } else {
            report.dead_zone = ring(s.strip(), s.half);
            report.reach = ring(if s.mode == Mode::Corner { s.led_height * 0.95 } else { limit }, s.half);
        }
        if s.placement.layout == Layout::Ring || self.p.ink.is_empty() {
            return;
        }
        let p = &s.placement;
        let high = p.width * self.p.h as f64 / self.p.w as f64;
        let (sin, cos) = p.rotation.to_radians().sin_cos();
        let (mut all, mut hidden, mut out) = (0u32, 0u32, 0u32);
        let n = 140;
        for i in 0..n * n {
            let (a, b) = ((f64::from(i % n) + 0.5) / f64::from(n) - 0.5, (f64::from(i / n) + 0.5) / f64::from(n) - 0.5);
            let (dx, dy) = (a * p.width, b * high);
            let (x, y) = (p.x + dx * cos - dy * sin, p.y + dx * sin + dy * cos);
            if self.p.wanted(p, 0.0, x, y) <= 0.5 {
                continue;
            }
            all += 1;
            if ceiling {
                let k = (s.disc_height - s.led_height) / (s.ceiling - s.led_height);
                out += u32::from(self.apothem(-x * k, y * k) > s.half - DISC_PLAY - RIM);
                continue;
            }
            let way = if s.corner_side == Side::Right { 1.0 } else { -1.0 };
            let (wx, wz) = if s.mode == Mode::Corner && x * way > s.corner {
                (s.corner * way, x * way - s.corner)
            } else {
                (x, 0.0)
            };
            let k = s.half / self.apothem(wx, y).max(1e-9);
            let z = if k >= 1.0 { 0.0 } else { s.led_height + (wz - s.led_height) * k };
            hidden += u32::from(z < s.strip());
            out += u32::from(z > limit);
        }
        if all > 0 {
            report.behind_base = f64::from(hidden) / f64::from(all);
            report.out_of_reach = f64::from(out) / f64::from(all);
        }
    }
}

pub const IDENTITY: [[f64; 4]; 3] = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];

/// Folds of a hidden picture: how far each point is pushed out along its ray, as facets.
struct Folds {
    du: f64,
    dv: f64,
    nu: i64,
    seed: u32,
    depth: f64,
    strip: f64,
}

impl Folds {
    fn corner(&self, i: i64, j: i64) -> f64 {
        if j as f64 * self.dv <= self.strip {
            return 0.0;
        }
        let mut z = (i.rem_euclid(self.nu) as u64) << 32 | (j as u64) << 16 | u64::from(self.seed);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        self.depth * ((z ^ (z >> 31)) & 0xFFFF) as f64 / 65535.0
    }

    fn at(&self, u: f64, v: f64) -> f64 {
        if self.depth == 0.0 {
            return 0.0;
        }
        let (a, b) = (u / self.du, v / self.dv);
        let (i, j) = (a.floor() as i64, b.floor() as i64);
        let (fa, fb) = (a - a.floor(), b - b.floor());
        let (n10, n01) = (self.corner(i + 1, j), self.corner(i, j + 1));
        if fa + fb < 1.0 {
            let n00 = self.corner(i, j);
            n00 + (n10 - n00) * fa + (n01 - n00) * fb
        } else {
            let n11 = self.corner(i + 1, j + 1);
            n11 + (n01 - n11) * (1.0 - fa) + (n10 - n11) * (1.0 - fb)
        }
    }
}
