//! Triangle meshes, and the cuts that let a flat outline follow a curved shade.

use std::collections::HashMap;

use manifold_rust::linalg::Vec2;
use manifold_rust::manifold::Manifold as Solid;
use manifold_rust::polygon::triangulate;

use crate::trace::Loop;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TriMesh {
    pub positions: Vec<[f64; 3]>,
    /// Counter-clockwise seen from outside.
    pub triangles: Vec<[u32; 3]>,
}

impl TriMesh {
    pub fn from_solid(s: &Solid) -> TriMesh {
        let gl = s.get_mesh_gl64(-1);
        let stride = (gl.num_prop as usize).max(3);
        let positions: Vec<[f64; 3]> = gl.vert_properties.chunks_exact(stride).map(|v| [v[0], v[1], v[2]]).collect();
        let mut to: Vec<u32> = (0..positions.len() as u32).collect();
        for (&from, &into) in gl.merge_from_vert.iter().zip(&gl.merge_to_vert) {
            to[from as usize] = into as u32;
        }
        let triangles = gl.tri_verts.chunks_exact(3).map(|t| [0, 1, 2].map(|k| to[t[k] as usize])).collect();
        TriMesh { positions, triangles }
    }

    /// Outlines (outer counter-clockwise, holes clockwise) between w = 0 and w = 1.
    pub fn prism(loops: &[Loop]) -> TriMesh {
        TriMesh::strips(&[loops], &[0.0; 2])
    }

    /// The same for outlines cut into strips that end where the next one begins, at `ends`: one
    /// mesh with no walls between them, and no triangle over the cuts.
    pub fn strips<L: AsRef<[Loop]>>(strips: &[L], ends: &[f64]) -> TriMesh {
        let mut m = TriMesh::default();
        // Points and edges the strip before has at the cut.
        let mut points: HashMap<u64, u32> = HashMap::new();
        let mut edges: Vec<[u32; 2]> = Vec::new();
        for (k, loops) in strips.iter().enumerate() {
            let loops = loops.as_ref();
            let left = |p: &[f64; 2]| k > 0 && p[0] == ends[k];
            let right = |p: &[f64; 2]| k + 1 < strips.len() && p[0] == ends[k + 1];
            let mut shared = HashMap::new();
            // Every point twice: below, and above it the next one.
            let ids: Vec<Vec<u32>> = loops
                .iter()
                .map(|l| {
                    let mut id = |p: &[f64; 2]| {
                        let known = if left(p) { points.get(&p[1].to_bits()).copied() } else { None };
                        let id = known.unwrap_or(m.positions.len() as u32);
                        if known.is_none() {
                            m.positions.extend([0.0, 1.0].map(|w| [p[0], p[1], w]));
                        }
                        if right(p) {
                            shared.insert(p[1].to_bits(), id);
                        }
                        id
                    };
                    l.iter().map(&mut id).collect()
                })
                .collect();
            let flat: Vec<u32> = ids.iter().flatten().copied().collect();
            let polys = loops.iter().map(|l| l.iter().map(|p| Vec2::new(p[0], p[1])).collect()).collect();
            for t in triangulate(&polys, -1.0, true) {
                let [a, b, c] = [t.x, t.y, t.z].map(|i| flat[i as usize]);
                m.triangles.extend([[a, c, b], [a + 1, b + 1, c + 1]]);
            }
            let mut wall = |[a, b]: [u32; 2]| m.triangles.extend([[a, b, b + 1], [a, b + 1, a + 1]]);
            let mut open = Vec::new();
            for (l, ids) in loops.iter().zip(&ids) {
                for i in 0..l.len() {
                    let j = (i + 1) % l.len();
                    let edge = [ids[i], ids[j]];
                    if right(&l[i]) && right(&l[j]) {
                        open.push(edge);
                        continue;
                    }
                    // Material on both sides of the cut needs no wall there.
                    let met = left(&l[i]) && left(&l[j]);
                    match edges.iter().position(|e| met && *e == [edge[1], edge[0]]) {
                        Some(k) => drop(edges.swap_remove(k)),
                        None => wall(edge),
                    }
                }
            }
            edges.drain(..).for_each(&mut wall);
            (points, edges) = (shared, open);
        }
        m
    }

    /// Outlines between w = 0 and w = 1, with a sign cut into the side at 0, `deep` down. The sign's outlines run
    /// like the others and lie well inside.
    pub fn engraved(loops: &[Loop], sign: &[Loop], deep: f64) -> TriMesh {
        let mut m = TriMesh::default();
        // The points of some outlines at one height: their numbers, and the faces between them.
        let layer = |m: &mut TriMesh, loops: &[Loop], w: f64| -> Vec<Vec<u32>> {
            loops.iter().map(|l| l.iter().map(|p| { m.positions.push([p[0], p[1], w]); m.positions.len() as u32 - 1 }).collect()).collect()
        };
        let flat = |loops: &[&Loop], ids: &[&Vec<u32>]| -> Vec<[u32; 3]> {
            let ids: Vec<u32> = ids.iter().flat_map(|l| l.iter().copied()).collect();
            let polys = loops.iter().map(|l| l.iter().map(|p| Vec2::new(p[0], p[1])).collect()).collect();
            triangulate(&polys, -1.0, true).iter().map(|t| [t.x, t.y, t.z].map(|i| ids[i as usize])).collect()
        };
        let walls = |low: &[Vec<u32>], high: &[Vec<u32>]| -> Vec<[u32; 3]> {
            let pairs = low.iter().zip(high).flat_map(|(a, b)| (0..a.len()).map(move |i| (i, (i + 1) % a.len())).map(move |(i, j)| (a[i], a[j], b[i], b[j])));
            pairs.flat_map(|(a, b, c, d)| [[a, b, d], [a, d, c]]).collect()
        };
        let (low, high) = (layer(&mut m, loops, 0.0), layer(&mut m, loops, 1.0));
        let (rim, floor) = (layer(&mut m, sign, 0.0), layer(&mut m, sign, deep));
        let back = |[a, b, c]: [u32; 3]| [a, c, b];
        // Round the sign its outlines are holes: they run the other way there.
        let holes: Vec<Loop> = sign.iter().map(|l| l.iter().rev().copied().collect()).collect();
        let hole_ids: Vec<Vec<u32>> = rim.iter().map(|l| l.iter().rev().copied().collect()).collect();
        let face = flat(&loops.iter().chain(&holes).collect::<Vec<_>>(), &low.iter().chain(&hole_ids).collect::<Vec<_>>());
        m.triangles.extend(face.into_iter().map(back));
        m.triangles.extend(flat(&loops.iter().collect::<Vec<_>>(), &high.iter().collect::<Vec<_>>()));
        m.triangles.extend(flat(&sign.iter().collect::<Vec<_>>(), &floor.iter().collect::<Vec<_>>()).into_iter().map(back));
        m.triangles.extend(walls(&low, &high));
        m.triangles.extend(walls(&rim, &floor).into_iter().map(back));
        m
    }

    /// Cuts every triangle where `along` passes a whole number, so what follows can bend the
    /// mesh there. Neighbours are cut alike: a closed mesh stays closed.
    pub fn cut(&mut self, along: impl Fn([f64; 3]) -> f64) {
        let mut s: Vec<f64> = self
            .positions
            .iter()
            .map(|&p| {
                let v = along(p);
                if (v - v.round()).abs() < 1e-6 { v.round() } else { v }
            })
            .collect();
        let mut split: HashMap<(u32, u32, i64), u32> = HashMap::new();
        let mut todo = std::mem::take(&mut self.triangles);
        while let Some(t) = todo.pop() {
            let v = t.map(|i| s[i as usize]);
            let lo = v[0].min(v[1]).min(v[2]);
            let hi = v[0].max(v[1]).max(v[2]);
            // Always the lowest line first, so an edge is cut in the same order from both sides.
            let line = lo.floor() + 1.0;
            if line >= hi {
                self.triangles.push(t);
                continue;
            }
            let mut mid = |a: u32, b: u32| {
                let (a, b) = (a.min(b), a.max(b));
                *split.entry((a, b, line as i64)).or_insert_with(|| {
                    let (pa, pb) = (self.positions[a as usize], self.positions[b as usize]);
                    let k = (line - s[a as usize]) / (s[b as usize] - s[a as usize]);
                    self.positions.push([0, 1, 2].map(|i| pa[i] + (pb[i] - pa[i]) * k));
                    s.push(line);
                    self.positions.len() as u32 - 1
                })
            };
            if let Some(k) = (0..3).find(|&k| v[k] == line) {
                // Through a corner.
                let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
                let m = mid(b, c);
                todo.push([a, b, m]);
                todo.push([a, m, c]);
            } else {
                // One corner alone on its side of the line.
                let below = v.map(|x| x < line);
                let k = (0..3).find(|&k| below[k] != below[(k + 1) % 3] && below[k] != below[(k + 2) % 3]).unwrap_or(0);
                let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
                let (ab, ac) = (mid(a, b), mid(a, c));
                todo.push([a, ab, ac]);
                // The diagonal must not depend on which side is looked at: it is inside this one.
                todo.push([ab, b, c]);
                todo.push([ab, c, ac]);
            }
        }
    }

    /// Joins the two ends of a band `width` long: its end faces go, their points become one.
    pub fn join_ends(&mut self, width: f64) {
        let on = |p: [f64; 3], x: f64| (p[0] - x).abs() < 1e-7;
        self.triangles.retain(|t| {
            let p = t.map(|i| self.positions[i as usize]);
            !p.iter().all(|&p| on(p, 0.0)) && !p.iter().all(|&p| on(p, width))
        });
        let key = |p: [f64; 3]| ((p[1] * 1e6).round() as i64, (p[2] * 1e6).round() as i64);
        let first: HashMap<_, u32> =
            (0..self.positions.len()).filter(|&i| on(self.positions[i], 0.0)).map(|i| (key(self.positions[i]), i as u32)).collect();
        for t in &mut self.triangles {
            for i in t {
                let p = self.positions[*i as usize];
                if on(p, width)
                    && let Some(&j) = first.get(&key(p))
                {
                    *i = j;
                }
            }
        }
    }

    pub fn map(&mut self, f: impl Fn([f64; 3]) -> [f64; 3]) {
        for p in &mut self.positions {
            *p = f(*p);
        }
    }

    /// Drops points no triangle uses.
    pub fn compact(&mut self) {
        let mut to = vec![u32::MAX; self.positions.len()];
        let mut kept = Vec::new();
        for i in self.triangles.iter_mut().flatten() {
            let slot = &mut to[*i as usize];
            if *slot == u32::MAX {
                *slot = kept.len() as u32;
                kept.push(self.positions[*i as usize]);
            }
            *i = *slot;
        }
        self.positions = kept;
    }

    pub fn corners(&self) -> impl Iterator<Item = [[f64; 3]; 3]> + '_ {
        self.triangles.iter().map(|t| t.map(|i| self.positions[i as usize]))
    }

    pub fn bbox(&self) -> ([f64; 3], [f64; 3]) {
        let mut b = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in &self.positions {
            for k in 0..3 {
                b.0[k] = b.0[k].min(p[k]);
                b.1[k] = b.1[k].max(p[k]);
            }
        }
        b
    }

    pub fn volume(&self) -> f64 {
        self.corners()
            .map(|[a, b, c]| {
                (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]))
                    / 6.0
            })
            .sum()
    }

    /// Watertight: every edge has exactly one neighbour running the other way.
    pub fn is_closed(&self) -> bool {
        let mut edges: HashMap<(u32, u32), u32> = HashMap::with_capacity(self.triangles.len() * 3);
        for t in &self.triangles {
            for k in 0..3 {
                *edges.entry((t[k], t[(k + 1) % 3])).or_default() += 1;
            }
        }
        !edges.is_empty() && edges.iter().all(|(&(a, b), &n)| n == 1 && edges.get(&(b, a)) == Some(&1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cutting_keeps_a_solid_closed_and_its_volume() {
        let square = |x0: f64, y0: f64, x1: f64, y1: f64| vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
        let mut hole = square(2.3, 1.1, 5.7, 3.9);
        hole.reverse();
        let mut m = TriMesh::prism(&[square(0.0, 0.0, 10.0, 5.0), hole]);
        let v = m.volume();
        m.cut(|p| p[0] / 0.7);
        m.cut(|p| p[1] / 1.3);
        m.cut(|p| p[0] / 0.7 + p[1] / 1.3);
        assert!(m.is_closed());
        assert!((m.volume() - v).abs() < 1e-9);
        assert!(m.triangles.len() > 200);
    }

    #[test]
    fn strips_make_the_same_solid_as_the_whole() {
        let n = 121;
        // Rings and a bar, some of them right on the cuts.
        let v = (0..n * n)
            .map(|i| {
                let (x, y) = ((i % n) as f32, (i / n) as f32);
                (0.5 + 3.0 * ((x * 0.21).sin() + (y * 0.17).cos())).clamp(0.0, 1.0)
            })
            .collect();
        let f = crate::raster::Field { w: n, h: n, dx: 0.5, dy: 0.5, v, wraps: false };
        let whole = TriMesh::prism(&crate::trace::outlines(&f));
        let at = [0, 17, 40, 41, 90, n - 1];
        let strips: Vec<_> = at.windows(2).map(|c| crate::trace::strip(&f, c[0], c[1])).collect();
        let m = TriMesh::strips(&strips, &at.map(|i| i as f64 * f.dx));
        assert!(whole.is_closed() && m.is_closed());
        assert!((m.volume() / whole.volume() - 1.0).abs() < 2e-3, "{} {}", m.volume(), whole.volume());
        // No triangle reaches over a cut.
        for t in m.corners() {
            let x = t.map(|p| p[0] / f.dx);
            let (lo, hi) = (x[0].min(x[1]).min(x[2]), x[0].max(x[1]).max(x[2]));
            assert!(at.windows(2).any(|c| lo >= c[0] as f64 && hi <= c[1] as f64), "{x:?}");
        }
    }

    #[test]
    fn a_band_with_joined_ends_is_a_tube() {
        let w = 30.0;
        let mut m = TriMesh::prism(&[vec![[0.0, 0.0], [w, 0.0], [w, 4.0], [0.0, 4.0]]]);
        m.cut(|p| p[0]);
        m.join_ends(w);
        m.map(|[u, v, t]| {
            let a = u / w * std::f64::consts::TAU;
            [(5.0 + t) * a.cos(), (5.0 + t) * a.sin(), v]
        });
        assert!(m.is_closed());
        let exact = std::f64::consts::PI * 11.0 * 4.0;
        assert!((m.volume() - exact).abs() < exact * 0.02);
    }
}
