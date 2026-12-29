//! Everything the user can choose. Lengths in mm, angles in degrees.
//!
//! Lamp coordinates: z runs along the lamp's axis, away from the surface the base sits on (z = 0).
//! For a wall lamp x points right and y up, as seen by someone looking at the wall.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Hangs on a wall and throws its picture on that wall.
    Wall,
    /// Hangs beside a corner; the picture runs on over the second wall.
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
pub enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// One picture, placed on the wall.
    Flat,
    /// A strip wrapped round the lamp, its bottom edge towards the lamp.
    Ring,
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
            threshold: 0.5,
            smooth: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spec {
    pub mode: Mode,
    /// 0 for a round shade, otherwise 3 to 8 flat sides.
    pub sides: u32,
    /// Flat sides printed as one standing piece instead of panels to glue. Round is always one.
    pub one_piece: bool,
    /// From the lamp's axis to the inside of the shade.
    pub half: f64,
    /// Height of the light over the surface the base sits on.
    pub led_height: f64,
    /// The tallest the shade may get, as a share of the light's height (wall and corner).
    pub reach: f64,
    /// Height of the picture disc (ceiling).
    pub disc_height: f64,
    /// From the table to the ceiling.
    pub ceiling: f64,
    /// From the lamp's axis to the second wall.
    pub corner: f64,
    pub corner_side: Side,
    pub thickness: f64,
    pub placement: Placement,
    /// 0: plain shade. Up to 1: folded along the light's rays, so the picture hides in it.
    pub hidden: f64,
    pub seed: u32,
    /// Narrower material is thickened to this.
    pub min_width: f64,
    pub bridges: bool,
    pub bridge_width: f64,
    pub power: Power,
    /// Hole in the base for the push button, and the diameter of its head.
    pub switch_hole: f64,
    pub switch_head: f64,
    /// Swappable shades: a frame with magnets in the shade, magnets in the base.
    pub magnets: bool,
    pub magnet_d: f64,
    pub magnet_h: f64,
    /// Extra on every hole something goes into.
    pub clearance: f64,
    pub led_d: f64,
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
            half: 50.0,
            led_height: 100.0,
            reach: 0.9,
            disc_height: 110.0,
            ceiling: 1700.0,
            corner: 180.0,
            corner_side: Side::Right,
            thickness: 2.0,
            placement: Placement::default(),
            hidden: 0.0,
            seed: 1,
            min_width: 0.8,
            bridges: true,
            bridge_width: 1.0,
            power: Power::Battery,
            switch_hole: 12.0,
            switch_head: 14.0,
            magnets: true,
            magnet_d: 6.0,
            magnet_h: 2.0,
            clearance: 0.2,
            led_d: 5.0,
            bed: [250.0, 250.0, 250.0],
            cell: 0.15,
        }
    }
}

pub const FLOOR: f64 = 2.4;
pub const COVER: f64 = 3.2;
/// Gap between the base and a shade that lifts off.
pub const SLIDE: f64 = 0.3;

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
        fix(&mut self.thickness, 0.8, 5.0, 2.0);
        fix(&mut self.min_width, 0.2, 5.0, 0.8);
        fix(&mut self.bridge_width, 0.4, 6.0, 1.0);
        fix(&mut self.switch_hole, 6.0, 25.0, 12.0);
        self.switch_head = if self.switch_head.is_finite() { self.switch_head } else { 14.0 }
            .clamp(self.switch_hole + 0.5, self.switch_hole + 12.0);
        fix(&mut self.magnet_d, 3.0, 10.0, 6.0);
        fix(&mut self.magnet_h, 1.0, 2.4, 2.0);
        fix(&mut self.clearance, 0.0, 0.6, 0.2);
        fix(&mut self.led_d, 3.0, 10.0, 5.0);
        fix(&mut self.hidden, 0.0, 1.0, 0.0);
        fix(&mut self.cell, 0.08, 1.0, 0.15);
        fix(&mut self.reach, 0.4, 0.95, 0.9);
        let least = crate::base::least_half(&self).ceil();
        if !(self.half >= least) {
            notes.push(format!("The shade was widened to {} mm so the electronics fit in the base.", least * 2.0));
        }
        fix(&mut self.half, least, 140.0, least);
        let hb = self.strip();
        fix(&mut self.led_height, hb + 25.0, 260.0, 100.0);
        if self.mode == Mode::Ceiling {
            fix(&mut self.disc_height, hb + 45.0, 260.0, 110.0);
            self.led_height = self.led_height.clamp(hb + 12.0, self.disc_height - 25.0);
            fix(&mut self.ceiling, self.disc_height + 300.0, 6000.0, 1700.0);
        }
        let widest = self.half / self.half_angle().cos() + self.thickness * 2.0;
        fix(&mut self.corner, widest + 10.0, 1500.0, 180.0);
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

    pub fn round(&self) -> bool {
        self.sides == 0
    }

    /// Whether the shade stands as one piece (a folded shade has no flat panels).
    pub fn standing(&self) -> bool {
        self.round() || self.one_piece || self.hidden > 0.0
    }

    /// Half the angle one flat side spans; 0 for round.
    pub fn half_angle(&self) -> f64 {
        if self.round() { 0.0 } else { std::f64::consts::PI / f64::from(self.sides) }
    }

    /// Diameter the switch's nut needs inside the base (hexagon, corner to corner, with play).
    pub fn nut(&self) -> f64 {
        self.switch_hole * 1.36
    }

    /// Height of the base with its cover.
    pub fn base_height(&self) -> f64 {
        (self.nut().max(self.switch_head) + 1.0 + FLOOR + COVER).max(26.0)
    }

    pub fn base_half(&self) -> f64 {
        if self.magnets { self.half - SLIDE } else { self.half - 0.1 }
    }

    /// Height of the magnet frame lying on the base.
    pub fn frame_height(&self) -> f64 {
        self.magnet_h + 1.2
    }

    /// Up to here the shade is a closed band.
    pub fn strip(&self) -> f64 {
        self.base_height() + if self.magnets { self.frame_height() + 0.8 } else { 1.0 }
    }

    pub fn switch_z(&self) -> f64 {
        FLOOR + (self.base_height() - FLOOR - COVER) / 2.0
    }
}
