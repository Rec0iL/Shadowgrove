//! Everything the user can choose. Lengths in mm, angles in degrees.
//!
//! Lamp coordinates: z runs along the lamp's axis, away from the surface the base sits on (z = 0).
//! For a wall lamp x points right and y up, as seen by someone looking at the wall.
//!
//! In a corner z runs out along the middle between the walls: they are the planes z = |x|. All
//! heights are then measured over the wall, z - |x|. That fold keeps the light's rays straight, so
//! everything worked out for one flat wall holds here too, only `wide` times as wide.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Hangs on a wall and throws its picture on that wall.
    Wall,
    /// Sits in a corner, folded round it: a diamond from the front, its picture on both walls.
    Corner,
    /// Stands on a table and throws its picture up to the ceiling.
    Ceiling,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Power {
    Battery,
    UsbC,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// One picture, placed on the wall.
    Flat,
    /// A strip wrapped round the lamp, its bottom edge towards the lamp.
    Ring,
}

/// Whether the cover shows the part of the picture the lamp hides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverPicture {
    None,
    /// Flush in the cover, printed with it in a second colour.
    Inlay,
    /// Printed on its own and glued into shallow pockets.
    Glued,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Placement {
    pub layout: Layout,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub rotation: f64,
    /// How far a ring reaches out beyond the lamp's own shadow.
    pub ring_height: f64,
    pub ring_repeat: u32,
    pub invert: bool,
    /// Shadow, not light, all round the picture.
    pub surround: bool,
    /// Darkness from which a point counts as shadow, 0 to 1.
    pub threshold: f64,
    /// Blur before the threshold, in picture pixels.
    pub smooth: f64,
}

impl Default for Placement {
    fn default() -> Self {
        Placement {
            layout: Layout::Flat,
            x: 0.0,
            y: 0.0,
            width: 640.0,
            rotation: 0.0,
            ring_height: 230.0,
            ring_repeat: 1,
            invert: false,
            surround: false,
            threshold: 0.5,
            smooth: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LedKind {
    /// "Straw hat" with two legs, `led_d` wide.
    #[default]
    Hat,
    /// 1 W on a star-shaped aluminium board, `STAR` wide, with its own 6.8 Ohm resistor.
    Star,
}

/// The three cells a star needs: two give too little voltage for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cells {
    #[default]
    Aaa,
    Aa,
}

/// How a bought USB-C socket is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsbMount {
    /// The socket lies on its board: glued onto a bench.
    #[default]
    Board,
    /// The socket stands in a front plate, made to be screwed on: the plate slides into a slot.
    Plate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SwitchKind {
    /// Goes through a round hole and is held by a nut: a push button or a small toggle switch.
    #[default]
    Button,
    /// Pushed into a rectangular hole from outside, where it clicks in: a rocker switch.
    Slot,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spec {
    pub mode: Mode,
    /// 0 for a round shade, otherwise 3 to 8 flat sides.
    pub sides: u32,
    /// Flat sides printed as one standing piece instead of panels to glue. Round is always one.
    pub one_piece: bool,
    /// Four sides stand on a corner: a diamond.
    pub pointed: bool,
    /// From the lamp's axis to the inside of the shade, to its sides if they are all alike.
    pub half: f64,
    /// How much the shade is stretched up and down (1: not at all); its width stays as it is.
    pub tall: f64,
    /// Height of the light over the surface the base sits on.
    pub led_height: f64,
    /// From a corner to the eye of whoever looks straight into it: from there its picture is right.
    pub viewer: f64,
    /// The tallest the shade may get, as a share of the light's height (wall and corner).
    pub reach: f64,
    /// The shade goes on past the light as a closed band, so light only leaves through the picture.
    pub blackout: bool,
    /// Height of the picture disc (ceiling).
    pub disc_height: f64,
    /// From the table to the ceiling.
    pub ceiling: f64,
    pub thickness: f64,
    pub placement: Placement,
    /// 0: plain shade. Up to 1: folded along the light's rays, so the picture hides in it.
    pub hidden: f64,
    pub seed: u32,
    /// Narrower material is thickened to this.
    pub min_width: f64,
    pub bridges: bool,
    pub bridge_width: f64,
    /// Bars beyond the bridges, for pieces that hold less than `load` times their own weight.
    pub braces: bool,
    pub load: f64,
    pub power: Power,
    /// With a star; the other LED runs on two AA cells.
    pub cells: Cells,
    pub usb_mount: UsbMount,
    /// Of the board or the plate, along the wall the socket looks out of.
    pub usb_width: f64,
    /// Of the board, into the base.
    pub usb_length: f64,
    /// Of the plate.
    pub usb_height: f64,
    pub usb_thickness: f64,
    pub switch_kind: SwitchKind,
    /// Hole in the base for the push button, and the diameter of its head.
    pub switch_hole: f64,
    pub switch_head: f64,
    /// Hole for a switch that is pushed in, and how far its edge stands over on each side.
    pub slot_width: f64,
    pub slot_height: f64,
    pub slot_rim: f64,
    /// Swappable shades: a frame with magnets in the shade, magnets in the base.
    pub magnets: bool,
    pub magnet_d: f64,
    pub magnet_h: f64,
    /// Tabs on the magnet frame that stand up along the shade: more to glue, and it sits straight.
    pub frame_tabs: bool,
    /// How far they stand up from the frame, how long they are along the shade, how thick.
    pub tab_height: f64,
    pub tab_width: f64,
    pub tab_thickness: f64,
    /// Extra on every hole something goes into.
    pub clearance: f64,
    pub led_kind: LedKind,
    pub led_d: f64,
    /// Width of the spot in the LED that glows. Only the preview's shadow depends on it.
    pub led_spot: f64,
    /// A bought clear tube holds the LED, not two printed arms (wall and corner).
    pub clear_tube: bool,
    pub tube_outer: f64,
    pub tube_inner: f64,
    pub tube_length: f64,
    pub cover_picture: CoverPicture,
    /// How deep a flush picture goes into the cover, up to right through it.
    pub cover_depth: f64,
    /// The cap over the light shows the piece of the picture that it hides, printed in like the cover's.
    pub cap_picture: bool,
    /// The number of each side that is glued, on its inside where the base hides it.
    pub side_numbers: bool,
    /// Bed of the printer: width, depth, height.
    pub bed: [f64; 3],
    /// Raster the shade is worked out on.
    pub cell: f64,
}

impl Default for Spec {
    fn default() -> Self {
        Spec {
            mode: Mode::Wall,
            sides: 4,
            one_piece: false,
            pointed: false,
            half: 50.0,
            tall: 1.0,
            led_height: 100.0,
            viewer: 2000.0,
            reach: 0.9,
            blackout: false,
            disc_height: 110.0,
            ceiling: 1700.0,
            thickness: 2.0,
            placement: Placement::default(),
            hidden: 0.0,
            seed: 1,
            min_width: 0.8,
            bridges: true,
            bridge_width: 1.0,
            braces: true,
            load: 10.0,
            power: Power::Battery,
            cells: Cells::Aaa,
            usb_mount: UsbMount::Board,
            usb_width: 21.5,
            usb_length: 12.5,
            usb_height: 6.8,
            usb_thickness: 1.5,
            switch_kind: SwitchKind::Button,
            switch_hole: 12.0,
            switch_head: 14.0,
            slot_width: 19.0,
            slot_height: 13.0,
            slot_rim: 1.2,
            magnets: false,
            magnet_d: 6.0,
            magnet_h: 2.0,
            frame_tabs: false,
            tab_height: 5.0,
            tab_width: 24.0,
            tab_thickness: 1.6,
            clearance: 0.2,
            led_kind: LedKind::Hat,
            led_d: 5.0,
            led_spot: 1.6,
            clear_tube: false,
            tube_outer: 20.0,
            tube_inner: 16.0,
            tube_length: 40.0,
            cover_picture: CoverPicture::None,
            cover_depth: 0.6,
            cap_picture: false,
            side_numbers: false,
            bed: [250.0, 250.0, 250.0],
            cell: 0.15,
        }
    }
}

pub const FLOOR: f64 = 2.4;
pub const COVER: f64 = 3.2;
/// The largest shade, as `half` the longer way.
pub const MOST: f64 = 140.0;
/// How many times as tall as wide a shade may get, or as wide as tall, against a regular one.
pub const STRETCH: f64 = 2.0;
/// Gap between the base and a shade that lifts off.
pub const SLIDE: f64 = 0.3;
/// From the light to the upper edge of a blacked-out shade; the lamp's cap ends below it, unless a clear
/// tube has a wall over 3 mm.
pub const OVER: f64 = 14.0;
/// Half the room for the plastic body of a USB-C plug: sideways, up and down.
pub const PLUG: [f64; 2] = [6.5, 3.5];
/// Width of a star LED's board.
pub const STAR: f64 = 20.0;

impl Spec {
    /// Brings every value into the range the geometry can deal with. Returns what was moved.
    pub fn sanitized(mut self) -> (Spec, Vec<String>) {
        let mut notes = Vec::new();
        fn fix(v: &mut f64, lo: f64, hi: f64, fallback: f64) {
            *v = if v.is_finite() { v.clamp(lo, hi) } else { fallback };
        }
        if self.sides != 0 {
            self.sides = self.sides.clamp(3, 8);
        }
        if self.cornered() {
            (self.one_piece, self.hidden) = (false, 0.0);
        }
        self.pointed &= self.sides == 4;
        fix(&mut self.tall, 1.0 / STRETCH, STRETCH, 1.0);
        fix(&mut self.thickness, 0.8, 5.0, 2.0);
        fix(&mut self.min_width, 0.2, 5.0, 0.8);
        fix(&mut self.bridge_width, 0.4, 6.0, 1.0);
        fix(&mut self.load, 1.0, 100.0, 10.0);
        fix(&mut self.switch_hole, 4.0, 22.0, 12.0);
        self.switch_head = if self.switch_head.is_finite() { self.switch_head } else { 14.0 }
            .clamp(self.switch_hole + 0.5, self.switch_hole + 12.0);
        fix(&mut self.slot_width, 4.0, 30.0, 19.0);
        fix(&mut self.slot_height, 3.0, 22.0, 13.0);
        fix(&mut self.slot_rim, 0.3, 4.0, 1.2);
        // A plate has to reach past both sides of the plug.
        let least = if self.usb_mount == UsbMount::Plate { 16.0 } else { 12.0 };
        fix(&mut self.usb_width, least, 30.0, 21.5);
        fix(&mut self.usb_length, 8.0, 25.0, 12.5);
        fix(&mut self.usb_height, 4.0, 14.0, 6.8);
        fix(&mut self.usb_thickness, 0.8, 3.0, 1.5);
        fix(&mut self.magnet_d, 3.0, 10.0, 6.0);
        fix(&mut self.magnet_h, 1.0, 2.4, 2.0);
        fix(&mut self.clearance, 0.0, 0.6, 0.2);
        fix(&mut self.cover_depth, 0.2, COVER, 0.6);
        fix(&mut self.led_d, 3.0, 10.0, 5.0);
        fix(&mut self.led_spot, 0.2, 4.0, 1.6);
        fix(&mut self.viewer, 500.0, 10000.0, 2000.0);
        fix(&mut self.hidden, 0.0, 1.0, 0.0);
        fix(&mut self.cell, 0.08, 1.0, 0.15);
        fix(&mut self.reach, 0.4, 0.95, 0.9);
        let least = crate::base::least_half(&self).ceil();
        if !(self.half >= least) {
            let [w, h] = Spec { half: least, ..self.clone() }.size().map(f64::round);
            notes.push(if w == h {
                format!("The shade was widened to {w} mm so the electronics fit in the base.")
            } else {
                format!("The shade was enlarged to {w} x {h} mm so the electronics fit in the base.")
            });
        }
        // Stretched it gets no longer than an even one.
        let most = (MOST / self.tall.max(1.0)).max(least);
        fix(&mut self.half, least, most, least);
        fix(&mut self.tab_height, 2.0, 20.0, 5.0);
        let room = self.tab_room();
        fix(&mut self.tab_width, 4.0, room, 24.0);
        fix(&mut self.tab_thickness, 0.8, crate::base::FRAME, 1.6);
        let hb = self.strip();
        // In a corner the cover rises to both sides of the stem, and a clear tube's foot has to stay over it.
        let least = if self.cornered() { (hb + 36.0).max(self.base_height() + 42.0) } else { hb + 25.0 };
        fix(&mut self.led_height, least, 260.0, 100.0);
        if self.mode == Mode::Ceiling {
            fix(&mut self.disc_height, hb + 45.0, 260.0, 110.0);
            // A star's seat reaches further down the stem.
            let above = if self.star() { 19.0 } else { 12.0 };
            self.led_height = self.led_height.clamp(hb + above, self.disc_height - 25.0);
            fix(&mut self.ceiling, self.disc_height + 300.0, 6000.0, 1700.0);
        }
        let bore = self.bore();
        if self.star() && self.tube_inner < bore {
            (self.tube_outer, self.tube_inner) = (30.0, 26.0);
        }
        fix(&mut self.tube_outer, bore + 1.0, 30.0, 20.0);
        fix(&mut self.tube_inner, bore, self.tube_outer - 1.0, 16.0);
        fix(&mut self.tube_length, 10.0, 300.0, 40.0);
        if self.tubed() {
            let [least, most] = crate::base::tube_range(&self);
            if self.tube_length < least {
                notes.push(format!("The clear tube has to be {least} mm long here: with a shorter one its foot would shade the picture."));
            } else if self.tube_length > most {
                notes.push(format!("The clear tube can only be {most} mm long here: there is no room for a longer one under the light."));
            }
            self.tube_length = self.tube_length.max(least).min(most);
        }
        for v in &mut self.bed {
            fix(v, 80.0, 1000.0, 250.0);
        }
        let p = &mut self.placement;
        fix(&mut p.x, -5000.0, 5000.0, 0.0);
        fix(&mut p.y, -5000.0, 5000.0, 0.0);
        fix(&mut p.width, 20.0, 8000.0, 640.0);
        fix(&mut p.rotation, -3600.0, 3600.0, 0.0);
        fix(&mut p.ring_height, 10.0, 5000.0, 230.0);
        p.ring_repeat = p.ring_repeat.clamp(1, 12);
        fix(&mut p.threshold, 0.02, 0.98, 0.5);
        fix(&mut p.smooth, 0.0, 30.0, 0.0);
        (self, notes)
    }

    pub fn star(&self) -> bool {
        self.led_kind == LedKind::Star
    }

    /// The narrowest a clear tube may be inside: room for the LED and for its legs beside it, or
    /// for a star in its plug.
    pub fn bore(&self) -> f64 {
        if self.star() { STAR + 3.0 } else { (self.led_d + 5.0).max(10.0) }
    }

    pub fn cornered(&self) -> bool {
        self.mode == Mode::Corner
    }

    /// How much further something reaches along the wall than across the room, and up from the
    /// wall along z than straight up.
    pub fn wide(&self) -> f64 {
        if self.cornered() { std::f64::consts::SQRT_2 } else { 1.0 }
    }

    /// Where the viewer sees a point of the wall. A corner's walls come towards them, and the
    /// picture hangs flat across the fold for their eye.
    pub fn seen(&self, x: f64, y: f64) -> [f64; 2] {
        let d = self.viewer;
        let k = if self.cornered() { d / (d - x.abs()).max(d / 20.0) } else { 1.0 };
        [x * k, y * k]
    }

    /// The point of the wall that the viewer sees there; a corner's is x.abs() out of the fold.
    pub fn unseen(&self, x: f64, y: f64) -> [f64; 2] {
        let k = if self.cornered() { self.viewer / (self.viewer + x.abs()) } else { 1.0 };
        [x * k, y * k]
    }

    /// How far the sides are turned from lying flat at the bottom.
    pub fn turned(&self) -> f64 {
        if self.pointed { std::f64::consts::FRAC_PI_4 } else { 0.0 }
    }

    pub fn round(&self) -> bool {
        self.sides == 0
    }

    /// Whether the shade stands as one piece (a folded shade has no flat panels).
    pub fn standing(&self) -> bool {
        !self.cornered() && (self.round() || self.one_piece || self.hidden > 0.0)
    }

    /// A ceiling lamp's sides are closed anyway.
    pub fn blacked_out(&self) -> bool {
        (self.blackout || self.placement.surround) && self.mode != Mode::Ceiling
    }

    /// Under a ceiling the LED sits right on the stem: nothing is beside it.
    pub fn tubed(&self) -> bool {
        self.clear_tube && self.mode != Mode::Ceiling
    }

    /// Only a picture on the wall goes on behind the lamp: a ring has nothing but its ground there.
    pub fn pictured_cover(&self) -> bool {
        self.cover_picture != CoverPicture::None && self.mode != Mode::Ceiling && self.placement.layout == Layout::Flat
    }

    pub fn pictured_cap(&self) -> bool {
        self.cap_picture && self.cover_picture == CoverPicture::Inlay && self.pictured_cover()
    }

    /// Sides printed one by one.
    pub fn glued(&self) -> bool {
        !self.standing() && self.mode != Mode::Ceiling
    }

    /// Half the angle one flat side spans; 0 for round.
    pub fn half_angle(&self) -> f64 {
        if self.round() { 0.0 } else { std::f64::consts::PI / f64::from(self.sides) }
    }

    pub fn slotted(&self) -> bool {
        self.switch_kind == SwitchKind::Slot
    }

    /// Diameter the button's nut needs inside the base (hexagon, corner to corner, with play). The
    /// nut of a thin thread is wider for its size.
    pub fn nut(&self) -> f64 {
        (self.switch_hole * 1.36).max(self.switch_hole + 3.5)
    }

    /// What of the switch is seen from outside: width and height.
    pub fn switch_face(&self) -> [f64; 2] {
        if self.slotted() { [self.slot_width, self.slot_height].map(|v| v + 2.0 * self.slot_rim) } else { [self.switch_head; 2] }
    }

    /// Width and height of the switch behind its wall. The body of a small toggle switch is 13 mm
    /// wide, however thin its thread.
    pub fn switch_back(&self) -> [f64; 2] {
        if self.slotted() { [self.slot_width, self.slot_height] } else { [self.nut().max(15.0); 2] }
    }

    /// The larger of both.
    pub fn switch_room(&self) -> [f64; 2] {
        let (face, back) = (self.switch_face(), self.switch_back());
        [face[0].max(back[0]), face[1].max(back[1])]
    }

    /// Room the switch and its wires need behind the wall.
    pub fn switch_deep(&self) -> f64 {
        if self.slotted() { 28.0 } else { (self.switch_hole * 1.9 + 10.0).max(26.0) }
    }

    /// Its hole in words, mm.
    pub fn switch_size(&self) -> String {
        let mm = |v: f64| (v * 10.0).round() / 10.0;
        if self.slotted() { format!("{} x {}", mm(self.slot_width), mm(self.slot_height)) } else { mm(self.switch_hole).to_string() }
    }

    /// Height of the base with its cover.
    pub fn base_height(&self) -> f64 {
        let button = self.switch_room()[1];
        if self.cornered() {
            // The button lies in the fold, the batteries flat on one wall.
            let bay = if self.power == Power::Battery { self.bay_top() * self.wide() } else { 0.0 };
            // The cover's lip reaches 3 mm down to the USB-C socket's plate and the plug.
            let high = if self.usb_mount == UsbMount::Plate { PLUG[1].max(self.usb_height / 2.0) } else { PLUG[1] };
            let usb = if self.power == Power::UsbC { self.usb_z() + high + 3.0 } else { 0.0 };
            return (self.switch_z() + button / 2.0 + 0.5).max(bay).max(usb) + self.cover();
        }
        (button + 1.0 + FLOOR + COVER).max(26.0)
    }

    /// Thickness of floor and cover, measured along z.
    pub fn floor(&self) -> f64 {
        FLOOR * self.wide()
    }

    pub fn cover(&self) -> f64 {
        COVER * self.wide()
    }

    pub fn base_half(&self) -> f64 {
        if self.magnets { self.half - SLIDE } else { self.half - 0.1 }
    }

    /// Height of the magnet frame lying on the base.
    pub fn frame_height(&self) -> f64 {
        (self.magnet_h + 1.2) * self.wide()
    }

    /// Up to here the shade is a closed band; it hides the frame and its tabs from the light.
    pub fn strip(&self) -> f64 {
        let tab = if self.frame_tabs { self.tab_height } else { 0.0 };
        self.base_height() + if self.magnets { self.frame_height() + tab + 0.8 } else { 1.0 }
    }

    pub fn switch_z(&self) -> f64 {
        if self.cornered() {
            // It stands in the fold: a circle touches both walls, a rectangle with its lower corners.
            let [w, h] = self.switch_room();
            return self.floor() + if self.slotted() { (w + h) / 2.0 } else { h / 2.0 * self.wide() } + 0.5;
        }
        FLOOR + (self.base_height() - FLOOR - COVER) / 2.0
    }
}
