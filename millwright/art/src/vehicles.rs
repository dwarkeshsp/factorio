//! Things to drive, suits to wear, and the equipment that goes into them.
//! Vehicles and suits are built facing east (x forwards, y to their right) around the origin, then spun to their heading.
use crate::models::{pal, put, Job, Jobs};
use crate::solid::*;
use std::f32::consts::{PI, TAU};

/// Icons made here rather than from `icons.tsv`.
pub const ICONS: [&str; 19] = ["car", "tank", "spidertron", "modular-armor", "power-armor", "power-armor-mk2", "solar-panel-equipment", "fission-reactor-equipment", "battery-equipment", "battery-mk2-equipment", "belt-immunity-equipment", "exoskeleton-equipment", "night-vision-equipment", "personal-roboport-equipment", "personal-roboport-mk2-equipment", "energy-shield-equipment", "energy-shield-mk2-equipment", "personal-laser-defense-equipment", "discharge-defense-equipment"];

/// Set down at (c, c), turned to heading `d` of `n` (0 is north, clockwise).
fn face(s: &Solid, c: f32, d: u32, n: u32) -> Solid { let mut o = Solid::new(); o.join(s, [c, c, 0.0]); o.spin(c, c, d as f32 / n as f32 * TAU - PI / 2.0) }
fn glow(c: u32, g: f32) -> Mat { mat(c, 0.0).clean().glow(g) }
/// A cylinder lying across the vehicle, by its middle.
fn roller(s: &mut Solid, c: V, r: f32, w: f32, round: f32, m: Mat) { s.cyl([c[0], c[1], c[2] - w / 2.0], r, w, round, m).along(1); }
/// The same rod on both sides.
fn pair(s: &mut Solid, a: V, b: V, r1: f32, r2: f32, m: Mat) { for y in [-1.0, 1.0] { s.rod([a[0], a[1] * y, a[2]], [b[0], b[1] * y, b[2]], r1, r2, m); } }

fn car() -> Solid {
    let p = pal(); let mut s = Solid::new();
    let (paint, deep, seat) = (mat(0xcf4f22, 0.35), mat(0x8f3518, 0.35), mat(0x5a4632, 0.0));
    // Frame, axles and wheels.
    s.bx([-1.02, -0.3, 0.2], [2.04, 0.6, 0.14], 0.04, p.dark);
    for x in [-0.74, 0.76] {
        s.tube([x, -0.56, 0.28], [x, 0.56, 0.28], 0.05, p.iron);
        for y in [-0.57, 0.57] {
            let r = if x < 0.0 { 0.31 } else { 0.28 };
            roller(&mut s, [x, y, r], r, 0.24, 0.06, p.rubber);
            roller(&mut s, [x, y, r], r * 0.55, 0.26, 0.02, p.iron); roller(&mut s, [x, y, r], r * 0.2, 0.3, 0.02, p.yellow);
            for i in 0..9 { let a = i as f32 * TAU / 9.0; s.tube([x + a.cos() * r, y - 0.11, r + a.sin() * r], [x + a.cos() * r, y + 0.11, r + a.sin() * r], 0.028, p.black); }
            pair(&mut s, [x - 0.2, 0.3, 0.42], [x, 0.46, 0.34], 0.03, 0.03, p.bright);
        }
    }
    // Nose, tub and side panels.
    s.bx([0.3, -0.34, 0.3], [0.84, 0.68, 0.22], 0.07, paint).bx([0.28, -0.28, 0.44], [0.58, 0.56, 0.18], 0.07, paint).bx([0.36, -0.07, 0.56], [0.56, 0.14, 0.075], 0.02, mat(0xe8dcc0, 0.2));
    s.bx([-0.62, -0.42, 0.28], [0.96, 0.84, 0.3], 0.07, paint).bx([-0.52, -0.32, 0.36], [0.78, 0.64, 0.4], 0.04, p.black).cut();
    s.bx([-0.5, -0.43, 0.34], [0.6, 0.86, 0.06], 0.01, deep);
    for y in [-0.27, 0.05] { s.bx([-0.46, y, 0.32], [0.28, 0.22, 0.14], 0.04, seat).bx([-0.54, y, 0.36], [0.1, 0.22, 0.34], 0.04, seat); }
    s.ring([0.12, 0.16, 0.6], 0.085, 0.02, p.black).rod([0.24, 0.16, 0.46], [0.12, 0.16, 0.6], 0.02, 0.02, p.dark);
    // Bumper and lights.
    s.tube([1.17, -0.42, 0.34], [1.17, 0.42, 0.34], 0.05, p.dark); pair(&mut s, [0.95, 0.24, 0.32], [1.17, 0.24, 0.34], 0.035, 0.035, p.dark);
    for y in [-0.23, 0.23] { s.ball([1.1, y, 0.47], 0.085, p.dark).ball([1.14, y, 0.48], 0.07, glow(0xffe9b0, 0.7)); }
    // The engine behind the seats, open to the air.
    s.bx([-1.06, -0.26, 0.32], [0.42, 0.52, 0.2], 0.04, p.iron).bx([-1.0, -0.12, 0.5], [0.32, 0.24, 0.12], 0.03, deep);
    for x in [-0.98, -0.86, -0.74] { for y in [-0.2, 0.2] { s.cyl([x, y, 0.5], 0.045, 0.1, 0.01, p.bright); } }
    pair(&mut s, [-0.84, 0.3, 0.42], [-1.16, 0.34, 0.56], 0.045, 0.05, p.copper);
    for y in [-0.24, 0.24] { s.bx([-1.1, y - 0.06, 0.36], [0.06, 0.12, 0.08], 0.01, glow(0xc02818, 0.5)); }
    // Roll cage, and the gun on top of it.
    let (r, c) = (0.034, p.dark);
    pair(&mut s, [0.3, 0.34, 0.52], [0.02, 0.29, 0.94], r, r, c); pair(&mut s, [0.02, 0.29, 0.94], [-0.56, 0.29, 0.96], r, r, c); pair(&mut s, [-0.56, 0.29, 0.96], [-1.0, 0.3, 0.5], r, r, c); pair(&mut s, [-0.56, 0.29, 0.96], [-0.56, 0.36, 0.5], r, r, c);
    for x in [0.02, -0.3, -0.56] { s.rod([x, -0.29, 0.95], [x, 0.29, 0.95], r, r, c); }
    s.cyl([-0.3, 0.0, 0.93], 0.12, 0.08, 0.02, p.iron).bx([-0.52, -0.075, 1.02], [0.46, 0.15, 0.15], 0.03, p.dark).bx([-0.4, 0.08, 1.0], [0.2, 0.13, 0.15], 0.02, mat(0x6b6a3c, 0.3));
    s.tube([-0.08, 0.0, 1.1], [0.52, 0.0, 1.1], 0.034, p.dark).tube([-0.06, 0.0, 1.1], [0.2, 0.0, 1.1], 0.055, p.iron).tube([0.46, 0.0, 1.1], [0.55, 0.0, 1.1], 0.05, p.bright);
    s
}

fn tank_hull() -> Solid {
    let p = pal(); let mut s = Solid::new();
    let (olive, deep, orange) = (mat(0x6c6e45, 0.4), mat(0x4d4f35, 0.4), mat(0xd9731f, 0.25));
    for y in [-0.72, 0.72] {
        // The track: a loop round two end wheels, with a shoe on every link.
        for x in [-1.12, 1.12] { roller(&mut s, [x, y, 0.27], 0.25, 0.4, 0.02, p.rubber); roller(&mut s, [x, y, 0.27], 0.15, 0.44, 0.02, p.iron); roller(&mut s, [x, y, 0.27], 0.06, 0.48, 0.02, p.yellow); }
        s.bx([-1.12, y - 0.2, 0.02], [2.24, 0.4, 0.5], 0.02, p.rubber);
        for i in 0..17 { let x = -1.12 + i as f32 * 0.14; s.bx([x - 0.045, y - 0.215, 0.5], [0.09, 0.43, 0.045], 0.01, p.dark).bx([x - 0.045, y - 0.215, 0.0], [0.09, 0.43, 0.05], 0.01, p.dark); }
        for e in [-1.0f32, 1.0] { for i in 0..5 { let a = -1.2 + i as f32 * 0.6; let (c, z) = (a.cos() * 0.262 * e, a.sin() * 0.262); s.tube([1.12 * e + c, y - 0.215, 0.27 + z], [1.12 * e + c, y + 0.215, 0.27 + z], 0.035, p.dark); } }
        let out = y.signum();
        for i in 0..5 { roller(&mut s, [-0.76 + i as f32 * 0.38, y + out * 0.2, 0.2], 0.15, 0.07, 0.02, p.iron); }
        // Mudguard and side skirt.
        s.bx([-0.98, y - 0.22, 0.56], [1.96, 0.44, 0.07], 0.025, olive).bx([-0.92, y + out * 0.225 - 0.02, 0.38], [1.84, 0.04, 0.22], 0.015, deep);
        for x in [-0.45, 0.02, 0.49] { s.bx([x - 0.01, y + out * 0.225 - 0.025, 0.36], [0.02, 0.05, 0.26], 0.0, p.black); }
        s.bx([0.62, y - 0.215, 0.6], [0.2, 0.43, 0.045], 0.01, orange);
    }
    s.bx([-1.28, -0.5, 0.16], [2.5, 1.0, 0.36], 0.08, deep).bx([-1.2, -0.52, 0.4], [2.14, 1.04, 0.28], 0.08, olive);
    s.rod([1.12, -0.38, 0.4], [1.12, 0.38, 0.4], 0.14, 0.14, olive).bx([0.62, -0.525, 0.6], [0.2, 1.05, 0.095], 0.02, orange);
    s.cyl([0.0, 0.0, 0.62], 0.58, 0.08, 0.02, p.dark);
    // Engine deck: grilles, two exhausts, a stowed drum.
    s.bx([-1.14, -0.4, 0.62], [0.44, 0.8, 0.09], 0.02, p.dark); for i in 0..5 { s.bx([-1.1 + i as f32 * 0.08, -0.34, 0.68], [0.035, 0.68, 0.05], 0.0, p.black); }
    for y in [-0.7, 0.7] { s.tube([-1.24, y, 0.66], [-0.7, y, 0.66], 0.075, p.copper).tube([-1.27, y, 0.66], [-1.2, y, 0.66], 0.055, p.black).bx([0.0, y - 0.12, 0.62], [0.42, 0.24, 0.1], 0.03, p.dark); }
    for y in [-0.42, 0.42] { s.ball([1.13, y, 0.53], 0.085, p.dark).ball([1.18, y, 0.54], 0.068, glow(0xffe9b0, 0.7)).rod([1.18, y * 0.75, 0.3], [1.28, y * 0.75, 0.24], 0.04, 0.03, p.bright); }
    s
}
/// Height of the turret ring on the hull.
const RING: f32 = 0.7;
fn tank_turret() -> Solid {
    let p = pal(); let mut s = Solid::new(); let z = RING;
    let (olive, deep, orange) = (mat(0x787a4d, 0.4), mat(0x55573a, 0.4), mat(0xd9731f, 0.25));
    s.cyl([0.0, 0.0, z], 0.5, 0.08, 0.02, p.dark).cyl([0.0, 0.0, z + 0.05], 0.56, 0.3, 0.1, olive).bx([-0.76, -0.38, z + 0.07], [0.6, 0.76, 0.26], 0.07, olive).bx([0.1, -0.34, z + 0.06], [0.52, 0.68, 0.26], 0.09, olive);
    s.bx([-0.78, -0.3, z + 0.12], [0.06, 0.6, 0.16], 0.02, deep).bx([-0.62, -0.385, z + 0.3], [0.12, 0.77, 0.045], 0.01, orange);
    // The gun: mantlet, sleeve, long barrel and a muzzle brake.
    let g = z + 0.2;
    s.rod([0.6, -0.17, g], [0.6, 0.17, g], 0.14, 0.14, deep).tube([0.6, 0.0, g], [1.05, 0.0, g], 0.105, p.dark).tube([0.9, 0.0, g], [1.8, 0.0, g], 0.07, p.iron).tube([1.3, 0.0, g], [1.38, 0.0, g], 0.09, orange).tube([1.74, 0.0, g], [1.98, 0.0, g], 0.105, p.dark).tube([1.95, 0.0, g], [1.99, 0.0, g], 0.06, p.black).tube([1.86, -0.15, g], [1.86, 0.15, g], 0.045, p.black);
    // Hatch, sight and a small second gun.
    s.cyl([-0.14, 0.2, z + 0.32], 0.19, 0.09, 0.02, deep).cyl([-0.14, 0.2, z + 0.4], 0.14, 0.04, 0.015, p.iron).rod([-0.2, 0.2, z + 0.45], [-0.08, 0.2, z + 0.45], 0.015, 0.015, p.bright);
    s.bx([0.1, -0.29, z + 0.3], [0.16, 0.16, 0.13], 0.03, p.dark).bx([0.24, -0.26, z + 0.34], [0.04, 0.1, 0.07], 0.01, p.glass);
    s.tube([0.56, 0.26, z + 0.24], [0.86, 0.26, z + 0.24], 0.032, p.dark).rod([-0.62, -0.28, z + 0.32], [-0.7, -0.3, z + 0.86], 0.014, 0.008, p.bright);
    s
}

fn spider_body() -> Solid {
    let p = pal(); let mut s = Solid::new();
    let (hull, deep, warm) = (mat(0x43484e, 0.6), mat(0x2b2e32, 0.55), mat(0xd2622a, 0.3));
    s.ell([0.0, 0.0, 0.34], [0.86, 0.86, 0.34], deep).cyl([0.0, 0.0, 0.3], 1.0, 0.2, 0.08, deep).ell([0.0, 0.0, 0.46], [0.98, 0.98, 0.46], hull);
    // Eight sockets for the legs round the rim, with warm plates between them.
    for i in 0..8 { let a = (i as f32 + 0.5) * TAU / 8.0; let (c, n) = (a.cos(), a.sin()); s.ball([c * 0.97, n * 0.97, 0.4], 0.145, p.iron).ball([c * 1.06, n * 1.06, 0.4], 0.075, p.black); }
    for i in 0..8 { let a = i as f32 * TAU / 8.0; if i != 0 { s.bx([a.cos() * 0.93 - 0.09, a.sin() * 0.93 - 0.17, 0.4], [0.18, 0.34, 0.14], 0.04, warm).yaw(a); } }
    // The cockpit, high enough on the front to show from behind as well.
    s.ell([0.5, 0.0, 0.7], [0.45, 0.4, 0.27], deep).ell([0.56, 0.0, 0.74], [0.4, 0.33, 0.25], mat(0x58b4d8, 0.7).clean().glow(0.12)).rod([0.95, 0.0, 0.8], [0.76, 0.0, 0.975], 0.02, 0.02, deep).rod([0.76, 0.0, 0.975], [0.4, 0.0, 0.99], 0.02, 0.02, deep).bx([0.3, -0.36, 0.76], [0.1, 0.72, 0.24], 0.04, warm);
    for y in [-0.17, 0.17] { s.ball([1.0, y, 0.52], 0.055, glow(0xffb050, 1.0)); }
    // Launchers: two tubes each side, tipped up and forwards.
    for y in [-0.6f32, -0.38, 0.38, 0.6] { let (a, b) = ([-0.62, y, 0.72 - y.abs() * 0.12], [-0.06, y, 1.08 - y.abs() * 0.12]); let t = |k: f32| [a[0] + (b[0] - a[0]) * k, y, a[2] + (b[2] - a[2]) * k]; s.tube(a, b, 0.105, p.iron).tube(t(0.86), t(1.03), 0.12, warm).tube(t(0.95), t(1.045), 0.08, p.black).tube(t(0.05), t(0.16), 0.12, p.dark); }
    for y in [-0.49, 0.49] { s.bx([-0.5, y - 0.2, 0.6], [0.3, 0.4, 0.2], 0.04, deep); }
    // Power plant on the back.
    s.cyl([-0.4, 0.0, 0.76], 0.23, 0.18, 0.04, p.dark).cyl([-0.4, 0.0, 0.9], 0.15, 0.07, 0.02, glow(0xff9a3a, 0.75)); for a in 0..3 { let t = a as f32 * PI / 3.0; s.rod([-0.4 - t.cos() * 0.17, -t.sin() * 0.17, 0.97], [-0.4 + t.cos() * 0.17, t.sin() * 0.17, 0.97], 0.018, 0.018, p.dark); }
    s.rod([-0.72, 0.14, 0.7], [-0.76, 0.16, 1.06], 0.016, 0.01, p.bright);
    s
}
fn spider_foot() -> Solid {
    let p = pal(); let mut s = Solid::new(); let warm = mat(0xd2622a, 0.3);
    for i in 0..3 { let a = i as f32 * TAU / 3.0 + PI / 2.0; let (c, n) = (a.cos(), a.sin()); s.rod([0.5 + c * 0.05, 0.5 + n * 0.05, 0.2], [0.5 + c * 0.2, 0.5 + n * 0.2, 0.15], 0.06, 0.05, p.dark).rod([0.5 + c * 0.2, 0.5 + n * 0.2, 0.15], [0.5 + c * 0.29, 0.5 + n * 0.29, 0.02], 0.05, 0.02, p.bright); }
    s.ball([0.5, 0.5, 0.24], 0.115, p.iron).cyl([0.5, 0.5, 0.28], 0.095, 0.1, 0.02, warm).cyl([0.5, 0.5, 0.36], 0.07, 0.05, 0.02, p.dark); s
}

/// The character in armor; same bones and stride as `person`.
fn suit(k: u32, dir: u32, f: Option<u32>) -> Solid {
    let p = pal(); let mut s = Solid::new(); let big = k == 2;
    let cloth = if big { mat(0x2c3036, 0.2) } else { mat(0x45443c, 0.1) };
    let plate = if big { mat(0x55779c, 0.55) } else { mat(0x7b807f, 0.55) };
    let trim = if big { mat(0xd8a63a, 0.5) } else { mat(0xc06a2c, 0.3) };
    let visor = if big { mat(0xffb840, 0.5).clean().glow(0.55) } else { mat(0x3f8fb0, 0.8).clean().glow(0.1) };
    let e = if big { 0.022 } else { 0.0 };
    let w = f.map_or(0.0, |f| (f as f32 / 8.0 * TAU).sin()); let b = f.map_or(0.0, |f| (f as f32 / 8.0 * TAU * 2.0).cos() * 0.025);
    for (y, g) in [(-0.12 - e * 0.5, w), (0.12 + e * 0.5, -w)] {
        let k = [0.12 * g, y, 0.33 + b]; let foot = [0.26 * g, y, 0.06 + (g * 0.12).max(0.0) * 0.5]; let hip = [0.0, y, 0.62 + b];
        let mid = |a: V, b: V, t: f32| add(mul(a, 1.0 - t), mul(b, t));
        s.rod(hip, k, 0.095, 0.085, cloth).rod(k, foot, 0.085, 0.08, cloth).rod(mid(hip, k, 0.15), mid(hip, k, 0.7), 0.112 + e, 0.1 + e, plate).rod(mid(k, foot, 0.3), mid(k, foot, 0.8), 0.098 + e, 0.095 + e, plate).ball([k[0] + 0.07, y, k[2]], 0.05 + e * 0.5, trim).rod(foot, [foot[0] + 0.12, y, foot[2]], 0.085 + e * 0.5, 0.07 + e * 0.5, p.dark);
    }
    s.rod([0.0, 0.0, 0.66 + b], [0.02, 0.0, 1.06 + b], 0.17, 0.2, cloth);
    if big {
        s.ell([0.05, 0.0, 0.98 + b], [0.22, 0.27, 0.19], plate).ell([0.05, 0.0, 0.76 + b], [0.19, 0.2, 0.11], p.dark).ball([0.25, 0.0, 0.98 + b], 0.06, glow(0x7fd8ff, 1.0)).ring([0.02, 0.0, 0.72 + b], 0.18, 0.035, trim);
        s.bx([-0.36, -0.19, 0.74 + b], [0.2, 0.38, 0.42], 0.06, mat(0x3a4f68, 0.5)); for y in [-0.11, 0.11] { s.cyl([-0.32, y, 1.08 + b], 0.055, 0.14, 0.02, p.dark).cyl([-0.32, y, 1.2 + b], 0.035, 0.03, 0.0, glow(0x7fd8ff, 0.9)); }
    } else {
        s.rod([0.08, -0.05, 0.98 + b], [0.08, 0.05, 0.98 + b], 0.18, 0.18, plate).rod([0.07, 0.0, 0.74 + b], [0.07, 0.0, 0.82 + b], 0.15, 0.15, plate).bx([0.22, -0.07, 0.92 + b], [0.05, 0.14, 0.09], 0.01, trim).ring([0.02, 0.0, 0.7 + b], 0.17, 0.03, p.dark);
        s.bx([-0.33, -0.16, 0.74 + b], [0.18, 0.32, 0.38], 0.05, mat(0x6a6d68, 0.4)).bx([-0.35, -0.1, 0.82 + b], [0.05, 0.2, 0.08], 0.01, trim).cyl([-0.25, 0.11, 1.08 + b], 0.022, 0.2, 0.0, p.bright);
    }
    for (y, g) in [(-0.25 - e, -w), (0.25 + e, w)] {
        let el = [0.02 + 0.1 * g, y * 1.12, 0.82 + b]; let h = [0.14 + 0.18 * g, y, 0.68 + b];
        s.rod([0.0, y, 1.06 + b], el, 0.08, 0.075, cloth).rod(el, h, 0.075, 0.065, cloth).rod(add(mul(el, 0.8), mul(h, 0.2)), add(mul(el, 0.2), mul(h, 0.8)), 0.09 + e * 0.6, 0.082 + e * 0.6, plate).ball(h, 0.078 + e * 0.6, p.dark);
        if big { s.ell([0.0, y * 1.08, 1.13 + b], [0.17, 0.155, 0.135], plate).ell([0.0, y * 1.12, 1.07 + b], [0.178, 0.16, 0.045], trim); } else { s.ell([0.0, y, 1.09 + b], [0.14, 0.13, 0.12], plate).ell([0.0, y * 1.04, 1.03 + b], [0.137, 0.13, 0.035], p.dark); }
    }
    s.ball([0.02, 0.0, 1.34 + b], 0.19 + e * 0.6, plate).ell([0.1, 0.0, 1.34 + b], [0.13 + e * 0.6, 0.15 + e * 0.6, if big { 0.07 } else { 0.09 }], visor);
    if big { s.ell([-0.03, 0.0, 1.45 + b], [0.17, 0.045, 0.11], trim); for y in [-0.2, 0.2] { s.ball([0.02, y, 1.33 + b], 0.05, p.dark); } } else { s.rod([-0.12, 0.0, 1.46 + b], [0.08, 0.0, 1.51 + b], 0.035, 0.035, trim); }
    face(&s, 0.5, dir, 8)
}

/// Armor as an item: the empty breastplate standing up, each make bigger and brighter than the last.
fn armor(k: u32) -> Solid {
    let p = pal(); let mut s = Solid::new();
    let c = [mat(0x7b807f, 0.55), mat(0x4f7bab, 0.55), mat(0x4a4358, 0.6)][k as usize];
    let trim = [mat(0xc06a2c, 0.3), mat(0xd8a63a, 0.5), mat(0xe0a02c, 0.6)][k as usize];
    let w = [0.25, 0.27, 0.27][k as usize];
    if k == 0 { s.bx([0.27, 0.36, 0.2], [0.46, 0.28, 0.46], 0.1, c).bx([0.31, 0.38, 0.0], [0.38, 0.24, 0.24], 0.06, p.dark); } else { s.ell([0.5, 0.5, 0.42], [w, 0.17, 0.26], c).ell([0.5, 0.5, 0.14], [w * 0.8, 0.15, 0.16], p.dark); }
    s.ring([0.5, 0.5, 0.2], w * 0.66, 0.04, trim);
    for x in [-1.0, 1.0] {
        let r = [0.13, 0.18, 0.2][k as usize];
        s.ell([0.5 + x * (w + 0.09), 0.5, 0.54], [r, r * 0.95, r * 0.85], c).ell([0.5 + x * (w + 0.1), 0.5, 0.46], [r * 1.04, r, 0.045], if k == 0 { p.dark } else { trim });
        if k == 2 { s.rod([0.5 + x * 0.3, 0.5, 0.7], [0.5 + x * 0.47, 0.44, 0.92], 0.055, 0.012, trim); }
        if k > 0 { s.rod([0.5 + x * (w + 0.1), 0.5, 0.4], [0.5 + x * (w + 0.08), 0.6, 0.12], 0.075, 0.09, c); }
    }
    if k == 0 { // Rows of module slots, no helmet.
        s.ring([0.5, 0.5, 0.65], 0.11, 0.035, p.dark).cyl([0.5, 0.5, 0.6], 0.1, 0.055, 0.0, p.black);
        for i in 0..2 { for q in 0..2 { s.bx([0.375 + i as f32 * 0.14, 0.61, 0.33 + q as f32 * 0.12], [0.11, 0.09, 0.09], 0.01, if i + q == 1 { trim } else { p.dark }); } }
    } else {
        let g = if k == 1 { 0x7fd8ff } else { 0xff5a3a };
        s.ball([0.5, 0.67, 0.42], 0.07, glow(g, 1.0)).ring([0.5, 0.655, 0.42], 0.09, 0.025, p.dark).along(1);
        s.ball([0.5, 0.52, 0.78], 0.17, c).ell([0.5, 0.6, 0.78], [0.14, 0.11, 0.065], glow(if k == 1 { 0xffb840 } else { 0xff5a3a }, 0.8)).ell([0.5, 0.5, 0.9], [0.035, 0.15, 0.09], trim);
    }
    s
}

/// A spidertron on its legs, for its icon.
fn spider_icon() -> Solid {
    let p = pal(); let mut s = Solid::new(); s.join(&spider_body(), [0.0, 0.0, 0.75]);
    for i in 0..8 { let a = (i as f32 + 0.5) * TAU / 8.0; let q = |r: f32, z: f32| [a.cos() * r, a.sin() * r, z]; s.rod(q(0.95, 1.15), q(1.45, 1.7), 0.17, 0.16, p.dark).ball(q(1.45, 1.7), 0.22, mat(0xd2622a, 0.3)).rod(q(1.45, 1.7), q(1.8, 0.3), 0.17, 0.09, p.iron); }
    s
}

/// A piece of equipment and its size in cells. Seen from above; nothing stands taller than about a third of a cell.
fn gear(id: &str) -> (Solid, f32, f32) {
    let p = pal(); let mut s = Solid::new(); let mut size = (2.0, 2.0);
    match id {
        "solar-panel" => { size = (1.0, 1.0);
            s.bx([0.08, 0.16, 0.06], [0.84, 0.76, 0.08], 0.03, p.bright); for i in 0..2 { for k in 0..2 { let (x, y) = (0.13 + i as f32 * 0.385, 0.205 + k as f32 * 0.345); s.bx([x, y, 0.1], [0.355, 0.315, 0.06], 0.01, mat([0x2a55a0, 0x3464b4][(i + k) % 2], 0.6).clean()); for q in 1..3 { s.bx([x + q as f32 * 0.118 - 0.008, y, 0.13], [0.016, 0.315, 0.035], 0.0, mat(0x9fc0e8, 0.4)); } } } }
        "fission-reactor" => { size = (4.0, 4.0);
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { s.tube([2.0 + dx * 0.95, 2.05 + dy * 0.93, 0.14], [2.0 + dx * 1.42, 2.05 + dy * 1.38, 0.14], 0.17, p.copper).cyl([2.0 + dx * 1.42, 2.05 + dy * 1.36, 0.05], 0.34, 0.2, 0.05, p.dark).cyl([2.0 + dx * 1.42, 2.05 + dy * 1.36, 0.2], 0.2, 0.08, 0.03, p.yellow); }
            for d in 0..4 { let a = d as f32 * PI / 2.0; let (x, y) = (2.0 + a.cos() * 1.52, 2.05 + a.sin() * 1.45); s.bx([x - 0.16, y - 0.4, 0.04], [0.32, 0.8, 0.22], 0.05, p.iron).yaw(a); }
            s.cyl([2.0, 2.05, 0.03], 1.42, 0.2, 0.05, p.iron).ring([2.0, 2.05, 0.22], 1.28, 0.1, mat(0x7c817e, 0.6)).cyl([2.0, 2.05, 0.1], 1.16, 0.14, 0.0, p.black);
            for i in 0..19 { let (x, y) = if i == 0 { (0.0, 0.0) } else if i < 7 { let a = i as f32 * PI / 3.0; (a.cos() * 0.44, a.sin() * 0.44) } else { let a = i as f32 * PI / 6.0; (a.cos() * 0.88, a.sin() * 0.88) }; let hot = i % 3 != 2; s.cyl([2.0 + x, 2.05 + y, 0.12], 0.18, if hot { 0.16 } else { 0.22 }, 0.05, if hot { glow(0x59f06a, 1.0) } else { p.bright }); }
            for i in 0..12 { let a = (i as f32 + 0.5) * TAU / 12.0; s.ball([2.0 + a.cos() * 1.28, 2.05 + a.sin() * 1.28, 0.32], 0.055, p.dark); } }
        "battery" => { size = (1.0, 2.0);
            let g = mat(0x4f9a4a, 0.3).clean();
            s.bx([0.1, 0.3, 0.05], [0.8, 1.56, 0.1], 0.04, p.dark).tube([0.5, 0.42, 0.2], [0.5, 1.8, 0.2], 0.3, mat(0x59656c, 0.6)).tube([0.5, 0.78, 0.2], [0.5, 1.5, 0.2], 0.315, g).tube([0.5, 0.26, 0.2], [0.5, 0.44, 0.2], 0.13, p.copper);
            s.bx([0.42, 1.12, 0.5], [0.16, 0.045, 0.03], 0.0, mat(0xf4f1e2, 0.0)).bx([0.4775, 1.0625, 0.5], [0.045, 0.16, 0.03], 0.0, mat(0xf4f1e2, 0.0)); }
        "battery-mk2" => { size = (1.0, 2.0);
            s.bx([0.08, 0.3, 0.04], [0.84, 1.6, 0.12], 0.04, p.brass);
            for x in [0.29, 0.71] { s.tube([x, 0.44, 0.2], [x, 1.78, 0.2], 0.185, mat(0x343842, 0.6)).tube([x, 0.3, 0.2], [x, 0.46, 0.2], 0.09, p.copper); for y in [0.62, 0.94, 1.26] { s.tube([x, y, 0.2], [x, y + 0.2, 0.2], 0.2, glow(0xb35cff, 0.55)); } }
            s.bx([0.12, 1.58, 0.1], [0.76, 0.12, 0.32], 0.04, p.brass); }
        "belt-immunity" => { size = (1.0, 1.0);
            // A strip of belt held still between two clamps.
            s.bx([0.3, 0.14, 0.04], [0.4, 0.78, 0.09], 0.03, mat(0x35332f, 0.1)); for y in [0.38, 0.62, 0.86] { s.rod([0.36, y, 0.13], [0.5, y - 0.14, 0.13], 0.03, 0.03, glow(0xf2b92e, 0.35)).rod([0.5, y - 0.14, 0.13], [0.64, y, 0.13], 0.03, 0.03, glow(0xf2b92e, 0.35)); }
            for x in [0.08, 0.72] { s.bx([x, 0.2, 0.03], [0.2, 0.68, 0.18], 0.05, mat(0xb83a2c, 0.35)); } for y in [0.26, 0.74] { for x in [0.12, 0.72] { s.bx([x, y, 0.16], [0.16, 0.12, 0.08], 0.02, p.bright); } } }
        "exoskeleton" => { size = (2.0, 4.0);
            let c = mat(0xc8782a, 0.35);
            s.bx([0.3, 0.32, 0.06], [1.4, 0.42, 0.2], 0.07, p.iron).bx([0.72, 0.26, 0.1], [0.56, 0.54, 0.22], 0.06, c).bx([0.86, 0.42, 0.28], [0.28, 0.16, 0.06], 0.02, glow(0x7fd8ff, 0.8));
            for q in [-1.0f32, 1.0] { let x = |k: f32| 1.0 + q * k;
                s.cyl([x(0.62), 0.62, 0.05], 0.27, 0.22, 0.04, p.dark).rod([x(0.62), 0.66, 0.18], [x(0.64), 1.86, 0.18], 0.17, 0.14, c).rod([x(0.36), 0.8, 0.16], [x(0.42), 1.8, 0.16], 0.055, 0.055, p.bright);
                s.gear([x(0.62), 1.98, 0.2], 0.25, 9, 0.2, 0.0, p.iron).cyl([x(0.62), 1.98, 0.2], 0.12, 0.14, 0.03, p.yellow);
                s.rod([x(0.62), 2.2, 0.17], [x(0.58), 3.2, 0.17], 0.13, 0.1, p.iron).rod([x(0.62), 2.3, 0.22], [x(0.6), 2.8, 0.22], 0.15, 0.13, c).rod([x(0.82), 2.15, 0.14], [x(0.76), 3.14, 0.14], 0.045, 0.045, p.bright);
                s.bx([x(0.58) - 0.26, 3.2, 0.04], [0.52, 0.6, 0.2], 0.07, p.dark).bx([x(0.58) - 0.22, 3.54, 0.16], [0.44, 0.2, 0.12], 0.04, c); } }
        "night-vision" => {
            s.rod([0.2, 0.62, 0.1], [1.8, 0.62, 0.1], 0.09, 0.09, mat(0x4a3c2c, 0.0)).bx([0.24, 0.72, 0.06], [1.52, 0.72, 0.2], 0.1, p.dark).bx([0.8, 0.5, 0.1], [0.4, 0.5, 0.2], 0.06, mat(0x59613f, 0.3));
            for x in [0.56, 1.44] { s.cyl([x, 1.12, 0.06], 0.41, 0.26, 0.05, mat(0x59613f, 0.3)).cyl([x, 1.12, 0.28], 0.32, 0.05, 0.01, p.black).ell([x, 1.12, 0.28], [0.27, 0.27, 0.1], glow(0x58ff5a, 0.75)).ball([x - 0.1, 1.02, 0.36], 0.04, glow(0xe8ffe0, 1.0)); }
            s.bx([0.86, 1.5, 0.06], [0.28, 0.2, 0.14], 0.04, p.iron); }
        "personal-roboport" | "personal-roboport-mk2" => { let two = id.ends_with("mk2");
            let c = if two { mat(0x8a4fb8, 0.35) } else { mat(0xd0912c, 0.35) };
            s.bx([0.14, 0.28, 0.04], [1.72, 1.6, 0.16], 0.08, p.iron);
            let holes: &[(f32, f32, f32)] = if two { &[(0.6, 0.72, 0.27), (1.4, 0.72, 0.27), (0.6, 1.46, 0.27), (1.4, 1.46, 0.27)] } else { &[(1.0, 1.1, 0.5)] };
            for (x, y, r) in holes { s.ring([*x, *y, 0.2], *r, 0.075, c).cyl([*x, *y, 0.1], *r, 0.11, 0.0, p.black).ring([*x, *y, 0.21], *r * 0.62, 0.02, glow(0x7dffa0, 0.8)).join(&{ let mut m = Solid::new(); m.bx([-r * 0.3, -r * 0.3, 0.16], [r * 0.6, r * 0.6, 0.14], 0.03, c); for a in 0..4 { let t = (a as f32 + 0.5) * PI / 2.0; m.rod([0.0, 0.0, 0.22], [t.cos() * r * 0.65, t.sin() * r * 0.65, 0.24], 0.035, 0.03, p.bright); } m }, [*x, *y, 0.0]); }
            if two { s.cyl([1.0, 1.09, 0.1], 0.13, 0.22, 0.03, p.dark).ball([1.0, 1.09, 0.33], 0.075, glow(0x7dffa0, 1.1)); }
            else { for (x, y) in [(0.34, 0.5), (1.66, 0.5), (0.34, 1.68), (1.66, 1.68)] { s.cyl([x, y, 0.1], 0.13, 0.16, 0.03, p.dark).ball([x, y, 0.26], 0.06, glow(0x7dffa0, 1.1)); } } }
        "energy-shield" | "energy-shield-mk2" => { let two = id.ends_with("mk2");
            let g = if two { 0xc070ff } else { 0x4fb4ff };
            if two { for i in 0..6 { let a = (i as f32 + 0.5) * PI / 3.0; let (x, y) = (1.0 + a.cos() * 0.66, 1.1 + a.sin() * 0.6); s.rod([1.0, 1.1, 0.12], [x, y, 0.12], 0.1, 0.1, p.brass).cyl([x, y, 0.04], 0.19, 0.18, 0.03, p.dark).ball([x, y, 0.24], 0.1, glow(g, 0.8)); } s.cyl([1.0, 1.1, 0.04], 0.58, 0.18, 0.04, p.brass).cyl([1.0, 1.1, 0.12], 0.47, 0.12, 0.0, p.black); }
            else { s.hex([1.0, 1.1, 0.03], 0.74, 0.16, p.iron).hex([1.0, 1.1, 0.1], 0.6, 0.11, p.dark); for i in 0..6 { let a = i as f32 * PI / 3.0; s.ball([1.0 + a.cos() * 0.72, 1.1 + a.sin() * 0.72, 0.19], 0.055, p.brass); } }
            let r = if two { 0.36 } else { 0.42 };
            s.ell([1.0, 1.1, 0.18], [r, r, 0.17], glow(g, 0.6)).ring([1.0, 1.1, 0.22], r + 0.03, 0.035, p.bright).ball([1.0 - r * 0.3, 1.1 - r * 0.35, 0.3], 0.06, glow(0xffffff, 0.9)); }
        "personal-laser-defense" => { let c = mat(0x8f2f2a, 0.4);
            s.cyl([0.78, 1.32, 0.03], 0.55, 0.14, 0.04, p.dark).ring([0.78, 1.32, 0.17], 0.46, 0.05, p.bright);
            s.rod([0.62, 1.48, 0.24], [1.02, 1.08, 0.24], 0.25, 0.2, c).tube([1.0, 1.1, 0.24], [1.5, 0.6, 0.24], 0.13, p.iron).tube([1.2, 0.9, 0.24], [1.27, 0.83, 0.24], 0.17, p.dark).tube([1.36, 0.74, 0.24], [1.43, 0.67, 0.24], 0.17, p.dark).ball([1.53, 0.57, 0.24], 0.14, glow(0xff2a20, 1.1)).ball([1.55, 0.53, 0.32], 0.05, glow(0xffd0c0, 1.0));
            s.rod([0.5, 1.28, 0.36], [0.82, 0.96, 0.36], 0.04, 0.04, p.copper).ball([0.62, 1.44, 0.46], 0.07, glow(0xff2a20, 0.7)); }
        _ => { // Discharge defense: a coil that throws sparks to four posts.
            s.cyl([1.0, 1.1, 0.03], 0.46, 0.1, 0.03, p.dark); for i in 0..3 { s.ring([1.0, 1.1, 0.12 + i as f32 * 0.09], 0.4 - i as f32 * 0.1, 0.06, p.copper); } s.ball([1.0, 1.1, 0.36], 0.13, p.bright);
            for (i, (dx, dy)) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].iter().enumerate() { let (x, y) = (1.0 + dx * 0.66, 1.1 + dy * 0.6); let k = if i % 2 == 0 { 0.09 } else { -0.09 };
                s.cyl([x, y, 0.03], 0.18, 0.16, 0.03, p.dark).ball([x, y, 0.24], 0.1, p.brass);
                let spark = glow(0xbfe8ff, 1.4); let q = |t: f32, o: f32| [1.0 + dx * 0.66 * t + o * dy, 1.1 + dy * 0.6 * t - o * dx, 0.38 - 0.1 * t]; let pts = [q(0.15, 0.0), q(0.45, k), q(0.6, -k), q(0.95, 0.0)]; for w in pts.windows(2) { s.rod(w[0], w[1], 0.03, 0.03, spark); } } }
    }
    (s, size.0, size.1)
}
const GEAR: [&str; 13] = ["solar-panel", "fission-reactor", "battery", "battery-mk2", "belt-immunity", "exoskeleton", "night-vision", "personal-roboport", "personal-roboport-mk2", "energy-shield", "energy-shield-mk2", "personal-laser-defense", "discharge-defense"];

pub fn all(j: &mut Jobs) {
    let (car, hull, turret, body) = (car(), tank_hull(), tank_turret(), spider_body());
    let plain = |key: String, w: f32, h: f32, top: f32, s: Solid, scale: f32| Job { key, w, h, top, s, shadow: false, scale };
    for d in 0..32 { put(j, format!("car/{d}"), 4.0, 4.0, 1.25, face(&car, 2.0, d, 32)); put(j, format!("tank-hull/{d}"), 4.0, 4.0, 0.85, face(&hull, 2.0, d, 32)); j.push(plain(format!("tank-turret/{d}"), 4.0, 4.0, 1.6, face(&turret, 2.0, d, 32), 1.0)); }
    for d in 0..16 { put(j, format!("spider-body/{d}"), 4.0, 4.0, 1.3, face(&body, 2.0, d, 16)); }
    put(j, "spider-foot".into(), 1.0, 1.0, 0.45, spider_foot());
    for k in 1..3 { for d in 0..8 { put(j, format!("suit{k}/{d}/idle"), 1.0, 1.0, 1.65, suit(k, d, None)); for f in 0..8 { put(j, format!("suit{k}/{d}/{f}"), 1.0, 1.0, 1.65, suit(k, d, Some(f))); } } }
    let mut full = hull.clone(); full.join(&turret.spin(0.0, 0.0, -0.35), [0.0; 3]);
    for (n, s, top, scale) in [("car", &car, 1.25, 0.6), ("tank", &full, 1.6, 0.5), ("spidertron", &spider_icon(), 2.2, 0.4)] { j.push(plain(format!("item:{n}"), 5.0, 5.0, top, face(s, 2.5, 11, 32), scale)); }
    for (k, n) in ["modular-armor", "power-armor", "power-armor-mk2"].iter().enumerate() { j.push(plain(format!("item:{n}"), 1.0, 1.0, 1.0, armor(k as u32), 1.0)); }
    for n in GEAR {
        let (s, w, h) = gear(n);
        j.push(plain(format!("item:{n}-equipment"), w, h, 0.6, s.clone(), 1.0 / w.max(h).min(3.0)));
        j.push(plain(format!("gear/{n}-equipment"), w, h, 0.6, s, 1.0));
    }
}
