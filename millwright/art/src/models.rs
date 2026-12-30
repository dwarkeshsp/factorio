//! Every machine, item, plant and creature, built from solid shapes.
use crate::solid::*;
use std::f32::consts::{PI, TAU};

pub struct Job { pub key: String, pub w: f32, pub h: f32, pub top: f32, pub s: Solid, pub shadow: bool, pub scale: f32 }
pub(crate) type Jobs = Vec<Job>;
const F: u32 = 8;

pub(crate) fn put(j: &mut Jobs, key: String, w: f32, h: f32, top: f32, s: Solid) { j.push(Job { key, w, h, top, s, shadow: true, scale: 1.0 }); }
pub(crate) fn turned(j: &mut Jobs, name: &str, w: f32, h: f32, top: f32, dirs: u8, f: u32, state: &str, s: &Solid) {
    for d in 0..dirs { let (tw, th) = if d % 2 == 1 { (h, w) } else { (w, h) }; put(j, format!("{name}/{d}/{f}{state}"), tw, th, top, s.quarter(w, h, d)); }
}
#[allow(dead_code)]
pub(crate) struct Pal { pub iron: Mat, pub dark: Mat, pub black: Mat, pub bright: Mat, pub copper: Mat, pub yellow: Mat, pub rubber: Mat, pub brass: Mat, pub glass: Mat, pub fire: Mat, pub ember: Mat }
pub(crate) fn pal() -> Pal { Pal { iron: mat(0x8a8d8c, 0.7), dark: mat(0x4a4a48, 0.55), black: mat(0x1d1c1b, 0.2), bright: mat(0x9a9d9b, 0.75), copper: mat(0xb8713f, 0.8), yellow: mat(0xd9a02b, 0.3), rubber: mat(0x2b2a29, 0.05), brass: mat(0xb39a55, 0.8), glass: mat(0x3d86a8, 0.6).clean(), fire: mat(0xff7a14, 0.0).clean().glow(1.3), ember: mat(0x2a1712, 0.0) } }

pub(crate) fn flange(s: &mut Solid, x: f32, y: f32, d: u8, p: &Pal) {
    // A pipe stub leaving the edge of a machine: (x, y) is the middle of the edge tile's outer side.
    let (dx, dy) = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)][d as usize];
    s.tube([x - dx * 0.55, y - dy * 0.55, 0.3], [x, y, 0.3], 0.18, p.iron).tube([x - dx * 0.13, y - dy * 0.13, 0.3], [x - dx * 0.02, y - dy * 0.02, 0.3], 0.245, p.dark);
}
#[allow(dead_code)]
fn rivets(s: &mut Solid, x0: f32, y0: f32, x1: f32, y1: f32, z: f32, n: i32, m: Mat) { for i in 0..n { let t = i as f32 / (n - 1).max(1) as f32; s.ball([x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, z], 0.035, m); } }

fn assembler(tier: u32, f: u32) -> Solid {
    let p = pal();
    let body = [mat(0x77756c, 0.55), mat(0x3f6c94, 0.5), mat(0x86813a, 0.5)][tier as usize - 1];
    let trim = [mat(0x5b574d, 0.5), mat(0x2d4f70, 0.5), mat(0x5f5c27, 0.5)][tier as usize - 1];
    let mut s = Solid::new();
    s.bx([0.14, 0.14, 0.0], [2.72, 2.72, 0.24], 0.06, p.dark);
    s.bx([0.3, 0.3, 0.1], [2.4, 2.4, 0.86], 0.14, body);
    s.bx([0.62, 0.62, 0.72], [1.76, 1.76, 0.6], 0.1, p.black).cut();
    s.bx([0.62, 0.62, 0.55], [1.76, 1.76, 0.18], 0.02, p.black);
    for (x, y) in [(0.36, 0.36), (2.64, 0.36), (0.36, 2.64), (2.64, 2.64)] { s.cyl([x, y, 0.0], 0.2, 1.08, 0.05, trim).cyl([x, y, 1.05], 0.12, 0.1, 0.02, p.bright); }
    let t = f as f32 / F as f32;
    s.gear([1.38, 1.36, 0.92], 0.62, 10, 0.2, t * TAU / 10.0, p.bright).cyl([1.38, 1.36, 0.7], 0.2, 0.42, 0.04, p.dark).cyl([1.38, 1.36, 1.1], 0.09, 0.08, 0.02, p.brass);
    s.gear([2.08, 1.98, 0.92], 0.3, 6, 0.16, -t * TAU / 6.0 + 0.3, p.brass).cyl([2.08, 1.98, 0.7], 0.1, 0.4, 0.02, p.dark);
    if tier > 1 { s.gear([0.86, 2.0, 0.9], 0.26, 6, 0.14, -t * TAU / 6.0, p.copper).cyl([0.86, 2.0, 0.7], 0.09, 0.36, 0.02, p.dark); s.bx([1.05, 0.34, 0.9], [0.9, 0.24, 0.34], 0.05, trim).cyl([1.5, 0.46, 1.2], 0.12, 0.22, 0.03, p.bright); }
    if tier > 2 { s.tube([2.7, 0.9, 0.7], [2.7, 2.1, 0.7], 0.14, p.copper).tube([0.3, 0.9, 0.7], [0.3, 2.1, 0.7], 0.14, p.copper); }
    // The front: a vent, a control box and a painted edge.
    for i in 0..5 { s.bx([0.78 + i as f32 * 0.16, 2.6, 0.3], [0.08, 0.16, 0.42], 0.01, p.black).cut(); }
    s.bx([1.78, 2.62, 0.3], [0.52, 0.16, 0.42], 0.03, p.dark).bx([1.86, 2.74, 0.5], [0.16, 0.06, 0.12], 0.01, mat(0x58d06a, 0.0).clean().glow(0.7)).bx([2.08, 2.74, 0.5], [0.14, 0.06, 0.12], 0.01, mat(0xd8a23a, 0.0).clean().glow(0.5));
    s.tube([0.16, 0.9, 0.34], [0.16, 2.1, 0.34], 0.1, p.iron).tube([2.84, 0.9, 0.34], [2.84, 2.1, 0.34], 0.1, p.iron);
    rivets(&mut s, 0.62, 0.42, 2.38, 0.42, 0.96, 8, p.bright);
    s
}

fn drill(f: u32, on: bool) -> Solid {
    let p = pal();
    let (teal, t) = (mat(0x4c7f78, 0.45), f as f32 / F as f32);
    let mut s = Solid::new();
    for (x, y, w, h) in [(0.1, 0.1, 2.8, 0.34), (0.1, 2.56, 2.8, 0.34), (0.1, 0.1, 0.34, 2.8), (2.56, 0.1, 0.34, 2.8)] { s.bx([x, y, 0.0], [w, h, 0.34], 0.05, p.dark); }
    for (x, y) in [(0.34, 0.34), (2.66, 0.34), (0.34, 2.66), (2.66, 2.66)] { s.bx([x - 0.22, y - 0.22, 0.0], [0.44, 0.44, 0.62], 0.06, teal).cyl([x, y, 0.55], 0.12, 0.16, 0.03, p.bright); s.rod([x, y, 0.55], [1.5 + (x - 1.5) * 0.35, 1.5 + (y - 1.5) * 0.35, 1.18], 0.1, 0.1, p.iron); }
    // The spinning head in the pit.
    let spin = if on { t * TAU / 3.0 } else { 0.0 };
    for i in 0..3 { let a = spin + i as f32 * TAU / 3.0; s.rod([1.5, 1.5, 0.3], [1.5 + a.cos() * 0.86, 1.5 + a.sin() * 0.86, 0.12], 0.14, 0.1, p.bright); s.cone([1.5 + a.cos() * 0.84, 1.5 + a.sin() * 0.84, 0.05], 0.16, 0.05, 0.28, p.brass); }
    s.cyl([1.5, 1.5, 0.1], 0.34, 0.75, 0.04, p.dark);
    // The motor on top.
    s.cyl([1.5, 1.5, 0.98], 0.64, 0.24, 0.05, teal).cyl([1.5, 1.5, 1.18], 0.44, 0.42, 0.08, teal).cyl([1.5, 1.5, 1.56], 0.24, 0.14, 0.03, p.bright);
    s.gear([1.5, 1.5, 1.28], 0.54, 12, 0.08, if on { t * TAU / 12.0 } else { 0.0 }, p.iron);
    s.bx([1.84, 1.3, 1.0], [0.42, 0.42, 0.34], 0.05, p.yellow);
    // The chute the ore leaves by.
    s.bx([1.16, -0.04, 0.12], [0.68, 0.7, 0.42], 0.05, p.yellow).bx([1.28, -0.2, 0.16], [0.44, 0.6, 0.26], 0.02, p.black).cut();
    s
}
fn burner_drill(f: u32, on: bool) -> Solid {
    let p = pal();
    let (c, t) = (mat(0x7d6654, 0.4), f as f32 / F as f32);
    let mut s = Solid::new();
    s.bx([0.1, 0.1, 0.0], [1.8, 1.8, 0.36], 0.07, p.dark).bx([0.45, 0.45, -0.1], [1.1, 1.1, 1.0], 0.05, p.black).cut();
    for (x, y) in [(0.28, 0.28), (1.72, 0.28), (0.28, 1.72), (1.72, 1.72)] { s.cyl([x, y, 0.0], 0.17, 0.56, 0.04, c); s.rod([x, y, 0.5], [1.0, 1.0, 0.98], 0.07, 0.08, p.iron); }
    let a0 = if on { t * TAU / 3.0 } else { 0.0 };
    for i in 0..3 { let a = a0 + i as f32 * TAU / 3.0; s.rod([1.0, 1.0, 0.3], [1.0 + a.cos() * 0.46, 1.0 + a.sin() * 0.46, 0.12], 0.1, 0.09, p.bright); }
    s.cyl([1.0, 1.0, 0.1], 0.2, 0.8, 0.03, p.dark).cyl([1.0, 1.0, 0.84], 0.46, 0.44, 0.08, c).cyl([1.0, 1.0, 1.24], 0.2, 0.12, 0.02, p.iron);
    s.gear([1.0, 1.0, 0.9], 0.5, 12, 0.07, if on { t * TAU / 12.0 } else { 0.0 }, p.iron);
    s.cyl([1.55, 0.6, 0.3], 0.15, 1.15, 0.03, p.dark).cyl([1.55, 0.6, 1.3], 0.1, 0.3, 0.01, p.black).cut();
    s.bx([0.82, 1.32, 0.86], [0.36, 0.2, 0.26], 0.02, if on { p.fire } else { p.ember });
    s.bx([0.26, -0.03, 0.1], [0.5, 0.5, 0.34], 0.04, p.yellow).bx([0.34, -0.2, 0.14], [0.34, 0.5, 0.22], 0.02, p.black).cut();
    s
}

fn furnace(kind: u32, f: u32, on: bool) -> (Solid, f32, f32) {
    let p = pal();
    let mut s = Solid::new();
    let flick = 1.0 + 0.35 * (f as f32 / F as f32 * TAU).sin();
    let fire = mat(0xff7a14, 0.0).clean().glow(1.15 * flick);
    match kind {
        0 => {
            let st = mat(0x9a8b74, 0.0);
            s.hex([1.0, 1.0, 0.0], 0.86, 0.3, mat(0x7c705f, 0.0)).cone([1.0, 1.0, 0.24], 0.86, 0.58, 0.86, st);
            for r in 0..4 { let z = 0.34 + r as f32 * 0.2; let rad = 0.85 - r as f32 * 0.066; for i in 0..12 { let a = (i as f32 + (r % 2) as f32 * 0.5) * TAU / 12.0; s.bx([1.0 + a.cos() * rad - 0.12, 1.0 + a.sin() * rad - 0.21, z - 0.09], [0.24, 0.42, 0.18], 0.05, mat([0x94866f, 0x857661, 0xa09179][(i * 7 + r * 5) as usize % 3], 0.0)).yaw(a); } }
            s.ring([1.0, 1.0, 1.12], 0.44, 0.12, mat(0x857864, 0.0)).cyl([1.0, 1.0, 0.7], 0.34, 0.8, 0.02, p.black).cut();
            s.cyl([1.0, 1.75, 0.2], 0.32, 1.0, 0.0, p.black).along(1).cut();
            s.bx([0.68, 1.3, -0.1], [0.64, 0.9, 0.4], 0.02, p.black).cut();
            s.bx([0.7, 1.22, 0.0], [0.6, 0.12, 0.5], 0.02, if on { fire } else { p.ember });
            if on { s.cyl([1.0, 1.0, 0.7], 0.32, 0.1, 0.0, fire); } else { s.cyl([1.0, 1.0, 0.7], 0.32, 0.1, 0.0, p.ember); }
            (s, 2.0, 1.4)
        }
        1 => {
            let c = mat(0x74777a, 0.75);
            s.bx([0.12, 0.12, 0.0], [1.76, 1.76, 0.22], 0.05, p.dark).bx([0.22, 0.3, 0.1], [1.56, 1.42, 0.95], 0.2, c);
            s.cyl([0.62, 0.68, 0.9], 0.24, 0.72, 0.04, p.iron).cyl([0.62, 0.68, 1.3], 0.16, 0.5, 0.0, p.black).cut();
            s.cyl([1.38, 0.68, 0.9], 0.24, 0.72, 0.04, p.iron).cyl([1.38, 0.68, 1.3], 0.16, 0.5, 0.0, p.black).cut();
            s.tube([0.2, 1.15, 0.86], [1.8, 1.15, 0.86], 0.13, p.copper);
            s.bx([0.52, 1.6, 0.2], [0.96, 0.4, 0.5], 0.06, p.black).cut();
            s.bx([0.54, 1.56, 0.2], [0.92, 0.06, 0.48], 0.01, if on { fire } else { p.ember });
            for i in 0..4 { s.bx([0.62 + i as f32 * 0.22, 1.66, 0.2], [0.06, 0.08, 0.5], 0.01, p.dark); }
            rivets(&mut s, 0.36, 1.71, 1.64, 1.71, 0.88, 7, p.bright);
            (s, 2.0, 1.75)
        }
        _ => {
            let c = mat(0x8f908a, 0.55);
            s.bx([0.12, 0.12, 0.0], [2.76, 2.76, 0.26], 0.05, p.dark).bx([0.28, 0.28, 0.1], [2.44, 2.44, 0.92], 0.2, c);
            s.cyl([1.5, 1.4, 0.9], 0.92, 0.3, 0.06, p.dark).cyl([1.5, 1.4, 1.0], 0.7, 0.6, 0.0, p.black).cut();
            let hot = if on { fire } else { mat(0x4a3a34, 0.3) };
            for r in [0.2, 0.38, 0.56] { s.ring([1.5, 1.4, 1.0], r, 0.055, hot); }
            s.tube([0.3, 2.4, 0.95], [2.7, 2.4, 0.95], 0.12, p.copper);
            for i in 0..6 { s.bx([0.6 + i as f32 * 0.16, 2.62, 0.3], [0.08, 0.2, 0.4], 0.0, p.black).cut(); }
            s.bx([1.8, 2.66, 0.28], [0.6, 0.14, 0.46], 0.03, p.dark).bx([1.9, 2.78, 0.5], [0.4, 0.04, 0.12], 0.01, if on { mat(0x70e080, 0.0).clean().glow(0.9) } else { p.black });
            (s, 3.0, 1.35)
        }
    }
}

fn boiler(on: bool, f: u32) -> Solid {
    let p = pal();
    let fire = mat(0xff7a14, 0.0).clean().glow(1.2 + 0.4 * (f as f32 / F as f32 * TAU).sin());
    let c = mat(0x6a5347, 0.45);
    let mut s = Solid::new();
    s.bx([0.42, 0.2, 0.0], [2.16, 1.62, 0.3], 0.06, p.dark).bx([0.5, 0.26, 0.2], [2.0, 0.98, 0.86], 0.12, c);
    s.tube([0.0, 1.5, 0.42], [3.0, 1.5, 0.42], 0.2, p.iron).tube([0.42, 1.36, 0.62], [2.58, 1.36, 0.62], 0.44, c);
    for x in [0.5, 1.12, 1.88, 2.5] { s.tube([x - 0.05, 1.36, 0.62], [x + 0.05, 1.36, 0.62], 0.48, p.dark); }
    for x in [0.0, 2.88] { s.tube([x, 1.5, 0.42], [x + 0.12, 1.5, 0.42], 0.27, p.dark); }
    s.tube([1.5, 0.0, 0.42], [1.5, 0.5, 0.42], 0.2, p.bright).tube([1.5, 0.0, 0.42], [1.5, 0.12, 0.42], 0.27, p.dark);
    s.bx([0.72, 0.4, 0.9], [0.62, 0.6, 0.4], 0.04, p.black).cut();
    s.bx([0.72, 0.4, 0.86], [0.62, 0.6, 0.08], 0.01, if on { fire } else { p.ember });
    for i in 0..4 { s.bx([0.78 + i as f32 * 0.15, 0.38, 0.99], [0.05, 0.64, 0.06], 0.01, p.dark); }
    s.cyl([2.06, 0.72, 0.9], 0.26, 0.85, 0.04, p.dark).cyl([2.06, 0.72, 1.4], 0.18, 0.6, 0.0, p.black).cut();
    s
}
fn engine(f: u32, on: bool) -> Solid {
    let p = pal();
    let t = if on { f as f32 / F as f32 } else { 0.0 };
    let (c, d) = (mat(0x7f6f4d, 0.5), mat(0x5a7482, 0.55));
    let mut s = Solid::new();
    s.bx([0.3, 0.5, 0.0], [2.4, 4.0, 0.3], 0.06, p.dark);
    s.tube([1.5, 0.0, 0.42], [1.5, 0.8, 0.42], 0.2, p.iron).tube([1.5, 4.2, 0.42], [1.5, 5.0, 0.42], 0.2, p.iron);
    for y in [0.0, 4.88] { s.tube([1.5, y, 0.42], [1.5, y + 0.12, 0.42], 0.27, p.dark); }
    s.tube([1.5, 1.95, 0.8], [1.5, 4.36, 0.8], 0.78, d);
    for y in [2.0, 2.75, 3.5, 4.26] { s.tube([1.5, y - 0.07, 0.8], [1.5, y + 0.07, 0.8], 0.84, p.dark); }
    s.bx([1.28, 2.2, 1.5], [0.44, 1.9, 0.2], 0.05, c);
    // The flywheel, on an axle across the body.
    s.bx([0.62, 0.62, 0.2], [1.76, 1.2, 0.6], 0.1, c).tube([0.4, 1.2, 0.95], [2.6, 1.2, 0.95], 0.12, p.bright);
    for x in [0.52, 2.3] { s.tube([x, 1.2, 0.95], [x + 0.18, 1.2, 0.95], 0.62, p.iron).tube([x - 0.1, 1.2, 0.95], [x + 0.3, 1.2, 0.95], 0.48, p.black).cut();
        for i in 0..4 { let a = (i as f32 + t) * PI / 4.0; s.rod([x + 0.09, 1.2 - a.cos() * 0.52, 0.95 - a.sin() * 0.52], [x + 0.09, 1.2 + a.cos() * 0.52, 0.95 + a.sin() * 0.52], 0.05, 0.05, p.brass); } }
    let a = t * TAU;
    s.tube([1.5, 1.2 + 0.18 * a.cos(), 1.0], [1.5, 2.1, 1.05], 0.13, p.bright).ball([1.5, 1.2 + 0.18 * a.cos(), 1.0], 0.2, p.brass);
    s
}
fn offshore(f: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let t = f as f32 / F as f32;
    s.tube([0.5, 0.0, 0.3], [0.5, 1.2, 0.3], 0.19, p.iron).tube([0.5, 0.0, 0.3], [0.5, 0.12, 0.3], 0.26, p.dark).tube([0.5, 0.7, 0.3], [0.5, 0.84, 0.3], 0.26, p.dark);
    s.cyl([0.5, 1.45, 0.0], 0.42, 0.42, 0.05, mat(0x4c6f8a, 0.5)).cyl([0.5, 1.45, 0.3], 0.3, 0.3, 0.0, p.black).cut();
    s.gear([0.5, 1.45, 0.38], 0.26, 5, 0.07, t * TAU / 5.0, p.bright).cyl([0.5, 1.45, 0.3], 0.09, 0.32, 0.02, p.brass);
    s
}
fn pipe(mask: u32) -> Solid {
    let p = pal(); let mut s = Solid::new();
    let ends = [[0.5, 0.0], [1.0, 0.5], [0.5, 1.0], [0.0, 0.5]];
    let n = mask.count_ones();
    for d in 0..4 { if mask >> d & 1 == 1 { let e = ends[d]; s.tube([0.5, 0.5, 0.28], [e[0], e[1], 0.28], 0.18, p.iron); let k = |t: f32| [0.5 + (e[0] - 0.5) * t, 0.5 + (e[1] - 0.5) * t, 0.28]; s.tube(k(0.84), k(1.0), 0.235, p.dark); } }
    let straight = mask == 5 || mask == 10;
    if straight { let a = if mask == 5 { ([0.5, 0.36, 0.28], [0.5, 0.64, 0.28]) } else { ([0.36, 0.5, 0.28], [0.64, 0.5, 0.28]) }; s.tube(a.0, a.1, 0.21, p.iron); s.bx([0.42, 0.42, 0.42], [0.16, 0.16, 0.08], 0.03, p.glass); }
    else { s.ball([0.5, 0.5, 0.28], if n > 2 { 0.27 } else { 0.215 }, p.iron); if n > 2 { s.cyl([0.5, 0.5, 0.4], 0.12, 0.16, 0.02, p.dark); } }
    if n < 2 { s.ring([0.5, 0.5, 0.28], 0.2, 0.05, p.dark); }
    s
}
fn pipe_ground() -> Solid {
    let p = pal(); let mut s = Solid::new();
    s.tube([0.5, 0.0, 0.28], [0.5, 0.6, 0.28], 0.18, p.iron).tube([0.5, 0.0, 0.28], [0.5, 0.1, 0.28], 0.235, p.dark);
    s.bx([0.17, 0.42, 0.0], [0.66, 0.46, 0.5], 0.09, p.dark).bx([0.25, 0.5, 0.45], [0.5, 0.3, 0.1], 0.03, p.iron);
    s
}
fn hood(down: bool, tier: usize) -> Solid {
    let p = pal(); let c = tint(tier); let mut s = Solid::new();
    let y = if down { 0.0 } else { 0.4 };
    s.bx([0.03, y, 0.0], [0.94, 0.6, 0.52], 0.09, p.dark).bx([0.08, y + 0.05, 0.4], [0.84, 0.5, 0.17], 0.05, c);
    s.bx([0.16, if down { 0.18 } else { -0.3 }, -0.1], [0.68, 1.1, 0.46], 0.04, p.black).cut();
    s.bx([0.16, if down { 0.1 } else { 0.86 }, 0.0], [0.68, 0.06, 0.4], 0.0, p.black);
    s.bx([0.4, y + 0.12, 0.54], [0.2, 0.34, 0.07], 0.02, p.black);
    s
}
pub fn tint(t: usize) -> Mat { mat([0xc79a2e, 0xb8433a, 0x3f86b8][t], 0.25) }
fn splitter(tier: usize) -> Solid {
    let p = pal(); let c = tint(tier); let mut s = Solid::new();
    s.bx([0.03, 0.22, 0.0], [1.94, 0.56, 0.42], 0.08, p.dark).bx([0.09, 0.27, 0.34], [1.82, 0.46, 0.17], 0.06, c);
    for x in [0.13, 1.13] { s.bx([x, -0.2, -0.1], [0.74, 1.4, 0.4], 0.04, p.black).cut(); s.bx([x, 0.45, 0.0], [0.74, 0.08, 0.28], 0.0, p.black); }
    s.bx([0.72, 0.36, 0.48], [0.56, 0.28, 0.08], 0.03, p.dark).cyl([0.5, 0.5, 0.5], 0.09, 0.06, 0.02, p.bright).cyl([1.5, 0.5, 0.5], 0.09, 0.06, 0.02, p.bright);
    s
}
pub const ARMS: [(&str, u32); 5] = [("burner-inserter", 0x8d867b), ("inserter", 0xcf9d2f), ("long-handed-inserter", 0xb5443a), ("fast-inserter", 0x3f7cb4), ("bulk-inserter", 0x5b9a4a)];
fn inserter(c: u32) -> Solid {
    let p = pal(); let mut s = Solid::new();
    s.bx([0.18, 0.18, 0.0], [0.64, 0.64, 0.12], 0.05, p.dark).cyl([0.5, 0.5, 0.08], 0.27, 0.16, 0.03, mat(c, 0.3)).cyl([0.5, 0.5, 0.2], 0.17, 0.2, 0.04, p.dark).cyl([0.5, 0.5, 0.38], 0.1, 0.07, 0.02, p.bright);
    s
}
fn chest(kind: u32) -> Solid {
    let p = pal(); let mut s = Solid::new();
    match kind {
        0 => { let c = mat(0x8a5f36, 0.0); s.bx([0.12, 0.2, 0.0], [0.76, 0.62, 0.52], 0.04, c); for i in 0..4 { s.bx([0.1, 0.17 + i as f32 * 0.17, 0.48], [0.8, 0.155, 0.08], 0.02, mat([0x9a6d40, 0x7f5730][i % 2], 0.0)); } for x in [0.17, 0.72] { s.bx([x, 0.16, 0.0], [0.1, 0.68, 0.59], 0.02, p.dark); } s.bx([0.44, 0.8, 0.3], [0.12, 0.06, 0.16], 0.02, p.brass); }
        k => { let c = if k == 1 { mat(0x8f8a80, 0.6) } else { mat(0x6f7f8c, 0.8) }; s.bx([0.12, 0.18, 0.0], [0.76, 0.66, 0.54], 0.06, c).bx([0.09, 0.15, 0.46], [0.82, 0.72, 0.14], 0.05, if k == 1 { p.iron } else { p.bright });
            for x in [0.14, 0.76] { s.bx([x, 0.82, 0.0], [0.1, 0.05, 0.5], 0.01, p.dark); } s.bx([0.42, 0.83, 0.26], [0.16, 0.07, 0.2], 0.02, p.yellow); if k == 2 { s.bx([0.28, 0.3, 0.58], [0.44, 0.4, 0.06], 0.02, c); } }
    }
    s
}
fn pole(kind: u32) -> (Solid, f32, f32) {
    let p = pal(); let mut s = Solid::new(); let wood = mat(0x7d5731, 0.0);
    match kind {
        0 => { s.rod([0.5, 0.5, 0.0], [0.5, 0.5, 2.3], 0.095, 0.075, wood).rod([0.16, 0.5, 2.1], [0.84, 0.5, 2.1], 0.055, 0.055, wood).rod([0.5, 0.5, 1.75], [0.3, 0.5, 2.1], 0.03, 0.03, p.dark).rod([0.5, 0.5, 1.75], [0.7, 0.5, 2.1], 0.03, 0.03, p.dark); for x in [0.2, 0.8] { s.cyl([x, 0.5, 2.12], 0.06, 0.15, 0.02, p.copper); } (s, 1.0, 2.4) }
        1 => { for (x, y) in [(0.24, 0.24), (0.76, 0.24), (0.24, 0.76), (0.76, 0.76)] { s.rod([x, y, 0.0], [0.5 + (x - 0.5) * 0.24, 0.5 + (y - 0.5) * 0.24, 2.85], 0.05, 0.04, p.iron); }
            for i in 0..5 { let (z, r) = (0.3 + i as f32 * 0.5, 0.25 - i as f32 * 0.035); let r2 = r - 0.034; for k in [-1.0, 1.0] { s.rod([0.5 - r * k, 0.5 + r, z], [0.5 + r2 * k, 0.5 + r2, z + 0.48], 0.026, 0.026, p.dark); } }
            s.rod([0.08, 0.5, 2.65], [0.92, 0.5, 2.65], 0.055, 0.055, p.iron); for x in [0.12, 0.88] { s.cyl([x, 0.5, 2.66], 0.07, 0.18, 0.02, p.copper); } (s, 1.0, 3.0) }
        2 => { for (x, y) in [(0.3, 0.3), (1.7, 0.3), (0.3, 1.7), (1.7, 1.7)] { s.bx([x - 0.17, y - 0.17, 0.0], [0.34, 0.34, 0.16], 0.03, mat(0x8a877f, 0.0)); s.rod([x, y, 0.1], [1.0 + (x - 1.0) * 0.2, 1.0 + (y - 1.0) * 0.2, 4.9], 0.075, 0.055, p.iron); }
            for i in 0..6 { let (z, r) = (0.4 + i as f32 * 0.74, 0.66 - i as f32 * 0.085); let r2 = r - 0.085; for k in [-1.0, 1.0] { s.rod([1.0 - r * k, 1.0 + r, z], [1.0 + r2 * k, 1.0 + r2, z + 0.74], 0.04, 0.04, p.dark).rod([1.0 + r, 1.0 - r * k, z], [1.0 + r2, 1.0 + r2 * k, z + 0.74], 0.04, 0.04, p.dark); } }
            for (z, l) in [(4.1, 0.95), (4.7, 0.75)] { s.rod([1.0 - l, 1.0, z], [1.0 + l, 1.0, z], 0.07, 0.07, p.iron); for k in [-1.0, 1.0] { s.cyl([1.0 + l * k * 0.94, 1.0, z - 0.26], 0.07, 0.24, 0.02, p.copper); } } (s, 2.0, 5.1) }
        _ => { s.bx([0.12, 0.12, 0.0], [1.76, 1.76, 0.4], 0.08, p.dark).bx([0.3, 0.3, 0.3], [1.4, 1.4, 0.7], 0.12, p.iron); for (x, y) in [(0.5, 0.5), (1.5, 0.5), (0.5, 1.5), (1.5, 1.5)] { s.cyl([x, y, 0.9], 0.16, 0.9, 0.04, p.copper).cyl([x, y, 1.7], 0.1, 0.3, 0.02, p.bright); for i in 0..3 { s.ring([x, y, 1.05 + i as f32 * 0.24], 0.2, 0.045, mat(0x6d4a38, 0.1)); } } (s, 2.0, 2.1) }
    }
}
fn lab(f: u32, on: bool) -> Solid {
    let p = pal(); let mut s = Solid::new(); let t = f as f32 / F as f32 * TAU;
    let c = mat(0x8d8f93, 0.55);
    s.hex([1.5, 1.5, 0.0], 1.32, 0.3, p.dark).hex([1.5, 1.5, 0.2], 1.2, 0.36, c).cyl([1.5, 1.5, 0.5], 1.06, 0.2, 0.05, p.dark);
    let glow = if on { mat(0xa06cf0, 0.3).clean().glow(0.75 + 0.35 * t.sin()) } else { mat(0x54496a, 0.7).clean() };
    s.ell([1.5, 1.5, 0.66], [0.9, 0.9, 0.86], glow);
    for i in 0..4 { let a = i as f32 * PI / 4.0 + 0.39; let mut last = None; for k in 0..=8 { let b = k as f32 / 8.0 * PI; let q = [1.5 + a.cos() * b.cos() * 0.93, 1.5 + a.sin() * b.cos() * 0.93, 0.66 + b.sin() * 0.89]; if let Some(l) = last { s.rod(l, q, 0.045, 0.045, p.bright); } last = Some(q); } }
    s.cyl([1.5, 1.5, 1.48], 0.24, 0.16, 0.04, p.dark).cyl([1.5, 1.5, 1.6], 0.06, 0.34, 0.01, p.bright).ball([1.5, 1.5, 1.98], 0.08, if on { mat(0xffd070, 0.0).clean().glow(1.4) } else { p.brass });
    for a in [0.9f32, 2.24, 4.0, 5.4] { s.cyl([1.5 + a.cos() * 1.16, 1.5 + a.sin() * 1.16, 0.4], 0.16, 0.5, 0.05, p.copper).cyl([1.5 + a.cos() * 1.16, 1.5 + a.sin() * 1.16, 0.88], 0.1, 0.1, 0.02, p.bright); }
    s
}

fn tank() -> Solid {
    let p = pal(); let mut s = Solid::new(); let c = mat(0x86827a, 0.65);
    s.bx([0.2, 0.2, 0.0], [2.6, 2.6, 0.2], 0.05, p.dark).cyl([1.5, 1.5, 0.1], 1.2, 1.5, 0.08, c).ell([1.5, 1.5, 1.55], [1.16, 1.16, 0.4], c);
    for z in [0.3, 0.95, 1.55] { s.ring([1.5, 1.5, z], 1.21, 0.06, p.dark); }
    s.cyl([1.5, 1.5, 1.85], 0.3, 0.16, 0.03, p.dark).cyl([1.5, 1.5, 1.98], 0.12, 0.12, 0.02, p.brass);
    s.bx([1.3, 2.62, 0.35], [0.4, 0.12, 1.05], 0.04, p.dark).bx([1.38, 2.7, 0.42], [0.24, 0.07, 0.9], 0.02, p.glass);
    flange(&mut s, 0.5, 0.0, 0, &p); flange(&mut s, 0.0, 0.5, 3, &p); flange(&mut s, 2.5, 3.0, 2, &p); flange(&mut s, 3.0, 2.5, 1, &p);
    s.tube([0.5, 0.4, 0.3], [0.9, 0.9, 0.3], 0.18, p.iron).tube([2.5, 2.6, 0.3], [2.1, 2.1, 0.3], 0.18, p.iron).tube([0.4, 0.5, 0.3], [0.9, 0.9, 0.3], 0.18, p.iron).tube([2.6, 2.5, 0.3], [2.1, 2.1, 0.3], 0.18, p.iron);
    s
}
fn refinery(f: u32, on: bool) -> Solid {
    let p = pal(); let mut s = Solid::new(); let (c, red) = (mat(0x8b8983, 0.65), mat(0x8f4436, 0.35));
    s.bx([0.14, 0.14, 0.0], [4.72, 4.72, 0.2], 0.05, p.dark);
    for (x, d) in [(0.5, 0), (2.5, 0), (4.5, 0)] { flange(&mut s, x, 0.0, d, &p); s.tube([x, 0.4, 0.3], [x, 1.2, 0.3], 0.18, p.iron); }
    for x in [1.5, 3.5] { flange(&mut s, x, 5.0, 2, &p); s.tube([x, 4.6, 0.3], [x, 3.8, 0.3], 0.18, p.iron); }
    // Three columns, two drums and the pipes between them.
    for (x, y, r, h, m) in [(1.1, 1.3, 0.56, 3.1, c), (2.55, 1.15, 0.46, 3.7, c), (3.85, 1.35, 0.52, 2.6, red)] { s.cyl([x, y, 0.1], r, h, 0.06, m).ell([x, y, h + 0.08], [r * 0.95, r * 0.95, 0.26], m); let mut z = 0.6; while z < h { s.ring([x, y, z], r + 0.02, 0.05, p.dark); z += 0.62; } s.cyl([x, y, h + 0.2], 0.1, 0.4, 0.02, p.iron); }
    s.tube([0.7, 3.1, 0.75], [2.4, 3.1, 0.75], 0.52, c); for x in [0.8, 1.55, 2.3] { s.tube([x - 0.06, 3.1, 0.75], [x + 0.06, 3.1, 0.75], 0.57, p.dark); }
    s.bx([2.9, 2.6, 0.1], [1.7, 1.5, 0.95], 0.1, red).bx([3.1, 2.8, 0.95], [1.3, 1.1, 0.25], 0.06, p.dark);
    for i in 0..4 { s.bx([3.05 + i as f32 * 0.36, 4.0, 0.35], [0.22, 0.2, 0.42], 0.02, if on { mat(0xffa030, 0.0).clean().glow(1.3) } else { p.black }); }
    s.tube([1.1, 1.3, 2.5], [2.55, 1.15, 2.5], 0.11, p.iron).tube([2.55, 1.15, 2.1], [3.85, 1.35, 2.1], 0.11, p.iron).rod([3.85, 1.6, 1.6], [3.75, 3.1, 1.1], 0.11, 0.11, p.copper).rod([1.1, 1.7, 1.4], [1.4, 2.9, 1.2], 0.11, 0.11, p.copper);
    s.cyl([0.62, 4.3, 0.1], 0.32, 0.9, 0.05, c).cyl([4.42, 4.45, 0.1], 0.2, 0.7, 0.05, p.brass).cyl([2.6, 4.35, 0.1], 0.36, 0.6, 0.05, c);
    // The flare.
    s.cyl([4.5, 2.2, 0.1], 0.1, 4.0, 0.02, p.iron);
    if on { let w = (f as f32 / F as f32 * TAU).sin(); s.ell([4.5 + 0.06 * w, 2.2, 4.4 + 0.08 * w], [0.17, 0.17, 0.36 + 0.07 * w], mat(0xffb040, 0.0).clean().glow(1.6)); }
    s
}
fn chem(f: u32, on: bool) -> Solid {
    let p = pal(); let mut s = Solid::new(); let t = f as f32 / F as f32; let c = mat(0x8d8c80, 0.6);
    s.bx([0.14, 0.14, 0.0], [2.72, 2.72, 0.22], 0.05, p.dark);
    for (x, y, d) in [(0.5, 0.0, 0), (2.5, 0.0, 0), (0.5, 3.0, 2), (2.5, 3.0, 2)] { flange(&mut s, x, y, d, &p); s.tube([x, y + if d == 0 { 0.4 } else { -0.4 }, 0.3], [x, 1.5, 0.3], 0.17, p.iron); }
    s.cyl([0.92, 1.05, 0.15], 0.56, 1.35, 0.08, c).ell([0.92, 1.05, 1.48], [0.54, 0.54, 0.3], c); for z in [0.5, 1.2] { s.ring([0.92, 1.05, z], 0.57, 0.05, p.dark); }
    s.cyl([2.12, 0.98, 0.15], 0.46, 1.75, 0.08, mat(0x6f7f55, 0.45)).ell([2.12, 0.98, 1.88], [0.44, 0.44, 0.26], mat(0x6f7f55, 0.45)); for z in [0.6, 1.1, 1.6] { s.ring([2.12, 0.98, z], 0.47, 0.045, p.dark); }
    s.bx([0.5, 1.75, 0.15], [2.0, 0.85, 0.66], 0.1, p.dark);
    let g = if on { mat(0x6fdc7a, 0.2).clean().glow(0.6 + 0.3 * (t * TAU).sin()) } else { mat(0x3a5a40, 0.5).clean() };
    for x in [0.95, 1.5, 2.05] { s.cyl([x, 2.15, 0.7], 0.2, 0.42, 0.03, g).cyl([x, 2.15, 1.08], 0.22, 0.08, 0.02, p.brass).cyl([x, 2.15, 0.72], 0.22, 0.07, 0.02, p.brass); }
    s.rod([0.92, 1.4, 1.2], [1.5, 2.0, 1.1], 0.08, 0.08, p.copper).rod([2.12, 1.3, 1.4], [2.05, 2.0, 1.2], 0.08, 0.08, p.copper).tube([1.0, 1.0, 1.3], [2.0, 0.98, 1.3], 0.09, p.iron);
    s.gear([1.52, 0.62, 0.5], 0.26, 7, 0.12, if on { t * TAU / 7.0 } else { 0.0 }, p.bright);
    s
}
fn pumpjack(f: u32, on: bool, dir: u8) -> Solid {
    let p = pal(); let mut s = Solid::new(); let a = if on { (f as f32 / F as f32 * TAU).sin() * 0.24 } else { 0.1 };
    let c = mat(0x3f7a5e, 0.4);
    let e = [(2.5, 0.0, 0), (3.0, 0.5, 1), (0.5, 3.0, 2), (0.0, 2.5, 3)][dir as usize];
    s.bx([0.2, 1.05, 0.0], [2.6, 0.95, 0.24], 0.05, p.dark).cyl([2.35, 1.5, 0.0], 0.44, 0.34, 0.05, p.iron).cyl([2.35, 1.5, 0.3], 0.13, 0.5, 0.03, p.dark);
    flange(&mut s, e.0, e.1, e.2, &p); let q = [(2.5, 0.5), (2.5, 0.5), (0.5, 2.5), (0.5, 2.5)][dir as usize]; s.tube([q.0, q.1, 0.3], [if dir < 2 { 2.4 } else { 1.0 }, 1.5, 0.3], 0.17, p.iron).ball([q.0, q.1, 0.3], 0.2, p.iron);
    for (y, x) in [(1.15, 0.85), (1.85, 0.85), (1.15, 1.75), (1.85, 1.75)] { s.rod([x, y, 0.15], [1.3, 1.5, 1.5], 0.075, 0.065, p.iron); }
    let m = [1.3, 1.5, 1.56]; let at = |r: f32| [m[0] + r * a.cos(), 1.5, m[2] - r * a.sin()];
    s.rod(at(-0.98), at(0.98), 0.12, 0.12, c).ball(m, 0.18, p.brass);
    let h = at(1.0); s.ell([h[0], 1.5, h[2] - 0.08], [0.2, 0.15, 0.36], c).rod([2.35, 1.5, h[2] - 0.2], [2.35, 1.5, 0.6], 0.03, 0.03, p.bright);
    let b = at(-0.9); s.bx([b[0] - 0.3, 1.24, b[2] - 0.34], [0.5, 0.52, 0.42], 0.06, p.dark).rod([b[0] + 0.05, 1.5, b[2]], [0.62, 1.5, 0.55], 0.05, 0.05, p.bright);
    s.bx([0.3, 1.18, 0.2], [0.66, 0.64, 0.5], 0.07, p.yellow);
    s
}
fn pump(f: u32) -> Solid { let p = pal(); let mut s = Solid::new(); let t = f as f32 / F as f32; s.tube([0.5, 0.0, 0.3], [0.5, 2.0, 0.3], 0.18, p.iron).tube([0.5, 0.0, 0.3], [0.5, 0.12, 0.3], 0.25, p.dark).tube([0.5, 1.88, 0.3], [0.5, 2.0, 0.3], 0.25, p.dark).bx([0.16, 0.5, 0.0], [0.68, 1.0, 0.56], 0.1, mat(0x7a6a48, 0.5)).gear([0.5, 1.0, 0.62], 0.25, 7, 0.1, t * TAU / 7.0, p.bright).bx([0.4, 0.55, 0.52], [0.2, 0.22, 0.08], 0.03, p.yellow); s }
fn solar() -> Solid { let p = pal(); let mut s = Solid::new(); s.bx([0.1, 0.1, 0.0], [2.8, 2.8, 0.12], 0.03, p.dark); for i in 0..3 { for j in 0..3 { s.bx([0.18 + i as f32 * 0.9, 0.18 + j as f32 * 0.9, 0.1], [0.84, 0.84, 0.13], 0.03, p.iron).bx([0.23 + i as f32 * 0.9, 0.23 + j as f32 * 0.9, 0.2], [0.74, 0.74, 0.06], 0.01, mat([0x24406e, 0x2a4a7c][(i + j) % 2], 0.65).clean()); for k in 1..3 { s.bx([0.23 + i as f32 * 0.9, 0.23 + j as f32 * 0.9 + k as f32 * 0.245, 0.25], [0.74, 0.015, 0.02], 0.0, p.iron); } } } s }
fn accumulator(on: bool) -> Solid { let p = pal(); let mut s = Solid::new(); s.bx([0.12, 0.12, 0.0], [1.76, 1.76, 0.3], 0.07, p.dark); for x in [0.62, 1.38] { s.cyl([x, 1.0, 0.2], 0.34, 1.15, 0.06, mat(0x8b7a5a, 0.5)).cyl([x, 1.0, 1.3], 0.17, 0.16, 0.03, p.copper); for z in [0.45, 0.75, 1.05] { s.ring([x, 1.0, z], 0.35, 0.05, p.dark); } } s.bx([0.4, 1.5, 0.25], [1.2, 0.26, 0.4], 0.05, p.iron).bx([0.6, 1.74, 0.38], [0.8, 0.05, 0.12], 0.01, if on { mat(0x6fd8ff, 0.0).clean().glow(1.6) } else { p.black }); s }
fn lamp(on: bool) -> Solid { let p = pal(); let mut s = Solid::new(); s.bx([0.22, 0.22, 0.0], [0.56, 0.56, 0.12], 0.04, p.dark).cyl([0.5, 0.5, 0.1], 0.2, 0.14, 0.03, p.iron).ell([0.5, 0.5, 0.34], [0.22, 0.22, 0.24], if on { mat(0xfff0c0, 0.0).clean().glow(1.6) } else { mat(0xc9c7ba, 0.3).clean() }); s }
fn radar(f: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let a = f as f32 / 16.0 * TAU;
    s.bx([0.2, 0.2, 0.0], [2.6, 2.6, 0.24], 0.06, p.dark).bx([0.7, 0.7, 0.2], [1.6, 1.6, 0.6], 0.1, mat(0x7d7a6d, 0.5)).cyl([1.5, 1.5, 0.75], 0.4, 0.45, 0.05, p.dark);
    let mut h = Solid::new();
    for i in 0..9 { let y = -0.88 + i as f32 * 0.22; let d = 0.42 - y * y * 0.42; h.rod([1.5 + d, 1.5 + y, 1.35], [1.5 + d + 0.12, 1.5 + y, 2.05], 0.115, 0.1, mat(0xb4b2a4, 0.5)); }
    h.rod([1.5, 1.5, 1.2], [1.86, 1.5, 1.6], 0.1, 0.1, p.iron).rod([1.9, 1.5, 1.65], [1.1, 1.5, 1.75], 0.045, 0.045, p.iron).ball([1.08, 1.5, 1.76], 0.12, p.copper);
    s.join(&h.spin(1.5, 1.5, a), [0.0; 3]); s
}
fn turret(k: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let c = mat(0x7b7a55, 0.45);
    s.bx([0.16, 0.16, 0.0], [1.68, 1.68, 0.26], 0.07, p.dark).cyl([1.0, 1.0, 0.2], 0.62, 0.3, 0.05, c).cyl([1.0, 1.0, 0.45], 0.42, 0.24, 0.04, p.dark);
    let mut h = Solid::new();
    h.rod([1.0, 0.8, 0.95], [1.0, 1.2, 0.95], 0.26, 0.26, c).rod([0.8, 1.0, 0.95], [1.2, 1.0, 0.95], 0.24, 0.2, c).rod([1.25, 0.9, 0.98], [1.95, 0.9, 0.98], 0.055, 0.05, p.dark).rod([1.25, 1.1, 0.98], [1.95, 1.1, 0.98], 0.055, 0.05, p.dark).rod([0.62, 1.0, 1.0], [0.72, 1.0, 1.0], 0.2, 0.2, p.brass);
    s.join(&h.spin(1.0, 1.0, k as f32 / 16.0 * TAU), [0.0; 3]); s
}
/// A laser turret: a squat white housing with a ringed barrel and a lens at its end.
fn laser_turret(k: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let (c, lens) = (mat(0x9a9c98, 0.55), mat(0xff4a34, 0.0).clean().glow(1.3));
    s.bx([0.14, 0.14, 0.0], [1.72, 1.72, 0.24], 0.07, p.dark).cyl([1.0, 1.0, 0.2], 0.68, 0.22, 0.05, c).cyl([1.0, 1.0, 0.4], 0.5, 0.2, 0.04, p.dark);
    for (x, y) in [(0.32, 0.32), (1.68, 0.32), (0.32, 1.68), (1.68, 1.68)] { s.cyl([x, y, 0.2], 0.12, 0.26, 0.03, p.copper).cyl([x, y, 0.45], 0.07, 0.06, 0.02, p.bright); }
    let mut h = Solid::new();
    h.ell([0.9, 1.0, 0.9], [0.46, 0.42, 0.4], c).bx([0.52, 0.8, 0.98], [0.5, 0.4, 0.36], 0.08, c);
    h.tube([1.2, 1.0, 0.98], [1.86, 1.0, 0.98], 0.15, p.dark).tube([1.74, 1.0, 0.98], [1.92, 1.0, 0.98], 0.19, c).tube([1.88, 1.0, 0.98], [1.96, 1.0, 0.98], 0.12, lens);
    for i in 0..3 { let x = 1.34 + i as f32 * 0.14; h.tube([x, 1.0, 0.98], [x + 0.05, 1.0, 0.98], 0.2, p.copper); }
    for y in [0.62, 1.38] { h.rod([0.6, y, 0.8], [1.1, y, 0.86], 0.1, 0.08, p.dark); }
    h.bx([0.6, 0.94, 1.3], [0.34, 0.12, 0.08], 0.02, lens);
    s.join(&h.spin(1.0, 1.0, k as f32 / 8.0 * TAU), [0.0; 3]); s
}
/// A flamethrower turret facing north: pipes in at the back, a tank, and a nozzle that swings `k` - 2 steps of 30 degrees off straight ahead.
fn flame_turret(k: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let (c, red) = (mat(0x7f7d68, 0.45), mat(0xa8482c, 0.45));
    s.bx([0.16, 0.16, 0.0], [1.68, 2.68, 0.24], 0.07, p.dark);
    flange(&mut s, 0.0, 2.5, 3, &p); flange(&mut s, 2.0, 2.5, 1, &p);
    s.bx([0.42, 2.12, 0.18], [1.16, 0.62, 0.42], 0.08, c).tube([0.52, 2.42, 0.74], [1.48, 2.42, 0.74], 0.27, red);
    for x in [0.7, 1.3] { s.tube([x - 0.03, 2.42, 0.74], [x + 0.03, 2.42, 0.74], 0.29, p.iron); }
    s.cyl([1.0, 1.1, 0.2], 0.66, 0.28, 0.05, c).cyl([1.0, 1.1, 0.44], 0.46, 0.2, 0.04, p.dark).rod([1.0, 2.2, 0.66], [1.0, 1.4, 0.66], 0.09, 0.09, p.copper);
    let mut h = Solid::new();
    h.bx([0.66, 0.86, 0.62], [0.68, 0.72, 0.42], 0.1, c).tube([1.0, 1.0, 0.92], [1.0, 0.1, 0.92], 0.12, p.dark).tube([1.0, 0.26, 0.92], [1.0, -0.02, 0.92], 0.18, p.iron).tube([1.0, 0.1, 0.92], [1.0, -0.08, 0.92], 0.11, p.black);
    h.rod([1.2, 0.9, 0.84], [1.13, 0.12, 0.8], 0.045, 0.045, p.copper).ball([1.14, 0.02, 0.8], 0.06, p.ember).cyl([0.8, 1.38, 0.95], 0.13, 0.26, 0.04, red).cyl([1.2, 1.38, 0.95], 0.13, 0.26, 0.04, red);
    s.join(&h.spin(1.0, 1.1, (k as f32 - 2.0) / 12.0 * TAU), [0.0; 3]); s
}
fn wall(mask: u32) -> Solid {
    let mut s = Solid::new(); let (a, b) = (mat(0x8d8573, 0.0), mat(0x777061, 0.0));
    s.bx([0.2, 0.2, 0.0], [0.6, 0.6, 0.78], 0.07, a);
    for (d, lo, sz) in [(0, [0.25, 0.0, 0.0], [0.5, 0.4, 0.66]), (1, [0.6, 0.25, 0.0], [0.4, 0.5, 0.66]), (2, [0.25, 0.6, 0.0], [0.5, 0.4, 0.66]), (3, [0.0, 0.25, 0.0], [0.4, 0.5, 0.66])] { if mask >> d & 1 == 1 { s.bx(lo, sz, 0.04, b); } }
    for z in [0.26, 0.52] { s.bx([0.17, 0.8, z], [0.66, 0.05, 0.03], 0.0, b).cut(); } s
}

fn r1(i: u32, k: u32) -> f32 { noise([i as f32 * 7.31 + 0.5, k as f32 * 3.17 + 0.5, 0.5]).fract() }
pub(crate) fn rnd(i: u32, k: u32) -> f32 { let mut h = i.wrapping_mul(0x9E3779B1) ^ k.wrapping_mul(0x85EBCA77); h ^= h >> 15; h = h.wrapping_mul(0x2C1B3C6D); h ^= h >> 12; h = h.wrapping_mul(0x297A2D39); h ^= h >> 15; (h & 0xffff) as f32 / 65535.0 }

pub fn tree(k: u32) -> (Solid, f32) {
    let mut s = Solid::new(); let _ = r1; let bark = mat([0x5b4630, 0x6a5a48, 0x4b3b2c][k as usize % 3], 0.0);
    let leaf: [u32; 3] = [[0x4f6b2c, 0x5f7c34, 0x3f5a26], [0x6e7a35, 0x808b3e, 0x5a672c], [0x3e6040, 0x4b704a, 0x315034], [0x80602c, 0x96723a, 0x6d5024], [0x57752f, 0x6d8c3c, 0x466026], [0x4a5d2e, 0x5a7038, 0x3a4b24]][k as usize % 6];
    if k == 6 || k == 7 { // bare trunks
        s.rod([0.5, 0.5, 0.0], [0.45, 0.5, 1.5], 0.12, 0.07, mat(0x6b6256, 0.0)); for i in 0..6 { let a = i as f32 * 2.3 + k as f32; let z = 0.7 + i as f32 * 0.16; s.rod([0.47, 0.5, z], [0.47 + a.cos() * 0.55, 0.5 + a.sin() * 0.55, z + 0.45], 0.05, 0.02, mat(0x6b6256, 0.0)); } return (s, 2.2);
    }
    if k == 2 || k == 5 { // conifers
        s.rod([0.5, 0.5, 0.0], [0.5, 0.5, 2.6], 0.12, 0.05, bark);
        for l in 0..9 { let z = 0.7 + l as f32 * 0.27; let r = 0.86 * (1.0 - l as f32 / 9.6); let n = 5 + (r * 9.0) as u32; for i in 0..n { let a = (i as f32 + rnd(l, k)) / n as f32 * TAU + l as f32; let q = r * (0.75 + 0.3 * rnd(i, l + k * 9)); s.rod([0.5, 0.5, z + 0.16], [0.5 + a.cos() * q, 0.5 + a.sin() * q, z - 0.1], 0.13, 0.055, mat(leaf[(i + l) as usize % 3], 0.0)); } }
        return (s, 3.2);
    }
    s.rod([0.5, 0.5, 0.0], [0.55, 0.52, 1.5], 0.14, 0.09, bark); for i in 0..4 { let a = i as f32 * 1.7 + k as f32; s.rod([0.53, 0.5, 1.0], [0.5 + a.cos() * 0.55, 0.5 + a.sin() * 0.55, 1.75], 0.07, 0.04, bark); }
    let (rx, rz) = [(0.95, 0.75), (1.05, 0.6), (0.0, 0.0), (0.85, 0.7), (0.9, 0.9), (0.0, 0.0)][k as usize];
    s.ell([0.52, 0.5, 1.85], [rx * 0.74, rx * 0.74, rz * 0.8], mat(leaf[2], 0.0));
    for i in 0..230u32 { let (u, v) = (rnd(i, k * 3 + 1) * TAU, rnd(i, k * 3 + 2) * 1.75 - 0.75); let c = (1.0 - v * v).max(0.05).sqrt(); let q = 0.72 + 0.28 * rnd(i, k * 3 + 3); s.ball([0.52 + u.cos() * c * rx * q, 0.5 + u.sin() * c * rx * q, 1.85 + v * rz * q], 0.085 + 0.075 * rnd(i, k + 40), mat(leaf[i as usize % 3], 0.0)); }
    (s, 3.1)
}
fn rock(k: u32) -> Solid { let mut s = Solid::new(); let c = mat([0x81786a, 0x736a5b][k as usize % 2], 0.0); s.bx([0.42, 0.42, -0.3], [1.16, 1.16, 1.05], 0.18, c).yaw(k as f32 * 0.7 + 0.3); for i in 0..6 { let a = i as f32 * 1.13 + k as f32 * 0.8; let r = 0.28 + rnd(i, k) * 0.2; s.bx([1.0 + a.cos() * 0.5 - r, 1.0 + a.sin() * 0.45 - r, -0.2], [r * 2.0, r * 1.7, 0.5 + rnd(i, k + 5) * 0.6], 0.1, c).yaw(a * 1.7).melt(0.05); } s }
/// A broken lump: a few blunt blocks run together at odd angles.
pub(crate) fn lump(s: &mut Solid, x: f32, y: f32, z: f32, r: f32, k: u32, m: Mat) { for q in 0..3u32 { let (a, h) = (rnd(k, q + 5) * 3.0, r * (0.75 + 0.5 * rnd(k, q + 9))); let (dx, dy) = ((rnd(k, q + 13) - 0.5) * r * 0.9, (rnd(k, q + 17) - 0.5) * r * 0.9); s.bx([x + dx - r * 0.72, y + dy - r * 0.6, z - h], [r * 1.44, r * 1.2, h * 2.0], r * 0.16, m).yaw(a); } }
fn ore(color: u32, level: u32, v: u32) -> Solid {
    let mut s = Solid::new(); let n = [3, 6, 11, 18][level as usize];
    for i in 0..n { let k = v * 50 + i + level * 900; let r = 0.06 + 0.055 * rnd(k, 1) + level as f32 * 0.01; let f = 0.78 + 0.45 * rnd(k, 4); let m = mat(color, 0.25); lump(&mut s, 0.07 + 0.86 * rnd(k, 2), 0.07 + 0.86 * rnd(k, 3), r * 0.3, r, k, Mat { c: [m.c[0] * f, m.c[1] * f, m.c[2] * f], ..m }); }
    s
}

fn person(dir: u32, f: Option<u32>) -> Solid {
    let mut s = Solid::new(); let p = pal();
    let (suit, plate, skin) = (mat(0x4b4a3c, 0.1), mat(0xb86a2a, 0.3), mat(0x3f7f9a, 0.8).clean());
    // Built facing east, then spun.
    let w = f.map_or(0.0, |f| (f as f32 / 8.0 * TAU).sin()); let b = f.map_or(0.0, |f| (f as f32 / 8.0 * TAU * 2.0).cos() * 0.025);
    for (y, g) in [(-0.11, w), (0.11, -w)] { let k = [0.24 * g * 0.5, y, 0.33 + b]; let foot = [0.26 * g, y, 0.06 + (g * 0.12).max(0.0) * 0.5]; s.rod([0.0, y, 0.62 + b], k, 0.095, 0.085, suit).rod(k, foot, 0.085, 0.075, suit).rod(foot, [foot[0] + 0.11, y, foot[2]], 0.075, 0.06, p.rubber); }
    s.rod([0.0, 0.0, 0.66 + b], [0.02, 0.0, 1.06 + b], 0.17, 0.2, suit).rod([0.07, 0.0, 0.8 + b], [0.09, 0.0, 1.04 + b], 0.15, 0.17, plate).rod([-0.2, 0.0, 0.78 + b], [-0.2, 0.0, 1.08 + b], 0.13, 0.13, p.dark);
    for (y, g) in [(-0.25, -w), (0.25, w)] { let e = [0.02 + 0.1 * g, y * 1.12, 0.82 + b]; let h = [0.14 + 0.18 * g, y * 1.0, 0.68 + b]; s.ball([0.0, y, 1.08 + b], 0.115, plate).rod([0.0, y, 1.06 + b], e, 0.075, 0.07, suit).rod(e, h, 0.07, 0.06, suit).ball(h, 0.075, p.rubber); }
    s.ball([0.02, 0.0, 1.34 + b], 0.19, plate).ell([0.1, 0.0, 1.34 + b], [0.14, 0.145, 0.11], skin).ball([-0.05, 0.0, 1.5 + b], 0.05, p.yellow);
    let mut t = Solid::new(); t.join(&s, [0.5, 0.5, 0.0]); t.spin(0.5, 0.5, dir as f32 / 8.0 * TAU - PI / 2.0)
}
/// Creatures are modelled in a one by one square; `size` in the job makes the larger ones larger.
fn biter(dir: u32, f: u32, tier: usize) -> Solid {
    let mut s = Solid::new(); let t = f as f32 / 8.0 * TAU;
    let (c, d, claw) = (mat([0x8a7a4a, 0xa0473a, 0x4a6a9a, 0x5c8a3e][tier], 0.15), mat([0x5a4a38, 0x5a4a38, 0x2f3a52, 0x33452a][tier], 0.1), mat(0xd8cfb8, 0.2));
    s.ell([-0.2, 0.0, 0.34], [0.42, 0.3, 0.27], c).ell([0.16, 0.0, 0.33], [0.26, 0.23, 0.2], c).melt(0.1).ell([0.4, 0.0, 0.28], [0.17, 0.17, 0.14], d).melt(0.05);
    for i in 0..4 { s.ell([-0.48 + i as f32 * 0.17, 0.0, 0.5 + 0.05 * (i as f32 - 1.5).abs() * -1.0], [0.07, 0.24, 0.13], d); }
    if tier > 1 { for i in 0..5 { let x = -0.46 + i as f32 * 0.16; for y in [-0.12, 0.12] { s.rod([x, y, 0.54], [x - 0.07, y * 1.6, 0.72], 0.035, 0.008, claw); } } }
    for y in [-1.0, 1.0] { s.rod([0.46, y * 0.1, 0.24], [0.68, y * 0.17, 0.2], 0.055, 0.035, claw).rod([0.68, y * 0.17, 0.2], [0.78, y * 0.05, 0.18], 0.035, 0.012, claw).ball([0.45, y * 0.09, 0.38], 0.03, mat(0xff5030, 0.0).clean().glow(0.8)); legs(&mut s, y, t, d); }
    face(&s, dir)
}
fn legs(s: &mut Solid, y: f32, t: f32, d: Mat) { for (i, x) in [-0.36, -0.08, 0.18].iter().enumerate() { let a = t + i as f32 * 2.1 + if y > 0.0 { PI } else { 0.0 }; let sw = a.sin() * 0.14; let k = [x + sw * 0.5, y * 0.42, 0.36]; s.rod([*x, y * 0.2, 0.28], k, 0.06, 0.045, d).rod(k, [x + sw, y * 0.6, (a.cos() * 0.1).max(0.0)], 0.045, 0.02, d); } }
fn face(s: &Solid, dir: u32) -> Solid { let mut o = Solid::new(); o.join(s, [0.5, 0.5, 0.0]); o.spin(0.5, 0.5, dir as f32 / 8.0 * TAU - PI / 2.0) }
fn spitter(dir: u32, f: u32, tier: usize) -> Solid {
    let mut s = Solid::new(); let t = f as f32 / 8.0 * TAU;
    let (c, d, sac) = (mat([0x9a8a5a, 0xa8583f, 0x55759c, 0x6a9446][tier], 0.15), mat(0x4a4034, 0.1), mat([0xc9b23a, 0xd08a2a, 0x9ac84a, 0xb8e04a][tier], 0.4).clean().glow(0.18));
    s.ell([-0.26, 0.0, 0.36], [0.34, 0.27, 0.27], c).ell([0.1, 0.0, 0.42], [0.22, 0.17, 0.16], c).melt(0.12).ell([0.36, 0.0, 0.5], [0.2, 0.12, 0.11], c).melt(0.08);
    s.ell([-0.4, 0.0, 0.52], [0.2, 0.18, 0.17], sac).cone([0.5, 0.0, 0.48], 0.07, 0.1, 0.14, d).along(0);
    for y in [-1.0, 1.0] { s.ell([-0.12, y * 0.17, 0.52], [0.13, 0.09, 0.1], sac).ball([0.4, y * 0.09, 0.6], 0.03, mat(0xff5030, 0.0).clean().glow(0.8)).rod([0.42, y * 0.07, 0.42], [0.58, y * 0.13, 0.36], 0.035, 0.012, mat(0xd8cfb8, 0.2)); legs(&mut s, y, t, d); }
    face(&s, dir)
}
/// A worm out of the ground, its neck swaying over `f` of 4 frames.
fn worm(dir: u32, f: u32) -> Solid {
    let mut s = Solid::new(); let w = (f as f32 / 4.0 * TAU).sin() * 0.06; let (c, d) = (mat(0x8a5a48, 0.15), mat(0x4a2a2c, 0.2));
    s.ell([0.0, 0.0, 0.0], [0.42, 0.4, 0.14], mat(0x6a5545, 0.0));
    let q: Vec<[f32; 3]> = (0..7).map(|i| { let k = i as f32 / 6.0; [-0.06 + 0.42 * k * k, w * k * 2.0, 0.05 + 0.95 * (k * PI * 0.62).sin()] }).collect();
    for i in 0..6 { s.rod(q[i], q[i + 1], 0.2 - i as f32 * 0.012, 0.19 - i as f32 * 0.012, c).melt(0.03); s.ring(q[i], 0.17 - i as f32 * 0.01, 0.05, d); }
    let h = q[6]; s.ell([h[0] + 0.06, h[1], h[2]], [0.2, 0.17, 0.16], c).melt(0.05).ell([h[0] + 0.2, h[1], h[2] - 0.03], [0.1, 0.11, 0.1], mat(0x7a2438, 0.3).glow(0.2));
    for i in 0..5 { let a = i as f32 / 5.0 * TAU; s.rod([h[0] + 0.14, h[1] + a.cos() * 0.13, h[2] + a.sin() * 0.12], [h[0] + 0.33, h[1] + a.cos() * 0.07, h[2] + a.sin() * 0.06], 0.035, 0.008, mat(0xd8cfb8, 0.2)); }
    face(&s, dir)
}
fn dead(tier: usize) -> Solid {
    let mut s = Solid::new(); let (c, d) = (mat([0x6f633f, 0x7d3d33, 0x40587c, 0x4c7035][tier], 0.1), mat(0x4a3f32, 0.0));
    s.ell([0.5, 0.52, 0.0], [0.5, 0.36, 0.035], mat(0x5a2a22, 0.35)).ell([0.42, 0.5, 0.1], [0.38, 0.28, 0.17], c).ell([0.74, 0.55, 0.08], [0.15, 0.15, 0.11], d);
    for i in 0..6 { let a = i as f32 * 1.05 + 0.4; s.rod([0.45 + a.cos() * 0.22, 0.5 + a.sin() * 0.18, 0.18], [0.45 + a.cos() * 0.5, 0.5 + a.sin() * 0.4, 0.06], 0.04, 0.016, d); } s
}
fn fallen() -> Solid {
    let mut s = Solid::new(); let p = pal(); let (suit, plate) = (mat(0x4b4a3c, 0.1), mat(0xb86a2a, 0.3));
    s.rod([0.36, 0.5, 0.14], [0.68, 0.48, 0.14], 0.16, 0.19, suit).rod([0.46, 0.5, 0.2], [0.64, 0.49, 0.2], 0.14, 0.16, plate).ball([0.95, 0.46, 0.16], 0.18, plate).ell([1.02, 0.46, 0.2], [0.13, 0.14, 0.11], mat(0x3f7f9a, 0.8).clean());
    for (y, e) in [(0.42, 0.28), (0.58, 0.72)] { s.rod([0.36, y, 0.1], [0.02, e, 0.08], 0.09, 0.08, suit).rod([0.02, e, 0.08], [-0.22, e + 0.05, 0.08], 0.08, 0.07, p.rubber).rod([0.72, y + (y - 0.5) * 1.2, 0.12], [0.6, y + (y - 0.5) * 4.0, 0.07], 0.07, 0.06, suit); } s
}
/// The rocket, standing on (x, y) with its base at height z.
fn rocket(s: &mut Solid, x: f32, y: f32, z: f32, k: f32, fire: bool) {
    let p = pal(); let (white, red) = (mat(0xd5d6d0, 0.35), mat(0xb8452e, 0.3));
    s.cyl([x, y, z], 0.72 * k, 3.0 * k, 0.05, white).cone([x, y, z + 3.0 * k], 0.72 * k, 0.12 * k, 1.25 * k, white).ball([x, y, z + 4.25 * k], 0.13 * k, red);
    for h in [0.5, 1.7, 2.8] { s.ring([x, y, z + h * k], 0.72 * k, 0.05 * k, p.dark); } s.cyl([x, y, z + 1.95 * k], 0.735 * k, 0.4 * k, 0.0, red);
    for i in 0..4 { let a = i as f32 * PI / 2.0 + 0.6; let (c, n) = (a.cos(), a.sin()); s.rod([x + c * 0.66 * k, y + n * 0.66 * k, z + 1.2 * k], [x + c * 1.2 * k, y + n * 1.2 * k, z + 0.02], 0.09 * k, 0.12 * k, red).rod([x + c * 0.62 * k, y + n * 0.62 * k, z + 0.25 * k], [x + c * 1.15 * k, y + n * 1.15 * k, z + 0.05], 0.09 * k, 0.1 * k, red); }
    s.cone([x, y, z - 0.3 * k], 0.5 * k, 0.3 * k, 0.34 * k, p.dark);
    if fire { s.cone([x, y, z - 2.6 * k], 0.06 * k, 0.5 * k, 2.4 * k, p.fire).cone([x, y, z - 1.5 * k], 0.04 * k, 0.28 * k, 1.3 * k, mat(0xfff0b0, 0.0).clean().glow(1.6)); }
}
/// Nine by nine: a ring of concrete and machinery around a shaft. `open` 0 is shut, 1 shows the rocket standing in it.
fn silo(open: bool) -> Solid {
    let p = pal(); let mut s = Solid::new(); let (con, trim, teal) = (mat(0x8d8b82, 0.0), mat(0x6a675d, 0.3), mat(0x4c7f78, 0.45)); let c = 4.5;
    s.bx([0.12, 0.12, 0.0], [8.76, 8.76, 0.3], 0.1, con).bx([0.55, 0.55, 0.2], [7.9, 7.9, 0.5], 0.14, trim);
    s.cyl([c, c, 0.4], 3.05, 0.75, 0.08, con).cyl([c, c, 0.4], 2.45, 1.5, 0.02, p.black).cut();
    for i in 0..24 { let a = i as f32 / 24.0 * TAU; s.bx([c + a.cos() * 2.75 - 0.16, c + a.sin() * 2.75 - 0.1, 1.08], [0.32, 0.2, 0.09], 0.02, if i % 2 == 0 { p.yellow } else { p.black }).yaw(a); }
    if open { s.cyl([c, c, 0.0], 2.5, 0.43, 0.0, p.black); s.ring([c, c, 0.95], 2.4, 0.1, p.iron); rocket(&mut s, c, c, 0.35, 1.25, false); for i in 0..4 { let a = i as f32 * PI / 2.0 + PI / 4.0; s.rod([c + a.cos() * 2.5, c + a.sin() * 2.5, 1.2], [c + a.cos() * 1.05, c + a.sin() * 1.05, 2.0], 0.13, 0.1, p.yellow); } }
    else { s.cyl([c, c, 0.55], 2.44, 0.42, 0.04, p.iron); for i in 0..6 { let a = i as f32 / 6.0 * TAU; s.rod([c, c, 0.97], [c + a.cos() * 2.4, c + a.sin() * 2.4, 0.97], 0.05, 0.05, p.black); } s.cyl([c, c, 0.9], 0.5, 0.2, 0.04, p.dark).hex([c, c, 1.05], 0.3, 0.12, p.yellow); }
    // Corner blocks: tanks, a crane, cabinets.
    for (x, y) in [(1.35, 1.35), (7.65, 1.35), (1.35, 7.65), (7.65, 7.65)] { s.bx([x - 0.75, y - 0.75, 0.3], [1.5, 1.5, 0.75], 0.1, teal); rivets(&mut s, x - 0.6, y + 0.66, x + 0.6, y + 0.66, 0.95, 6, p.bright); }
    s.cyl([1.35, 1.35, 1.0], 0.55, 1.15, 0.12, p.copper).cyl([1.35, 1.35, 2.1], 0.2, 0.2, 0.03, p.dark).cyl([7.65, 1.35, 1.0], 0.55, 1.15, 0.12, p.bright).cyl([7.65, 1.35, 2.1], 0.2, 0.2, 0.03, p.dark);
    s.bx([0.95, 7.25, 1.0], [0.8, 0.8, 0.7], 0.06, p.dark).bx([1.05, 8.0, 1.15], [0.6, 0.08, 0.4], 0.01, mat(0x3fb8c8, 0.0).clean().glow(0.6));
    for i in 0..3 { s.bx([7.05 + i as f32 * 0.42, 7.1, 1.0], [0.32, 1.1, 0.5], 0.04, p.iron); }
    for (a, b) in [([2.2, 0.95, 0.75], [6.8, 0.95, 0.75]), ([0.95, 2.2, 0.75], [0.95, 6.8, 0.75]), ([8.05, 2.2, 0.75], [8.05, 6.8, 0.75])] { s.tube(a, b, 0.17, p.copper); }
    for i in 0..4 { s.bx([2.5 + i as f32, 8.12, 0.6], [0.7, 0.4, 0.3], 0.03, if i % 2 == 0 { p.yellow } else { p.dark }); }
    s
}
fn beacon(f: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let t = f as f32 / F as f32; let g = 0.5 + 0.5 * (t * TAU).sin(); let c = mat(0x5d6470, 0.5);
    s.bx([0.14, 0.14, 0.0], [2.72, 2.72, 0.26], 0.07, p.dark).hex([1.5, 1.5, 0.2], 1.12, 0.55, c);
    for (x, y) in [(0.4, 0.4), (2.6, 0.4), (0.4, 2.6), (2.6, 2.6)] { s.cyl([x, y, 0.1], 0.2, 0.62, 0.04, p.iron).rod([x, y, 0.65], [1.5 + (x - 1.5) * 0.2, 1.5 + (y - 1.5) * 0.2, 1.75], 0.07, 0.06, p.iron); }
    s.cyl([1.5, 1.5, 0.7], 0.42, 1.0, 0.05, p.dark);
    for i in 0..4 { s.ring([1.5, 1.5, 0.95 + i as f32 * 0.22], 0.44, 0.06, p.copper); }
    s.cyl([1.5, 1.5, 1.7], 0.3, 0.2, 0.03, p.bright).ball([1.5, 1.5, 2.1], 0.27, mat(0x5fc8ff, 0.2).clean().glow(0.4 + 0.8 * g)).ring([1.5, 1.5, 2.1], 0.4, 0.045, p.brass);
    for x in [0.95, 1.75] { s.bx([x, 2.42, 0.3], [0.3, 0.2, 0.32], 0.02, mat(0x3d8fd6, 0.2).clean().glow(0.2)); } s
}
/// A pool of oil with crude welling up: `l` is how rich it looks.
fn well(l: u32, v: u32) -> Solid {
    let mut s = Solid::new(); let (oil, mud) = (mat(0x0f0d0c, 0.9).clean(), mat(0x3a2f24, 0.1)); let r = 0.4 + l as f32 * 0.07; let a0 = v as f32 * 1.7;
    s.ell([0.5, 0.5, 0.0], [r * 1.3, r * 1.12, 0.05], mud).ell([0.5, 0.5, 0.02], [r, r * 0.86, 0.06], oil);
    for i in 0..7u32 { let a = a0 + i as f32 * 0.9; let q = r * (0.75 + 0.5 * rnd(i, v)); s.ell([0.5 + a.cos() * q, 0.5 + a.sin() * q * 0.85, 0.0], [0.16 + 0.12 * rnd(i, v + 4), 0.14, 0.065], oil).melt(0.06); let b = a + 0.5; lump(&mut s, 0.5 + b.cos() * r * 1.18, 0.5 + b.sin() * r * 1.0, 0.03, 0.07 + 0.05 * rnd(i, v + 8), i + v * 9, mat(0x5a4d3e, 0.0)); }
    s.ball([0.5, 0.5, 0.05], 0.13, oil).melt(0.08).ball([0.66, 0.42, 0.04], 0.08, oil).melt(0.05); s
}
fn nest(f: u32, green: bool) -> Solid {
    let mut s = Solid::new(); let (c, d) = if green { (mat(0x7a7a48, 0.1), mat(0x4a5a24, 0.3)) } else { (mat(0x8a6a52, 0.1), mat(0x5c2f3c, 0.3)) }; let w = (f as f32 / 8.0 * TAU).sin() * 0.05;
    s.ell([2.5, 2.4, 0.0], [2.1, 1.9, 0.6], mat(0x6a5545, 0.05)); for (i, (x, y, r, h)) in [(1.6, 1.7, 0.75, 1.5), (3.2, 1.6, 0.85, 1.9), (2.4, 2.8, 0.95, 1.3), (3.8, 2.9, 0.6, 1.1), (1.1, 3.0, 0.6, 0.9), (2.5, 1.1, 0.5, 1.2)].iter().enumerate() { let k = 1.0 + w * if i % 2 == 0 { 1.0 } else { -1.0 }; s.cone([*x, *y, 0.0], r * 1.1, r * 0.62 * k, *h, c).melt(0.35).ring([*x, *y, *h], r * 0.6 * k, 0.13, c).melt(0.12).cyl([*x, *y, h - 0.35], r * 0.5 * k, 0.8, 0.02, d).cut(); s.cyl([*x, *y, h - 0.42], r * 0.52, 0.1, 0.02, mat(0x7a2438, 0.3).glow(0.3)); }
    for i in 0..14 { let a = i as f32 * 0.449; let q = 1.75 + 0.3 * rnd(i, 3); s.rod([2.5 + a.cos() * 1.4, 2.4 + a.sin() * 1.3, 0.35], [2.5 + a.cos() * q * 1.2, 2.4 + a.sin() * q * 1.1, 0.02], 0.16, 0.07, c).melt(0.15); } s
}

/// An item lying in a one by one square.
fn item(kind: &str, c: u32) -> Option<Solid> {
    let p = pal(); let mut s = Solid::new(); let m = |k: f32| mat(c, k);
    match kind {
        "ore" => { for (x, y, z, r) in [(0.3, 0.72, 0.2, 0.24), (0.72, 0.74, 0.2, 0.24), (0.5, 0.42, 0.2, 0.25), (0.52, 0.64, 0.46, 0.22)] { let a = x * 9.0; lump(&mut s, x, y, z, r * 0.92, (a * 13.0) as u32, m(0.25)); } }
        "plate" => { for i in 0..3 { let o = i as f32 * 0.03; s.bx([0.1 + o, 0.22 - o, i as f32 * 0.13], [0.76, 0.62, 0.11], 0.03, m(0.85)).yaw(0.1 * i as f32 - 0.1); } s.bx([0.3, 0.36, 0.37], [0.4, 0.28, 0.03], 0.01, m(0.9)); }
        "brick" => { for (x, y, z) in [(0.06, 0.55, 0.0), (0.52, 0.55, 0.0), (0.06, 0.2, 0.0), (0.52, 0.2, 0.0), (0.28, 0.4, 0.23)] { s.bx([x, y, z], [0.42, 0.3, 0.2], 0.03, m(0.0)); } }
        "gear" => { s.gear([0.5, 0.55, 0.12], 0.42, 9, 0.2, 0.2, m(0.85)).cyl([0.5, 0.55, 0.1], 0.2, 0.18, 0.02, p.dark).cyl([0.5, 0.55, 0.1], 0.1, 0.4, 0.0, p.black).cut(); }
        "stick" => { for i in 0..4 { let o = i as f32 * 0.15; s.rod([0.12 + o, 0.85, 0.08], [0.42 + o, 0.2, 0.08], 0.05, 0.05, m(0.85)); } }
        "coil" => { for i in 0..4 { s.ring([0.5, 0.55, 0.08 + i as f32 * 0.11], 0.34 - 0.015 * (i % 2) as f32, 0.065, m(0.9)); } s.rod([0.8, 0.6, 0.4], [0.95, 0.85, 0.05], 0.045, 0.04, m(0.9)); }
        "chip" => { s.bx([0.08, 0.2, 0.02], [0.84, 0.66, 0.07], 0.02, m(0.1).clean()); s.bx([0.36, 0.36, 0.08], [0.3, 0.26, 0.1], 0.02, p.black); for (x, y) in [(0.18, 0.32), (0.18, 0.52), (0.18, 0.7), (0.76, 0.3), (0.76, 0.5)] { s.cyl([x + 0.03, y, 0.08], 0.05, 0.13, 0.01, p.copper); } for i in 0..5 { s.bx([0.36 + i as f32 * 0.066, 0.62, 0.08], [0.026, 0.12, 0.03], 0.0, p.bright); } s.bx([0.3, 0.78, 0.08], [0.46, 0.05, 0.03], 0.0, p.brass); }
        "flask" => { s.cone([0.5, 0.62, 0.0], 0.33, 0.12, 0.62, m(0.35).clean().glow(0.35)).cyl([0.5, 0.62, 0.55], 0.11, 0.3, 0.02, mat(0xc8d4da, 0.7).clean()).ring([0.5, 0.62, 0.84], 0.12, 0.035, mat(0xdfe8ec, 0.8).clean()).cyl([0.5, 0.62, 0.86], 0.09, 0.1, 0.02, mat(0x8a5f36, 0.0)).ring([0.5, 0.62, 0.03], 0.31, 0.04, mat(0xc8d4da, 0.7).clean()); }
        "log" => { for (y, z) in [(0.35, 0.15), (0.68, 0.15), (0.52, 0.42)] { s.tube([0.1, y, z], [0.9, y - 0.06, z], 0.15, m(0.0)); s.tube([0.88, y - 0.055, z], [0.905, y - 0.06, z], 0.12, mat(0xd0a878, 0.0)); s.tube([0.095, y, z], [0.12, y, z], 0.12, mat(0xd0a878, 0.0)); } }
        "powder" => { s.cone([0.5, 0.58, 0.0], 0.42, 0.05, 0.42, m(0.0)); for i in 0..14 { let a = i as f32 * 2.4; let r = 0.12 + 0.26 * rnd(i, 1); s.ball([0.5 + a.cos() * r, 0.58 + a.sin() * r, 0.36 - r * 0.8], 0.06, m(0.0)); } }
        "bar" => { for (x, y, z) in [(0.08, 0.5, 0.0), (0.2, 0.28, 0.0), (0.14, 0.4, 0.2)] { s.bx([x, y, z], [0.7, 0.24, 0.17], 0.04, m(0.3).clean()); } }
        "engine" => { s.bx([0.18, 0.32, 0.05], [0.64, 0.5, 0.36], 0.05, mat(0x8a7a5c, 0.6)); for x in [0.32, 0.5, 0.68] { s.cyl([x, 0.5, 0.36], 0.09, 0.26, 0.02, p.bright); } s.gear([0.5, 0.86, 0.24], 0.17, 8, 0.08, 0.0, p.iron).along(1); s.tube([0.1, 0.6, 0.2], [0.9, 0.6, 0.2], 0.07, p.copper); }
        "battery" => { s.cyl([0.5, 0.58, 0.0], 0.24, 0.62, 0.04, mat(0x4d5a63, 0.6)).cyl([0.5, 0.58, 0.14], 0.25, 0.3, 0.01, m(0.2).clean()).cyl([0.5, 0.58, 0.6], 0.1, 0.12, 0.02, p.copper); }
        "bullets" => { s.bx([0.16, 0.36, 0.0], [0.68, 0.42, 0.34], 0.03, mat(0x5a5a42, 0.3)); for i in 0..5 { s.cyl([0.24 + i as f32 * 0.13, 0.57, 0.28], 0.05, 0.22, 0.01, p.brass).cone([0.24 + i as f32 * 0.13, 0.57, 0.5], 0.045, 0.008, 0.14, m(0.8)); } }
        "grenade" => { s.ell([0.5, 0.58, 0.26], [0.24, 0.24, 0.28], m(0.3)); for z in [0.14, 0.27, 0.4] { s.ring([0.5, 0.58, z], 0.235, 0.02, p.black); } s.cyl([0.5, 0.58, 0.5], 0.08, 0.14, 0.02, p.iron).ring([0.64, 0.6, 0.6], 0.07, 0.02, p.bright); }
        "gun" => { s.tube([0.06, 0.4, 0.2], [0.7, 0.4, 0.2], 0.055, p.dark).bx([0.42, 0.33, 0.1], [0.46, 0.14, 0.2], 0.03, p.dark).rod([0.76, 0.4, 0.1], [0.84, 0.72, 0.08], 0.07, 0.07, mat(0x7a5230, 0.0)); }
        "shotgun" => { let wood = mat(0x7a5230, 0.0); s.tube([0.0, 0.4, 0.22], [0.62, 0.4, 0.22], 0.05, p.dark).tube([0.0, 0.5, 0.2], [0.56, 0.5, 0.2], 0.045, p.iron).rod([0.2, 0.52, 0.2], [0.42, 0.52, 0.2], 0.075, 0.075, wood).bx([0.54, 0.35, 0.12], [0.22, 0.2, 0.2], 0.04, p.dark).rod([0.76, 0.46, 0.2], [0.98, 0.64, 0.17], 0.06, 0.1, wood); }
        "shells" => { for (x, y) in [(0.24, 0.4), (0.5, 0.4), (0.76, 0.4), (0.37, 0.66), (0.63, 0.66)] { s.cyl([x, y, 0.0], 0.11, 0.12, 0.02, p.brass).cyl([x, y, 0.1], 0.1, 0.34, 0.03, m(0.1).clean()); } }
        "armor" => { let c = m(0.5); s.bx([0.26, 0.26, 0.0], [0.48, 0.56, 0.24], 0.1, c).bx([0.4, 0.2, 0.06], [0.2, 0.16, 0.3], 0.04, p.black).cut(); for x in [0.2, 0.8] { s.ell([x, 0.34, 0.14], [0.17, 0.15, 0.15], c).ring([x, 0.34, 0.2], 0.13, 0.02, p.dark); } s.bx([0.3, 0.6, 0.2], [0.4, 0.04, 0.07], 0.01, p.dark).bx([0.3, 0.7, 0.2], [0.4, 0.04, 0.07], 0.01, p.dark).bx([0.485, 0.38, 0.2], [0.03, 0.2, 0.07], 0.01, p.dark); for (x, y) in [(0.34, 0.44), (0.66, 0.44)] { s.ball([x, y, 0.24], 0.03, p.brass); } }
        "smg" => { let wood = mat(0x7a5230, 0.0); s.tube([0.0, 0.42, 0.24], [0.42, 0.42, 0.24], 0.045, p.bright).bx([0.3, 0.34, 0.14], [0.46, 0.17, 0.22], 0.03, p.dark).cyl([0.45, 0.62, 0.12], 0.17, 0.16, 0.03, p.iron).ring([0.45, 0.62, 0.29], 0.1, 0.02, p.dark).rod([0.24, 0.48, 0.2], [0.2, 0.7, 0.18], 0.055, 0.05, wood).rod([0.68, 0.46, 0.2], [0.74, 0.72, 0.18], 0.055, 0.05, wood).bx([0.76, 0.38, 0.16], [0.24, 0.2, 0.14], 0.04, wood); }
        "cube" => { s.bx([0.18, 0.3, 0.0], [0.64, 0.56, 0.5], 0.04, m(0.0)); }
        "concrete" => { for (i, (x, y)) in [(0.06, 0.52), (0.5, 0.52), (0.06, 0.18), (0.5, 0.18)].iter().enumerate() { s.bx([*x, *y, 0.0], [0.42, 0.32, 0.12 + 0.02 * (i % 2) as f32], 0.015, m(0.0)); } s.bx([0.28, 0.36, 0.13], [0.44, 0.34, 0.12], 0.015, m(0.0)); }
        "module1" | "module2" | "module3" => { let n = kind.as_bytes()[6] - b'0'; s.bx([0.1, 0.18, 0.02], [0.8, 0.7, 0.1], 0.03, p.dark).bx([0.18, 0.26, 0.1], [0.64, 0.54, 0.16], 0.04, m(0.3).clean().glow(0.12)); for i in 0..n { s.bx([0.27 + i as f32 * 0.17, 0.36, 0.24], [0.11, 0.34, 0.06], 0.01, mat(0xf4f1e2, 0.0).clean().glow(0.8)); } for i in 0..5 { s.bx([0.18 + i as f32 * 0.14, 0.86, 0.03], [0.07, 0.08, 0.06], 0.0, p.brass); } }
        "motor" => { s.cyl([0.5, 0.56, 0.32], 0.3, 0.56, 0.04, m(0.6)).along(0); for i in 0..4 { s.cyl([0.32 + i as f32 * 0.12, 0.56, 0.32], 0.33, 0.04, 0.01, p.dark).along(0); } s.tube([0.75, 0.56, 0.32], [0.98, 0.56, 0.32], 0.07, p.bright).bx([0.3, 0.4, 0.55], [0.36, 0.3, 0.12], 0.02, p.copper); }
        "builder" | "carrier" => { s = flyer(c, kind == "builder", 0); }
        "robot" => { s.ell([0.5, 0.55, 0.4], [0.24, 0.24, 0.2], m(0.6)).ell([0.5, 0.74, 0.42], [0.12, 0.1, 0.09], p.glass); for (x, y) in [(0.16, 0.3), (0.84, 0.3), (0.16, 0.82), (0.84, 0.82)] { s.rod([0.5, 0.55, 0.42], [x, y, 0.45], 0.045, 0.04, p.dark).ring([x, y, 0.48], 0.13, 0.03, p.yellow).cyl([x, y, 0.44], 0.1, 0.03, 0.0, p.iron); } }
        "lattice" => { for i in 0..3 { let o = 0.16 + i as f32 * 0.32; s.rod([o, 0.18, 0.12], [o, 0.88, 0.12], 0.045, 0.045, m(0.7)).rod([0.12, 0.22 + i as f32 * 0.31, 0.12], [0.88, 0.22 + i as f32 * 0.31, 0.12], 0.045, 0.045, m(0.7)).rod([o, 0.18, 0.4], [o, 0.88, 0.4], 0.045, 0.045, m(0.7)); } for i in 0..2 { for k in 0..2 { let (x, y) = (0.16 + i as f32 * 0.32, 0.22 + k as f32 * 0.31); s.rod([x, y, 0.12], [x + 0.32, y + 0.31, 0.4], 0.035, 0.035, p.bright).rod([x + 0.32, y, 0.12], [x, y + 0.31, 0.4], 0.035, 0.035, p.bright); } } }
        "rail" => { for i in 0..4 { s.bx([0.06 + i as f32 * 0.24, 0.16, 0.0], [0.14, 0.74, 0.08], 0.01, mat(0x6a4a30, 0.0)); } for y in [0.28, 0.7] { s.bx([0.0, y, 0.07], [1.0, 0.09, 0.14], 0.02, m(0.85)); } }
        "canister" => { s.cyl([0.5, 0.58, 0.0], 0.27, 0.68, 0.08, m(0.4)).cyl([0.5, 0.58, 0.2], 0.28, 0.1, 0.0, mat(0xe8dcc0, 0.2)).cyl([0.5, 0.58, 0.66], 0.1, 0.14, 0.02, p.dark).ring([0.5, 0.58, 0.84], 0.1, 0.03, p.bright); }
        "rocket" => { rocket(&mut s, 0.5, 0.6, 0.12, 0.26, false); }
        "satellite" => { s.bx([0.38, 0.44, 0.24], [0.24, 0.26, 0.36], 0.03, m(0.8)).cone([0.5, 0.57, 0.6], 0.04, 0.17, 0.12, p.bright); for x in [0.0, 0.68] { s.bx([x, 0.42, 0.38], [0.32, 0.3, 0.03], 0.0, mat(0x2c4f9a, 0.6).clean()); } s.tube([0.3, 0.57, 0.4], [0.7, 0.57, 0.4], 0.03, p.iron); }
        "wrench" => { s.rod([0.2, 0.84, 0.1], [0.68, 0.36, 0.1], 0.075, 0.075, p.bright).cyl([0.74, 0.3, 0.02], 0.2, 0.16, 0.02, p.bright).bx([0.7, 0.04, -0.1], [0.14, 0.26, 0.5], 0.0, p.black).yaw(0.78).cut().bx([0.1, 0.24, 0.0], [0.4, 0.26, 0.2], 0.03, m(0.2)); }
        "drop" => { s.ell([0.5, 0.6, 0.3], [0.3, 0.3, 0.32], m(0.5).clean().glow(0.12)).cone([0.5, 0.6, 0.45], 0.24, 0.01, 0.52, m(0.5).clean().glow(0.12)).melt(0.1); }
        _ => return None,
    }
    Some(s)
}

/// An inserter with its arm out, for the inventory.
fn inserter_icon(c: u32, reach: f32) -> Solid {
    let mut s = inserter(c); let p = pal(); let m = mat(c, 0.3); let e = [0.5 + reach * 0.42, 0.42, 1.15]; let h = [0.5 + reach, 0.5, 0.5];
    s.rod([0.5, 0.5, 0.42], e, 0.085, 0.075, m).ball(e, 0.11, p.dark).rod(e, h, 0.07, 0.055, m); for y in [-0.12, 0.12] { s.rod([h[0], 0.5 + y, 0.5], [h[0] + 0.04, 0.5 + y * 0.8, 0.26], 0.04, 0.03, p.bright); } s.bx([h[0] - 0.05, 0.34, 0.46], [0.1, 0.32, 0.09], 0.02, p.dark); s
}
fn belt_icon(tier: usize) -> Solid {
    let p = pal(); let mut s = Solid::new(); let y = mat([0xd9a02b, 0xc23b34, 0x3b9fd1][tier], 0.2).clean();
    s.bx([0.0, 0.14, 0.0], [1.5, 0.78, 0.16], 0.02, p.rubber); for v in [0.08, 0.86] { s.bx([-0.02, v, 0.0], [1.54, 0.09, 0.24], 0.02, p.iron); }
    for i in 0..3 { let x = 0.2 + i as f32 * 0.48; for k in [-1.0, 1.0] { s.rod([x + 0.2, 0.53, 0.15], [x, 0.53 + k * 0.26, 0.15], 0.05, 0.05, y); } } s
}
/// Small plants and stones scattered over open ground.
fn decal(k: u32) -> Solid {
    let mut s = Solid::new();
    match k {
        0..=3 => { let g = [[0x6c7a30, 0x566528], [0x87803a, 0x6d6c30], [0x4c6430, 0x3f5528], [0x94874a, 0x7a6f3a]][k as usize]; for i in 0..26u32 { let a = rnd(i, k + 60) * TAU; let q = 0.1 + 0.24 * rnd(i, k + 61); s.rod([0.5 + a.cos() * 0.06, 0.5 + a.sin() * 0.06, 0.0], [0.5 + a.cos() * q, 0.5 + a.sin() * q, 0.16 + 0.3 * rnd(i, k + 62)], 0.028, 0.008, mat(g[i as usize % 2], 0.0)); } }
        4 | 5 => { let c = mat(0x8a7f6c, 0.0); for i in 0..4 { let r = 0.05 + 0.09 * rnd(i, k); lump(&mut s, 0.2 + 0.6 * rnd(i, k + 3), 0.3 + 0.5 * rnd(i, k + 4), r * 0.2, r, i + k * 9, c); } }
        6 => { for i in 0..40u32 { let (u, v) = (rnd(i, 71) * TAU, rnd(i, 72)); let q = (1.0 - v * v).sqrt() * 0.36; s.ball([0.5 + u.cos() * q, 0.5 + u.sin() * q, 0.06 + v * 0.3], 0.05 + 0.04 * rnd(i, 73), mat([0x5a6b2e, 0x4a5a28, 0x6e7a38][i as usize % 3], 0.0)); } }
        _ => { for i in 0..9u32 { let (x, y) = (0.15 + 0.7 * rnd(i, 81), 0.2 + 0.6 * rnd(i, 82)); let z = 0.12 + 0.12 * rnd(i, 83); s.rod([x, y, 0.0], [x + 0.03, y, z], 0.015, 0.012, mat(0x5a6b2e, 0.0)).ball([x + 0.03, y, z], 0.045, mat([0xd8c25a, 0xc9d0d8][i as usize % 2], 0.0)); } }
    }
    s
}

/// The same thing mirrored: poses 4 to 7.
fn mirrored(j: &mut Jobs, name: &str, w: f32, top: f32, f: u32, state: &str, s: &Solid) { let m = s.mirror(w); for d in 0..4 { put(j, format!("{name}/{}/{f}{state}", d + 4), w, w, top, m.quarter(w, w, d)); } }
/// A wide deck for things to land on, with a ring of lights and hatches at the sides.
fn pad() -> Solid {
    let p = pal(); let mut s = Solid::new(); let (con, deck, blue) = (mat(0x8d8b82, 0.0), mat(0x5d6063, 0.35), mat(0x3f7fa6, 0.4)); let c = 4.0;
    s.bx([0.1, 0.1, 0.0], [7.8, 7.8, 0.3], 0.1, con).bx([0.5, 0.5, 0.2], [7.0, 7.0, 0.4], 0.12, deck);
    s.cyl([c, c, 0.4], 2.9, 0.42, 0.06, con).cyl([c, c, 0.6], 2.55, 0.28, 0.03, deck);
    s.ring([c, c, 0.88], 2.25, 0.07, p.yellow).ring([c, c, 0.88], 1.1, 0.06, p.yellow);
    for i in 0..4 { let a = i as f32 * PI / 2.0; s.bx([c + a.cos() * 1.68 - 0.42, c + a.sin() * 1.68 - 0.07, 0.84], [0.84, 0.14, 0.07], 0.01, p.yellow).yaw(a); }
    for i in 0..16 { let a = i as f32 / 16.0 * TAU; s.ball([c + a.cos() * 2.73, c + a.sin() * 2.73, 0.86], 0.08, if i % 2 == 0 { mat(0xffb040, 0.0).clean().glow(1.1) } else { p.dark }); }
    for i in 0..12 { let a = i as f32 / 12.0 * TAU; s.rod([c + a.cos() * 1.2, c + a.sin() * 1.2, 0.87], [c + a.cos() * 2.15, c + a.sin() * 2.15, 0.87], 0.018, 0.018, p.black); }
    // Three hatches, a stack of crates and a mast at the corners.
    for (x, y) in [(1.2, 1.2), (6.8, 1.2), (6.8, 6.8)] { s.bx([x - 0.72, y - 0.72, 0.4], [1.44, 1.44, 0.7], 0.1, blue).bx([x - 0.5, y - 0.5, 1.02], [1.0, 1.0, 0.16], 0.04, p.dark).rod([x, y - 0.45, 1.19], [x, y + 0.45, 1.19], 0.04, 0.04, p.bright); rivets(&mut s, x - 0.58, y + 0.7, x + 0.58, y + 0.7, 0.85, 5, p.bright); }
    s.bx([0.5, 6.1, 0.4], [1.4, 1.4, 0.5], 0.08, blue).cyl([1.2, 6.8, 0.85], 0.32, 0.4, 0.05, p.dark).rod([1.2, 6.8, 1.2], [1.2, 6.8, 2.5], 0.07, 0.05, p.iron).ball([1.2, 6.8, 2.55], 0.1, mat(0xff5040, 0.0).clean().glow(1.2));
    for i in 0..7 { let r = 0.42 - i as f32 * 0.06; let _ = r; let y = -0.42 + i as f32 * 0.14; s.rod([1.2 + 0.36 - y * y, 6.8 + y, 1.75], [1.2 + 0.5 - y * y, 6.8 + y, 2.15], 0.07, 0.06, p.bright); }
    for i in 0..4 { s.bx([2.35 + i as f32 * 0.86, 7.3, 0.42], [0.6, 0.36, 0.26], 0.03, if i % 2 == 0 { p.yellow } else { p.dark }); }
    for (a, b) in [([2.1, 0.8, 0.62], [5.9, 0.8, 0.62]), ([0.8, 2.1, 0.62], [0.8, 5.9, 0.62]), ([7.2, 2.1, 0.62], [7.2, 5.9, 0.62])] { s.tube(a, b, 0.14, p.copper); }
    s
}
/// The five chests that robots use: a steel chest with a coloured band, a lid light, and a landing plate with four guides.
fn robot_chest(c: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let (body, tint) = (mat(0x5f6a74, 0.7), mat(c, 0.25).clean());
    s.bx([0.1, 0.16, 0.0], [0.8, 0.7, 0.14], 0.04, p.dark).bx([0.13, 0.19, 0.08], [0.74, 0.64, 0.44], 0.06, body).bx([0.115, 0.175, 0.2], [0.77, 0.67, 0.15], 0.03, tint);
    s.bx([0.1, 0.16, 0.46], [0.8, 0.7, 0.1], 0.04, p.bright).bx([0.22, 0.27, 0.54], [0.56, 0.48, 0.05], 0.02, tint).bx([0.33, 0.36, 0.57], [0.34, 0.3, 0.05], 0.02, p.black);
    for (x, y) in [(0.14, 0.2), (0.86, 0.2), (0.14, 0.82), (0.86, 0.82)] { s.rod([x, y, 0.5], [x, y, 0.62], 0.045, 0.035, p.iron); }
    s.bx([0.4, 0.84, 0.36], [0.2, 0.05, 0.08], 0.01, mat(c, 0.0).clean().glow(0.9)); for x in [0.2, 0.7] { s.bx([x, 0.84, 0.04], [0.1, 0.05, 0.42], 0.01, p.dark); }
    s
}
/// A robot in the air: four fans round a body. Builders carry two arms, carriers a clamp for a crate.
fn flyer(c: u32, builds: bool, f: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let m = mat(c, 0.35).clean(); let z = 0.42;
    for (i, (x, y)) in [(0.2, 0.28), (0.8, 0.28), (0.2, 0.76), (0.8, 0.76)].iter().enumerate() {
        s.rod([0.5, 0.52, z], [*x, *y, z + 0.04], 0.04, 0.035, p.dark).ring([*x, *y, z + 0.06], 0.135, 0.022, m).cyl([*x, *y, z], 0.035, 0.1, 0.01, p.bright);
        let a = f as f32 * PI / 4.0 + i as f32 * 0.7; s.rod([x - a.cos() * 0.11, y - a.sin() * 0.11, z + 0.07], [x + a.cos() * 0.11, y + a.sin() * 0.11, z + 0.07], 0.016, 0.016, p.bright);
    }
    if builds {
        s.bx([0.33, 0.34, z - 0.12], [0.34, 0.36, 0.24], 0.07, m).bx([0.36, 0.64, z - 0.05], [0.28, 0.09, 0.1], 0.03, p.glass).bx([0.4, 0.4, z + 0.1], [0.2, 0.22, 0.05], 0.02, p.black);
        for x in [0.36, 0.64] { s.rod([x, 0.66, z - 0.1], [x, 0.8, z - 0.22], 0.035, 0.03, p.iron).rod([x, 0.8, z - 0.22], [0.5 + (x - 0.5) * 0.5, 0.88, z - 0.3], 0.03, 0.022, p.bright); }
    } else {
        s.ell([0.5, 0.52, z], [0.23, 0.25, 0.14], m).ell([0.5, 0.7, z + 0.02], [0.11, 0.08, 0.06], p.glass).bx([0.42, 0.38, z + 0.1], [0.16, 0.2, 0.05], 0.02, p.bright);
        for x in [0.32, 0.68] { s.rod([x, 0.52, z - 0.08], [x, 0.52, z - 0.28], 0.035, 0.03, p.iron).rod([x, 0.42, z - 0.28], [x, 0.62, z - 0.28], 0.028, 0.028, p.bright); }
    }
    s.ball([0.5, 0.52, z + 0.17], 0.035, mat(0x7dffa0, 0.0).clean().glow(1.2)); s
}
/// Where robots live and charge: a low block with a hatch in the roof, a charging mast at each corner and a slowly turning dish.
fn roboport(f: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let t = f as f32 / F as f32 * TAU; let (con, wall, hi) = (mat(0x8d8b82, 0.0), mat(0x59636d, 0.55), mat(0xd98a2b, 0.3));
    s.bx([0.1, 0.1, 0.0], [3.8, 3.8, 0.2], 0.08, con).bx([0.5, 0.5, 0.15], [3.0, 3.0, 0.75], 0.16, wall).bx([0.42, 0.42, 0.62], [3.16, 3.16, 0.14], 0.06, p.dark);
    // The hatch: a round well with a yellow lip and four leaves standing open.
    s.cyl([2.0, 2.0, 0.6], 0.98, 0.5, 0.05, p.iron).cyl([2.0, 2.0, 0.7], 0.76, 0.6, 0.0, p.black).cut(); s.cyl([2.0, 2.0, 0.55], 0.74, 0.18, 0.0, p.black).ring([2.0, 2.0, 1.1], 0.87, 0.055, hi);
    for i in 0..8 { let a = i as f32 * TAU / 8.0; s.ball([2.0 + a.cos() * 0.64, 2.0 + a.sin() * 0.64, 0.8], 0.055, mat(0x8fd8ff, 0.0).clean().glow(if (i + f / 2) % 4 == 0 { 1.7 } else { 0.35 })); }
    for i in 0..4 { let a = i as f32 * PI / 2.0 + PI / 4.0; let (x, y) = (2.0 + a.cos() * 1.12, 2.0 + a.sin() * 1.12); s.bx([x - 0.06, y - 0.3, 0.75], [0.12, 0.6, 0.42], 0.03, hi).yaw(a); }
    // Charging masts.
    for (i, (x, y)) in [(0.55, 0.55), (3.45, 0.55), (0.55, 3.45), (3.45, 3.45)].iter().enumerate() {
        s.cyl([*x, *y, 0.1], 0.36, 0.5, 0.05, p.dark).cyl([*x, *y, 0.5], 0.17, 0.75, 0.03, p.iron); for k in 0..3 { s.ring([*x, *y, 0.72 + k as f32 * 0.17], 0.18, 0.04, p.copper); }
        s.ring([*x, *y, 1.3], 0.24, 0.04, p.bright).ball([*x, *y, 1.32], 0.12, mat(0x6fd0ff, 0.1).clean().glow(0.7 + 0.6 * (t + i as f32 * 1.6).sin()));
    }
    // The front: a slatted door between two orange panels.
    s.bx([1.3, 3.42, 0.16], [1.4, 0.16, 0.5], 0.03, p.dark); for i in 0..4 { s.bx([1.38, 3.55, 0.22 + i as f32 * 0.1], [1.24, 0.05, 0.05], 0.01, p.bright); }
    for x in [0.98, 2.82] { s.bx([x, 3.44, 0.2], [0.2, 0.12, 0.42], 0.02, hi); }
    let mut d = Solid::new(); d.rod([2.0, 0.62, 0.75], [2.0, 0.62, 1.5], 0.06, 0.05, p.iron).cone([2.0, 0.5, 1.5], 0.05, 0.26, 0.2, p.bright).ball([2.0, 0.62, 1.52], 0.07, hi); s.join(&d.spin(2.0, 0.62, t), [0.0; 3]);
    rivets_row(&mut s, &p); s
}
fn rivets_row(s: &mut Solid, p: &Pal) { for i in 0..7 { let o = 0.98 + i as f32 * 0.34; s.ball([0.5, o, 0.5], 0.035, p.bright).ball([3.5, o, 0.5], 0.035, p.bright); } }

/// A pipe stub on the edge of a machine, on a tile of its own.
fn nozzle() -> Solid { let p = pal(); let mut s = Solid::new(); flange(&mut s, 0.5, 0.0, 0, &p); s.bx([0.18, 0.06, 0.05], [0.64, 0.3, 0.5], 0.06, p.dark); s }

/// Everything there is to render. `icons` lists (item id, icon kind, colour) from the rules.
pub fn all(icons: &[(String, String, u32)]) -> Jobs {
    let mut j: Jobs = vec![];
    for t in 1..=3 { for f in 0..F { put(&mut j, format!("assembling-machine-{t}/0/{f}"), 3.0, 3.0, 1.45, assembler(t, f)); } }
    for f in 0..F { turned(&mut j, "electric-mining-drill", 3.0, 3.0, 1.75, 4, f, "", &drill(f, true)); turned(&mut j, "burner-mining-drill", 2.0, 2.0, 1.5, 4, f, "", &burner_drill(f, true)); }
    turned(&mut j, "burner-mining-drill", 2.0, 2.0, 1.5, 4, 0, "off", &burner_drill(0, false));
    for (k, n) in ["stone-furnace", "steel-furnace", "electric-furnace"].iter().enumerate() { for f in 0..F { let (s, w, t) = furnace(k as u32, f, true); put(&mut j, format!("{n}/0/{f}"), w, w, t, s); } let (s, w, t) = furnace(k as u32, 0, false); put(&mut j, format!("{n}/0/0off"), w, w, t, s); }
    for f in (0..F).step_by(2) { turned(&mut j, "boiler", 3.0, 2.0, 1.8, 4, f, "", &boiler(true, f)); } turned(&mut j, "boiler", 3.0, 2.0, 1.8, 4, 0, "off", &boiler(false, 0));
    for f in 0..F { turned(&mut j, "steam-engine", 3.0, 5.0, 1.8, 2, f, "", &engine(f, true)); turned(&mut j, "offshore-pump", 1.0, 2.0, 0.7, 4, f, "", &offshore(f)); }
    for m in 0..16 { put(&mut j, format!("pipe/{m}/0"), 1.0, 1.0, 0.6, pipe(m)); put(&mut j, format!("stone-wall/{m}/0"), 1.0, 1.0, 0.85, wall(m)); }
    turned(&mut j, "pipe-to-ground", 1.0, 1.0, 0.6, 4, 0, "", &pipe_ground());
    for (t, pre) in ["", "fast-", "express-"].iter().enumerate() { turned(&mut j, &format!("{pre}underground-belt"), 1.0, 1.0, 0.65, 4, 0, "", &hood(true, t)); turned(&mut j, &format!("{pre}underground-belt"), 1.0, 1.0, 0.65, 4, 0, "up", &hood(false, t)); turned(&mut j, &format!("{pre}splitter"), 2.0, 1.0, 0.62, 4, 0, "", &splitter(t)); }
    for (n, c) in ARMS { put(&mut j, format!("{n}/0/0"), 1.0, 1.0, 0.5, inserter(c)); }
    for (k, n) in ["wooden-chest", "iron-chest", "steel-chest"].iter().enumerate() { put(&mut j, format!("{n}/0/0"), 1.0, 1.0, 0.66, chest(k as u32)); }
    for (n, c) in [("passive-provider-chest", 0xc23a32), ("active-provider-chest", 0x8a4fb8), ("storage-chest", 0xd9b02b), ("buffer-chest", 0x3f9a4c), ("requester-chest", 0x3a7fd0)] { put(&mut j, format!("{n}/0/0"), 1.0, 1.0, 0.68, robot_chest(c)); }
    for f in 0..F { put(&mut j, format!("roboport/0/{f}"), 4.0, 4.0, 1.75, roboport(f)); }
    for f in 0..2 { for (n, c, b) in [("construction-robot", 0xd9a02e, true), ("logistic-robot", 0x4a90c8, false)] { j.push(Job { key: format!("{n}/fly/{f}"), w: 1.0, h: 1.0, top: 0.7, s: flyer(c, b, f), shadow: false, scale: 1.0 }); } }
    for (k, n) in ["small-electric-pole", "medium-electric-pole", "big-electric-pole", "substation"].iter().enumerate() { let (s, w, t) = pole(k as u32); put(&mut j, format!("{n}/0/0"), w, w, t, s); }
    for f in 0..F { put(&mut j, format!("lab/0/{f}"), 3.0, 3.0, 2.1, lab(f, true)); } put(&mut j, "lab/0/0off".into(), 3.0, 3.0, 2.1, lab(0, false));
    turned(&mut j, "storage-tank", 3.0, 3.0, 2.15, 2, 0, "", &tank());
    for f in (0..F).step_by(2) { turned(&mut j, "oil-refinery", 5.0, 5.0, 4.95, 4, f, "", &refinery(f, true)); } turned(&mut j, "oil-refinery", 5.0, 5.0, 4.95, 4, 0, "off", &refinery(0, false));
    for f in 0..F { turned(&mut j, "chemical-plant", 3.0, 3.0, 2.2, 4, f, "", &chem(f, true)); for d in 0..4 { put(&mut j, format!("pumpjack/{d}/{f}"), 3.0, 3.0, 2.2, pumpjack(f, true, d)); } turned(&mut j, "pump", 1.0, 2.0, 0.75, 4, f, "", &pump(f)); }
    turned(&mut j, "chemical-plant", 3.0, 3.0, 2.2, 4, 0, "off", &chem(0, false));
    put(&mut j, "solar-panel/0/0".into(), 3.0, 3.0, 0.35, solar()); put(&mut j, "accumulator/0/0".into(), 2.0, 2.0, 1.5, accumulator(true)); put(&mut j, "accumulator/0/0off".into(), 2.0, 2.0, 1.5, accumulator(false));
    put(&mut j, "small-lamp/0/0".into(), 1.0, 1.0, 0.62, lamp(true)); put(&mut j, "small-lamp/0/0off".into(), 1.0, 1.0, 0.62, lamp(false));
    for f in 0..16 { put(&mut j, format!("radar/0/{f}"), 3.0, 3.0, 2.2, radar(f)); put(&mut j, format!("gun-turret/{f}/0"), 2.0, 2.0, 1.3, turret(f)); }
    for f in 0..8 { put(&mut j, format!("laser-turret/{f}/0"), 2.0, 2.0, 1.5, laser_turret(f)); }
    for k in 0..5 { turned(&mut j, "flamethrower-turret", 2.0, 3.0, 1.4, 4, k, "", &flame_turret(k)); }
    for k in 0..8 { let (s, t) = tree(k); put(&mut j, format!("tree/{k}/0"), 1.0, 1.0, t, s); }
    for k in 0..4 { put(&mut j, format!("rock/{k}/0"), 2.0, 2.0, 1.1, rock(k)); }
    for (n, c) in [("iron-ore", 0x51758f), ("copper-ore", 0xb2602f), ("coal", 0x2a2826), ("stone", 0xa8977a), ("uranium-ore", 0x6fae3c)] { for l in 0..4 { for v in 0..4 { put(&mut j, format!("ore:{n}/{l}/{v}"), 1.0, 1.0, 0.3, ore(c, l, v)); } } }
    for d in 0..8 { put(&mut j, format!("person/{d}/idle"), 1.0, 1.0, 1.65, person(d, None)); for f in 0..8 { put(&mut j, format!("person/{d}/{f}"), 1.0, 1.0, 1.65, person(d, Some(f))); for (t, n) in ["small-biter", "medium-biter"].iter().enumerate() { put(&mut j, format!("{n}/{d}/{f}"), 1.0, 1.0, 0.8, biter(d, f, t)); } } }
    for f in 0..F { put(&mut j, format!("biter-spawner/0/{f}"), 5.0, 5.0, 2.2, nest(f, false)); put(&mut j, format!("spitter-spawner/0/{f}"), 5.0, 5.0, 2.2, nest(f, true)); }
    for (n, c) in ARMS { j.push(Job { key: format!("item:{n}"), w: 2.5, h: 1.0, top: 1.4, s: inserter_icon(c, if n.starts_with("long") { 1.7 } else { 1.05 }), shadow: false, scale: 1.0 }); }
    for (t, n) in ["transport-belt", "fast-transport-belt", "express-transport-belt"].iter().enumerate() { j.push(Job { key: format!("item:{n}"), w: 1.5, h: 1.0, top: 0.4, s: belt_icon(t), shadow: false, scale: 1.0 }); }
    put(&mut j, "cargo-landing-pad/0/0".into(), 8.0, 8.0, 2.9, pad()); turned(&mut j, "nozzle", 1.0, 1.0, 0.8, 4, 0, "", &nozzle());
    for f in (0..F).step_by(2) { mirrored(&mut j, "oil-refinery", 5.0, 4.95, f, "", &refinery(f, true)); } mirrored(&mut j, "oil-refinery", 5.0, 4.95, 0, "off", &refinery(0, false));
    for f in 0..F { mirrored(&mut j, "chemical-plant", 3.0, 2.2, f, "", &chem(f, true)); } mirrored(&mut j, "chemical-plant", 3.0, 2.2, 0, "off", &chem(0, false));
    for f in 0..F { for d in 0..4u8 { let q = [0, 3, 2, 1][d as usize]; put(&mut j, format!("pumpjack/{}/{f}", d + 4), 3.0, 3.0, 2.2, pumpjack(f, true, q).mirror(3.0)); } }
    put(&mut j, "rocket-silo/0/0".into(), 9.0, 9.0, 2.5, silo(false)); put(&mut j, "rocket-silo/1/0".into(), 9.0, 9.0, 6.4, silo(true));
    { let mut r = Solid::new(); rocket(&mut r, 1.5, 1.5, 3.4, 1.25, true); j.push(Job { key: "rocket".into(), w: 3.0, h: 3.0, top: 9.2, s: r, shadow: false, scale: 1.0 }); }
    for f in 0..F { put(&mut j, format!("beacon/0/{f}"), 3.0, 3.0, 2.5, beacon(f)); }
    for l in 0..4 { for v in 0..4 { put(&mut j, format!("ore:crude-oil/{l}/{v}"), 1.0, 1.0, 0.3, well(l, v)); } }
    // Large creatures: `scale` tiles across, four steps to a stride.
    let mut beast = |key: String, scale: f32, top: f32, s: Solid| j.push(Job { key, w: 1.0, h: 1.0, top, s, shadow: true, scale });
    for d in 0..8 { for f in 0..8 { beast(format!("small-spitter/{d}/{f}"), 1.0, 0.9, spitter(d, f, 0)); } for f in (0..8).step_by(2) { beast(format!("medium-spitter/{d}/{f}"), 1.3, 0.9, spitter(d, f, 1)); beast(format!("big-spitter/{d}/{f}"), 1.8, 0.9, spitter(d, f, 2)); beast(format!("behemoth-spitter/{d}/{f}"), 2.5, 0.9, spitter(d, f, 3)); beast(format!("big-biter/{d}/{f}"), 1.8, 0.95, biter(d, f, 2)); beast(format!("behemoth-biter/{d}/{f}"), 2.5, 0.95, biter(d, f, 3)); }
        for f in 0..4 { beast(format!("worm/{d}/{f}"), 2.0, 1.4, worm(d, f)); } }
    for (t, n) in ["small", "medium", "big", "behemoth"].iter().enumerate() { beast(format!("{n}-dead"), [1.0, 1.0, 1.8, 2.5][t], 0.4, dead(t)); } beast("fallen".into(), 1.0, 0.5, fallen());
    crate::weapons::all(&mut j);
    for k in 0..8 { put(&mut j, format!("decal:{k}"), 1.0, 1.0, 0.6, decal(k)); }
    crate::trains::all(&mut j);
    crate::vehicles::all(&mut j);
    for (k, w, h, top, s) in crate::circuits::all() { put(&mut j, k, w, h, top, s); }
    crate::nuclear::all(&mut j);
    for (id, kind, c) in icons { if crate::vehicles::ICONS.contains(&id.as_str()) { continue; } if let Some(s) = if id == "land-mine" { Some(crate::weapons::mine(false)) } else { crate::items::look(id, *c) }.or_else(|| item(kind, *c)) { j.push(Job { key: format!("item:{id}"), w: 1.0, h: 1.0, top: 1.0, s, shadow: false, scale: 1.0 }); } }
    j
}
