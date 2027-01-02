//! Whether the material holds: every piece is carried through what joins it to the lamp, and
//! where that is too little for its weight, bars are added.
//!
//! Distances run through the material from where it is held. All that lies beyond some distance and
//! hangs together is carried by its front, the material at just that distance: the only way back.
//! Thick material counts for little of the way, so that a front runs through all the thin places
//! that carry a piece together, wherever they are.

use crate::raster::{Bits, Field, Run, find};
use crate::symmetry::{Bar, Symmetry};
use std::f64::consts::TAU;

/// PLA, g per mm³.
const WEIGHT: f64 = 1.24e-3;
/// Stress a print bears bent along its layers, and across them, N/mm²: about half of what breaks it.
const FLAT: f64 = 30.0;
const UPRIGHT: f64 = 15.0;
/// Longer bars bend themselves, and cross too much light. In mm.
const LONGEST: f64 = 40.0;
pub(crate) const MOST: usize = 40;
/// Depth of a front in nodes of thin material, and how many times as deep it is in thick.
const DEEP: f64 = 2.0;
const THICK: u32 = 8;
/// Pieces below this (mm²) weigh nothing worth a bar.
const LIGHT: f64 = 12.0;

/// How wide a bar `width` mm wide must be to bear `short` times as much, in a wall `thick` mm
/// thick. Bent sideways it gains with the square of its width, until it is wider than the wall is
/// thick: from there it bends the other way first, and gains only as much as it is wider.
fn wider(width: f64, thick: f64, short: f64) -> f64 {
    if width >= thick { width * short } else { (width * short.sqrt()).min(thick).max(width * width * short / thick) }
}

/// A piece too heavy for its front.
struct Weak {
    level: u32,
    /// Nodes in the piece, and one of its front.
    size: usize,
    at: usize,
}

/// Like `find`, for looking only.
fn parent_of(parent: &[u32], mut i: u32) -> u32 {
    while parent[i as usize] != i {
        i = parent[i as usize];
    }
    i
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Second moments of a front about the lamp's axis: weight, place, place x place, outward x outward.
type Moments = [f64; 13];

/// A front, or as much of it as hangs together.
struct Front {
    root: u32,
    m: Moments,
    /// Its lowest node, and the columns and rows it lies in.
    at: usize,
    x: [u32; 2],
    y: [u32; 2],
}

impl Field {
    /// Columns that are places of their own: the last of a closed shade is the first one again.
    fn span(&self) -> usize {
        self.w - usize::from(self.wraps)
    }

    /// Whether a disc `width` mm wide fits into the material there.
    fn thick(&self, width: f64) -> Bits {
        let r = f64::from((width / 2.0 / self.dx).powi(2) as f32);
        self.bits().not().grown(r).not().grown(r)
    }

    /// Fronts from there to where the material is held; `u32::MAX` where it is not.
    fn levels(&self, held: &Bits, thick: &Bits) -> Vec<u32> {
        let (w, h) = (self.span(), self.h);
        // With a rim, so every node has eight neighbours. A closed shade goes on there.
        const LIGHT: u8 = 0;
        const SEAM: u8 = u8::MAX;
        let pw = w + 2;
        let mut kind = vec![LIGHT; pw * (h + 2)];
        let mut far = vec![u32::MAX; kind.len()];
        for y in 0..h {
            let row = (y + 1) * pw;
            for x in 0..w {
                if self.v[y * self.w + x] > 0.5 {
                    kind[row + x + 1] = if thick.at(x, y) { 1 } else { THICK as u8 };
                    if held.at(x, y) {
                        far[row + x + 1] = 0;
                    }
                }
            }
            if self.wraps {
                (kind[row], kind[row + w + 1]) = (SEAM, SEAM);
            }
        }
        // Lengths 5 straight and 7 across are within 8 % of the true ones.
        let p = pw as isize;
        let round = [(-1, 5), (1, 5), (-p, 5), (p, 5), (-p - 1, 7), (-p + 1, 7), (p - 1, 7), (p + 1, 7)];
        let beside = |i: usize, by: isize| {
            let j = (i as isize + by) as usize;
            if kind[j] != SEAM { j } else if j % pw == 0 { j + w } else { j - w }
        };
        // No step is longer than 56: what is due later than that is not known yet.
        let mut due: [Vec<u32>; 64] = std::array::from_fn(|_| Vec::new());
        for i in (0..far.len()).filter(|&i| far[i] == 0) {
            // Only the last ones held lead on.
            if round.iter().any(|&(by, _)| { let j = beside(i, by); kind[j] != LIGHT && far[j] != 0 }) {
                due[0].push(i as u32);
            }
        }
        let (mut d, mut quiet) = (0, 0);
        while quiet < due.len() {
            let mut now = std::mem::take(&mut due[d as usize % 64]);
            quiet = if now.is_empty() { quiet + 1 } else { 0 };
            for &i in &now {
                if far[i as usize] != d {
                    continue;
                }
                for (by, long) in round {
                    let j = beside(i as usize, by);
                    let to = d + long * u32::from(kind[j]);
                    if kind[j] != LIGHT && far[j] > to {
                        far[j] = to;
                        due[to as usize % 64].push(j as u32);
                    }
                }
            }
            now.clear();
            due[d as usize % 64] = now;
            d += 1;
        }
        let step = (5.0 * DEEP) as u32 * THICK;
        let mut level = vec![u32::MAX; self.v.len()];
        for (level, far) in level.chunks_exact_mut(self.w).zip(far.chunks_exact(pw).skip(1)) {
            for (l, &f) in level.iter_mut().zip(&far[1..=w]) {
                *l = if f == u32::MAX { f } else { f.div_ceil(step) };
            }
        }
        for y in (0..h).filter(|&y| self.wraps && held.at(w, y) && self.solid(y * self.w + w)) {
            level[y * self.w + w] = 0;
        }
        level
    }

    /// Every piece whose front is too weak for `load` times its weight, for walls `thick` mm thick
    /// that bear `stress`. And for every bar, how many times too much the weakest such front asks
    /// of it: 0 where none runs through it.
    fn weak(&self, level: &[u32], solid: &Bits, thick: f64, stress: f64, load: f64, bars: &[(Bar, f64)]) -> (Vec<Weak>, Vec<f64>) {
        let span = self.span();
        // Runs of nodes of one level, all thin or all thick: what they weigh and how stiff they are
        // follows from their ends alone.
        let mut runs: Vec<Run> = Vec::new();
        let mut of: Vec<(u32, bool)> = Vec::new();
        let mut parent: Vec<u32> = Vec::new();
        // Neighbours of different levels, as (lower level, one, other).
        let mut steps: Vec<[u32; 3]> = Vec::new();
        let mut below = 0..0;
        let mut rows = vec![0];
        for y in 0..self.h {
            let row = &level[y * self.w..y * self.w + span];
            let start = runs.len();
            let mut x = 0;
            while x < span {
                let (l, from) = (row[x], x);
                if l == 0 || l == u32::MAX {
                    x += 1;
                    continue;
                }
                let fat = solid.at(x, y);
                while x < span && row[x] == l && solid.at(x, y) == fat {
                    x += 1;
                }
                parent.push(runs.len() as u32);
                runs.push(Run { y: y as u32, from: from as u32, to: x as u32 - 1 });
                of.push((l, fat));
            }
            let now = start..runs.len();
            let mut meet = |a: usize, b: usize| {
                let (la, lb) = (of[a].0, of[b].0);
                if la == lb {
                    let (a, b) = (find(&mut parent, a as u32), find(&mut parent, b as u32));
                    parent[a.max(b) as usize] = a.min(b);
                } else {
                    steps.push([la.min(lb), a as u32, b as u32]);
                }
            };
            for i in now.clone().skip(1).filter(|&i| runs[i - 1].to + 1 == runs[i].from) {
                meet(i - 1, i);
            }
            let (mut a, mut b) = (below.start, now.start);
            while a < below.end && b < now.end {
                let (p, q) = (runs[a], runs[b]);
                if p.from <= q.to + 1 && q.from <= p.to + 1 {
                    meet(a, b);
                }
                if p.to < q.to { a += 1 } else { b += 1 }
            }
            if self.wraps {
                let first = |s: &std::ops::Range<usize>| (!s.is_empty() && runs[s.start].from == 0).then_some(s.start);
                let last = |s: &std::ops::Range<usize>| (!s.is_empty() && runs[s.end - 1].to as usize == span - 1).then(|| s.end - 1);
                for pair in [(first(&now), last(&now)), (first(&now), last(&below)), (first(&below), last(&now))] {
                    if let (Some(a), Some(b)) = pair {
                        meet(a, b);
                    }
                }
            }
            below = now;
            rows.push(runs.len());
        }
        // The runs along the middle of every bar, as (level, run, bar), deepest first.
        let mut through: Vec<[u32; 3]> = Vec::new();
        for (k, ([a, b], _)) in bars.iter().enumerate() {
            let n = ((b[0] - a[0]).hypot(b[1] - a[1]) * 2.0).ceil().max(1.0);
            for i in 0..=n as u32 {
                let [x, y] = [0, 1].map(|c| (a[c] + (b[c] - a[c]) * f64::from(i) / n).round() as i64);
                let x = if self.wraps { x.rem_euclid(span as i64) } else { x } as usize;
                if x < span && (0..self.h as i64).contains(&y) {
                    let run = (rows[y as usize]..rows[y as usize + 1]).find(|&r| (runs[r].from..=runs[r].to).contains(&(x as u32)));
                    through.extend(run.map(|r| [of[r].0, r as u32, k as u32]));
                }
            }
        }
        through.sort_unstable_by_key(|t| std::cmp::Reverse(t[0]));
        let (mut next, mut short) = (0, vec![0.0f64; bars.len()]);

        // Places as the shade is bent: bars spread round a curve stiffen each other. A flat side is
        // a piece of a wheel so large that it makes no difference. Measured from its first column.
        let turn = if self.wraps { span as f64 } else { self.w as f64 * 1e4 };
        let radius = turn * self.dx / TAU;
        let out: Vec<[f64; 2]> = (0..span).map(|x| (x as f64 / turn * TAU).sin_cos()).map(|(s, c)| [c, s]).collect();
        // The cosine less one keeps its digits on the large wheel.
        let near = |x: usize| -2.0 * (x as f64 / turn * TAU / 2.0).sin().powi(2);
        let place = |x: usize, y: u32| [near(x) * radius, out[x][1] * radius, f64::from(y) * self.dy];
        let mut upto = vec![[0.0; 5]; span + 1];
        for x in 0..span {
            let (c, s) = (near(x), out[x][1]);
            let own = [c, s, c * c, c * s, s * s];
            upto[x + 1] = std::array::from_fn(|k| upto[x][k] + own[k]);
        }
        let over = |r: &Run| -> [f64; 5] { std::array::from_fn(|k| upto[r.to as usize + 1][k] - upto[r.from as usize][k]) };
        let moments = |r: &Run, share: f64| -> Moments {
            let ([c, s, cc, cs, ss], n, z) = (over(r), f64::from(r.to - r.from + 1), f64::from(r.y) * self.dy);
            let q = radius * radius;
            [
                n, c * radius, s * radius, n * z,
                cc * q, cs * q, ss * q, c * radius * z, s * radius * z, n * z * z,
                cc + 2.0 * c + n, cs + s, ss,
            ]
            .map(|v| v * share)
        };

        let mut sum: Vec<[f64; 4]> = vec![[0.0; 4]; runs.len()];
        for (i, r) in runs.iter().enumerate() {
            let root = find(&mut parent, i as u32) as usize;
            let m = moments(r, 1.0);
            (0..4).for_each(|k| sum[root][k] += m[k]);
        }
        let deepest = of.iter().map(|o| o.0).max().unwrap_or(0) as usize;
        // Both lists by level, each level in the order it has.
        let sorted = |n: usize, level: &dyn Fn(usize) -> u32| {
            let mut first = vec![0u32; deepest + 2];
            (0..n).for_each(|i| first[level(i) as usize + 1] += 1);
            (0..=deepest).for_each(|l| first[l + 1] += first[l]);
            let (mut at, mut list) = (first.clone(), vec![0u32; n]);
            for i in 0..n {
                let slot = &mut at[level(i) as usize];
                list[*slot as usize] = i as u32;
                *slot += 1;
            }
            (first, list)
        };
        let (run_at, by_level) = sorted(runs.len(), &|i| of[i].0);
        let (step_at, steps_by) = sorted(steps.len(), &|i| steps[i][0]);
        // The nodes of a front share its depth, and lie closer together in thick material.
        let share = |fat: bool| self.dx / DEEP / if fat { f64::from(THICK) } else { 1.0 };
        let mut slot = vec![u32::MAX; runs.len()];
        let mut weak = Vec::new();
        for l in (1..=deepest).rev() {
            for &i in &steps_by[step_at[l] as usize..step_at[l + 1] as usize] {
                let [_, a, b] = steps[i as usize];
                let (a, b) = (find(&mut parent, a), find(&mut parent, b));
                if a != b {
                    let (a, b) = (a.min(b) as usize, a.max(b) as usize);
                    parent[b] = a as u32;
                    let s = sum[b];
                    (0..4).for_each(|k| sum[a][k] += s[k]);
                }
            }
            let own = &by_level[run_at[l] as usize..run_at[l + 1] as usize];
            let mut fronts: Vec<Front> = Vec::new();
            for &i in own {
                let (root, r) = (find(&mut parent, i), &runs[i as usize]);
                if sum[root as usize][0] * self.dx * self.dy < LIGHT {
                    continue;
                }
                let k = &mut slot[root as usize];
                if fronts.get(*k as usize).is_none_or(|f| f.root != root) {
                    *k = fronts.len() as u32;
                    let at = r.y as usize * self.w + r.from as usize;
                    fronts.push(Front { root, m: [0.0; 13], at, x: [r.from, r.to], y: [r.y, r.y] });
                }
                let f = &mut fronts[*k as usize];
                let m = moments(r, share(of[i as usize].1));
                (0..13).for_each(|k| f.m[k] += m[k]);
                f.x = [f.x[0].min(r.from), f.x[1].max(r.to)];
                f.y[1] = r.y;
            }
            let mut gives = vec![0.0f64; fronts.len()];
            for (f, gives) in fronts.iter().zip(&mut gives) {
                let whole = sum[f.root as usize];
                let mid = [1, 2, 3].map(|k| f.m[k] / f.m[0]);
                let arm: [f64; 3] = std::array::from_fn(|k| whole[k + 1] / whole[0] - mid[k]);
                let long = dot(arm, arm).sqrt();
                if long < 1e-3 {
                    continue;
                }
                // Pushed to any side it bends about the front: weakest along one of the two main
                // directions of the front, seen along the arm.
                let along = arm.map(|a| a / long);
                let u = if along[2].abs() < 0.9 { [along[1], -along[0], 0.0] } else { [0.0, along[2], -along[1]] };
                let u = u.map(|a| a / dot(u, u).sqrt());
                let v = [
                    along[1] * u[2] - along[2] * u[1],
                    along[2] * u[0] - along[0] * u[2],
                    along[0] * u[1] - along[1] * u[0],
                ];
                let wall = thick * thick / 12.0;
                let [w, .., nxx, nxy, nyy] = f.m;
                let [xx, xy, yy, xz, yz, zz] = std::array::from_fn(|k| {
                    let (a, b) = [(0, 0), (0, 1), (1, 1), (0, 2), (1, 2), (2, 2)][k];
                    f.m[4 + k] - mid[a] * mid[b] * w
                });
                // How stiff it is along `a` and `b`.
                let stiff = |a: [f64; 3], b: [f64; 3]| {
                    a[0] * b[0] * (xx + wall * nxx) + a[1] * b[1] * (yy + wall * nyy) + a[2] * b[2] * zz
                        + (a[0] * b[1] + a[1] * b[0]) * (xy + wall * nxy)
                        + (a[0] * b[2] + a[2] * b[0]) * xz
                        + (a[1] * b[2] + a[2] * b[1]) * yz
                };
                let tilt = 0.5 * (2.0 * stiff(u, v)).atan2(stiff(u, u) - stiff(v, v));
                let newton = whole[0] * self.dx * self.dy * thick * WEIGHT * 9.81e-3;
                let needs = newton * load * long;
                let from = |x: u32, y: u32| {
                    let p = place(x as usize, y);
                    [p[0] - mid[0], p[1] - mid[1], p[2] - mid[2]]
                };
                // How many times too much is asked of it.
                *gives = [tilt, tilt + TAU / 4.0].iter().map(|t| {
                    let e: [f64; 3] = std::array::from_fn(|k| u[k] * t.cos() + v[k] * t.sin());
                    let bears = |end: f64| thick * stiff(e, e) / end * stress;
                    // Certainly no further out than this; only what might be weak is looked at closely.
                    let arc = f64::from(f.x[1] - f.x[0]) * self.dx;
                    let bulge = if arc < radius { arc * arc / (8.0 * radius) } else { 2.0 * radius };
                    let ends = f.x.iter().flat_map(|&x| f.y.map(|y| dot(from(x, y), e).abs())).fold(0.0, f64::max);
                    if needs <= bears(ends + bulge + thick / 2.0 + self.dx / 2.0) {
                        return 0.0;
                    }
                    let mut end = 0.0f64;
                    for &i in own.iter().filter(|&&i| parent_of(&parent, i) == f.root) {
                        let r = &runs[i as usize];
                        for x in r.from..=r.to {
                            let [c, s] = out[x as usize];
                            let n = (c * e[0] + s * e[1]).abs().min(1.0);
                            end = end.max(dot(from(x, r.y), e).abs() + n * thick / 2.0 + (1.0 - n * n).sqrt() * self.dx / 2.0);
                        }
                    }
                    needs / bears(end)
                }).fold(0.0, f64::max);
                if *gives > 1.0 {
                    weak.push(Weak { level: l as u32, size: whole[0].round() as usize, at: f.at });
                }
            }
            while let Some(&[_, run, bar]) = through.get(next).filter(|t| t[0] as usize == l) {
                let root = find(&mut parent, run);
                let k = slot[root as usize] as usize;
                if fronts.get(k).is_some_and(|f| f.root == root) {
                    short[bar as usize] = short[bar as usize].max(gives[k]);
                }
                next += 1;
            }
        }
        (weak, short)
    }

    /// The piece beyond `level` that `at` belongs to.
    fn piece(&self, level: &[u32], from: u32, at: usize) -> Vec<bool> {
        let is = Bits::new(self.span(), self.h, |x, y| (from..u32::MAX).contains(&level[y * self.w + x]));
        let mut runs = is.runs(true, self.wraps);
        let (of, _) = runs.pieces();
        let nodes = |r: &Run| r.y as usize * self.w + r.from as usize..=r.y as usize * self.w + r.to as usize;
        let mine = runs.runs.iter().position(|r| nodes(r).contains(&at)).map(|i| of[i]);
        let mut is = vec![false; level.len()];
        for (r, _) in runs.runs.iter().zip(&of).filter(|(_, p)| Some(**p) == mine) {
            is[nodes(r)].fill(true);
        }
        is
    }

    /// Adds bars, and widens them, until every piece holds `load` times its weight; no bar across
    /// an edge between two sides: `edges` is where they begin and end, in nodes. `bars`: those there are, in nodes, and their widths in
    /// mm, from `least` to `most`: new ones come behind. Returns how many came, and how many pieces
    /// are still weak because no bar would reach.
    ///
    /// `upright`: printed standing; `folds`: bars may run along an edge between two sides.
    ///
    /// Narrow bars spread out hold more for the light they take than a wide one, so a piece gets
    /// another bar before any gets much wider. Up to twice the narrowest a bar is widened straight
    /// away, which takes less light than one more; beyond that only where no other finds room.
    pub fn brace(&mut self, held: impl Fn(usize) -> bool, edges: &[usize], bars: &mut Vec<(Bar, f64)>, [least, most]: [f64; 2], thick: f64, [upright, folds]: [bool; 2], load: f64) -> (usize, usize) {
        let stress = if upright { UPRIGHT } else { FLAT };
        let tied = bars.len();
        // One bar brings the others of its set, so a regular picture is held regularly.
        let sym = Symmetry::of(self, edges);
        let held = Bits::new(self.w, self.h, |x, y| held(y * self.w + x));
        // Where no bar reaches past a weak place, none further along the same neck helps either:
        // the piece, its size, and the columns and rows it lies in.
        let mut stuck: Vec<(Vec<bool>, usize, [f64; 4])> = Vec::new();
        loop {
            let solid = self.thick(2.5 * most);
            let level = self.levels(&held, &solid);
            let (mut weak, short) = self.weak(&level, &solid, thick, stress, load, bars);
            weak.sort_by_key(|w| (std::cmp::Reverse(w.size), w.at));
            if self.widen(bars, &short, thick, most.min(2.0 * least)) {
                continue;
            }
            let bar = weak.iter().find_map(|w| {
                if stuck.iter().any(|(all, size, _)| all[w.at] && w.size * 5 > size * 3) {
                    return None;
                }
                let all = self.piece(&level, w.level, w.at);
                let bar = self.way(&level, &weak, w, &all, edges, least);
                if bar.is_none() {
                    let mut within = [f64::MAX, 0.0, f64::MAX, 0.0];
                    for (x, y) in (0..all.len()).filter(|&i| all[i]).map(|i| ((i % self.w) as f64, (i / self.w) as f64)) {
                        within = [within[0].min(x), within[1].max(x), within[2].min(y), within[3].max(y)];
                    }
                    stuck.push((all, w.size, within));
                    return None;
                }
                bar.map(|(a, b)| (a, b, all))
            });
            let Some((a, b, all)) = bar.filter(|_| bars.len() - tied < MOST) else {
                if self.widen(bars, &short, thick, most) {
                    continue;
                }
                // A piece shows up once per step along its neck: count it once.
                let mut left: Vec<Vec<bool>> = Vec::new();
                for w in &weak {
                    if !left.iter().any(|p| p[w.at]) {
                        left.push(self.piece(&level, w.level, w.at));
                    }
                }
                return (bars.len() - tied, left.len());
            };
            let at = |i: usize| [(i % self.w) as f64, (i / self.w) as f64];
            let mut set = sym.set([at(a), at(b)], least / self.dx * 1.5 + 1.0, folds);
            // Only from material to material, where the picture is a little less regular.
            let nodes = |p: [f64; 2]| {
                let (x, y) = (p[0].round() as i64, p[1].round() as i64);
                (-2..=2).flat_map(move |j| (-2..=2).map(move |i| (x + i, y + j))).filter_map(|(x, y)| {
                    let x = if self.wraps { x.rem_euclid(self.span() as i64) } else { x };
                    ((0..self.w as i64).contains(&x) && (0..self.h as i64).contains(&y)).then(|| y as usize * self.w + x as usize)
                })
            };
            let mut k = 0;
            set.retain(|b| { k += 1; k == 1 || b.iter().all(|&p| nodes(p).any(|i| self.solid(i))) });
            if set.iter().all(|b| nodes(b[0]).any(|i| all[i])) {
                set = sym.thinned(set, [(self.w - 1) as f64 / 2.0, (self.h - 1) as f64 / 2.0]);
            }
            // A new bar is something to hold on to for what was out of reach of everything: unless
            // it is a part of that itself.
            let (far, round) = (LONGEST / self.dx, self.span() as f64);
            stuck.retain(|(all, _, [x0, x1, y0, y1])| {
                let near = |p: [f64; 2]| (y0 - far..=y1 + far).contains(&p[1]) && [-round, 0.0, round].iter().any(|r| (x0 - far..=x1 + far).contains(&(p[0] + r)));
                !set.iter().flatten().any(|&p| near(p) && !nodes(p).any(|i| all[i]))
            });
            for &[a, b] in &set {
                self.rooted_bar(a, b, least);
            }
            bars.extend(set.into_iter().map(|b| (b, least)));
        }
    }

    /// Makes every bar as wide as the weak pieces on it need, `short` being how many times too much
    /// they ask of it, but none wider than `most` mm. Whether any got wider.
    fn widen(&mut self, bars: &mut [(Bar, f64)], short: &[f64], thick: f64, most: f64) -> bool {
        let mut any = false;
        for (([a, b], width), &short) in bars.iter_mut().zip(short) {
            // A little more than reckoned, as bars are made of whole nodes.
            let to = (1.1 * wider(*width, thick, short)).min(most);
            if short > 1.0 && to > *width {
                (*width, any) = (to, true);
                self.rooted_bar(*a, *b, to);
            }
        }
        any
    }

    /// The best bar for a weak piece, `all` its nodes, from it to what is held without it: short,
    /// and away from what holds it now.
    fn way(&self, level: &[u32], weak: &[Weak], w: &Weak, all: &[bool], edges: &[usize], width: f64) -> Option<(usize, usize)> {
        // What hangs on a long neck is held by its body, not by its neck.
        let body = weak.iter().filter(|b| b.size * 5 > w.size * 3 && all[b.at]).max_by_key(|b| b.level)?;
        let heart = self.piece(level, body.level, body.at);
        let heart = |i: usize| heart[i] && level[i] > body.level;
        let (clear, _) = self.nearest(|i| all[i] && !heart(i));
        let one_side = |a: usize, b: usize| {
            let (a, b) = (a % self.w, b % self.w);
            edges.iter().skip(1).find(|&&e| e > a.min(b)).is_none_or(|&e| a.max(b) <= e)
        };
        let mut apart = (0.35 * (w.size as f64).sqrt() * self.dx).min(15.0).max(3.0 * width);
        while apart >= 2.0 * width {
            let far = ((apart / self.dx) * (apart / self.dx)) as f32;
            let (near, from) = self.nearest(|i| level[i] != u32::MAX && !all[i] && clear[i] >= far);
            let long = ((LONGEST / self.dx) * (LONGEST / self.dx)) as f32;
            // Of bars about as long, the one further from the others carries more.
            let cost = |i: usize| near[i].sqrt() - 0.15 * clear[i].min(4.0 * far).sqrt();
            let best = (0..level.len())
                .filter(|&i| heart(i) && near[i] < long && clear[i] >= far && one_side(i, from[i] as usize))
                .min_by(|&a, &b| cost(a).total_cmp(&cost(b)));
            if let Some(i) = best {
                return Some((i, from[i] as usize));
            }
            apart *= 0.6;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 60 x 50 mm at 0.25 mm, held along the lower edge; dark where `ink` says, in mm.
    fn field(ink: impl Fn(f64, f64) -> bool) -> Field {
        let (w, h) = (241, 201);
        let v = (0..w * h).map(|i| if ink((i % w) as f64 * 0.25, (i / w) as f64 * 0.25) { 1.0 } else { 0.0 }).collect();
        Field { w, h, dx: 0.25, dy: 0.25, v, wraps: false }
    }
    fn brace(f: &mut Field) -> (usize, usize) {
        let w = f.w;
        f.brace(|i| i / w <= 16, &[0, w], &mut Vec::new(), [1.0, 1.0], 2.0, [false; 2], 40.0)
    }

    #[test]
    fn a_heavy_piece_on_one_bar_gets_more_and_a_light_one_does_not() {
        let hung = |size: f64| field(move |x, y| y <= 5.0 || (x - 30.0).abs() < 0.5 && y < 12.0 || (x - 30.0).abs() < size && y > 10.0 && y < 10.0 + size);
        assert_eq!(brace(&mut hung(3.0)), (0, 0));
        let mut heavy = hung(28.0);
        let (bars, weak) = brace(&mut heavy);
        assert!((2..=6).contains(&bars) && weak == 0, "{bars} bars, {weak} weak");
        // Once it holds, it stays as it is.
        assert_eq!(brace(&mut heavy), (0, 0));
        // The widest bar the app offers is wider than bars are usually set apart.
        let mut f = hung(28.0);
        let w = f.w;
        f.brace(|i| i / w <= 16, &[0, w], &mut Vec::new(), [6.0, 6.0], 2.0, [false; 2], 40.0);
    }

    #[test]
    fn bars_are_no_wider_than_they_have_to_be() {
        let hung = || field(|x, y| y <= 5.0 || (x - 30.0).abs() < 0.5 && y < 12.0 || (x - 30.0).abs() < 28.0 && y > 10.0 && y < 38.0);
        let dark = |range: [f64; 2]| {
            let (mut f, mut bars) = (hung(), Vec::new());
            let w = f.w;
            let (_, weak) = f.brace(|i| i / w <= 16, &[0, w], &mut bars, range, 2.0, [false; 2], 40.0);
            assert!(weak == 0 && bars.iter().all(|b| (range[0]..=range[1]).contains(&b.1)), "{weak} weak, {bars:?}");
            bars.iter().map(|([a, b], width)| (a[0] - b[0]).hypot(a[1] - b[1]) * width).sum::<f64>()
        };
        let (narrow, wide) = (dark([0.8, 3.0]), dark([3.0, 3.0]));
        assert!(narrow < 0.6 * wide, "{narrow} {wide}");
    }

    #[test]
    fn a_bar_gets_as_wide_as_its_piece_needs() {
        // A plate on a long bar, out of reach of anything else.
        let (w, h) = (241, 141);
        let v = (0..w * h).map(|i: usize| if i / w <= 10 || i / w > 100 && (i % w).abs_diff(120) < 50 { 1.0 } else { 0.0 }).collect();
        let plate = Field { w, h, dx: 0.5, dy: 0.5, v, wraps: false };
        let of = |most: f64| {
            let (mut f, mut bars) = (plate.clone(), vec![([[120.0, 10.0], [120.0, 101.0]], 0.8)]);
            f.rooted_bar(bars[0].0[0], bars[0].0[1], 0.8);
            let left = f.brace(|i| i / w <= 8, &[0, w], &mut bars, [0.8, most], 2.0, [false; 2], 40.0);
            (left, bars[0].1)
        };
        assert_eq!(of(0.8), ((0, 1), 0.8));
        let (left, width) = of(5.0);
        assert!(left.1 == 0 && width > 0.8 && width < 5.0, "{left:?} {width}");
    }

    #[test]
    fn more_material_needs_more_bars() {
        // Off to one side: even bars left and right would hold it all at once.
        let bars = |high: f64| brace(&mut field(move |x, y| y <= 5.0 || (x - 30.0).abs() < 0.5 && y < 12.0 || (x - 26.0).abs() < 25.0 && y > 10.0 && y < 10.0 + high)).0;
        let n = [6.0, 20.0, 38.0].map(bars);
        assert!(n[0] < n[1] && n[1] < n[2], "{n:?}");
    }

    #[test]
    fn thin_places_at_different_heights_are_weighed_together() {
        // A slab on two legs: one thin at its foot, the other at its top.
        let legs = |x: f64, y: f64| (x - 20.0).abs() < if y < 10.0 { 0.5 } else { 4.0 } || (x - 40.0).abs() < if y > 13.0 { 0.5 } else { 4.0 };
        let mut f = field(|x, y| y <= 5.0 || y < 20.0 && legs(x, y) || y >= 19.0 && y < 47.0 && (x - 30.0).abs() < 28.0);
        let (bars, weak) = brace(&mut f);
        assert!(bars >= 1 && weak == 0, "{bars} bars, {weak} weak");
    }

    #[test]
    fn a_neck_too_long_for_any_bar_is_left_alone() {
        // Bars from the plate to its own neck would not take any weight off the neck's foot.
        let (w, h) = (241, 241);
        let ink = |x: f64, y: f64| y <= 5.0 || (x - 60.0).abs() < 0.6 || y > 70.0 && (x - 60.0).abs() < 55.0;
        let v = (0..w * h).map(|i| if ink((i % w) as f64 * 0.5, (i / w) as f64 * 0.5) { 1.0 } else { 0.0 }).collect();
        let mut f = Field { w, h, dx: 0.5, dy: 0.5, v, wraps: false };
        assert_eq!(f.brace(|i| i / w <= 8, &[0, w], &mut Vec::new(), [1.0, 1.0], 2.0, [false; 2], 40.0), (0, 1));
    }

    #[test]
    fn a_wide_foot_needs_nothing() {
        assert_eq!(brace(&mut field(|x, y| y <= 5.0 || (x - 30.0).abs() < 12.0)), (0, 0));
    }

    #[test]
    fn a_wide_sign_round_a_lamp_stands_on_a_few_bars() {
        // Half the way round, on three bars: the curve stiffens it, more and more bars do not.
        let (w, h) = (721, 161);
        let ink = |x: f64, y: f64| y <= 5.0 || y < 22.0 && [100.0, 180.0, 260.0].iter().any(|b| (x - b).abs() < 0.6) || (x - 180.0).abs() < 90.0 && y > 20.0 && y < 65.0;
        let v = (0..w * h).map(|i| if ink((i % w) as f64 * 0.5, (i / w) as f64 * 0.5) { 1.0 } else { 0.0 }).collect();
        let mut f = Field { w, h, dx: 0.5, dy: 0.5, v, wraps: true };
        let (bars, weak) = f.brace(|i| i / w <= 8, &[0, w], &mut Vec::new(), [1.0, 1.0], 2.0, [true; 2], 40.0);
        assert!(bars <= 6 && weak == 0, "{bars} bars, {weak} weak");
    }

    #[test]
    fn a_closed_shade_is_checked_over_its_seam() {
        // The same piece in the middle and over the seam.
        let ink = |x: f64, y: f64| y <= 5.0 || x.abs() < 0.5 && y < 12.0 || x.abs() < 20.0 && y > 10.0 && y < 35.0;
        let middle = Field { wraps: true, ..field(|x, y| ink(x - 30.0, y)) };
        let seam = Field { wraps: true, ..field(|x, y| ink(x - (x / 60.0).round() * 60.0, y)) };
        let (a, b) = (brace(&mut { middle }), brace(&mut { seam }));
        assert!(a.0 > 0 && a.1 == 0 && b.1 == 0 && a.0.abs_diff(b.0) <= 1, "{a:?} {b:?}");
    }
}
