//! What stays the same for every picture: the base with switch and power, the light on its stem,
//! the frame that lets shades be swapped, and a small test print.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use manifold_rust::linalg::{Vec2, Vec3};
use manifold_rust::manifold::Manifold as Solid;
use manifold_rust::types::OpType;

use crate::mesh::TriMesh;
use crate::shade::IDENTITY;
use crate::spec::{COVER, FLOOR, Mode, Power, Spec};
use crate::{Group, Part};

const SEG: i32 = 48;
/// Space for a bought 2x AA holder, pushed in from behind: along x, along y, deep.
const BAY: [f64; 3] = [60.0, 33.0, 16.5];
const BAY_WALL: f64 = 1.6;
const BAY_FROM: f64 = 9.0;
const STEM: f64 = 5.0;
const STEM_BORE: f64 = 3.2;
/// Free height between the stem and the light.
const WINDOW: f64 = 14.0;
/// Middle of the USB-C socket over the wall.
pub const USB_Z: f64 = 8.2;

impl Spec {
    /// The flat side the switch sits in, and its direction. Batteries leave room for it at the
    /// bottom; with USB-C the cable leaves there and the switch moves to the right.
    pub fn switch_side(&self) -> u32 {
        if self.power == Power::Battery { 0 } else { (f64::from(self.sides) / 4.0).round() as u32 }
    }

    pub fn switch_angle(&self) -> f64 {
        if self.power == Power::Battery {
            -FRAC_PI_2
        } else if self.round() {
            0.0
        } else {
            -FRAC_PI_2 + f64::from(self.switch_side()) * 2.0 * self.half_angle()
        }
    }

    /// The outline with its flat sides (or the circle) at `half` from the axis.
    fn outline(&self, half: f64) -> Vec<Vec2> {
        let (n, r, turn) = if self.round() {
            (180, half, 0.0)
        } else {
            (self.sides, half / self.half_angle().cos(), -FRAC_PI_2 - self.half_angle())
        };
        (0..n)
            .map(|k| {
                let a = turn + f64::from(k) / f64::from(n) * TAU;
                Vec2::new(r * a.cos(), r * a.sin())
            })
            .collect()
    }

    fn slab(&self, half: f64, z0: f64, z1: f64) -> Solid {
        lift(Solid::extrude(&vec![self.outline(half)], z1 - z0, 0, 0.0, Vec2::new(1.0, 1.0)), z0)
    }

    /// Where the magnets sit: in the corners, or four round the circle.
    fn magnet_spots(&self) -> Vec<[f64; 2]> {
        let half = self.base_half() - self.magnet_d / 2.0 - 2.6;
        let (n, r, turn) = if self.round() {
            (4, half, PI / 4.0)
        } else {
            (self.sides, half / self.half_angle().cos(), -FRAC_PI_2 - self.half_angle())
        };
        (0..n)
            .map(|k| {
                let a = turn + f64::from(k) / f64::from(n) * TAU;
                [r * a.cos(), r * a.sin()]
            })
            .collect()
    }
}

/// The smallest shade whose base still holds the electronics.
pub fn least_half(s: &Spec) -> f64 {
    let play = 1.5;
    // The switch's body and wires need the depth in front of the stem.
    let switch = STEM + 2.5 + s.switch_hole * 1.9 + 10.0 + FLOOR;
    if s.power == Power::UsbC {
        return switch.max(42.0) + play;
    }
    let (x, y) = (BAY[0] / 2.0 + BAY_WALL, BAY_FROM + BAY[1] + 2.0 * BAY_WALL);
    let need = if s.round() {
        x.hypot(y)
    } else {
        (0..s.sides)
            .map(|k| -FRAC_PI_2 + f64::from(k) * TAU / f64::from(s.sides))
            .flat_map(|a| [x, -x].map(|x| x * a.cos() + y * a.sin()))
            .fold(0.0, f64::max)
    };
    // The holes for the wall screws sit beside the battery box.
    need.max(switch).max(BAY[0] / 2.0 + BAY_WALL + 14.5) + play
}

fn lift(s: Solid, z: f64) -> Solid {
    s.translate(Vec3::new(0.0, 0.0, z))
}

fn cuboid(lo: [f64; 3], hi: [f64; 3]) -> Solid {
    Solid::cube(Vec3::new(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]), false).translate(Vec3::new(lo[0], lo[1], lo[2]))
}

/// Round body from z0 to z1 at (x, y).
fn rod(at: [f64; 2], z0: f64, z1: f64, r0: f64, r1: f64) -> Solid {
    Solid::cylinder(z1 - z0, r0, r1, SEG).translate(Vec3::new(at[0], at[1], z0))
}

fn tube(z0: f64, z1: f64, outer: f64, inner: f64) -> Solid {
    rod([0.0; 2], z0, z1, outer, outer) - rod([0.0; 2], z0 - 1.0, z1 + 1.0, inner, inner)
}

/// Built as if it faced +x, then turned to `angle`.
fn towards(s: Solid, angle: f64) -> Solid {
    s.rotate(0.0, 0.0, angle.to_degrees())
}

/// A lying cylinder along x.
fn bore(x0: f64, x1: f64, z: f64, r: f64) -> Solid {
    Solid::cylinder(x1 - x0, r, r, SEG).rotate(0.0, 90.0, 0.0).translate(Vec3::new(x0, 0.0, z))
}

fn all(parts: Vec<Solid>) -> Solid {
    Solid::batch_boolean(&parts, OpType::Add)
}

/// Top face down on the bed.
const FLIP: [[f64; 4]; 3] = [[1.0, 0.0, 0.0, 0.0], [0.0, -1.0, 0.0, 0.0], [0.0, 0.0, -1.0, 0.0]];

fn part(name: &str, file: &str, group: Group, solid: Solid, turn: [[f64; 4]; 3]) -> Part {
    Part { name: name.into(), file: file.into(), group, count: 1, mesh: TriMesh::from_solid(&solid), turn }
}

pub fn build(s: &Spec) -> Vec<Part> {
    let mut parts = vec![
        part("Base", "base", Group::Base, tray(s), IDENTITY),
        part("Cover", "cover", Group::Cover, cover(s), FLIP),
    ];
    parts.extend(light(s));
    parts
}

/// Parts of the shade that do not depend on the picture.
pub fn build_shade_extras(s: &Spec) -> Vec<Part> {
    let mut parts = Vec::new();
    if s.magnets {
        parts.push(part("Magnet frame", "magnet-frame", Group::Shade, frame(s), FLIP));
    }
    if s.mode == Mode::Ceiling {
        parts.push(part("Shade", "shade", Group::Shade, housing(s), IDENTITY));
    }
    parts
}

fn tray(s: &Spec) -> Solid {
    let (b, top) = (s.base_half(), s.base_height() - COVER);
    let mut add = vec![s.slab(b, 0.0, top) - s.slab(b - FLOOR, FLOOR, top + 1.0)];
    let mut cut = Vec::new();

    // Seat of the stem.
    add.push(tube(FLOOR - 0.1, FLOOR + 8.0, STEM + 2.1, STEM + s.clearance));

    // The switch. A round wall gets a flat on both sides for head and nut.
    let (a, z) = (s.switch_angle(), s.switch_z());
    let seat = s.switch_head.max(s.nut()) / 2.0 + 0.8;
    let sag = if s.round() { b - (b * b - seat * seat).sqrt() } else { 0.0 };
    if s.round() {
        let block = cuboid([b - FLOOR - sag, -seat, FLOOR - 0.1], [b, seat, top]);
        add.push(towards(block, a).intersection(&s.slab(b, 0.0, top)));
        cut.push(towards(cuboid([b - sag, -seat, z - s.switch_head / 2.0 - 0.6], [b + 2.0, seat, top + 1.0]), a));
    }
    cut.push(towards(bore(b - FLOOR - sag - 2.0, b + 2.0, z, (s.switch_hole + s.clearance) / 2.0), a));

    // Two holes to hang it on screws: in at the bottom, held at the top.
    let x = b - 9.5;
    for x in [-x, x] {
        cut.push(rod([x, 0.0], -1.0, FLOOR + 1.0, 4.3, 4.3));
        cut.push(cuboid([x - 2.1, 0.0, -1.0], [x + 2.1, 8.0, FLOOR + 1.0]));
        cut.push(rod([x, 8.0], -1.0, FLOOR + 1.0, 2.1, 2.1));
    }

    match s.power {
        Power::Battery => {
            let (x, y0, y1) = (BAY[0] / 2.0, BAY_FROM + BAY_WALL, BAY_FROM + BAY_WALL + BAY[1]);
            add.push(cuboid([-x - BAY_WALL, y0 - BAY_WALL, 0.0], [x + BAY_WALL, y1 + BAY_WALL, BAY[2] + BAY_WALL]));
            cut.push(cuboid([-x, y0, -1.0], [x, y1, BAY[2]]));
            // The holder's wires.
            cut.push(cuboid([x - 7.0, y0 - BAY_WALL - 1.0, BAY[2] - 4.0], [x - 2.0, y0 + 0.1, BAY[2] + BAY_WALL + 1.0]));
        }
        Power::UsbC => {
            // A bench for a small USB-C socket board, glued down against the opening.
            let w = 11.0;
            let sag = if s.round() { b - (b * b - w * w).sqrt() } else { 0.0 };
            let face = b - 1.2 - sag;
            let bench = cuboid([face - 18.0, -w, FLOOR - 0.1], [face, w, 5.0]);
            let rail = |y: f64| cuboid([face - 18.0, y - 0.7, FLOOR - 0.1], [face - 0.5, y + 0.7, 7.5]);
            add.push(towards(all(vec![bench, rail(w - 0.7), rail(0.7 - w)]), -FRAC_PI_2));
            cut.push(towards(cuboid([face - 3.0, 1.4 - w, 5.0], [face, w - 1.4, 17.0]), -FRAC_PI_2));
            cut.push(towards(cuboid([face - 1.0, -5.0, USB_Z - 2.1], [b + 1.0, 5.0, USB_Z + 2.1]), -FRAC_PI_2));
        }
    }
    all(add) - all(cut)
}

fn cover(s: &Spec) -> Solid {
    let (b, top) = (s.base_half(), s.base_height());
    let inner = b - FLOOR - s.clearance;
    let lip = s.slab(inner, top - COVER - 3.0, top - COVER + 0.1) - s.slab(inner - 1.6, top - COVER - 4.0, top);
    let mut cut = vec![rod([0.0; 2], top - COVER - 1.0, top + 1.0, STEM + s.clearance, STEM + s.clearance)];
    if s.magnets {
        for at in s.magnet_spots() {
            let r = (s.magnet_d + s.clearance) / 2.0;
            cut.push(rod(at, top - s.magnet_h - 0.2, top + 1.0, r, r));
        }
    }
    // Room for what sits in the walls.
    let gap = |half: f64| cuboid([b - 14.0, -half, top - COVER - 5.0], [b + 1.0, half, top - COVER]);
    cut.push(towards(gap(s.nut().max(s.switch_head) / 2.0 + 1.5), s.switch_angle()));
    if s.power == Power::UsbC {
        cut.push(towards(gap(12.5), -FRAC_PI_2));
    }
    all(vec![s.slab(b, top - COVER, top), lip]) - all(cut)
}

/// Glued into the shade; its magnets meet those in the cover.
fn frame(s: &Spec) -> Solid {
    let (z0, z1) = (s.base_height(), s.base_height() + s.frame_height());
    let outer = s.half - 0.1;
    let mut add = vec![s.slab(outer, z0, z1) - s.slab(outer - 3.4, z0 - 1.0, z1 + 1.0)];
    let mut cut = Vec::new();
    let r = (s.magnet_d + s.clearance) / 2.0;
    for at in s.magnet_spots() {
        add.push(rod(at, z0, z1, r + 1.6, r + 1.6).intersection(&s.slab(outer, z0, z1)));
        cut.push(rod(at, z0 - 1.0, z0 + s.magnet_h + 0.2, r, r));
    }
    all(add) - all(cut)
}

/// The closed sides of a ceiling lamp, with a ledge for the picture disc.
fn housing(s: &Spec) -> Solid {
    let (d, h, t) = (s.half, s.disc_height, s.thickness);
    let ledge = 3.0;
    let k = (d - ledge) / d;
    let funnel = lift(Solid::extrude(&vec![s.outline(d)], ledge, 0, 0.0, Vec2::new(k, k)), h - ledge - 1.0);
    let ring = s.slab(d + 0.1, h - ledge - 1.0, h) - all(vec![funnel, s.slab(d - ledge, h - 1.1, h + 1.0)]);
    let body = all(vec![s.slab(d + t, 0.0, h + t) - s.slab(d, -1.0, h + t + 1.0), ring]);
    let z = s.switch_z();
    let r = s.switch_head / 2.0 + 0.9;
    let mut cut = vec![
        towards(bore(d - 3.0, d + t + 3.0, z, r), s.switch_angle()),
        towards(cuboid([d - 3.0, -r, -1.0], [d + t + 3.0, r, z]), s.switch_angle()),
    ];
    if s.power == Power::UsbC {
        cut.push(towards(bore(d - 3.0, d + t + 3.0, USB_Z, 7.0), -FRAC_PI_2));
        cut.push(towards(cuboid([d - 3.0, -7.0, -1.0], [d + t + 3.0, 7.0, USB_Z]), -FRAC_PI_2));
    }
    body - all(cut)
}

/// Stem and holder: the LED's chip ends up on the axis at the light's height.
fn light(s: &Spec) -> Vec<Part> {
    let h = s.led_height;
    let up = s.mode == Mode::Ceiling;
    // Height of the stem's upper end.
    let end = if up { h - 4.5 } else { h + 1.0 - WINDOW - 2.4 };
    let stem = tube(FLOOR, end, STEM, STEM_BORE)
        - cuboid([-2.0, -STEM - 1.0, FLOOR + 9.5], [2.0, 0.0, FLOOR + 16.0]);
    let fit = STEM + s.clearance / 2.0;
    let led = (s.led_d + s.clearance) / 2.0;
    let mut parts = vec![part("Stem", "stem", Group::Base, stem, IDENTITY)];
    let sleeve = |top: f64| {
        rod([0.0; 2], end - 6.0, top, 6.7, 6.7) - all(vec![rod([0.0; 2], end - 7.0, end, fit, fit), rod([0.0; 2], end - 1.0, top + 1.0, STEM_BORE, STEM_BORE)])
    };
    if up {
        let flange = s.led_d / 2.0 + 0.45 + s.clearance / 2.0;
        let seat = rod([0.0; 2], end - 6.0, end + 3.0, 6.7, 6.7)
            - all(vec![
                rod([0.0; 2], end - 7.0, end, fit, fit),
                rod([0.0; 2], end - 1.0, end + 4.0, 2.2, 2.2),
                rod([0.0; 2], end + 1.5, end + 4.0, flange, flange),
            ]);
        parts.push(part("LED seat", "led-seat", Group::Base, seat, FLIP));
        return parts;
    }
    // Two thin blades carry the LED head down, towards corners, where they matter least. They keep
    // away from the LED: the further off, the narrower the strip they dim. Slopes print unsupported.
    let turn = if s.round() { PI / 4.0 } else { FRAC_PI_2 - s.half_angle() };
    let across = |lo: [f64; 3], hi: [f64; 3]| towards(cuboid(lo, hi), turn) + towards(cuboid(lo, hi), turn + PI);
    let blade = |a: f64| {
        let side = [[5.6, -17.0], [6.6, -17.0], [15.0, -8.6], [15.0, 4.2], [12.0, 4.2], [12.0, -8.2], [5.6, -14.6]];
        let flat = side.iter().map(|p| Vec2::new(p[0], p[1])).collect();
        let solid = Solid::extrude(&vec![flat], 1.2, 0, 0.0, Vec2::new(1.0, 1.0));
        towards(solid.rotate(90.0, 0.0, 0.0).translate(Vec3::new(0.0, 0.6, h)), a)
    };
    let cone = rod([0.0; 2], end, end + 1.9, fit, STEM_BORE);
    let cage = all(vec![sleeve(end + 2.4) - cone, blade(turn), blade(turn + PI)]);
    let plate = rod([0.0; 2], h + 1.0, h + 3.0, 7.2, 7.2) + across([0.0, -2.6, h + 1.0], [17.0, 2.6, h + 3.0])
        - rod([0.0; 2], h, h + 4.0, led, led)
        - across([11.9, -0.7, h], [15.1, 0.7, h + 4.0]);
    // The LED's legs leave through the notches, over the arms and down along the blades.
    let cap = rod([0.0; 2], h + 1.0, h + 11.0, 8.8, 8.8)
        - rod([0.0; 2], h, h + 9.4, 7.2 + s.clearance, 7.2 + s.clearance)
        - across([0.0, -2.6 - s.clearance, h], [10.0, 2.6 + s.clearance, h + 4.4]);
    parts.push(part("Light cage", "light-cage", Group::Base, cage, IDENTITY));
    parts.push(part("LED plate", "led-plate", Group::Base, plate, IDENTITY));
    parts.push(part("Cap", "cap", Group::Base, cap, FLIP));
    parts
}

/// Play each group of holes in the test print is made with; one dot more per step.
pub const TEST_PLAY: [f64; 4] = [0.0, 0.1, 0.2, 0.3];
/// Widths of the bars in the test print's window.
pub const TEST_BARS: [f64; 5] = [0.4, 0.6, 0.8, 1.0, 1.4];

/// A small plate to find out which play and which bridge width this printer needs.
pub fn test_print(s: &Spec) -> Part {
    let pitch = (s.switch_hole + 5.0).max(16.0);
    let w = (pitch * 4.0 + 4.0).max(78.0);
    let (row1, row2, row3) = (5.0 + s.switch_hole / 2.0, 14.0 + s.switch_hole, 23.0 + s.switch_hole);
    let deep = row3 + 18.0;
    let mut cut = Vec::new();
    let dot = |x: f64, y: f64| rod([x, y], COVER - 0.6, COVER + 1.0, 0.7, 0.7);
    for (k, play) in TEST_PLAY.iter().enumerate() {
        let x = w / 2.0 + (k as f64 - 1.5) * pitch;
        let hole = (s.switch_hole + play) / 2.0;
        cut.push(rod([x, row1], -1.0, COVER + 1.0, hole, hole));
        let m = (s.magnet_d + play) / 2.0;
        cut.push(rod([x - 4.0, row2], COVER - s.magnet_h - 0.2, COVER + 1.0, m, m));
        let l = (s.led_d + play) / 2.0;
        cut.push(rod([x + 4.0, row2], -1.0, COVER + 1.0, l, l));
        for d in 0..=k {
            cut.push(dot(x + (d as f64 - k as f64 / 2.0) * 2.2, row2 + s.magnet_d.max(s.led_d) / 2.0 + 2.0));
        }
    }
    // A window as thin as the shade, with bars from narrow to wide.
    let (x0, x1) = (w / 2.0 - 32.0, w / 2.0 + 32.0);
    let bars: Vec<Solid> = TEST_BARS
        .iter()
        .enumerate()
        .map(|(k, b)| {
            let x = x0 + 64.0 * (k as f64 + 1.0) / 6.0;
            cuboid([x - b / 2.0, row3, 0.0], [x + b / 2.0, row3 + 14.0, s.thickness.min(COVER)])
        })
        .collect();
    cut.push(cuboid([x0, row3 + 0.5, -1.0], [x1, row3 + 13.5, COVER + 1.0]));
    let mut add = vec![cuboid([0.0; 3], [w, deep, COVER]) - all(cut)];
    add.extend(bars);
    part("Test print", "test-print", Group::Test, all(add), IDENTITY)
}
