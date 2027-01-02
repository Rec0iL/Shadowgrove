//! The base of a corner lamp: two halves, one flat on each wall, that meet in the fold.
//!
//! `way` is -1 for the left wall and 1 for the right one. Whatever carries the shade is built over
//! one flat wall and folded; round things are built where they are, or lying on their wall.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, SQRT_2};

use manifold_rust::linalg::{Mat3x4, Vec2, Vec3};
use manifold_rust::manifold::Manifold as Solid;

use crate::base::{BAY_WALL, BOSS, FRAME, SKIN, STEM, all, bore, switch_hole, cuboid, lift, rod, tab_wall, towards, usb_seat};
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
/// From the fold to the battery holder, along the wall: its box stays clear of the stem.
pub fn bay_in(s: &Spec) -> f64 {
    s.bay_top() + SQRT_2 * (STEM + 0.4) + BAY_WALL
}

impl Spec {
    /// The base's lower and upper end are flat for what sits in them: how far out that is.
    pub(crate) fn tips(&self) -> [f64; 2] {
        let battery = self.power == Power::Battery;
        if !self.diamond() {
            let [low, high] = if battery { [self.button_side(), 0.0] } else { [self.usb_wide(), self.button_side()] };
            return [self.reaches(self.base_half(), low, -1.0), self.reaches(self.base_half(), high, 1.0)];
        }
        let out = self.base_half() * SQRT_2;
        let button = out - self.button_side();
        if battery { [button, out] } else { [out - self.usb_wide(), button] }
    }

    /// Half the width a USB-C socket needs in its tip. It lies across the fold.
    fn usb_wide(&self) -> f64 {
        self.usb_half() + 1.0
    }

    /// Half the width the button needs in its tip.
    fn button_side(&self) -> f64 {
        (self.switch_face()[0] / 2.0 + 0.8).max(self.switch_back()[0] / 2.0 + 1.8)
    }
}

pub fn least_half(s: &Spec) -> f64 {
    let button = FLOOR + s.switch_deep() + STEM + 2.6;
    if !s.diamond() {
        let battery = s.power == Power::Battery;
        let [x, y] = hook(s);
        // The way in for a screw's head, and where it is held.
        let (out, head) = ((x + 4.3) / SQRT_2, [[y - 12.3, FLOOR], [y + 4.3, FLOOR]]);
        let mut need = head.iter().map(|&[y, more]| s.need(&[[out, y], [-out, y]], more)).fold(0.0, f64::max);
        let side = s.button_side();
        let at = if battery { -button } else { button };
        need = need.max(s.need(&[[side, at], [-side, at]], 0.0));
        if battery {
            let (x, y) = ((bay_in(s) + s.bay()[1] + BAY_WALL) / SQRT_2, s.bay()[0] / 2.0 + BAY_WALL);
            return need.max(s.need(&[[x, y], [x, -y], [-x, y], [-x, -y]], 0.0)).max(s.need(&[[MITRE, PEGS[1] + 3.0]], FLOOR));
        }
        let (x, y) = (s.usb_wide(), s.usb_deep() + 1.0 + PEGS[1] + 3.0);
        return need.max(s.need(&[[x, -y], [-x, -y]], 0.0));
    }
    let button = s.button_side() + button;
    let power = if s.power == Power::Battery {
        (bay_in(s) + s.bay()[1] + BAY_WALL) / SQRT_2 + s.bay()[0] / 2.0 + BAY_WALL
    } else {
        s.usb_wide() + s.usb_deep() + 1.0 + PEGS[1] + 3.0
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

/// The outline with its sides at `half` from the axis and its lower and upper end cut off.
fn profile(s: &Spec, half: f64, tips: [f64; 2], z0: f64, z1: f64) -> Solid {
    tapered(s, half, half, tips, z0, z1)
}

/// The same with its sides at `to` on top.
fn tapered(s: &Spec, half: f64, to: f64, tips: [f64; 2], z0: f64, z1: f64) -> Solid {
    if !s.diamond() {
        let solid = s.leaning(half, to, z0, z1);
        if tips == WHOLE {
            return solid;
        }
        return solid.intersection(&cuboid([-900.0, -tips[0], z0 - 1.0], [900.0, tips[1], z1 + 1.0]));
    }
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
    if s.power == Power::Battery { [19.0, s.bay()[0] / 2.0 + BAY_WALL + 14.0] } else { [40.0, 12.0] }
}

/// A round thing that stands on the cover, at a magnet's place on it. Heights from the cover's top.
fn at_magnets(s: &Spec, way: f64, z0: f64, z1: f64, r: f64) -> Vec<Solid> {
    let top = s.base_height() / SQRT_2;
    let spots = s.magnet_spots().into_iter().filter(|m| m[0] * way > 0.0);
    spots.map(|m| on_wall(rod([m[0] * SQRT_2 + way * top, m[1]], top + z0, top + z1, r, r), way)).collect()
}

/// What the button takes up in its tip, cut out of whatever is inside the base.
/// Room round something `size` wide and high in the switch's place, `more` on each side.
fn button_room(s: &Spec, size: [f64; 2], more: f64, deep: f64) -> Solid {
    let [side, down] = size.map(|v| v / 2.0 + more);
    let up = s.power == Power::UsbC;
    let face = s.tips()[usize::from(up)] - FLOOR;
    towards(cuboid([face - deep, -side, s.switch_z() - down], [face, side, 200.0]), if up { FRAC_PI_2 } else { -FRAC_PI_2 })
}

fn usb_room(s: &Spec, side: f64) -> Solid {
    let face = s.tips()[0];
    towards(cuboid([face - s.usb_deep() - 2.0, -side, s.usb_bench()], [face - FLOOR, side, 200.0]), -FRAC_PI_2)
}

fn bay(s: &Spec, way: f64, more: f64, z0: f64, z1: f64) -> Solid {
    let (a, b) = (way * (bay_in(s) - more), way * (bay_in(s) + s.bay()[1] + more));
    on_wall(cuboid([a.min(b), -s.bay()[0] / 2.0 - more, z0], [a.max(b), s.bay()[0] / 2.0 + more, z1]), way)
}

pub fn tray(s: &Spec, way: f64) -> Solid {
    let (b, top, tips) = (s.base_half(), s.base_height() - s.cover(), s.tips());
    let outside = fold(&profile(s, b, tips, 0.0, top), way);
    let inside = fold(&profile(s, b - FLOOR, tips.map(|t| t - FLOOR), s.floor(), top + 1.0), way);
    let mitre = cuboid([-MITRE, -900.0, -1.0], [MITRE, 900.0, 900.0]);
    let mut add = vec![&outside - &(&inside - &mitre), rod([0.0; 2], 0.0, SEAT, STEM + 2.1, STEM + 2.1).intersection(&outside)];
    let mut cut = vec![rod([0.0; 2], FOOT, 200.0, STEM + s.clearance, STEM + s.clearance)];

    // Openings in the wall along the fold: for the button, and for the wires in front of the stem.
    let mut open = vec![button_room(s, s.switch_back(), 0.6, s.switch_deep()), cuboid([-5.0, -18.0, SEAT], [5.0, -STEM, 200.0])];
    let (a, face) = (s.switch_angle(), s.switch_from());
    cut.push(towards(switch_hole(s, face - FLOOR - 2.0, face + 2.0), a));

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
            add.push(bay(s, way, BAY_WALL, 0.0, s.bay_top()).intersection(&outside));
            cut.push(bay(s, way, 0.0, -1.0, s.bay()[2]));
            // The holder's wires.
            let wires = cuboid([-bay_in(s) - 0.1, -s.bay()[0] / 2.0 + 2.0, s.bay()[2] - 4.0], [-bay_in(s) + BAY_WALL + 1.0, -s.bay()[0] / 2.0 + 7.0, s.bay_top() + 1.0]);
            cut.push(on_wall(wires, way));
        }
        Power::Battery => {}
        Power::UsbC => {
            let (seat, room) = usb_seat(s, tips[0] - SKIN, 0.0);
            add.push(seat.intersection(&outside));
            open.push(usb_room(s, s.usb_width / 2.0 + s.clearance));
            cut.push(room);
        }
    }
    let shell = add.remove(0) - all(open).intersection(&inside);
    add.push(shell);
    sound(all(add) - all(cut))
}

/// Without slivers as thin as a rounding error, which may be left where cuts meet in the fold.
fn sound(s: Solid) -> Solid {
    let mut pieces = s.decompose();
    if pieces.len() < 2 {
        return s;
    }
    pieces.retain(|p| p.volume() > 1e-6);
    all(pieces)
}

pub fn cover(s: &Spec, way: f64) -> Solid {
    let (b, top) = (s.base_half(), s.base_height());
    let low = top - s.cover();
    let play = FLOOR + s.clearance;
    let ring = |more: f64, z0: f64, z1: f64| profile(s, b - play - more, s.tips().map(|t| t - play - more), z0, z1);
    let lip = fold(&(ring(0.0, low - 3.0, low + 0.1) - ring(1.6, low - 4.0, low + 1.0)), way);
    // Room for the wall along the fold and for what sits in the tips and on the wall.
    let mut free = vec![cuboid([-MITRE - s.clearance, -900.0, -1.0], [MITRE + s.clearance, 900.0, 900.0])];
    free.push(button_room(s, s.switch_room(), 1.5, 14.0));
    match s.power {
        Power::Battery => free.push(bay(s, -1.0, BAY_WALL + 0.3, 0.0, s.bay_top())),
        Power::UsbC => free.push(usb_room(s, s.usb_wide() + 0.5)),
    }
    let mut cut = vec![rod([0.0; 2], 0.0, 300.0, STEM + s.clearance, STEM + s.clearance)];
    if s.magnets {
        cut.extend(at_magnets(s, way, -s.magnet_h - 0.2, 1.0, (s.magnet_d + s.clearance) / 2.0));
    }
    // The lip stays under the plate: what is cut from it must not reach into that.
    let plate = fold(&profile(s, b, WHOLE, low, top), way);
    sound(all(vec![plate, lip - all(free)]) - all(cut))
}

/// Half of the magnet frame, glued into the shade.
pub fn frame(s: &Spec, way: f64) -> Solid {
    let (z0, z1) = (s.base_height(), s.base_height() + s.frame_height());
    let outer = s.half - 0.1;
    let ring = |thick: f64, top: f64| profile(s, outer, WHOLE, z0, top) - profile(s, outer - thick, WHOLE, z0 - 1.0, top + 1.0);
    let mut add = vec![fold(&ring(FRAME, z1), way)];
    let r = (s.magnet_d + s.clearance) / 2.0;
    let slab = fold(&profile(s, outer, WHOLE, z0, z1), way);
    add.extend(at_magnets(s, way, -1.0, s.frame_height(), r + BOSS).iter().map(|b| b.intersection(&slab)));
    if s.frame_tabs {
        let out = 2.0 * s.half * s.tall.max(1.0);
        let tabs = s.tabs().into_iter().map(|[a, mid, w]| towards(cuboid([0.0, mid - w, z0], [out, mid + w, z1 + s.tab_height]), a));
        add.push(fold(&tab_wall(s, z0, z1, |from, to, z0, z1| tapered(s, from, to, WHOLE, z0, z1)).intersection(&all(tabs.collect())), way));
    }
    sound(all(add) - all(at_magnets(s, way, -1.0, s.magnet_h + 0.2, r)))
}

/// The cover's own thickness must hold a magnet: `COVER` is measured straight up from the wall.
const _: () = assert!(COVER > 2.6);
