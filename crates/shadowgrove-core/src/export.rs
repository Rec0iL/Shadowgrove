//! Files for the slicer.

use std::fmt::Write as _;
use std::io::{Cursor, Error, Result, Write as _};

use serde::Serialize;

use crate::mesh::TriMesh;
use crate::spec::{Cells, CoverPicture, Mode, Power, Spec, UsbMount};
use crate::{Group, Part, base};

pub fn stl(m: &TriMesh) -> Vec<u8> {
    let mut b = vec![0u8; 80];
    b[..11].copy_from_slice(b"Shadowgrove");
    // STL stores rounded points. Slivers that collapse by it are left out: slicers call them errors.
    let rounded = |t: [[f64; 3]; 3]| t.map(|p| p.map(|x| f64::from(x as f32)));
    let kept: Vec<_> = m.corners().map(rounded).filter(|[p, q, r]| p != q && q != r && r != p).collect();
    b.extend((kept.len() as u32).to_le_bytes());
    for [p, q, r] in kept {
        let (u, v) = ([0, 1, 2].map(|k| q[k] - p[k]), [0, 1, 2].map(|k| r[k] - p[k]));
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-30);
        for x in n.map(|x| x / len).into_iter().chain(p).chain(q).chain(r) {
            b.extend((x as f32).to_le_bytes());
        }
        b.extend([0, 0]);
    }
    b
}

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
 <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
 <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
</Types>
"#;

const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
 <Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>
"#;

fn zipped(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, body) in files {
        zip.start_file(name.as_str(), opts).map_err(Error::other)?;
        zip.write_all(body)?;
    }
    Ok(zip.finish().map_err(Error::other)?.into_inner())
}

/// All parts side by side, one object each; the slicer spreads them over its beds. Parts printed
/// inside another are one object with it, so each can get a filament of its own.
pub fn threemf(parts: &[&Part]) -> Result<Vec<u8>> {
    let mut x = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<model unit=\"millimeter\" xml:lang=\"en-US\" xmlns=\"http://schemas.microsoft.com/3dmanufacturing/core/2015/02\">\n <metadata name=\"Application\">Shadowgrove</metadata>\n <resources>\n",
    );
    let mut items = String::new();
    let mut at = 0.0;
    let mut id = 0;
    for group in parts.chunk_by(|_, next| next.inside.is_some()) {
        let first = id + 1;
        for p in group {
            id += 1;
            mesh_object(&mut x, id, p);
        }
        if group.len() > 1 {
            id += 1;
            let _ = write!(x, "  <object id=\"{id}\" type=\"model\" name=\"{}\"><components>", group[0].name);
            for part in first..id {
                let _ = write!(x, "<component objectid=\"{part}\"/>");
            }
            x.push_str("</components></object>\n");
        }
        let _ = writeln!(items, "  <item objectid=\"{id}\" transform=\"1 0 0 0 1 0 0 0 1 {at:.3} 0 0\"/>");
        at += group[0].printed().bbox().1[0] + 6.0;
    }
    let _ = write!(x, " </resources>\n <build>\n{items} </build>\n</model>\n");
    zipped(&[
        ("[Content_Types].xml".into(), CONTENT_TYPES.into()),
        ("_rels/.rels".into(), RELS.into()),
        ("3D/3dmodel.model".into(), x.into_bytes()),
    ])
}

fn mesh_object(x: &mut String, id: usize, p: &Part) {
    let m = p.printed();
    // Names are the engine's own: nothing in them needs escaping.
    let _ = writeln!(x, "  <object id=\"{id}\" type=\"model\" name=\"{}\"><mesh><vertices>", p.name);
    for v in &m.positions {
        let _ = writeln!(x, "<vertex x=\"{:.5}\" y=\"{:.5}\" z=\"{:.5}\"/>", v[0], v[1], v[2]);
    }
    x.push_str("</vertices><triangles>\n");
    for t in &m.triangles {
        let _ = writeln!(x, "<triangle v1=\"{}\" v2=\"{}\" v3=\"{}\"/>", t[0], t[1], t[2]);
    }
    x.push_str("</triangles></mesh></object>\n");
}

/// Everything in one ZIP: base and shade as 3MF, each part as STL, and how it goes together (`assembly`, or a
/// translation of it). `project`: the page's own file, if there is one, to go on with this lamp later.
pub fn bundle(parts: &[&Part], guide: &str, project: &str) -> Result<Vec<u8>> {
    let mut files = vec![("ASSEMBLY.md".to_string(), guide.into())];
    if !project.is_empty() {
        files.push(("lamp.shadowgrove.json".into(), project.into()));
    }
    let of = |g: &[Group]| parts.iter().copied().filter(|p| g.contains(&p.group)).collect::<Vec<_>>();
    for (name, group) in [("base", of(&[Group::Base, Group::Cover])), ("shade", of(&[Group::Shade]))] {
        if !group.is_empty() {
            files.push((format!("{name}.3mf"), threemf(&group)?));
        }
    }
    for p in parts {
        files.push((format!("stl/{}.stl", p.file), stl(&p.printed())));
    }
    zipped(&files)
}

/// Something to buy. The page has a sketch for each `id`.
#[derive(Debug, Clone, Serialize)]
pub struct Need {
    pub id: &'static str,
    pub count: u32,
    pub name: String,
    pub text: String,
}

/// What this lamp needs besides the printed parts.
pub fn needs(s: &Spec) -> Vec<Need> {
    let kit = base::kit(s);
    let mut all = Vec::new();
    let mut add = |id, count, name: String, text: String| all.push(Need { id, count, name, text });
    if s.star() {
        add("led", 1, "Star LED, 1 W, 5 V, on a 20 mm board".into(), "A white LED under a clear dome on a star-shaped aluminium board, about 7 mm high, with its own small resistor marked 6R8. Warm white. Not the 3 W or 5 W kind: its glowing spot is larger, and the lamp could not get rid of its heat.".into());
    } else {
        add("led", 1, format!("Wide-angle LED, {:.0} mm", s.led_d), "\"Straw hat\" type, 120 degrees or more, warm white, clear and not frosted. A normal narrow LED does not light the shade. The smaller its yellow spot, the sharper the shadow.".into());
    }
    if s.slotted() {
        add("switch", 1, format!("Push-in switch for a {} mm cutout", s.switch_size()), format!("A rocker switch, for instance: it stays on and clicks into a wall {:.1} mm thick. Its edge stands over by {:.1} mm at most; with its wires it has {:.0} mm of room inside.", kit.floor, s.slot_rim, kit.deep.floor()));
    } else {
        add("switch", 1, format!("Push button for a {} mm hole", s.switch_size()), format!("Latching: it stays on when pressed. Head up to {:.0} mm wide; with its wires it has {:.0} mm of room inside.", s.switch_head, kit.deep.floor()));
    }
    if s.tubed() {
        add("tube", 1, format!("Clear tube, {} x {} mm, {} mm long", s.tube_outer, s.tube_inner, s.tube_length), "Outside and inside diameter. Acrylic, or any other clear, colourless tube, with both ends cut square. Scratches show in the shadow.".into());
    }
    match s.power {
        Power::Battery => {
            let size = if s.star() && s.cells == Cells::Aaa { "AAA" } else { "AA" };
            let n = if s.star() { 3 } else { 2 };
            let [x, y, z] = s.bay().map(f64::floor);
            add("holder", 1, format!("Holder for {n}x {size}, with wires"), format!("Cells side by side, open on one side. At most {x:.0} x {y:.0} x {z:.0} mm."));
            add("cells", n, format!("{size} cell"), "1.5 V each, or rechargeable ones with a little less light.".into());
            if s.star() {
                add("resistor", 1, "Resistor, 33 Ohm".into(), "A quarter watt is enough. It comes on top of the one on the star: without it the star gets hot enough to melt its holder.".into());
            }
        }
        Power::UsbC => {
            let (w, l, h, t) = (s.usb_width, s.usb_length, s.usb_height, s.usb_thickness);
            if s.usb_mount == UsbMount::Board {
                add("usb", 1, format!("USB-C socket board, {w} x {l} mm"), "The first number is the side the socket looks out of, the second how far the board goes in. With the two 5.1 kOhm resistors on it, often marked 512: without them many chargers give no power. Any 5 V charger will do.".into());
            } else {
                add("usb", 1, format!("USB-C socket in a front plate, {w} x {h} mm"), format!("The plate is {t} mm thick; its screw holes stay empty. With the two 5.1 kOhm resistors on it, often marked 512: without them many chargers give no power. Any 5 V charger will do."));
            }
            if s.star() {
                add("resistor", 1, "Resistor, 47 Ohm".into(), "A quarter watt is enough. It comes on top of the one on the star: without it the star gets hot enough to melt its holder.".into());
            } else {
                add("resistor", 1, "Resistor, 100 to 150 Ohm".into(), "A quarter watt is enough. Without it the LED burns out.".into());
            }
        }
    }
    if s.magnets {
        let n = kit.magnets.len() as u32;
        add("magnets", 2 * n, format!("Magnet, {:.0} x {:.0} mm", s.magnet_d, s.magnet_h), format!("Round and flat: {n} for the base and {n} for each shade."));
    }
    if s.mode != Mode::Ceiling {
        add("screws", 2, "Wall screw".into(), if s.cornered() {
            format!("Shaft up to 4 mm, head 5 to 8 mm wide. One in each wall, level, {:.0} mm from the corner.", kit.hook[0])
        } else {
            format!("Shaft up to 4 mm, head 5 to 8 mm wide. Level, {:.0} mm apart.", 2.0 * kit.hook[0])
        });
    }
    add("wire", 1, "Thin wire, heat-shrink tube, glue".into(), "About half a metre of two-core wire. Superglue for the magnets and the printed parts.".into());
    all
}

/// One step of putting the lamp together. The page shows a step by its `id`.
#[derive(Debug, Clone, Serialize)]
pub struct Step {
    pub id: &'static str,
    pub title: &'static str,
    pub text: String,
}

/// How this lamp goes together. `inlay`: its cover shows the picture.
///
/// The cover's hole only fits the stem: it has to be on the stem before the light is.
pub fn steps(s: &Spec, inlay: bool) -> Vec<Step> {
    let ceiling = s.mode == Mode::Ceiling;
    let battery = s.power == Power::Battery;
    let mut all = Vec::new();
    let mut add = |id, title, text: &str| all.push(Step { id, title, text: text.into() });
    if s.cornered() {
        add("halves", "Glue the base together", "Glue on the walls along the fold: the pegs of the right half go into the holes of the left one. Hold it in a corner of the room or a box while it dries, so that it gets a right angle.");
    }
    if s.slotted() {
        add("switch", "Fit the switch", "Push it into the base from outside until it clicks. If it does not hold, fix it from inside with a little glue.");
    } else {
        add("switch", "Fit the push button", "Push it into the base from outside and screw its nut on from inside.");
    }
    if battery {
        add("power", "Fit the battery holder", "Push it into its box from behind. Its wires go through the slot into the base.");
    } else {
        let wires = "Solder a wire to + (V or VBUS) and one to - (G or GND) first; the other contacts stay empty.";
        if s.usb_mount == UsbMount::Board {
            add("power", "Fit the USB-C board", &format!("{wires} Then glue the board onto its bench between the two rails, socket in the opening."));
        } else {
            add("power", "Fit the USB-C socket", &format!("{wires} Then push the plate into its slot from above, socket outwards, with a drop of glue at each end."));
        }
    }
    let star = "Solder a long, thin wire to a + pad on the front of the star and one to the - pad opposite it. Keep the joints flat, leave the small resistor on the board as it is, and mark the wire from +. ";
    if s.star() && ceiling {
        add("seat", "Fit the star LED", &format!("{star}Lead each wire over the edge, through the notch just to the left of its pad, and down through the seat. Lay the star in, light upwards, those two notches over the grooves, with a drop of glue at its edge."));
    } else if s.star() {
        add("led", "Fit the star LED", &format!("{star}Lead both wires through the {}, then lay the star on its ledge, light towards the wall, each wire in its groove.", if s.tubed() { "plug from above" } else { "plate from above" }));
        if s.tubed() {
            add("tube", "Fit the clear tube", "Lead the wires down through the tube and its foot. Put a little glue on the tube's upper edge and set the plug on it: it sits loosely in the tube, its rim rests on the edge. Then push the tube into the foot, with glue if it is loose. Take clear glue: superglue clouds acrylic.");
        } else {
            add("cage", "Put the plate on the cage", "It sits on the shoulders of the two posts. Lead each wire down along the inside of its post, right in front of it: there it throws no shadow of its own.");
        }
    } else if ceiling {
        add("seat", "Fit the LED", "Push it into its seat, light upwards, legs down through the hole. Solder a long wire to each leg, insulate both joints, and mark the wire of the long leg.");
    } else if s.tubed() {
        add("led", "Fit the LED", "Push it into its plug from above, light towards the wall. Bend each leg outwards along its slot and down through the notch at its end. Solder a long, thin wire to each leg, insulate both joints, and mark the wire of the long leg.");
        add("tube", "Fit the clear tube", "Lead the wires down through the tube and its foot. Put a little glue on the tube's upper edge and set the plug on it: it sits loosely in the tube, its rim rests on the edge. Then push the tube into the foot, with glue if it is loose. Take clear glue: superglue clouds acrylic.");
    } else {
        add("led", "Fit the LED", "Push it into its plate from above, light towards the wall. Bend each leg outwards over one arm of the plate and down past its end.");
        add("cage", "Put the plate on the cage", "It sits on the two posts, the legs run down along them. Solder a long wire to each leg, insulate both joints, and mark the wire of the long leg.");
    }
    add("thread", if s.cornered() { "Wires and light onto the stem" } else { "Cover first, then the light" }, if s.cornered() { "Lead the wires down the stem and out through the window at its foot, then push the light onto the stem." } else { "Slide the cover onto the stem from above, its rim downwards: later it no longer fits over the light. Lead the wires down the stem and out through the window at its foot, then push the light onto the stem." });
    if !ceiling {
        let cap = if s.tubed() { "Push the cap over the rim and the end of the tube." } else if s.star() { "Push the cap into the plate: its ring holds the star down." } else { "Push the cap over the plate." };
        let turned = if s.pictured_cap() { " Turn it so that its picture goes on with the one on the cover." } else { "" };
        add("cap", "Close the light", &format!("{cap}{turned}"));
    }
    let place = if s.cornered() { "in front of" } else { "beside" };
    let (plus, minus) = if s.star() { ("the wire from +", "wire from -") } else { ("the long leg", "short leg") };
    add("wire", "Solder and test", &if battery && s.star() {
        format!("The stem still lies {place} the base. Battery plus to the resistor, resistor to the switch, switch to {plus}, {minus} to battery minus. Insulate every joint. Then switch it on: the LED has to light up. If it stays dark, its two wires are swapped. Switch it off again.")
    } else if battery {
        format!("The stem still lies {place} the base. Battery plus to the switch, switch to {plus}, {minus} to battery minus. Insulate every joint. Then switch it on: the LED has to light up. If it stays dark, its two wires are swapped. Switch it off again.")
    } else {
        format!("The stem still lies {place} the base. Socket plus to the resistor, resistor to the switch, switch to {plus}, {minus} to socket minus. Insulate every joint, then plug it in and switch it on: the LED has to light up. If it stays dark, its two wires are swapped. Switch it off again and unplug it.")
    });
    add("close", "Close the base", if s.cornered() {
        "Put the stem into its seat in the fold, its window down, tuck the wires in. The light does not fit through the cover: slide a half in from each side, along its wall up to the stem, and press it down."
    } else {
        "Put the stem into its seat, tuck the wires in and press the cover on."
    });
    if s.magnets {
        add("magnets", "Glue in the magnets", "Into the cover from above, into the frame from below. Check that each pair attracts before the glue sets.");
    }
    if inlay && s.cover_picture == CoverPicture::Glued {
        add("picture", "Glue the picture onto the cover", "Each piece has its own shallow pocket. Smooth side up.");
    }
    if s.glued() {
        let numbers = if s.side_numbers && !s.round() { " Each has its number inside, near the lower edge." } else { "" };
        let sides = match (s.cornered(), s.pointed) {
            (true, _) if s.round() => "Along the fold, where their edges are slanted. Put them together on the base, there they get the right angle.",
            (true, true) => "At their slanted edges: side 1 is the lower right one, the next ones follow counter-clockwise as seen from the front. Put them together on the base, there they get the right angle.",
            (true, false) => "At their slanted edges: side 1 below, the next ones counter-clockwise as seen from the front. Put them together on the base, there they get the right angle.",
            (false, true) => "At their slanted edges: side 1 is the lower right one, the next ones follow counter-clockwise as seen from the front. A rubber band holds them while they dry.",
            (false, false) => "At their slanted edges: side 1 below, the next ones counter-clockwise as seen from the front. A rubber band holds them while they dry.",
        };
        add("sides", if s.round() { "Glue the halves of the shade together" } else { "Glue the sides together" }, &format!("{sides}{numbers}"));
    }
    if s.magnets {
        add("frame", "Glue the frame into the shade", "Magnets towards the base: put the frame on the base, slide the shade over it, then lift both off together.");
    }
    if ceiling {
        add("disc", "Lay in the picture", "The disc lies loosely in the top of the shade.");
    }
    add("shade", "Put the shade on", if s.magnets {
        "The magnets hold it. For another picture lift it off and put the next one on."
    } else {
        "Push it over the base as far as it goes. A few dots of glue keep it there."
    });
    add("trial", "Test it for two hours", "This is a must for every lamp. Lay it on a surface that cannot burn, switch it on and stay with it for two hours. If something gets too hot to touch, smells or goes soft, switch it off, disconnect it and find the cause. Do not use it before that is solved.");
    if ceiling {
        add("done", "Switch it on", &format!("Stand it on a table, {:.2} m below the ceiling.", s.ceiling / 1000.0));
    } else {
        let text = if s.cornered() {
            format!("One in each wall, level and {:.0} mm from the corner. Leave their heads about 3 mm off the wall.", s.hook()[0])
        } else {
            format!("Two, level and {:.0} mm apart. Leave their heads about 3 mm off the wall.", 2.0 * s.hook()[0])
        };
        add("screws", "Put the screws in the wall", &text);
        add("done", "Hang it up", if s.cornered() {
            "Push the lamp straight into the corner over both heads, let it down and switch it on."
        } else {
            "Put the lamp over both heads, let it down and switch it on."
        });
    }
    all
}

pub fn assembly(s: &Spec, parts: &[&Part]) -> String {
    let ceiling = s.mode == Mode::Ceiling;
    let mut t = String::from("# Shadowgrove lamp\n\n## Print\n\nThe files already lie the right way on the bed.\n\n| Part | Size (mm) |\n|---|---|\n");
    for p in parts {
        let b = p.size();
        let _ = writeln!(t, "| {} | {:.1} x {:.1} x {:.1} |", p.name, b[0], b[1], b[2]);
    }
    t.push_str("\nBlack or another opaque filament for the shade. ");
    t.push_str(if s.cornered() && s.round() {
        "A round shade comes in two halves. Print them with adaptive layer height. Supports help with complex pictures.\n"
    } else if s.standing() && !ceiling {
        "The shade stands upright and needs supports in its openings.\n"
    } else {
        "No supports needed for the shade.\n"
    });
    let inlay = parts.iter().find(|p| p.file.starts_with("cover-picture"));
    if inlay.is_some() {
        t.push_str(&if s.cover_picture == CoverPicture::Inlay {
            let cap = if s.pictured_cap() { " The cap and its picture go the same way." } else { "" };
            format!("\nThe cover has two colours: light for the cover, the shade's colour for the cover picture in it. In base.3mf both are one object with two parts; give each its filament. With the STL files, open cover.stl and cover-picture.stl together as one object with several parts. Only the first {:.1} mm change colour.{cap}\n", s.cover_depth)
        } else {
            "\nPrint the cover in a light colour and the cover picture in the shade's colour. Leave its pieces as they lie: they are in the right order.\n".into()
        });
    }
    t.push_str("\n## Buy\n\n");
    for n in needs(s) {
        let _ = writeln!(t, "- {} x {}. {}", n.count, n.name, n.text);
    }
    t.push_str("\n## Wiring\n\n");
    t.push_str(match s.power {
        Power::Battery if s.star() => "Battery plus -> 33 Ohm resistor -> switch -> + of the star. - of the star -> battery minus.\n\nThree cells give 4.5 V; two would be too weak for the star. The 33 Ohm keep it at some 40 mA with fresh cells: enough for this lamp, and it stays cool. Do not leave them out: in its printed holder the star would get too hot.\n",
        Power::UsbC if s.star() => "Socket plus (5 V) -> 47 Ohm resistor -> switch -> + of the star. - of the star -> socket minus.\n\nThe star could run on 5 V by itself, but at full power it needs a heat sink, and here it sits in plastic. The 47 Ohm keep it at some 40 mA: enough for this lamp, and it stays cool. Insulate every joint before you plug it in.\n",
        Power::Battery => "Battery plus -> switch -> long leg of the LED. Short leg -> battery minus.\n\nTwo AA cells give 3 V, about what a white LED needs, so no resistor is used. Check your LED's data: if it is rated below 3 V, add a small resistor (10 to 47 Ohm).\n",
        Power::UsbC => "Socket plus (5 V) -> resistor -> switch -> long leg of the LED. Short leg -> socket minus.\n\nThe resistor is not optional: straight on 5 V the LED burns out. Insulate every joint before you plug it in.\n",
    });
    t.push_str("\n## Put it together\n\n");
    for (i, p) in steps(s, inlay.is_some()).iter().enumerate() {
        let _ = writeln!(t, "{}. **{}.** {}", i + 1, p.title, p.text);
    }
    // The page's "Safety" says the same, word for word.
    t.push_str("\n## Safety\n\nShadowgrove is a hobby project. A lamp from it is not a tested or certified product. You build, wire and use it at your own responsibility.\n\n- Use the parts and resistors from the list, and a USB power supply from a maker you trust.\n- Never cover the lamp. Switch it off when you go out or to sleep.\n- It is made for dry rooms, not for the bathroom or outdoors.\n\nPlans, files and texts come without warranty. As far as the law allows, there is no liability for damage from building or using a lamp. Rights that the law gives you in any case stay as they are. If you sell lamps, you are the one who has to follow the product and safety rules of your country.\n");
    if ceiling {
        let _ = write!(t, "\nMade for a ceiling {:.2} m above the table. At another distance the picture is larger or smaller, but still right.\n", s.ceiling / 1000.0);
    }
    t
}

/// What the test print's holes and bars mean.
pub fn test_note(s: &Spec) -> String {
    let list = |v: &[f64]| v.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(", ");
    format!(
        "# Test print\n\n- The sign beside each row says what to try there: the switch ({} mm), a magnet, the LED. The columns with 1 to 4 dots have {} mm play. Enter the play that fits.\n- The bars in the window are {} mm wide, narrow to wide. Take the narrowest that printed cleanly as bridge width.\n- Hold the window between LED and wall, as far from the LED as the shade will be: a bar you cannot see in the shadow makes an invisible bridge.\n",
        s.switch_size(), list(&base::TEST_PLAY), list(&base::TEST_BARS)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stl_has_the_size_its_header_says() {
        let m = base::test_print(&Spec::default()).printed();
        assert_eq!(stl(&m).len(), 84 + 50 * m.triangles.len());
    }

    #[test]
    fn stl_leaves_out_what_rounding_collapses() {
        let m = TriMesh {
            positions: vec![[100.0, 0.0, 0.0], [100.0 + 1e-9, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
        };
        assert_eq!(stl(&m)[80..84], 1u32.to_le_bytes());
    }
}
