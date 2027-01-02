//! Where the switch, the USB-C socket, the batteries and the wall screws go in the base of a wall
//! or ceiling lamp, and how large its shade has to be for that.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::base::{BAY_FROM, BAY_WALL, STEM};
use crate::outline::Side;
use crate::spec::{FLOOR, MOST, Power, STRETCH, Spec};

/// From the shade's inside to what has to fit in the base.
const PLAY: f64 = 1.5;
/// A wall screw's head goes in at the lower end and is held at the upper one.
const HOOK: f64 = 8.0;
const HEAD: f64 = 4.3;
/// Another arrangement than the usual one has to save at least this much.
const WORTH: f64 = 3.0;

/// The sides switch and socket sit in, and how far the battery holder is turned round the axis. A
/// round shade has side 0 at the bottom and side 1 on the right.
#[derive(Debug, Clone, Copy)]
struct Places {
    switch: u32,
    usb: u32,
    bay: f64,
    /// How high up the screws' heads go in.
    hook: f64,
}

/// A rectangle round `mid`, its first half width along the direction `a`.
struct Block {
    mid: [f64; 2],
    a: f64,
    half: [f64; 2],
}

impl Block {
    /// From `near` to `far` out in the direction `a`, `half` to both sides.
    fn out(a: f64, near: f64, far: f64, half: f64) -> Block {
        let m = (near + far) / 2.0;
        Block { mid: [m * a.cos(), m * a.sin()], a, half: [(far - near) / 2.0, half] }
    }

    fn corners(&self) -> [[f64; 2]; 4] {
        let (s, c) = self.a.sin_cos();
        [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]].map(|[i, j]| {
            let (u, v) = (i * self.half[0], j * self.half[1]);
            [self.mid[0] + u * c - v * s, self.mid[1] + u * s + v * c]
        })
    }

    fn meets(&self, o: &Block) -> bool {
        // Apart if a line along one of their edges has one on each side.
        [self.a, self.a + FRAC_PI_2, o.a, o.a + FRAC_PI_2].iter().all(|a| {
            let (s, c) = a.sin_cos();
            let span = |b: &Block| b.corners().map(|p| p[0] * c + p[1] * s).iter().fold([f64::INFINITY, f64::NEG_INFINITY], |m, &v| [m[0].min(v), m[1].max(v)]);
            let (p, q) = (span(self), span(o));
            p[0] < q[1] && q[0] < p[1]
        })
    }
}

impl Spec {
    /// The lamps there were first: their base is laid out by a simpler rule.
    fn plain(&self) -> bool {
        self.regular() && !self.pointed
    }

    fn places(&self) -> Places {
        if self.plain() {
            return Places { switch: self.usual(), usb: 0, bay: 0.0, hook: 0.0 };
        }
        self.plan().0
    }

    /// Batteries leave room for the switch at the bottom; with USB-C the cable leaves there and the
    /// switch moves to the right.
    fn usual(&self) -> u32 {
        if self.power == Power::Battery || self.pointed {
            0
        } else if self.round() {
            1
        } else {
            (f64::from(self.sides) / 4.0).round() as u32
        }
    }

    /// The side the switch sits in.
    pub fn switch_side(&self) -> u32 {
        self.places().switch
    }

    pub fn usb_side(&self) -> u32 {
        self.places().usb
    }

    /// Direction of side `k`.
    fn facing(&self, k: u32) -> f64 {
        if self.round() {
            return if k == 0 { -FRAC_PI_2 } else { 0.0 };
        }
        if self.regular() {
            return -FRAC_PI_2 + self.turned() + f64::from(k) * 2.0 * self.half_angle();
        }
        let n = self.flats()[k as usize].n;
        n[1].atan2(n[0])
    }

    /// How far out side `k` of the shade is.
    pub(crate) fn out(&self, k: u32) -> f64 {
        if self.regular() {
            self.half
        } else if self.round() {
            if k == 0 { self.half * self.tall } else { self.half }
        } else {
            self.flats()[k as usize].d
        }
    }

    pub fn switch_angle(&self) -> f64 {
        if self.cornered() {
            return if self.power == Power::Battery { -FRAC_PI_2 } else { FRAC_PI_2 };
        }
        self.facing(self.switch_side())
    }

    pub fn usb_angle(&self) -> f64 {
        if self.cornered() { -FRAC_PI_2 } else { self.facing(self.usb_side()) }
    }

    /// How far from the axis the wall of the base is that the switch sits in.
    pub fn switch_from(&self) -> f64 {
        if self.cornered() {
            return self.tips()[usize::from(self.power == Power::UsbC)];
        }
        self.out(self.switch_side()) - (self.half - self.base_half())
    }

    pub fn usb_from(&self) -> f64 {
        if self.cornered() { self.tips()[0] } else { self.out(self.usb_side()) - (self.half - self.base_half()) }
    }

    /// The battery holder's turn round the axis; without one it lies above the middle.
    pub fn bay_turn(&self) -> f64 {
        if self.cornered() { 0.0 } else { self.places().bay }
    }

    /// How much a round wall falls back `half` beside its middle; `from` is how far out that is.
    pub(crate) fn sag(&self, from: f64, half: f64) -> f64 {
        if !self.round() || self.cornered() {
            return 0.0;
        }
        if self.regular() {
            return from - (from * from - half * half).sqrt();
        }
        // The other way across.
        let b = self.base_half();
        let other = if (from - b).abs() < 1e-9 { b + self.half * (self.tall - 1.0) } else { b };
        from * (1.0 - (1.0 - (half / other).powi(2)).max(0.0).sqrt())
    }

    /// Where a screw holds the hanging lamp, to its right; another one to its left.
    pub fn hook(&self) -> [f64; 2] {
        if self.cornered() {
            return crate::corner::hook(self);
        }
        if self.plain() {
            return [self.base_half() - 9.5, HOOK];
        }
        let y = self.places().hook;
        [hook_at(&self.flats(), 1.0, self.half - self.base_half(), y), y + HOOK]
    }

    /// The smallest shade with all of these points in its base, `more` from its edge.
    pub(crate) fn need(&self, points: &[[f64; 2]], more: f64) -> f64 {
        let sides = Spec { half: 1.0, ..self.clone() }.flats();
        points.iter().flat_map(|p| sides.iter().map(move |s| (s.n[0] * p[0] + s.n[1] * p[1] + PLAY + more) / s.d)).fold(0.0, f64::max)
    }

    /// The smallest shade whose base holds everything, and how.
    fn plan(&self) -> (Places, f64) {
        let round = self.round();
        let sides = Spec { half: 1.0, ..self.clone() }.flats();
        let need = |points: &[[f64; 2]]| self.need(points, 0.0);
        let battery = self.power == Power::Battery;
        let room = self.switch_room()[0] / 2.0;
        let deep = STEM + 2.5 + self.switch_deep() + FLOOR;
        // Something `deep` mm in front of the axis, `half` mm to both sides.
        let mount = |k: u32, deep: f64, half: f64| {
            if round {
                let (s, c) = self.facing(k).sin_cos();
                // A round wall gets a flat: that may take as much as the wall is thick.
                let deep = deep - FLOOR;
                return need(&[[deep * c - half * s, deep * s + half * c], [deep * c + half * s, deep * s - half * c]]);
            }
            let s: &Side = &sides[k as usize];
            ((deep + PLAY) / s.d).max(if s.to.min(-s.from) > 1e-6 { half / s.to.min(-s.from) } else { f64::INFINITY })
        };
        let all: Vec<u32> = if round { vec![0, 1] } else { (0..self.sides).collect() };
        let usbs = if battery {
            vec![0]
        } else if self.pointed {
            vec![3, 0]
        } else {
            vec![0]
        };
        let bays: Vec<f64> = if !battery || !self.pointed { vec![0.0] } else { [0.0, PI].into_iter().chain(all.iter().map(|&k| self.facing(k) - FRAC_PI_2)).collect() };
        let usual = self.usual();
        let (x, y) = (self.bay()[0] / 2.0 + BAY_WALL, [BAY_FROM, BAY_FROM + self.bay()[1] + 2.0 * BAY_WALL]);
        let mut best = (Places { switch: usual, usb: 0, bay: 0.0, hook: 0.0 }, f64::INFINITY);
        for switch in std::iter::once(usual).chain(all.iter().copied().filter(|&k| k != usual)) {
            for &usb in usbs.iter().filter(|&&u| battery || u != switch) {
                for (&bay, hook) in bays.iter().flat_map(|b| [0.0, 14.0, -14.0, 28.0].map(|h| (b, h))) {
                    let holder = battery.then(|| Block::out(bay + FRAC_PI_2, y[0], y[1], x));
                    let mut half = mount(switch, deep, room + 3.0);
                    half = half.max(match &holder {
                        Some(b) => need(&b.corners()),
                        None => mount(usb, 42.0, self.usb_half() + 2.0),
                    });
                    while half + WORTH < best.1 && half < 400.0 {
                        let at = |k: u32| if round { half * [self.tall, 1.0][k as usize] } else { half * sides[k as usize].d } - PLAY;
                        let out = |deep: f64| Block::out(self.facing(switch), at(switch) - deep, at(switch), room + 1.0);
                        let power = match &holder {
                            Some(b) => Block { mid: b.mid, ..*b },
                            None => Block::out(self.facing(usb), at(usb) - self.usb_deep() - 1.0, at(usb), self.usb_half() + 1.0),
                        };
                        // A screw's head passes below the switch, but not below its nut.
                        let nut = out(FLOOR + 1.5);
                        let x = hook_at(&sides, half, 0.3, hook);
                        let mut hooks = [-x, x].map(|x| Block { mid: [x, hook + HOOK / 2.0], a: 0.0, half: [HEAD, HOOK / 2.0 + HEAD] }).into_iter();
                        if x > 0.0 && !power.meets(&out(FLOOR + self.switch_deep())) && hooks.all(|h| !h.meets(&power) && !h.meets(&nut)) {
                            best = (Places { switch, usb, bay, hook }, half);
                            break;
                        }
                        half += 0.5;
                    }
                }
            }
        }
        best
    }

    /// The smallest shade whose base still holds the electronics, as `half`.
    pub(crate) fn least(&self) -> f64 {
        if self.plain() { self.least_plain() } else { self.plan().1 }
    }

    /// How wide the shade can get at the height it has, and how tall at its width: least and most.
    pub fn ranges(&self) -> [[f64; 2]; 2] {
        let now = [self.half, self.half * self.tall];
        let even = Spec { tall: 1.0, half: 1.0, ..self.clone() }.size();
        [0, 1].map(|k| {
            let other = now[1 - k];
            let fits = |v: f64| {
                let (half, high) = if k == 0 { (v, other) } else { (other, v) };
                let s = Spec { half, tall: high / half, ..self.clone() };
                crate::base::least_half(&s).ceil() <= half + 1e-9
            };
            let (mut low, mut high) = (other / STRETCH, now[k]);
            if fits(low) {
                high = low;
            }
            while high - low > 0.1 {
                let mid = (low + high) / 2.0;
                if fits(mid) { high = mid } else { low = mid }
            }
            [high * even[k], (other * STRETCH).min(MOST).max(now[k]) * even[k]]
        })
    }

    fn least_plain(&self) -> f64 {
        // The switch's body and wires need the depth in front of the stem.
        let deep = STEM + 2.5 + self.switch_deep() + FLOOR;
        // A wide one needs a side it fits on.
        let switch = if self.round() { deep } else { deep.max((self.switch_room()[0] / 2.0 + 3.0) / self.half_angle().tan()) };
        if self.power == Power::UsbC {
            return switch.max(42.0) + PLAY;
        }
        let (x, y) = (self.bay()[0] / 2.0 + BAY_WALL, BAY_FROM + self.bay()[1] + 2.0 * BAY_WALL);
        let need = if self.round() {
            x.hypot(y)
        } else {
            (0..self.sides).map(|k| self.axes(k).0).flat_map(|n| [x, -x].map(|x| x * n[0] + y * n[1])).fold(0.0, f64::max)
        };
        // The holes for the wall screws sit beside the battery box.
        need.max(switch).max(self.bay()[0] / 2.0 + BAY_WALL + 14.5) + PLAY
    }
}

/// How far to the side a screw's head still fits, going in `up` above the middle, the sides being
/// `size` times as far out, less `slide`.
fn hook_at(sides: &[Side], size: f64, slide: f64, up: f64) -> f64 {
    // Where the switch may sit right beside it there is its nut.
    let more = |s: &Side| if s.n[0] > 0.99 { 2.8 } else { 0.5 };
    let rest = |s: &Side| (s.d * size - slide - FLOOR - HEAD - more(s) - (s.n[1] * up).max(s.n[1] * (up + HOOK))) / s.n[0];
    sides.iter().filter(|s| s.n[0] > 1e-9).map(rest).fold(f64::INFINITY, f64::min)
}
