//! The base in every shape: closed solids that go together and let the light out.

use manifold_rust::manifold::Manifold as Solid;
use manifold_rust::types::MeshGL64;
use shadowgrove_core::patterns::{Kind, make};
use shadowgrove_core::spec::*;
use shadowgrove_core::{Part, Pattern, Spec, base, build_shade, export};

fn solid(p: &Part) -> Solid {
    Solid::from_mesh_gl64(&MeshGL64 {
        num_prop: 3,
        vert_properties: p.mesh.positions.iter().flatten().copied().collect(),
        tri_verts: p.mesh.triangles.iter().flatten().map(|&i| u64::from(i)).collect(),
        ..Default::default()
    })
}

fn check(mode: Mode, sides: u32) {
    for power in [Power::Battery, Power::UsbC] {
        for (hole, head) in [(12.0, 14.0), (19.0, 22.0)] {
            let s = Spec { mode, sides, power, switch_hole: hole, switch_head: head, half: 1.0, cell: 0.4, led_height: 60.0, ..Default::default() };
            let (s, notes) = s.sanitized();
            assert!(!notes.is_empty(), "a shade too small for the base is widened");
            let what = format!("{mode:?} {sides} {power:?} {hole}");
            let mut parts = base::build(&s);
            let pic = make(&Pattern { kind: Kind::Mandala, seed: 1, detail: 0.2 });
            parts.extend(build_shade(&s, &pic).0);
            for p in &parts {
                assert!(p.mesh.is_closed(), "{what}: {} is not watertight", p.name);
                assert_eq!(solid(p).decompose().len(), 1, "{what}: {} is in several pieces", p.name);
                let size = p.printed().bbox().1;
                assert!(Part::fits(size, s.bed), "{what}: {} is {size:?}", p.name);
            }
            // Nothing sits where something else is.
            let solids: Vec<Solid> = parts.iter().map(solid).collect();
            for i in 0..parts.len() {
                for j in i + 1..parts.len() {
                    let v = solids[i].intersection(&solids[j]).volume();
                    assert!(v < 0.5, "{what}: {} and {} share {v:.2} mm3", parts[i].name, parts[j].name);
                }
            }
        }
    }
}

macro_rules! shapes {
    ($($name:ident $mode:ident $sides:literal),*) => { $(#[test] fn $name() { check(Mode::$mode, $sides) })* };
}
shapes!(wall_round Wall 0, wall_3 Wall 3, wall_4 Wall 4, wall_5 Wall 5, wall_6 Wall 6, wall_7 Wall 7, wall_8 Wall 8,
        ceiling_round Ceiling 0, ceiling_4 Ceiling 4, ceiling_6 Ceiling 6);

#[test]
fn test_print_is_one_solid() {
    for hole in [12.0, 16.0, 19.0, 22.0] {
        let p = base::test_print(&Spec { switch_hole: hole, ..Default::default() });
        assert!(p.mesh.is_closed());
        assert_eq!(solid(&p).decompose().len(), 1);
    }
}

#[test]
fn bundle_holds_every_part() {
    let s = Spec { cell: 0.4, ..Default::default() }.sanitized().0;
    let mut parts = base::build(&s);
    parts.extend(build_shade(&s, &make(&Pattern { kind: Kind::Cells, seed: 1, detail: 0.2 })).0);
    let bytes = export::bundle(&s, &parts.iter().collect::<Vec<_>>()).unwrap();
    let zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let names: Vec<String> = zip.file_names().map(|n| n.unwrap().into_owned()).collect();
    assert_eq!(names.len(), parts.len() + 3, "{names:?}");
    assert!(["shade.3mf", "stl/side-3.stl", "ASSEMBLY.md"].iter().all(|f| names.iter().any(|n| n == f)));
}

#[test]
fn nonsense_is_brought_into_range() {
    let wild = Spec { half: f64::NAN, led_height: -5.0, thickness: 1e9, sides: 99, cell: 0.0, corner: f64::INFINITY, ..Default::default() };
    let (s, _) = wild.sanitized();
    assert!(s.half.is_finite() && s.led_height > s.strip() && s.thickness <= 5.0 && s.sides == 8 && s.cell > 0.0 && s.corner.is_finite());
}
