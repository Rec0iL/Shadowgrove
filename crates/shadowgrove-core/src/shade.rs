//! From picture to shade: which rays the shade must stop, and the solid that stops them.
//!
//! Every point of the shade is only ever moved along its own ray from the light, so neither the
//! wall's thickness nor the folds of a hidden picture change the shadow.

use std::f64::consts::{FRAC_PI_2, TAU};

use serde::Serialize;

use crate::hold::MOST;
use crate::mesh::TriMesh;
use crate::picture::{Picture, Placed};
use crate::raster::{Field, Ties};
use crate::symmetry::Symmetry;
use crate::spec::{Layout, Mode, OVER, Power, Spec};
use crate::trace::{Loop, outlines, strip};
use crate::{Group, Part, corner};

/// The picture disc of a ceiling lamp: closed rim, and play in the shade.
pub const RIM: f64 = 4.0;
pub const DISC_PLAY: f64 = 0.25;
/// A side's number: width and height between the middles of its strokes, and their width.
const DIGIT: [f64; 2] = [5.0, 9.0];
const STROKE: f64 = 1.4;
/// Loose bits below this (mm²) are not worth a bridge.
const CRUMB: f64 = 1.2;

#[derive(Debug, Clone, Default, Serialize)]
pub struct Report {
    /// Bits that would have fallen out, and how many still would.
    pub islands: usize,
    pub loose: usize,
    pub crumbs: usize,
    /// Bars that share the weight of heavy pieces, and pieces still held by too little.
    pub braces: usize,
    pub weak: usize,
    /// All bars as they run on the shade, and how wide each is, in mm.
    pub bridges: Vec<[[f64; 3]; 2]>,
    pub bridge_widths: Vec<f64>,
    /// Shares of the picture's dark area the lamp cannot show.
    pub behind_base: f64,
    pub out_of_reach: f64,
    /// Outlines on the wall (a corner's two laid flat): what the base covers, how far light reaches.
    pub dead_zone: Vec<[f64; 2]>,
    pub reach: Vec<[f64; 2]>,
    pub shade_height: f64,
    pub strip: f64,
}

/// Steps in which the length round a stretched circle is added up.
const ARC: usize = 7200;

pub struct Shade<'a> {
    s: &'a Spec,
    p: Picture,
    /// Where the flat sides begin and end along the inside, counter-clockwise; a round shade has one.
    edges: Vec<f64>,
    /// Corners of a stretched shade with flat sides.
    corners: Vec<[f64; 2]>,
    /// Length round a stretched circle after every step.
    arc: Vec<f64>,
}

/// An opening at the shade's lower edge.
struct Notch {
    /// Its middle along the shade.
    at: f64,
    /// The direction it is seen in.
    angle: f64,
    half: f64,
    top: f64,
    /// Radius of the upper corners.
    corner: f64,
}

impl<'a> Shade<'a> {
    pub fn new(s: &'a Spec, picture: &Picture) -> Self {
        let (mut edges, mut corners, mut arc) = (vec![0.0], Vec::new(), Vec::new());
        if s.regular() {
            let side = if s.round() { TAU * s.half } else { 2.0 * s.half * s.half_angle().tan() };
            edges.extend((1..=s.sides.max(1)).map(|k| f64::from(k) * side));
        } else if s.round() {
            let at = |k: usize| {
                let a = k as f64 / ARC as f64 * TAU;
                [s.half * a.sin(), s.half * s.tall * a.cos()]
            };
            arc.push(0.0);
            for k in 0..ARC {
                let (a, b) = (at(k), at(k + 1));
                arc.push(arc[k] + (b[0] - a[0]).hypot(b[1] - a[1]));
            }
            edges.push(arc[ARC]);
        } else {
            // All sides on the same raster, so they can be weighed together: each is counted as long as
            // the whole nodes nearest to its length.
            corners = s.corners();
            let mut nodes = 0;
            for side in s.flats() {
                nodes += Self::even(s, (side.long() / s.cell).round().max(8.0) as usize);
                edges.push(nodes as f64 * s.cell);
            }
        }
        Shade { s, p: picture.prepared(&s.placement), edges, corners, arc }
    }

    /// A side that crosses the fold of a corner needs a node right on it.
    fn even(s: &Spec, nodes: usize) -> usize {
        if s.cornered() && !s.diamond() { nodes.next_multiple_of(2) } else { nodes }
    }

    /// Length of the shade's inside, once round.
    fn around(&self) -> f64 {
        self.edges[self.edges.len() - 1]
    }

    /// The pieces it is printed in, from where to where.
    fn pieces(&self) -> Vec<(f64, f64)> {
        let around = self.around();
        if self.s.standing() {
            vec![(0.0, around)]
        } else if self.s.round() {
            // In a corner: one on each wall, from the top down to the left, and up again.
            vec![(0.0, around / 2.0), (around / 2.0, around)]
        } else {
            self.edges.windows(2).map(|e| (e[0], e[1])).collect()
        }
    }

    /// The side `u` is on.
    fn side_at(&self, u: f64) -> usize {
        self.edges[1..self.edges.len() - 1].iter().filter(|&&e| e <= u).count()
    }

    /// The inside of the shade at `u` along it (counter-clockwise from the front; a round one from the
    /// top), and how far from the axis the wall there passes: that is where it is as thick as asked for.
    /// Flat sides keep one measure for all, or they would not meet along the light's rays: of a
    /// stretched shade those further out are thicker.
    fn wall(&self, u: f64) -> ([f64; 2], f64) {
        let d = self.s.half;
        if !self.arc.is_empty() {
            let k = (self.arc.partition_point(|&a| a <= u).max(1) - 1).min(ARC - 1);
            let a = (k as f64 + (u - self.arc[k]) / (self.arc[k + 1] - self.arc[k])) / ARC as f64 * TAU;
            let (s, c, b) = (a.sin(), a.cos(), d * self.s.tall);
            return ([-d * s, b * c], d * b / (b * s).hypot(d * c));
        }
        if self.s.round() {
            let a = FRAC_PI_2 + u / d;
            return ([d * a.cos(), d * a.sin()], d);
        }
        if !self.corners.is_empty() {
            let k = self.side_at(u);
            let (a, b) = (self.corners[k], self.corners[(k + 1) % self.corners.len()]);
            let t = (u - self.edges[k]) / (self.edges[k + 1] - self.edges[k]);
            return ([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], self.s.nearest());
        }
        let side = self.edges[1];
        let k = (u / side).floor().clamp(0.0, f64::from(self.s.sides) - 1.0);
        let (n, t) = self.s.axes(k as u32);
        let x = u - (k + 0.5) * side;
        ([n[0] * d + t[0] * x, n[1] * d + t[1] * x], d)
    }

    fn surface(&self, u: f64, v: f64) -> [f64; 3] {
        let [x, y] = self.wall(u).0;
        [x, y, v]
    }

    /// Where the ray through `p` lands: on the wall or ceiling as seen by someone looking at it.
    pub fn lands(&self, p: [f64; 3]) -> Option<[f64; 2]> {
        let h = self.s.led_height;
        let up = p[2] - h;
        if self.s.mode == Mode::Ceiling {
            let k = (self.s.ceiling - h) / up;
            // Seen from below, left and right change places.
            return (up > 1e-6).then(|| [-p[0] * k, p[1] * k]);
        }
        let k = h / -up;
        (up < -1e-6).then(|| self.s.seen(p[0] * k, p[1] * k))
    }

    /// Radius on the wall where a ring picture has its ground.
    fn ground(&self) -> f64 {
        let s = self.s;
        if s.mode == Mode::Ceiling {
            (s.nearest() - DISC_PLAY - RIM) * (s.ceiling - s.led_height) / (s.disc_height - s.led_height)
        } else {
            s.seen(s.furthest() * s.led_height / (s.led_height - s.strip()), 0.0)[0]
        }
    }

    fn wanted(&self, picture: &Placed, at: Option<[f64; 2]>, ground: f64) -> f64 {
        let Some([x, y]) = at else { return 0.0 };
        if self.s.mode == Mode::Ceiling && self.s.placement.layout == Layout::Ring {
            // Looking up from below: the ground runs along the rim, everything grows inwards.
            let r = x.hypot(y).max(1e-9);
            let k = (2.0 * ground - r).max(0.0) / r;
            return picture.at(-x * k, y * k);
        }
        picture.at(x, y)
    }

    /// Tallest the shade may get.
    fn limit(&self) -> f64 {
        (self.s.led_height * self.s.reach).max(self.s.strip() + 2.0)
    }

    /// Openings the switch and the USB plug need at the shade's lower edge.
    fn notches(&self) -> Vec<Notch> {
        let s = self.s;
        let [half, up] = s.switch_face().map(|v| v / 2.0 + 0.9);
        let (top, corner) = (s.switch_z() + up, if s.slotted() { 1.0 } else { half });
        let mut all = vec![(s.switch_side(), s.switch_angle(), half, top, corner)];
        if s.power == Power::UsbC {
            all.push((s.usb_side(), s.usb_angle(), 7.0, s.usb_z() + 7.0, 7.0));
        }
        let around = self.around();
        let places = |k: u32, angle: f64| -> Vec<f64> {
            if s.cornered() {
                // Both in the fold, at the top or at the bottom.
                let up = angle > 0.0;
                let middle = |k: usize| (self.edges[k] + self.edges[k + 1]) / 2.0;
                let ends = vec![0.0, around];
                return match (s.sides as usize, up) {
                    (0, false) => vec![0.5 * around],
                    (0, true) => ends,
                    _ if s.pointed => if up { vec![0.5 * around] } else { ends },
                    (_, false) => vec![middle(0)],
                    (n, true) if n % 2 == 0 => vec![middle(n / 2)],
                    (n, true) => vec![self.edges[n.div_ceil(2)]],
                };
            }
            if s.round() {
                return vec![if s.regular() { (angle - FRAC_PI_2).rem_euclid(TAU) * s.half } else { [0.5, 0.75][k as usize] * around }];
            }
            if s.regular() {
                return vec![(f64::from(k) + 0.5) * self.edges[1]];
            }
            // The point nearest the axis.
            let (k, side) = (k as usize, s.flats()[k as usize]);
            vec![self.edges[k] - side.from / side.long() * (self.edges[k + 1] - self.edges[k])]
        };
        all.into_iter()
            .flat_map(|(k, angle, half, top, corner)| places(k, angle).into_iter().map(move |at| Notch { at, angle, half, top, corner }))
            .collect()
    }

    /// How far `u` is from the nearest corner; a round shade has its posts at the slanted quarters.
    fn to_corner(&self, u: f64) -> f64 {
        if !self.s.round() && !self.s.regular() {
            return self.edges.iter().map(|e| (u - e).abs()).fold(f64::INFINITY, f64::min);
        }
        let (pitch, first) = if self.s.round() { (self.around() / 4.0, self.around() / 8.0) } else { (self.edges[1], 0.0) };
        let k = (u - first) / pitch;
        (k - k.round()).abs() * pitch
    }

    /// Whether posts carry the upper band of a blacked-out shade. In solid shadow it mostly needs
    /// none: where it does, bridges are added like for any other piece.
    fn posts(&self) -> bool {
        self.s.blacked_out() && !(self.s.placement.surround && self.s.bridges)
    }

    /// Rows of a band that hold the rest: the foot, and on posts the upper band as well.
    fn held(&self, f: &Field) -> impl Fn(usize) -> bool + Copy + use<> {
        let foot = (self.s.strip() / f.dy) as usize;
        let above = if self.posts() { (self.limit() / f.dy) as usize } else { usize::MAX };
        move |row| row <= foot || row > above
    }

    fn band(&self, from: f64, to: f64, wraps: bool) -> Field {
        let s = self.s;
        let strip = s.strip();
        // A shade in one piece has a column in every corner.
        // A round one is turned by whole columns for the usual regular pictures.
        let (sides, least) = if !wraps { (1, 8.0) } else if s.round() { (60, 1.0) } else { (s.sides as usize, 8.0) };
        let nu = if s.regular() || s.round() {
            Self::even(s, ((to - from) / sides as f64 / s.cell).round().max(least) as usize * sides)
        } else {
            ((to - from) / s.cell).round() as usize
        };
        let limit = self.limit();
        let high = if s.blacked_out() { s.led_height + OVER } else { limit };
        let nv = ((high / s.cell).ceil() as usize).max(8);
        let (dx, dy) = ((to - from) / nu as f64, high / nv as f64);
        let ground = self.ground();
        let posts = self.posts();
        let mut f = Field { w: nu + 1, h: nv + 1, dx, dy, v: Vec::with_capacity((nu + 1) * (nv + 1)), wraps };
        let margin = ((s.min_width + s.bridge_width) * s.wide() / dy).ceil() as usize + 2;
        let picture = self.p.placed(&s.placement, ground);
        // The far edge belongs to this side, not to the next one.
        let along: Vec<f64> = (0..=nu).map(|i| (from + i as f64 * dx).min(to - 1e-9)).collect();
        let foot: Vec<[f64; 3]> = along.iter().map(|&u| self.surface(u, 0.0)).collect();
        // Posts carry the band above: a bridge on both sides of each corner.
        let post: Vec<f64> = along
            .iter()
            .map(|&u| if posts { (0.5 + (s.bridge_width - self.to_corner(u)) / dx).clamp(0.0, 1.0) } else { 0.0 })
            .collect();
        // Up a ring picture every column stays in its direction.
        let ring = s.mode != Mode::Ceiling && s.placement.layout == Layout::Ring;
        let turn: Vec<f64> = if ring { foot.iter().map(|p| picture.turn(p[0], p[1])).collect() } else { Vec::new() };
        let mut top = 0;
        for j in 0..=nv {
            let v = j as f64 * dy;
            let closed = v <= strip || s.blacked_out() && v > limit;
            let mut any = closed;
            // How much further away than the shade the wall is.
            let k = s.led_height / (s.led_height - v);
            for i in 0..=nu {
                let [x, y, _] = foot[i];
                let ink = if closed {
                    1.0
                } else if ring && v < s.led_height - 1e-6 {
                    let [x, y] = s.seen(x * k, y * k);
                    picture.round(x.hypot(y), turn[i])
                } else {
                    self.wanted(&picture, self.lands([x, y, v]), ground)
                };
                let ink = ink.max(post[i]);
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
        let s = self.s;
        // Flat and square to the opening, or the diamond's tip: no need to ask where the wall is.
        let simple = s.diamond() && s.cornered() || s.regular() && !s.cornered();
        for Notch { at, angle, half: r, top, corner } in self.notches() {
            let mid = (at - from) / f.dx;
            let (sin, cos) = angle.sin_cos();
            for j in 0..(top / f.dy) as usize + 2 {
                let up = j as f64 * f.dy - (top - corner);
                // Beyond the opening nothing changes.
                let reach = r * if simple { s.wide() } else { 3.0 } / f.dx + 1.0;
                for i in (mid - reach).max(0.0) as usize..((mid + reach).max(0.0) as usize + 1).min(f.w) {
                    let mut side = (i as f64 - mid) * f.dx;
                    let mut up = up;
                    if !simple {
                        let [x, y] = self.wall(from + i as f64 * f.dx).0;
                        side = y * cos - x * sin;
                    } else if s.cornered() {
                        // Seen along the tip: the side runs away at a slant, and the wall with it.
                        side /= s.wide();
                    }
                    if s.cornered() {
                        up += side.abs();
                    }
                    let d = (side.abs() - (r - corner)).max(0.0).hypot(up.max(0.0)) - corner;
                    let v = &mut f.v[j.min(f.h - 1) * f.w + i];
                    *v = v.min((0.5 + d / f.dx).clamp(0.0, 1.0) as f32);
                }
            }
        }
    }

    /// The narrowest and the widest bridge on the flat band: no narrower than the thinnest line the
    /// printer is trusted with. Folded round a corner it is pushed askew, and lines that run the
    /// wrong way get narrower by a third.
    fn bars(&self) -> [f64; 2] {
        let s = self.s;
        // Unweighed, nothing says a narrow bar would do.
        let least = if s.braces { s.min_width.min(s.bridge_width) } else { s.bridge_width };
        [least, s.bridge_width].map(|w| w * s.wide())
    }

    /// What `build` makes of bars from the narrowest to the widest, `left` being its loose pieces,
    /// its weak ones and the bars for those. A piece is only left weak once no bar finds room and
    /// those it has are as wide as they may be: all of the widest would do no better. They might
    /// where narrow ones did not tie everything or ran out, and are taken if they do.
    fn lightest<T>(&self, build: impl Fn([f64; 2]) -> T, left: impl Fn(&T) -> [usize; 3]) -> T {
        let [least, most] = self.bars();
        let held = build([least, most]);
        let [loose, weak, braces] = left(&held);
        if least < most && (loose > 0 || weak > 0 && braces >= MOST) {
            let even = build([most, most]);
            if left(&even)[..2] < [loose, weak][..] {
                return even;
            }
        }
        held
    }

    /// Loose bits tied by bars `width` wide. What still hangs loose comes back as its own field.
    fn settle(&self, f: &mut Field, anchored: impl Fn(usize) -> bool + Copy, edges: &[usize], whole: bool, width: f64) -> (Ties, Option<Field>) {
        let ties = f.tie(anchored, CRUMB, self.s.bridges.then_some((width, edges, whole)));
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

    /// Thin lines thickened, and a regular picture made exactly that. `sides`: one, or all to be glued.
    fn firm(&self, sides: &mut [Field], edges: &[usize]) {
        for f in &mut *sides {
            f.thicken(self.s.min_width * self.s.wide());
            f.close_seam();
        }
        if !self.s.bridges {
            return;
        }
        if let [f] = sides {
            Symmetry::of(f, edges).even(f);
            return;
        }
        let mut all = Field::joined(&sides.iter().collect::<Vec<_>>());
        Symmetry::of(&all, edges).even(&mut all);
        let mut at = 0;
        for f in sides.iter_mut() {
            let n = f.w - 1;
            f.h = all.h;
            f.v = all.v.chunks_exact(all.w).flat_map(|row| &row[at..=at + n]).copied().collect();
            at += n;
        }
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
        let (p, d) = self.wall(u);
        let wall = 1.0 + w * s.thickness / d;
        let mut fold = 1.0 + folds.at(u, v);
        // Never down to the wall behind the lamp.
        let level = v.max(strip);
        if level < h {
            fold = fold.min((h - 1.5) / ((h - level) * (1.0 + s.thickness / d))).max(1.0);
        }
        let k = wall * fold;
        let z = h + (level - h) * k;
        let over = if s.cornered() { p[0].abs() * k } else { 0.0 };
        // The closed band below is stretched so its lower edge stays flat.
        [p[0] * k, p[1] * k, if v < strip { z * v / strip } else { z } + over]
    }

    /// Whether the side that begins at `from` lies across the fold of a corner.
    fn crosses(&self, from: f64) -> bool {
        let k = self.side_at(from);
        let n = self.edges.len() - 1;
        self.s.cornered() && !self.s.round() && !self.s.pointed && (k == 0 || 2 * k == n)
    }

    fn solid(&self, f: &Field, from: f64, whole: bool) -> TriMesh {
        // Cut where it bends, before there are triangles: long ones would fall to splinters.
        let nu = f.w - 1;
        let n = match self.s.sides {
            0 => (if self.s.cell > 0.25 { 96 } else { 180 } / if whole { 1 } else { 2 }).min(nu / 2),
            // A side across the fold of a corner.
            _ if !whole => 1 + usize::from(self.crosses(from)),
            n => n as usize,
        };
        let at: Vec<usize> = if whole && !self.corners.is_empty() {
            self.edges.iter().map(|e| (e / f.dx).round() as usize).collect()
        } else {
            (0..=n).map(|k| (k * nu + n / 2) / n).collect()
        };
        // An ellipse bends most at its ends: more cuts there.
        let at = if self.arc.is_empty() { at } else {
            let first = self.arc.partition_point(|&a| a < from - 1e-6);
            let steps = if whole { ARC } else { ARC / 2 };
            (0..=n).map(|k| (((self.arc[first + k * steps / n] - from) / f.dx).round() as usize).min(nu)).collect()
        };
        let strips: Vec<_> = at.windows(2).map(|c| strip(f, c[0], c[1])).collect();
        let mut m = TriMesh::strips(&strips, &at.iter().map(|&i| i as f64 * f.dx).collect::<Vec<_>>());
        if m.triangles.is_empty() {
            return m;
        }
        m.map(|p| [p[0] + from, p[1], p[2]]);
        let folds = self.folds();
        if self.s.hidden > 0.0 {
            m.cut(|p| p[0] / folds.du);
            m.cut(|p| p[1] / folds.dv);
            m.cut(|p| p[0] / folds.du + p[1] / folds.dv);
        }
        if whole {
            m.join_ends(self.around());
        }
        // A point on an edge between two sides belongs to both; either gives the same place.
        m.map(|p| self.bend(&folds, p));
        m.compact();
        m
    }

    /// Middle of a side's number: behind the base, beside the openings. None if there is no room.
    fn number_at(&self, f: &Field) -> Option<[f64; 2]> {
        let wide = (f.w - 1) as f64 * f.dx;
        let v = self.s.base_height() / 2.0;
        [0.25, 0.75, 0.5].into_iter().map(|k| [k * wide, v]).find(|&[u, v]| {
            let span = |mid: f64, half: f64, d: f64| ((mid - half) / d).max(0.0) as usize..=((mid + half) / d) as usize;
            let free = |i: usize, j: usize| i < f.w && j < f.h && f.v[j * f.w + i] > 0.99;
            span(v, DIGIT[1] / 2.0 + 1.5, f.dy).all(|j| span(u, DIGIT[0] / 2.0 + 1.5, f.dx).all(|i| free(i, j)))
        })
    }

    /// A side with its number cut into the inside.
    fn numbered(&self, f: &Field, from: f64, n: usize, [u, v]: [f64; 2]) -> TriMesh {
        let deep = (self.s.thickness / 2.0).min(0.6) / self.s.thickness;
        // Seen from inside, left and right change places.
        let sign: Vec<Loop> = digit(n).into_iter().map(|l| l.into_iter().rev().map(|[x, y]| [u - x, v + y]).collect()).collect();
        let mut m = TriMesh::engraved(&outlines(f), &sign, deep);
        if self.crosses(from) {
            let wide = (f.w - 1) as f64 * f.dx;
            m.cut(|p| p[0] / wide - 0.5);
        }
        let folds = self.folds();
        m.map(|p| self.bend(&folds, [p[0] + from, p[1], p[2]]));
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
        let pieces = self.pieces();
        let whole = s.standing();
        let mut fields: Vec<Field> = pieces.iter().map(|&(from, to)| self.band(from, to, whole)).collect();
        // Where the sides begin and end, in nodes.
        let edges: Vec<usize> = if whole {
            self.edges.iter().map(|e| (e / fields[0].dx).round() as usize).collect()
        } else {
            std::iter::once(0).chain(fields.iter().scan(0, |at, f| { *at += f.w - 1; Some(*at) })).collect()
        };
        self.firm(&mut fields, &edges);
        // Each side is printed in one piece; what it carries is then weighed on the glued shade.
        type Sides = Vec<(Field, Ties, Option<Field>)>;
        let build = |[least, most]: [f64; 2]| {
            let mut sides: Sides = Vec::new();
            for (k, before) in fields.iter().enumerate() {
                // A side like an earlier one, or like its mirror image, gets the same bars.
                let like = fields[..k].iter().zip(&sides).find_map(|(f, done): (_, &(Field, Ties, Option<Field>))| {
                    if f.is_like(before) { Some(done.clone()) } else { f.mirrored().is_like(before).then(|| (done.0.mirrored(), done.1.mirrored(&done.0), done.2.as_ref().map(Field::mirrored))) }
                });
                sides.push(like.unwrap_or_else(|| {
                    let (mut f, held) = (before.clone(), self.held(before));
                    let own = [0, before.w - 1];
                    let (ties, loose) = self.settle(&mut f, |i| held(i / before.w), if whole { &edges } else { &own }, whole, least);
                    (f, ties, loose)
                }));
            }
            let mut left = (0, 0);
            if s.bridges && s.braces {
                let mut all = Field::joined(&sides.iter().map(|x| &x.0).collect::<Vec<_>>());
                let (w, held) = (all.w, self.held(&all));
                // Where each piece begins.
                let first = |k: usize| if whole { 0 } else { edges[k] };
                let on = |k: usize, f: &Field, b: &[[f64; 2]; 2]| b.map(|p| [p[0] / f.dx + first(k) as f64, p[1] / f.dy]);
                let mut bars: Vec<_> = sides.iter().enumerate().flat_map(|(k, (f, ties, _))| ties.bars.iter().zip(&ties.widths).map(move |(b, &width)| (on(k, f, b), width))).collect();
                left = all.brace(|i| held(i / w), &edges, &mut bars, [least, most], s.thickness, [whole || s.round(), whole], s.load);
                let mut bars = bars.into_iter();
                // Those that were there may have got wider.
                for (k, (f, ties, _)) in sides.iter_mut().enumerate() {
                    for (width, (bar, to)) in ties.widths.iter_mut().zip(&mut bars) {
                        if to > *width {
                            let [a, b] = bar.map(|p| [p[0] - first(k) as f64, p[1]]);
                            f.rooted_bar(a, b, to);
                            *width = to;
                        }
                    }
                }
                for (bar, width) in bars {
                    let at = bar[0][0].min(bar[1][0]).max(0.0) as usize;
                    let k = (1..sides.len()).filter(|&k| first(k) <= at).count();
                    let [a, b] = bar.map(|p| [p[0] - first(k) as f64, p[1]]);
                    let (f, ties, _) = &mut sides[k];
                    f.rooted_bar(a, b, width);
                    ties.bars.push([a, b].map(|p| [p[0] * f.dx, p[1] * f.dy]));
                    ties.widths.push(width);
                }
            }
            (sides, left)
        };
        let (sides, left) = self.lightest(build, |(sides, left): &(Sides, (usize, usize))| [sides.iter().map(|x| x.1.loose).sum(), left.1, left.0]);
        (report.braces, report.weak) = left;
        let mut parts = Vec::new();
        for (k, (&(from, _), (mut f, ties, loose))) in pieces.iter().zip(sides).enumerate() {
            let folds = self.folds();
            report.islands += ties.islands;
            report.loose += ties.loose;
            report.crumbs += ties.crumbs;
            // Bars over the seam end on the other side of it.
            let u = |x: f64| if whole { x.rem_euclid(around) } else { x + from };
            report.bridges.extend(ties.bars.iter().map(|b| b.map(|p| self.bend(&folds, [u(p[0]), p[1], 0.5]))));
            report.bridge_widths.extend(ties.widths.iter().map(|w| w / s.wide()));
            self.cut_notches(&mut f, from);
            f.close_seam();
            let mut mesh = self.solid(&f, from, whole);
            if s.side_numbers && !whole && !s.round() && let Some(at) = self.number_at(&f) {
                mesh = self.numbered(&f, from, k + 1, at);
            }
            report.shade_height = report.shade_height.max(mesh.bbox().1[2]);
            let (name, file, turn) = if whole {
                ("Shade".to_string(), "shade".to_string(), s.laid(IDENTITY))
            } else if s.round() {
                // Each half lies on the bed as it does on its wall.
                (format!("Side {}", k + 1), format!("side-{}", k + 1), corner::on_bed([-1.0, 1.0][k], false))
            } else {
                let ((n, t), out) = if s.regular() { (s.axes(k as u32), s.half + s.thickness) } else {
                    let side = s.flats()[k];
                    ((side.n, side.t), side.d * (1.0 + s.thickness / s.nearest()))
                };
                // Outer face on the bed: the mitred edges then lean inwards.
                // A corner's sides are slanted: turned by half of that they need the smallest bed.
                let slant = if s.cornered() && !self.crosses(from) { (t[0] * n[0].signum()).atan() / 2.0 } else { 0.0 };
                let (sin, cos) = slant.sin_cos();
                let turn = [
                    [-t[0] * cos, -t[1] * cos, -sin, 0.0],
                    [-t[0] * sin, -t[1] * sin, cos, 0.0],
                    [-n[0], -n[1], 0.0, out],
                ];
                (format!("Side {}", k + 1), format!("side-{}", k + 1), turn)
            };
            parts.push(Part { name, file, group: Group::Shade, count: 1, mesh, turn, inside: None });
            if let Some(l) = loose {
                let mesh = self.solid(&l, from, whole);
                parts.push(Part { name: "Loose".into(), file: "loose".into(), group: Group::Loose, count: 0, mesh, turn: IDENTITY, inside: None });
            }
        }
        parts
    }

    /// The picture disc of a ceiling lamp.
    fn disc(&self, report: &mut Report) -> Vec<Part> {
        let s = self.s;
        let edge = s.half - DISC_PLAY;
        let span = if s.regular() { edge / s.half_angle().cos() } else { s.furthest() } + s.cell;
        let n = (2.0 * span / s.cell).round() as usize;
        let d = 2.0 * span / n as f64;
        let place = |i: usize| i as f64 * d - span;
        let ground = self.ground();
        let picture = self.p.placed(&s.placement, ground);
        let inside = s.inside(edge);
        let w = n + 1;
        // How far each node is past the disc's edge.
        let past: Vec<f64> = (0..w * w).map(|i| -inside(place(i % w), place(i / w))).collect();
        let ink = |i: usize| self.wanted(&picture, self.lands([place(i % w), place(i / w), s.disc_height]), ground);
        let v = (0..w * w).map(|i| if past[i] > -RIM { 1.0 } else { ink(i) as f32 }).collect();
        let mut f = Field { w, h: w, dx: d, dy: d, v, wraps: false };
        let rim = |i: usize| past[i] > -RIM;
        self.firm(std::slice::from_mut(&mut f), &[0, w]);
        let build = |[least, most]: [f64; 2]| {
            let mut f = f.clone();
            let (mut ties, loose) = self.settle(&mut f, rim, &[0, w], false, least);
            let mut left = (0, 0);
            if s.bridges && s.braces {
                let mut bars: Vec<_> = ties.bars.iter().zip(&ties.widths).map(|(b, &width)| (b.map(|p| p.map(|v| v / d)), width)).collect();
                left = f.brace(rim, &[0, w], &mut bars, [least, most], s.thickness, [false; 2], s.load);
                (ties.bars, ties.widths) = bars.into_iter().map(|(b, width)| (b.map(|p| p.map(|v| v * d)), width)).unzip();
            }
            (f, ties, loose, left)
        };
        let (mut f, ties, loose, left) = self.lightest(build, |held| [held.1.loose, held.3.1, held.3.0]);
        (report.braces, report.weak) = left;
        report.bridge_widths = ties.widths.iter().map(|w| w / s.wide()).collect();
        report.islands = ties.islands;
        report.loose = ties.loose;
        report.crumbs = ties.crumbs;
        report.bridges =
            ties.bars.iter().map(|b| b.map(|p| [p[0] - span, p[1] - span, s.disc_height + s.thickness / 2.0])).collect();
        report.shade_height = s.disc_height + s.thickness;
        for (v, a) in f.v.iter_mut().zip(&past) {
            *v = v.min((0.5 - a / d).clamp(0.0, 1.0) as f32);
        }
        let solid = |f: &Field| {
            let mut m = TriMesh::prism(&outlines(f));
            m.map(|[x, y, t]| {
                let (x, y) = (x - span, y - span);
                let up = s.disc_height + t * s.thickness;
                let k = if -inside(x, y) > -RIM / 2.0 {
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
            turn: s.laid(IDENTITY),
            inside: None,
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
                    let (p, d) = self.wall((f64::from(i) + 0.5) / f64::from(n) * self.around());
                    let d = if s.regular() { d } else { s.flat_at(p).unwrap_or(d) };
                    // A side moved square to itself, met by the same ray.
                    let to = d - (s.half - half);
                    self.lands([p[0] * to / d, p[1] * to / d, z])
                })
                .collect()
        };
        if ceiling {
            report.reach = ring(s.disc_height, s.half - DISC_PLAY - RIM);
        } else {
            report.dead_zone = ring(s.strip(), s.half);
            report.reach = ring(limit, s.half);
            if s.cornered() {
                // An LED does not light what is behind it.
                for p in &mut report.reach {
                    let far = s.unseen(p[0], p[1]);
                    let k = (s.led_height / far[0].abs().max(1e-9)).min(1.0);
                    *p = s.seen(far[0] * k, far[1] * k);
                }
            }
        }
        if s.placement.layout == Layout::Ring || self.p.ink.is_empty() {
            return;
        }
        let picture = self.p.placed(&s.placement, 0.0);
        let p = &s.placement;
        let high = p.width * self.p.h as f64 / self.p.w as f64;
        let (sin, cos) = p.rotation.to_radians().sin_cos();
        let (mut all, mut hidden, mut out) = (0u32, 0u32, 0u32);
        let inside = s.inside(s.half - DISC_PLAY - RIM);
        let n = 140;
        for i in 0..n * n {
            let (a, b) = ((f64::from(i % n) + 0.5) / f64::from(n) - 0.5, (f64::from(i / n) + 0.5) / f64::from(n) - 0.5);
            let (dx, dy) = (a * p.width, b * high);
            let (x, y) = (p.x + dx * cos - dy * sin, p.y + dx * sin + dy * cos);
            let outside = self.p.round > 0.0 && a.hypot(b * high / p.width) * self.p.w as f64 > self.p.round;
            if outside || picture.at(x, y) <= 0.5 {
                continue;
            }
            all += 1;
            if ceiling {
                let k = (s.disc_height - s.led_height) / (s.ceiling - s.led_height);
                out += u32::from(inside(-x * k, y * k) < 0.0);
                continue;
            }
            let [x, y] = s.unseen(x, y);
            let k = s.half / self.s.apothem(x, y).max(1e-9);
            let z = if k >= 1.0 { 0.0 } else { s.led_height * (1.0 - k) };
            hidden += u32::from(z < s.strip());
            out += u32::from(z > limit || s.cornered() && x.abs() > s.led_height);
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
/// Outlines of a digit from 1 to 8 round its middle, drawn like a pocket calculator's.
fn digit(n: usize) -> Vec<Loop> {
    let [x, y] = DIGIT.map(|v| v / 2.0);
    // Top, upper right, lower right, bottom, lower left, upper left, middle.
    let strokes = [[[-x, y], [x, y]], [[x, y], [x, 0.0]], [[x, 0.0], [x, -y]], [[x, -y], [-x, -y]], [[-x, -y], [-x, 0.0]], [[-x, 0.0], [-x, y]], [[-x, 0.0], [x, 0.0]]];
    let on = ["", "bc", "abged", "abgcd", "fgbc", "afgcd", "afgcde", "abc", "abcdefg"][n.min(8)];
    let (d, edge) = (0.2, STROKE + 0.4);
    let [w, h] = DIGIT.map(|v| ((v + 2.0 * edge) / d) as usize + 1);
    let v = (0..w * h)
        .map(|i| {
            let p = [(i % w) as f64 * d - x - edge, (i / w) as f64 * d - y - edge];
            let far = on.bytes().map(|b| strokes[(b - b'a') as usize]).map(|[a, b]| {
                // Strokes run straight: the nearest point of one is a clamped one.
                (p[0] - p[0].clamp(a[0].min(b[0]), a[0].max(b[0]))).hypot(p[1] - p[1].clamp(a[1].min(b[1]), a[1].max(b[1])))
            });
            (0.5 + (STROKE / 2.0 - far.fold(f64::INFINITY, f64::min)) / d).clamp(0.0, 1.0) as f32
        })
        .collect();
    let f = Field { w, h, dx: d, dy: d, v, wraps: false };
    outlines(&f).into_iter().map(|l| l.into_iter().map(|p| [p[0] - x - edge, p[1] - y - edge]).collect()).collect()
}

