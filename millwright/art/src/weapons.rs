//! Gates, mines, the artillery gun and robots that fight.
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
pub fn mine(buried: bool) -> Solid {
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

fn huge_rock(k: u32) -> Solid {
    let mut s = Solid::new(); let c = mat([0x7a7164, 0x6d6457][k as usize % 2], 0.0); let coal = mat(0x26262a, 0.15);
    s.bx([0.5, 0.55, -0.4], [1.9, 1.75, 1.75], 0.3, c).yaw(k as f32 * 0.8 + 0.25);
    for i in 0..9 { let a = i as f32 * 0.74 + k as f32 * 1.1; let r = 0.36 + (i * 7 % 5) as f32 * 0.06; let (x, y) = (1.5 + a.cos() * 0.86, 1.5 + a.sin() * 0.8); s.bx([x - r, y - r, -0.2], [r * 2.0, r * 1.8, 0.6 + (i * 5 % 7) as f32 * 0.14], 0.13, if i % 4 == 1 { coal } else { c }).yaw(a * 1.9).melt(0.06); }
    s.bx([1.0, 0.9, 1.0], [0.9, 0.85, 0.66], 0.2, c).yaw(k as f32 + 0.9).melt(0.08); s.ball([1.9, 1.75, 1.1], 0.22, coal).ball([1.2, 2.1, 0.75], 0.2, coal); s
}
/// The ship that came down at the start: a hull lying on its side, torn open at the back, with a crumpled wing.
fn ship() -> Solid {
    let mut s = Solid::new(); let (hull, trim, dark, burnt) = (mat(0xb9b4a6, 0.5), mat(0xc8722c, 0.35), mat(0x2a2a2e, 0.4), mat(0x4a4038, 0.1));
    s.ell([2.5, 2.2, -0.55], [2.3, 1.6, 0.75], burnt);
    s.tube([1.2, 2.25, 0.75], [3.7, 1.75, 0.95], 0.95, hull).rod([3.7, 1.75, 0.95], [4.35, 1.62, 0.85], 0.93, 0.35, hull).melt(0.1);
    s.tube([1.0, 2.29, 0.75], [1.9, 2.11, 0.8], 0.8, dark).cut();
    s.tube([2.55, 1.98, 0.86], [2.8, 1.93, 0.88], 0.98, trim).tube([3.45, 1.8, 0.93], [3.55, 1.78, 0.94], 0.97, dark);
    s.ell([3.95, 1.95, 1.3], [0.36, 0.3, 0.26], mat(0x3f6f86, 0.6));
    s.bx([1.7, 2.75, 0.05], [1.5, 0.95, 0.12], 0.05, hull).yaw(0.35).bx([1.9, 3.25, 0.1], [0.9, 0.2, 0.12], 0.04, trim).yaw(0.35);
    s.bx([1.45, 0.55, 0.3], [1.1, 0.7, 0.12], 0.05, hull).yaw(-0.5);
    for k in 0..5 { let a = k as f32 * 1.2; s.rod([1.25, 2.24 + a.cos() * 0.6, 0.78 + a.sin().abs() * 0.7], [0.75, 2.34 + a.cos() * 0.9, 0.7 + a.sin().abs() * 0.95], 0.06, 0.03, dark); }
    for (x, y, r) in [(0.5, 3.0, 0.2), (0.75, 1.5, 0.16), (3.6, 3.1, 0.18), (4.3, 2.7, 0.13)] { s.bx([x, y, -0.05], [r * 2.0, r * 1.6, r], 0.04, burnt).yaw(x * 3.0); }
    s
}
/// Smaller pieces of it.
fn debris(k: u32) -> Solid {
    let mut s = Solid::new(); let (hull, trim, dark, burnt) = (mat(0xb0ab9d, 0.5), mat(0xc8722c, 0.35), mat(0x2c2c30, 0.4), mat(0x4a4038, 0.1));
    s.ell([1.0, 1.05, -0.3], [0.85, 0.7, 0.36], burnt);
    match k {
        0 => { s.tube([0.55, 1.2, 0.35], [1.45, 0.9, 0.4], 0.42, hull).tube([0.45, 1.23, 0.35], [1.0, 1.05, 0.38], 0.33, dark).cut().tube([1.1, 1.02, 0.38], [1.22, 0.98, 0.39], 0.45, trim); }
        1 => { s.bx([0.4, 0.7, 0.05], [1.2, 0.75, 0.12], 0.04, hull).yaw(0.5).bx([0.75, 0.6, 0.15], [0.5, 0.7, 0.4], 0.08, dark).yaw(0.9).bx([0.95, 1.1, 0.12], [0.55, 0.18, 0.12], 0.03, trim).yaw(0.5); }
        _ => { s.cone([1.0, 1.0, 0.0], 0.55, 0.32, 0.6, dark).cyl([1.0, 1.0, 0.35], 0.24, 0.5, 0.02, mat(0x141416, 0.1)).cut().ring([1.0, 1.0, 0.6], 0.32, 0.05, hull).rod([0.4, 1.4, 0.05], [0.9, 1.5, 0.12], 0.05, 0.04, hull); }
    }
    s
}
pub fn all(j: &mut Vec<Job>) {
    put(j, "crash-ship/0/0".into(), 5.0, 4.0, 2.2, ship());
    for k in 0..3 { put(j, format!("crash-debris/{k}/0"), 2.0, 2.0, 1.1, debris(k)); }
    for k in 0..2 { let (s, t) = crate::models::tree(6 + k); put(j, format!("dead-tree/{k}/0"), 1.0, 1.0, t, s); }
    for k in 0..4 { put(j, format!("huge-rock/{k}/0"), 3.0, 3.0, 1.8, huge_rock(k)); }
    for f in 0..5 { let g = gate(f as f32 / 4.0); for d in 0..2 { put(j, format!("gate/{d}/{f}"), 1.0, 1.0, 0.8, g.quarter(1.0, 1.0, d)); } }
    put(j, "land-mine/0/0".into(), 1.0, 1.0, 0.3, mine(false)); put(j, "land-mine/1/0".into(), 1.0, 1.0, 0.3, mine(true));
    for k in 0..32 { put(j, format!("artillery-turret/{k}/0"), 3.0, 3.0, 2.1, artillery(k)); }
    for (k, n) in ["defender", "distractor", "destroyer"].iter().enumerate() { for f in 0..2 { j.push(Job { key: format!("{n}/fly/{f}"), w: 1.0, h: 1.0, top: 0.7, s: fighter(k as u32, f), shadow: false, scale: 1.0 }); } }
}
