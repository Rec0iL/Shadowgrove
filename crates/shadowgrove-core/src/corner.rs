//! The base of a corner lamp: two halves, one flat on each wall, that meet in the fold.
//!
//! `way` is -1 for the left wall and 1 for the right one. Whatever carries the shade is built over
//! one flat wall and folded; round things are built where they are, or lying on their wall.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, SQRT_2, TAU};

use manifold_rust::linalg::{Mat3x4, Vec2, Vec3};
use manifold_rust::manifold::Manifold as Solid;

use crate::base::{BAY, BAY_TOP, BAY_WALL, BOSS, FRAME, STEM, all, bore, cuboid, lift, rod, tab_wall, towards};
use crate::spec::{COVER, FLOOR, Power, Spec};

/// The stem stands this far out of the fold, where there is room for it.
pub const FOOT: f64 = 9.0;
/// Up to here its seat holds it.
const SEAT: f64 = FOOT + 8.0;
/// Thickness of the wall each half has along the fold; the two are glued together.
const MITRE: f64 = 2.4;
/// Pegs that keep the halves in line: how far from the middle, and how far out of the fold.
const PEGS: [f64; 2] = [24.0, 36.0];
const PEG_Z: f64 = 14.0;
/// The USB-C board lies across the fold: height of its bench, half the room it takes, its depth.
pub const USB_BENCH: f64 = 15.0;
const USB_SIDE: f64 = 12.0;
const USB_DEEP: f64 = 19.0;
/// From the fold to the battery holder, along the wall: its box stays clear of the stem.
pub const BAY_IN: f64 = BAY_TOP + SQRT_2 * (STEM + 0.4) + BAY_WALL;

impl Spec {
    /// The base's lower and upper tip are cut flat for what sits in them: how far out that is.
    pub(crate) fn tips(&self) -> [f64; 2] {
        let out = self.base_half() * SQRT_2;
        let button = out - self.button_side();
        if self.power == Power::Battery { [button, out] } else { [out - USB_SIDE, button] }
    }

    /// Half the width the button needs in its tip.
    fn button_side(&self) -> f64 {
        (self.switch_head / 2.0 + 0.8).max(self.nut() / 2.0 + 1.8)
    }

    /// Room the button and its wires need behind its wall.
    pub(crate) fn button_deep(&self) -> f64 {
        self.switch_hole * 1.9 + 10.0
    }
}

pub fn least_half(s: &Spec) -> f64 {
    let button = s.button_side() + FLOOR + s.button_deep() + STEM + 2.6;
    let power = if s.power == Power::Battery {
        (BAY_IN + BAY[1] + BAY_WALL) / SQRT_2 + BAY[0] / 2.0 + BAY_WALL
    } else {
        USB_SIDE + USB_DEEP + PEGS[1] + 3.0
    };
    button.max(power) / SQRT_2 + 1.5
}

/// One wall's half of something built over a flat wall, folded up with it.
pub fn fold(s: &Solid, way: f64) -> Solid {
    let half = cuboid([way.min(0.0) * 900.0, -900.0, -900.0], [way.max(0.0) * 900.0, 900.0, 900.0]);
    s.intersection(&half).transform(&Mat3x4::from_cols(
        Vec3::new(1.0, 0.0, way),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(0.0, 0.0, 0.0),
    ))
}

/// Built on the floor, laid on its wall: x runs along the wall, on the left one to minus.
fn on_wall(s: Solid, way: f64) -> Solid {
    s.rotate(0.0, -45.0 * way, 0.0)
}

/// How the half that lies on a wall is laid on the bed, or turned over onto its front.
pub fn on_bed(way: f64, over: bool) -> [[f64; 4]; 3] {
    let (c, k) = (FRAC_PI_4.cos(), if over { -1.0 } else { 1.0 });
    [[c, 0.0, way * c, 0.0], [0.0, k, 0.0, 0.0], [-way * c * k, 0.0, c * k, 0.0]]
}

/// The diamond with its sides at `half` from the axis and its lower and upper tip cut off.
fn diamond(half: f64, tips: [f64; 2], z0: f64, z1: f64) -> Solid {
    tapered(half, half, tips, z0, z1)
}

/// The same with its sides at `to` on top.
fn tapered(half: f64, to: f64, tips: [f64; 2], z0: f64, z1: f64) -> Solid {
    let r = half * SQRT_2;
    let [low, high] = tips.map(|t| t.min(r - 1e-3));
    let l = [[low - r, -low], [r - low, -low], [r, 0.0], [r - high, high], [high - r, high], [-r, 0.0]];
    let l = l.iter().map(|p| Vec2::new(p[0], p[1])).collect();
    lift(Solid::extrude(&vec![l], z1 - z0, 0, 0.0, Vec2::new(to / half, to / half)), z0)
}

const WHOLE: [f64; 2] = [f64::INFINITY; 2];

/// Where a screw holds each half: along its wall, and up.
pub fn hook(s: &Spec) -> [f64; 2] {
    // Beside the battery holder only the space above it is free.
    if s.power == Power::Battery { [19.0, BAY[0] / 2.0 + BAY_WALL + 14.0] } else { [40.0, 12.0] }
}

/// A round thing that stands on the cover, at a magnet's place on it. Heights from the cover's top.
fn at_magnets(s: &Spec, way: f64, z0: f64, z1: f64, r: f64) -> Vec<Solid> {
    let top = s.base_height() / SQRT_2;
    let spots = s.magnet_spots().into_iter().filter(|m| m[0] * way > 0.0);
    spots.map(|m| on_wall(rod([m[0] * SQRT_2 + way * top, m[1]], top + z0, top + z1, r, r), way)).collect()
}

/// What the button takes up in its tip, cut out of whatever is inside the base.
fn button_room(s: &Spec, side: f64, deep: f64) -> Solid {
    let up = s.power == Power::UsbC;
    let face = s.tips()[usize::from(up)] - FLOOR;
    towards(cuboid([face - deep, -side, s.switch_z() - side], [face, side, 200.0]), if up { FRAC_PI_2 } else { -FRAC_PI_2 })
}

fn usb_room(s: &Spec, side: f64) -> Solid {
    let face = s.tips()[0];
    towards(cuboid([face - USB_DEEP - 1.0, -side, USB_BENCH], [face - FLOOR, side, 200.0]), -FRAC_PI_2)
}

fn bay(way: f64, more: f64, z0: f64, z1: f64) -> Solid {
    let (a, b) = (way * (BAY_IN - more), way * (BAY_IN + BAY[1] + more));
    on_wall(cuboid([a.min(b), -BAY[0] / 2.0 - more, z0], [a.max(b), BAY[0] / 2.0 + more, z1]), way)
}

pub fn tray(s: &Spec, way: f64) -> Solid {
    let (b, top, tips) = (s.base_half(), s.base_height() - s.cover(), s.tips());
    let outside = fold(&diamond(b, tips, 0.0, top), way);
    let inside = fold(&diamond(b - FLOOR, tips.map(|t| t - FLOOR), s.floor(), top + 1.0), way);
    let mitre = cuboid([-MITRE, -900.0, -1.0], [MITRE, 900.0, 900.0]);
    let mut add = vec![&outside - &(&inside - &mitre), rod([0.0; 2], 0.0, SEAT, STEM + 2.1, STEM + 2.1).intersection(&outside)];
    let mut cut = vec![rod([0.0; 2], FOOT, 200.0, STEM + s.clearance, STEM + s.clearance)];

    // Openings in the wall along the fold: for the button, and for the wires in front of the stem.
    let mut open = vec![button_room(s, s.nut() / 2.0 + 0.6, s.button_deep()), cuboid([-5.0, -18.0, SEAT], [5.0, -STEM, 200.0])];
    let (a, face) = (s.switch_angle(), s.switch_from());
    cut.push(towards(bore(face - FLOOR - 2.0, face + 2.0, s.switch_z(), (s.switch_hole + s.clearance) / 2.0), a));

    // Hung on a screw in each wall: in at the bottom, held at the top. The lamp goes into the
    // corner at a slant to each wall, so the way in for the head is longer than the head.
    let [x, y] = hook(s);
    let (x, y0) = (x * way, y - 8.0);
    let flat = |r: f64, x: f64, y: f64| rod([x, y], -1.0, FLOOR + 1.0, r, r);
    let slot = |a: f64, b: f64, y0: f64, y1: f64| cuboid([a.min(b), y0, -1.0], [a.max(b), y1, FLOOR + 1.0]);
    let hole = all(vec![
        flat(4.3, x, y0),
        slot(x, x - 5.0 * way, y0 - 4.3, y0 + 4.3),
        flat(4.3, x - 5.0 * way, y0),
        slot(x - 2.1, x + 2.1, y0, y),
        flat(2.1, x, y),
    ]);
    cut.push(on_wall(hole, way));

    let side = if s.power == Power::Battery { 1.0 } else { -1.0 };
    for y in PEGS {
        let peg = |x0: f64, x1: f64, r: f64| bore(x0, x1, PEG_Z, r).translate(Vec3::new(0.0, side * y, 0.0));
        if way > 0.0 { add.push(peg(-MITRE - 1.6, 1.0, 2.0)) } else { cut.push(peg(-MITRE - 2.0, 1.0, 2.0 + s.clearance / 2.0)) }
    }

    match s.power {
        Power::Battery if way < 0.0 => {
            add.push(bay(way, BAY_WALL, 0.0, BAY_TOP).intersection(&outside));
            cut.push(bay(way, 0.0, -1.0, BAY[2]));
            // The holder's wires.
            let wires = cuboid([-BAY_IN - 0.1, -BAY[0] / 2.0 + 2.0, BAY[2] - 4.0], [-BAY_IN + BAY_WALL + 1.0, -BAY[0] / 2.0 + 7.0, BAY_TOP + 1.0]);
            cut.push(on_wall(wires, way));
        }
        Power::Battery => {}
        Power::UsbC => {
            // A bench across the fold for a small USB-C socket board, glued down against the opening.
            let (w, z) = (USB_SIDE - 1.0, USB_BENCH);
            let face = tips[0] - 1.2;
            let bench = cuboid([face - 18.0, -w, 0.0], [face, w, z]);
            let rail = |y: f64| cuboid([face - 18.0, y - 0.7, 0.0], [face - 0.5, y + 0.7, z + 2.5]);
            add.push(towards(all(vec![bench, rail(w - 0.7), rail(0.7 - w)]), -FRAC_PI_2).intersection(&outside));
            open.push(usb_room(s, w - 1.4));
            cut.push(towards(cuboid([face - 18.0, 1.4 - w, z], [face, w - 1.4, z + 9.0]), -FRAC_PI_2));
            cut.push(towards(cuboid([face - 1.0, -5.0, s.usb_z() - 2.1], [face + 3.0, 5.0, s.usb_z() + 2.1]), -FRAC_PI_2));
        }
    }
    let shell = add.remove(0) - all(open).intersection(&inside);
    add.push(shell);
    all(add) - all(cut)
}

pub fn cover(s: &Spec, way: f64) -> Solid {
    let (b, top) = (s.base_half(), s.base_height());
    let low = top - s.cover();
    let play = FLOOR + s.clearance;
    let ring = |more: f64, z0: f64, z1: f64| diamond(b - play - more, s.tips().map(|t| t - play - more), z0, z1);
    let lip = fold(&(ring(0.0, low - 3.0, low + 0.1) - ring(1.6, low - 4.0, low + 1.0)), way);
    // Room for the wall along the fold and for what sits in the tips and on the wall.
    let mut free = vec![cuboid([-MITRE - s.clearance, -900.0, -1.0], [MITRE + s.clearance, 900.0, 900.0])];
    free.push(button_room(s, s.nut().max(s.switch_head) / 2.0 + 1.5, 14.0));
    match s.power {
        Power::Battery => free.push(bay(-1.0, BAY_WALL + 0.3, 0.0, BAY_TOP)),
        Power::UsbC => free.push(usb_room(s, USB_SIDE + 0.5)),
    }
    let mut cut = vec![rod([0.0; 2], 0.0, 300.0, STEM + s.clearance, STEM + s.clearance)];
    if s.magnets {
        cut.extend(at_magnets(s, way, -s.magnet_h - 0.2, 1.0, (s.magnet_d + s.clearance) / 2.0));
    }
    // The lip stays under the plate: what is cut from it must not reach into that.
    let plate = fold(&diamond(b, WHOLE, low, top), way);
    all(vec![plate, lip - all(free)]) - all(cut)
}

/// Half of the magnet frame, glued into the shade.
pub fn frame(s: &Spec, way: f64) -> Solid {
    let (z0, z1) = (s.base_height(), s.base_height() + s.frame_height());
    let outer = s.half - 0.1;
    let ring = |thick: f64, top: f64| diamond(outer, WHOLE, z0, top) - diamond(outer - thick, WHOLE, z0 - 1.0, top + 1.0);
    let mut add = vec![fold(&ring(FRAME, z1), way)];
    let r = (s.magnet_d + s.clearance) / 2.0;
    let slab = fold(&diamond(outer, WHOLE, z0, z1), way);
    add.extend(at_magnets(s, way, -1.0, s.frame_height(), r + BOSS).iter().map(|b| b.intersection(&slab)));
    if s.frame_tabs {
        let (w, top) = (s.tab_width / s.slant() / 2.0, z1 + s.tab_height);
        let tabs = (0..4).map(|k| towards(cuboid([0.0, -w, z0], [2.0 * s.half, w, top]), -FRAC_PI_4 + f64::from(k) / 4.0 * TAU));
        add.push(fold(&tab_wall(s, z0, z1, |from, to, z0, z1| tapered(from, to, WHOLE, z0, z1)).intersection(&all(tabs.collect())), way));
    }
    all(add) - all(at_magnets(s, way, -1.0, s.magnet_h + 0.2, r))
}

/// The cover's own thickness must hold a magnet: `COVER` is measured straight up from the wall.
const _: () = assert!(COVER > 2.6);
