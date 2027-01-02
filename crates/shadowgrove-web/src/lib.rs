//! The engine behind a handful of C functions, so the browser needs no generated glue.
//!
//! Every answer is one buffer: a little-endian u32 with the length of a JSON text, the text
//! (padded to 4 bytes), then raw data. The caller frees it with `release`.

use std::cell::RefCell;

use serde::Serialize;
use serde_json::{Value, json};
use shadowgrove_core::{Group, Part, Pattern, Picture, Spec, base, build_shade, export, patterns};

#[derive(Default)]
struct State {
    picture: Picture,
    shade: Vec<Part>,
    base: Vec<Part>,
    test: Vec<Part>,
    spec: Spec,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

/// Memory for the caller to fill; taken back by the call it is handed to.
#[unsafe(no_mangle)]
pub extern "C" fn reserve(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()).cast()
}

/// # Safety
/// `ptr` and `len` must come from `reserve` or from an answer of this module, once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn release(ptr: *mut u8, len: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
}

/// # Safety
/// As for `release`.
unsafe fn take(ptr: *mut u8, len: usize) -> Vec<u8> {
    unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) }.into_vec()
}

/// Address in the upper, length in the lower half.
fn answer(head: &Value, body: &[u8]) -> u64 {
    let mut text = head.to_string().into_bytes();
    text.resize(text.len().next_multiple_of(4), b' ');
    let mut out = Vec::with_capacity(4 + text.len() + body.len());
    out.extend((text.len() as u32).to_le_bytes());
    out.extend(text);
    out.extend(body);
    let len = out.len() as u64;
    let ptr = Box::into_raw(out.into_boxed_slice()).cast::<u8>() as usize as u64;
    ptr << 32 | len
}

fn failed(what: impl std::fmt::Display) -> u64 {
    answer(&json!({ "error": what.to_string() }), &[])
}

#[derive(Serialize)]
struct PartHead<'a> {
    name: &'a str,
    file: &'a str,
    group: Group,
    count: u32,
    points: usize,
    triangles: usize,
    size: [f64; 3],
    turn: [[f64; 4]; 3],
    /// Printed inside the part before it.
    inside: bool,
    fits: bool,
    closed: bool,
    /// Weight if printed solid, PLA.
    grams: f64,
}

fn describe(parts: &[Part], bed: [f64; 3]) -> (Value, Vec<u8>) {
    let mut body = Vec::new();
    let heads: Vec<PartHead> = parts
        .iter()
        .map(|p| {
            for v in p.mesh.positions.iter().flatten() {
                body.extend((*v as f32).to_le_bytes());
            }
            for i in p.mesh.triangles.iter().flatten() {
                body.extend(i.to_le_bytes());
            }
            let size = p.size();
            PartHead {
                name: &p.name,
                file: &p.file,
                group: p.group,
                count: p.count,
                points: p.mesh.positions.len(),
                triangles: p.mesh.triangles.len(),
                size,
                turn: p.turn,
                inside: p.inside.is_some(),
                fits: Part::fits(size, bed),
                closed: p.mesh.is_closed(),
                grams: p.mesh.volume() * 1.24e-3,
            }
        })
        .collect();
    (json!(heads), body)
}

/// The picture as 8-bit darkness, rows from the top. `round` as in `Picture`.
///
/// # Safety
/// `ptr` must come from `reserve(w * h)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_picture(ptr: *mut u8, w: usize, h: usize, round: f64) -> u64 {
    let bytes = unsafe { take(ptr, w * h) };
    match Picture::from_bytes(w, h, &bytes) {
        Some(p) => {
            STATE.with_borrow_mut(|s| s.picture = Picture { round, ..p });
            answer(&json!({}), &[])
        }
        None => failed("The picture is empty."),
    }
}

/// Draws a pattern, makes it the picture and returns it.
///
/// # Safety
/// `ptr` must come from `reserve(len)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn draw_pattern(ptr: *mut u8, len: usize) -> u64 {
    match serde_json::from_slice::<Pattern>(&unsafe { take(ptr, len) }) {
        Ok(p) => {
            let pic = patterns::make(&p);
            let a = answer(&json!({ "w": pic.w, "h": pic.h, "ring": p.kind.ring(), "round": pic.round }), &pic.to_bytes());
            STATE.with_borrow_mut(|s| s.picture = pic);
            a
        }
        Err(e) => failed(e),
    }
}

/// Builds `what` (0: shade, 1: base, 2: test print) from a spec.
///
/// # Safety
/// `ptr` must come from `reserve(len)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn build(what: u32, ptr: *mut u8, len: usize) -> u64 {
    let spec = match serde_json::from_slice::<Spec>(&unsafe { take(ptr, len) }) {
        Ok(s) => s,
        Err(e) => return failed(e),
    };
    let (spec, notes) = spec.sanitized();
    STATE.with_borrow_mut(|s| {
        let mut report = Value::Null;
        let parts = match what {
            0 => {
                let (parts, r) = build_shade(&spec, &s.picture);
                report = json!(r);
                s.shade = parts;
                &s.shade
            }
            1 => {
                s.base = base::build(&spec, &s.picture);
                &s.base
            }
            _ => {
                s.test = vec![base::test_print(&spec)];
                &s.test
            }
        };
        let (heads, body) = describe(parts, spec.bed);
        let a = answer(&json!({
            "parts": heads, "report": report, "spec": spec, "notes": notes,
            "least_half": base::least_half(&spec).ceil(),
            "ranges": spec.ranges(),
            "switch": { "angle": spec.switch_angle(), "z": spec.switch_z(), "from": spec.switch_from() },
            "steps": export::steps(&spec, s.base.iter().any(|p| p.file.starts_with("cover-picture"))),
            "needs": export::needs(&spec),
            "kit": base::kit(&spec),
        }), &body);
        s.spec = spec;
        a
    })
}

/// A file from what was built last. `what`: "guide", "bundle" with the guide from its second line on and, after a zero, the page's project, "shade", "base", "test", or a part's file name.
///
/// # Safety
/// `ptr` must come from `reserve(len)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file(ptr: *mut u8, len: usize) -> u64 {
    let what = String::from_utf8(unsafe { take(ptr, len) }).unwrap_or_default();
    STATE.with_borrow(|s| {
        let real = |p: &&Part| p.group != Group::Loose;
        let shade: Vec<&Part> = s.shade.iter().filter(real).collect();
        let base: Vec<&Part> = s.base.iter().collect();
        let every: Vec<&Part> = base.iter().chain(&shade).copied().collect();
        // The guide comes back in the user's language.
        let (what, guide) = what.split_once('\n').unwrap_or((&what, ""));
        let made = match what {
            "guide" => Ok(("ASSEMBLY.md".to_string(), export::assembly(&s.spec, &every).into_bytes())),
            "bundle" => guide.split_once('\0').map_or_else(|| export::bundle(&every, guide, ""), |(guide, project)| export::bundle(&every, guide, project)).map(|b| ("shadowgrove-lamp.zip".to_string(), b)),
            "shade" => export::threemf(&shade).map(|b| ("shadowgrove-shade.3mf".into(), b)),
            "base" => export::threemf(&base).map(|b| ("shadowgrove-base.3mf".into(), b)),
            "test" => Ok(("shadowgrove-test-print.stl".into(), s.test.iter().map(|p| export::stl(&p.printed())).next().unwrap_or_default())),
            name => match every.iter().find(|p| p.file == name) {
                Some(p) => Ok((format!("{name}.stl"), export::stl(&p.printed()))),
                None => return failed("There is no such part."),
            },
        };
        match made {
            Ok((name, bytes)) => answer(&json!({ "name": name, "note": (what == "test").then(|| export::test_note(&s.spec)) }), &bytes),
            Err(e) => failed(e),
        }
    })
}
