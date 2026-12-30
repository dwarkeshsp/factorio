//! The baked pictures: one packed file made by `art/`, opened once, each picture unpacked and resized when first needed.
//!
//! The browser version gets the same pictures from the page, as ordinary PNG sheets that `examples/sheets.rs` lays out, with a
//! list of where each picture is. Browsers and people can open those, and no file grows too big to serve.
use crate::gfx::{Sprite, C};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy)]
struct Raw { w: i32, h: i32, ox: i32, oy: i32, at: usize, /** The sheet it is on; `at` is then its first pixel there. */ sheet: Option<u8> }
struct Pack { data: Vec<u8>, sheets: Vec<Sheet>, ix: HashMap<String, (Raw, Raw)> }
/// A PNG's pixels: `ch` bytes each, four for colour with alpha and one for shadows.
pub struct Sheet { pub w: usize, pub h: usize, pub ch: usize, pub px: Vec<u8> }
/// A picture's shadow on the ground: darkness only.
pub struct Shade { pub w: i32, pub h: i32, pub ox: i32, pub oy: i32, pub px: Vec<u8> }

static GIVEN: std::sync::Mutex<Vec<Vec<u8>>> = std::sync::Mutex::new(vec![]);
/// Takes one file of the pictures: first the list, then each sheet in its order. All of them must come before the first drawing.
pub fn give(d: Vec<u8>) { GIVEN.lock().unwrap().push(d); }

/// Where a picture and its shadow are: sheet, x, y, width, height and the two offsets of each.
pub type Place = (String, [i32; 7], [i32; 7]);
fn from_sheets(files: Vec<Vec<u8>>) -> Pack {
    let list: Vec<Place> = serde_json::from_slice(&files[0]).expect("the list of pictures");
    let sheets: Vec<Sheet> = files[1..].iter().map(|f| unpng(f).expect("a sheet of pictures")).collect();
    let raw = |v: [i32; 7]| Raw { w: v[3], h: v[4], ox: v[5], oy: v[6], at: v[2] as usize * sheets[v[0] as usize].w + v[1] as usize, sheet: Some(v[0] as u8) };
    let ix = list.into_iter().map(|(k, c, s)| (k, (raw(c), raw(s)))).collect();
    Pack { data: vec![], sheets, ix }
}
/// Reads the kind of PNG that `examples/sheets.rs` writes: 8 bits, grey or colour with alpha, not interlaced.
pub fn unpng(f: &[u8]) -> Option<Sheet> {
    let u32_at = |i: usize| f.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let (w, h, ch) = (u32_at(16)?, u32_at(20)?, match (f.get(24)?, f.get(25)?) { (8, 0) => 1, (8, 6) => 4, _ => return None });
    let (mut at, mut z) = (8, vec![]);
    while let Some(n) = u32_at(at) { if f.get(at + 4..at + 8)? == b"IDAT" { z.extend_from_slice(f.get(at + 8..at + 8 + n)?); } at += n + 12; }
    let d = miniz_oxide::inflate::decompress_to_vec_zlib(&z).ok()?;
    let row = w * ch;
    if d.len() != (row + 1) * h { return None; }
    let mut px = vec![0u8; row * h];
    for y in 0..h {
        let (done, rest) = px.split_at_mut(y * row);
        let (up, line, src) = (if y > 0 { Some(&done[(y - 1) * row..]) } else { None }, &mut rest[..row], &d[y * (row + 1)..(y + 1) * (row + 1)]);
        for i in 0..row {
            let (a, b, c) = (if i >= ch { line[i - ch] } else { 0 }, up.map_or(0, |u| u[i]), if i >= ch { up.map_or(0, |u| u[i - ch]) } else { 0 });
            line[i] = src[i + 1].wrapping_add(match src[0] { 0 => 0, 1 => a, 2 => b, 3 => ((a as u16 + b as u16) / 2) as u8, _ => paeth(a, b, c) });
        }
    }
    Some(Sheet { w, h, ch, px })
}
pub fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let q = a as i32 + b as i32 - c as i32; let (pa, pb, pc) = ((q - a as i32).abs(), (q - b as i32).abs(), (q - c as i32).abs());
    if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c }
}

fn pack() -> &'static Pack {
    static P: OnceLock<Pack> = OnceLock::new();
    P.get_or_init(|| {
        let given = std::mem::take(&mut *GIVEN.lock().unwrap());
        #[cfg(target_arch = "wasm32")]
        return from_sheets(given);
        #[cfg(not(target_arch = "wasm32"))]
        if given.is_empty() { from_file() } else { from_sheets(given) }
    })
}
#[cfg(not(target_arch = "wasm32"))]
fn from_file() -> Pack {
    let d = miniz_oxide::inflate::decompress_to_vec(include_bytes!("../assets/art.bin")).expect("packed art");
    let mut at = 4;
    let n = u32::from_le_bytes([d[0], d[1], d[2], d[3]]) as usize;
    let mut list = vec![];
    for _ in 0..n {
        let k = d[at] as usize; let key = String::from_utf8_lossy(&d[at + 1..at + 1 + k]).into_owned(); at += 1 + k;
        let mut r = [Raw { w: 0, h: 0, ox: 0, oy: 0, at: 0, sheet: None }; 2];
        for q in &mut r { let v: Vec<i32> = (0..4).map(|i| i16::from_le_bytes([d[at + i * 2], d[at + i * 2 + 1]]) as i32).collect(); *q = Raw { w: v[0], h: v[1], ox: v[2], oy: v[3], at: 0, sheet: None }; at += 8; }
        list.push((key, r));
    }
    let mut ix = HashMap::new();
    for (key, mut r) in list { r[0].at = at; at += (r[0].w * r[0].h * 4) as usize; r[1].at = at; at += (r[1].w * r[1].h) as usize; ix.insert(key, (r[0], r[1])); }
    Pack { data: d, sheets: vec![], ix }
}
/// One picture's pixels, a list for each of its `ch` channels.
fn planes(r: Raw, ch: usize) -> Vec<Vec<u8>> {
    let (p, w, h) = (pack(), r.w as usize, r.h as usize);
    match r.sheet {
        None => (0..ch).map(|i| plane(&p.data[r.at + i * w * h..], w, h)).collect(),
        Some(s) => { let s = &p.sheets[s as usize]; (0..ch).map(|i| (0..w * h).map(|k| s.px[(r.at + k / w * s.w + k % w) * s.ch + i]).collect()).collect() }
    }
}
/// Every picture as it is stored: its name, then width, height, offsets and channels of the picture and of its shadow.
pub fn all() -> Vec<(String, [i32; 4], Vec<Vec<u8>>, [i32; 4], Vec<Vec<u8>>)> {
    let mut l: Vec<_> = pack().ix.iter().map(|(k, (c, s))| (k.clone(), [c.w, c.h, c.ox, c.oy], planes(*c, 4), [s.w, s.h, s.ox, s.oy], planes(*s, 1))).collect();
    l.sort_by(|a, b| a.0.cmp(&b.0));
    l
}
pub fn has(key: &str) -> bool { pack().ix.contains_key(key) }

fn plane(d: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut o = vec![0u8; w * h];
    for y in 0..h { for x in 0..w {
        let a = if x > 0 { o[y * w + x - 1] } else { 0 };
        let b = if y > 0 { o[(y - 1) * w + x] } else { 0 };
        let c = if x > 0 && y > 0 { o[(y - 1) * w + x - 1] } else { 0 };
        o[y * w + x] = d[y * w + x].wrapping_add(paeth(a, b, c));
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
    let (n, p) = ((r.w * r.h) as usize, planes(r, 4));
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
    let f: Vec<f32> = planes(*s, 1).remove(0).into_iter().map(|v| v as f32).collect();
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
