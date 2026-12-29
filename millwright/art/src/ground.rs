//! Seamless ground textures, eight tiles square at 64 pixels a tile, painted as height and colour and lit from the upper left.
use crate::solid::Img;

const N: i32 = 512;
fn h(x: i32, y: i32, s: u32) -> f32 { let mut h = (x as u32).wrapping_mul(0x9E3779B1) ^ (y as u32).wrapping_mul(0x85EBCA77) ^ s.wrapping_mul(0xC2B2AE3D); h ^= h >> 15; h = h.wrapping_mul(0x2C1B3C6D); h ^= h >> 12; h = h.wrapping_mul(0x297A2D39); h ^= h >> 15; (h & 0xffff) as f32 / 65535.0 }
/// Value noise that repeats every texture, `cells` across.
fn no(x: f32, y: f32, cells: i32, s: u32) -> f32 {
    let k = cells as f32 / N as f32; let (u, v) = (x * k, y * k);
    let (i, j) = (u.floor() as i32, v.floor() as i32); let q = |a: f32| { let t = a - a.floor(); t * t * (3.0 - 2.0 * t) }; let (a, b) = (q(u), q(v));
    let g = |x: i32, y: i32| h(x.rem_euclid(cells), y.rem_euclid(cells), s);
    let (t, w) = (g(i, j) + (g(i + 1, j) - g(i, j)) * a, g(i, j + 1) + (g(i + 1, j + 1) - g(i, j + 1)) * a); t + (w - t) * b
}
fn fbm(x: f32, y: f32, c: i32, s: u32) -> f32 { let mut a = 0.0; let mut k = 0.5; for o in 0..5 { a += k * no(x, y, c << o, s + o as u32); k *= 0.5; } a / 0.97 }
struct Tex { c: Vec<[f32; 3]>, z: Vec<f32> }
fn col(v: u32) -> [f32; 3] { [(v >> 16 & 255) as f32, (v >> 8 & 255) as f32, (v & 255) as f32] }
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] { let t = t.clamp(0.0, 1.0); [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }
impl Tex {
    fn soil(lo: u32, hi: u32, s: u32, rough: f32) -> Tex {
        let (mut c, mut z) = (vec![], vec![]);
        for y in 0..N { for x in 0..N { let (x, y) = (x as f32, y as f32); let a = fbm(x, y, 6, s); let b = fbm(x, y, 40, s + 9); c.push(mix(col(lo), col(hi), a * 0.7 + b * 0.5 - 0.1)); z.push((a * 14.0 + b * 7.0 + no(x, y, 256, s + 3) * 1.2) * rough); } }
        Tex { c, z }
    }
    fn at(x: i32, y: i32) -> usize { (y.rem_euclid(N) * N + x.rem_euclid(N)) as usize }
    /// Round stones pressed into the surface.
    fn pebbles(&mut self, n: i32, big: f32, c: u32, s: u32) -> &mut Tex {
        for i in 0..n { let (cx, cy) = (h(i, 1, s) * N as f32, h(i, 2, s) * N as f32); let r = 1.3 + big * h(i, 3, s).powi(4); let e = 0.6 + 0.4 * h(i, 4, s); let k = mix(col(c), col(0x3a3128), h(i, 5, s) * 0.6);
            for y in -(r as i32 + 1)..=(r as i32 + 1) { for x in -(r as i32 + 1)..=(r as i32 + 1) { let d = ((x as f32).powi(2) + (y as f32 / e).powi(2)) / (r * r); if d < 1.0 { let j = Tex::at(cx as i32 + x, cy as i32 + y); self.z[j] += (1.0 - d).sqrt() * r * 0.8; self.c[j] = mix(self.c[j], k, 0.85); } } } }
        self
    }
    /// Blades of grass, laid back to front.
    fn blades(&mut self, n: i32, cols: [u32; 3], len: f32, s: u32, cover: f32) -> &mut Tex {
        for i in 0..n {
            let (x, y) = (h(i, 1, s) * N as f32, i as f32 / n as f32 * N as f32);
            let clump = fbm(x, y, 10, s + 77); if clump < 1.0 - cover { continue; }
            let a = (h(i, 3, s) - 0.5) * 1.9; let l = len * (0.5 + h(i, 4, s)); let c = mix(mix(col(cols[0]), col(cols[1]), h(i, 5, s)), col(cols[2]), (no(x, y, 14, s + 5) - 0.45) * 2.2);
            let m = l as i32 + 1;
            for k in 0..m { let t = k as f32 / m as f32; let j = Tex::at((x + a.sin() * l * t + a * t * t * 2.0) as i32, (y - l * t) as i32); let v = 0.66 + 0.5 * t; self.c[j] = [c[0] * v, c[1] * v, c[2] * v]; self.z[j] += 0.7 + t * 1.1; }
        }
        self
    }
    fn img(&self, lit: f32) -> Img {
        let mut px = vec![];
        for y in 0..N { for x in 0..N { let g = (self.z[Tex::at(x + 1, y)] - self.z[Tex::at(x - 1, y)]) * 0.75 + (self.z[Tex::at(x, y + 1)] - self.z[Tex::at(x, y - 1)]) * 0.5; let v = 1.0 + (g * lit).clamp(-0.42, 0.34); let c = self.c[Tex::at(x, y)]; px.push([(c[0] * v).clamp(0.0, 255.0) as u8 & 0xfe, (c[1] * v).clamp(0.0, 255.0) as u8 & 0xfe, (c[2] * v).clamp(0.0, 255.0) as u8 & 0xfe, 255]); } }
        Img { w: N, h: N, ox: 0, oy: 0, px }
    }
}
pub fn all() -> Vec<(&'static str, Img)> {
    vec![
        ("ground:grass", Tex::soil(0x3d3a20, 0x504a2a, 11, 0.6).blades(34000, [0x5b6129, 0x6a6e33, 0x4b5a28], 9.0, 12, 0.9).img(0.07)),
        ("ground:dry", Tex::soil(0x6b5535, 0x826a42, 21, 0.7).pebbles(500, 3.0, 0x8f8068, 22).blades(15000, [0x7f7238, 0x92833f, 0x6d6832], 9.0, 23, 0.62).img(0.08)),
        ("ground:dirt", Tex::soil(0x5d4730, 0x7a6042, 31, 1.0).pebbles(1700, 5.0, 0x8b7a62, 32).img(0.11)),
        ("ground:sand", Tex::soil(0x8f7850, 0xa58e62, 41, 0.75).pebbles(700, 2.6, 0xa39272, 42).img(0.10)),
        ("ground:water", Tex::soil(0x2a5a60, 0x33676b, 51, 0.9).img(0.05)),
    ]
}
