//! Light traced through the finished meshes: does the wall show the picture?

use shadowgrove_core::patterns::{Kind, make};
use shadowgrove_core::spec::*;
use shadowgrove_core::{Group, Part, Pattern, Picture, Report, Spec, TriMesh, build_shade};

type V = [f64; 3];

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Triangles sorted by their direction round the axis, so a ray only looks at a few.
struct Scene {
    light: V,
    bins: Vec<Vec<[V; 3]>>,
}

const BINS: usize = 720;

impl Scene {
    fn new(light: V, meshes: &[&TriMesh]) -> Scene {
        let mut bins = vec![Vec::new(); BINS];
        for t in meshes.iter().flat_map(|m| m.corners()) {
            let a = t.map(|p| p[1].atan2(p[0]));
            let (mut lo, mut hi) = (a[0].min(a[1]).min(a[2]), a[0].max(a[1]).max(a[2]));
            // Near the axis, or all round it: then its corners leave no half circle free.
            let mut round = a;
            round.sort_by(f64::total_cmp);
            let free = (round[1] - round[0]).max(round[2] - round[1]).max(round[0] + std::f64::consts::TAU - round[2]);
            let axis = free < std::f64::consts::PI + 1e-6 || t.iter().any(|p| p[0].hypot(p[1]) < 9.0);
            if axis || hi - lo > std::f64::consts::PI {
                // Over the axis or over the seam of the angle: anywhere.
                (lo, hi) = if axis { (-3.2, 3.2) } else {
                    let w = a.map(|v| if v < 0.0 { v + std::f64::consts::TAU } else { v });
                    (w[0].min(w[1]).min(w[2]), w[0].max(w[1]).max(w[2]))
                };
            }
            let bin = |v: f64| (v / std::f64::consts::TAU * BINS as f64).floor() as i64;
            for b in bin(lo)..=bin(hi).min(bin(lo) + BINS as i64 - 1) {
                bins[b.rem_euclid(BINS as i64) as usize].push(t);
            }
        }
        Scene { light, bins }
    }

    fn dark(&self, target: V) -> bool {
        let d = sub(target, self.light);
        let b = (d[1].atan2(d[0]) / std::f64::consts::TAU * BINS as f64).floor() as i64;
        self.bins[b.rem_euclid(BINS as i64) as usize].iter().any(|&[a, b, c]| {
            let (e1, e2) = (sub(b, a), sub(c, a));
            let p = cross(d, e2);
            let det = dot(e1, p);
            if det.abs() < 1e-12 {
                return false;
            }
            let s = sub(self.light, a);
            let u = dot(s, p) / det;
            let q = cross(s, e1);
            let v = dot(d, q) / det;
            let t = dot(e2, q) / det;
            u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 1e-6 && t < 1.0
        })
    }
}

/// A point of the picture where it is in the room. In a corner it hangs flat across the fold for the
/// viewer: where the line from their eye through it meets a wall.
fn on_wall(s: &Spec, x: f64, y: f64) -> V {
    if s.mode != Mode::Corner { return [x, y, 0.0] }
    // eye + t * (point - eye) with z = |x|.
    let t = s.viewer / (s.viewer + x.abs());
    let p = [x * t, y * t, s.viewer * (1.0 - t)];
    assert!((p[2] - p[0].abs()).abs() < 1e-9);
    p
}

fn spec(f: impl FnOnce(&mut Spec)) -> Spec {
    let mut s = Spec { cell: 0.2, ..Default::default() };
    f(&mut s);
    s.sanitized().0
}

fn build(s: &Spec, p: &Picture) -> (Vec<Part>, Report) {
    let (parts, report) = build_shade(s, p);
    for part in &parts {
        assert!(part.mesh.is_closed(), "{} is not watertight", part.name);
        assert!(part.mesh.volume() > 0.0, "{} is inside out", part.name);
    }
    (parts, report)
}

/// Compares wall and picture on a grid. Points close to an outline are left out: `near` mm on
/// the shade, times the magnification there.
fn compare(s: &Spec, pic: &Picture) -> (f64, f64, u32) {
    let (parts, report) = build(s, pic);
    assert_eq!(report.loose, 0);
    let meshes: Vec<&TriMesh> = parts.iter().filter(|p| p.group == Group::Shade).map(|p| &p.mesh).collect();
    let scene = Scene::new([0.0, 0.0, s.led_height], &meshes);
    let p = &s.placement;
    let ready = pic.prepared(p);
    let ceiling = s.mode == Mode::Ceiling;
    let depth = if ceiling { s.disc_height - s.led_height } else { s.led_height - s.strip() };
    let span = if ceiling { s.furthest() * (s.ceiling - s.led_height) / depth } else { p.width / 2.0 + p.x.abs().max(p.y.abs()) };
    let (mut wrong_light, mut wrong_dark, mut lit, mut dark) = (0, 0, 0u32, 0u32);
    // A diamond fills only half of the square that is looked at: as many points in it need a finer grid.
    let n = if ceiling && s.pointed { 370 } else { 260 };
    for i in 0..n * n {
        // Off the middle and the diagonals, where a ray can slip between two triangles or two sides.
        let (x, y) = (((i % n) as f64 + 0.47) / n as f64 * 2.0 - 1.0, ((i / n) as f64 + 0.56) / n as f64 * 2.0 - 1.0);
        let (x, y) = (x * span, y * span);
        let r = x.hypot(y);
        let (target, mag) = if ceiling {
            let k = depth / (s.ceiling - s.led_height);
            if s.apothem(x * k, y * k) > s.half * (1.0 - 5.5 / s.nearest()) { continue }
            ([-x, y, s.ceiling], (s.ceiling - s.led_height) / depth)
        } else {
            let at = on_wall(s, x, y);
            let far = s.apothem(at[0], at[1]);
            if far < s.half * 1.06 * s.led_height / depth || far / s.half * (1.0 - s.reach) > 0.93 { continue }
            (at, (r / s.nearest()).max(far * s.wide() / s.half))
        };
        let want = |x: f64, y: f64| ready.wanted(p, 0.0, x, y) > 0.5;
        let w = want(x, y);
        let near = 0.45 * mag;
        if (0..12).any(|k| { let a = k as f64 * 0.5236; want(x + near * a.cos(), y + near * a.sin()) != w }) {
            continue;
        }
        let is = scene.dark(target);
        if w { dark += 1; wrong_light += u32::from(!is) } else { lit += 1; wrong_dark += u32::from(is) }
    }
    assert!(lit > 2000 && dark > 2000, "{lit} lit, {dark} dark points tell too little");
    (f64::from(wrong_light) / f64::from(dark), f64::from(wrong_dark) / f64::from(lit), lit + dark)
}

fn picture(kind: Kind) -> Picture {
    make(&Pattern { kind, seed: 2, detail: 0.3 })
}

fn faithful(s: &Spec, pic: &Picture, extra: f64) {
    let (holes, bars, n) = compare(s, pic);
    assert!(holes < 0.002, "{:.2} % of the shadow is missing ({n} points)", holes * 100.0);
    assert!(bars < extra, "{:.2} % of the light is blocked ({n} points)", bars * 100.0);
}

#[test]
fn four_sides_to_glue() {
    faithful(&spec(|_| ()), &picture(Kind::Tree), 0.02);
}

#[test]
fn moved_and_turned_picture() {
    let s = spec(|s| {
        s.placement.x = 60.0;
        s.placement.y = -35.0;
        s.placement.rotation = 25.0;
        s.placement.width = 520.0;
    });
    faithful(&s, &picture(Kind::Leaves), 0.03);
}

#[test]
fn round_shade() {
    faithful(&spec(|s| s.sides = 0), &picture(Kind::Tree), 0.02);
}

#[test]
fn six_sides_in_one_piece() {
    faithful(&spec(|s| { s.sides = 6; s.one_piece = true }), &picture(Kind::Mandala), 0.02);
}

#[test]
fn thick_walls_do_not_change_the_shadow() {
    faithful(&spec(|s| s.thickness = 4.0), &picture(Kind::Tree), 0.02);
}

#[test]
fn a_hidden_picture_throws_the_same_shadow() {
    faithful(&spec(|s| { s.sides = 0; s.hidden = 1.0 }), &picture(Kind::Tree), 0.02);
}

#[test]
fn a_hidden_picture_in_a_square_shade() {
    faithful(&spec(|s| { s.hidden = 0.7; s.led_height = 160.0 }), &picture(Kind::Tree), 0.02);
}

#[test]
fn blacked_out_light_only_leaves_through_the_picture() {
    for (sides, one_piece, hidden) in [(4, false, 0.0), (0, false, 0.0), (6, true, 0.6)] {
        let s = spec(|s| { s.sides = sides; s.one_piece = one_piece; s.hidden = hidden; s.blackout = true });
        let pic = picture(Kind::Tree);
        // The posts take a little light in each corner: two bridges wide, seen at a slant.
        let slant = s.half_angle().cos();
        let posts = f64::from(if sides == 0 { 4 } else { sides }) * 2.0 * s.bridge_width * slant * slant / s.half / std::f64::consts::TAU;
        faithful(&s, &pic, 0.02 + posts * 1.8);
        let (parts, _) = build(&s, &pic);
        let meshes: Vec<&TriMesh> = parts.iter().map(|p| &p.mesh).collect();
        let scene = Scene::new([0.0, 0.0, s.led_height], &meshes);
        // From past the openings to a little above the light: dark all round.
        let corner = s.half / s.half_angle().cos();
        for i in 0..720 {
            // Off the mesh's own edges, where a ray can slip between two triangles.
            let (sin, cos) = ((f64::from(i) + 0.27) * 0.5f64.to_radians()).sin_cos();
            for up in [-s.led_height * (1.0 - s.reach) + 0.5, -4.0, 0.0, 6.0] {
                assert!(scene.dark([cos * 20.0 * corner, sin * 20.0 * corner, s.led_height + up * 20.0]), "{sides} sides, {i}, {up}");
            }
        }
        let open = spec(|s| s.sides = sides);
        let plain = build(&open, &pic).0;
        let meshes: Vec<&TriMesh> = plain.iter().map(|p| &p.mesh).collect();
        assert!(!Scene::new([0.0, 0.0, open.led_height], &meshes).dark([2000.0, 10.0, open.led_height]));
    }
}

#[test]
fn all_round_the_picture_it_can_be_dark() {
    // A small picture to one side: a lit frame with a dark bar in it.
    let ink: Vec<u8> = (0..90 * 60).map(|i| if (30..60).contains(&(i % 90)) { 255 } else { 0 }).collect();
    let pic = Picture::from_bytes(90, 60, &ink).unwrap();
    for sides in [0, 4] {
        let s = spec(|s| { s.sides = sides; s.placement.surround = true; s.placement.x = 60.0; s.placement.width = 420.0 });
        faithful(&s, &pic, 0.02);
        let (parts, r) = build(&s, &pic);
        assert_eq!((r.loose, r.weak), (0, 0));
        let meshes: Vec<&TriMesh> = parts.iter().map(|p| &p.mesh).collect();
        let scene = Scene::new([0.0, 0.0, s.led_height], &meshes);
        for i in 0..720 {
            let (sin, cos) = ((f64::from(i) + 0.27) * 0.5f64.to_radians()).sin_cos();
            for far in [400.0, 700.0, 3000.0, 20000.0] {
                assert!(scene.dark([cos * far, sin * far, 0.0]), "{sides} sides, {i}, {far}");
            }
        }
    }
    for (mode, layout) in [(Mode::Wall, Layout::Ring), (Mode::Corner, Layout::Flat), (Mode::Ceiling, Layout::Flat)] {
        let s = spec(|s| {
            s.mode = mode; s.pointed = mode == Mode::Corner;
            s.placement.surround = true;
            s.placement.layout = layout;
            if mode == Mode::Ceiling { (s.led_height, s.placement.width) = (50.0, 1200.0) }
        });
        let (_, r) = build(&s, &pic);
        assert_eq!((r.loose, r.weak), (0, 0), "{mode:?} {layout:?}");
    }
}

#[test]
fn glue_tabs_stay_out_of_the_shadow() {
    for (sides, high, wide) in [(0, 5.0, 24.0), (4, 5.0, 24.0), (4, 20.0, 999.0)] {
        let s = spec(|s| { s.sides = sides; s.magnets = true; s.frame_tabs = true; s.tab_height = high; s.tab_width = wide; s.tab_thickness = if wide > 24.0 { 3.4 } else { 1.6 } });
        faithful(&s, &picture(Kind::Tree), 0.02);
        // Everything the frame hides from the light, the shade's closed edge hides too.
        let parts = build(&s, &Picture::from_bytes(1, 1, &[0]).unwrap()).0;
        let of = |frame: bool| parts.iter().filter(|p| (p.file == "magnet-frame") == frame).map(|p| &p.mesh).collect::<Vec<_>>();
        let light = [0.0, 0.0, s.led_height];
        let (frame, shade) = (Scene::new(light, &of(true)), Scene::new(light, &of(false)));
        let mut hidden = 0;
        for i in 0..200 * 200 {
            // Off the diagonals: there a ray slips between two sides that are not glued yet.
            let p = [f64::from(i % 200) - 99.3, f64::from(i / 200) - 99.5, 0.0];
            if p[0].hypot(p[1]) > s.half * 1.42 && frame.dark(p) {
                hidden += 1;
                assert!(shade.dark(p), "{sides} sides: the frame shows at {p:?}");
            }
        }
        assert!(hidden > 100, "{hidden}");
    }
}

#[test]
fn a_blacked_out_shade_holds_together_without_a_picture() {
    let blank = Picture::from_bytes(1, 1, &[0]).unwrap();
    for (sides, mode) in [(0, Mode::Wall), (3, Mode::Wall), (4, Mode::Corner), (8, Mode::Wall)] {
        let s = spec(|s| { s.sides = sides; s.mode = mode; s.pointed = mode == Mode::Corner; s.blackout = true; s.bridges = false });
        let (parts, r) = build(&s, &blank);
        // A corner's shade rises to both sides, with the walls.
        let rise = if mode == Mode::Corner { (s.half + s.thickness) * s.wide() } else { 0.0 };
        assert_eq!((r.islands, r.loose), (0, 0), "{sides} {mode:?}");
        assert!(parts.iter().all(|p| p.group != Group::Loose) && (r.shade_height - rise - s.led_height - 14.0).abs() < 1.0, "{}", r.shade_height);
    }
}

#[test]
fn round_a_corner() {
    for (surround, kind) in [(false, Kind::Tree), (false, Kind::Mandala), (true, Kind::Leaves)] {
        let s = spec(|s| {
            s.mode = Mode::Corner; s.pointed = true;
            s.led_height = 140.0;
            s.placement.width = 560.0;
            s.placement.x = 30.0;
            s.viewer = 900.0;
            s.placement.surround = surround;
        });
        faithful(&s, &picture(kind), 0.02);
    }
}

/// At any size, glued or in one piece: each bar of a star has its like on the next side and in the mirror.
#[test]
fn a_star_on_as_many_sides_has_even_bars_at_any_size() {
    let near = |a: [f64; 3], b: [f64; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 1.5);
    let stars = [(6u32, star(6, 2)), (5, star(5, 2)), (8, star(8, 3))];
    std::thread::scope(|t| {
        for (sides, pic) in &stars {
            for one_piece in [false, true] {
                t.spawn(move || for k in 0..8 {
                    let width = 560.0 + 21.7 * f64::from(k);
                    let s = spec(|s| { s.sides = *sides; s.one_piece = one_piece; s.half = 56.0; s.cell = 0.15; s.placement.width = width; s.placement.invert = true; s.placement.surround = true });
                    let (_, r) = build_shade(&s, pic);
                    let (sin, cos) = (std::f64::consts::TAU / f64::from(*sides)).sin_cos();
                    let there = |b: [[f64; 3]; 2]| r.bridges.iter().any(|a| near(a[0], b[0]) && near(a[1], b[1]) || near(a[0], b[1]) && near(a[1], b[0]));
                    let alone = r.bridges.iter().filter(|b| !there(b.map(|[x, y, z]| [x * cos - y * sin, x * sin + y * cos, z])) || !there(b.map(|[x, y, z]| [-x, y, z]))).count();
                    assert!(alone == 0 && r.loose == 0 && !r.bridges.is_empty(), "{sides} sides, one piece {one_piece}, {width} mm: {alone} of {} bars alone, {} loose", r.bridges.len(), r.loose);
                });
            }
        }
    });
}

/// Bars of one set end at slightly different distances from their pieces: each has to touch.
#[test]
fn every_bar_of_a_set_reaches_its_pieces() {
    for half in [44.0, 47.5, 55.3] {
        let s = spec(|s| { s.mode = Mode::Ceiling; s.power = Power::UsbC; s.half = half; s.cell = 0.4; s.led_height = 60.0 });
        assert_eq!(build(&s, &make(&Pattern { kind: Kind::Mandala, seed: 1, detail: 0.2 })).1.loose, 0, "{half}");
    }
}

#[test]
fn nothing_of_a_corner_lamp_shows_in_its_picture() {
    let blank = Picture::from_bytes(1, 1, &[0]).unwrap();
    for (power, hole, tabs) in [(Power::Battery, 12.0, true), (Power::UsbC, 12.0, false), (Power::Battery, 22.0, false), (Power::Battery, 0.0, true)] {
        let s = spec(|s| { s.mode = Mode::Corner; s.pointed = true; s.switch_kind = if hole == 0.0 { SwitchKind::Slot } else { SwitchKind::Button }; s.power = power; s.switch_hole = hole; s.frame_tabs = tabs; s.led_height = 140.0 });
        let (parts, _) = build(&s, &blank);
        let base = shadowgrove_core::base::build(&s, &blank);
        let all = Scene::new([0.0, 0.0, s.led_height], &parts.iter().chain(&base).filter(|p| !["cap", "led-plate", "light-cage"].contains(&p.file.as_str())).map(|p| &p.mesh).collect::<Vec<_>>());
        let n = 200;
        let mut lit = 0;
        for i in 0..n * n {
            let (x, y) = ((f64::from(i % n) + 0.37) * 6.0 - 600.0, (f64::from(i / n) + 0.41) * 6.0 - 600.0);
            // Where the picture may be: past the closed band, a little further than it is thick.
            let past = s.half * s.led_height / (s.led_height - s.strip()) + 3.0;
            let at = on_wall(&s, x, y);
            if (at[0].abs() + at[1].abs()) / s.wide() > past {
                assert!(!all.dark(at), "{power:?} {hole}: something shades {x:.0}, {y:.0}");
                lit += 1;
            }
        }
        assert!(lit > 10000, "{lit}");
    }
}

#[test]
fn what_surrounds_a_round_picture_begins_at_its_circle() {
    for (mode, kind, invert) in [(Mode::Wall, Kind::Tree, false), (Mode::Corner, Kind::Mandala, false), (Mode::Wall, Kind::Cells, true)] {
        for surround in [true, false] {
            let s = spec(|s| {
                s.mode = mode; s.pointed = mode == Mode::Corner;
                s.led_height = if mode == Mode::Corner { 180.0 } else { 100.0 };
                s.placement.width = 400.0;
                s.placement.surround = surround;
                s.placement.invert = invert;
                // The upper part hangs on bars: their shadows are not what is asked here.
                s.bridges = false;
            });
            let (parts, _) = build_shade(&s, &picture(kind));
            let scene = Scene::new([0.0, 0.0, s.led_height], &parts.iter().map(|p| &p.mesh).collect::<Vec<_>>());
            // Near the corners of the square it is drawn in, beside the seams between the sides.
            for (x, y) in [(180.0, 160.0), (-160.0, 180.0), (180.0, -160.0), (-160.0, -180.0)] {
                assert_eq!(scene.dark(on_wall(&s, x, y)), surround, "{mode:?} {kind:?} {surround}: {x}, {y}");
            }
        }
    }
}

#[test]
fn up_to_the_ceiling() {
    let s = spec(|s| { s.mode = Mode::Ceiling; s.led_height = 50.0; s.placement.width = 2200.0 });
    faithful(&s, &picture(Kind::Mandala), 0.03);
}

#[test]
fn rings_hold_in_every_mode() {
    for mode in [Mode::Wall, Mode::Corner, Mode::Ceiling] {
        for kind in [Kind::Skyline, Kind::Forest, Kind::Mountains] {
            let s = spec(|s| {
                s.mode = mode; s.pointed = mode == Mode::Corner;
                s.sides = if kind == Kind::Forest { 4 } else { 0 };
                s.cell = 0.35;
                s.led_height = if mode == Mode::Ceiling { 50.0 } else { 100.0 };
                s.placement.layout = Layout::Ring;
                s.placement.ring_height = if mode == Mode::Ceiling { 700.0 } else { 220.0 };
            });
            let (_, r) = build(&s, &picture(kind));
            assert_eq!(r.loose, 0, "{mode:?} {kind:?}");
        }
    }
}

#[test]
fn a_picture_in_one_piece_can_still_fall_apart_on_four_sides() {
    // A bow over the top of the lamp: one shape, but its ends leave the upper side in the air.
    let n = 400;
    let ink: Vec<u8> = (0..n * n)
        .map(|i| {
            let (x, y) = ((i % n) as f64 / n as f64 - 0.5, 0.5 - (i / n) as f64 / n as f64);
            let bow = (x.hypot(y) - 0.4).abs() < 0.04 && y > 0.05;
            if bow { 255 } else { 0 }
        })
        .collect();
    let pic = Picture::from_bytes(n, n, &ink).unwrap();
    let (parts, r) = build(&spec(|s| s.bridges = false), &pic);
    assert_eq!((r.islands, r.loose), (3, 3));
    assert_eq!(parts.iter().filter(|p| p.group == Group::Loose).count(), 3);
    let (parts, r) = build(&spec(|_| ()), &pic);
    assert_eq!((r.islands, r.loose, r.bridges.len() - r.braces), (3, 0, 3));
    assert!(parts.iter().all(|p| p.group != Group::Loose));
}

#[test]
fn a_heavy_sign_hangs_on_more_than_one_bar() {
    // A slab high over the lamp: one loose piece on the upper side.
    let (w, h) = (600, 300);
    let ink: Vec<u8> = (0..w * h).map(|i| if i / w < 200 { 255 } else { 0 }).collect();
    let pic = Picture::from_bytes(w, h, &ink).unwrap();
    let of = |bridges: bool, high: f64| build(&spec(|s| { s.bridges = bridges; s.placement.y = high; s.placement.width = 220.0; s.load = 40.0 }), &pic).1;
    let r = of(true, 200.0);
    assert!(r.islands >= 1 && r.braces >= 1 && (r.loose, r.weak) == (0, 0), "{} loose, {} braces, {} weak", r.islands, r.braces, r.weak);
    assert_eq!((of(false, 200.0).braces, of(false, 200.0).bridges.len()), (0, 0));
}

#[test]
fn a_bridge_is_as_narrow_as_it_may_be_and_as_wide_as_it_must() {
    let (w, h) = (600, 300);
    let ink: Vec<u8> = (0..w * h).map(|i| if i / w < 200 { 255 } else { 0 }).collect();
    let pic = Picture::from_bytes(w, h, &ink).unwrap();
    let of = |braces: bool| build(&spec(|s| { s.placement.y = 200.0; s.placement.width = 220.0; (s.braces, s.load, s.bridge_width) = (braces, 40.0, 3.0) }), &pic).1;
    let r = of(true);
    assert_eq!((r.loose, r.weak, r.bridge_widths.len()), (0, 0, r.bridges.len()));
    assert!(r.bridge_widths.iter().all(|w| (0.8..3.0).contains(w)), "{:?}", r.bridge_widths);
    // Unweighed, nothing says a narrow bar would do.
    let r = of(false);
    assert!(!r.bridges.is_empty() && r.bridge_widths.iter().all(|&w| w == 3.0), "{:?}", r.bridge_widths);
}

#[test]
fn bars_come_where_the_user_asks_for_them() {
    // Seven branches on wide stems round a tall lamp: each holds about 18 times its weight.
    let pic = make(&Pattern { kind: Kind::Leaves, seed: 1, detail: 0.4 });
    let of = |braces: bool, load: f64| {
        let r = build(&spec(|s| { (s.sides, s.half, s.led_height, s.reach) = (0, 99.0, 210.0, 0.95); s.placement.width = 1200.0; (s.braces, s.load) = (braces, load) }), &pic).1;
        assert_eq!((r.loose, r.weak), (0, 0));
        r.braces
    };
    assert_eq!((of(true, Spec::default().load), of(false, 40.0)), (0, 0));
    assert!(of(true, 40.0) > 0);
}

#[test]
fn the_survey_sees_what_is_lost() {
    let all = Picture::from_bytes(1, 1, &[255]).unwrap();
    let of = |f: fn(&mut Spec)| build(&spec(f), &all).1;
    let small = of(|s| s.placement.width = 100.0);
    assert!(small.behind_base > 0.99, "{}", small.behind_base);
    let far = of(|s| { s.placement.width = 200.0; s.placement.x = 900.0 });
    assert!(far.out_of_reach > 0.99, "{}", far.out_of_reach);
    let fine = of(|s| s.placement.width = 900.0);
    assert!(fine.out_of_reach < 0.01 && fine.behind_base < 0.1);
}

/// A star of `n` points, every `skip`th joined by a line, its middle in the middle.
fn star(n: u32, skip: u32) -> Picture {
    let w = 600;
    let at = |k: u32| (f64::from(k) / f64::from(n) * std::f64::consts::TAU).sin_cos();
    let ink: Vec<u8> = (0..w * w)
        .map(|i| {
            let (x, y) = ((i % w) as f64 / 299.5 - 1.0, 1.0 - (i / w) as f64 / 299.5);
            let on = (0..n).any(|k| {
                let ((a, b), (c, d)) = (at(k), at(k + skip));
                let (u, v) = (c - a, d - b);
                let t = (((x - 0.92 * a) * u + (y - 0.92 * b) * v) / (0.92 * (u * u + v * v))).clamp(0.0, 1.0);
                (x - 0.92 * (a + t * u)).hypot(y - 0.92 * (b + t * v)) < 0.06
            });
            if on { 255 } else { 0 }
        })
        .collect();
    Picture::from_bytes(w, w, &ink).unwrap()
}

/// Turned by an `n`th and seen in the mirror, the bars fall on each other. Returns how many there are.
fn regular(s: &Spec, pic: &Picture, n: u32) -> usize {
    let r = build(s, pic).1;
    assert_eq!((r.loose, r.weak), (0, 0));
    let (sin, cos) = (std::f64::consts::TAU / f64::from(n)).sin_cos();
    let near = |a: [f64; 3], b: [f64; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 1.0);
    let there = |b: [[f64; 3]; 2]| r.bridges.iter().any(|a| near(a[0], b[0]) && near(a[1], b[1]) || near(a[0], b[1]) && near(a[1], b[0]));
    for b in &r.bridges {
        assert!(there(b.map(|[x, y, z]| [x * cos - y * sin, x * sin + y * cos, z])), "{n}: nothing a turn on from {b:?}");
        assert!(there(b.map(|[x, y, z]| [-x, y, z])), "{n}: nothing in the mirror of {b:?}");
    }
    r.bridges.len()
}

#[test]
fn a_regular_picture_is_held_regularly() {
    let lamp = |sides: u32, glued: bool, flipped: bool| spec(|s| {
        (s.sides, s.one_piece, s.cell) = (sides, !glued, 0.4);
        (s.placement.invert, s.placement.surround) = (flipped, flipped);
    });
    let six = star(6, 2);
    for (sides, glued) in [(6, false), (6, true), (0, false)] {
        assert_eq!(regular(&lamp(sides, glued, false), &six, 6), 6, "{sides} {glued}");
        assert_eq!(regular(&lamp(sides, glued, true), &six, 6), 12, "{sides} {glued}");
    }
    // Four sides have only half a turn in common with six points.
    assert!(regular(&lamp(4, false, false), &six, 2) >= 4);
    for sides in [5, 0] {
        assert_eq!(regular(&lamp(sides, false, true), &star(5, 2), 5), 10, "{sides}");
    }
    assert_eq!(regular(&spec(|s| (s.mode, s.sides, s.led_height, s.placement.width) = (Mode::Ceiling, 0, 50.0, 1900.0)), &six, 6), 6);
}

/// The same picture from every shape: wide, tall, and round every corner.
fn any_shape(mode: Mode, sides: u32, pointed: bool) {
    for (tall, kind) in [(0.6, Kind::Tree), (1.0, Kind::Mandala), (1.7, Kind::Leaves)] {
        let s = spec(|s| {
            (s.mode, s.sides, s.pointed, s.tall) = (mode, sides, pointed, tall);
            match mode {
                Mode::Wall => s.placement.width = 760.0,
                Mode::Corner => (s.led_height, s.placement.width) = (180.0, 620.0),
                Mode::Ceiling => (s.led_height, s.placement.width) = (50.0, 2600.0),
            }
        });
        // Most of a large ceiling is beside a tree.
        let kind = if mode == Mode::Ceiling { Kind::Cells } else { kind };
        println!("{tall}: {:?}", compare(&s, &picture(kind)));
        faithful(&s, &picture(kind), 0.02);
    }
}

macro_rules! any_shape {
    ($($name:ident $mode:ident $sides:literal $pointed:literal),*) => { $(#[test] fn $name() { any_shape(Mode::$mode, $sides, $pointed) })* };
}
any_shape!(seen_wall_ellipse Wall 0 false, seen_wall_triangle Wall 3 false, seen_wall_rectangle Wall 4 false, seen_wall_diamond Wall 4 true, seen_wall_pentagon Wall 5 false, seen_wall_octagon Wall 8 false,
           seen_ceiling_ellipse Ceiling 0 false, seen_ceiling_diamond Ceiling 4 true, seen_ceiling_hexagon Ceiling 6 false,
           seen_corner_ellipse Corner 0 false, seen_corner_triangle Corner 3 false, seen_corner_rectangle Corner 4 false, seen_corner_diamond Corner 4 true, seen_corner_hexagon Corner 6 false);
