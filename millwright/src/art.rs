//! Which baked picture shows what, and the few things painted while the game runs: belts and inserter arms.
use crate::gfx::*;
use crate::pack::{self, Shade};
use crate::proto::*;

pub const INK: C = rgb(0x1d2126);
/// How far up the screen a tile of height shifts things, and where shadows fall for each tile of height.
pub const RISE: f32 = 0.72;
pub const SUN: (f32, f32) = (0.90, 0.29);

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

/// Which look a belt, underground or splitter has: basic, fast or express.
pub fn tier(speed: i32) -> usize { if speed > 16 { 2 } else if speed > 8 { 1 } else { 0 } }

/// One tile of belt. `frame` runs 0..16 over half a tile of travel; `part` 1 and 2 keep only the entry or the exit half.
pub fn belt(dir: u8, bend: Option<u8>, frame: u8, tier: usize, part: u8, z: i32) -> Sprite {
    let f = [(0.0f32, -1.0f32), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)];
    let (d, r) = (f[dir as usize], f[(dir as usize + 1) % 4]);
    let mark = [[214.0, 158.0, 44.0], [196.0, 58.0, 50.0], [66.0, 156.0, 208.0]][tier];
    let ph = frame as f32 / 16.0;
    let n = if z >= 48 { 2 } else { 3 };
    let look = |u: f32, v: f32| -> Option<[f32; 3]> {
        let (t, s, right) = match bend {
            None => { let p = (u - 0.5, v - 0.5); (p.0 * d.0 + p.1 * d.1 + 0.5, p.0 * r.0 + p.1 * r.1, r) }
            Some(from) => {
                let i = f[from as usize];
                let c = (0.5 - i.0 * 0.5 + d.0 * 0.5, 0.5 - i.1 * 0.5 + d.1 * 0.5);
                let q = (u - c.0, v - c.1); let l = (q.0 * q.0 + q.1 * q.1).sqrt();
                let t = (q.0 * i.0 + q.1 * i.1).atan2(-(q.0 * d.0 + q.1 * d.1)) / std::f32::consts::FRAC_PI_2;
                let turns = (from + 1) % 4 == dir; let o = (q.0 / l, q.1 / l);
                if turns { (t, 0.5 - l, (-o.0, -o.1)) } else { (t, l - 0.5, o) }
            }
        };
        if (part == 1 && t > 0.6) || (part == 2 && t < 0.4) { return None; }
        let a = s.abs();
        if a > 0.475 { return None; }
        let out = if s > 0.0 { right } else { (-right.0, -right.1) };
        let sun = -(out.0 * 0.9 + out.1 * 0.45);
        if a > 0.385 {
            let k = if a > 0.45 { 0.62 + 0.25 * sun } else if a < 0.41 { 0.66 - 0.22 * sun } else { 1.0 };
            let bolt = if ((t * 4.0).fract() - 0.5).abs() < 0.12 && a > 0.41 && a < 0.45 { 0.7 } else { 1.0 };
            let c = [118.0 * 0.72 + mark[0] * 0.2, 114.0 * 0.72 + mark[1] * 0.2, 104.0 * 0.72 + mark[2] * 0.2];
            return Some(c.map(|v| v * k * bolt));
        }
        let rib = ((t * 12.0 - ph * 6.0 + 24.0).fract() - 0.5).abs();
        let mut k = 0.84 + 0.36 * (rib * 2.0).min(1.0);
        // The rail on the sunny side shades the belt beside it.
        if a > 0.33 { k *= if sun > 0.0 { 1.0 - 0.45 * sun } else { 0.93 }; }
        let e = ((t + a * 0.8) * 2.0 - ph + 4.0).fract();
        if a < 0.27 && e < 0.3 { let k = k * if e < 0.045 || e > 0.255 { 0.72 } else { 0.96 }; return Some([mark[0] * k, mark[1] * k, mark[2] * k]); }
        Some([64.0 * k, 61.0 * k, 57.0 * k])
    };
    let mut px = Vec::with_capacity((z * z) as usize);
    for y in 0..z { for x in 0..z {
        let mut c = [0f32; 4];
        for j in 0..n { for i in 0..n { if let Some(q) = look((x as f32 + (i as f32 + 0.5) / n as f32) / z as f32, (y as f32 + (j as f32 + 0.5) / n as f32) / z as f32) { for m in 0..3 { c[m] += q[m]; } c[3] += 1.0; } } }
        px.push(if c[3] > 0.0 { [(c[0] / c[3]).min(255.0) as u8, (c[1] / c[3]).min(255.0) as u8, (c[2] / c[3]).min(255.0) as u8, (c[3] / (n * n) as f32 * 255.0) as u8] } else { [0; 4] });
    } }
    Sprite { w: z, h: z, ox: 0, oy: 0, px }
}

/// The baked picture for an entity: `pose` is its direction or variant, `frame` 0..16 its moving parts, `on` whether it runs (or, for an underground belt, goes down).
pub fn key(id: &str, pose: u8, frame: u8, on: bool) -> String {
    let st = if on { "" } else if id.ends_with("underground-belt") { "up" } else { "off" };
    let fs = if on { [frame, frame % 8, frame % 8 / 2 * 2, 0] } else { [0; 4] };
    for s in [st, ""] { for d in [pose, pose % 4, pose % 2, 0] { for f in fs { let k = format!("{id}/{d}/{f}{s}"); if pack::has(&k) { return k; } } } }
    "wooden-chest/0/0".into()
}
pub fn entity(p: &Protos, id: Id, pose: u8, frame: u8, on: bool, z: i32) -> (Sprite, Shade) { pack::load(&key(&p.ents[id as usize].id, pose, frame, on), z).or_else(|| pack::load(&format!("gun-turret/{}/0", pose % 16), z)).expect("picture") }
pub fn inserter_color(name: &str) -> C { match name { "burner-inserter" => rgb(0x9a9284), "long-handed-inserter" => rgb(0xc9483f), "fast-inserter" => rgb(0x3f82c4), "bulk-inserter" => rgb(0x5fa64e), _ => rgb(0xdea732) } }

/// An item's picture on a square of `px` pixels.
pub fn icon(p: &Protos, item: Id, px: i32) -> Sprite {
    if let Some(k) = p.paper_kind(item) { return crate::papers::picture(k, px); }
    let it = &p.items[p.base_of(item) as usize];
    if let Some(s) = pack::fit(&format!("item:{}", it.id), px) { return s; }
    let k = match it.place { Some(e) => { let q = &p.ents[e as usize]; key(&q.id, if q.kind == Kind::Pipe { 10 } else { 0 }, 0, true) } None => "item:iron-plate".into() };
    pack::fit(&k, px).expect("icon")
}
