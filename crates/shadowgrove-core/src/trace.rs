//! Outlines of a field: marching squares, then fewer points.

use crate::raster::Field;

pub type Loop = Vec<[f64; 2]>;

/// Closed outlines in mm with material on their left: outer ones counter-clockwise, holes
/// clockwise. The border of the field closes them; points on it lie on it exactly.
pub fn outlines(f: &Field) -> Vec<Loop> {
    strip(f, 0, f.w - 1)
}

/// The same between two columns, as if the field ended there. What two strips next to each other
/// have at the column they share fits together.
pub fn strip(f: &Field, first: usize, last: usize) -> Vec<Loop> {
    let w = last - first + 1;
    let (pw, ph) = (w + 2, f.h + 2);
    let value = |i: usize, j: usize| {
        if i == 0 || j == 0 || i > w || j > f.h { 0.0 } else { f64::from(f.v[(j - 1) * f.w + first + i - 1]) }
    };
    // Every grid edge the outline crosses has one successor. Edge 2n starts at node n to the
    // right, 2n + 1 upwards.
    let mut next = vec![u32::MAX; pw * ph * 2];
    let mut starts: Vec<usize> = Vec::new();
    let (mut low, mut high) = (vec![0u64; pw.div_ceil(64) + 1], vec![0u64; pw.div_ceil(64) + 1]);
    for j in 0..ph - 1 {
        std::mem::swap(&mut low, &mut high);
        high.fill(0);
        if j < f.h {
            for (i, &v) in f.v[j * f.w + first..=j * f.w + last].iter().enumerate() {
                high[(i + 1) / 64] |= u64::from(v > 0.5) << ((i + 1) % 64);
            }
        }
        for k in 0..low.len() - 1 {
            // Squares whose corners are not all alike, 64 at a time.
            let [a, b] = [&low, &high].map(|r| (r[k], r[k] >> 1 | r[k + 1] << 63));
            let mut mixed = (a.0 | a.1 | b.0 | b.1) & !(a.0 & a.1 & b.0 & b.1);
            while mixed != 0 {
                let bit = mixed.trailing_zeros() as usize;
                mixed &= mixed - 1;
                let i = k * 64 + bit;
                let s = |row: u64| (row >> bit & 1) as usize;
                let case = s(a.0) | s(a.1) << 1 | s(b.1) << 2 | s(b.0) << 3;
                let n = j * pw + i;
                let (b, l, r, t) = (2 * n, 2 * n + 1, 2 * (n + 1) + 1, 2 * (n + pw));
                let mut go = |from: usize, to: usize| {
                    next[from] = to as u32;
                    starts.push(from);
                };
                match case {
                    1 => go(b, l),
                    2 => go(r, b),
                    3 => go(r, l),
                    4 => go(t, r),
                    5 => { go(b, l); go(t, r) }
                    6 => go(t, b),
                    7 => go(t, l),
                    8 => go(l, t),
                    9 => go(b, t),
                    10 => { go(r, b); go(l, t) }
                    11 => go(r, t),
                    12 => go(l, r),
                    13 => go(b, r),
                    _ => go(l, b),
                }
            }
        }
    }
    let point = |e: usize| {
        let (i, j) = (e / 2 % pw, e / 2 / pw);
        let (i2, j2) = if e % 2 == 0 { (i + 1, j) } else { (i, j + 1) };
        let (a, b) = (value(i, j), value(i2, j2));
        // Kept off the nodes, so no two points of an outline fall together.
        let t = ((0.5 - a) / (b - a)).clamp(0.02, 0.98);
        let place = |lo: usize, hi: usize, first: usize, size: usize, step: f64| {
            if lo == 0 && hi == 1 {
                first as f64 * step
            } else if hi > size && lo != hi {
                (first + size - 1) as f64 * step
            } else {
                ((first + lo) as f64 - 1.0 + t * (hi - lo) as f64) * step
            }
        };
        [place(i, i2, first, w, f.dx), place(j, j2, 0, f.h, f.dy)]
    };
    let mut loops = Vec::new();
    starts.sort_unstable();
    for start in starts {
        if next[start] == u32::MAX {
            continue;
        }
        let mut pts: Loop = Vec::new();
        let mut e = start;
        while next[e] != u32::MAX {
            let p = point(e);
            if pts.last() != Some(&p) {
                pts.push(p);
            }
            e = std::mem::replace(&mut next[e], u32::MAX) as usize;
        }
        if pts.len() > 1 && pts.first() == pts.last() {
            pts.pop();
        }
        let ends = [[first as f64 * f.dx, last as f64 * f.dx], [0.0, (f.h - 1) as f64 * f.dy]];
        let pts = simplify(&pts, f.dx.min(f.dy) * 0.25, ends);
        // A crumb at an end stays: the other end may carry on with it.
        if pts.len() >= 3 && (area(&pts).abs() > f.dx * f.dy * 0.5 || pts.iter().any(|p| ends[0].contains(&p[0]))) {
            loops.push(pts);
        }
    }
    loops
}

pub fn area(p: &[[f64; 2]]) -> f64 {
    (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>() / 2.0
}

/// Douglas-Peucker on a closed outline. Points where it meets or leaves the border stay, so the
/// two ends of a shade that closes on itself still match.
fn simplify(p: &[[f64; 2]], tol: f64, ends: [[f64; 2]; 2]) -> Loop {
    let n = p.len();
    if n < 4 {
        return p.to_vec();
    }
    let borders = |q: [f64; 2]| {
        [q[0] == ends[0][0], q[0] == ends[0][1], q[1] == ends[1][0], q[1] == ends[1][1]]
    };
    let mut fixed: Vec<usize> = (0..n)
        .filter(|&i| {
            let (a, b, c) = (borders(p[(i + n - 1) % n]), borders(p[i]), borders(p[(i + 1) % n]));
            (0..4).any(|k| b[k] && !(a[k] && c[k]))
        })
        .collect();
    if fixed.len() < 2 {
        let first = fixed.first().copied().unwrap_or(0);
        let far = |i: &usize| (p[*i][0] - p[first][0]).hypot(p[*i][1] - p[first][1]);
        let second = (0..n).max_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(n / 2);
        fixed = vec![first.min(second), first.max(second)];
        fixed.dedup();
    }
    let mut keep = vec![false; n];
    let mut stack = Vec::new();
    for (k, &a) in fixed.iter().enumerate() {
        keep[a] = true;
        let b = fixed[(k + 1) % fixed.len()];
        stack.push((a, if b > a { b } else { b + n }));
    }
    while let Some((a, b)) = stack.pop() {
        let (pa, pb) = (p[a % n], p[b % n]);
        let (dx, dy) = (pb[0] - pa[0], pb[1] - pa[1]);
        let len = dx.hypot(dy);
        // Nor may a gap at an end, however thin, close at one end only.
        let gap = (0..2).any(|k| pa[0] == ends[0][k] && pb[0] == ends[0][k]);
        let (mut worst, mut at) = (if gap { 0.0 } else { tol }, 0);
        for i in a + 1..b {
            let q = p[i % n];
            let d = if len < 1e-12 {
                (q[0] - pa[0]).hypot(q[1] - pa[1])
            } else {
                ((q[0] - pa[0]) * dy - (q[1] - pa[1]) * dx).abs() / len
            };
            if d > worst {
                (worst, at) = (d, i);
            }
        }
        if at != 0 {
            keep[at % n] = true;
            stack.push((a, at));
            stack.push((at, b));
        }
    }
    (0..n).filter(|&i| keep[i]).map(|i| p[i]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disc_with_a_hole_has_the_right_area() {
        let n = 201;
        let v = (0..n * n)
            .map(|i| {
                let r = ((i % n) as f32 - 100.0).hypot((i / n) as f32 - 100.0);
                (0.5 + 80.0 - r).clamp(0.0, 1.0).min((0.5 + r - 30.0).clamp(0.0, 1.0))
            })
            .collect();
        let l = outlines(&Field { w: n, h: n, dx: 0.1, dy: 0.1, v, wraps: false });
        assert_eq!(l.len(), 2);
        let total: f64 = l.iter().map(|l| area(l)).sum();
        let exact = std::f64::consts::PI * (64.0 - 9.0);
        assert!((total - exact).abs() < 0.3, "{total} {exact}");
        assert!(l.iter().map(Vec::len).sum::<usize>() < 300);
    }

    #[test]
    fn thin_gaps_and_crumbs_at_the_seam_match_at_both_ends() {
        let (w, h) = (41, 40);
        let mut f = Field { w, h, dx: 0.5, dy: 0.5, v: vec![0.0; w * h], wraps: true };
        f.v[..w * 20].fill(1.0);
        // At the seam alone: a gap, and a crumb above it. Next to the one end both run on.
        for x in [0, 1, 2, w - 1] {
            f.v[10 * w + x] = 0.45;
            f.v[30 * w + x] = 0.55;
        }
        let at = [0, 10, 20, 30, w - 1];
        let strips: Vec<_> = at.windows(2).map(|c| strip(&f, c[0], c[1])).collect();
        let mut m = crate::TriMesh::strips(&strips, &at.map(|i| i as f64 * f.dx));
        m.join_ends((w - 1) as f64 * f.dx);
        assert!(m.is_closed());
    }

    #[test]
    fn full_field_is_its_exact_rectangle() {
        let l = outlines(&Field { w: 11, h: 6, dx: 0.5, dy: 0.5, v: vec![1.0; 66], wraps: false });
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].len(), 4, "{:?}", l[0]);
        assert_eq!(area(&l[0]), 12.5);
    }
}
