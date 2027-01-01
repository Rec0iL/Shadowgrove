//! What stays the same for every picture: the base with switch and power, the light on its stem,
//! the frame that lets shades be swapped, and a small test print.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use manifold_rust::linalg::{Vec2, Vec3};
use manifold_rust::manifold::Manifold as Solid;
use manifold_rust::types::OpType;
use serde::Serialize;

use crate::mesh::TriMesh;
use crate::picture::Picture;
use crate::raster::Field;
use crate::shade::IDENTITY;
use crate::spec::{COVER, Cells, CoverPicture, FLOOR, Mode, PLUG, Power, STAR, Spec, UsbMount};
use crate::trace::outlines;
use crate::{Group, Part, corner};

const SEG: i32 = 48;
pub(crate) const BAY_WALL: f64 = 1.6;
const BAY_FROM: f64 = 9.0;
pub(crate) const STEM: f64 = 5.0;
const STEM_BORE: f64 = 3.2;
/// Free height between the stem and the light.
const WINDOW: f64 = 14.0;
/// From the USB-C board's bench to the middle of its socket.
const SOCKET: f64 = 3.2;
/// What is left of the wall in front of the board or plate.
pub(crate) const SKIN: f64 = 1.2;
/// Walls beside the board or plate, and behind the plate's ends.
const RAIL: f64 = 1.4;
/// Width of the magnet frame's ring, and of the walls round its magnets.
pub(crate) const FRAME: f64 = 3.4;
pub(crate) const BOSS: f64 = 1.6;
/// How far a clear tube's ends sit in its foot and its cap.
const GRIP: f64 = 5.0;
/// How deep a glued picture sits in the cover, and how far it stands out.
pub const SUNK: f64 = 0.6;
/// Thickness of the cap's face.
const CAP: f64 = 1.6;

impl Spec {
    /// Space for a bought battery holder, pushed in from behind: along x, along y, deep.
    pub(crate) fn bay(&self) -> [f64; 3] {
        match (self.star(), self.cells) {
            (false, _) => [60.0, 33.0, 16.5],
            (true, Cells::Aaa) => [54.0, 38.5, 14.0],
            (true, Cells::Aa) => [60.0, 49.5, 16.5],
        }
    }

    pub(crate) fn bay_top(&self) -> f64 {
        self.bay()[2] + BAY_WALL
    }

    /// The flat side the switch sits in, and its direction. Batteries leave room for it at the
    /// bottom; with USB-C the cable leaves there and the switch moves to the right.
    pub fn switch_side(&self) -> u32 {
        if self.power == Power::Battery { 0 } else { (f64::from(self.sides) / 4.0).round() as u32 }
    }

    pub fn switch_angle(&self) -> f64 {
        if self.power == Power::Battery {
            -FRAC_PI_2
        } else if self.cornered() {
            FRAC_PI_2
        } else if self.round() {
            0.0
        } else {
            -FRAC_PI_2 + f64::from(self.switch_side()) * 2.0 * self.half_angle()
        }
    }

    /// How far from the axis the wall is that the switch sits in.
    pub fn switch_from(&self) -> f64 {
        if self.cornered() { self.tips()[usize::from(self.power == Power::UsbC)] } else { self.base_half() }
    }

    /// Half the width of the USB-C socket's seat with its walls.
    pub(crate) fn usb_half(&self) -> f64 {
        self.usb_width / 2.0 + self.clearance + RAIL
    }

    /// How far the seat reaches into the base. A board comes down behind the wall and then goes
    /// 2.5 mm forward; a short one leaves room for its wires.
    pub(crate) fn usb_deep(&self) -> f64 {
        if self.usb_mount == UsbMount::Board { (self.usb_length + 3.0).max(18.0) } else { 18.0 }
    }

    /// Height of the USB-C board's bench or the plate's lower edge, and of the socket's middle. In a
    /// corner the walls rise to both sides: a wide one lies higher.
    pub fn usb_bench(&self) -> f64 {
        if self.cornered() {
            self.usb_half() + 4.0
        } else if self.usb_mount == UsbMount::Board {
            5.0
        } else {
            (8.2 - self.usb_height / 2.0).max(FLOOR)
        }
    }

    pub fn usb_z(&self) -> f64 {
        self.usb_bench() + if self.usb_mount == UsbMount::Board { SOCKET } else { self.usb_height / 2.0 }
    }

    /// Where the stem's lower end stands.
    pub fn foot(&self) -> f64 {
        if self.cornered() { corner::FOOT } else { FLOOR }
    }

    /// Outward and sideways direction of flat side `k`; side 0 faces down (in a corner to the lower right).
    pub(crate) fn axes(&self, k: u32) -> ([f64; 2], [f64; 2]) {
        let a = self.turned() - FRAC_PI_2 + f64::from(k) * 2.0 * self.half_angle();
        ([a.cos(), a.sin()], [-a.sin(), a.cos()])
    }

    /// Distance from the axis in units where the shade's inside is at `half`.
    pub(crate) fn apothem(&self, x: f64, y: f64) -> f64 {
        if self.round() {
            x.hypot(y)
        } else {
            (0..self.sides).map(|k| self.axes(k).0).map(|n| x * n[0] + y * n[1]).fold(f64::NEG_INFINITY, f64::max)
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

    /// Where a screw holds the hanging lamp, to its right; another one to its left.
    pub fn hook(&self) -> [f64; 2] {
        if self.cornered() {
            return corner::hook(self);
        }
        [self.base_half() - 9.5, 8.0]
    }

    /// Where the magnets sit: in the corners, or four round the circle.
    pub(crate) fn magnet_spots(&self) -> Vec<[f64; 2]> {
        let half = self.base_half() - self.magnet_d / 2.0 - 2.6;
        if self.cornered() {
            // The tips are at the fold: in the middle of each side instead.
            return (0..4).map(|k| self.axes(k).0.map(|v| v * half)).collect();
        }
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

/// Where the bought things go, for pictures of how the lamp is built.
#[derive(Debug, Clone, Serialize)]
pub struct Kit {
    pub floor: f64,
    /// Lower end of the stem.
    pub foot: f64,
    pub base_half: f64,
    pub base_height: f64,
    /// Thickness of the wall the switch sits in.
    pub switch_wall: f64,
    pub nut: f64,
    /// Room behind that wall, up to the stem's seat.
    pub deep: f64,
    pub magnets: Vec<[f64; 2]>,
    pub hook: [f64; 2],
    /// Upper end of the stem.
    pub stem: f64,
    /// Direction of the arms that carry the LED.
    pub arms: f64,
    /// The clear tube: outer and inner radius, lower and upper end.
    pub tube: Option<[f64; 4]>,
    /// The battery holder's box: two corners. In a corner lamp as it lies on the left wall, x away
    /// from the fold.
    pub bay: Option<[[f64; 3]; 2]>,
    /// How far out the front of the USB-C board or plate is, and how high its lower side.
    pub usb: Option<[f64; 2]>,
}

pub fn kit(s: &Spec) -> Kit {
    let b = s.base_half();
    let sag = |half: f64| if s.round() { b - (b * b - half * half).sqrt() } else { 0.0 };
    let y = BAY_FROM + BAY_WALL;
    let battery = s.power == Power::Battery;
    let switch_wall = FLOOR + sag(s.switch_room()[0] / 2.0 + 0.8);
    let bay = if s.cornered() {
        [[corner::bay_in(s), -s.bay()[0] / 2.0, 0.0], [corner::bay_in(s) + s.bay()[1], s.bay()[0] / 2.0, s.bay()[2]]]
    } else {
        [[-s.bay()[0] / 2.0, y, 0.0], [s.bay()[0] / 2.0, y + s.bay()[1], s.bay()[2]]]
    };
    let front = if s.cornered() { s.tips()[0] } else { b - sag(s.usb_half()) };
    Kit {
        floor: FLOOR,
        foot: s.foot(),
        base_half: b,
        base_height: s.base_height(),
        switch_wall,
        deep: s.switch_from() - switch_wall - STEM - 2.1,
        nut: s.nut(),
        magnets: if s.magnets { s.magnet_spots() } else { Vec::new() },
        hook: s.hook(),
        stem: stem_end(s),
        arms: arms(s),
        tube: s.tubed().then(|| [s.tube_outer / 2.0, s.tube_inner / 2.0, tube_foot(s), tube_foot(s) + s.tube_length]),
        bay: battery.then_some(bay),
        usb: (!battery).then(|| [front - SKIN, s.usb_bench()]),
    }
}

/// The smallest shade whose base still holds the electronics.
pub fn least_half(s: &Spec) -> f64 {
    if s.cornered() {
        return corner::least_half(s);
    }
    let play = 1.5;
    // The switch's body and wires need the depth in front of the stem.
    let deep = STEM + 2.5 + s.switch_deep() + FLOOR;
    // A wide one needs a side it fits on.
    let switch = if s.round() { deep } else { deep.max((s.switch_room()[0] / 2.0 + 3.0) / s.half_angle().tan()) };
    if s.power == Power::UsbC {
        return switch.max(42.0) + play;
    }
    let (x, y) = (s.bay()[0] / 2.0 + BAY_WALL, BAY_FROM + s.bay()[1] + 2.0 * BAY_WALL);
    let need = if s.round() {
        x.hypot(y)
    } else {
        (0..s.sides)
            .map(|k| -FRAC_PI_2 + f64::from(k) * TAU / f64::from(s.sides))
            .flat_map(|a| [x, -x].map(|x| x * a.cos() + y * a.sin()))
            .fold(0.0, f64::max)
    };
    // The holes for the wall screws sit beside the battery box.
    need.max(switch).max(s.bay()[0] / 2.0 + BAY_WALL + 14.5) + play
}

pub(crate) fn lift(s: Solid, z: f64) -> Solid {
    s.translate(Vec3::new(0.0, 0.0, z))
}

pub(crate) fn cuboid(lo: [f64; 3], hi: [f64; 3]) -> Solid {
    Solid::cube(Vec3::new(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]), false).translate(Vec3::new(lo[0], lo[1], lo[2]))
}

/// Round body from z0 to z1 at (x, y).
pub(crate) fn rod(at: [f64; 2], z0: f64, z1: f64, r0: f64, r1: f64) -> Solid {
    Solid::cylinder(z1 - z0, r0, r1, SEG).translate(Vec3::new(at[0], at[1], z0))
}

fn tube(z0: f64, z1: f64, outer: f64, inner: f64) -> Solid {
    rod([0.0; 2], z0, z1, outer, outer) - rod([0.0; 2], z0 - 1.0, z1 + 1.0, inner, inner)
}

/// Built as if it faced +x, then turned to `angle`.
pub(crate) fn towards(s: Solid, angle: f64) -> Solid {
    s.rotate(0.0, 0.0, angle.to_degrees())
}

/// A lying cylinder along x.
pub(crate) fn bore(x0: f64, x1: f64, z: f64, r: f64) -> Solid {
    Solid::cylinder(x1 - x0, r, r, SEG).rotate(0.0, 90.0, 0.0).translate(Vec3::new(x0, 0.0, z))
}

/// What the switch goes through, in the wall towards +x.
pub(crate) fn switch_hole(s: &Spec, x0: f64, x1: f64) -> Solid {
    let (z, play) = (s.switch_z(), s.clearance);
    if !s.slotted() {
        return bore(x0, x1, z, (s.switch_hole + play) / 2.0);
    }
    let [w, h] = [s.slot_width, s.slot_height].map(|v| (v + play) / 2.0);
    cuboid([x0, -w, z - h], [x1, w, z + h])
}

pub(crate) fn all(parts: Vec<Solid>) -> Solid {
    Solid::batch_boolean(&parts, OpType::Add)
}

/// Top face down on the bed.
const FLIP: [[f64; 4]; 3] = [[1.0, 0.0, 0.0, 0.0], [0.0, -1.0, 0.0, 0.0], [0.0, 0.0, -1.0, 0.0]];

fn part(name: &str, file: &str, group: Group, solid: Solid, turn: [[f64; 4]; 3]) -> Part {
    Part { name: name.into(), file: file.into(), group, count: 1, mesh: TriMesh::from_solid(&solid), turn, inside: None }
}

/// The base; `picture` is only needed for a cover that shows its part of it.
pub fn build(s: &Spec, picture: &Picture) -> Vec<Part> {
    let named = |name: &str, side: &str| {
        let name = format!("{name}{side}");
        let file = name.to_lowercase().replace(' ', "-");
        (name, file)
    };
    // A corner lamp has a half for each wall.
    let sides: &[(&str, f64)] = if s.cornered() { &[(" left", -1.0), (" right", 1.0)] } else { &[("", 0.0)] };
    let mut parts = Vec::new();
    for &(side, way) in sides {
        let (solid, turn) = if s.cornered() { (corner::tray(s, way), corner::on_bed(way, false)) } else { (tray(s), IDENTITY) };
        let (name, file) = named("Base", side);
        parts.push(part(&name, &file, Group::Base, solid, turn));
    }
    let shown = pictured(s, picture);
    for &(side, way) in sides {
        let (lid, turn) = if s.cornered() { (corner::cover(s, way), corner::on_bed(way, true)) } else { (cover(s), FLIP) };
        let placed = |f: &Solid| if s.cornered() { corner::fold(f, way) } else { f.clone() };
        let (name, file) = named("Cover", side);
        let Some((room, raised)) = &shown else {
            parts.push(part(&name, &file, Group::Cover, lid, turn));
            continue;
        };
        let room = placed(room);
        let inlay = raised.as_ref().map_or_else(|| lid.intersection(&room), placed);
        let lid = part(&name, &file, Group::Cover, lid - room, turn);
        let (name, file) = named("Cover picture", side);
        let mut inlay = part(&name, &file, Group::Base, inlay, turn);
        inlay.inside = (s.cover_picture == CoverPicture::Inlay).then(|| lid.laid().bbox().0);
        parts.push(lid);
        if !inlay.mesh.triangles.is_empty() {
            parts.push(inlay);
        }
    }
    let mut light = light(s);
    if s.pictured_cap()
        && let Some(cap) = light.pop()
    {
        light.extend(pictured_cap(s, picture, cap));
    }
    parts.extend(light.into_iter().map(|(p, _)| p));
    parts
}

/// Parts of the shade that do not depend on the picture.
pub fn build_shade_extras(s: &Spec) -> Vec<Part> {
    let mut parts = Vec::new();
    if s.magnets && s.cornered() {
        for (side, way) in [("left", -1.0), ("right", 1.0)] {
            let turn = corner::on_bed(way, !s.frame_tabs);
            parts.push(part(&format!("Magnet frame {side}"), &format!("magnet-frame-{side}"), Group::Shade, corner::frame(s, way), turn));
        }
    } else if s.magnets {
        parts.push(part("Magnet frame", "magnet-frame", Group::Shade, frame(s), if s.frame_tabs { IDENTITY } else { FLIP }));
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
    let seat = s.switch_room()[0] / 2.0 + 0.8;
    let sag = if s.round() { b - (b * b - seat * seat).sqrt() } else { 0.0 };
    if s.round() {
        let block = cuboid([b - FLOOR - sag, -seat, FLOOR - 0.1], [b, seat, top]);
        add.push(towards(block, a).intersection(&s.slab(b, 0.0, top)));
        cut.push(towards(cuboid([b - sag, -seat, z - s.switch_face()[1] / 2.0 - 0.6], [b + 2.0, seat, top + 1.0]), a));
    }
    cut.push(towards(switch_hole(s, b - FLOOR - sag - 2.0, b + 2.0), a));

    // Two holes to hang it on screws: in at the bottom, held at the top.
    let [x, _] = s.hook();
    for x in [-x, x] {
        cut.push(rod([x, 0.0], -1.0, FLOOR + 1.0, 4.3, 4.3));
        cut.push(cuboid([x - 2.1, 0.0, -1.0], [x + 2.1, 8.0, FLOOR + 1.0]));
        cut.push(rod([x, 8.0], -1.0, FLOOR + 1.0, 2.1, 2.1));
    }

    match s.power {
        Power::Battery => {
            let (x, y0, y1) = (s.bay()[0] / 2.0, BAY_FROM + BAY_WALL, BAY_FROM + BAY_WALL + s.bay()[1]);
            add.push(cuboid([-x - BAY_WALL, y0 - BAY_WALL, 0.0], [x + BAY_WALL, y1 + BAY_WALL, s.bay()[2] + BAY_WALL]));
            cut.push(cuboid([-x, y0, -1.0], [x, y1, s.bay()[2]]));
            // The holder's wires.
            cut.push(cuboid([x - 7.0, y0 - BAY_WALL - 1.0, s.bay()[2] - 4.0], [x - 2.0, y0 + 0.1, s.bay()[2] + BAY_WALL + 1.0]));
        }
        Power::UsbC => {
            let w = s.usb_half();
            let sag = if s.round() { b - (b * b - w * w).sqrt() } else { 0.0 };
            let (seat, room) = usb_seat(s, b - SKIN - sag, FLOOR - 0.1);
            add.push(seat);
            cut.push(room);
        }
    }
    all(add) - all(cut)
}

/// What holds a USB-C socket at the bottom, its front at `face`, and what is cut out for it.
pub(crate) fn usb_seat(s: &Spec, face: f64, floor: f64) -> (Solid, Solid) {
    let (w, z, mid) = (s.usb_half(), s.usb_bench(), s.usb_z());
    let inner = w - RAIL;
    let back = face - s.usb_deep();
    let hole = |x: f64, half: f64, high: f64| cuboid([x, -half, mid - high], [face + 30.0, half, mid + high]);
    let (seat, room) = if s.usb_mount == UsbMount::Board {
        // A bench between two rails, glued down against the wall. The wall stops the board; the plug's
        // body goes in as far as it can.
        let rail = |y: f64| cuboid([back, y - RAIL / 2.0, floor], [face - 0.5, y + RAIL / 2.0, z + 2.5]);
        let bench = cuboid([back, -w, floor], [face, w, z]);
        let legs = (inner - 1.0).min(6.0);
        (
            vec![bench, rail(w - RAIL / 2.0), rail(RAIL / 2.0 - w)],
            vec![
                cuboid([back, -inner, z], [face, inner, z + 9.0]),
                // Under the board there are solder joints: of the socket's legs in the middle, of the pins at the back.
                cuboid([back, -legs, z - 1.5], [face, legs, z + 1.0]),
                cuboid([back, -inner, z - 1.5], [face - s.usb_length + 4.0, inner, z + 1.0]),
                hole(face - 1.0, 5.0, 2.1),
                hole(face + 0.8, PLUG[0], PLUG[1]),
            ],
        )
    } else {
        // A slot that is open on top. Only the plate's ends touch it, where its screw holes are.
        let rear = face - s.usb_thickness - s.clearance;
        let free = (s.usb_width / 2.0 - 2.2).max(4.8);
        let block = cuboid([rear - 2.0, -w, floor], [face, w, z + s.usb_height]);
        (
            vec![block],
            vec![
                cuboid([rear, -inner, z], [face, inner, 200.0]),
                cuboid([back, -free, z], [face, free, 200.0]),
                hole(face - 1.0, PLUG[0], PLUG[1]),
                // The socket stands out a little: it has to pass the wall on its way down.
                cuboid([face - 1.0, -5.0, mid], [face + 30.0, 5.0, 200.0]),
            ],
        )
    };
    (towards(all(seat), -FRAC_PI_2), towards(all(room), -FRAC_PI_2))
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
    cut.push(towards(gap(s.switch_room()[0] / 2.0 + 1.5), s.switch_angle()));
    if s.power == Power::UsbC {
        cut.push(towards(gap(s.usb_half() + 1.5), -FRAC_PI_2));
    }
    all(vec![s.slab(b, top - COVER, top), lip]) - all(cut)
}

/// The part of the picture behind the lamp, as large as on the wall and in its place there: the
/// room it takes in the cover and, if it is glued in and stands out, the picture itself.
fn pictured(s: &Spec, picture: &Picture) -> Option<(Solid, Option<Solid>)> {
    if !s.pictured_cover() || picture.ink.is_empty() {
        return None;
    }
    let glued = s.cover_picture == CoverPicture::Glued;
    // What is glued keeps clear of the magnet frame and the stem; a flush picture runs on under them.
    let gap = if glued { 0.3 } else { -0.5 };
    let (edge, spots) = if s.magnets { (s.half - 0.1 - FRAME - gap, s.magnet_spots()) } else { (s.base_half() - 1.2, vec![]) };
    let boss = (s.magnet_d + s.clearance) / 2.0 + BOSS + gap;
    let free = |x: f64, y: f64| {
        let holes = spots.iter().map(|m| (x - m[0]).hypot(y - m[1]) - boss).fold(f64::INFINITY, f64::min);
        (edge - s.apothem(x, y)).min(x.hypot(y) - STEM - s.clearance - gap).min(holes)
    };
    let top = s.base_height();
    let f = inked(s, picture, edge / s.half_angle().cos(), if glued { 4.0 } else { 1.2 }, |x, y| s.seen(x, y), free);
    if glued {
        Some((f.block(0.0, top - SUNK, top + 1.0)?, Some(f.block(-s.clearance, top - SUNK, top + SUNK)?)))
    } else {
        Some((f.block(0.0, top - s.cover_depth * s.wide(), top + 1.0)?, None))
    }
}

/// The cap in the cover's colour and its piece of the picture, as the cover shows its own.
fn pictured_cap(s: &Spec, picture: &Picture, (cap, solid): (Part, Solid)) -> Vec<(Part, Solid)> {
    let (top, edge) = (cap.mesh.bbox().1[2], cap.mesh.bbox().1[0].hypot(1.0));
    // In a corner the viewer's eye is known, and the cap is that much closer to it than the fold.
    let k = if s.cornered() { s.viewer / (s.viewer - top) } else { 1.0 };
    let room = inked(s, picture, edge, 1.2, |x, y| [x * k, y * k], |x, y| edge - x.hypot(y)).block(0.0, top - s.cover_depth.min(CAP), top + 1.0);
    let Some(room) = room else { return vec![(Part { group: Group::Cover, ..cap }, solid)] };
    let inlay = solid.intersection(&room);
    let solid = solid - room;
    let cap = part(&cap.name, &cap.file, Group::Cover, solid.clone(), FLIP);
    let mut shown = part("Cap picture", "cap-picture", Group::Base, inlay.clone(), FLIP);
    shown.inside = Some(cap.laid().bbox().0);
    let mut both = vec![(cap, solid)];
    if !shown.mesh.triangles.is_empty() {
        both.push((shown, inlay));
    }
    both
}

/// A piece of the picture, ready to print flat.
struct Inked {
    f: Field,
    span: f64,
}

impl Inked {
    /// As a block between two heights, grown by `by`.
    fn block(&self, by: f64, z0: f64, z1: f64) -> Option<Solid> {
        let f = if by == 0.0 { outlines(&self.f) } else { outlines(&self.f.grown(by)) };
        let flat: Vec<Vec<Vec2>> = f.iter().map(|l| l.iter().map(|p| Vec2::new(p[0] - self.span, p[1] - self.span)).collect()).collect();
        (!flat.is_empty()).then(|| lift(Solid::extrude(&flat, z1 - z0, 0, 0.0, Vec2::new(1.0, 1.0)), z0))
    }
}

/// The picture within `edge` of the axis, where `free` (mm to the next limit) lets it be. `seen`: where on the
/// wall the viewer sees a point. Bits under `crumb` mm2 go.
fn inked(s: &Spec, picture: &Picture, edge: f64, crumb: f64, seen: impl Fn(f64, f64) -> [f64; 2], free: impl Fn(f64, f64) -> f64) -> Inked {
    // Finer than a nozzle draws is only slower.
    let cell = s.cell.max(0.25);
    let span = edge + 2.0 * cell;
    let n = (2.0 * span / cell).round() as usize;
    let d = 2.0 * span / n as f64;
    let nodes = || (0..(n + 1) * (n + 1)).map(|i| ((i % (n + 1)) as f64 * d - span, (i / (n + 1)) as f64 * d - span));
    let ready = picture.prepared(&s.placement);
    let v = nodes().map(|(x, y)| seen(x, y)).map(|[x, y]| ready.wanted(&s.placement, 0.0, x, y) as f32).collect();
    let mut f = Field { w: n + 1, h: n + 1, dx: d, dy: d, v, wraps: false };
    f.thicken(s.min_width);
    // Gaps too narrow to print are filled, then whatever the edges cut too thin goes.
    f = f.grown(s.min_width / 2.0).grown(-s.min_width / 2.0);
    for (v, (x, y)) in f.v.iter_mut().zip(nodes()) {
        *v = v.min((0.5 + free(x, y) / d).clamp(0.0, 1.0) as f32);
    }
    f = f.grown(-s.min_width / 3.0).grown(s.min_width / 3.0);
    f.tie(|_| false, crumb, None);
    Inked { f, span }
}

/// What the glue tabs are cut from: all the way round, with a chamfer inside where they stand on
/// the frame. `body` is a solid with its sides at `from` below and at `to` above.
pub(crate) fn tab_wall(s: &Spec, z0: f64, z1: f64, body: impl Fn(f64, f64, f64, f64) -> Solid) -> Solid {
    let (outer, top) = (s.half - 0.1, z1 + s.tab_height);
    let inner = outer - s.tab_thickness;
    let wall = body(outer, outer, z0, top) - body(inner, inner, z0 - 1.0, top + 1.0);
    // It takes what the tab leaves of the frame's width: further in lies the cover's picture.
    let c = (FRAME - s.tab_thickness - 0.2).min(s.tab_height);
    if c < 0.2 {
        return wall;
    }
    let (low, high) = (z1 - 0.1, z1 + c);
    wall + (body(inner + 0.1, inner + 0.1, low, high) - body(inner - c - 0.1, inner, low, high))
}

/// Glued into the shade; its magnets meet those in the cover.
fn frame(s: &Spec) -> Solid {
    let (z0, z1) = (s.base_height(), s.base_height() + s.frame_height());
    let outer = s.half - 0.1;
    let mut add = vec![s.slab(outer, z0, z1) - s.slab(outer - FRAME, z0 - 1.0, z1 + 1.0)];
    let mut cut = Vec::new();
    let r = (s.magnet_d + s.clearance) / 2.0;
    for at in s.magnet_spots() {
        add.push(rod(at, z0, z1, r + BOSS, r + BOSS).intersection(&s.slab(outer, z0, z1)));
        cut.push(rod(at, z0 - 1.0, z0 + s.magnet_h + 0.2, r, r));
    }
    if s.frame_tabs {
        // One in the middle of each side, or between the magnets.
        let n = if s.round() { 4 } else { s.sides };
        let (w, top) = (s.tab_width / 2.0, z1 + s.tab_height);
        let wall = tab_wall(s, z0, z1, |from, to, z0, z1| {
            lift(Solid::extrude(&vec![s.outline(from)], z1 - z0, 0, 0.0, Vec2::new(to / from, to / from)), z0)
        });
        let tabs = (0..n).map(|k| {
            towards(cuboid([0.0, -w, z0], [2.0 * s.half, w, top]), -FRAC_PI_2 + f64::from(k) / f64::from(n) * TAU)
        });
        add.push(wall.intersection(&all(tabs.collect())));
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
    let [r, up] = s.switch_face().map(|v| v / 2.0 + 0.9);
    let straight = if s.slotted() { z + up } else { z };
    let mut cut = vec![towards(cuboid([d - 3.0, -r, -1.0], [d + t + 3.0, r, straight]), s.switch_angle())];
    if !s.slotted() {
        cut.push(towards(bore(d - 3.0, d + t + 3.0, z, r), s.switch_angle()));
    }
    if s.power == Power::UsbC {
        cut.push(towards(bore(d - 3.0, d + t + 3.0, s.usb_z(), 7.0), -FRAC_PI_2));
        cut.push(towards(cuboid([d - 3.0, -7.0, -1.0], [d + t + 3.0, 7.0, s.usb_z()]), -FRAC_PI_2));
    }
    body - all(cut)
}

/// Height of the stem's upper end.
fn stem_end(s: &Spec) -> f64 {
    match s.mode {
        Mode::Ceiling if s.star() => s.led_height - STAR_BACK - 6.9,
        Mode::Ceiling => s.led_height - 4.5,
        _ if s.tubed() => tube_foot(s) - 2.4,
        _ => s.led_height + 1.0 - WINDOW - 2.4,
    }
}

/// Lower end of the clear tube; its upper one is held from just above the light.
fn tube_foot(s: &Spec) -> f64 {
    s.led_height + 1.0 + GRIP - s.tube_length
}

/// Height of the plug's rim, which lies on the tube's edge: as thick as the tube's wall, but
/// printable.
fn tube_rim(s: &Spec) -> f64 {
    ((s.tube_outer - s.tube_inner) / 2.0).max(1.0)
}

/// Outside of what the tube's ends sit in.
fn tube_socket(s: &Spec) -> f64 {
    (s.tube_outer + s.clearance) / 2.0 + 1.6
}

/// From the foot's lower end to the tube's; it widens by 45 degrees at most.
fn tube_sleeve(s: &Spec) -> f64 {
    8.4f64.max(tube_socket(s) - 5.7)
}

/// The shortest tube whose foot stays out of the picture's light, and the longest there is room for.
pub fn tube_range(s: &Spec) -> [f64; 2] {
    let shade = (tube_socket(s) + 1.0) * (s.led_height - s.strip()) / s.half;
    // In a corner the cover rises to both sides, and its halves come in 4 mm above their place.
    let rise = if s.cornered() { 10.7 } else { 0.0 };
    let room = s.led_height + 1.0 + GRIP - s.base_height() - 1.0 - rise - tube_sleeve(s);
    let least = (2.0 * GRIP + 1.0 + shade).ceil();
    [least, room.floor().max(least)]
}

/// Towards corners, where what carries the LED matters least.
fn arms(s: &Spec) -> f64 {
    if s.round() { PI / 4.0 } else { FRAC_PI_2 - s.half_angle() + s.turned() }
}

/// From a star LED's chip back to the front of its board, and to the board's back.
const STAR_FRONT: f64 = 3.0;
const STAR_BACK: f64 = 4.6;

/// The stem's wires come out at the front of its foot, down a ramp: the bore is filled below an arc
/// that starts along its back and ends at the window's lower edge.
fn stem(s: &Spec, foot: f64, end: f64) -> Solid {
    let (low, top) = (foot + 9.5, foot + 25.5);
    // A corner's cover lies lower.
    let window = cuboid([-2.0, -STEM - 1.0, foot], [2.0, 0.0, foot + if s.cornered() { 16.0 } else { 19.0 }]);
    let (wide, high) = (STEM + STEM_BORE, top - low);
    let r = (wide * wide + high * high) / (2.0 * wide);
    let arc = Solid::cylinder(2.0 * STEM, r, r, 4 * SEG).rotate(0.0, 90.0, 0.0).translate(Vec3::new(-STEM, STEM_BORE - r, top));
    let ramp = cuboid([-STEM, -STEM - 2.0, foot - 2.0], [STEM, STEM, top]) - arc;
    rod([0.0; 2], foot, end, STEM, STEM) - (rod([0.0; 2], foot - 1.0, end + 1.0, STEM_BORE, STEM_BORE) + window - ramp)
}

/// Stem and holder: the LED's chip ends up on the axis at the light's height. The cap, if there is one, comes last.
fn light(s: &Spec) -> Vec<(Part, Solid)> {
    let part = |name: &str, file: &str, group: Group, solid: Solid, turn: [[f64; 4]; 3]| (part(name, file, group, solid.clone(), turn), solid);
    let h = s.led_height;
    let up = s.mode == Mode::Ceiling;
    let end = stem_end(s);
    let foot = s.foot();
    let stem = stem(s, foot, end);
    let fit = STEM + s.clearance / 2.0;
    let led = (s.led_d + s.clearance) / 2.0;
    let mut parts = vec![part("Stem", "stem", Group::Base, stem, IDENTITY)];
    let sleeve = |top: f64| {
        rod([0.0; 2], end - 6.0, top, 6.7, 6.7) - all(vec![rod([0.0; 2], end - 7.0, end, fit, fit), rod([0.0; 2], end - 1.0, top + 1.0, STEM_BORE, STEM_BORE)])
    };
    // A star lies in a pocket on a narrow ledge, which leaves room for its solder joints.
    let pocket = (STAR + s.clearance) / 2.0;
    let round_star = |from: f64, top: f64| rod([0.0; 2], from - 3.0, top + 1.0, 9.0, 9.0) + rod([0.0; 2], from, top + 1.0, pocket, pocket);
    if up && s.star() {
        // Its wires go round the board's edge through two of its notches, then down into the stem.
        let back = h - STAR_BACK;
        let groove = |a: f64| towards(cuboid([5.0, -1.6, back - 2.5], [pocket, 1.6, back + 1.0]), a);
        let seat = all(vec![rod([0.0; 2], end - 6.0, back - 7.5, 6.7, 6.7), rod([0.0; 2], back - 7.5, back - 2.5, 6.7, 11.7), rod([0.0; 2], back - 2.5, back + 3.0, 11.7, 11.7)])
            - all(vec![
                rod([0.0; 2], end - 7.0, end, fit, fit),
                rod([0.0; 2], end, end + 1.9, fit, STEM_BORE),
                rod([0.0; 2], end + 1.0, back - 4.9, STEM_BORE, STEM_BORE),
                rod([0.0; 2], back - 5.0, back, STEM_BORE, 8.2),
                rod([0.0; 2], back, back + 4.0, pocket, pocket),
                groove(0.0),
                groove(PI),
            ]);
        parts.push(part("LED seat", "led-seat", Group::Base, seat, IDENTITY));
        return parts;
    }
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
    if s.tubed() {
        let (foot, socket) = (tube_foot(s), tube_socket(s));
        let (low, hold) = (foot - tube_sleeve(s), (s.tube_outer + s.clearance) / 2.0);
        let seat = all(vec![rod([0.0; 2], low, foot, 6.7, 6.7), rod([0.0; 2], foot - (socket - 6.7), foot, 6.7, socket), rod([0.0; 2], foot, foot + GRIP, socket, socket)])
            - all(vec![
                rod([0.0; 2], low - 1.0, end, fit, fit),
                rod([0.0; 2], end, end + 1.9, fit, STEM_BORE),
                rod([0.0; 2], end + 1.0, foot + 1.0, STEM_BORE, STEM_BORE),
                rod([0.0; 2], foot, foot + GRIP + 1.0, hold, hold),
            ]);
        // The plug hangs loosely in the tube: its rim lies on the tube's edge and is glued there.
        let r = (s.tube_inner - s.clearance) / 2.0 - 0.25;
        let edge = h + 1.0 + GRIP;
        let top = edge + tube_rim(s);
        let turn = arms(s);
        let body = rod([0.0; 2], h + 1.0, edge, r, r) + rod([0.0; 2], edge, top, s.tube_outer / 2.0, s.tube_outer / 2.0);
        let lid = |high: f64| rod([0.0; 2], h + 1.0, high, socket, socket) - rod([0.0; 2], h, top, hold, hold);
        let (plug, cap) = if s.star() {
            (body - all(vec![round_star(h + STAR_FRONT, top), star_groove(h, r + 1.0, turn), star_groove(h, r + 1.0, turn + PI)]),
             lid(top + CAP) + star_press(s, top))
        } else {
            // It prints rim down: the well over the LED narrows by 45 degrees at most. The legs go
            // out through its slots and down through the notches at their ends.
            let flange = s.led_d / 2.0 + 0.65;
            let slot = |a: f64| towards(cuboid([0.0, -0.9, h + 3.0], [r + 0.3, 0.9, top + 1.0]) + cuboid([r - 1.65, -0.9, h], [r + 0.3, 0.9, top + 1.0]), a);
            let well = rod([0.0; 2], h + 3.0, top, flange, (flange + top - h - 3.0).min(r - 1.2)) + rod([0.0; 2], h, h + 4.0, led, led);
            (body - all(vec![well, slot(turn), slot(turn + PI)]), lid(top + 2.6 + CAP) - rod([0.0; 2], h, top + 2.6, s.tube_inner / 2.0, s.tube_inner / 2.0))
        };
        parts.push(part("Tube foot", "tube-foot", Group::Base, seat, IDENTITY));
        parts.push(part("LED plug", "led-plug", Group::Base, plug, FLIP));
        parts.push(part("Cap", "cap", Group::Base, cap, FLIP));
        return parts;
    }
    // Two thin blades carry the LED head down, towards corners, where they matter least. They keep
    // away from the LED: the further off, the narrower the strip they dim. Slopes print unsupported.
    let turn = arms(s);
    let across = |lo: [f64; 3], hi: [f64; 3]| towards(cuboid(lo, hi), turn) + towards(cuboid(lo, hi), turn + PI);
    let blade = |a: f64| {
        let hat = vec![[5.6, -17.0], [6.6, -17.0], [15.0, -8.6], [15.0, 4.2], [12.0, 4.2], [12.0, -8.2], [5.6, -14.6]];
        // A star is wider, and heavier: its plate rests on a shoulder.
        let star = vec![[5.6, -17.0], [6.6, -17.0], [16.0, -7.6], [16.0, 4.2], [14.0, 4.2], [14.0, 1.0], [13.0, 1.0], [13.0, -7.2], [5.6, -14.6]];
        let flat = if s.star() { star } else { hat }.iter().map(|p| Vec2::new(p[0], p[1])).collect();
        let solid = Solid::extrude(&vec![flat], 1.2, 0, 0.0, Vec2::new(1.0, 1.0));
        towards(solid.rotate(90.0, 0.0, 0.0).translate(Vec3::new(0.0, 0.6, h)), a)
    };
    let cone = rod([0.0; 2], end, end + 1.9, fit, STEM_BORE);
    let cage = all(vec![sleeve(end + 2.4) - cone, blade(turn), blade(turn + PI)]);
    parts.push(part("Light cage", "light-cage", Group::Base, cage, IDENTITY));
    if s.star() {
        let edge = h + 8.0;
        let plate = rod([0.0; 2], h + 1.0, edge, 11.7, 11.7) + across([0.0, -2.6, h + 1.0], [18.0, 2.6, h + 4.6])
            - all(vec![round_star(h + STAR_FRONT, edge), star_groove(h, 13.0, turn), star_groove(h, 13.0, turn + PI), across([13.9, -0.7, h], [16.1, 0.7, h + 5.0])]);
        parts.push(part("LED plate", "led-plate", Group::Base, plate, IDENTITY));
        let cap = rod([0.0; 2], edge, edge + CAP, 11.7, 11.7) + star_press(s, edge);
        parts.push(part("Cap", "cap", Group::Base, cap, FLIP));
        return parts;
    }
    let plate = rod([0.0; 2], h + 1.0, h + 3.0, 7.2, 7.2) + across([0.0, -2.6, h + 1.0], [17.0, 2.6, h + 3.0])
        - rod([0.0; 2], h, h + 4.0, led, led)
        - across([11.9, -0.7, h], [15.1, 0.7, h + 4.0]);
    // The LED's legs leave through the notches, over the arms and down along the blades.
    let cap = rod([0.0; 2], h + 1.0, h + 9.4 + CAP, 8.8, 8.8)
        - rod([0.0; 2], h, h + 9.4, 7.2 + s.clearance, 7.2 + s.clearance)
        - across([0.0, -2.6 - s.clearance, h], [10.0, 2.6 + s.clearance, h + 4.4]);
    parts.push(part("LED plate", "led-plate", Group::Base, plate, IDENTITY));
    parts.push(part("Cap", "cap", Group::Base, cap, FLIP));
    parts
}

/// A wire's way out from the front of a star in its pocket, `h` being the chip's height.
fn star_groove(h: f64, to: f64, a: f64) -> Solid {
    towards(cuboid([7.0, -1.3, h], [to, 1.3, h + STAR_FRONT]), a)
}

/// The cap's ring that keeps a star in its pocket, down from the pocket's edge.
fn star_press(s: &Spec, edge: f64) -> Solid {
    let r = (STAR - s.clearance) / 2.0;
    tube(s.led_height + STAR_BACK + 0.2, edge + 0.1, r, r - 1.6)
}

/// Play each group of holes in the test print is made with; one dot more per step.
pub const TEST_PLAY: [f64; 4] = [0.0, 0.1, 0.2, 0.3];
/// Widths of the bars in the test print's window.
pub const TEST_BARS: [f64; 5] = [0.4, 0.6, 0.8, 1.0, 1.4];

/// Room for a sign on the test print.
const SIGN: f64 = 13.0;

/// A groove for a sign, 0.6 mm deep in what ends at z = 0.
fn groove(lo: [f64; 2], hi: [f64; 2]) -> Solid {
    cuboid([lo[0], lo[1], -0.6], [hi[0], hi[1], 1.0])
}

fn groove_ring(at: [f64; 2], outer: f64, inner: f64) -> Solid {
    rod(at, -0.6, 1.0, outer, outer) - rod(at, -1.0, 2.0, inner, inner)
}

fn power_sign() -> Vec<Solid> {
    vec![groove_ring([0.0; 2], 4.2, 3.0) - groove([-1.7, 0.0], [1.7, 5.0]).translate(Vec3::new(0.0, 0.0, -0.4)), groove([-0.6, 0.6], [0.6, 5.0])]
}

/// A horseshoe with its two poles set off.
fn magnet_sign() -> Vec<Solid> {
    let mut l = vec![groove_ring([0.0, 0.6], 4.4, 2.0) - cuboid([-5.0, -5.0, -1.0], [5.0, 0.6, 2.0])];
    for x in [-4.4, 2.0] {
        l.push(groove([x, -1.6], [x + 2.4, 0.7]));
        l.push(groove([x, -4.6], [x + 2.4, -2.5]));
    }
    l
}

/// A bulb, lit.
fn bulb_sign() -> Vec<Solid> {
    let mut l = vec![rod([0.0, 0.6], -0.6, 1.0, 2.6, 2.6), groove([-1.4, -2.9], [1.4, -1.0]), groove([-1.4, -4.7], [1.4, -3.7])];
    for k in 0..5 {
        let ray = cuboid([3.5, -0.5, -0.6], [5.0, 0.5, 1.0]);
        l.push(towards(ray, f64::from(k) * PI / 4.0).translate(Vec3::new(0.0, 0.6, 0.0)));
    }
    l
}

/// A small plate to find out which play and which bridge width this printer needs.
pub fn test_print(s: &Spec) -> Part {
    let led = if s.star() { STAR } else { s.led_d };
    let switch = if s.slotted() { [s.slot_width, s.slot_height] } else { [s.switch_hole; 2] };
    let pitch = (switch[0].max(led) + 5.0).max(16.0);
    let w = (SIGN + pitch * 4.0 + 2.0).max(78.0);
    // A row each for switch, magnet and LED, as high as its holes or its sign.
    let mut y = 2.0;
    let mut row = |hole: f64| {
        let high = hole.max(SIGN - 3.0) + 2.0;
        y += high;
        y - high / 2.0
    };
    let rows = [(switch[1], row(switch[1])), (s.magnet_d, row(s.magnet_d)), (led, row(led))];
    let (dots, row3) = (y + 1.5, y + 4.0);
    let deep = row3 + 18.0;
    let carved = |sign: Vec<Solid>, y: f64| all(sign).translate(Vec3::new(1.5 + SIGN / 2.0, y, COVER));
    let mut cut = vec![carved(power_sign(), rows[0].1), carved(magnet_sign(), rows[1].1), carved(bulb_sign(), rows[2].1)];
    for (k, play) in TEST_PLAY.iter().enumerate() {
        let x = SIGN + (k as f64 + 0.5) * pitch;
        for (i, (d, y)) in rows.into_iter().enumerate() {
            // Only the magnet's hole has a floor, as in the lamp.
            let from = if i == 1 { COVER - s.magnet_h - 0.2 } else { -1.0 };
            let r = (d + play) / 2.0;
            cut.push(if i == 0 && s.slotted() {
                let w = (switch[0] + play) / 2.0;
                cuboid([x - w, y - r, from], [x + w, y + r, COVER + 1.0])
            } else {
                rod([x, y], from, COVER + 1.0, r, r)
            });
        }
        for d in 0..=k {
            let x = x + (d as f64 - k as f64 / 2.0) * 2.2;
            cut.push(rod([x, dots], COVER - 0.6, COVER + 1.0, 0.7, 0.7));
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
