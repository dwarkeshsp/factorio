//! Locomotives, wagons, train stops and signals. Rolling stock is six tiles long and two wide, and is drawn from every side.
//! What is painted is orange here; the game gives those parts the color the player chose.
use crate::models::Job;
use crate::solid::*;
use std::f32::consts::TAU;

struct P { frame: Mat, dark: Mat, black: Mat, steel: Mat, rail: Mat, paint: Mat, cream: Mat, glass: Mat, lamp: Mat, brass: Mat }
fn pal() -> P { P { frame: mat(0x3c3b39, 0.5), dark: mat(0x54534f, 0.55), black: mat(0x1c1b1a, 0.2), steel: mat(0x8f9291, 0.75), rail: mat(0xb4b7b6, 0.85), paint: mat(0xea3c0c, 0.15), cream: mat(0xcfc6ae, 0.2), glass: mat(0x2f6d8c, 0.7).clean(), lamp: mat(0xfff0c0, 0.0).clean().glow(0.9), brass: mat(0xb39a55, 0.8) } }

/// Frame, wheels, buffers and couplers, with the middle at the origin and the front to the north. The deck is at 0.55.
fn bogies(s: &mut Solid, p: &P) {
    s.bx([-0.82, -2.95, 0.4], [1.64, 5.9, 0.16], 0.04, p.frame);
    s.bx([-0.5, -2.2, 0.24], [1.0, 4.4, 0.2], 0.05, p.black);
    for y in [-2.05f32, 2.05] {
        s.bx([-0.86, y - 0.72, 0.2], [0.14, 1.44, 0.18], 0.04, p.dark).bx([0.72, y - 0.72, 0.2], [0.14, 1.44, 0.18], 0.04, p.dark);
        for w in [-0.46f32, 0.46] {
            s.rod([-0.6, y + w, 0.24], [0.6, y + w, 0.24], 0.05, 0.05, p.steel);
            for x in [-0.66f32, 0.52] { s.tube([x, y + w, 0.24], [x + 0.14, y + w, 0.24], 0.24, p.rail); s.tube([x - 0.01, y + w, 0.24], [x + 0.15, y + w, 0.24], 0.1, p.dark); }
        }
    }
    for e in [-1.0f32, 1.0] {
        s.rod([0.0, 2.9 * e, 0.42], [0.0, 3.42 * e, 0.42], 0.08, 0.08, p.steel);
        s.bx([-0.14, 3.42 * e - 0.1, 0.34], [0.28, 0.2, 0.18], 0.04, p.dark);
        for x in [-0.56f32, 0.56] { s.tube([x, 2.92 * e, 0.46], [x, 3.12 * e, 0.46], 0.07, p.steel); s.tube([x, 3.1 * e, 0.46], [x, 3.17 * e, 0.46], 0.15, p.dark); }
    }
}
/// A diesel: a long hood with the engine in front, the cab behind it, and fuel on the rear deck.
fn locomotive() -> Solid {
    let p = pal(); let mut s = Solid::new();
    bogies(&mut s, &p);
    // Walkways with a rail along each side.
    s.bx([-0.95, -2.9, 0.54], [1.9, 5.8, 0.07], 0.02, p.dark);
    for x in [-0.91f32, 0.91] { for k in 0..5 { let y = -2.8 + k as f32 * 0.85; s.rod([x, y, 0.6], [x, y, 0.98], 0.022, 0.022, p.steel); } s.rod([x, -2.8, 0.98], [x, 0.6, 0.98], 0.025, 0.025, p.steel); }
    // The hood: painted sides, a dark top with grilles and stacks.
    s.bx([-0.7, -2.6, 0.58], [1.4, 3.3, 0.86], 0.14, p.paint);
    s.bx([-0.46, -2.35, 1.38], [0.92, 2.95, 0.12], 0.05, p.dark);
    for k in 0..7 { s.bx([-0.36, -2.2 + k as f32 * 0.17, 1.47], [0.72, 0.09, 0.05], 0.01, p.black); }
    for y in [-0.62f32, -0.12] { s.cyl([0.0, y, 1.45], 0.2, 0.09, 0.02, p.frame).cyl([0.0, y, 1.5], 0.15, 0.06, 0.0, p.black).gear([0.0, y, 1.55], 0.14, 6, 0.03, 0.3, p.steel); }
    for x in [-0.22f32, 0.22] { s.cyl([x, 0.4, 1.4], 0.1, 0.32, 0.03, p.steel).cyl([x, 0.4, 1.6], 0.065, 0.2, 0.0, p.black).cut(); }
    // A cream band and louvres along the sides.
    for e in [-1.0f32, 1.0] { s.bx([if e < 0.0 { -0.725 } else { 0.675 }, -2.45, 0.86], [0.05, 3.0, 0.12], 0.01, p.cream); for k in 0..6 { s.bx([if e < 0.0 { -0.725 } else { 0.685 }, -2.25 + k as f32 * 0.3, 1.08], [0.04, 0.2, 0.2], 0.01, p.black); } }
    // The nose: lamps, a number plate, and a snow plough.
    s.bx([-0.32, -2.68, 0.98], [0.64, 0.12, 0.28], 0.04, p.dark);
    for x in [-0.18f32, 0.18] { s.tube([x, -2.74, 1.12], [x, -2.6, 1.12], 0.1, p.lamp); }
    s.bx([-0.9, -3.02, 0.12], [1.8, 0.14, 0.42], 0.05, p.paint).bx([-0.9, -3.05, 0.3], [1.8, 0.05, 0.08], 0.01, p.cream);
    // The cab, wider and higher than the hood, with windows all round.
    s.bx([-0.92, 0.72, 0.56], [1.84, 1.42, 1.32], 0.1, p.paint);
    s.bx([-0.98, 0.64, 1.82], [1.96, 1.58, 0.13], 0.06, p.dark);
    s.bx([-0.72, 0.69, 1.3], [0.6, 0.08, 0.4], 0.03, p.glass).bx([0.12, 0.69, 1.3], [0.6, 0.08, 0.4], 0.03, p.glass);
    s.bx([-0.72, 2.08, 1.3], [1.44, 0.08, 0.36], 0.03, p.glass);
    for x in [-0.945f32, 0.875] { s.bx([x, 0.92, 1.26], [0.07, 0.98, 0.42], 0.03, p.glass); s.bx([x, 0.9, 0.86], [0.07, 1.06, 0.12], 0.01, p.cream); }
    s.bx([-0.3, 1.1, 1.94], [0.6, 0.6, 0.12], 0.04, p.steel);
    for x in [-0.6f32, 0.6] { s.rod([x, 0.86, 1.98], [x, 1.2, 1.98], 0.05, 0.075, p.brass); }
    // The rear deck: a tank across it and two boxes.
    s.tube([-0.78, 2.5, 0.88], [0.78, 2.5, 0.88], 0.28, p.steel); for x in [-0.5f32, 0.5] { s.tube([x - 0.04, 2.5, 0.88], [x + 0.04, 2.5, 0.88], 0.3, p.dark); }
    for x in [-0.6f32, 0.6] { s.tube([x, 2.82, 0.86], [x, 2.92, 0.86], 0.07, mat(0xc02818, 0.0).clean().glow(0.5)); }
    s
}
/// An open box car with ribs and a roof of two flaps.
fn cargo() -> Solid {
    let p = pal(); let mut s = Solid::new();
    bogies(&mut s, &p);
    let hull = mat(0x7d7a70, 0.45);
    s.bx([-0.94, -2.85, 0.54], [1.88, 5.7, 1.0], 0.06, hull);
    for k in 0..8 { let y = -2.72 + k as f32 * 0.755; for x in [-0.99f32, 0.89] { s.bx([x, y, 0.54], [0.1, 0.16, 1.02], 0.02, p.dark); } }
    for x in [-0.985f32, 0.925] { s.bx([x, -2.8, 0.72], [0.06, 5.6, 0.2], 0.01, p.paint); }
    // Flaps meet at a ridge and leave gutters at the edges.
    s.bx([-0.84, -2.72, 1.5], [0.8, 5.44, 0.1], 0.03, p.steel).bx([0.04, -2.72, 1.5], [0.8, 5.44, 0.1], 0.03, p.steel);
    for k in 0..6 { let y = -2.5 + k as f32 * 0.93; s.bx([-0.8, y, 1.58], [0.72, 0.1, 0.05], 0.01, p.dark).bx([0.08, y, 1.58], [0.72, 0.1, 0.05], 0.01, p.dark); }
    s.rod([0.0, -2.75, 1.58], [0.0, 2.75, 1.58], 0.05, 0.05, p.frame);
    for x in [-0.44f32, 0.44] { s.bx([x - 0.16, -0.5, 1.58], [0.32, 1.0, 0.05], 0.02, p.paint); }
    for e in [-1.0f32, 1.0] { s.bx([-0.7, 2.86 * e - 0.04, 0.6], [1.4, 0.08, 0.8], 0.02, p.dark); for z in 0..4 { s.rod([0.45, 2.94 * e, 0.68 + z as f32 * 0.2], [0.72, 2.94 * e, 0.68 + z as f32 * 0.2], 0.022, 0.022, p.rail); } }
    s
}
/// Three round tanks in a row on a flat car.
fn fluid() -> Solid {
    let p = pal(); let mut s = Solid::new();
    bogies(&mut s, &p);
    let shell = mat(0x9b9a92, 0.7);
    s.bx([-0.9, -2.85, 0.54], [1.8, 5.7, 0.1], 0.03, p.dark);
    for y in [-1.92f32, 0.0, 1.92] {
        s.cyl([0.0, y, 0.6], 0.84, 0.86, 0.1, shell).cyl([0.0, y, 1.4], 0.66, 0.14, 0.07, shell);
        s.cyl([0.0, y, 0.92], 0.865, 0.16, 0.02, p.paint);
        s.cyl([0.0, y, 1.5], 0.24, 0.12, 0.03, p.dark).ring([0.0, y, 1.64], 0.13, 0.03, mat(0xc93a28, 0.3));
        for k in 0..8 { let a = k as f32 / 8.0 * TAU + 0.2; s.ball([a.cos() * 0.5, y + a.sin() * 0.5, 1.53], 0.035, p.steel); }
    }
    for y in [-0.96f32, 0.96] { s.tube([0.0, y - 0.3, 0.86], [0.0, y + 0.3, 0.86], 0.13, p.brass); }
    for x in [-0.6f32, 0.6] { s.rod([x, -1.9, 1.56], [x, 1.9, 1.56], 0.03, 0.03, p.rail); }
    s.bx([-0.12, -1.9, 1.55], [0.24, 3.8, 0.04], 0.01, p.frame);
    for e in [-1.0f32, 1.0] { s.bx([-0.72, 2.8 * e - 0.05, 0.62], [1.44, 0.1, 0.2], 0.02, p.paint); }
    s
}
/// The bed of an artillery wagon, without its gun.
fn gun_car() -> Solid {
    let p = pal(); let mut s = Solid::new();
    bogies(&mut s, &p);
    let olive = mat(0x67684a, 0.4);
    s.bx([-0.95, -2.85, 0.52], [1.9, 5.7, 0.24], 0.05, olive);
    s.cyl([0.0, 0.0, 0.7], 0.92, 0.18, 0.04, p.frame).cyl([0.0, 0.0, 0.84], 0.74, 0.1, 0.02, p.steel);
    // Shell racks before and behind the gun, and stowed outriggers.
    for e in [-1.0f32, 1.0] {
        s.bx([-0.72, 2.0 * e - 0.62, 0.74], [1.44, 1.24, 0.34], 0.06, olive);
        for k in 0..4 { let x = -0.48 + k as f32 * 0.32; s.tube([x, 1.55 * e, 1.14], [x, 2.2 * e, 1.14], 0.12, p.brass); s.rod([x, 2.2 * e, 1.14], [x, 2.5 * e, 1.14], 0.12, 0.04, p.paint); }
        for x in [-0.86f32, 0.86] { s.rod([x, 1.3 * e, 0.86], [x, 2.6 * e, 0.86], 0.07, 0.07, p.steel); }
    }
    s
}
/// The gun of an artillery wagon, pointing north.
fn gun() -> Solid {
    let p = pal(); let mut s = Solid::new();
    let olive = mat(0x74754f, 0.4);
    s.bx([-0.62, -0.7, 0.9], [1.24, 1.5, 0.62], 0.12, olive).bx([-0.4, 0.5, 1.0], [0.8, 0.62, 0.5], 0.08, p.dark);
    s.bx([-0.3, -1.0, 1.08], [0.6, 0.6, 0.44], 0.08, p.frame);
    s.rod([0.0, -0.8, 1.32], [0.0, -2.9, 1.62], 0.17, 0.12, p.steel).rod([0.0, -1.0, 1.36], [0.0, -1.8, 1.47], 0.22, 0.2, p.dark).rod([0.0, -2.75, 1.6], [0.0, -3.1, 1.65], 0.17, 0.17, p.dark).rod([0.0, -2.95, 1.63], [0.0, -3.4, 1.7], 0.08, 0.08, p.black).cut();
    for x in [-0.24f32, 0.24] { s.rod([x, -0.7, 1.52], [x, -1.6, 1.62], 0.06, 0.06, p.brass); }
    s.bx([-0.62, -0.1, 1.06], [1.26, 0.18, 0.2], 0.02, p.paint).bx([0.26, 0.1, 1.5], [0.22, 0.3, 0.16], 0.03, p.glass);
    s
}
/// A post by the track with an arm over it and a sign on top. The track is on the left of someone facing north, which is the way trains go.
fn stop() -> Solid {
    let p = pal(); let mut s = Solid::new();
    s.bx([0.3, 0.3, 0.0], [1.4, 1.4, 0.14], 0.05, mat(0x8b8375, 0.05)).bx([0.55, 0.6, 0.1], [0.9, 0.8, 0.34], 0.08, p.dark);
    s.rod([1.0, 1.0, 0.3], [1.0, 1.0, 2.15], 0.09, 0.075, p.steel);
    s.bx([0.42, 0.86, 1.5], [1.16, 0.28, 0.62], 0.07, p.paint).bx([0.52, 1.1, 1.58], [0.96, 0.06, 0.46], 0.03, p.cream);
    s.bx([0.36, 0.8, 2.1], [1.28, 0.4, 0.1], 0.04, p.dark);
    s.rod([0.95, 1.0, 1.3], [0.1, 1.0, 1.36], 0.05, 0.05, p.steel);
    for y in [0.86f32, 1.14] { s.tube([0.12, y - 0.1, 1.3], [0.12, y + 0.1, 1.3], 0.1, p.black); }
    s.bx([1.2, 0.55, 0.14], [0.3, 0.34, 0.5], 0.04, p.brass);
    s
}
/// A low post with a head that shows its lamps forward. `chain`: a tall box for four lamps.
fn signal(chain: bool) -> Solid {
    let p = pal(); let mut s = Solid::new();
    s.cyl([0.5, 0.5, 0.0], 0.3, 0.1, 0.03, mat(0x8b8375, 0.05)).rod([0.5, 0.5, 0.05], [0.5, 0.5, 0.75], 0.07, 0.06, p.steel);
    if chain { s.bx([0.24, 0.36, 0.6], [0.52, 0.3, 0.62], 0.08, p.dark).bx([0.2, 0.32, 1.2], [0.6, 0.38, 0.06], 0.03, mat(0x4a6f94, 0.4)); }
    else { s.cyl([0.5, 0.5, 0.62], 0.26, 0.5, 0.08, p.dark).cyl([0.5, 0.5, 1.1], 0.3, 0.06, 0.02, mat(0x93885e, 0.4)); }
    s
}
/// The way a picture faces, clockwise from north, as the `k`th of `n`. The headings that tracks have are not evenly spaced, and all of them are among these.
fn way(k: usize, n: usize) -> f32 {
    let head = |h: usize| { let v = [(0, -1), (1, -2), (1, -1), (2, -1)][h % 4]; (v.0 as f32).atan2(-v.1 as f32) + (h / 4) as f32 * TAU / 4.0 };
    let (h, f) = (k * 16 / n, (k % (n / 16)) as f32 / (n / 16) as f32);
    head(h) + (head(h + 1) - head(h)) * f
}
pub fn all(j: &mut Vec<Job>) {
    let mut car = |name: &str, n: usize, made: usize, top: f32, s: &Solid| { let mut m = Solid::new(); m.join(s, [3.5, 3.5, 0.0]); for k in 0..made { j.push(Job { key: format!("{name}/{k}/0"), w: 7.0, h: 7.0, top, s: m.spin(3.5, 3.5, way(k, n)), shadow: true, scale: 0.6 }); } };
    // Wagons look the same from both ends, so half of the way round is enough for them.
    car("locomotive", 64, 64, 2.1, &locomotive()); car("wagon-gun", 32, 32, 1.95, &gun());
    car("cargo-wagon", 64, 32, 1.7, &cargo()); car("fluid-wagon", 64, 32, 1.75, &fluid()); car("artillery-wagon", 64, 32, 1.35, &gun_car());
    for d in 0..4u8 { j.push(Job { key: format!("train-stop/{d}/0"), w: 2.0, h: 2.0, top: 2.3, s: stop().quarter(2.0, 2.0, d), shadow: true, scale: 1.0 }); }
    for h in 0..16 { for (n, c) in [("rail-signal", false), ("rail-chain-signal", true)] { j.push(Job { key: format!("{n}/{h}/0"), w: 1.0, h: 1.0, top: 1.35, s: signal(c).spin(0.5, 0.5, way(h, 16)), shadow: true, scale: 1.0 }); } }
    for (n, s, t) in [("locomotive", locomotive(), 2.1), ("cargo-wagon", cargo(), 1.7), ("fluid-wagon", fluid(), 1.75), ("artillery-wagon", { let mut g = gun_car(); g.join(&gun(), [0.0; 3]); g }, 1.95)] { let mut m = Solid::new(); m.join(&s, [3.0, 3.0, 0.0]); j.push(Job { key: format!("item:{n}"), w: 6.0, h: 6.0, top: t, s: m.spin(3.0, 3.0, 0.9), shadow: false, scale: 0.3 }); }
}
