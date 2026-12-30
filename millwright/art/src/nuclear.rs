//! Nuclear power, and cliffs.
use crate::models::*;
use crate::solid::*;
use std::f32::consts::{PI, TAU};

const F: u32 = 8;
const GREEN: u32 = 0x7dff4a;

/// The end of a heat pipe at the edge of a machine: (x, y) is the middle of the edge tile's outer side.
fn socket(s: &mut Solid, x: f32, y: f32, d: u8, hot: bool) {
    let (dx, dy) = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)][d as usize];
    let p = pal();
    s.tube([x - dx * 0.5, y - dy * 0.5, 0.26], [x, y, 0.26], 0.17, core(hot)).tube([x - dx * 0.24, y - dy * 0.24, 0.26], [x - dx * 0.06, y - dy * 0.06, 0.26], 0.26, p.dark);
}
/// The metal that carries heat: copper when cold, glowing when hot enough to boil water.
fn core(hot: bool) -> Mat { if hot { mat(0xff8a3c, 0.2).clean().glow(0.75) } else { mat(0xa8643a, 0.8) } }

fn heat_pipe(mask: u32, hot: bool) -> Solid {
    let p = pal(); let mut s = Solid::new();
    let ends = [[0.5, 0.0], [1.0, 0.5], [0.5, 1.0], [0.0, 0.5]];
    let shell = mat(0x6d6a66, 0.6);
    for d in 0..4 { if mask >> d & 1 == 1 {
        let e: [f32; 2] = ends[d]; let k = |t: f32| [0.5 + (e[0] - 0.5) * t, 0.5 + (e[1] - 0.5) * t, 0.24];
        s.tube(k(0.0), k(1.0), 0.15, core(hot));
        for t in [0.38, 0.72] { s.tube(k(t), k(t + 0.14), 0.215, shell); }
    } }
    s.cyl([0.5, 0.5, 0.04], 0.25, 0.32, 0.05, shell).cyl([0.5, 0.5, 0.3], 0.15, 0.12, 0.03, core(hot));
    if mask.count_ones() < 2 { s.ring([0.5, 0.5, 0.36], 0.2, 0.035, p.dark); }
    s
}

fn reactor(hot: bool, on: bool) -> Solid {
    let p = pal(); let mut s = Solid::new(); let c = 2.5;
    let (wall, trim) = (mat(0x8b8d86, 0.25), mat(0x55584f, 0.5));
    for d in 0..4u8 { for t in [0.5, 2.5, 4.5] { let (x, y) = [(t, 0.0), (5.0, t), (t, 5.0), (0.0, t)][d as usize]; socket(&mut s, x, y, d, hot); } }
    s.bx([0.34, 0.34, 0.0], [4.32, 4.32, 0.5], 0.12, trim).bx([0.56, 0.56, 0.3], [3.88, 3.88, 0.55], 0.16, wall);
    // The vessel: a stepped drum with an open well of rods in the middle.
    s.cyl([c, c, 0.7], 1.62, 0.75, 0.08, wall).cyl([c, c, 1.35], 1.36, 0.42, 0.06, trim).cyl([c, c, 1.3], 1.0, 0.8, 0.02, p.black).cut();
    s.cyl([c, c, 1.0], 1.0, 0.34, 0.0, if on { mat(GREEN, 0.0).clean().glow(0.5) } else { p.black });
    for i in 0..7 { let a = i as f32 * TAU / 6.0; let (x, y) = if i == 6 { (c, c) } else { (c + a.cos() * 0.6, c + a.sin() * 0.6) }; s.cyl([x, y, 1.2], 0.15, 0.62, 0.03, p.iron).cyl([x, y, 1.8], 0.09, 0.12, 0.02, if on { mat(GREEN, 0.0).clean().glow(1.2) } else { p.dark }); }
    for i in 0..8 { let a = i as f32 * PI / 4.0 + PI / 8.0; let (x, y) = (a.cos(), a.sin()); s.bx([c + x * 1.62 - 0.12, c + y * 1.62 - 0.12, 0.6], [0.24, 0.24, 0.82], 0.04, mat(0xc89b2c, 0.3)); }
    s.ring([c, c, 1.76], 1.18, 0.07, p.bright);
    // Coolers on the corners.
    for (x, y) in [(1.0, 1.0), (4.0, 1.0), (1.0, 4.0), (4.0, 4.0)] { s.cyl([x, y, 0.8], 0.34, 0.5, 0.05, trim).cyl([x, y, 1.26], 0.22, 0.1, 0.02, core(hot)); for i in 0..3 { s.ring([x, y, 0.95 + i as f32 * 0.12], 0.35, 0.03, p.bright); } }
    s
}

fn exchanger(on: bool, f: u32) -> Solid {
    let p = pal(); let mut s = Solid::new();
    let c = mat(0x7b6a5a, 0.5);
    s.bx([0.42, 0.24, 0.0], [2.16, 1.5, 0.3], 0.06, p.dark);
    s.tube([0.0, 1.5, 0.42], [3.0, 1.5, 0.42], 0.2, p.iron); for x in [0.0, 2.88] { s.tube([x, 1.5, 0.42], [x + 0.12, 1.5, 0.42], 0.27, p.dark); }
    // Two drums with the hot plates between them.
    for y in [0.52, 1.28] { s.tube([0.4, y, 0.74], [2.6, y, 0.74], 0.38, c); for x in [0.46, 1.1, 1.9, 2.54] { s.tube([x - 0.05, y, 0.74], [x + 0.05, y, 0.74], 0.425, p.dark); } }
    let warm = if on { mat(0xff8a3c, 0.1).clean().glow(0.8 + 0.25 * (f as f32 / F as f32 * TAU).sin()) } else { mat(0x8a5a3a, 0.7) };
    for i in 0..6 { s.bx([0.66 + i as f32 * 0.3, 0.6, 0.9], [0.13, 0.6, 0.38], 0.02, warm); }
    s.tube([1.5, 0.0, 0.42], [1.5, 0.5, 0.42], 0.2, p.bright).tube([1.5, 0.0, 0.42], [1.5, 0.12, 0.42], 0.27, p.dark);
    s.bx([1.16, 1.42, 0.0], [0.68, 0.4, 0.5], 0.06, p.dark); socket(&mut s, 1.5, 2.0, 2, on);
    s
}

fn turbine(on: bool, f: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let t = if on { f as f32 / F as f32 } else { 0.0 };
    let (c, d) = (mat(0x8f9aa0, 0.6), mat(0x4f6b7a, 0.55));
    s.bx([0.24, 0.42, 0.0], [2.52, 4.16, 0.34], 0.08, p.dark);
    for (a, b) in [(0.0, 0.8), (4.2, 5.0)] { s.tube([1.5, a, 0.42], [1.5, b, 0.42], 0.2, p.iron); }
    for y in [0.0, 4.88] { s.tube([1.5, y, 0.42], [1.5, y + 0.12, 0.42], 0.27, p.dark); }
    // The casing swells from one end to the other, with an open window on the blades.
    let mut last = 0.55; for (i, r) in [0.62, 0.74, 0.86, 0.96].iter().enumerate() { let y = 0.62 + i as f32 * 0.5; s.tube([1.5, y, 0.82], [1.5, y + 0.5, 0.82], *r, if i % 2 == 0 { c } else { d }); s.tube([1.5, y - 0.04, 0.82], [1.5, y + 0.05, 0.82], last + 0.09, p.dark); last = *r; }
    s.bx([1.0, 0.95, 1.2], [1.0, 1.4, 0.8], 0.06, p.black).cut();
    s.tube([1.5, 0.7, 0.86], [1.5, 2.6, 0.86], 0.2, p.bright);
    for k in 0..4 { let y = 1.05 + k as f32 * 0.38; for i in 0..7 { let a = (i as f32 + t * 1.0 + k as f32 * 0.5) * TAU / 7.0; s.rod([1.5, y, 0.86], [1.5 + a.cos() * 0.62, y + 0.1, 0.86 + a.sin() * 0.62], 0.05, 0.06, p.bright); } }
    // The generator behind it.
    s.bx([0.62, 2.68, 0.3], [1.76, 1.6, 1.12], 0.2, d); for y in [2.86, 3.14, 3.42, 3.7, 3.98] { s.bx([0.58, y, 0.42], [1.84, 0.09, 1.06], 0.04, p.dark); }
    s.bx([1.2, 2.9, 1.38], [0.6, 1.0, 0.2], 0.05, mat(0xc89b2c, 0.3)); s.ball([1.5, 4.1, 1.45], 0.09, if on { mat(GREEN, 0.0).clean().glow(1.1) } else { p.black });
    s
}

fn centrifuge(on: bool, f: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let t = if on { f as f32 / F as f32 } else { 0.0 };
    let body = mat(0x5f6a58, 0.5);
    s.bx([0.18, 0.18, 0.0], [2.64, 2.64, 0.36], 0.1, p.dark).bx([0.34, 0.34, 0.26], [2.32, 2.32, 0.24], 0.08, mat(0x77756c, 0.5));
    // Three drums, spinning.
    for i in 0..3 {
        let a = i as f32 * TAU / 3.0 + PI / 6.0; let (x, y) = (1.5 + a.cos() * 0.66, 1.5 + a.sin() * 0.6);
        s.cyl([x, y, 0.4], 0.52, 1.2, 0.08, body).ring([x, y, 0.62], 0.52, 0.05, p.bright).ring([x, y, 1.4], 0.52, 0.05, p.bright);
        s.cyl([x, y, 1.5], 0.36, 0.3, 0.02, p.black).cut(); s.cyl([x, y, 1.4], 0.34, 0.12, 0.0, if on { mat(GREEN, 0.0).clean().glow(0.7) } else { mat(0x33402c, 0.2) });
        for k in 0..3 { let b = (k as f32 + t) * TAU / 3.0; s.rod([x, y, 1.56], [x + b.cos() * 0.33, y + b.sin() * 0.33, 1.56], 0.05, 0.05, p.bright); }
    }
    s.cyl([1.5, 1.5, 0.4], 0.26, 1.5, 0.05, p.iron).cyl([1.5, 1.5, 1.88], 0.15, 0.12, 0.03, mat(0xc89b2c, 0.3));
    s
}

/// Two tiles of a rock face. `mask` tells which of the four sides it goes on to, `v` which of the variants.
fn cliff(mask: u32, v: u32) -> Solid {
    let mut s = Solid::new(); let (a, b, top) = (mat(0x7d6c56, 0.0), mat(0x6b5c49, 0.0), mat(0x857a5a, 0.0));
    let ends = [[1.0, 0.0], [2.0, 1.0], [1.0, 2.0], [0.0, 1.0]];
    let n = mask * 40 + v * 700;
    // Worn columns shoulder to shoulder, grown together, with a flat of dry earth on them and rubble at the foot.
    let post = |s: &mut Solid, x: f32, y: f32, r: f32, h: f32, k: u32| {
        s.cone([x, y, -0.3], r * 1.12, r * 0.86, h + 0.3, if k % 3 == 0 { b } else { a }).melt(0.13);
        for q in 0..2 { let t = rnd(k, 20 + q) * TAU; s.bx([x + t.cos() * r * 0.5 - r * 0.5, y + t.sin() * r * 0.5 - r * 0.5, -0.3], [r, r, h * (0.62 + 0.3 * rnd(k, 22 + q)) + 0.3], 0.07, if q == 0 { a } else { b }).yaw(rnd(k, 24 + q) * 1.5).melt(0.08); }
    };
    let mut spots = vec![(1.0, 1.0)];
    for d in 0..4 { if mask >> d & 1 == 1 { let e: [f32; 2] = ends[d]; for t in [0.36, 0.7, 1.0] { spots.push((1.0 + (e[0] - 1.0) * t, 1.0 + (e[1] - 1.0) * t)); } } }
    for (i, (x, y)) in spots.iter().enumerate() {
        let k = n + i as u32; let edge = (x - 1.0).abs().max((y - 1.0).abs()) > 0.95; let g = if edge { 0.0 } else { 0.26 };
        let (x, y) = (x + (rnd(k, 1) - 0.5) * g, y + (rnd(k, 2) - 0.5) * g); let h = if edge { 0.98 } else { 0.86 + 0.3 * rnd(k, 3) };
        post(&mut s, x, y, 0.33 + 0.07 * rnd(k, 4), h, k); s.ell([x, y, h - 0.02], [0.3, 0.3, 0.09], top).melt(0.22);
    }
    for i in 0..5 { let k = n + 300 + i; let q = rnd(k, 1) * TAU; let r = 0.5 + 0.25 * rnd(k, 2); lump(&mut s, 1.0 + q.cos() * r, 1.0 + q.sin() * r, 0.07, 0.08 + 0.08 * rnd(k, 3), k, b); }
    s
}

pub fn all(j: &mut Vec<Job>) {
    for m in 0..16 { put(j, format!("heat-pipe/{m}/0"), 1.0, 1.0, 0.6, heat_pipe(m, true)); put(j, format!("heat-pipe/{m}/0off"), 1.0, 1.0, 0.6, heat_pipe(m, false)); for v in 0..2 { put(j, format!("cliff/{}/0", m + 16 * v), 2.0, 2.0, 1.7, cliff(m, v)); } }
    put(j, "nuclear-reactor/0/0".into(), 5.0, 5.0, 2.1, reactor(true, true)); put(j, "nuclear-reactor/1/0".into(), 5.0, 5.0, 2.1, reactor(false, true));
    put(j, "nuclear-reactor/0/0off".into(), 5.0, 5.0, 2.1, reactor(false, false)); put(j, "nuclear-reactor/1/0off".into(), 5.0, 5.0, 2.1, reactor(true, false));
    for f in (0..F).step_by(2) { turned(j, "heat-exchanger", 3.0, 2.0, 1.4, 4, f, "", &exchanger(true, f)); } turned(j, "heat-exchanger", 3.0, 2.0, 1.4, 4, 0, "off", &exchanger(false, 0));
    for f in 0..F { turned(j, "steam-turbine", 3.0, 5.0, 2.0, 4, f, "", &turbine(true, f)); put(j, format!("centrifuge/0/{f}"), 3.0, 3.0, 2.1, centrifuge(true, f)); }
    turned(j, "steam-turbine", 3.0, 5.0, 2.0, 4, 0, "off", &turbine(false, 0)); put(j, "centrifuge/0/0off".into(), 3.0, 3.0, 2.1, centrifuge(false, 0));
}
