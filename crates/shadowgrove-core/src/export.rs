//! Files for the slicer.

use std::fmt::Write as _;
use std::io::{Cursor, Error, Result, Write as _};

use crate::mesh::TriMesh;
use crate::spec::{Mode, Power, Spec};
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

/// All parts side by side, one object each; the slicer spreads them over its beds.
pub fn threemf(parts: &[&Part]) -> Result<Vec<u8>> {
    let mut x = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<model unit=\"millimeter\" xml:lang=\"en-US\" xmlns=\"http://schemas.microsoft.com/3dmanufacturing/core/2015/02\">\n <metadata name=\"Application\">Shadowgrove</metadata>\n <resources>\n",
    );
    let mut items = String::new();
    let mut at = 0.0;
    for (i, p) in parts.iter().enumerate() {
        let m = p.printed();
        // Names are the engine's own: nothing in them needs escaping.
        let _ = writeln!(x, "  <object id=\"{}\" type=\"model\" name=\"{}\"><mesh><vertices>", i + 1, p.name);
        for v in &m.positions {
            let _ = writeln!(x, "<vertex x=\"{:.5}\" y=\"{:.5}\" z=\"{:.5}\"/>", v[0], v[1], v[2]);
        }
        x.push_str("</vertices><triangles>\n");
        for t in &m.triangles {
            let _ = writeln!(x, "<triangle v1=\"{}\" v2=\"{}\" v3=\"{}\"/>", t[0], t[1], t[2]);
        }
        x.push_str("</triangles></mesh></object>\n");
        let _ = writeln!(items, "  <item objectid=\"{}\" transform=\"1 0 0 0 1 0 0 0 1 {at:.3} 0 0\"/>", i + 1);
        at += m.bbox().1[0] + 6.0;
    }
    let _ = write!(x, " </resources>\n <build>\n{items} </build>\n</model>\n");
    zipped(&[
        ("[Content_Types].xml".into(), CONTENT_TYPES.into()),
        ("_rels/.rels".into(), RELS.into()),
        ("3D/3dmodel.model".into(), x.into_bytes()),
    ])
}

/// Everything in one ZIP: base and shade as 3MF, each part as STL, and how it goes together.
pub fn bundle(s: &Spec, parts: &[&Part]) -> Result<Vec<u8>> {
    let mut files = vec![("ASSEMBLY.md".to_string(), assembly(s, parts).into_bytes())];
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

pub fn assembly(s: &Spec, parts: &[&Part]) -> String {
    let ceiling = s.mode == Mode::Ceiling;
    let mut t = String::from("# Shadowgrove lamp\n\n## Print\n\nThe files already lie the right way on the bed.\n\n| Part | Size (mm) |\n|---|---|\n");
    for p in parts {
        let b = p.printed().bbox().1;
        let _ = writeln!(t, "| {} | {:.1} x {:.1} x {:.1} |", p.name, b[0], b[1], b[2]);
    }
    t.push_str("\nBlack or another opaque filament for the shade. ");
    t.push_str(if s.standing() && !ceiling {
        "The shade stands upright and needs supports in its openings.\n"
    } else {
        "No supports needed for the shade.\n"
    });
    let _ = write!(
        t,
        "\n## Buy\n\n- 1 wide-angle LED, {:.0} mm \"straw hat\", 120 degrees or more, warm white. A normal narrow LED does not light the shade.\n- 1 latching push button for a {:.0} mm hole\n- Two thin wires, heat-shrink tube, glue\n",
        s.led_d, s.switch_hole
    );
    if s.magnets {
        let n = if s.round() { 4 } else { s.sides };
        let _ = writeln!(t, "- {} magnets, {:.0} x {:.0} mm ({n} for the base, {n} for each shade)", 2 * n, s.magnet_d, s.magnet_h);
    }
    t.push_str(match s.power {
        Power::Battery => "- 1 holder for 2x AA, side by side, with wires (up to 60 x 33 x 16 mm)\n",
        Power::UsbC => "- 1 USB-C socket board (up to 19 mm wide) with the two 5.1 kOhm resistors already on it\n- 1 resistor, 100 to 150 Ohm\n",
    });
    t.push_str("\n## Wiring\n\n");
    t.push_str(match s.power {
        Power::Battery => "Battery plus -> switch -> long leg of the LED. Short leg -> battery minus.\n\nTwo AA cells give 3 V, about what a white LED needs, so no resistor is used. Check your LED's data: if it is rated below 3 V, add a small resistor (10 to 47 Ohm).\n",
        Power::UsbC => "Socket plus (5 V) -> resistor -> switch -> long leg of the LED. Short leg -> socket minus.\n\nThe resistor is not optional: straight on 5 V the LED burns out. Insulate every joint before you plug it in.\n",
    });
    t.push_str("\n## Put it together\n\n1. Screw the push button into the base, nut inside.\n");
    t.push_str(match s.power {
        Power::Battery => "2. Push the battery holder into its box from behind; its wires go through the slot.\n",
        Power::UsbC => "2. Glue the USB-C board onto its bench, socket in the opening.\n",
    });
    t.push_str(if ceiling {
        "3. Put the LED into its seat, light upwards, legs down through the stem. Push the seat onto the stem.\n"
    } else {
        "3. Push the LED into its plate from above, light towards the wall. Bend each leg outwards over one arm of the plate. Put the plate onto the two posts of the cage, lead the legs down along the posts, solder the wires and lead them down the stem. Push the cage onto the stem and the cap over the plate.\n"
    });
    t.push_str("4. Lead the wires out through the window at the foot of the stem and put the stem into its seat.\n5. Solder everything, test it, then press the cover on.\n");
    let mut n = 6;
    let mut step = |t: &mut String, text: &str| {
        let _ = writeln!(t, "{n}. {text}");
        n += 1;
    };
    if s.magnets {
        step(&mut t, "Glue the magnets into the cover and the frame. Check that each pair attracts before the glue sets.");
    }
    if !s.standing() && !ceiling {
        step(&mut t, "Glue the sides together at their slanted edges, side 1 below, the next ones counter-clockwise as seen from the front. A rubber band holds them while they dry.");
    }
    if s.magnets {
        step(&mut t, "Glue the frame into the shade, magnets towards the base: put it on the base, slide the shade over it, then lift both off together.");
    }
    if ceiling {
        step(&mut t, "Lay the picture disc into the top of the shade.");
        let _ = write!(t, "\nMade for a ceiling {:.2} m above the table. At another distance the picture is larger or smaller, but still right.\n", s.ceiling / 1000.0);
    } else {
        let _ = write!(t, "\nHang it on two screws {:.0} mm apart, level.\n", (s.base_half() - 9.5) * 2.0);
        if s.mode == Mode::Corner {
            let _ = writeln!(t, "The middle of the lamp belongs {:.0} mm from the second wall.", s.corner);
        }
    }
    t
}

/// What the test print's holes and bars mean.
pub fn test_note(s: &Spec) -> String {
    let list = |v: &[f64]| v.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(", ");
    format!(
        "# Test print\n\n- Holes with 1 to 4 dots have {} mm play. Try the switch ({:.0} mm), a magnet and the LED. Enter the play that fits.\n- The bars in the window are {} mm wide, narrow to wide. Take the narrowest that printed cleanly as bridge width.\n- Hold the window between LED and wall, as far from the LED as the shade will be: a bar you cannot see in the shadow makes an invisible bridge.\n",
        list(&base::TEST_PLAY), s.switch_hole, list(&base::TEST_BARS)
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
