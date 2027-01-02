//! A fingerprint of every print file for a mix of lamps: the same before and after a change that
//! must not touch them. `cargo run --release --example fingerprint > before.txt`

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicUsize, Ordering};

use shadowgrove_core::patterns::{Kind, make};
use shadowgrove_core::spec::*;
use shadowgrove_core::{Pattern, Spec, base, build_shade, export};

fn main() {
    let mut lamps: Vec<(String, Spec)> = Vec::new();
    for mode in [Mode::Wall, Mode::Corner, Mode::Ceiling] {
        let shapes: &[u32] = if mode == Mode::Corner { &[4] } else { &[0, 3, 4, 5, 6, 7, 8] };
        for &sides in shapes {
            let lit = Spec { mode, sides, pointed: mode == Mode::Corner, cell: 0.3, ..Default::default() };
            let ring = Placement { layout: Layout::Ring, ..Default::default() };
            let tabs = Spec { magnets: true, frame_tabs: true, ..lit.clone() };
            for (name, s) in [
                ("plain", lit.clone()),
                ("magnets usb", Spec { power: Power::UsbC, magnets: true, half: 62.0, side_numbers: true, ..lit.clone() }),
                ("tabs star inlay", Spec { led_kind: LedKind::Star, cover_picture: CoverPicture::Inlay, cap_picture: true, led_height: 130.0, ..tabs.clone() }),
                ("tube glued ring", Spec { clear_tube: true, cover_picture: CoverPicture::Glued, placement: ring, ..lit.clone() }),
                ("tube glued", Spec { clear_tube: true, cover_picture: CoverPicture::Glued, ..tabs.clone() }),
                ("one piece black", Spec { one_piece: true, blackout: true, side_numbers: true, ..lit.clone() }),
                ("hidden slot", Spec { hidden: 0.6, switch_kind: SwitchKind::Slot, usb_mount: UsbMount::Plate, power: Power::UsbC, ..lit.clone() }),
                ("surround", Spec { placement: Placement { surround: true, ..Default::default() }, half: 70.0, ..lit.clone() }),
            ] {
                lamps.push((format!("{mode:?} {sides} {name}"), s));
            }
        }
    }
    let next = AtomicUsize::new(0);
    let mut lines: Vec<(usize, String)> = std::thread::scope(|scope| {
        let work = || {
            let mut out = Vec::new();
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some((name, spec)) = lamps.get(i) else { return out };
                let (s, _) = spec.clone().sanitized();
                let kind = [Kind::Mandala, Kind::Leaves, Kind::Skyline, Kind::Tree][i % 4];
                let pic = make(&Pattern { kind, seed: 1, detail: 0.4 });
                let mut parts = base::build(&s, &pic);
                let (shade, report) = build_shade(&s, &pic);
                parts.extend(shade);
                let mut line = format!("{name}: {}\n", s.half);
                for p in &parts {
                    let mut h = DefaultHasher::new();
                    let m = p.printed();
                    m.positions.iter().flatten().for_each(|v| v.to_bits().hash(&mut h));
                    m.triangles.hash(&mut h);
                    line += &format!("  {} {:x}\n", p.file, h.finish());
                }
                let mut h = DefaultHasher::new();
                format!("{report:?}").hash(&mut h);
                export::assembly(&s, &parts.iter().collect::<Vec<_>>()).hash(&mut h);
                line += &format!("  report and steps {:x}\n", h.finish());
                out.push((i, line));
            }
        };
        let all: Vec<_> = (0..6).map(|_| scope.spawn(work)).collect();
        all.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    lines.sort();
    lines.iter().for_each(|l| print!("{}", l.1));
}
