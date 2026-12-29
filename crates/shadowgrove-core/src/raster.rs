//! Fields on a grid of nodes: 0 is light, 1 is material, 0.5 is the outline.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Field {
    /// Nodes across and up; node (i, j) lies at `(i * dx, j * dy)`.
    pub w: usize,
    pub h: usize,
    pub dx: f64,
    pub dy: f64,
    pub v: Vec<f32>,
    /// The first and last column are the same place (a shade that closes on itself).
    pub wraps: bool,
}

const NONE: u32 = u32::MAX;

/// One bit per node: what takes a distance per node elsewhere takes a few shifts per 64 here.
#[derive(Clone)]
pub(crate) struct Bits {
    w: usize,
    h: usize,
    /// Words per row.
    n: usize,
    b: Vec<u64>,
}

impl Bits {
    pub fn new(w: usize, h: usize, is: impl Fn(usize, usize) -> bool) -> Bits {
        let n = w.div_ceil(64);
        let mut b = vec![0u64; n * h];
        for (y, row) in b.chunks_exact_mut(n).enumerate() {
            for (k, word) in row.iter_mut().enumerate() {
                *word = (k * 64..w.min(k * 64 + 64)).fold(0, |a, x| a | u64::from(is(x, y)) << (x % 64));
            }
        }
        Bits { w, h, n, b }
    }

    pub fn at(&self, x: usize, y: usize) -> bool {
        self.b[y * self.n + x / 64] >> (x % 64) & 1 != 0
    }

    fn any(&self) -> bool {
        self.b.iter().any(|&b| b != 0)
    }

    fn row(&self, y: usize) -> &[u64] {
        &self.b[y * self.n..(y + 1) * self.n]
    }

    /// Nothing is set past the last column.
    fn trim(mut self) -> Bits {
        if self.w % 64 != 0 {
            self.b.iter_mut().skip(self.n - 1).step_by(self.n).for_each(|b| *b &= (1 << (self.w % 64)) - 1);
        }
        self
    }

    pub fn not(mut self) -> Bits {
        self.b.iter_mut().for_each(|b| *b = !*b);
        self.trim()
    }

    /// Every node whose squared distance to a set one is at most `r2`.
    pub fn grown(&self, r2: f64) -> Bits {
        let root = |v: f64| (1..).take_while(|&k| (k * k) as f64 <= v).last().unwrap_or(0);
        let r = root(r2);
        let n = self.n;
        let mut out = vec![0u64; self.b.len()];
        for y in 0..self.h {
            let row = self.row(y);
            if row.iter().all(|&b| b == 0) {
                continue;
            }
            // The disc's rows from its narrow ends to its middle: each a little wider.
            let (mut wide, mut m) = (row.to_vec(), 0);
            for dy in (0..=r).rev() {
                while m < root(r2 - (dy * dy) as f64) {
                    m += 1;
                    let (a, b) = (m / 64, m % 64);
                    for k in a..n {
                        let carry = if b > 0 && k > a { row[k - a - 1] >> (64 - b) } else { 0 };
                        wide[k] |= row[k - a] << b | carry;
                        let carry = if b > 0 && k + 1 < n { row[k + 1] << (64 - b) } else { 0 };
                        wide[k - a] |= row[k] >> b | carry;
                    }
                }
                for y in [y.checked_sub(dy), (y + dy < self.h).then_some(y + dy)].into_iter().flatten() {
                    out[y * n..(y + 1) * n].iter_mut().zip(&wide).for_each(|(o, w)| *o |= w);
                }
            }
        }
        Bits { b: out, ..*self }.trim()
    }

    /// Squared distance to the nearest set node, exact up to `far` nodes, `u16::MAX` beyond.
    fn close(&self, far: usize) -> Vec<u16> {
        let w = self.w;
        let cap = far as u16 + 1;
        let mut d = vec![cap; w * self.h];
        let mut last = vec![cap; w];
        let mut pass = |y: usize| {
            let row = self.row(y);
            for (x, (l, d)) in last.iter_mut().zip(&mut d[y * w..(y + 1) * w]).enumerate() {
                *l = (*l + 1).min(cap) * (1 - (row[x / 64] >> (x % 64)) as u16 % 2);
                *d = (*l).min(*d);
            }
        };
        (0..self.h).for_each(&mut pass);
        // Down again. What the way up left in `last` only grows: it never beats what it found.
        (0..self.h).rev().for_each(&mut pass);
        let mut line = vec![u16::MAX; w + 2 * far];
        for row in d.chunks_exact_mut(w) {
            row.iter_mut().for_each(|d| *d = if *d == cap { u16::MAX } else { *d * *d });
            if row.iter().all(|&d| d == u16::MAX) {
                continue;
            }
            line[far..far + w].copy_from_slice(row);
            for k in 1..=far {
                let (l, r) = (&line[far - k..far - k + w], &line[far + k..far + k + w]);
                for ((d, l), r) in row.iter_mut().zip(l).zip(r) {
                    *d = (*d).min((*l).min(*r).saturating_add((k * k) as u16));
                }
            }
        }
        d
    }

    /// Runs of set nodes, row by row, and which of them hang together. `across`: over corners too,
    /// `round`: over the sides.
    pub fn runs(&self, across: bool, round: bool) -> Runs {
        let mut r = Runs { runs: Vec::new(), parent: Vec::new() };
        let mut below = 0..0;
        let reach = u32::from(across);
        for y in 0..self.h {
            let start = r.runs.len();
            let row = self.row(y);
            let mut x = 0;
            // The next node from x on that is set, or is not.
            let next = |mut x: usize, set: bool| {
                while x < self.w {
                    let word = if set { row[x / 64] } else { !row[x / 64] } >> (x % 64);
                    if word != 0 {
                        return (x + word.trailing_zeros() as usize).min(self.w);
                    }
                    x = (x / 64 + 1) * 64;
                }
                self.w
            };
            while x < self.w {
                let from = next(x, true);
                if from == self.w {
                    break;
                }
                x = next(from, false);
                r.parent.push(r.runs.len() as u32);
                r.runs.push(Run { y: y as u32, from: from as u32, to: x as u32 - 1 });
            }
            let now = start..r.runs.len();
            let (mut a, mut b) = (below.start, now.start);
            while a < below.end && b < now.end {
                let (p, q) = (r.runs[a], r.runs[b]);
                if p.from <= q.to + reach && q.from <= p.to + reach {
                    r.join(a, b);
                }
                if p.to < q.to { a += 1 } else { b += 1 }
            }
            if round && !now.is_empty() {
                let ends = |s: &std::ops::Range<usize>, r: &Runs| {
                    let first = (!s.is_empty() && r.runs[s.start].from == 0).then_some(s.start);
                    (first, (!s.is_empty() && r.runs[s.end - 1].to as usize == self.w - 1).then(|| s.end - 1))
                };
                let ((f, l), (bf, bl)) = (ends(&now, &r), ends(&below, &r));
                let corners = if across { [(f, bl), (bf, l)] } else { [(None, None); 2] };
                for pair in [(f, l)].into_iter().chain(corners) {
                    if let (Some(a), Some(b)) = pair {
                        r.join(a, b);
                    }
                }
            }
            below = now;
        }
        r
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Run {
    pub y: u32,
    pub from: u32,
    /// The last node, not the one after it.
    pub to: u32,
}

pub(crate) struct Runs {
    pub runs: Vec<Run>,
    parent: Vec<u32>,
}

/// The first of the set `i` belongs to.
pub(crate) fn find(parent: &mut [u32], mut i: u32) -> u32 {
    while parent[i as usize] != i {
        parent[i as usize] = parent[parent[i as usize] as usize];
        i = parent[i as usize];
    }
    i
}

impl Runs {
    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (find(&mut self.parent, a as u32), find(&mut self.parent, b as u32));
        self.parent[a.max(b) as usize] = a.min(b);
    }

    /// The piece of every run, numbered from 1 in the order they begin, and how many there are.
    pub fn pieces(&mut self) -> (Vec<u32>, usize) {
        let mut of = vec![0; self.runs.len()];
        let mut n = 0;
        for i in 0..of.len() {
            let root = find(&mut self.parent, i as u32) as usize;
            of[i] = if root == i { n += 1; n } else { of[root] };
        }
        (of, n as usize)
    }
}

impl Field {
    pub fn solid(&self, i: usize) -> bool {
        self.v[i] > 0.5
    }

    pub(crate) fn bits(&self) -> Bits {
        Bits::new(self.w, self.h, |x, y| self.v[y * self.w + x] > 0.5)
    }

    /// Squared distance in nodes to, and index of, the nearest node for which `is` holds.
    pub(crate) fn nearest(&self, is: impl Fn(usize) -> bool) -> (Vec<f32>, Vec<u32>) {
        let (w, h) = (self.w, self.h);
        // Up each column: the row of the nearest hit in that column. All columns row by row.
        let mut row = vec![NONE; w * h];
        for y in 0..h {
            let (below, now) = row.split_at_mut(y * w);
            if y > 0 {
                now[..w].copy_from_slice(&below[(y - 1) * w..]);
            }
            for (x, r) in now[..w].iter_mut().enumerate() {
                if is(y * w + x) {
                    *r = y as u32;
                }
            }
        }
        let mut last = vec![NONE; w];
        for y in (0..h).rev() {
            for (r, last) in row[y * w..(y + 1) * w].iter_mut().zip(&mut last) {
                if *r == y as u32 {
                    *last = y as u32;
                } else if *last != NONE && (*r == NONE || (*last - y as u32) < (y as u32 - *r)) {
                    *r = *last;
                }
            }
        }
        // Along each row: lower envelope of the columns' parabolas (Felzenszwalb, Huttenlocher).
        // Nothing behind a hit in the row itself can be nearer than that hit.
        let mut dist = vec![f32::INFINITY; w * h];
        let mut from = vec![NONE; w * h];
        let mut hull: Vec<(usize, f64, f64)> = Vec::with_capacity(w);
        for y in 0..h {
            let row = &row[y * w..(y + 1) * w];
            let mut x = 0;
            while x < w {
                if row[x] == y as u32 {
                    (dist[y * w + x], from[y * w + x]) = (0.0, (y * w + x) as u32);
                    x += 1;
                    continue;
                }
                let end = (x..w).find(|&x| row[x] == y as u32).unwrap_or(w);
                hull.clear();
                for x in x.saturating_sub(1)..(end + 1).min(w) {
                    if row[x] == NONE {
                        continue;
                    }
                    let g = (row[x] as f64 - y as f64).powi(2);
                    let mut start = f64::NEG_INFINITY;
                    while let Some(&(q, gq, sq)) = hull.last() {
                        let s = ((g + (x * x) as f64) - (gq + (q * q) as f64)) / (2.0 * (x - q) as f64);
                        if s <= sq {
                            hull.pop();
                        } else {
                            start = s;
                            break;
                        }
                    }
                    hull.push((x, g, start));
                }
                let mut k = 0;
                for x in x..end {
                    while k + 1 < hull.len() && hull[k + 1].2 < x as f64 {
                        k += 1;
                    }
                    if let Some(&(q, g, _)) = hull.get(k) {
                        dist[y * w + x] = (g + (x as f64 - q as f64).powi(2)) as f32;
                        from[y * w + x] = row[q] * w as u32 + q as u32;
                    }
                }
                x = end;
            }
        }
        (dist, from)
    }

    /// Thickens lines narrower than `width` (mm) to it. Returns how much area was thin, in nodes.
    pub fn thicken(&mut self, width: f64) -> usize {
        let r = width / 2.0 / self.dx;
        if r < 0.75 {
            return 0;
        }
        let solid = self.bits();
        let light = solid.clone().not();
        let limit = (r + 0.5) * (r + 0.5);
        // What a disc of that width cannot reach, reduced to its middle line.
        let reached = light.grown(r * r).not().grown(limit);
        let (w, h) = (self.w, self.h);
        let thin = Bits::new(w, h, |x, y| y > 0 && y + 1 < h && solid.at(x, y) && !reached.at(x, y));
        if !thin.any() {
            return 0;
        }
        let far = r.ceil() as usize + 2;
        let d: Vec<f32> = light.close(far).into_iter().map(|d| f32::from(d).sqrt()).collect();
        let mut count = 0;
        let mut middle = Bits::new(w, h, |_, _| false);
        for run in thin.runs(false, false).runs {
            count += (run.to - run.from + 1) as usize;
            for x in run.from as usize..=run.to as usize {
                let i = run.y as usize * w + x;
                let (l, rr) = (i - usize::from(x > 0), i + usize::from(x + 1 < w));
                let gx = (d[rr] - d[l]) / 2.0;
                let gy = (d[i + w] - d[i - w]) / 2.0;
                if gx * gx + gy * gy < 0.36 {
                    middle.b[run.y as usize * middle.n + x / 64] |= 1 << (x % 64);
                }
            }
        }
        for (v, d) in self.v.iter_mut().zip(middle.close(far)) {
            *v = v.max((0.5 + r as f32 - f32::from(d).sqrt()).clamp(0.0, 1.0));
        }
        count
    }

    /// The outlines moved outwards by `by` mm, or inwards if it is negative.
    pub fn grown(&self, by: f64) -> Field {
        let (out, within) = (self.nearest(|i| self.solid(i)).0, self.nearest(|i| !self.solid(i)).0);
        let edge = (0.5 + by / self.dx) as f32;
        let v = out.iter().zip(&within).map(|(&o, &w)| {
            (edge + if o == 0.0 { w.sqrt() - 0.5 } else { 0.5 - o.sqrt() }).clamp(0.0, 1.0)
        });
        Field { v: v.collect(), ..*self }
    }

    /// Labels connected material (4-neighbours, like the tracer) from 1; 0 is light.
    pub fn components(&self) -> (Vec<u32>, usize) {
        let mut runs = self.bits().runs(false, self.wraps);
        let (of, n) = runs.pieces();
        (self.labels(&runs, &of), n)
    }

    fn labels(&self, runs: &Runs, of: &[u32]) -> Vec<u32> {
        let mut label = vec![0; self.v.len()];
        for (r, &l) in runs.runs.iter().zip(of) {
            label[r.y as usize * self.w + r.from as usize..=r.y as usize * self.w + r.to as usize].fill(l);
        }
        label
    }

    /// Makes both ends of a shade that closes on itself agree.
    pub fn close_seam(&mut self) {
        if self.wraps {
            for y in 0..self.h {
                let (a, b) = (y * self.w, (y + 1) * self.w - 1);
                let v = self.v[a].max(self.v[b]);
                (self.v[a], self.v[b]) = (v, v);
            }
        }
    }

    /// Adds a bar with round ends from `a` to `b` (nodes).
    fn bar(&mut self, a: [f64; 2], b: [f64; 2], r: f64) {
        let (x0, x1) = (a[0].min(b[0]) - r - 1.0, a[0].max(b[0]) + r + 1.0);
        let (y0, y1) = (a[1].min(b[1]) - r - 1.0, a[1].max(b[1]) + r + 1.0);
        let ab = [b[0] - a[0], b[1] - a[1]];
        let len2 = ab[0] * ab[0] + ab[1] * ab[1];
        for y in y0.max(0.0) as usize..=(y1.max(0.0) as usize).min(self.h - 1) {
            for x in x0.floor() as i64..=x1.ceil() as i64 {
                let period = self.w as i64 - 1;
                let xi = if self.wraps { x.rem_euclid(period) } else { x };
                if xi < 0 || xi >= self.w as i64 {
                    continue;
                }
                let p = [x as f64 - a[0], y as f64 - a[1]];
                let t = if len2 > 0.0 { ((p[0] * ab[0] + p[1] * ab[1]) / len2).clamp(0.0, 1.0) } else { 0.0 };
                let d = (p[0] - t * ab[0]).hypot(p[1] - t * ab[1]);
                let v = &mut self.v[y * self.w + xi as usize];
                *v = v.max((0.5 + r - d).clamp(0.0, 1.0) as f32);
            }
        }
        self.close_seam();
    }

    /// A bar `width` mm wide between two pieces, rooted a little inside both, so the joint is as
    /// strong as the bar.
    pub(crate) fn rooted_bar(&mut self, a: [f64; 2], b: [f64; 2], width: f64) {
        let r = width / 2.0 / self.dx;
        let ab = [b[0] - a[0], b[1] - a[1]];
        let k = (r + 1.0) / ab[0].hypot(ab[1]).max(1e-9);
        self.bar([a[0] - ab[0] * k, a[1] - ab[1] * k], [b[0] + ab[0] * k, b[1] + ab[1] * k], r);
    }

    /// The sides of a shade next to each other, as they are glued: neighbours share a column.
    pub(crate) fn joined(sides: &[&Field]) -> Field {
        let one = sides[0];
        let (n, h) = (one.w - 1, sides.iter().map(|s| s.h).max().unwrap_or(0));
        let mut all = Field { w: n * sides.len() + 1, h, v: vec![0.0; (n * sides.len() + 1) * h], wraps: true, ..*one };
        for (k, s) in sides.iter().enumerate() {
            for (from, to) in s.v.chunks_exact(s.w).zip(all.v.chunks_exact_mut(n * sides.len() + 1)) {
                let to = &mut to[k * n..=(k + 1) * n];
                // The one column both have.
                let first = to[0].max(from[0]);
                to.copy_from_slice(from);
                to[0] = first;
            }
        }
        all.close_seam();
        all
    }

    /// Ties loose bits to what `anchored` holds (node index), by the shortest bars. Bits smaller
    /// than `crumb` mm² are taken away instead.
    pub fn tie(&mut self, anchored: impl Fn(usize) -> bool, crumb: f64, width: Option<f64>) -> Ties {
        let mut ties = Ties::default();
        let mut runs = self.bits().runs(false, self.wraps);
        let (mut of, n) = runs.pieces();
        let w = self.w;
        let nodes = |r: &Run| r.y as usize * w + r.from as usize..r.y as usize * w + r.to as usize + 1;
        let mut area = vec![0usize; n + 1];
        let mut root = vec![false; n + 1];
        for (r, &l) in runs.runs.iter().zip(&of) {
            area[l as usize] += nodes(r).len();
            root[l as usize] = root[l as usize] || nodes(r).any(&anchored);
        }
        let least = (crumb / (self.dx * self.dy)).ceil() as usize;
        let crumbs: Vec<bool> = (0..=n).map(|l| l > 0 && !root[l] && area[l] < least).collect();
        ties.crumbs = crumbs.iter().filter(|&&c| c).count();
        for (r, l) in runs.runs.iter().zip(&mut of) {
            if crumbs[*l as usize] {
                let nodes = nodes(r);
                self.v[nodes].fill(0.0);
                *l = 0;
            }
        }
        ties.islands = (1..=n).filter(|&l| !root[l] && !crumbs[l]).count();
        let Some(width) = width.filter(|_| ties.islands > 0 && root.contains(&true)) else {
            ties.loose = ties.islands;
            return ties;
        };

        // Where the areas nearest to two pieces meet, the way between them is short: the best
        // meeting point per pair makes the edges of a shortest tree over all pieces.
        let label = self.labels(&runs, &of);
        let from = self.nearest(|i| label[i] != 0).1;
        let near: Vec<u32> = from.iter().map(|&i| label[i as usize]).collect();
        let mut best: HashMap<(u32, u32), (f64, u32, u32)> = HashMap::new();
        let at = |i: u32, w: usize| [(i as usize % w) as f64, (i as usize / w) as f64];
        let mut meet = |i: usize, j: usize| {
            let (a, b) = (from[i], from[j]);
            let (la, lb) = (near[i], near[j]);
            let (pa, pb) = (at(a, self.w), at(b, self.w));
            let d = (pa[0] - pb[0]).hypot(pa[1] - pb[1]);
            let (key, val) = if la < lb { ((la, lb), (d, a, b)) } else { ((lb, la), (d, b, a)) };
            let e = best.entry(key).or_insert(val);
            if (val.0, val.1, val.2) < (e.0, e.1, e.2) {
                *e = val;
            }
        };
        for (y, row) in near.chunks_exact(self.w).enumerate() {
            for x in (1..self.w).filter(|&x| row[x - 1] != row[x]) {
                meet(y * self.w + x - 1, y * self.w + x);
            }
            let above = near.get((y + 1) * self.w..(y + 2) * self.w).unwrap_or(&[]);
            for x in (0..above.len()).filter(|&x| row[x] != above[x]) {
                meet(y * self.w + x, (y + 1) * self.w + x);
            }
        }
        let mut edges: Vec<_> = best.into_iter().collect();
        edges.sort_by(|a, b| a.1.0.total_cmp(&b.1.0).then(a.0.cmp(&b.0)));
        let mut parent: Vec<usize> = (0..=n).map(|l| if root[l] { 0 } else { l }).collect();
        fn find(p: &mut [usize], mut i: usize) -> usize {
            while p[i] != i {
                p[i] = p[p[i]];
                i = p[i];
            }
            i
        }
        for ((a, b), (_, pa, pb)) in edges {
            let (ra, rb) = (find(&mut parent, a as usize), find(&mut parent, b as usize));
            if ra == rb {
                continue;
            }
            // 0 stands for everything anchored and must stay a root.
            parent[ra.max(rb)] = ra.min(rb);
            let (pa, pb) = (at(pa, self.w), at(pb, self.w));
            self.rooted_bar(pa, pb, width);
            let mm = |p: [f64; 2]| [p[0] * self.dx, p[1] * self.dy];
            ties.bars.push([mm(pa), mm(pb)]);
        }
        let mut runs = self.bits().runs(false, self.wraps);
        let (of, n) = runs.pieces();
        let mut held = vec![false; n + 1];
        for (r, &l) in runs.runs.iter().zip(&of) {
            held[l as usize] = held[l as usize] || nodes(r).any(&anchored);
        }
        ties.loose = held.iter().skip(1).filter(|&&h| !h).count();
        ties
    }
}

#[derive(Debug, Clone, Default)]
pub struct Ties {
    /// Bits that hung in the air before bridging.
    pub islands: usize,
    /// Bits still in the air.
    pub loose: usize,
    /// Bits too small to print, taken away.
    pub crumbs: usize,
    /// The bridges, in mm on the field.
    pub bars: Vec<[[f64; 2]; 2]>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(rows: &[&str]) -> Field {
        let h = rows.len();
        let v = rows.iter().rev().flat_map(|r| r.bytes().map(|b| if b == b'#' { 1.0 } else { 0.0 })).collect();
        Field { w: rows[0].len(), h, dx: 1.0, dy: 1.0, v, wraps: false }
    }

    #[test]
    fn bits_grow_and_measure_like_brute_force() {
        // Wider than one word, and not a whole number of them.
        let (w, h) = (150, 41);
        let mut seed = 3u32;
        let on: Vec<bool> = (0..w * h).map(|_| { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed >> 25 == 0 }).collect();
        let bits = Bits::new(w, h, |x, y| on[y * w + x]);
        let near: Vec<usize> = (0..w * h)
            .map(|i| (0..w * h).filter(|&j| on[j]).map(|j| (i % w).abs_diff(j % w).pow(2) + (i / w).abs_diff(j / w).pow(2)).min().unwrap())
            .collect();
        for r2 in [1.0, 2.0, 7.3, 30.0] {
            let grown = bits.grown(r2);
            assert!((0..w * h).all(|i| grown.at(i % w, i / w) == (near[i] as f64 <= r2)), "{r2}");
        }
        let far = 6;
        for (i, d) in bits.close(far).into_iter().enumerate() {
            assert!(if near[i] <= far * far { usize::from(d) == near[i] } else { usize::from(d) > far * far }, "{i}: {d} {}", near[i]);
        }
        assert!((0..w * h).all(|i| bits.clone().not().at(i % w, i / w) != on[i]));
    }

    #[test]
    fn nearest_matches_brute_force() {
        let mut seed = 7u32;
        let mut f = Field { w: 37, h: 23, dx: 1.0, dy: 1.0, v: vec![0.0; 37 * 23], wraps: false };
        for v in &mut f.v {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *v = if seed >> 27 == 0 { 1.0 } else { 0.0 };
        }
        let (d, from) = f.nearest(|i| f.solid(i));
        for i in 0..f.v.len() {
            let brute = (0..f.v.len())
                .filter(|&j| f.solid(j))
                .map(|j| ((i % 37) as f32 - (j % 37) as f32).powi(2) + ((i / 37) as f32 - (j / 37) as f32).powi(2))
                .fold(f32::INFINITY, f32::min);
            assert_eq!(d[i], brute);
            assert!(f.solid(from[i] as usize));
        }
    }

    #[test]
    fn growing_moves_the_edge() {
        let v = (0..101 * 101).map(|i| if (i % 101_i32 - 50).abs().max((i / 101 - 50).abs()) <= 20 { 1.0 } else { 0.0 }).collect();
        let f = Field { w: 101, h: 101, dx: 0.1, dy: 0.1, v, wraps: false };
        let width = |f: &Field| (0..101).filter(|x| f.solid(50 * 101 + x)).count();
        assert_eq!((width(&f), width(&f.grown(0.5)), width(&f.grown(-0.5))), (41, 51, 31));
        assert_eq!(f.grown(-2.5).components().1, 0);
    }

    #[test]
    fn islands_are_tied_to_the_bottom() {
        let mut f = field(&["..........", ".##....##.", ".##....##.", "..........", "..........", "##########"]);
        let t = f.tie(|i| i < 10, 1.0, Some(1.0));
        assert_eq!((t.islands, t.loose, t.bars.len()), (2, 0, 2));
        assert_eq!(f.components().1, 1);
    }

    #[test]
    fn without_bridges_loose_bits_are_counted_and_crumbs_go() {
        let mut f = field(&["#.........", "......###.", "......###.", "..........", "##########"]);
        let t = f.tie(|i| i < 10, 4.0, None);
        assert_eq!((t.islands, t.loose, t.crumbs), (1, 1, 1));
    }

    #[test]
    fn thin_lines_get_the_width_asked_for() {
        let (w, h) = (81, 61);
        let mut f = Field { w, h, dx: 0.1, dy: 0.1, v: vec![0.0; w * h], wraps: false };
        for y in 0..h {
            for x in 39..42 {
                f.v[y * w + x] = 1.0;
            }
        }
        assert!(f.thicken(1.0) > 0);
        let across = (0..w).filter(|x| f.solid(30 * w + x)).count();
        assert!((9..=11).contains(&across), "{across}");
        // Wide material stays as it is.
        let mut wide = Field { v: vec![1.0; w * h], ..f.clone() };
        assert_eq!(wide.thicken(1.0), 0);
    }
}
