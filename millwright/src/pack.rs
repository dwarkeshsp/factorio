//! The baked pictures: one packed file made by `art/`, opened once, each picture unpacked and resized when first needed.
use crate::gfx::{Sprite, C};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy)]
struct Raw { w: i32, h: i32, ox: i32, oy: i32, at: usize }
struct Pack { data: Vec<u8>, ix: HashMap<String, (Raw, Raw)> }
/// A picture's shadow on the ground: darkness only.
pub struct Shade { pub w: i32, pub h: i32, pub ox: i32, pub oy: i32, pub px: Vec<u8> }

/// The packed file. The browser version gets it from the page instead, so that neither file grows too big to serve.
#[cfg(not(target_arch = "wasm32"))]
fn packed() -> Vec<u8> { include_bytes!("../assets/art.bin").to_vec() }
#[cfg(target_arch = "wasm32")]
fn packed() -> Vec<u8> { std::mem::take(&mut *GIVEN.lock().unwrap()) }
#[cfg(target_arch = "wasm32")]
static GIVEN: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(vec![]);
#[cfg(target_arch = "wasm32")]
pub fn give(d: Vec<u8>) { *GIVEN.lock().unwrap() = d; pack(); }

fn pack() -> &'static Pack {
    static P: OnceLock<Pack> = OnceLock::new();
    P.get_or_init(|| {
        let d = miniz_oxide::inflate::decompress_to_vec(&packed()).expect("packed art");
        let mut at = 4;
        let n = u32::from_le_bytes([d[0], d[1], d[2], d[3]]) as usize;
        let mut list = vec![];
        for _ in 0..n {
            let k = d[at] as usize; let key = String::from_utf8_lossy(&d[at + 1..at + 1 + k]).into_owned(); at += 1 + k;
            let mut r = [Raw { w: 0, h: 0, ox: 0, oy: 0, at: 0 }; 2];
            for q in &mut r { let v: Vec<i32> = (0..4).map(|i| i16::from_le_bytes([d[at + i * 2], d[at + i * 2 + 1]]) as i32).collect(); *q = Raw { w: v[0], h: v[1], ox: v[2], oy: v[3], at: 0 }; at += 8; }
            list.push((key, r));
        }
        let mut ix = HashMap::new();
        for (key, mut r) in list { r[0].at = at; at += (r[0].w * r[0].h * 4) as usize; r[1].at = at; at += (r[1].w * r[1].h) as usize; ix.insert(key, (r[0], r[1])); }
        Pack { data: d, ix }
    })
}
pub fn has(key: &str) -> bool { pack().ix.contains_key(key) }

fn plane(d: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut o = vec![0u8; w * h];
    for y in 0..h { for x in 0..w {
        let a = if x > 0 { o[y * w + x - 1] as i32 } else { 0 };
        let b = if y > 0 { o[(y - 1) * w + x] as i32 } else { 0 };
        let c = if x > 0 && y > 0 { o[(y - 1) * w + x - 1] as i32 } else { 0 };
        let q = a + b - c; let (pa, pb, pc) = ((q - a).abs(), (q - b).abs(), (q - c).abs());
        let p = if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c };
        o[y * w + x] = d[y * w + x].wrapping_add(p as u8);
    } }
    o
}
/// How much of each source pixel goes into each target pixel along one side, for a picture starting at `o`.
fn weights(n: i32, o: i32, k: f32) -> (i32, Vec<Vec<(usize, f32)>>) {
    let (lo, hi) = ((o as f32 * k).floor() as i32, ((o + n) as f32 * k).ceil() as i32);
    let half = (1.0 / k).max(1.0) / 2.0;
    (lo, (lo..hi.max(lo + 1)).map(|t| {
        let m = (t as f32 + 0.5) / k - o as f32;
        let (a, b) = (m - half, m + half);
        (a.floor() as i32..b.ceil() as i32).filter(|s| *s >= 0 && *s < n).map(|s| (s as usize, ((b.min(s as f32 + 1.0) - a.max(s as f32)) / (b - a)).max(0.0))).collect()
    }).collect())
}
fn resize(src: &[f32], ch: usize, r: Raw, k: f32) -> (i32, i32, i32, i32, Vec<f32>) {
    let ((x0, wx), (y0, wy)) = (weights(r.w, r.ox, k), weights(r.h, r.oy, k));
    let (w, h, sw) = (wx.len(), wy.len(), r.w as usize);
    let mut mid = vec![0f32; w * r.h as usize * ch];
    for y in 0..r.h as usize { for (x, l) in wx.iter().enumerate() { for (s, f) in l { for c in 0..ch { mid[(y * w + x) * ch + c] += src[(y * sw + s) * ch + c] * f; } } } }
    let mut out = vec![0f32; w * h * ch];
    for (y, l) in wy.iter().enumerate() { for (s, f) in l { for i in 0..w * ch { out[y * w * ch + i] += mid[s * w * ch + i] * f; } } }
    (w as i32, h as i32, x0, y0, out)
}
fn color(r: Raw, k: f32) -> Sprite {
    let (n, d) = ((r.w * r.h) as usize, &pack().data);
    let p: Vec<Vec<u8>> = (0..4).map(|i| plane(&d[r.at + i * n..], r.w as usize, r.h as usize)).collect();
    if k == 1.0 { return Sprite { w: r.w, h: r.h, ox: r.ox, oy: r.oy, px: (0..n).map(|i| [p[0][i], p[1][i], p[2][i], p[3][i]]).collect() }; }
    let mut f = Vec::with_capacity(n * 4);
    for i in 0..n { let a = p[3][i] as f32 / 255.0; for c in 0..3 { f.push(p[c][i] as f32 * a); } f.push(a); }
    let (w, h, ox, oy, o) = resize(&f, 4, r, k);
    let px: Vec<C> = o.chunks_exact(4).map(|q| if q[3] < 0.004 { [0; 4] } else { let g = |c: usize| (q[c] / q[3] + 0.5).min(255.0) as u8; [g(0), g(1), g(2), (q[3] * 255.0 + 0.5).min(255.0) as u8] }).collect();
    Sprite { w, h, ox, oy, px }
}
/// A picture and its shadow at `z` pixels a tile.
pub fn load(key: &str, z: i32) -> Option<(Sprite, Shade)> {
    let (c, s) = pack().ix.get(key)?;
    let n = (s.w * s.h) as usize;
    let f: Vec<f32> = plane(&pack().data[s.at..s.at + n], s.w as usize, s.h as usize).into_iter().map(|v| v as f32).collect();
    let (w, h, ox, oy, o) = resize(&f, 1, *s, z as f32 / 32.0);
    Some((color(*c, z as f32 / 64.0), Shade { w, h, ox, oy, px: o.into_iter().map(|v| v as u8).collect() }))
}
/// A picture fitted into a square of `px` pixels.
pub fn fit(key: &str, px: i32) -> Option<Sprite> {
    let (c, _) = pack().ix.get(key)?;
    let k = px as f32 / c.w.max(c.h) as f32;
    let mut s = color(Raw { ox: 0, oy: 0, ..*c }, k);
    s.ox = (px - s.w) / 2; s.oy = (px - s.h) / 2;
    Some(s)
}
