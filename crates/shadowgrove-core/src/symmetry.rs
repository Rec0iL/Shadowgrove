//! What a picture on a grid looks the same after: turns, and mirrors through the lamp's axis. Bars
//! then come as whole sets that share it, instead of one here and one there.

use crate::raster::Field;
use std::f64::consts::{PI, TAU};

pub(crate) type Bar = [[f64; 2]; 2];

/// Shares of the light or shadow that may differ, e.g. where a picture is a little off.
const OFF: f64 = 0.03;
/// Most turns looked for. What has more, like a circle, is served by these as well.
const TURNS: u32 = 12;
/// Points looked at per try.
const LOOKS: usize = 3000;

/// `[x, y] -> m * [x, y] + t`, in nodes.
#[derive(Debug, Clone, Copy)]
struct Map {
    m: [f64; 4],
    t: [f64; 2],
}

impl Map {
    fn at(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let [a, b, c, d] = self.m;
        [a * x + b * y + self.t[0], c * x + d * y + self.t[1]]
    }

    fn mirrors(&self) -> bool {
        self.m[0] * self.m[3] - self.m[1] * self.m[2] < 0.0
    }
}

#[derive(Debug)]
pub(crate) struct Symmetry {
    /// The first one changes nothing.
    maps: Vec<Map>,
    /// Nodes once round a closed shade, 0 for a flat field.
    round: f64,
    /// Where the lamp's sides begin and end, in nodes.
    edges: Vec<f64>,
}

impl Symmetry {
    /// `edges`: where the lamp's sides begin and end, in nodes. Bars must not leave theirs, so sides
    /// only change places with others as long.
    pub fn of(f: &Field, edges: &[usize]) -> Symmetry {
        let span = f.w - usize::from(f.wraps);
        let round = if f.wraps { span as f64 } else { 0.0 };
        let mut sym = Symmetry { maps: vec![Map { m: [1.0, 0.0, 0.0, 1.0], t: [0.0; 2] }], round, edges: edges.iter().map(|&e| e as f64).collect() };
        let on = f.bits();
        let off = on.clone().not();
        // Rows of nothing but light or shadow, like the foot, say nothing.
        let rows = (0..f.h).filter(|&y| (0..span).any(|x| on.at(x, y)) && (0..span).any(|x| !on.at(x, y)));
        let all: Vec<(usize, usize)> = rows.flat_map(|y| (0..span).map(move |x| (x, y))).collect();
        // An outline may lie a node and a half further on.
        let wide = [on.grown(2.3), off.grown(2.3)];
        let looks = [true, false].map(|is| {
            let of: Vec<_> = all.iter().filter(|&&(x, y)| on.at(x, y) == is).collect();
            // Spread like a throw of dice, but the same every time.
            let n = of.len().min(LOOKS);
            (0..n).map(|k| *of[(k as f64 * 0.618_033_988_75).fract().mul_add(of.len() as f64, 0.0) as usize]).collect::<Vec<_>>()
        });
        if looks.iter().any(|l| l.is_empty()) {
            return sym;
        }
        // How much differs, if that is little.
        let differs = |map: &Map| {
            let mut worst = 0.0f64;
            for ((look, wide), is) in looks.iter().zip(&wide).zip([true, false]) {
                let most = (look.len() as f64 * OFF) as usize;
                let mut bad = 0;
                for &(x, y) in look {
                    let [x, y] = map.at([x as f64, y as f64]).map(|v| v.round() as i64);
                    let x = if f.wraps { x.rem_euclid(span as i64) } else { x };
                    let there = (0..f.w as i64).contains(&x) && (0..f.h as i64).contains(&y);
                    // Round a disc there is only its rim.
                    bad += usize::from(if there { !wide.at(x as usize, y as usize) } else { !is });
                    if bad > most {
                        return None;
                    }
                }
                worst = worst.max(bad as f64 / look.len() as f64);
            }
            Some(worst)
        };
        let sides = (edges.len() - 1) as u32;
        // Whether an edge comes to lie on every edge.
        let fits = |to: &dyn Fn(f64) -> f64| {
            edges.iter().all(|&e| {
                let at = to(e as f64).rem_euclid(round);
                edges.iter().any(|&o| (at - o as f64).abs() < 0.5 || (at - o as f64).abs() > round - 0.5)
            })
        };
        let mid = [(f.w - 1) as f64 / 2.0, (f.h - 1) as f64 / 2.0];
        let turned = |share: f64| {
            if f.wraps {
                return Map { m: [1.0, 0.0, 0.0, 1.0], t: [share * round, 0.0] };
            }
            let (s, c) = (share * TAU).sin_cos();
            Map { m: [c, -s, s, c], t: [mid[0] - c * mid[0] + s * mid[1], mid[1] - s * mid[0] - c * mid[1]] }
        };
        let turns = if f.wraps || f.w == f.h {
            (2..=TURNS).rev().filter(|n| !f.wraps || sides == 1 || fits(&|x| x + round / f64::from(*n))).find(|&n| differs(&turned(1.0 / f64::from(n))).is_some())
        } else {
            None
        }
        .unwrap_or(1);
        // Through the axis at `share` of half a turn.
        let mirrored = |share: f64| {
            if f.wraps {
                return Map { m: [-1.0, 0.0, 0.0, 1.0], t: [share * round, 0.0] };
            }
            let (s, c) = (share * TAU).sin_cos();
            Map { m: [c, s, s, -c], t: [mid[0] - c * mid[0] - s * mid[1], mid[1] - s * mid[0] + c * mid[1]] }
        };
        let tries = if !f.wraps { if f.w == f.h { 720 } else { 2 } } else if sides > 1 { sides } else { span as u32 };
        // The best of one sector: the turns bring the others.
        let best = (0..tries)
            .filter(|&k| f.w == f.h || f.wraps || k == 1)
            .map(|k| f64::from(k) / f64::from(tries))
            // The mirror of the first edge: where sides differ, it may lie on any other.
            .map(|share| if f.wraps && sides > 1 { edges[(share * f64::from(sides)).round() as usize] as f64 / round } else { share })
            .filter(|&share| !f.wraps || sides == 1 || fits(&|x| share * round - x))
            .filter_map(|share| Some((differs(&mirrored(share))?, share)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let share = |k: u32| f64::from(k) / f64::from(turns);
        sym.maps.extend((1..turns).map(|k| turned(share(k))));
        sym.maps.extend(best.iter().flat_map(|b| (0..turns).map(|k| mirrored(b.1 + share(k)))));
        sym
    }

    /// Takes out the small steps in which a grid shows equal shapes, so that equal places get equal
    /// bars. What is only in one of them, like a name below a star, stays as it is.
    pub fn even(&self, f: &mut Field) {
        if self.maps.len() < 2 {
            return;
        }
        let span = (f.w - usize::from(f.wraps)) as i64;
        let (w, h) = (f.w as i64, f.h as i64);
        let on = f.bits();
        // Light and dark with three nodes around: as much as a grid cuts off a tip.
        let wide = [on.clone().not().grown(9.0), on.grown(9.0)];
        let mut v = f.v.clone();
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                let own = f.v[i];
                let (mut sum, mut same) = (own, true);
                for map in &self.maps[1..] {
                    let p = map.at([x as f64, y as f64]);
                    let (x0, y0) = (p[0].floor(), p[1].floor());
                    let (a, b) = ((p[0] - x0) as f32, (p[1] - y0) as f32);
                    let node = |dx: i64, dy: i64| {
                        let (x, y) = (x0 as i64 + dx, y0 as i64 + dy);
                        let x = if f.wraps { x.rem_euclid(span) } else { x };
                        if (0..w).contains(&x) && (0..h).contains(&y) { f.v[(y * w + x) as usize] } else { own }
                    };
                    let mut there = node(0, 0);
                    if a > 1e-4 || b > 1e-4 {
                        there = (there * (1.0 - a) + node(1, 0) * a) * (1.0 - b) + (node(0, 1) * (1.0 - a) + node(1, 1) * a) * b;
                    }
                    if (there > 0.5) != (own > 0.5) {
                        let (u, v) = (p[0].round() as i64, p[1].round() as i64);
                        let u = if f.wraps { u.rem_euclid(span) } else { u.clamp(0, w - 1) };
                        // Each has to have the other's close by: a thin line is close to light, but light to no line.
                        same &= wide[usize::from(there > 0.5)].at(x as usize, y as usize) && wide[usize::from(own > 0.5)].at(u as usize, v.clamp(0, h - 1) as usize);
                    }
                    sum += there;
                }
                if same {
                    v[i] = sum / self.maps.len() as f32;
                }
            }
        }
        f.v = v;
        f.close_seam();
    }

    /// `p`, as many times round as it takes to lie next to `q`.
    fn by(&self, p: [f64; 2], q: [f64; 2]) -> [f64; 2] {
        if self.round == 0.0 { p } else { [p[0] + ((q[0] - p[0]) / self.round).round() * self.round, p[1]] }
    }

    /// `b` turned end for end and round if need be, so it lies along `a`, if it is that close.
    fn along(&self, a: Bar, b: Bar, close: f64) -> Option<Bar> {
        [b, [b[1], b[0]]].into_iter().find_map(|b| {
            let first = self.by(b[0], a[0]);
            let b = [first, [b[1][0] + first[0] - b[0][0], b[1][1]]];
            (0..2).all(|k| (a[k][0] - b[k][0]).hypot(a[k][1] - b[k][1]) <= close).then_some(b)
        })
    }

    /// A bar no further than `close` from its mirror image, moved onto the axis between them.
    pub fn centred(&self, bar: Bar, close: f64) -> Option<Bar> {
        self.maps.iter().filter(|m| m.mirrors()).find_map(|m| {
            let b = self.along(bar, bar.map(|p| m.at(p)), close)?;
            Some(std::array::from_fn(|k| std::array::from_fn(|c| (bar[k][c] + b[k][c]) / 2.0)))
        })
    }

    /// How often it looks the same in one turn.
    pub fn turns(&self) -> usize {
        self.maps.iter().filter(|m| !m.mirrors()).count()
    }

    /// How far a bar is from the middle of its side.
    pub fn off_middle(&self, bar: Bar) -> f64 {
        let (x, side) = self.along_side(bar);
        (x - side / 2.0).abs()
    }

    /// How far a bar's middle is along its side, and how long that is.
    fn along_side(&self, bar: Bar) -> (f64, f64) {
        let x = (bar[0][0] + bar[1][0]) / 2.0;
        let x = if self.round > 0.0 { x.rem_euclid(self.round) } else { x };
        let k = self.edges[1..self.edges.len() - 1].iter().filter(|&&e| e <= x).count();
        (x - self.edges[k], self.edges[k + 1] - self.edges[k])
    }

    /// The whole set a bar belongs to, itself first. Bars closer than `close` are one, in the middle.
    /// `folds`: a bar may run along an edge between two sides.
    pub fn set(&self, bar: Bar, close: f64, folds: bool) -> Vec<Bar> {
        let mut own = bar;
        if let Some(mid) = self.centred(bar, close).filter(|b| folds || self.along_side(*b).1 / 2.0 - self.off_middle(*b) > close) {
            own = mid;
        }
        let mut set: Vec<Bar> = Vec::new();
        for m in &self.maps {
            let b = own.map(|p| m.at(p));
            let turns = if self.round == 0.0 { 0.0 } else { (b[0][0] / self.round).floor() * self.round };
            let b = b.map(|p| [p[0] - turns, p[1]]);
            if !set.iter().any(|&a| self.along(a, b, close).is_some()) {
                set.push(b);
            }
        }
        set
    }

    /// Of many bars that hold the same piece, every so many, evenly spread.
    pub fn thinned(&self, mut bars: Vec<Bar>, mid: [f64; 2]) -> Vec<Bar> {
        let n = bars.len();
        let Some(few) = (3..=8).find(|k| n % k == 0).filter(|_| n > 8) else { return bars };
        let turn = |b: &Bar| if self.round > 0.0 { b[0][0] } else { (b[0][1] - mid[1]).atan2(b[0][0] - mid[0]).rem_euclid(2.0 * PI) };
        let first = turn(&bars[0]);
        bars.sort_by(|a, b| {
            let from = |b: &Bar| (turn(b) - first).rem_euclid(if self.round > 0.0 { self.round } else { TAU });
            from(a).total_cmp(&from(b))
        });
        bars.into_iter().step_by(n / few).collect()
    }
}
