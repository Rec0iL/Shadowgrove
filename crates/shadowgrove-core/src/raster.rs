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

impl Field {
    pub fn solid(&self, i: usize) -> bool {
        self.v[i] > 0.5
    }

    /// Squared distance in nodes to, and index of, the nearest node for which `is` holds.
    fn nearest(&self, is: impl Fn(usize) -> bool) -> (Vec<f32>, Vec<u32>) {
        let (w, h) = (self.w, self.h);
        // Up each column: the row of the nearest hit in that column.
        let mut row = vec![NONE; w * h];
        for x in 0..w {
            let mut last = NONE;
            for y in 0..h {
                if is(y * w + x) {
                    last = y as u32;
                }
                row[y * w + x] = last;
            }
            let mut last = NONE;
            for y in (0..h).rev() {
                let i = y * w + x;
                if row[i] == y as u32 {
                    last = y as u32;
                }
                if last != NONE && (row[i] == NONE || (last - y as u32) < (y as u32 - row[i])) {
                    row[i] = last;
                }
            }
        }
        // Along each row: lower envelope of the columns' parabolas (Felzenszwalb, Huttenlocher).
        let mut dist = vec![f32::INFINITY; w * h];
        let mut from = vec![NONE; w * h];
        let mut hull: Vec<(usize, f64, f64)> = Vec::with_capacity(w);
        for y in 0..h {
            hull.clear();
            for x in 0..w {
                let r = row[y * w + x];
                if r == NONE {
                    continue;
                }
                let g = (r as f64 - y as f64).powi(2);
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
            for x in 0..w {
                while k + 1 < hull.len() && hull[k + 1].2 < x as f64 {
                    k += 1;
                }
                if let Some(&(q, g, _)) = hull.get(k) {
                    dist[y * w + x] = (g + (x as f64 - q as f64).powi(2)) as f32;
                    from[y * w + x] = row[y * w + q] * w as u32 + q as u32;
                }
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
        let (d, _) = self.nearest(|i| !self.solid(i));
        let d: Vec<f32> = d.into_iter().map(f32::sqrt).collect();
        let core = self.nearest(|i| self.solid(i) && f64::from(d[i]) > r).0;
        // What a disc of that width cannot reach, reduced to its middle line.
        let (w, h) = (self.w, self.h);
        let limit = ((r + 0.5) * (r + 0.5)) as f32;
        let thin = |i: usize| self.solid(i) && core[i] > limit;
        let mut middle = vec![false; w * h];
        let mut count = 0;
        for y in 1..h - 1 {
            for x in 0..w {
                let i = y * w + x;
                if !thin(i) {
                    continue;
                }
                count += 1;
                let (l, rr) = (i - usize::from(x > 0), i + usize::from(x + 1 < w));
                let gx = (d[rr] - d[l]) / 2.0;
                let gy = (d[i + w] - d[i - w]) / 2.0;
                middle[i] = gx * gx + gy * gy < 0.36;
            }
        }
        if count > 0 {
            let (dm, _) = self.nearest(|i| middle[i]);
            for (v, d) in self.v.iter_mut().zip(dm) {
                *v = v.max((0.5 + r as f32 - d.sqrt()).clamp(0.0, 1.0));
            }
        }
        count
    }

    /// Labels connected material (4-neighbours, like the tracer) from 1; 0 is light.
    pub fn components(&self) -> (Vec<u32>, usize) {
        let (w, h) = (self.w, self.h);
        let mut label = vec![0u32; w * h];
        let mut n = 0;
        let mut stack = Vec::new();
        for start in 0..w * h {
            if label[start] != 0 || !self.solid(start) {
                continue;
            }
            n += 1;
            label[start] = n;
            stack.push(start);
            while let Some(i) = stack.pop() {
                let (x, y) = (i % w, i / w);
                let mut go = |j: usize| {
                    if label[j] == 0 && self.solid(j) {
                        label[j] = n;
                        stack.push(j);
                    }
                };
                if x > 0 { go(i - 1) }
                if x + 1 < w { go(i + 1) }
                if y > 0 { go(i - w) }
                if y + 1 < h { go(i + w) }
                if self.wraps {
                    if x == 0 { go(i + w - 1) }
                    if x + 1 == w { go(i + 1 - w) }
                }
            }
        }
        (label, n as usize)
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

    /// Ties loose bits to what `anchored` holds (node index), by the shortest bars. Bits smaller
    /// than `crumb` mm² are taken away instead.
    pub fn tie(&mut self, anchored: impl Fn(usize) -> bool, crumb: f64, width: Option<f64>) -> Ties {
        let mut ties = Ties::default();
        let (mut label, n) = self.components();
        let mut area = vec![0usize; n + 1];
        let mut root = vec![false; n + 1];
        for (i, &l) in label.iter().enumerate() {
            area[l as usize] += 1;
            root[l as usize] |= l != 0 && anchored(i);
        }
        let least = (crumb / (self.dx * self.dy)).ceil() as usize;
        let crumbs: Vec<bool> = (0..=n).map(|l| l > 0 && !root[l] && area[l] < least).collect();
        ties.crumbs = crumbs.iter().filter(|&&c| c).count();
        for (v, l) in self.v.iter_mut().zip(&mut label) {
            if crumbs[*l as usize] {
                *v = 0.0;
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
        let from = self.nearest(|i| label[i] != 0).1;
        let mut best: HashMap<(u32, u32), (f64, u32, u32)> = HashMap::new();
        let at = |i: u32, w: usize| [(i as usize % w) as f64, (i as usize / w) as f64];
        for i in 0..label.len() {
            for j in [(i % self.w + 1 < self.w).then_some(i + 1), (i + self.w < label.len()).then_some(i + self.w)] {
                let Some(j) = j else { continue };
                let (a, b) = (from[i], from[j]);
                let (la, lb) = (label[a as usize], label[b as usize]);
                if la == lb {
                    continue;
                }
                let (pa, pb) = (at(a, self.w), at(b, self.w));
                let d = (pa[0] - pb[0]).hypot(pa[1] - pb[1]);
                let (key, val) = if la < lb { ((la, lb), (d, a, b)) } else { ((lb, la), (d, b, a)) };
                let e = best.entry(key).or_insert(val);
                if (val.0, val.1, val.2) < (e.0, e.1, e.2) {
                    *e = val;
                }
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
        let r = width / 2.0 / self.dx;
        for ((a, b), (d, pa, pb)) in edges {
            let (ra, rb) = (find(&mut parent, a as usize), find(&mut parent, b as usize));
            if ra == rb {
                continue;
            }
            // 0 stands for everything anchored and must stay a root.
            parent[ra.max(rb)] = ra.min(rb);
            let (pa, pb) = (at(pa, self.w), at(pb, self.w));
            // Rooted a little inside both pieces, so the joint is as strong as the bar.
            let k = (r + 1.0) / d.max(1e-9);
            let e = [(pb[0] - pa[0]) * k, (pb[1] - pa[1]) * k];
            self.bar([pa[0] - e[0], pa[1] - e[1]], [pb[0] + e[0], pb[1] + e[1]], r);
            let mm = |p: [f64; 2]| [p[0] * self.dx, p[1] * self.dy];
            ties.bars.push([mm(pa), mm(pb)]);
        }
        let (label, n) = self.components();
        let mut held = vec![false; n + 1];
        for (i, &l) in label.iter().enumerate() {
            held[l as usize] |= l != 0 && anchored(i);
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
