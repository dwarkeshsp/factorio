//! Combinators, power switch, speaker and display panel.
use crate::solid::*;

struct Pal { iron: Mat, dark: Mat, black: Mat, bright: Mat, copper: Mat, clay: Mat, screen: Mat }
fn pal() -> Pal { Pal { iron: mat(0x8a8d8c, 0.7), dark: mat(0x4a4a48, 0.55), black: mat(0x1d1c1b, 0.2), bright: mat(0x9a9d9b, 0.75), copper: mat(0xb8713f, 0.8), clay: mat(0x7d4a34, 0.2), screen: mat(0x14251c, 0.4).clean() } }
/// Two posts for the red and the green wire.
fn posts(s: &mut Solid, y: f32, p: &Pal) {
    s.bx([0.24, y - 0.1, 0.1], [0.52, 0.2, 0.12], 0.03, p.dark);
    for (x, c) in [(0.35, 0xc23a2c), (0.65, 0x3fa34a)] { s.cyl([x, y, 0.18], 0.075, 0.14, 0.02, p.copper).ball([x, y, 0.36], 0.07, mat(c, 0.1).clean()); }
}
/// Two tiles long. It takes in at the back, y = 2, and gives out in front, y = 0, where the arrow points.
fn combinator(c: u32) -> Solid {
    let p = pal(); let m = mat(c, 0.35); let mut s = Solid::new();
    s.bx([0.12, 0.08, 0.0], [0.76, 1.84, 0.12], 0.04, p.dark).bx([0.17, 0.42, 0.08], [0.66, 1.16, 0.34], 0.07, m);
    s.bx([0.12, 0.6, 0.1], [0.1, 0.8, 0.2], 0.02, p.iron).bx([0.78, 0.6, 0.1], [0.1, 0.8, 0.2], 0.02, p.iron);
    s.bx([0.23, 0.72, 0.38], [0.54, 0.56, 0.08], 0.03, p.black).bx([0.27, 0.76, 0.42], [0.46, 0.48, 0.05], 0.01, p.screen);
    for i in 0..3 { let w = 0.3 - i as f32 * 0.09; s.bx([0.5 - w / 2.0, 0.64 - i as f32 * 0.055, 0.38], [w, 0.05, 0.07], 0.01, mat(0xe8dfc4, 0.1)); }
    for i in 0..4 { s.bx([0.3 + i as f32 * 0.115, 1.36, 0.4], [0.06, 0.16, 0.04], 0.01, p.black); }
    posts(&mut s, 0.22, &p); posts(&mut s, 1.78, &p);
    s
}
fn constant() -> Solid {
    let p = pal(); let mut s = Solid::new();
    s.bx([0.12, 0.12, 0.0], [0.76, 0.76, 0.12], 0.04, p.dark).bx([0.18, 0.3, 0.08], [0.64, 0.54, 0.34], 0.07, mat(0xa84a3c, 0.35));
    s.bx([0.24, 0.36, 0.38], [0.52, 0.42, 0.08], 0.03, p.black).bx([0.28, 0.4, 0.42], [0.44, 0.34, 0.05], 0.01, p.screen);
    posts(&mut s, 0.2, &p);
    for x in [0.2, 0.8] { s.ball([x, 0.82, 0.3], 0.03, p.bright); }
    s
}
/// Copper clamps on two insulators, left and right, with a blade that lies across them or stands open.
fn switch(on: bool) -> Solid {
    let p = pal(); let mut s = Solid::new();
    s.bx([0.14, 0.3, 0.0], [1.72, 1.4, 0.18], 0.07, p.dark).bx([0.3, 0.46, 0.14], [1.4, 1.08, 0.14], 0.05, p.iron);
    for x in [0.55, 1.45] {
        s.cyl([x, 0.95, 0.25], 0.17, 0.52, 0.04, p.clay); for z in [0.36, 0.5, 0.64] { s.ring([x, 0.95, z], 0.17, 0.045, p.clay); }
        s.bx([x - 0.13, 0.8, 0.76], [0.26, 0.3, 0.1], 0.03, p.copper).bx([x - 0.11, 0.84, 0.84], [0.22, 0.05, 0.16], 0.01, p.copper).bx([x - 0.11, 1.01, 0.84], [0.22, 0.05, 0.16], 0.01, p.copper);
    }
    let (a, b) = ([0.5, 0.95, 0.94], if on { [1.52, 0.95, 0.94] } else { [1.1, 0.95, 1.62] });
    s.rod(a, b, 0.055, 0.05, p.bright).ball(b, 0.09, mat(0xc23a2c, 0.1));
    s.bx([0.8, 1.3, 0.24], [0.4, 0.28, 0.2], 0.03, p.black).ball([1.0, 1.5, 0.42], 0.075, if on { mat(0x50ff70, 0.0).clean().glow(1.6) } else { mat(0xff4030, 0.0).clean().glow(0.7) });
    s
}
fn speaker() -> Solid {
    let p = pal(); let mut s = Solid::new(); let c = mat(0xc98a2e, 0.35);
    s.bx([0.24, 0.24, 0.0], [0.52, 0.52, 0.14], 0.04, p.dark).cyl([0.5, 0.5, 0.1], 0.07, 0.95, 0.02, p.iron).bx([0.36, 0.42, 0.3], [0.28, 0.22, 0.26], 0.03, p.iron).bx([0.41, 0.63, 0.36], [0.18, 0.03, 0.12], 0.01, p.screen);
    // A horn that opens to the south.
    s.cone([0.5, 0.6, 0.83], 0.3, 0.1, 0.38, c).along(1).ring([0.5, 0.79, 1.02], 0.29, 0.035, p.bright).along(1).ell([0.5, 0.78, 1.02], [0.27, 0.05, 0.27], p.black).ball([0.5, 0.8, 1.02], 0.09, p.bright);
    s.bx([0.4, 0.28, 0.92], [0.2, 0.2, 0.2], 0.04, p.dark);
    s
}
fn panel() -> Solid {
    let p = pal(); let mut s = Solid::new();
    s.bx([0.16, 0.36, 0.0], [0.68, 0.48, 0.1], 0.04, p.dark);
    for x in [0.24, 0.68] { s.bx([x, 0.5, 0.06], [0.08, 0.1, 0.3], 0.02, p.iron); }
    s.bx([0.06, 0.48, 0.2], [0.88, 0.2, 0.86], 0.05, mat(0x5b6f78, 0.5)).bx([0.12, 0.66, 0.26], [0.76, 0.04, 0.74], 0.02, p.black).bx([0.16, 0.68, 0.3], [0.68, 0.04, 0.66], 0.01, p.screen);
    s
}
/// Every picture: name, width, height, room above, solid. The third number of `turned` ones is their direction.
pub fn all() -> Vec<(String, f32, f32, f32, Solid)> {
    let mut v = vec![];
    for (n, c) in [("arithmetic", 0x3f7296), ("decider", 0xb08a35), ("selector", 0x7a5596)] {
        let s = combinator(c);
        for d in 0..4u8 { let (w, h) = if d % 2 == 1 { (2.0, 1.0) } else { (1.0, 2.0) }; v.push((format!("{n}-combinator/{d}/0"), w, h, 0.55, s.quarter(1.0, 2.0, d))); }
    }
    for d in 0..4u8 { v.push((format!("constant-combinator/{d}/0"), 1.0, 1.0, 0.55, constant().quarter(1.0, 1.0, d))); }
    v.push(("power-switch/0/0".into(), 2.0, 2.0, 1.4, switch(true))); v.push(("power-switch/0/0off".into(), 2.0, 2.0, 1.8, switch(false)));
    v.push(("programmable-speaker/0/0".into(), 1.0, 1.0, 1.35, speaker())); v.push(("display-panel/0/0".into(), 1.0, 1.0, 1.1, panel()));
    v
}
