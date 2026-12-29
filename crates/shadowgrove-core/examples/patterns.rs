//! Writes every pattern as a PGM into the folder given, and times a build.
use shadowgrove_core::patterns::{Kind, make};
use shadowgrove_core::{Pattern, Spec, build_shade};

fn main() {
    let dir = std::env::args().nth(1).expect("folder");
    for kind in [Kind::Tree, Kind::Mandala, Kind::Stars, Kind::Cells, Kind::Leaves, Kind::Skyline, Kind::Forest, Kind::Mountains] {
        for seed in 1..=2 {
            let t = std::time::Instant::now();
            let p = make(&Pattern { kind, seed, detail: 0.5 });
            let mut b = format!("P5 {} {} 255\n", p.w, p.h).into_bytes();
            b.extend(p.to_bytes().iter().map(|v| 255 - v));
            std::fs::write(format!("{dir}/{kind:?}{seed}.pgm"), b).unwrap();
            let made = t.elapsed();
            let t = std::time::Instant::now();
            let s = Spec::default().sanitized().0;
            let (parts, r) = build_shade(&s, &p);
            let tris: usize = parts.iter().map(|p| p.mesh.triangles.len()).sum();
            println!("{kind:?}{seed}: drawn {made:?}, shade {:?}, {tris} triangles, {} bridges, {} crumbs", t.elapsed(), r.bridges.len(), r.crumbs);
        }
    }
}
