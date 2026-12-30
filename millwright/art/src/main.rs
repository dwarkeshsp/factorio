//! Usage: millwright-art <icons.tsv> <out.bin> [only-these-prefixes...]
//! Renders on every core. With prefixes, writes <out>.d/*.ppm-like raw files for looking at instead of the packed file.
mod ground;
mod items;
mod models;
mod nuclear;
mod solid;
use solid::*;
use std::io::Write;
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};

const PX: f32 = 64.0;

/// Predict each byte from its neighbours, plane by plane, so that it packs well.
fn filter(img: &Img, planes: &[usize], out: &mut Vec<u8>) {
    let (w, h) = (img.w as usize, img.h as usize);
    for &c in planes { for y in 0..h { for x in 0..w {
        let g = |x: usize, y: usize| if img.px[y * w + x][3] == 0 { 0 } else { img.px[y * w + x][c] as i32 };
        let (a, b, d) = (if x > 0 { g(x - 1, y) } else { 0 }, if y > 0 { g(x, y - 1) } else { 0 }, if x > 0 && y > 0 { g(x - 1, y - 1) } else { 0 });
        let q = a + b - d; let (pa, pb, pc) = ((q - a).abs(), (q - b).abs(), (q - d).abs());
        let pred = if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { d };
        out.push((g(x, y) - pred) as u8);
    } } }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let icons: Vec<(String, String, u32)> = std::fs::read_to_string(&a[1]).unwrap().lines().map(|l| { let v: Vec<&str> = l.split('\t').collect(); (v[0].into(), v[1].into(), u32::from_str_radix(&v[2][1..], 16).unwrap()) }).collect();
    let only = &a[3..];
    let jobs: Vec<models::Job> = models::all(&icons).into_iter().filter(|j| only.is_empty() || only.iter().any(|o| j.key.starts_with(o.as_str()))).collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Img, Img)>> = Mutex::new(vec![]);
    std::thread::scope(|s| for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) { s.spawn(|| loop {
        let i = next.fetch_add(1, Ordering::Relaxed);
        let Some(j) = jobs.get(i) else { break };
        let (mut c, sh) = render(&j.s, j.w, j.h, j.top, PX * j.scale, 3, j.shadow);
        for p in c.px.iter_mut() { for k in 0..3 { p[k] = (p[k] & 0xfc) | (p[k] >> 6); } if p[3] > 250 { p[3] = 255; } }
        done.lock().unwrap().push((i, c, sh));
    }); });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);
    let grounds: Vec<(&str, Img)> = if only.is_empty() || only.iter().any(|o| o.starts_with("ground")) { ground::all() } else { vec![] };
    let blank = Img { w: 1, h: 1, ox: 0, oy: 0, px: vec![[0; 4]] };
    let list: Vec<(&str, &Img, &Img)> = done.iter().map(|(i, c, sh)| (jobs[*i].key.as_str(), c, sh)).chain(grounds.iter().map(|g| (g.0, &g.1, &blank))).collect();
    if !only.is_empty() {
        let mut f = std::fs::File::create(&a[2]).unwrap();
        for (key, c, sh) in &list { for (k, m) in [("c", *c), ("s", *sh)] { writeln!(f, "{} {} {} {} {} {}", key, k, m.w, m.h, m.ox, m.oy).unwrap(); f.write_all(&m.px.concat()).unwrap(); } }
        return;
    }
    let mut raw = vec![];
    raw.extend((list.len() as u32).to_le_bytes());
    for (key, c, sh) in &list {
        let k = key.as_bytes();
        raw.push(k.len() as u8); raw.extend(k);
        for m in [*c, *sh] { for v in [m.w, m.h, m.ox, m.oy] { raw.extend((v as i16).to_le_bytes()); } }
    }
    for (_, c, sh) in &list { filter(c, &[0, 1, 2, 3], &mut raw); filter(sh, &[3], &mut raw); }
    let z = miniz_oxide::deflate::compress_to_vec(&raw, 9);
    println!("{} sprites, {} bytes raw, {} packed", list.len(), raw.len(), z.len());
    std::fs::write(&a[2], z).unwrap();
}
