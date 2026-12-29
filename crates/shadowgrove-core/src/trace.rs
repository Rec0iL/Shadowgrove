//! Outlines of a field: marching squares, then fewer points.

use crate::raster::Field;

pub type Loop = Vec<[f64; 2]>;

/// Closed outlines in mm with material on their left: outer ones counter-clockwise, holes
/// clockwise. The border of the field closes them; points on it lie on it exactly.
pub fn outlines(f: &Field) -> Vec<Loop> {
    let (pw, ph) = (f.w + 2, f.h + 2);
    let value = |i: usize, j: usize| {
        if i == 0 || j == 0 || i > f.w || j > f.h { 0.0 } else { f64::from(f.v[(j - 1) * f.w + i - 1]) }
    };
    // Every grid edge the outline crosses has one successor. Edge 2n starts at node n to the
    // right, 2n + 1 upwards.
    let mut next = vec![u32::MAX; pw * ph * 2];
    for j in 0..ph - 1 {
        for i in 0..pw - 1 {
            let s = |x: usize, y: usize| usize::from(value(x, y) > 0.5);
            let case = s(i, j) | s(i + 1, j) << 1 | s(i + 1, j + 1) << 2 | s(i, j + 1) << 3;
            if case == 0 || case == 15 {
                continue;
            }
            let n = j * pw + i;
            let (b, l, r, t) = (2 * n, 2 * n + 1, 2 * (n + 1) + 1, 2 * (n + pw));
            let mut go = |from: usize, to: usize| next[from] = to as u32;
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
    let point = |e: usize| {
        let (i, j) = (e / 2 % pw, e / 2 / pw);
        let (i2, j2) = if e % 2 == 0 { (i + 1, j) } else { (i, j + 1) };
        let (a, b) = (value(i, j), value(i2, j2));
        // Kept off the nodes, so no two points of an outline fall together.
        let t = ((0.5 - a) / (b - a)).clamp(0.02, 0.98);
        let place = |lo: usize, hi: usize, size: usize, step: f64| {
            if lo == 0 && hi == 1 {
                0.0
            } else if hi > size && lo != hi {
                (size - 1) as f64 * step
            } else {
                (lo as f64 - 1.0 + t * (hi - lo) as f64) * step
            }
        };
        [place(i, i2, f.w, f.dx), place(j, j2, f.h, f.dy)]
    };
    let mut loops = Vec::new();
    for start in 0..next.len() {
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
        let size = [(f.w - 1) as f64 * f.dx, (f.h - 1) as f64 * f.dy];
        let pts = simplify(&pts, f.dx.min(f.dy) * 0.25, size);
        if pts.len() >= 3 && area(&pts).abs() > f.dx * f.dy * 0.5 {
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
fn simplify(p: &[[f64; 2]], tol: f64, size: [f64; 2]) -> Loop {
    let n = p.len();
    if n < 4 {
        return p.to_vec();
    }
    let borders = |q: [f64; 2]| {
        [q[0] == 0.0, q[0] == size[0], q[1] == 0.0, q[1] == size[1]]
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
        let (mut worst, mut at) = (tol, 0);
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
    fn full_field_is_its_exact_rectangle() {
        let l = outlines(&Field { w: 11, h: 6, dx: 0.5, dy: 0.5, v: vec![1.0; 66], wraps: false });
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].len(), 4, "{:?}", l[0]);
        assert_eq!(area(&l[0]), 12.5);
    }
}
