//! The base in every shape: closed solids that go together and let the light out.

use manifold_rust::linalg::Vec3;
use manifold_rust::manifold::Manifold as Solid;
use manifold_rust::types::MeshGL64;
use shadowgrove_core::patterns::{Kind, make};
use shadowgrove_core::spec::*;
use shadowgrove_core::{Part, Pattern, Picture, Spec, base, build_shade, export};

fn solid(p: &Part) -> Solid {
    Solid::from_mesh_gl64(&MeshGL64 {
        num_prop: 3,
        vert_properties: p.mesh.positions.iter().flatten().copied().collect(),
        tri_verts: p.mesh.triangles.iter().flatten().map(|&i| u64::from(i)).collect(),
        ..Default::default()
    })
}

fn check(mode: Mode, sides: u32) {
    let pointed = mode == Mode::Corner;
    for power in [Power::Battery, Power::UsbC] {
        for (width, height, rim) in [(19.0, 13.0, 1.2), (4.0, 3.0, 0.3), (30.0, 22.0, 4.0), (6.0, 22.0, 1.0)] {
            let s = Spec { mode, sides, pointed, power, switch_kind: SwitchKind::Slot, slot_width: width, slot_height: height, slot_rim: rim, half: 1.0, cell: 0.4, led_height: 60.0, ..Default::default() };
            whole(s, &format!("{mode:?} {sides} {power:?} {width} x {height}"));
        }
        for (hole, head) in [(12.0, 14.0), (19.0, 22.0), (4.0, 4.5), (8.3, 10.5), (22.0, 34.0)] {
            let s = Spec { mode, sides, pointed, power, clear_tube: hole > 12.0, switch_hole: hole, switch_head: head, half: 1.0, cell: 0.4, led_height: 60.0, ..Default::default() };
            whole(s, &format!("{mode:?} {sides} {power:?} {hole}"));
        }
    }
}

/// Every part is one closed solid that fits the printer and stays clear of the others.
fn whole(s: Spec, what: &str) {
    let (s, notes) = s.sanitized();
    assert!(!notes.is_empty(), "a shade too small for the base is widened");
    let pic = make(&Pattern { kind: Kind::Mandala, seed: 1, detail: 0.2 });
    let mut parts = base::build(&s, &pic);
    parts.extend(build_shade(&s, &pic).0);
    for p in &parts {
        assert!(p.mesh.is_closed(), "{what}: {} is not watertight", p.name);
        let pieces: Vec<_> = solid(p).decompose().iter().map(|s| (s.volume(), s.bounding_box())).collect();
        assert_eq!(pieces.len(), 1, "{what}: {} is in several pieces: {pieces:?}", p.name);
        let size = p.size();
        assert!(Part::fits(size, s.bed), "{what}: {} is {size:?}", p.name);
    }
    apart(&parts, what);
    let deep = base::kit(&s).deep;
    assert!(deep >= 24.0, "{what}: {deep:.1} mm behind the switch");
}

/// Nothing sits where something else is.
fn apart(parts: &[Part], what: &str) {
    let solids: Vec<Solid> = parts.iter().map(solid).collect();
    for i in 0..parts.len() {
        for j in i + 1..parts.len() {
            let v = solids[i].intersection(&solids[j]).volume();
            assert!(v < 0.5, "{what}: {} and {} share {v:.2} mm3", parts[i].name, parts[j].name);
        }
    }
}

fn pictured(sides: u32, magnets: bool, cover_picture: CoverPicture, pic: &Picture) -> (Spec, Vec<Part>) {
    let s = Spec { sides, magnets, cover_picture, cell: 0.2, ..Default::default() }.sanitized().0;
    let parts = base::build(&s, pic);
    (s, parts)
}

/// Dark where x + y > 0, as the wall is seen.
fn half_dark() -> Picture {
    let n = 200;
    let ink: Vec<u8> = (0..n * n).map(|i| if i % n > i / n { 255 } else { 0 }).collect();
    Picture::from_bytes(n, n, &ink).unwrap()
}

#[test]
fn a_frame_with_tabs_fits_every_shape() {
    for (mode, tab_height, tab_width, tab_thickness) in
        [(Mode::Wall, 5.0, 24.0, 1.6), (Mode::Ceiling, 5.0, 24.0, 1.6), (Mode::Wall, 20.0, 999.0, 3.4), (Mode::Wall, 2.0, 4.0, 0.8)]
    {
        for sides in [0, 3, 4, 5, 6, 8] {
            let s = Spec { mode, pointed: mode == Mode::Corner, sides, magnets: true, frame_tabs: true, tab_height, tab_width, tab_thickness, cell: 0.4, led_height: 60.0, ..Default::default() }.sanitized().0;
            let mut parts = base::build(&s, &half_dark());
            parts.extend(build_shade(&s, &half_dark()).0);
            let frame = parts.iter().find(|p| p.file == "magnet-frame").unwrap();
            assert!(frame.mesh.is_closed() && solid(frame).decompose().len() == 1, "{mode:?} {sides}");
            assert!((frame.size()[2] - s.frame_height() - tab_height).abs() < 1e-6);
            apart(&parts, &format!("{mode:?} {sides}"));
        }
    }
}

#[test]
fn a_chamfer_stiffens_the_tabs() {
    // With 1.6 mm tabs there are 1.6 mm of the frame's width left for it.
    let s = Spec { magnets: true, frame_tabs: true, tab_width: 40.0, ..Default::default() }.sanitized().0;
    let parts = base::build(&s, &half_dark());
    let mut all = parts;
    all.extend(build_shade(&s, &half_dark()).0);
    let frame = solid(all.iter().find(|p| p.file == "magnet-frame").unwrap());
    let top = s.base_height() + s.frame_height();
    let probe = |z: f64| {
        let at = Solid::cube(Vec3::new(4.0, 4.0, 0.02), false).translate(Vec3::new(-2.0, s.half - 4.0, z));
        frame.intersection(&at).volume() / 0.08
    };
    let (low, high) = (probe(top + 0.1), probe(top + 3.0));
    assert!((high - 1.6).abs() < 0.05 && (low - 3.1).abs() < 0.1, "{low} mm thick at its foot, {high} above");
}

#[test]
fn a_corner_frame_takes_every_tab() {
    for (tab_height, tab_width, tab_thickness) in [(5.0, 24.0, 1.6), (20.0, 999.0, 3.4), (2.0, 4.0, 0.8)] {
        let s = Spec { mode: Mode::Corner, pointed: true, magnets: true, frame_tabs: true, tab_height, tab_width, tab_thickness, cell: 0.4, led_height: 180.0, ..Default::default() }.sanitized().0;
        let mut parts = base::build(&s, &half_dark());
        parts.extend(build_shade(&s, &half_dark()).0);
        let halves: Vec<_> = parts.iter().filter(|p| p.file.starts_with("magnet-frame")).collect();
        assert_eq!(halves.len(), 2);
        for h in halves {
            assert!(h.mesh.is_closed() && solid(h).decompose().len() == 1, "{tab_height} x {tab_width}: {}", h.name);
        }
        apart(&parts, &format!("corner, tabs {tab_height} x {tab_width}"));
    }
}

#[test]
fn a_clear_tube_holds_the_light() {
    for (outer, inner, length, led_height, sides, led_kind) in [
        (20.0, 16.0, 40.0, 100.0, 4, LedKind::Hat), (12.0, 10.0, 5.0, 60.0, 0, LedKind::Hat), (30.0, 26.0, 500.0, 140.0, 6, LedKind::Hat),
        (30.0, 40.0, 60.0, 60.0, 3, LedKind::Hat), (30.0, 16.0, 40.0, 100.0, 4, LedKind::Hat), (8.0, 2.0, 40.0, 220.0, 0, LedKind::Hat),
        (30.0, 26.0, 40.0, 100.0, 4, LedKind::Star), (24.0, 23.0, 40.0, 100.0, 0, LedKind::Star),
    ]
    {
        let what = format!("{outer} {inner} {length} {led_height} {sides} {led_kind:?}");
        let asked = Spec { led_kind, clear_tube: true, tube_outer: outer, tube_inner: inner, tube_length: length, led_height, sides, magnets: sides != 3, cell: 0.4, ..Default::default() };
        let (s, notes) = asked.sanitized();
        assert_eq!(s.tube_length != length, notes.iter().any(|n| n.contains("clear tube")), "{what}: {notes:?}");
        let mut parts = base::build(&s, &half_dark());
        parts.extend(build_shade(&s, &half_dark()).0);
        for file in ["tube-foot", "led-plug", "cap"] {
            let p = parts.iter().find(|p| p.file == file).unwrap();
            assert!(p.mesh.is_closed() && solid(p).decompose().len() == 1, "{what}: {file}");
        }
        apart(&parts, &what);
        let [ro, ri, z0, z1] = base::kit(&s).tube.unwrap();
        assert!((z1 - z0 - s.tube_length).abs() < 1e-9);
        let glass = Solid::cylinder(z1 - z0, ro, ro, 96).translate(manifold_rust::linalg::Vec3::new(0.0, 0.0, z0))
            - Solid::cylinder(z1 - z0 + 2.0, ri, ri, 96).translate(manifold_rust::linalg::Vec3::new(0.0, 0.0, z0 - 1.0));
        for p in &parts {
            assert!(solid(p).intersection(&glass).volume() < 0.5, "{what}: the tube runs into {}", p.name);
        }
        // The plug's rim rests on the tube's edge, and the cap goes over both.
        let plug = parts.iter().find(|p| p.file == "led-plug").unwrap();
        let resting = solid(plug).intersection(&glass.translate(Vec3::new(0.0, 0.0, 0.5))).volume() / 0.5;
        let edge = std::f64::consts::PI * (ro * ro - ri * ri);
        assert!(resting > edge * 0.7, "{what}: only {resting:.0} of {edge:.0} mm2 rest on the tube");
        assert!((plug.mesh.bbox().1[2] - z1 - (ro - ri).max(1.0)).abs() < 1e-6);
        // Nothing printed stands between the light and the picture's part of the shade.
        for p in parts.iter().filter(|p| ["stem", "tube-foot", "led-plug", "cap"].contains(&p.file.as_str())) {
            for q in &p.mesh.positions {
                let (r, down) = (q[0].hypot(q[1]), s.led_height - q[2]);
                assert!(down <= 0.0 || r * (s.led_height - s.strip()) <= s.half * down + 1e-6, "{what}: {} at {q:?}", p.name);
            }
        }
        assert!(export::needs(&s).iter().any(|n| n.id == "tube"));
        assert!(export::steps(&s, false).iter().any(|n| n.id == "tube"));
    }
    let up = Spec { clear_tube: true, mode: Mode::Ceiling, ..Default::default() }.sanitized().0;
    assert!(base::kit(&up).tube.is_none() && export::needs(&up).iter().all(|n| n.id != "tube"));
}

#[test]
fn wires_slide_out_of_the_stem() {
    for mode in [Mode::Wall, Mode::Corner, Mode::Ceiling] {
        for led_height in [1.0, 200.0] {
            let s = Spec { mode, pointed: mode == Mode::Corner, led_height, ..Default::default() }.sanitized().0;
            let parts = base::build(&s, &Picture::from_bytes(1, 1, &[0]).unwrap());
            let stem = solid(parts.iter().find(|p| p.file == "stem").unwrap());
            let (foot, end) = (base::kit(&s).foot, base::kit(&s).stem);
            // How high the floor is at `y`, seen from the top of the bore.
            let floor = |y: f64| {
                let post = Solid::cube(Vec3::new(0.2, 0.02, end - foot), true).translate(Vec3::new(0.0, y, (foot + end) / 2.0));
                stem.intersection(&post).volume() / 0.004
            };
            // From the back of the bore it only goes down, and by enough to slide, as far as the edge.
            let way: Vec<f64> = (0..16).map(|k| floor(3.1 - 0.4 * f64::from(k))).collect();
            assert!(way.windows(2).all(|w| w[0] - w[1] > 0.4 * 0.6), "{mode:?} {led_height}: {way:.1?}");
            // Two wires, side by side and bent, go through: a ball of 3 mm gets from the bore into the open.
            let ball = |y: f64, z: f64| stem.intersection(&Solid::sphere(1.5, 32).translate(Vec3::new(0.0, y, foot + z))).volume();
            let centre = 3.2 - (8.2f64.powi(2) + 16.0f64.powi(2)) / 16.4;
            for k in 0..=12 {
                // Along the ramp, 1.6 mm off it.
                let a = f64::from(k) * 4.4f64.to_radians();
                let r = 3.2 - centre - 1.6;
                assert!(ball(centre + r * a.cos(), 25.5 - r * a.sin()) < 1e-3, "{mode:?}: stuck at step {k}");
            }
        }
    }
}

#[test]
fn a_star_has_room_for_three_cells_in_every_lamp() {
    // Bought holders: three AAA or AA cells side by side.
    for (cells, size) in [(Cells::Aaa, [52.5, 37.5, 13.2]), (Cells::Aa, [58.0, 48.3, 16.2])] {
        for (mode, sides) in [(Mode::Wall, 4), (Mode::Wall, 0), (Mode::Wall, 3), (Mode::Wall, 5), (Mode::Wall, 8), (Mode::Corner, 4), (Mode::Ceiling, 6)] {
            let what = format!("{cells:?} {mode:?} {sides}");
            let s = Spec { led_kind: LedKind::Star, mode, pointed: mode == Mode::Corner, sides, cells, half: 1.0, cell: 0.4, led_height: 60.0, ..Default::default() };
            whole(s.clone(), &what);
            let s = s.sanitized().0;
            println!("{what}: {:.0} mm wide", 2.0 * s.half);
            let bay = base::kit(&s).bay.unwrap();
            let mut room = [0, 1, 2].map(|k| bay[1][k] - bay[0][k]);
            if mode == Mode::Corner {
                room.swap(0, 1);
            }
            assert!((0..3).all(|k| room[k] > size[k] && room[k] < size[k] + 3.0), "{what}: {room:?}");
            let needs = export::needs(&s);
            assert_eq!(needs.iter().find(|n| n.id == "cells").unwrap().count, 3);
            assert!(needs.iter().any(|n| n.name == "Resistor, 33 Ohm"));
        }
    }
}

#[test]
fn a_star_led_fits_every_lamp() {
    let star = |bottom: f64, r: f64, high: f64| Solid::cylinder(high, r, r, 96).translate(Vec3::new(0.0, 0.0, bottom));
    for (mode, sides, power, clear_tube, led_height) in [
        (Mode::Wall, 4, Power::Battery, false, 60.0),
        (Mode::Wall, 0, Power::UsbC, false, 100.0),
        (Mode::Wall, 3, Power::UsbC, true, 100.0),
        (Mode::Wall, 6, Power::Battery, true, 60.0),
        (Mode::Corner, 4, Power::Battery, false, 180.0),
        (Mode::Corner, 4, Power::UsbC, true, 180.0),
        (Mode::Ceiling, 0, Power::Battery, false, 1.0),
        (Mode::Ceiling, 4, Power::UsbC, false, 50.0),
    ] {
        let what = format!("{mode:?} {sides} {power:?} tube {clear_tube}");
        let s = Spec { led_kind: LedKind::Star, mode, pointed: mode == Mode::Corner, sides, power, clear_tube, led_height, blackout: true, cell: 0.4, ..Default::default() }.sanitized().0;
        let mut parts = base::build(&s, &half_dark());
        parts.extend(build_shade(&s, &half_dark()).0);
        for p in &parts {
            assert!(p.mesh.is_closed() && solid(p).decompose().len() == 1 && Part::fits(p.size(), s.bed), "{what}: {}", p.name);
        }
        apart(&parts, &what);
        // The board, 1.6 mm thick, and in front of it the dome with room for the solder joints.
        let up = mode == Mode::Ceiling;
        let h = s.led_height;
        let (board, front) = if up { (star(h - 4.6, 10.0, 1.6), star(h - 3.0, 8.5, 5.4)) } else { (star(h + 3.0, 10.0, 1.6), star(h - 2.4, 8.5, 5.4)) };
        for p in &parts {
            assert!(solid(p).intersection(&board).volume() < 0.01 && solid(p).intersection(&front).volume() < 0.01, "{what}: the star runs into {}", p.name);
        }
        // It cannot fall through, and nothing printed stands in the picture's light.
        let (holder, way) = if up { ("led-seat", -1.0) } else { (if clear_tube { "led-plug" } else { "led-plate" }, -1.0) };
        let holder = solid(parts.iter().find(|p| p.file == holder).unwrap());
        assert!(holder.intersection(&board.translate(Vec3::new(0.0, 0.0, way * 0.5))).volume() > 15.0, "{what}: nothing under the star");
        for p in parts.iter().filter(|p| ["stem", "tube-foot", "led-plug", "led-plate", "led-seat", "cap"].contains(&p.file.as_str())) {
            for q in &p.mesh.positions {
                let (r, down) = (q[0].hypot(q[1]), h - q[2]);
                assert!(if up { down > 1.0 } else { down <= 0.0 || r * (h - s.strip()) <= s.half * down + 1e-6 }, "{what}: {} at {q:?}", p.name);
            }
        }
        let has = |t: &str| export::assembly(&s, &[]).contains(t);
        assert!(has("Star LED") && has("33 Ohm") == (power == Power::Battery) && has("47 Ohm") == (power == Power::UsbC), "{what}");
        assert!(!has("long leg") && !has("100 to 150"), "{what}");
    }
}

/// Built with the socket looking along +x, its front at 0, turned to where the lamp has it.
fn usb_at(s: &Spec, lo: [f64; 3], hi: [f64; 3]) -> Solid {
    let [front, bottom] = base::kit(s).usb.unwrap();
    let size = Vec3::new(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]);
    Solid::cube(size, false).translate(Vec3::new(lo[0] + front, lo[1], lo[2] + bottom)).rotate(0.0, 0.0, -90.0)
}

fn usb_fits(mode: Mode, sides: u32) {
    use UsbMount::{Board, Plate};
    for (usb_mount, usb_width, usb_length, usb_height, usb_thickness) in [
        (Board, 21.5, 12.5, 0.0, 0.0), (Board, 20.0, 14.0, 0.0, 0.0), (Board, 12.0, 8.0, 0.0, 0.0), (Board, 30.0, 25.0, 0.0, 0.0),
        (Plate, 20.0, 0.0, 6.8, 1.5), (Plate, 16.0, 0.0, 4.0, 0.8), (Plate, 30.0, 0.0, 14.0, 3.0),
    ] {
        let what = format!("{mode:?} {sides} {usb_mount:?} {usb_width}");
        let s = Spec { mode, pointed: mode == Mode::Corner, sides, power: Power::UsbC, usb_mount, usb_width, usb_length, usb_height, usb_thickness, half: 1.0, cell: 0.6, led_height: 60.0, ..Default::default() }.sanitized().0;
        let mut parts = base::build(&s, &half_dark());
        let trays = parts.iter().take_while(|p| p.name.starts_with("Base")).count();
        parts.extend(build_shade(&s, &half_dark()).0);
        for p in &parts {
            assert!(p.mesh.is_closed() && solid(p).decompose().len() == 1, "{what}: {}", p.name);
        }
        apart(&parts, &what);
        let solids: Vec<Solid> = parts.iter().map(solid).collect();
        let free = |bought: &Solid, by: Vec3, n: usize, why: &str| {
            for (p, q) in parts.iter().zip(&solids).take(n) {
                let v = bought.translate(by).intersection(q).volume();
                assert!(v < 0.01, "{what}: {why} runs {v:.2} mm3 into {}", p.name);
            }
        };
        let (half, all) = (s.usb_width / 2.0, parts.len());
        let (bought, held, plug) = if usb_mount == Board {
            let l = s.usb_length;
            let board = usb_at(&s, [-l, -half, 0.01], [-0.01, half, 1.6]);
            let socket = usb_at(&s, [-7.0, -4.5, 1.6], [1.0, 4.5, 4.8]);
            // Solder joints under the board: the socket's legs, and a row of pins at its back.
            let legs = usb_at(&s, [-6.5, -5.0, -1.2], [-0.5, 5.0, 0.1]);
            let pins = usb_at(&s, [-l, -half, -1.2], [2.6 - l, half, 0.1]);
            (board + socket + legs + pins, usb_at(&s, [-l, -half, -0.5], [0.0, half, 0.0]), 1.0)
        } else {
            let (h, t) = (s.usb_height, s.usb_thickness);
            let plate = usb_at(&s, [-t, -half, 0.01], [-0.01, half, h]);
            let mid = h / 2.0;
            let socket = usb_at(&s, [-8.0, -4.5, mid - 1.7], [0.6, 4.5, mid + 1.7]);
            let solder = usb_at(&s, [-4.0, -4.6, mid - 1.9], [-t, 4.6, mid + 1.9]);
            let tab = usb_at(&s, [-13.0, -4.5, mid - 0.8], [-7.0, 4.5, mid + 0.8]);
            // The plug pushes it inwards: the slot's walls have to be behind it.
            (plate + socket + solder + tab, usb_at(&s, [-t - 0.7, -half, 0.0], [-0.5, half, h]), 0.3)
        };
        free(&bought, Vec3::new(0.0, 0.0, 0.0), all, "the socket");
        let mid = s.usb_z() - s.usb_bench();
        // The largest body a plug may have, 12.35 x 6.5 mm, its corners rounded.
        for (y, z) in [(6.2, 2.25), (5.2, 3.25)] {
            free(&usb_at(&s, [plug, -y, mid - z], [plug + 20.0, y, mid + z]), Vec3::new(0.0, 0.0, 0.0), all, "the plug");
        }
        let rests: f64 = solids[..trays].iter().map(|q| q.intersection(&held).volume()).sum();
        assert!(rests > 3.0, "{what}: only {rests:.1} mm3 hold it");
        // As the guide shows it: a board comes down behind its place, a plate right into it.
        let back = if usb_mount == Board { 2.5 } else { 0.0 };
        for (back, up) in [(back / 2.0, 0.0), (back, 0.0), (back, 1.0), (back, 3.0), (back, 6.0), (back, 12.0), (back, 25.0), (back, 50.0)] {
            free(&bought, Vec3::new(0.0, back, up), trays, "on its way in the socket");
        }
        let has = |t: &str| export::assembly(&s, &[]).contains(t);
        assert!(has("5.1 kOhm") && has(if usb_mount == Board { "between the two rails" } else { "into its slot" }), "{what}");
    }
}

macro_rules! sockets {
    ($($name:ident $mode:ident $sides:literal),*) => { $(#[test] fn $name() { usb_fits(Mode::$mode, $sides) })* };
}
sockets!(usb_wall_round Wall 0, usb_wall_3 Wall 3, usb_wall_4 Wall 4, usb_wall_5 Wall 5, usb_wall_8 Wall 8, usb_corner Corner 4, usb_ceiling_round Ceiling 0, usb_ceiling_4 Ceiling 4);

#[test]
fn the_cover_shows_what_the_lamp_hides() {
    let plain = solid(&base::build(&Spec { magnets: true, ..Default::default() }.sanitized().0, &half_dark())[1]);
    for (sides, magnets) in [(4, true), (0, true), (6, false), (3, true)] {
        for how in [CoverPicture::Inlay, CoverPicture::Glued] {
            let what = format!("{sides} {magnets} {how:?}");
            let (s, mut parts) = pictured(sides, magnets, how, &half_dark());
            assert_eq!((parts[1].file.as_str(), parts[2].file.as_str()), ("cover", "cover-picture"), "{what}");
            for p in &parts {
                assert!(p.mesh.is_closed() && Part::fits(p.size(), s.bed), "{what}: {}", p.name);
            }
            assert_eq!(solid(&parts[1]).decompose().len(), 1, "{what}: the cover fell apart");
            let (lo, hi) = parts[2].mesh.bbox();
            assert!(parts[2].mesh.positions.iter().all(|p| p[0] + p[1] > -0.5), "{what}: dark on the wrong side");
            assert!(hi[0] > s.half * 0.6 && hi[1] > s.half * 0.6, "{what}: {hi:?}");
            let top = s.base_height();
            let out = if how == CoverPicture::Glued { base::SUNK } else { 0.0 };
            assert!((lo[2] - top + base::SUNK).abs() < 1e-6 && (hi[2] - top - out).abs() < 1e-6, "{what}: {lo:?} {hi:?}");
            if how == CoverPicture::Inlay {
                // Together they lie flat on the bed, in the place they have in the lamp.
                let (a, b) = (parts[1].printed(), parts[2].printed());
                assert!(b.bbox().0[2].abs() < 1e-6 && a.bbox().0 == [0.0; 3]);
                let shift = |p: &Part, m: &shadowgrove_core::TriMesh| [m.positions[0][0] - p.mesh.positions[0][0], m.positions[0][1] + p.mesh.positions[0][1]];
                let (u, v) = (shift(&parts[1], &a), shift(&parts[2], &b));
                assert!((u[0] - v[0]).abs() < 1e-9 && (u[1] - v[1]).abs() < 1e-9, "{what}: {u:?} {v:?}");
                if (sides, magnets) == (4, true) {
                    let whole = solid(&parts[1]).volume() + solid(&parts[2]).volume();
                    assert!((whole - plain.volume()).abs() < 0.01, "{whole} {}", plain.volume());
                }
            }
            parts.extend(build_shade(&s, &half_dark()).0);
            apart(&parts, &what);
        }
    }
}

#[test]
fn a_picture_can_go_right_through_the_cover_and_over_the_cap() {
    for (mode, sides, led_kind, clear_tube) in [(Mode::Wall, 4, LedKind::Hat, false), (Mode::Wall, 0, LedKind::Star, true), (Mode::Wall, 6, LedKind::Hat, true), (Mode::Corner, 4, LedKind::Star, false)] {
        let what = format!("{mode:?} {sides} {led_kind:?} {clear_tube}");
        let plain = Spec { mode, pointed: mode == Mode::Corner, sides, led_kind, clear_tube, led_height: 120.0, cell: 0.4, ..Default::default() }.sanitized().0;
        let s = Spec { cover_picture: CoverPicture::Inlay, cover_depth: 9.0, cap_picture: true, ..plain.clone() }.sanitized().0;
        let parts = base::build(&s, &half_dark());
        let volume = |parts: &[Part], of: &str| parts.iter().filter(|p| p.file.starts_with(of)).map(|p| p.mesh.volume()).sum::<f64>();
        let before = base::build(&plain, &half_dark());
        for of in ["cover", "cap"] {
            assert!((volume(&parts, of) - volume(&before, of)).abs() < 0.5, "{what}: {of} {} {}", volume(&parts, of), volume(&before, of));
        }
        assert!(parts.iter().all(|p| p.mesh.is_closed()), "{what}");
        // As thick as the cover, whatever its slant.
        let shown = parts.iter().find(|p| p.file.starts_with("cover-picture")).unwrap();
        assert!((shown.size()[2] - COVER).abs() < 0.2, "{what}: {:?}", shown.size());
        let [cap, piece] = [&parts[parts.len() - 2], &parts[parts.len() - 1]];
        assert_eq!((cap.file.as_str(), piece.file.as_str()), ("cap", "cap-picture"), "{what}");
        assert!(piece.mesh.positions.iter().all(|p| p[0] + p[1] > -0.5), "{what}: dark on the wrong side");
        assert!((piece.mesh.bbox().1[2] - cap.mesh.bbox().1[2]).abs() < 1e-6 && piece.printed().bbox().0[2].abs() < 1e-6, "{what}");
        assert!(export::steps(&s, true).iter().any(|p| p.text.contains("goes on with the one on the cover")));
    }
}

#[test]
fn sides_carry_their_number_where_the_base_hides_it() {
    for (mode, sides, switch_head) in [(Mode::Wall, 4, 14.0), (Mode::Wall, 8, 34.0), (Mode::Wall, 3, 14.0), (Mode::Corner, 4, 14.0)] {
        let plain = Spec { mode, pointed: mode == Mode::Corner, sides, switch_hole: switch_head - 2.0, switch_head, cell: 0.4, ..Default::default() }.sanitized().0;
        let s = Spec { side_numbers: true, ..plain.clone() };
        let (a, b) = (build_shade(&plain, &half_dark()).0, build_shade(&s, &half_dark()).0);
        let mut signed = 0;
        for (a, b) in a.iter().zip(&b).filter(|(a, _)| a.file.starts_with("side-")) {
            assert!(b.mesh.is_closed(), "{mode:?} {sides}: {}", b.name);
            let cut = solid(a).volume() - solid(b).volume();
            assert!((cut - a.mesh.volume() + b.mesh.volume()).abs() < 1e-3);
            signed += usize::from((8.0..40.0).contains(&cut));
            // Only on the inside, and not above the base.
            assert_eq!(a.mesh.bbox(), b.mesh.bbox());
        }
        // A very large switch may leave no room on its own side.
        assert!(signed >= s.sides as usize - usize::from(switch_head > 30.0), "{mode:?} {sides}: {signed}");
    }
    let whole = Spec { side_numbers: true, one_piece: true, cell: 0.4, ..Default::default() };
    assert!(build_shade(&whole.sanitized().0, &half_dark()).0[0].mesh.is_closed());
}

#[test]
fn a_cover_with_nothing_to_show_stays_plain() {
    let blank = Picture::from_bytes(2, 2, &[0; 4]).unwrap();
    for how in [CoverPicture::Inlay, CoverPicture::Glued] {
        assert_eq!(pictured(4, true, how, &blank).1.len(), base::build(&Spec::default(), &blank).len());
    }
    let ring = Spec { placement: Placement { layout: Layout::Ring, ..Default::default() }, cover_picture: CoverPicture::Inlay, ..Default::default() };
    assert!(base::build(&ring, &half_dark()).iter().all(|p| p.file != "cover-picture"));
}

#[test]
fn both_colours_of_a_cover_are_one_object() {
    let (s, parts) = pictured(4, true, CoverPicture::Inlay, &half_dark());
    let bytes = export::threemf(&parts.iter().collect::<Vec<_>>()).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut x = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("3D/3dmodel.model").unwrap(), &mut x).unwrap();
    assert!(x.contains("name=\"Cover\"><components><component objectid=\"2\"/><component objectid=\"3\"/></components>"));
    assert_eq!(x.matches("<item ").count(), parts.len() - 1);
    assert!(export::assembly(&s, &parts.iter().collect::<Vec<_>>()).contains("two colours"));
}

/// The light on the stem is wider than the hole for it, so each half of a corner's cover comes in
/// along its wall, a little above the base, and then goes down. The guide shows the same way.
#[test]
fn the_halves_of_a_corner_cover_go_round_the_stem() {
    for (power, clear_tube, led_height, led_kind, magnets, magnet_h) in [
        (Power::Battery, false, 60.0, LedKind::Hat), (Power::UsbC, false, 180.0, LedKind::Hat), (Power::Battery, true, 60.0, LedKind::Hat), (Power::UsbC, true, 180.0, LedKind::Hat),
        (Power::Battery, false, 60.0, LedKind::Star), (Power::UsbC, true, 60.0, LedKind::Star), (Power::Battery, true, 60.0, LedKind::Star),
    ].into_iter().flat_map(|w| [(w, false, 2.0), (w, true, 2.0), (w, true, 1.0)]).map(|((a, b, c, d), m, h)| (a, b, c, d, m, h)) {
        let s = Spec { led_kind, magnets, magnet_h, mode: Mode::Corner, pointed: true, power, clear_tube, led_height, tube_length: 300.0, cell: 0.4, ..Default::default() }.sanitized().0;
        let parts = base::build(&s, &Picture::default());
        let (halves, rest): (Vec<_>, Vec<_>) = parts.iter().partition(|p| p.name.starts_with("Cover"));
        assert_eq!(halves.len(), 2);
        let rest: Vec<(&str, Solid)> = rest.iter().map(|p| (p.name.as_str(), solid(p))).collect();
        for h in halves {
            let way = if h.name.ends_with("left") { -1.0 } else { 1.0 };
            let half = solid(h);
            for (d, up) in [(45.0, 4.0), (30.0, 4.0), (20.0, 4.0), (14.0, 4.0), (9.0, 4.0), (5.0, 4.0), (2.0, 4.0), (0.0, 4.0), (0.0, 2.0), (0.0, 0.0)] {
                let at = half.translate(Vec3::new(way * d, 0.0, d + up));
                for (name, r) in &rest {
                    let v = at.intersection(r).volume();
                    assert!(v < 0.5, "{power:?} tube {clear_tube}: {} cuts {v:.1} mm3 into {name}, {d} mm out and {up} up", h.name);
                }
            }
        }
    }
}

macro_rules! shapes {
    ($($name:ident $mode:ident $sides:literal),*) => { $(#[test] fn $name() { check(Mode::$mode, $sides) })* };
}
shapes!(wall_round Wall 0, wall_3 Wall 3, wall_4 Wall 4, wall_5 Wall 5, wall_6 Wall 6, wall_7 Wall 7, wall_8 Wall 8,
        corner Corner 4, ceiling_round Ceiling 0, ceiling_4 Ceiling 4, ceiling_6 Ceiling 6);

#[test]
fn test_print_is_one_solid() {
    let holes = [4.0, 12.0, 16.0, 19.0, 22.0].map(|hole| Spec { switch_hole: hole, ..Default::default() });
    let slots = [(4.0, 3.0), (19.0, 13.0), (30.0, 22.0)].map(|(w, h)| Spec { switch_kind: SwitchKind::Slot, slot_width: w, slot_height: h, ..Default::default() });
    for s in holes.into_iter().chain(slots).chain([Spec { led_kind: LedKind::Star, ..Default::default() }]) {
        let p = base::test_print(&s);
        assert!(p.mesh.is_closed());
        assert_eq!(solid(&p).decompose().len(), 1);
    }
}

#[test]
fn bundle_holds_every_part() {
    let s = Spec { cell: 0.4, ..Default::default() }.sanitized().0;
    let pic = make(&Pattern { kind: Kind::Cells, seed: 1, detail: 0.2 });
    let mut parts = base::build(&s, &pic);
    parts.extend(build_shade(&s, &pic).0);
    let bytes = export::bundle(&parts.iter().collect::<Vec<_>>(), &export::assembly(&s, &parts.iter().collect::<Vec<_>>()), "{}").unwrap();
    let zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let names: Vec<String> = zip.file_names().map(|n| n.unwrap().into_owned()).collect();
    assert_eq!(names.len(), parts.len() + 4, "{names:?}");
    assert!(["shade.3mf", "stl/side-3.stl", "ASSEMBLY.md", "lamp.shadowgrove.json"].iter().all(|f| names.iter().any(|n| n == f)));
}

#[test]
fn nonsense_is_brought_into_range() {
    let wild = Spec { half: f64::NAN, led_height: -5.0, thickness: 1e9, sides: 99, cell: 0.0, ..Default::default() };
    let (s, _) = wild.sanitized();
    assert!(s.half.is_finite() && s.led_height > s.strip() && s.thickness <= 5.0 && s.sides == 8 && s.cell > 0.0);
}

#[test]
fn the_steps_name_every_part_in_an_order_that_can_be_built() {
    let pic = Picture::from_bytes(1, 1, &[255]).unwrap();
    for (mode, power, magnets, sides) in [
        (Mode::Wall, Power::Battery, true, 4),
        (Mode::Corner, Power::UsbC, false, 6),
        (Mode::Corner, Power::Battery, true, 4),
        (Mode::Ceiling, Power::Battery, true, 0),
    ] {
        let s = Spec { mode, pointed: mode == Mode::Corner, power, magnets, sides, cover_picture: CoverPicture::Glued, ..Default::default() }.sanitized().0;
        let parts = base::build(&s, &pic);
        let steps = export::steps(&s, s.pictured_cover());
        let at = |id: &str| steps.iter().position(|p| p.id == id);
        // The cover's hole is too narrow for the light: it is on the stem before.
        let size = |file: &str| parts.iter().find(|p| p.file == file).map(|p| p.size()[0]).unwrap();
        assert!(size(if mode == Mode::Ceiling { "led-seat" } else { "light-cage" }) > size("stem") + 2.0);
        assert!(at("thread") < at("wire") && at("wire") < at("close") && at("close") < at("shade"));
        // Nothing goes on the wall untested.
        assert!(at("shade") < at("trial") && at("trial") < at("done") && at("screws").is_none_or(|n| at("trial") < Some(n)));
        assert_eq!((at("magnets").is_some(), at("frame").is_some()), (magnets, magnets));
        assert_eq!((at("sides").is_some(), at("disc").is_some()), (mode != Mode::Ceiling, mode == Mode::Ceiling));
        assert_eq!(at("picture").is_some(), mode != Mode::Ceiling);
        assert_eq!(at("done"), Some(steps.len() - 1));
        let text = export::assembly(&s, &parts.iter().collect::<Vec<_>>());
        assert!(steps.iter().all(|p| text.contains(&p.text)));
        let needs = export::needs(&s);
        assert!(needs.iter().all(|n| text.contains(&n.text)));
        let count = |id: &str| needs.iter().find(|n| n.id == id).map_or(0, |n| n.count);
        assert_eq!(count("magnets"), if !magnets { 0 } else if s.round() { 8 } else { 2 * s.sides });
        assert_eq!((count("cells"), count("usb")), if power == Power::Battery { (2, 0) } else { (0, 1) });
        assert!(base::kit(&s).deep >= s.switch_hole + 10.0, "the button has no room");
    }
}

/// Shapes from flat and wide to tall and narrow, with either power and with magnets and glue tabs.
fn stretched(mode: Mode, sides: u32, pointed: bool) {
    for tall in [0.5, 0.75, 1.0, 1.4, 2.0] {
        for (power, magnets, led_kind) in [(Power::Battery, false, LedKind::Hat), (Power::UsbC, true, LedKind::Hat), (Power::Battery, true, LedKind::Star)] {
            let s = Spec {
                mode, sides, pointed, tall, power, magnets, led_kind, frame_tabs: magnets, half: 1.0, cell: 0.5, led_height: 60.0,
                bed: [450.0; 3], ..Default::default()
            };
            let [w, h] = s.clone().sanitized().0.size();
            let what = format!("{mode:?} {sides}{} {tall} {power:?} {led_kind:?}, {w:.0} x {h:.0}", if pointed { " pointed" } else { "" });
            println!("{what}");
            whole(s, &what);
        }
    }
}

macro_rules! stretched {
    ($($name:ident $mode:ident $sides:literal $pointed:literal),*) => { $(#[test] fn $name() { stretched(Mode::$mode, $sides, $pointed) })* };
}
stretched!(wall_ellipse Wall 0 false, wall_triangles Wall 3 false, wall_rectangle Wall 4 false, wall_diamond Wall 4 true, wall_pentagons Wall 5 false, wall_hexagons Wall 6 false, wall_octagons Wall 8 false,
           ceiling_ellipse Ceiling 0 false, ceiling_rectangle Ceiling 4 false, ceiling_diamond Ceiling 4 true, ceiling_hexagons Ceiling 6 false,
           corner_ellipse Corner 0 false, corner_triangles Corner 3 false, corner_rectangle Corner 4 false, corner_diamond Corner 4 true, corner_pentagons Corner 5 false, corner_hexagons Corner 6 false, corner_octagons Corner 8 false);

/// What the sliders offer is what the engine then leaves as it is.
#[test]
fn a_shade_can_be_stretched_as_far_as_the_sliders_go() {
    for (mode, sides, pointed, power) in [(Mode::Wall, 0, false, Power::Battery), (Mode::Wall, 4, false, Power::UsbC), (Mode::Wall, 4, true, Power::Battery), (Mode::Corner, 6, false, Power::Battery), (Mode::Ceiling, 3, false, Power::UsbC)] {
        let s = Spec { mode, sides, pointed, power, half: 75.0, ..Default::default() }.sanitized().0;
        let (even, [wide, high]) = (s.size(), s.ranges());
        assert!(wide[0] < even[0] && even[0] < wide[1] && high[0] < even[1] && even[1] < high[1], "{sides}: {wide:?} {high:?} round {even:?}");
        for to in [[wide[0] + 1.0, even[1]], [wide[1], even[1]], [even[0], high[0] + 1.0], [even[0], high[1]]] {
            let (x, y) = (to[0] / even[0], to[1] / even[1]);
            let (got, notes) = Spec { half: s.half * x, tall: y / x, ..s.clone() }.sanitized();
            assert!(notes.is_empty() && (got.size()[0] - to[0]).abs() < 0.01 && (got.size()[1] - to[1]).abs() < 0.01, "{mode:?} {sides}: {to:?} became {:?} {notes:?}", got.size());
        }
    }
}

/// Tip to tip it would be 263 mm long, and too large for most printers.
#[test]
fn a_diamond_lies_along_the_edge_of_the_bed() {
    let ink = Picture::from_bytes(1, 1, &[0]).unwrap();
    for mode in [Mode::Wall, Mode::Ceiling] {
        let s = Spec { mode, pointed: true, tall: 1.5, half: 62.0, magnets: true, one_piece: true, cell: 0.6, ..Default::default() }.sanitized().0;
        for p in base::build(&s, &ink).iter().chain(&build_shade(&s, &ink).0).filter(|p| p.group != shadowgrove_core::Group::Loose) {
            let [w, d, _] = p.size();
            assert!(w < 225.0 && d < 155.0, "{mode:?} {}: {w:.0} x {d:.0}", p.name);
        }
    }
}

/// A picture that goes through the whole cover ends where the cover does. In the corner both are
/// slanted: left to rounding, shreds of the cover stay behind it.
#[test]
fn a_picture_through_the_whole_cover_leaves_no_shreds_behind() {
    let pic = make(&Pattern { kind: Kind::Mandala, seed: 1, detail: 0.4 });
    for (mode, sides) in [(Mode::Wall, 8), (Mode::Wall, 0), (Mode::Corner, 0), (Mode::Corner, 4), (Mode::Corner, 8)] {
        let led = Spec { pointed: mode == Mode::Corner && sides == 4, led_kind: LedKind::Star, clear_tube: true, tube_outer: 28.0, tube_inner: 24.0, ..Default::default() };
        let s = Spec { mode, sides, tall: 1.128, half: 97.934, cover_picture: CoverPicture::Inlay, cover_depth: 3.2, cap_picture: true, placement: Placement { width: 390.0, ..Default::default() }, ..led }.sanitized().0;
        let mut backs = [0.0; 2];
        for p in base::build(&s, &pic).iter().filter(|p| p.file.starts_with("cover") || p.file.starts_with("cap")) {
            assert!(p.mesh.is_closed(), "{mode:?} {sides}: {}", p.name);
            // How far a point lies in front of the back; what faces the front there is a shred.
            let mut wrong = 0.0;
            let slant = if p.file.ends_with("left") { -1.0 } else if p.file.ends_with("right") { 1.0 } else { 0.0 };
            let back = if p.file.starts_with("cap") { p.mesh.bbox().1[2] - 1.6 } else { s.base_height() - s.cover() };
            for t in &p.mesh.triangles {
                let [a, b, c] = t.map(|i| p.mesh.positions[i as usize]);
                if [a, b, c].iter().all(|v| (v[2] - slant * v[0] - back).abs() < 1e-3) {
                    let area = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2.0;
                    if area > 0.0 { wrong += area } else { backs[usize::from(p.file.starts_with("cap"))] -= area }
                }
            }
            assert!(wrong < 0.01, "{mode:?} {sides}: {wrong:.1} mm2 of {} are shreds", p.name);
        }
        assert!(backs.iter().all(|b| *b > 100.0), "{mode:?} {sides}: looked in the wrong place, {backs:?}");
    }
}
