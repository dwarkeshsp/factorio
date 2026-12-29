//! The ground: blended textures, shores, ore and small plants, drawn in blocks of eight tiles and kept until something in them changes.
use crate::gfx::*;
use crate::pack;
use crate::proto::*;
use crate::world::*;
use std::collections::HashMap;

pub const B: i32 = 8;
#[derive(Default)]
pub struct Ground { tex: HashMap<i32, Vec<Sprite>>, ore: HashMap<(Id, u8, u8, i32), (Sprite, pack::Shade)>, decal: HashMap<(u8, i32), (Sprite, pack::Shade)>, blocks: HashMap<(i32, i32, i32), (u64, u64, Sprite)>, frame: u64 }

fn noise(s: u64, x: f32, y: f32, cell: f32) -> f32 {
    let (u, v) = (x / cell, y / cell);
    let (i, j) = (u.floor(), v.floor());
    let q = |t: f32| t * t * (3.0 - 2.0 * t);
    let (a, b) = (q(u - i), q(v - j));
    let g = |dx: i32, dy: i32| (hash(s, i as i32 + dx, j as i32 + dy) & 1023) as f32 / 1023.0;
    let (t, w) = (g(0, 0) + (g(1, 0) - g(0, 0)) * a, g(0, 1) + (g(1, 1) - g(0, 1)) * a);
    t + (w - t) * b
}
/// How strongly each texture wants a spot: grass, dry grass, dirt, sand.
fn wants(s: u64, x: f32, y: f32) -> [f32; 4] {
    let wet = noise(s ^ 101, x, y, 46.0) * 0.6 + noise(s ^ 102, x, y, 17.0) * 0.28 + noise(s ^ 103, x, y, 5.0) * 0.12;
    let sand = noise(s ^ 104, x, y, 60.0) * 0.75 + noise(s ^ 105, x, y, 13.0) * 0.25;
    let near = |c: f32, w: f32| 1.0 - ((wet - c) / w).abs();
    [if wet > 0.6 { 1.0 } else { near(0.6, 0.12) }, near(0.48, 0.12), if wet < 0.37 { 1.0 } else { near(0.37, 0.12) } - (sand - 0.55).max(0.0) * 4.0, (sand - 0.5) * 3.2 + (0.5 - wet) * 1.5]
}
pub fn ore_level(n: u32) -> u8 { if n > 500 { 3 } else if n > 180 { 2 } else if n > 50 { 1 } else { 0 } }

fn over(d: &mut Sprite, s: &Sprite, x: i32, y: i32) {
    let (x, y) = (x + s.ox, y + s.oy);
    for yy in y.max(0)..(y + s.h).min(d.h) { for xx in x.max(0)..(x + s.w).min(d.w) {
        let c = s.px[((yy - y) * s.w + xx - x) as usize]; if c[3] == 0 { continue; }
        let q = &mut d.px[(yy * d.w + xx) as usize]; let k = c[3] as u32;
        for i in 0..3 { q[i] = ((q[i] as u32 * (255 - k) + c[i] as u32 * k + 127) / 255) as u8; }
    } }
}
fn darken(d: &mut Sprite, s: &pack::Shade, x: i32, y: i32) {
    let (x, y) = (x + s.ox, y + s.oy);
    for yy in y.max(0)..(y + s.h).min(d.h) { for xx in x.max(0)..(x + s.w).min(d.w) { let k = 255 - s.px[((yy - y) * s.w + xx - x) as usize] as u32; let q = &mut d.px[(yy * d.w + xx) as usize]; for i in 0..3 { q[i] = (q[i] as u32 * k / 255) as u8; } } }
}

impl Ground {
    pub fn begin(&mut self) {
        self.frame += 1;
        if self.blocks.values().map(|b| b.2.px.len()).sum::<usize>() > 5_000_000 { let f = self.frame; self.blocks.retain(|_, b| b.1 + 2 > f); }
    }
    /// The picture of block (bx, by) at `z` pixels a tile.
    pub fn block(&mut self, w: &World, p: &Protos, bx: i32, by: i32, z: i32) -> &Sprite {
        let mut sig = 7u64;
        for y in by * B - 1..=by * B + B { for x in bx * B - 1..=bx * B + B { if let Some(i) = World::ix(x, y) { let o = w.ore[i]; let v = if o.n > 0 { (o.item as u64) << 3 | 4 | ore_level(o.n) as u64 } else { w.water[i] as u64 }; sig = (sig ^ v).wrapping_mul(0x100000001b3); } } }
        let f = self.frame;
        if self.blocks.get(&(bx, by, z)).map_or(true, |b| b.0 != sig) { let s = self.make(w, p, bx, by, z); self.blocks.insert((bx, by, z), (sig, f, s)); }
        let b = self.blocks.get_mut(&(bx, by, z)).unwrap();
        b.1 = f;
        &b.2
    }
    fn make(&mut self, w: &World, p: &Protos, bx: i32, by: i32, z: i32) -> Sprite {
        let n = B * z;
        let tex = self.tex.entry(z).or_insert_with(|| ["grass", "dry", "dirt", "sand", "water"].iter().map(|k| pack::load(&format!("ground:{k}"), z).unwrap().0).collect());
        let mut out = Sprite { w: n, h: n, ox: 0, oy: 0, px: Vec::with_capacity((n * n) as usize) };
        let s = w.seed;
        let (x0, y0) = (bx * B, by * B);
        // Weights on a half-tile grid, joined smoothly.
        let m = (B * 2 + 1) as usize;
        let mut grid = vec![[0f32; 5]; m * m];
        for j in 0..m { for i in 0..m { let (x, y) = (x0 as f32 + i as f32 / 2.0, y0 as f32 + j as f32 / 2.0); let q = wants(s, x, y); grid[j * m + i] = [q[0], q[1], q[2], q[3], 0.9 + 0.2 * noise(s ^ 106, x, y, 11.0)]; } }
        let wet = |x: i32, y: i32| w.is_water(x, y) as i32 as f32;
        let any = (y0 - 3..y0 + B + 3).any(|y| (x0 - 3..x0 + B + 3).any(|x| w.is_water(x, y)));
        // Water cover at tile middles, sharp for the shore and spread out for depth.
        let g = (B + 2) as usize;
        let (mut cov, mut deep) = (vec![0f32; g * g], vec![0f32; g * g]);
        if any { for j in 0..g { for i in 0..g { let (x, y) = (x0 + i as i32 - 1, y0 + j as i32 - 1); cov[j * g + i] = wet(x, y); let mut a = 0.0; for dy in -2..=2 { for dx in -2..=2 { a += wet(x + dx, y + dy); } } deep[j * g + i] = a / 25.0; } } }
        let bil = |v: &[f32], u: f32, t: f32| { let (i, j) = (u.floor(), t.floor()); let (a, b) = (u - i, t - j); let k = j as usize * g + i as usize; (v[k] * (1.0 - a) + v[k + 1] * a) * (1.0 - b) + (v[k + g] * (1.0 - a) + v[k + g + 1] * a) * b };
        for y in 0..n { for x in 0..n {
            let k = (y * n + x) as usize;
            let (u, v) = ((x as f32 + 0.5) / z as f32, (y as f32 + 0.5) / z as f32);
            let (i, j) = ((u * 2.0) as usize, (v * 2.0) as usize);
            let (a, b) = (u * 2.0 - i as f32, v * 2.0 - j as f32);
            let q = j * m + i;
            let mut t = [0f32; 5];
            for c in 0..5 { t[c] = (grid[q][c] * (1.0 - a) + grid[q + 1][c] * a) * (1.0 - b) + (grid[q + m][c] * (1.0 - a) + grid[q + m + 1][c] * a) * b; }
            let mut shore = 0.0; let mut far = 0.0;
            if any { shore = bil(&cov, (u + 0.5).min(g as f32 - 1.01), (v + 0.5).min(g as f32 - 1.01)); far = bil(&deep, (u + 0.5).min(g as f32 - 1.01), (v + 0.5).min(g as f32 - 1.01)); if shore > 0.02 && shore < 0.98 { shore += (noise(s ^ 107, x0 as f32 + u, y0 as f32 + v, 0.45) - 0.5) * 0.3; } t[3] += far * 5.0; }
            let mut col = [0f32; 3];
            if shore < 0.52 {
                // The taller texture wins where two meet, so edges are ragged, not faded.
                let mut e = [0f32; 4]; let mut top = -9f32;
                for c in 0..4 { let l = tex[c].px[k]; e[c] = t[c] + (l[0] as f32 + l[1] as f32) / 255.0 * 0.9; top = top.max(e[c]); }
                let mut sum = 0.0;
                for c in 0..4 { let q = (e[c] - top + 0.22).max(0.0); if q > 0.0 { sum += q; let l = tex[c].px[k]; for i in 0..3 { col[i] += l[i] as f32 * q; } } }
                let damp = if shore > 0.26 { 1.0 - ((shore - 0.26) * 3.0).min(1.0) * 0.38 } else { 1.0 };
                for i in 0..3 { col[i] = col[i] / sum * t[4] * damp; }
            }
            if shore > 0.48 {
                let l = tex[4].px[k];
                let d = ((far - 0.45) * 2.2).clamp(0.0, 1.0);
                let edge = (1.0 - (shore - 0.5).abs() * 14.0).clamp(0.0, 1.0);
                let sh = [96.0, 118.0, 92.0];
                let wc: Vec<f32> = (0..3).map(|i| { let q = sh[i] + (l[i] as f32 * [0.86, 0.95, 1.02][i] - sh[i]) * (0.35 + 0.65 * d); q + (205.0 - q) * edge * 0.42 }).collect();
                let f = ((shore - 0.48) * 25.0).min(1.0);
                for i in 0..3 { col[i] = col[i] + (wc[i] - col[i]) * f; }
            }
            out.px.push([col[0].min(255.0) as u8, col[1].min(255.0) as u8, col[2].min(255.0) as u8, 255]);
        } }
        if z < 12 { for y in y0..y0 + B { for x in x0..x0 + B { if let Some(i) = World::ix(x, y) { let o = w.ore[i]; if o.n > 0 { let c = p.items[o.item as usize].color; for b in (y - y0) * z..(y - y0 + 1) * z { for a in (x - x0) * z..(x - x0 + 1) * z { let q = &mut out.px[(b * n + a) as usize]; for k in 0..3 { q[k] = ((q[k] as u32 + 2 * c[k] as u32) / 3) as u8; } } } } } } } return out; }
        // Ore first as one layer of shadows, then lumps back to front, then plants on bare ground.
        for pass in 0..2 { for y in y0 - 1..=y0 + B { for x in x0 - 1..=x0 + B {
            let Some(i) = World::ix(x, y) else { continue };
            let (sx, sy) = ((x - x0) * z, (y - y0) * z);
            let o = w.ore[i];
            if o.n > 0 {
                let key = (o.item, ore_level(o.n), (hash(8, x, y) % 4) as u8, z);
                let e = self.ore.entry(key).or_insert_with(|| pack::load(&format!("ore:{}/{}/{}", p.items[o.item as usize].id, key.1, key.2), z).unwrap_or_else(|| pack::load("ore:stone/2/0", z).unwrap()));
                if pass == 0 { darken(&mut out, &e.1, sx, sy); } else { over(&mut out, &e.0, sx, sy); }
            } else if !w.water[i] && !(0..4).any(|d| w.is_water(x + DX[d], y + DY[d])) {
                let r = hash(s ^ 109, x, y); let q = wants(s, x as f32, y as f32);
                let k = if q[0] > 0.6 { match r % 100 { 0..=5 => 0, 6..=8 => 2, 9 => 6, 10 => 7, _ => continue } } else if q[3] > 0.7 { match r % 100 { 0..=1 => 3, 2..=3 => 4, _ => continue } } else if q[1] > 0.4 { match r % 100 { 0..=4 => 1, 5..=6 => 3, 7 => 5, _ => continue } } else { match r % 100 { 0..=2 => 5, 3..=4 => 4, 5 => 3, _ => continue } };
                let (dx, dy) = ((r >> 8) as i32 % z - z / 2, (r >> 16) as i32 % z - z / 2);
                let e = self.decal.entry((k, z)).or_insert_with(|| pack::load(&format!("decal:{k}"), z).unwrap());
                if pass == 0 { darken(&mut out, &e.1, sx + dx / 2, sy + dy / 2); } else { over(&mut out, &e.0, sx + dx / 2, sy + dy / 2); }
            }
        } } }
        out
    }
}
