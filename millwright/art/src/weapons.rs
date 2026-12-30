//! Gates, mines, the artillery gun, robots that fight, and icons for what is shot and thrown.
use crate::models::{pal, put, Job};
use crate::solid::*;
use std::f32::consts::{PI, TAU};

/// A gate whose row runs across the screen: a steel door with a striped edge that sinks into its sill as it opens.
fn gate(open: f32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let (steel, yel) = (mat(0x7f878a, 0.6), mat(0xd9a02b, 0.25));
    s.bx([0.0, 0.2, 0.0], [1.0, 0.6, 0.07], 0.01, p.dark).bx([0.0, 0.4, 0.03], [1.0, 0.2, 0.06], 0.0, p.black).cut();
    let h = 0.72 * (1.0 - open);
    if h > 0.05 {
        s.bx([0.0, 0.37, 0.0], [1.0, 0.26, h], 0.02, steel).bx([0.0, 0.34, h - 0.1], [1.0, 0.32, 0.1], 0.02, yel);
        for i in 0..4 { s.bx([0.04 + i as f32 * 0.25, 0.335, h - 0.095], [0.11, 0.33, 0.1], 0.01, p.black); }
        if h > 0.35 { for x in [0.06, 0.54] { s.bx([x, 0.6, 0.1], [0.4, 0.06, h - 0.27], 0.02, p.dark); } for x in [0.12, 0.88] { s.ball([x, 0.67, 0.16], 0.03, p.bright); } }
    }
    s
}
fn mine(buried: bool) -> Solid {
    let p = pal(); let mut s = Solid::new(); let z = if buried { -0.09 } else { 0.0 };
    let c = if buried { mat(0x6a6248, 0.05) } else { mat(0x7c7a4c, 0.35) };
    s.cyl([0.5, 0.5, z], 0.31, 0.15, 0.05, c).ring([0.5, 0.5, z + 0.13], 0.21, 0.025, p.dark).cyl([0.5, 0.5, z + 0.12], 0.1, 0.07, 0.02, p.dark);
    if !buried { for i in 0..6 { let a = i as f32 / 6.0 * TAU; s.bx([0.5 + a.cos() * 0.29 - 0.045, 0.5 + a.sin() * 0.29 - 0.045, 0.0], [0.09, 0.09, 0.12], 0.02, p.dark); } s.ball([0.5, 0.5, 0.2], 0.05, mat(0xff4030, 0.0).clean().glow(1.4)); }
    s
}
/// The long gun that artillery turrets and wagons share, about (x, y), pointing `a` clockwise from east.
pub fn big_gun(x: f32, y: f32, a: f32) -> Solid {
    let p = pal(); let mut h = Solid::new(); let (c, light) = (mat(0x8b7f5a, 0.45), mat(0xa39870, 0.45));
    h.bx([x - 0.95, y - 0.62, 1.0], [1.5, 1.24, 0.72], 0.16, c).bx([x - 0.9, y - 0.36, 1.62], [0.9, 0.72, 0.22], 0.08, light);
    for s in [-1.0, 1.0] { h.bx([x - 0.6, y + s * 0.66 - 0.09, 1.05], [0.95, 0.18, 0.5], 0.05, p.dark).tube([x + 0.1, y + s * 0.3, 1.86], [x + 0.95, y + s * 0.2, 1.72], 0.08, p.iron); }
    h.tube([x + 0.4, y, 1.42], [x + 1.1, y, 1.5], 0.24, light).tube([x + 0.9, y, 1.48], [x + 2.0, y, 1.62], 0.15, p.dark).tube([x + 1.3, y, 1.53], [x + 1.42, y, 1.55], 0.19, p.brass).tube([x + 1.88, y, 1.6], [x + 2.08, y, 1.63], 0.2, p.iron).tube([x + 2.02, y, 1.62], [x + 2.1, y, 1.632], 0.11, p.black);
    h.cyl([x - 0.62, y - 0.1, 1.8], 0.14, 0.2, 0.03, p.dark).bx([x - 1.08, y - 0.3, 1.1], [0.18, 0.6, 0.4], 0.04, p.brass);
    h.spin(x, y, a)
}
fn artillery(k: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let base = mat(0x6f6a55, 0.5);
    s.bx([0.12, 0.12, 0.0], [2.76, 2.76, 0.26], 0.08, p.dark);
    for (x, y) in [(0.36, 0.36), (2.64, 0.36), (0.36, 2.64), (2.64, 2.64)] { s.cyl([x, y, 0.0], 0.24, 0.52, 0.05, base).cyl([x, y, 0.5], 0.13, 0.08, 0.02, p.bright); }
    s.cyl([1.5, 1.5, 0.2], 1.14, 0.34, 0.06, base).cyl([1.5, 1.5, 0.5], 0.92, 0.3, 0.05, p.dark).cyl([1.5, 1.5, 0.76], 0.76, 0.28, 0.05, base);
    for i in 0..12 { let a = i as f32 / 12.0 * TAU; s.ball([1.5 + a.cos() * 1.02, 1.5 + a.sin() * 1.02, 0.55], 0.05, p.bright); }
    s.join(&big_gun(1.5, 1.5, k as f32 / 32.0 * TAU), [0.0; 3]); s
}
/// Defender, distractor and destroyer: a small rotor craft with two guns, a white one with a lens, and a purple one with sparks.
fn fighter(kind: u32, f: u32) -> Solid {
    let p = pal(); let mut s = Solid::new(); let z = 0.44; let m = mat([0x8a8f7c, 0x4a86b8, 0x8b4fb0][kind as usize], 0.4).clean();
    let n = [2, 3, 4][kind as usize];
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU + [0.0, PI / 2.0, PI / 4.0][kind as usize]; let (x, y) = (0.5 + a.cos() * 0.33, 0.52 + a.sin() * 0.29);
        s.rod([0.5, 0.52, z], [x, y, z + 0.03], 0.045, 0.035, p.dark).ring([x, y, z + 0.05], 0.14, 0.026, m).cyl([x, y, z], 0.035, 0.09, 0.01, p.bright);
        let b = f as f32 * PI / 4.0 + i as f32; s.rod([x - b.cos() * 0.11, y - b.sin() * 0.11, z + 0.06], [x + b.cos() * 0.11, y + b.sin() * 0.11, z + 0.06], 0.017, 0.017, p.bright);
    }
    s.ell([0.5, 0.52, z], [0.2, 0.22, 0.17], m).ell([0.5, 0.67, z + 0.02], [0.1, 0.08, 0.07], p.glass);
    match kind {
        0 => for x in [0.4, 0.6] { s.tube([x, 0.6, z - 0.13], [x, 0.88, z - 0.13], 0.035, p.dark); },
        1 => { s.tube([0.5, 0.6, z - 0.14], [0.5, 0.84, z - 0.14], 0.06, p.dark).ball([0.5, 0.86, z - 0.14], 0.055, mat(0xff4a34, 0.0).clean().glow(1.4)); }
        _ => { for x in [0.4, 0.6] { s.rod([x, 0.62, z - 0.12], [x + (0.5 - x) * 0.4, 0.86, z - 0.16], 0.03, 0.02, p.copper); } s.ball([0.5, 0.88, z - 0.16], 0.05, mat(0x9ab4ff, 0.0).clean().glow(1.6)); }
    }
    s.ball([0.5, 0.52, z + 0.18], 0.035, mat([0xffc040, 0x60d0ff, 0xff70e0][kind as usize], 0.0).clean().glow(1.2)); s
}

/// Icons by the kind the rules give, or by the item itself where one kind would not do.
pub fn icon(id: &str, kind: &str, c: u32) -> Option<Solid> {
    let p = pal(); let mut s = Solid::new(); let m = |k: f32| mat(c, k); let wood = mat(0x7a5230, 0.0);
    match if matches!(id, "flamethrower" | "combat-shotgun" | "cluster-grenade" | "cliff-explosives" | "land-mine" | "artillery-shell") { id } else { kind } {
        // Rockets lie aslant, the bomb upright and fat.
        "missile" if id == "atomic-bomb" => { s.ell([0.5, 0.6, 0.42], [0.27, 0.27, 0.42], m(0.25).clean()).ring([0.5, 0.6, 0.42], 0.27, 0.03, p.dark).cyl([0.5, 0.6, 0.0], 0.13, 0.14, 0.02, p.dark); for i in 0..4 { let a = i as f32 * PI / 2.0 + PI / 4.0; s.rod([0.5 + a.cos() * 0.15, 0.6 + a.sin() * 0.15, 0.12], [0.5 + a.cos() * 0.33, 0.6 + a.sin() * 0.33, 0.02], 0.045, 0.04, p.iron); } s.ball([0.5, 0.86, 0.46], 0.07, p.yellow); }
        "missile" => { let (a, b) = ([0.14, 0.82, 0.12], [0.72, 0.36, 0.42]); s.rod(a, b, 0.085, 0.085, mat(0x6d7167, 0.45)).cone([0.0; 3], 0.0, 0.0, 0.0, p.black); s.rod([0.64, 0.42, 0.38], [0.88, 0.23, 0.505], 0.1, 0.025, m(0.2).clean()); for (dx, dy) in [(0.13, 0.05), (-0.05, -0.13), (0.09, 0.14)] { s.rod([0.22, 0.76, 0.16], [0.14 + dx, 0.82 + dy, 0.12], 0.035, 0.03, m(0.2)); } s.ball([0.12, 0.84, 0.11], 0.07, p.fire); }
        "shell" => { s.rod([0.2, 0.8, 0.12], [0.6, 0.46, 0.3], 0.13, 0.13, p.brass).rod([0.58, 0.48, 0.29], [0.86, 0.24, 0.42], 0.125, 0.02, m(0.4).clean()).rod([0.16, 0.83, 0.1], [0.19, 0.805, 0.115], 0.145, 0.145, p.dark); }
        "artillery-shell" => { s.cyl([0.5, 0.6, 0.0], 0.24, 0.5, 0.03, m(0.5)).cone([0.5, 0.6, 0.5], 0.24, 0.05, 0.44, m(0.5)).ring([0.5, 0.6, 0.12], 0.24, 0.03, p.copper).ring([0.5, 0.6, 0.48], 0.24, 0.025, p.yellow).cyl([0.5, 0.6, 0.9], 0.055, 0.08, 0.02, p.bright); }
        "capsule" => { s.cyl([0.5, 0.58, 0.06], 0.23, 0.42, 0.1, p.dark).cyl([0.5, 0.58, 0.16], 0.245, 0.2, 0.02, m(0.25).clean().glow(0.25)).cyl([0.5, 0.58, 0.46], 0.12, 0.12, 0.03, p.iron).ring([0.5, 0.58, 0.58], 0.08, 0.025, p.bright); for i in 0..3 { let a = i as f32 * TAU / 3.0 + 0.5; s.ball([0.5 + a.cos() * 0.24, 0.58 + a.sin() * 0.24, 0.07], 0.05, p.bright); } }
        "launcher" => { s.tube([0.02, 0.36, 0.3], [0.98, 0.36, 0.3], 0.13, m(0.4)).tube([0.0, 0.36, 0.3], [0.1, 0.36, 0.3], 0.16, p.dark).tube([0.88, 0.36, 0.3], [1.0, 0.36, 0.3], 0.17, p.dark).rod([0.4, 0.46, 0.2], [0.36, 0.72, 0.14], 0.05, 0.05, wood).rod([0.62, 0.46, 0.2], [0.6, 0.68, 0.14], 0.05, 0.05, wood).bx([0.44, 0.16, 0.36], [0.2, 0.1, 0.18], 0.02, p.dark); }
        "flamethrower" => { s.tube([0.0, 0.4, 0.26], [0.56, 0.4, 0.26], 0.05, p.iron).tube([0.0, 0.4, 0.26], [0.1, 0.4, 0.26], 0.09, p.dark).ball([0.0, 0.4, 0.27], 0.06, p.ember).bx([0.42, 0.32, 0.16], [0.4, 0.16, 0.2], 0.03, p.dark).tube([0.4, 0.68, 0.18], [0.84, 0.68, 0.18], 0.13, m(0.4)).rod([0.3, 0.44, 0.22], [0.42, 0.66, 0.18], 0.03, 0.03, p.copper).rod([0.82, 0.42, 0.2], [0.92, 0.56, 0.14], 0.05, 0.05, wood); }
        "combat-shotgun" => { s.tube([0.0, 0.38, 0.26], [0.6, 0.38, 0.26], 0.055, p.dark).tube([0.0, 0.5, 0.22], [0.5, 0.5, 0.22], 0.05, p.black).rod([0.16, 0.5, 0.2], [0.38, 0.5, 0.2], 0.085, 0.085, p.dark).bx([0.5, 0.32, 0.12], [0.28, 0.2, 0.24], 0.03, p.iron).rod([0.78, 0.44, 0.2], [0.98, 0.56, 0.16], 0.075, 0.09, p.black).bx([0.52, 0.54, 0.1], [0.12, 0.2, 0.12], 0.02, p.dark); }
        "cluster-grenade" => { for (x, y, z) in [(0.32, 0.6, 0.18), (0.68, 0.6, 0.18), (0.5, 0.42, 0.18), (0.5, 0.62, 0.46)] { s.ell([x, y, z], [0.18, 0.18, 0.2], m(0.3)).ring([x, y, z], 0.18, 0.016, p.black); } s.cyl([0.5, 0.62, 0.62], 0.06, 0.12, 0.02, p.iron).ring([0.6, 0.63, 0.7], 0.06, 0.018, p.bright); }
        "cliff-explosives" => { s.cyl([0.5, 0.58, 0.0], 0.28, 0.56, 0.04, m(0.3)).ring([0.5, 0.58, 0.14], 0.285, 0.025, p.dark).ring([0.5, 0.58, 0.44], 0.285, 0.025, p.dark).rod([0.5, 0.58, 0.56], [0.62, 0.52, 0.8], 0.025, 0.02, wood).ball([0.63, 0.52, 0.82], 0.05, p.fire); }
        "land-mine" => return Some(mine(false)),
        _ => return None,
    }
    Some(s)
}

pub fn all(j: &mut Vec<Job>) {
    for f in 0..5 { let g = gate(f as f32 / 4.0); for d in 0..2 { put(j, format!("gate/{d}/{f}"), 1.0, 1.0, 0.8, g.quarter(1.0, 1.0, d)); } }
    put(j, "land-mine/0/0".into(), 1.0, 1.0, 0.3, mine(false)); put(j, "land-mine/1/0".into(), 1.0, 1.0, 0.3, mine(true));
    for k in 0..32 { put(j, format!("artillery-turret/{k}/0"), 3.0, 3.0, 2.1, artillery(k)); }
    for (k, n) in ["defender", "distractor", "destroyer"].iter().enumerate() { for f in 0..2 { j.push(Job { key: format!("{n}/fly/{f}"), w: 1.0, h: 1.0, top: 0.7, s: fighter(k as u32, f), shadow: false, scale: 1.0 }); } }
}
