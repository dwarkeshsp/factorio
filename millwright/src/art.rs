//! Every picture in the game, drawn from simple shapes. Nothing here comes from any other game's files.
use crate::gfx::*;
use crate::proto::*;

pub const INK: C = rgb(0x1d2126);
const STEEL: C = rgb(0x8c969f);
const DARK: C = rgb(0x3a4047);
const LIGHT: C = rgb(0xc9d1d8);
const GLOW: C = rgb(0xffa62b);

/// Where along a belt tile an item sits: `t` runs 0..1 from entry to exit, `side` is the offset to the right of the middle.
pub fn belt_point(dir: u8, bend: Option<u8>, t: f32, side: f32) -> (f32, f32) {
    let d = dir as usize;
    let f = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)];
    let right = f[(d + 1) % 4];
    match bend {
        None => { let k = t - 0.5; (0.5 + f[d].0 * k + right.0 * side, 0.5 + f[d].1 * k + right.1 * side) }
        Some(from) => {
            let i = f[from as usize];
            // Turning about the corner between the entry edge and the exit edge.
            let (cx, cy) = (0.5 - i.0 * 0.5 + f[d].0 * 0.5, 0.5 - i.1 * 0.5 + f[d].1 * 0.5);
            let turns_right = (from + 1) % 4 == dir;
            let r = if turns_right { 0.5 - side } else { 0.5 + side };
            let ang = t * std::f32::consts::FRAC_PI_2;
            (cx - f[d].0 * r * ang.cos() + i.0 * r * ang.sin(), cy - f[d].1 * r * ang.cos() + i.1 * r * ang.sin())
        }
    }
}

pub fn belt(dir: u8, bend: Option<u8>, frame: u8, fast: bool) -> Art {
    let mut s = Art::new(1.0, 1.0, 0);
    let (rail, mark) = if fast { (rgb(0x7a3b39), rgb(0xe0605a)) } else { (rgb(0x6a5f3c), rgb(0xd8b64a)) };
    let strip = |s: &mut Art, a0: f32, b0: f32, c: C| {
        let mut pts = vec![];
        for i in 0..=8 { pts.push(belt_point(dir, bend, i as f32 / 8.0, a0)); }
        for i in (0..=8).rev() { pts.push(belt_point(dir, bend, i as f32 / 8.0, b0)); }
        s.poly(&pts, c);
    };
    strip(&mut s, -0.47, 0.47, rail);
    strip(&mut s, -0.39, 0.39, rgb(0x4b4f55));
    for k in 0..2 {
        let t = (k as f32 + frame as f32 / 8.0) / 2.0;
        let p = |dt: f32, sd: f32| belt_point(dir, bend, (t + dt).clamp(0.0, 1.0), sd);
        s.poly(&[p(0.18, 0.0), p(0.02, 0.24), p(-0.06, 0.24), p(0.08, 0.0), p(-0.06, -0.24), p(0.02, -0.24)], mark);
    }
    s
}

/// An entity seen from above, `frame` 0..8 for moving parts, `on` when it is running, `mask` for joined pipes.
pub fn entity(p: &Protos, id: Id, dir: u8, frame: u8, on: bool, mask: u8) -> Art {
    let q = &p.ents[id as usize];
    let (w, h) = (q.w as f32, q.h as f32);
    let mut s = Art::new(w, h, dir);
    let turn = frame as f32 / 8.0 * std::f32::consts::FRAC_PI_4;
    let name = q.id.as_str();
    let fast = name.starts_with("fast");
    match q.kind {
        Kind::Belt => return belt(dir, None, frame, fast),
        Kind::Underground => {
            // `on` marks the end that goes down.
            let mut b = Art::new(1.0, 1.0, dir);
            let c = if fast { rgb(0xb5504b) } else { rgb(0xb8993c) };
            b.rect(0.06, 0.0, 0.88, 1.0, rgb(0x4b4f55));
            if on { b.cut(0.04, 0.0, 0.92, 0.6, 0.1, c).rect(0.14, 0.42, 0.72, 0.18, INK).poly(&[(0.5, 0.08), (0.7, 0.32), (0.3, 0.32)], INK); }
            else { b.cut(0.04, 0.4, 0.92, 0.6, 0.1, c).rect(0.14, 0.4, 0.72, 0.18, INK).poly(&[(0.5, 0.66), (0.7, 0.9), (0.3, 0.9)], INK); }
            return b;
        }
        Kind::Splitter => {
            let c = if fast { rgb(0xb5504b) } else { rgb(0xb8993c) };
            s.rect(0.06, 0.0, 0.88, 1.0, rgb(0x4b4f55)).rect(1.06, 0.0, 0.88, 1.0, rgb(0x4b4f55)).cut(0.04, 0.24, 1.92, 0.52, 0.12, c).rect(0.2, 0.42, 1.6, 0.14, INK);
            for x in [0.5, 1.5] { s.poly(&[(x, 0.02), (x + 0.16, 0.2), (x - 0.16, 0.2)], c); }
        }
        Kind::Inserter => { let c = inserter_color(name); s.cut(0.16, 0.2, 0.68, 0.62, 0.12, INK).cut(0.2, 0.24, 0.6, 0.54, 0.1, mix(c, INK, 35)).disc(0.5, 0.5, 0.17, c); }
        Kind::Chest => {
            let c = match name { "wooden-chest" => rgb(0xa97a48), "iron-chest" => rgb(0x9aa3ab), _ => rgb(0x6d8296) };
            s.cut(0.1, 0.1, 0.8, 0.8, 0.08, INK).cut(0.14, 0.14, 0.72, 0.72, 0.06, c).rect(0.14, 0.42, 0.72, 0.06, mix(c, INK, 55)).rect(0.43, 0.36, 0.14, 0.2, mix(c, INK, 70));
        }
        Kind::Pole => {
            if q.w == 2 { for (x, y) in [(0.4, 0.4), (1.6, 0.4), (0.4, 1.6), (1.6, 1.6)] { s.disc(x, y, 0.2, INK); } s.poly(&[(0.4, 0.3), (1.7, 1.6), (1.6, 1.7), (0.3, 0.4)], STEEL).poly(&[(1.6, 0.3), (0.3, 1.6), (0.4, 1.7), (1.7, 0.4)], STEEL).disc(1.0, 1.0, 0.28, LIGHT); }
            else { let c = if name.starts_with("small") { rgb(0x9a6b3f) } else { STEEL }; s.disc(0.5, 0.5, 0.3, a(INK, 110)).rect(0.12, 0.42, 0.76, 0.16, c).disc(0.5, 0.5, 0.17, mix(c, INK, 40)).disc(0.18, 0.5, 0.09, LIGHT).disc(0.82, 0.5, 0.09, LIGHT); }
        }
        Kind::Pipe => {
            let c = rgb(0x8f9aa3);
            let mut b = Art::new(1.0, 1.0, 0);
            for (o, col) in [(0.0, INK), (0.05, c)] {
                let r = 0.24 - o;
                b.cut(0.5 - r - 0.03, 0.5 - r - 0.03, 2.0 * r + 0.06, 2.0 * r + 0.06, 0.08, col);
                if mask & 1 != 0 { b.rect(0.5 - r, 0.0, 2.0 * r, 0.5, col); } if mask & 2 != 0 { b.rect(0.5, 0.5 - r, 0.5, 2.0 * r, col); }
                if mask & 4 != 0 { b.rect(0.5 - r, 0.5, 2.0 * r, 0.5, col); } if mask & 8 != 0 { b.rect(0.0, 0.5 - r, 0.5, 2.0 * r, col); }
            }
            b.disc(0.5, 0.5, 0.08, LIGHT);
            return b;
        }
        Kind::PipeGround => { s.rect(0.26, 0.0, 0.48, 0.55, INK).rect(0.31, 0.0, 0.38, 0.5, rgb(0x8f9aa3)).cut(0.14, 0.42, 0.72, 0.46, 0.1, INK).cut(0.2, 0.48, 0.6, 0.34, 0.08, rgb(0x5d6871)); }
        Kind::Pump => { s.rect(0.27, 0.0, 0.46, 0.9, INK).rect(0.32, 0.0, 0.36, 0.9, rgb(0x8f9aa3)).disc(0.5, 1.4, 0.44, INK).disc(0.5, 1.4, 0.38, rgb(0x3f86b8)).gear(0.5, 1.4, 0.26, turn, LIGHT, INK); }
        Kind::Boiler => {
            s.cut(0.08, 0.12, 2.84, 1.8, 0.2, INK).cut(0.16, 0.2, 2.68, 1.64, 0.16, rgb(0x7c5a48)).rect(0.0, 1.32, 3.0, 0.36, rgb(0x8f9aa3)).rect(1.3, 0.0, 0.4, 0.5, LIGHT)
                .cut(0.9, 0.55, 1.2, 0.7, 0.14, INK).cut(1.0, 0.64, 1.0, 0.52, 0.12, if on { GLOW } else { rgb(0x4a2f25) });
        }
        Kind::Engine => {
            s.cut(0.2, 0.1, 2.6, 4.8, 0.3, INK).cut(0.28, 0.18, 2.44, 4.64, 0.26, rgb(0x5c7382)).rect(1.3, 0.0, 0.4, 0.5, LIGHT).rect(1.3, 4.5, 0.4, 0.5, LIGHT).cut(0.6, 0.6, 1.8, 1.7, 0.2, DARK)
                .gear(1.5, 1.45, 0.7, if on { turn } else { 0.0 }, LIGHT, INK).cut(0.7, 2.7, 1.6, 1.7, 0.3, rgb(0x7f97a7)).rect(0.7, 3.1, 1.6, 0.12, DARK).rect(0.7, 3.8, 1.6, 0.12, DARK);
        }
        Kind::Drill => {
            let c = if q.burner { rgb(0x8a6f58) } else { rgb(0x5f8a86) };
            let m = w / 2.0;
            s.cut(0.08, 0.08, w - 0.16, h - 0.16, 0.2, INK).cut(0.16, 0.16, w - 0.32, h - 0.32, 0.16, c).disc(m, m, w * 0.31, INK).gear(m, m, w * 0.27, if on { turn } else { 0.0 }, LIGHT, DARK);
            let ox = if q.w == 2 { 0.5 } else { m };
            s.poly(&[(ox, 0.0), (ox + 0.26, 0.34), (ox - 0.26, 0.34)], rgb(0xf2c14e));
        }
        Kind::Furnace => {
            let c = if name.starts_with("steel") { rgb(0x7f8c98) } else { rgb(0xa39480) };
            s.cut(0.1, 0.1, 1.8, 1.8, 0.4, INK).cut(0.18, 0.18, 1.64, 1.64, 0.36, c).cut(0.5, 0.95, 1.0, 0.62, 0.2, INK).cut(0.58, 1.03, 0.84, 0.46, 0.16, if on { GLOW } else { rgb(0x33291f) }).disc(1.0, 0.55, 0.24, mix(c, INK, 50));
        }
        Kind::Assembler => {
            let c = if name.ends_with('2') { rgb(0x4f7fb5) } else { rgb(0x7d8a72) };
            s.cut(0.1, 0.1, 2.8, 2.8, 0.3, INK).cut(0.18, 0.18, 2.64, 2.64, 0.26, c).cut(0.45, 0.45, 2.1, 2.1, 0.3, mix(c, INK, 45)).gear(1.5, 1.5, 0.92, if on { turn } else { 0.0 }, LIGHT, DARK);
        }
        Kind::Lab => {
            s.cut(0.1, 0.1, 2.8, 2.8, 0.5, INK).cut(0.18, 0.18, 2.64, 2.64, 0.46, rgb(0xd9dde3)).disc(1.5, 1.5, 0.98, INK).disc(1.5, 1.5, 0.9, if on { rgb(0x8f6bd6) } else { rgb(0x56506b) }).rect(1.42, 0.6, 0.16, 1.8, rgb(0xd9dde3)).rect(0.6, 1.42, 1.8, 0.16, rgb(0xd9dde3)).disc(1.5, 1.5, 0.3, LIGHT);
        }
        Kind::Tree => { let g = [rgb(0x3f7a41), rgb(0x4c8a45), rgb(0x3a6d4a), rgb(0x5a8f3e)][(mask % 4) as usize]; let mut b = Art::new(1.4, 1.4, 0); b.disc(0.75, 0.8, 0.52, a(INK, 90)).disc(0.55, 0.75, 0.38, mix(g, INK, 25)).disc(0.86, 0.72, 0.38, mix(g, INK, 12)).disc(0.7, 0.5, 0.4, g).disc(0.62, 0.42, 0.18, mix(g, LIGHT, 22)); return b; }
        Kind::Rock => { s.poly(&[(0.2, 1.1), (0.5, 0.4), (1.1, 0.2), (1.7, 0.6), (1.85, 1.3), (1.4, 1.8), (0.5, 1.75)], INK).poly(&[(0.28, 1.1), (0.55, 0.47), (1.08, 0.28), (1.63, 0.65), (1.76, 1.28), (1.36, 1.7), (0.55, 1.66)], rgb(0x9c9488)).poly(&[(0.55, 0.47), (1.08, 0.28), (1.63, 0.65), (1.1, 0.9)], rgb(0xb8b0a3)); }
    }
    s
}
pub fn inserter_color(name: &str) -> C { match name { "burner-inserter" => rgb(0xa8a29a), "long-handed-inserter" => rgb(0xd2544c), "fast-inserter" => rgb(0x4f8fd0), _ => rgb(0xe0b53a) } }

/// An item's picture on a one by one square.
pub fn icon(p: &Protos, item: Id) -> Art {
    let it = &p.items[item as usize];
    let c = [it.color[0], it.color[1], it.color[2], 255];
    let (hi, lo) = (mix(c, rgb(0xffffff), 35), mix(c, INK, 45));
    let mut s = Art::new(1.0, 1.0, 0);
    match it.icon.as_str() {
        "ore" => { s.disc(0.34, 0.62, 0.25, INK).disc(0.66, 0.64, 0.25, INK).disc(0.5, 0.36, 0.25, INK).disc(0.34, 0.62, 0.21, lo).disc(0.66, 0.64, 0.21, c).disc(0.5, 0.36, 0.21, c).disc(0.45, 0.3, 0.08, hi).disc(0.61, 0.58, 0.08, hi); }
        "plate" => { s.poly(&[(0.06, 0.66), (0.3, 0.2), (0.94, 0.26), (0.72, 0.76)], INK).poly(&[(0.12, 0.62), (0.33, 0.25), (0.87, 0.3), (0.69, 0.69)], c).poly(&[(0.12, 0.62), (0.69, 0.69), (0.71, 0.76), (0.1, 0.68)], lo).poly(&[(0.36, 0.3), (0.6, 0.32), (0.45, 0.6), (0.24, 0.57)], hi); }
        "brick" => { for (x, y) in [(0.08, 0.52), (0.5, 0.52), (0.29, 0.24)] { s.rect(x, y, 0.42, 0.26, INK).rect(x + 0.03, y + 0.03, 0.36, 0.2, c).rect(x + 0.03, y + 0.03, 0.36, 0.05, hi); } }
        "gear" => { s.gear(0.5, 0.5, 0.45, 0.1, INK, INK).gear(0.5, 0.5, 0.4, 0.1, c, INK); }
        "stick" => { for x in [0.0, 0.25] { s.poly(&[(0.12 + x, 0.82), (0.5 + x, 0.1), (0.62 + x, 0.16), (0.24 + x, 0.88)], INK).poly(&[(0.16 + x, 0.81), (0.52 + x, 0.14), (0.58 + x, 0.17), (0.22 + x, 0.84)], c); } }
        "coil" => { s.disc(0.5, 0.5, 0.44, INK).disc(0.5, 0.5, 0.4, c).disc(0.5, 0.5, 0.31, lo).disc(0.5, 0.5, 0.26, c).disc(0.5, 0.5, 0.17, INK); }
        "chip" => { s.rect(0.1, 0.2, 0.8, 0.6, INK).rect(0.14, 0.24, 0.72, 0.52, c).rect(0.34, 0.36, 0.3, 0.26, INK).rect(0.2, 0.3, 0.08, 0.4, rgb(0xe8c15a)).rect(0.72, 0.3, 0.08, 0.4, rgb(0xe8c15a)); }
        "flask" => { s.poly(&[(0.36, 0.06), (0.64, 0.06), (0.64, 0.36), (0.9, 0.86), (0.8, 0.95), (0.2, 0.95), (0.1, 0.86), (0.36, 0.36)], INK).poly(&[(0.42, 0.12), (0.58, 0.12), (0.58, 0.38), (0.82, 0.84), (0.77, 0.89), (0.23, 0.89), (0.18, 0.84), (0.42, 0.38)], LIGHT).poly(&[(0.36, 0.52), (0.64, 0.52), (0.82, 0.84), (0.77, 0.89), (0.23, 0.89), (0.18, 0.84)], c); }
        "log" => { s.poly(&[(0.08, 0.5), (0.7, 0.2), (0.9, 0.5), (0.28, 0.84)], INK).poly(&[(0.14, 0.5), (0.69, 0.25), (0.84, 0.49), (0.3, 0.77)], c).disc(0.2, 0.64, 0.17, INK).disc(0.2, 0.64, 0.13, hi).disc(0.2, 0.64, 0.05, lo); }
        _ => if let Some(e) = it.place {
            let q = &p.ents[e as usize];
            let mut s2 = entity(p, e, 0, 0, true, if q.kind == Kind::Pipe { 10 } else { 0 });
            if q.kind == Kind::Inserter { let k = inserter_color(&q.id); s2.poly(&[(0.44, 0.5), (0.56, 0.5), (0.56, 0.06), (0.44, 0.06)], k).rect(0.32, 0.02, 0.36, 0.1, LIGHT); }
            let (w, h) = (q.w as f32, q.h as f32);
            let m = w.max(h);
            let (ox, oy) = ((m - w) / 2.0, (m - h) / 2.0);
            let f = |x: f32, y: f32| (0.05 + (x + ox) / m * 0.9, 0.05 + (y + oy) / m * 0.9);
            for (sh, col) in s2.v { s.v.push((match sh { Shape::Poly(v) => Shape::Poly(v.into_iter().map(|t| f(t.0, t.1)).collect()), Shape::Disc(x, y, r) => { let t = f(x, y); Shape::Disc(t.0, t.1, r / m * 0.9) } }, col)); }
        },
    }
    s
}
