//! How circuit networks look: signals, the parts of their windows, wires, what lamps, panels and speakers show, and what the pointer tells.
use crate::art;
use crate::circuit_view::Bit;
use crate::circuits::*;
use crate::gfx::*;
use crate::hud::{short, EDGE, SLOT};
use crate::plans::Tool;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::view::Sprites;
use crate::world::*;

const WHITE: C = rgb(0xf2f4f5);
pub fn hue(h: Hue) -> C { match h { Hue::Red => rgb(0xe8382c), Hue::Green => rgb(0x35c04c), Hue::Copper => rgb(0xd08848) } }
fn short_n(n: i32) -> String { if n < 0 { format!("-{}", short(-(n as i64) as u64)) } else { short(n as u64) } }

/// A signal's picture on a square of `k` pixels.
pub fn sign(cv: &mut Canvas, sp: &mut Sprites, p: &Protos, s: Sig, x: i32, y: i32, k: i32) {
    let id = match s { Sig::Item(i) => { if (i as usize) < p.items.len() { let s = sp.icon(p, i, k); cv.blit(&s, x, y); } return; } Sig::Virt(v) => match VIRTUAL.get(v as usize) { Some(v) => v.0, None => return } };
    let u = k as f32;
    let at = |a: f32, b: f32| (x as f32 + a * u, y as f32 + b * u);
    if of_land(match s { Sig::Virt(v) => v, _ => 0 }) { return beast(cv, id, x as f32, y as f32, u); }
    if let Some(c) = HUES.iter().find(|h| h.0 == id) { cv.rect(x + k / 10, y + k / 10, k - k / 5, k - k / 5, INK); cv.rect(x + k / 10 + 1, y + k / 10 + 1, k - k / 5 - 2, k - k / 5 - 2, [c.1[0], c.1[1], c.1[2], 255]); return; }
    let mut l = |pts: &[(f32, f32)], w: f32, c: C| for q in pts.windows(2) { let (a0, b0) = (at(q[0].0, q[0].1), at(q[1].0, q[1].1)); cv.line(a0.0, a0.1, b0.0, b0.1, (w * u).max(1.4), c); };
    let star = |l: &mut dyn FnMut(&[(f32, f32)], f32, C), c: C| for (w, c) in [(0.2, INK), (0.11, c)] { for t in 0..3 { let a = t as f32 * std::f32::consts::PI / 3.0 + std::f32::consts::FRAC_PI_2; let (dx, dy) = (a.cos() * 0.34, a.sin() * 0.34); l(&[(0.5 - dx, 0.5 - dy), (0.5 + dx, 0.5 + dy)], w, c); } };
    let ring = |r: f32, n: usize, turn: f32| -> Vec<(f32, f32)> { (0..=n).map(|i| { let a = i as f32 / n as f32 * std::f32::consts::TAU + turn; (0.5 + r * a.cos(), 0.5 + r * a.sin()) }).collect() };
    let (gold, red, green, blue) = (rgb(0xffd23f), rgb(0xff5a48), rgb(0x57e07a), rgb(0x67b7ff));
    let w = 0.1;
    match id {
        "everything" => return star(&mut l, red), "anything" => return star(&mut l, green), "each" => return star(&mut l, gold),
        "check" => l(&[(0.18, 0.52), (0.42, 0.76), (0.82, 0.24)], 0.14, green), "deny" => { l(&[(0.24, 0.24), (0.76, 0.76)], 0.14, red); l(&[(0.76, 0.24), (0.24, 0.76)], 0.14, red); }
        "no-entry" => { l(&ring(0.34, 20, 0.0), w, red); l(&[(0.28, 0.72), (0.72, 0.28)], w, red); }
        "heart" => l(&[(0.5, 0.82), (0.18, 0.46), (0.2, 0.28), (0.36, 0.2), (0.5, 0.36), (0.64, 0.2), (0.8, 0.28), (0.82, 0.46), (0.5, 0.82)], w, red),
        "alert" => { l(&[(0.5, 0.14), (0.88, 0.82), (0.12, 0.82), (0.5, 0.14)], w, gold); l(&[(0.5, 0.4), (0.5, 0.6)], w, gold); l(&[(0.5, 0.71), (0.5, 0.72)], w, gold); }
        "star" => { let v: Vec<(f32, f32)> = (0..=10).map(|i| { let a = i as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2; let r = if i % 2 == 0 { 0.38 } else { 0.16 }; (0.5 + r * a.cos(), 0.52 + r * a.sin()) }).collect(); l(&v, w, gold); }
        "info" => { l(&ring(0.36, 20, 0.0), w, blue); l(&[(0.5, 0.46), (0.5, 0.7)], w, blue); l(&[(0.5, 0.3), (0.5, 0.31)], w, blue); }
        "vertical" => l(&[(0.5, 0.12), (0.5, 0.88)], w, WHITE), "horizontal" => l(&[(0.12, 0.5), (0.88, 0.5)], w, WHITE), "diagonal" => l(&[(0.16, 0.84), (0.84, 0.16)], w, WHITE), "diagonal-2" => l(&[(0.16, 0.16), (0.84, 0.84)], w, WHITE),
        "cross" => { l(&[(0.5, 0.12), (0.5, 0.88)], w, WHITE); l(&[(0.12, 0.5), (0.88, 0.5)], w, WHITE); } "diagonal-cross" => { l(&[(0.16, 0.84), (0.84, 0.16)], w, WHITE); l(&[(0.16, 0.16), (0.84, 0.84)], w, WHITE); }
        "circle" => l(&ring(0.34, 24, 0.0), w, WHITE), "square" => l(&[(0.18, 0.18), (0.82, 0.18), (0.82, 0.82), (0.18, 0.82), (0.18, 0.18)], w, WHITE), "triangle" => l(&[(0.5, 0.16), (0.86, 0.8), (0.14, 0.8), (0.5, 0.16)], w, WHITE), "diamond" => l(&ring(0.38, 4, 0.0), w, WHITE),
        "up" | "up-right" | "right" | "down-right" | "down" | "down-left" | "left" | "up-left" => {
            let n = ["up", "up-right", "right", "down-right", "down", "down-left", "left", "up-left"].iter().position(|a| *a == id).unwrap() as f32;
            let a = n * std::f32::consts::FRAC_PI_4; let (s, c) = a.sin_cos(); let t = |x: f32, y: f32| (0.5 + x * c - y * s, 0.5 + x * s + y * c);
            l(&[t(0.0, 0.36), t(0.0, -0.34)], w, WHITE); l(&[t(-0.24, -0.1), t(0.0, -0.36), t(0.24, -0.1)], w, WHITE);
        }
        "input" | "output" => { l(&[(0.6, 0.16), (0.84, 0.16), (0.84, 0.84), (0.6, 0.84)], w, WHITE); let m = if id == "input" { 1.0 } else { -1.0 }; l(&[(0.12, 0.5), (0.62, 0.5)], w, gold); l(&[(0.37 + 0.02 * m, 0.32), (0.37 + 0.24 * m, 0.5), (0.37 + 0.02 * m, 0.68)], w, gold); }
        "fuel" => l(&[(0.5, 0.1), (0.7, 0.4), (0.76, 0.62), (0.62, 0.84), (0.38, 0.84), (0.24, 0.62), (0.38, 0.44), (0.5, 0.1)], w, rgb(0xffa030)),
        "lightning" => l(&[(0.6, 0.1), (0.32, 0.54), (0.66, 0.5), (0.4, 0.9)], w, gold),
        "battery-low" | "battery-half" | "battery-full" => { l(&[(0.12, 0.3), (0.8, 0.3), (0.8, 0.7), (0.12, 0.7), (0.12, 0.3)], 0.08, WHITE); l(&[(0.88, 0.42), (0.88, 0.58)], 0.08, WHITE); let (e, c) = match id { "battery-low" => (0.26, red), "battery-half" => (0.46, gold), _ => (0.68, green) }; l(&[(0.24, 0.5), (e, 0.5)], 0.22, c); }
        "radioactivity" => { l(&ring(0.38, 24, 0.0), 0.08, gold); for k in 0..3 { let a = k as f32 * std::f32::consts::TAU / 3.0 + std::f32::consts::FRAC_PI_2; l(&[(0.5 + 0.12 * a.cos(), 0.5 + 0.12 * a.sin()), (0.5 + 0.3 * a.cos(), 0.5 + 0.3 * a.sin())], 0.17, gold); } }
        "cold" => star(&mut l, blue), "hot" => { l(&[(0.5, 0.12), (0.5, 0.6)], 0.16, WHITE); l(&[(0.5, 0.72), (0.5, 0.73)], 0.3, red); l(&[(0.5, 0.36), (0.5, 0.7)], 0.08, red); }
        "stack" => for y in [0.26, 0.5, 0.74] { l(&[(0.2, y), (0.8, y)], 0.15, WHITE); }, "trash" => { l(&[(0.26, 0.3), (0.32, 0.86), (0.68, 0.86), (0.74, 0.3)], w, WHITE); l(&[(0.16, 0.24), (0.84, 0.24)], w, WHITE); }
        "flask" => { l(&[(0.4, 0.12), (0.4, 0.42), (0.18, 0.84), (0.82, 0.84), (0.6, 0.42), (0.6, 0.12)], w, WHITE); l(&[(0.32, 0.68), (0.68, 0.68)], w, blue); } "flag" => l(&[(0.24, 0.9), (0.24, 0.14), (0.8, 0.24), (0.8, 0.52), (0.24, 0.52)], w, WHITE),
        "lock" | "unlock" => { l(&[(0.22, 0.48), (0.78, 0.48), (0.78, 0.86), (0.22, 0.86), (0.22, 0.48)], w, gold); let dx = if id == "lock" { 0.0 } else { 0.28 }; l(&[(0.34 + dx, 0.48), (0.34 + dx, 0.22), (0.5 + dx, 0.12), (0.66 + dx, 0.22), (0.66 + dx, if dx > 0.0 { 0.3 } else { 0.48 })], w, WHITE); }
        "skull" => { l(&[(0.34, 0.86), (0.34, 0.68), (0.18, 0.54), (0.2, 0.28), (0.5, 0.12), (0.8, 0.28), (0.82, 0.54), (0.66, 0.68), (0.66, 0.86), (0.34, 0.86)], 0.08, WHITE); for x in [0.36, 0.64] { l(&[(x, 0.44), (x, 0.45)], 0.16, WHITE); } }
        "moon" => l(&[(0.62, 0.14), (0.4, 0.3), (0.36, 0.56), (0.52, 0.76), (0.78, 0.78), (0.52, 0.88), (0.26, 0.76), (0.16, 0.5), (0.28, 0.24), (0.62, 0.14)], 0.08, rgb(0xcfe0ff)), "sun" => { l(&ring(0.18, 16, 0.0), w, gold); for k in 0..8 { let a = k as f32 * std::f32::consts::FRAC_PI_4; l(&[(0.5 + 0.28 * a.cos(), 0.5 + 0.28 * a.sin()), (0.5 + 0.4 * a.cos(), 0.5 + 0.4 * a.sin())], 0.07, gold); } }
        // Pieces of lines, a quarter turn from one to the next.
        t if t.starts_with("curve") || t.starts_with("corner") || t.starts_with("t-junction") => {
            let n = t.rsplit('-').next().and_then(|n| n.parse::<i32>().ok()).unwrap_or(1) - 1;
            let q = |p: (f32, f32)| { let mut p = (p.0 - 0.5, p.1 - 0.5); for _ in 0..n { p = (-p.1, p.0); } (p.0 + 0.5, p.1 + 0.5) };
            let v: Vec<(f32, f32)> = if t.starts_with("curve") { (0..=8).map(|i| { let a = i as f32 / 8.0 * std::f32::consts::FRAC_PI_2; (0.88 - 0.38 * a.sin(), 0.88 - 0.38 * a.cos()) }).collect() } else if t.starts_with("corner") { vec![(0.5, 0.88), (0.5, 0.5), (0.88, 0.5)] } else { vec![(0.12, 0.5), (0.88, 0.5)] };
            l(&v.into_iter().map(q).collect::<Vec<_>>(), w, WHITE); if t.starts_with('t') { l(&[q((0.5, 0.5)), q((0.5, 0.88))], w, WHITE); }
        }
        "left-right" | "up-down" => { let t = |x: f32, y: f32| if id == "up-down" { (y, x) } else { (x, y) }; l(&[t(0.14, 0.5), t(0.86, 0.5)], w, WHITE); l(&[t(0.32, 0.3), t(0.14, 0.5), t(0.32, 0.7)], w, WHITE); l(&[t(0.68, 0.3), t(0.86, 0.5), t(0.68, 0.7)], w, WHITE); }
        "shuffle" => { l(&[(0.12, 0.28), (0.34, 0.28), (0.62, 0.72), (0.86, 0.72)], w, WHITE); l(&[(0.12, 0.72), (0.34, 0.72), (0.62, 0.28), (0.86, 0.28)], w, WHITE); for y in [0.28, 0.72] { l(&[(0.74, y - 0.13), (0.88, y), (0.74, y + 0.13)], w, WHITE); } }
        "clockwise" | "anticlockwise" | "recycle" => {
            let m = if id == "anticlockwise" { -1.0 } else { 1.0 }; let c = if id == "recycle" { green } else { WHITE };
            let v: Vec<(f32, f32)> = (0..=14).map(|i| { let a = i as f32 / 14.0 * 4.9 - 1.2; (0.5 + m * 0.33 * a.cos(), 0.5 + 0.33 * a.sin()) }).collect(); let e = v[14];
            l(&v, w, c); l(&[(e.0 - m * 0.18, e.1 - 0.02), e, (e.0 + m * 0.03, e.1 + 0.19)], w, c);
        }
        "fire" => { l(&[(0.5, 0.1), (0.72, 0.36), (0.78, 0.62), (0.6, 0.86), (0.4, 0.86), (0.22, 0.62), (0.32, 0.42), (0.42, 0.52), (0.5, 0.1)], w, rgb(0xff6a2c)); l(&[(0.5, 0.62), (0.5, 0.76)], 0.16, gold); }
        "explosion" => { let v: Vec<(f32, f32)> = (0..=16).map(|i| { let a = i as f32 * std::f32::consts::PI / 8.0; let r = if i % 2 == 0 { 0.4 } else { 0.22 }; (0.5 + r * a.cos(), 0.5 + r * a.sin()) }).collect(); l(&v, w, rgb(0xff8c3a)); l(&[(0.5, 0.5), (0.5, 0.51)], 0.2, gold); }
        "liquid" => l(&[(0.5, 0.12), (0.74, 0.52), (0.72, 0.74), (0.5, 0.88), (0.28, 0.74), (0.26, 0.52), (0.5, 0.12)], w, blue),
        "map-marker" => { l(&[(0.5, 0.9), (0.24, 0.48), (0.26, 0.26), (0.5, 0.12), (0.74, 0.26), (0.76, 0.48), (0.5, 0.9)], w, red); l(&[(0.5, 0.36), (0.5, 0.37)], 0.18, WHITE); }
        "speed" => for x in [0.2, 0.5] { l(&[(x, 0.22), (x + 0.28, 0.5), (x, 0.78)], 0.13, blue); },
        "weapon" => { l(&[(0.12, 0.34), (0.88, 0.34)], 0.16, WHITE); l(&[(0.3, 0.4), (0.22, 0.78)], 0.16, WHITE); l(&[(0.42, 0.44), (0.46, 0.58), (0.32, 0.6)], 0.07, WHITE); }
        "mining" => { l(&[(0.24, 0.84), (0.66, 0.34)], w, rgb(0xc08a50)); l(&[(0.34, 0.18), (0.62, 0.2), (0.8, 0.38), (0.84, 0.66)], w, WHITE); }
        "hourglass" => { l(&[(0.22, 0.14), (0.78, 0.14)], w, gold); l(&[(0.22, 0.86), (0.78, 0.86)], w, gold); l(&[(0.28, 0.14), (0.28, 0.3), (0.72, 0.7), (0.72, 0.86)], 0.08, WHITE); l(&[(0.72, 0.14), (0.72, 0.3), (0.28, 0.7), (0.28, 0.86)], 0.08, WHITE); }
        "alarm" => { l(&[(0.24, 0.72), (0.32, 0.6), (0.34, 0.34), (0.5, 0.2), (0.66, 0.34), (0.68, 0.6), (0.76, 0.72), (0.24, 0.72)], w, red); l(&[(0.5, 0.84), (0.5, 0.85)], 0.12, red); l(&[(0.5, 0.1), (0.5, 0.2)], 0.08, red); }
        "ghost" => { l(&[(0.24, 0.86), (0.24, 0.42), (0.5, 0.14), (0.76, 0.42), (0.76, 0.86), (0.63, 0.74), (0.5, 0.86), (0.37, 0.74), (0.24, 0.86)], 0.08, blue); for x in [0.4, 0.6] { l(&[(x, 0.44), (x, 0.45)], 0.1, WHITE); } }
        "damage" => star(&mut l, rgb(0xff8c3a)), "clock" => { l(&ring(0.36, 24, 0.0), w, WHITE); l(&[(0.5, 0.26), (0.5, 0.5), (0.68, 0.6)], w, WHITE); }
        t => {
            // Letters, digits and marks stand on a plate.
            let plate = if t.len() == 1 && t.as_bytes()[0].is_ascii_digit() { rgb(0x4a6a86) } else if t.len() == 1 && t.as_bytes()[0].is_ascii_uppercase() { rgb(0x3d5a4e) } else { rgb(0x5a4a66) };
            cv.rect(x + k / 12, y + k / 12, k - k / 6, k - k / 6, INK); cv.rect(x + k / 12 + 1, y + k / 12 + 1, k - k / 6 - 2, k - k / 6 - 2, plate);
            let t = match s { Sig::Virt(v) => crate::train_ui::short_sign(v), _ => t }; let size = if t.chars().count() > 2 { (k / 3).clamp(6, 20) } else { (k * 5 / 8).clamp(6, 60) } as u8; let tw = cv.text_width(t, size, true); cv.text(x + (k - tw) / 2, y + (k - size as i32) / 2 - size as i32 / 8, t, size, true, WHITE);
        }
    }
}
use art::INK;
/// Creatures, by kind and size, and the things of the land.
fn beast(cv: &mut Canvas, id: &str, x: f32, y: f32, u: f32) {
    let mut l = |pts: &[(f32, f32)], w: f32, c: C| for q in pts.windows(2) { cv.line(x + q[0].0 * u, y + q[0].1 * u, x + q[1].0 * u, y + q[1].1 * u, (w * u).max(1.2), c); };
    let (tier, c, k) = match id.split('-').next().unwrap() { "small" => (0, rgb(0xd0a060), 0.7), "medium" => (1, rgb(0xd85a50), 0.82), "big" => (2, rgb(0x5a90e0), 0.92), "behemoth" => (3, rgb(0x5cc05a), 1.0), _ => (0, rgb(0xb06a78), 1.0) };
    let at = |a: f32, b: f32| (0.5 + (a - 0.5) * k, 0.54 + (b - 0.5) * k);
    match id.rsplit('-').next().unwrap() {
        "biter" => { for m in [-1.0, 1.0] { l(&[at(0.5 + 0.2 * m, 0.6), at(0.5 + 0.4 * m, 0.78)], 0.07, INK); l(&[at(0.5 + 0.22 * m, 0.4), at(0.5 + 0.42 * m, 0.46)], 0.07, INK); l(&[at(0.5 + 0.22 * m, 0.34), at(0.5 + 0.24 * m, 0.14), at(0.5 + 0.08 * m, 0.1)], 0.09, WHITE); } l(&[at(0.5, 0.36), at(0.5, 0.64)], 0.42 * k, INK); l(&[at(0.5, 0.36), at(0.5, 0.64)], 0.34 * k, c); }
        "spitter" => { for m in [-1.0, 1.0] { l(&[at(0.5 + 0.16 * m, 0.66), at(0.5 + 0.36 * m, 0.84)], 0.07, INK); } l(&[at(0.5, 0.62), at(0.5, 0.74)], 0.44 * k, INK); l(&[at(0.5, 0.62), at(0.5, 0.74)], 0.36 * k, c); l(&[at(0.5, 0.5), at(0.5, 0.22)], 0.24 * k, INK); l(&[at(0.5, 0.5), at(0.5, 0.22)], 0.17 * k, c); l(&[at(0.5, 0.12), at(0.5, 0.13)], 0.14, rgb(0xb8f060)); }
        "worm" => { let v = [at(0.62, 0.9), at(0.42, 0.7), at(0.58, 0.46), at(0.5, 0.24)]; l(&v, 0.3 * k, INK); l(&v, 0.22 * k, c); for m in [-1.0, 1.0] { l(&[at(0.5 + 0.06 * m, 0.22), at(0.5 + 0.2 * m, 0.06)], 0.07, WHITE); } }
        "spawner" => { l(&[(0.3, 0.66), (0.7, 0.66)], 0.5, INK); l(&[(0.3, 0.66), (0.7, 0.66)], 0.42, c); l(&[(0.42, 0.42), (0.6, 0.42)], 0.34, c); l(&[(0.46, 0.62), (0.54, 0.62)], 0.24, INK); if id.starts_with("spitter") { for x in [0.24, 0.76] { l(&[(x, 0.52), (x, 0.53)], 0.13, rgb(0xb8f060)); } } }
        "tree" if id == "tree" => { l(&[(0.5, 0.6), (0.5, 0.92)], 0.12, rgb(0x7a5230)); for q in [(0.5, 0.3), (0.34, 0.46), (0.66, 0.46)] { l(&[q, (q.0, q.1 + 0.01)], 0.36, rgb(0x3f8a3c)); } }
        "tree" => { let c = rgb(0x9a7448); l(&[(0.5, 0.92), (0.5, 0.14)], 0.1, c); l(&[(0.5, 0.6), (0.24, 0.32)], 0.07, c); l(&[(0.5, 0.48), (0.76, 0.22)], 0.07, c); }
        "rock" => { let big = id.starts_with("huge"); let w = if big { 0.46 } else { 0.32 }; l(&[(0.5 - w * 0.6, 0.62), (0.5 + w * 0.6, 0.62)], w, rgb(0x8a8078)); l(&[(0.5 - w * 0.3, 0.62 - w * 0.6), (0.5 + w * 0.2, 0.62 - w * 0.6)], w * 0.7, rgb(0xa89c90)); }
        "cliff" => { l(&[(0.1, 0.34), (0.36, 0.26), (0.6, 0.38), (0.9, 0.28)], 0.1, rgb(0xc8b090)); for x in [0.16, 0.38, 0.6, 0.82] { l(&[(x, 0.42), (x, 0.76)], 0.12, rgb(0x7a6450)); } }
        _ => { l(&[(0.5, 0.5), (0.5, 0.51)], 0.78, rgb(0x3a78b0)); l(&[(0.36, 0.38), (0.5, 0.46), (0.44, 0.62)], 0.2, rgb(0xb08a50)); l(&[(0.66, 0.6), (0.7, 0.64)], 0.16, rgb(0x5a9048)); }
    }
    for i in 0..tier { let x = 0.14 + i as f32 * 0.16; l(&[(x, 0.92), (x, 0.93)], 0.11, gold()); }
}
const fn gold() -> C { rgb(0xffd23f) }

pub fn bit(cv: &mut Canvas, sp: &mut Sprites, p: &Protos, b: &Bit, mouse: (i32, i32)) {
    match b {
        Bit::Sign { r, sig, n, act, mark } => {
            let hot = r.has(mouse) && *act != Act::Panel;
            cv.rect(r.x, r.y, r.w, r.h, if *mark { ACCENT } else { EDGE }); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if hot { rgb(0x5a6a76) } else if *mark { rgb(0x2f6f68) } else { SLOT });
            if let Some(s) = sig { sign(cv, sp, p, *s, r.x + 4, r.y + 3, r.w - 8); }
            let Some(n) = n else { return };
            let t = short_n(*n);
            if sig.is_some() { let tw = cv.text_width(&t, 11, true); cv.rect(r.x + r.w - tw - 5, r.y + r.h - 14, tw + 4, 13, [14, 18, 21, 175]); cv.text_o(r.x + r.w - tw - 3, r.y + r.h - 16, &t, 11, TEXT); }
            else { let size = if t.len() > 4 { 10 } else { 13 }; let tw = cv.text_width(&t, size, true); cv.text(r.x + (r.w - tw) / 2, r.y + (r.h - 18) / 2, &t, size, true, TEXT); }
        }
        Bit::Check { r, text, on, .. } => {
            let hot = r.has(mouse); let y = r.y + (r.h - 18) / 2;
            cv.rect(r.x, y, 18, 18, EDGE); cv.rect(r.x + 1, y + 1, 16, 16, if hot { rgb(0x5a6a76) } else { SLOT });
            if *on { let (x, y) = (r.x as f32, y as f32); cv.line(x + 4.0, y + 9.0, x + 8.0, y + 13.0, 2.6, GOOD); cv.line(x + 8.0, y + 13.0, x + 14.0, y + 5.0, 2.6, GOOD); }
            cv.text(r.x + 26, y, text, 12, false, TEXT);
        }
        Bit::Lead { r, hue: h, on, .. } => {
            let c = hue(*h);
            cv.rect(r.x, r.y, r.w, r.h, if r.has(mouse) { TEXT } else { EDGE }); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if *on { c } else { mix(c, rgb(0x20262c), 82) });
            if *on { let (x, y) = (r.x as f32, r.y as f32); cv.line(x + 4.0, y + 9.0, x + 8.0, y + 13.0, 2.2, WHITE); cv.line(x + 8.0, y + 13.0, x + 14.0, y + 5.0, 2.2, WHITE); }
        }
        Bit::Slider { r, k, c, .. } => { let y = r.y + r.h / 2; cv.rect(r.x, y - 3, r.w, 6, EDGE); let at = (r.w * *k / 1000).clamp(0, r.w); cv.rect(r.x + 1, y - 2, (at - 1).max(0), 4, *c); cv.rect(r.x + at - 5, r.y + 3, 11, r.h - 6, EDGE); cv.rect(r.x + at - 4, r.y + 4, 9, r.h - 8, if r.has(mouse) { WHITE } else { rgb(0xa9b4bc) }); }
        Bit::Swatch { r, c } => { cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, *c); }
    }
}
/// The words beside the pointer over a part of these windows.
pub fn tip(p: &Protos, b: &Bit) -> Option<String> {
    match b {
        Bit::Sign { sig: Some(s), n: Some(n), .. } => Some(format!("{}: {n}", s.name(p))), Bit::Sign { sig: Some(s), .. } => Some(s.name(p)), Bit::Sign { n: Some(n), .. } => Some(n.to_string()),
        Bit::Lead { hue: h, on, .. } => Some(format!("{} the {} wire", if *on { "Reads" } else { "Does not read" }, if *h == Hue::Red { "red" } else { "green" })), _ => None,
    }
}

/// Drawings on the buttons.
pub fn glyph(cv: &mut Canvas, g: Glyph, x: f32, y: f32, s: f32) {
    let w = (s / 11.0).max(1.6);
    let mut l = |pts: &[(f32, f32)], w: f32, c: C| for k in pts.windows(2) { cv.line(x + k[0].0 * s, y + k[0].1 * s, x + k[1].0 * s, y + k[1].1 * s, w, c); };
    match g {
        Glyph::RedWire | Glyph::GreenWire | Glyph::CopperWire => {
            let c = hue(match g { Glyph::RedWire => Hue::Red, Glyph::GreenWire => Hue::Green, _ => Hue::Copper });
            let v: Vec<(f32, f32)> = (0..=10).map(|i| { let t = i as f32 / 10.0; (-0.36 + 0.72 * t, -0.18 + 2.0 * t * (1.0 - t)) }).collect();
            l(&v, w * 2.0, INK); l(&v, w * 1.2, c); for m in [-0.36, 0.36] { l(&[(m, -0.36), (m, -0.12)], w * 1.8, WHITE); }
        }
        Glyph::Circuit => { l(&[(-0.38, 0.22), (-0.1, 0.22), (-0.1, -0.2), (0.38, -0.2)], w, hue(Hue::Red)); l(&[(-0.38, -0.02), (0.14, -0.02), (0.14, 0.24), (0.38, 0.24)], w, hue(Hue::Green)); }
        _ => { l(&[(-0.24, -0.1), (0.24, -0.1), (0.24, 0.24), (-0.24, 0.24), (-0.24, -0.1)], w, WHITE); for m in [-1.0, 1.0] { l(&[(0.24 * m, -0.1), (0.36 * m, -0.26)], w, WHITE); l(&[(0.18 * m, -0.3), (0.48 * m, -0.3)], w, rgb(0x7cc4ff)); } l(&[(-0.08, 0.06), (0.08, 0.06)], w, rgb(0xffd75a)); }
    }
}

// ---- in the world ----

/// Where a wire is tied, from the middle of a building in tiles, and how high.
fn post(p: &Protos, e: Id, dir: u8, h: Hue, term: u8) -> (f32, f32, f32) {
    let q = &p.ents[e as usize];
    let side = match h { Hue::Red => -0.11, Hue::Green => 0.11, _ => 0.0 };
    match q.kind {
        Kind::Pole => (side, 0.0, crate::view::pole_top(&q.id) - if h == Hue::Copper { 0.0 } else { 0.12 }),
        Kind::Switch if h == Hue::Copper => (if term == 0 { -0.72 } else { 0.72 }, 0.1, 1.15),
        Kind::Combinator if q.h == 2 => { let d = dir as usize; let k = if term == 1 { 0.62 } else { -0.62 }; let (dx, dy) = (DX[d] as f32, DY[d] as f32); (dx * k - dy * side * 1.6, dy * k + dx * side * 1.6, 0.42) }
        Kind::Belt | Kind::Splitter => (0.36 + side, -0.2, 0.55), Kind::Wall => (side, 0.0, 0.95), Kind::Lamp => (side, 0.2, 0.3),
        Kind::Speaker => (side, 0.0, 0.9), _ => (0.3 * (q.w as f32 - 0.5) + side, 0.2 * q.h as f32, 0.55),
    }
}
/// A wire hanging between two points.
fn hang(cv: &mut Canvas, a0: (f32, f32), b0: (f32, f32), u: f32, w: f32, c: C) {
    let (lo, hi) = (a0.0.min(b0.0), a0.0.max(b0.0));
    if hi < 0.0 || lo > cv.w as f32 || a0.1.min(b0.1) > cv.h as f32 { return; }
    let sag = ((a0.0 - b0.0).powi(2) + (a0.1 - b0.1).powi(2)).sqrt() * 0.08 + 0.08 * u;
    let mut last = a0;
    for i in 1..=12 { let t = i as f32 / 12.0; let q = (a0.0 + (b0.0 - a0.0) * t, a0.1 + (b0.1 - a0.1) * t + 4.0 * sag * t * (1.0 - t)); cv.line(last.0, last.1, q.0, q.1, w, c); last = q; }
}
fn knob(g: &Game, ui: &Ui, e: (Id, i32, i32, u8), h: Hue, term: u8) -> (f32, f32) {
    let u = ui.scale() as f32; let c = ui.to_screen(g, e.1 * T / 2, e.2 * T / 2); let k = post(&g.p, e.0, e.3, h, term);
    (c.0 as f32 + k.0 * u, c.1 as f32 + (k.1 - k.2 * art::RISE) * u)
}
/// Red and green wires, copper to power switches, wires of things only planned, and the one in the hand.
pub fn wires(cv: &mut Canvas, g: &Game, ui: &Ui) {
    let u = ui.scale() as f32; let w = (u / 20.0).max(1.0);
    let lead = |e: &Ent| (e.p, e.cx2(), e.cy2(), e.dir);
    // What the pointer rests on is told apart from the rest.
    let at = if g.s.player.aim_world { g.entity_under(g.s.player.aim.0, g.s.player.aim.1) } else { 0 };
    let nets = g.layout.web.at.get(&at).copied().unwrap_or([-1; 4]);
    if g.layout.web.any || g.s.world.iter().any(|e| !e.cables.is_empty()) { for e in g.s.world.iter() { for c in &e.cables {
        if (c.to, c.into) < (e.id, c.from) { continue; }
        let Some(o) = g.s.world.get(c.to) else { continue };
        let (a, b) = (knob(g, ui, lead(e), c.hue, c.from), knob(g, ui, lead(o), c.hue, c.into));
        let n = if c.hue == Hue::Copper { -1 } else { g.layout.web.at.get(&e.id).map_or(-1, |k| k[(c.from * 2 + (c.hue == Hue::Green) as u8) as usize]) };
        if n >= 0 && nets.contains(&n) { hang(cv, a, b, u, w + 3.0, [255, 255, 255, 110]); }
        hang(cv, a, b, u, w + 1.2, [20, 14, 10, 150]); hang(cv, a, b, u, w, hue(c.hue));
    } } }
    for o in g.s.player.plans.ghosts.values() { for t in &o.ties {
        let (gw, gh) = World::dims(&g.p, o.p, o.dir);
        let Some((p, x, y, who)) = g.end_at((t.x, t.y, 0)) else { continue };
        let dir = match who { Ok(i) => g.s.world.get(i).unwrap().dir, Err(n) => g.s.player.plans.ghosts[&n].dir };
        let c = hue(t.hue); hang(cv, knob(g, ui, (o.p, 2 * o.x + gw, 2 * o.y + gh, o.dir), t.hue, t.from), knob(g, ui, (p, x, y, dir), t.hue, t.into), u, w, [c[0], c[1], c[2], 120]);
    } }
    let Tool::Wire(h) = g.s.player.tool else { return };
    let spot = |e: crate::wires::End| g.end_at(e).map(|x| { let dir = match x.3 { Ok(i) => g.s.world.get(i).unwrap().dir, Err(n) => g.s.player.plans.ghosts[&n].dir }; knob(g, ui, (x.0, x.1, x.2, dir), h, e.2) });
    let here = g.end_here(h).filter(|_| g.s.player.aim_world);
    let to = here.and_then(spot);
    let mark = |cv: &mut Canvas, q: (f32, f32), c: C| { cv.line(q.0, q.1, q.0 + 0.1, q.1, 11.0, INK); cv.line(q.0, q.1, q.0 + 0.1, q.1, 7.0, c); };
    if let Some(a) = g.s.circuits.anchor.and_then(spot) {
        let fits = match (g.s.circuits.anchor, here) { (Some(a), Some(b)) => g.wire_fits(a, b, h), _ => true };
        let b = to.unwrap_or((ui.mouse.0 as f32, ui.mouse.1 as f32));
        hang(cv, a, b, u, w + 1.2, [20, 14, 10, 170]); hang(cv, a, b, u, w, if fits { hue(h) } else { rgb(0x8a8f94) }); mark(cv, a, hue(h));
    }
    if let Some(q) = to { mark(cv, q, WHITE); }
}

/// A soft light of any color.
fn glow(cv: &mut Canvas, x: f32, y: f32, r: f32, c: [u8; 3], k: f32) {
    for j in (y - r) as i32..=(y + r) as i32 { for i in (x - r) as i32..=(x + r) as i32 { let d = ((i as f32 - x).powi(2) + (j as f32 - y).powi(2)).sqrt() / r; if d < 1.0 { cv.dot(i, j, [c[0], c[1], c[2], ((1.0 - d).powi(2) * k * 255.0) as u8]); } } }
}
/// Lamps' lights, after night has fallen over the picture.
pub fn lights(cv: &mut Canvas, g: &Game, ui: &Ui, list: &[&Ent], dark: u32) {
    let u = ui.scale() as f32;
    for e in list.iter().filter(|e| g.p.ents[e.p as usize].kind == Kind::Lamp && matches!(e.status, Status::Working | Status::LowPower) && g.lit(e)) {
        let c = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2); let k = g.lamp_color(e);
        let (x, y) = (c.0 as f32, c.1 as f32 - 0.22 * u);
        glow(cv, x, y, 0.62 * u, k, 0.95); if dark > 20 { glow(cv, x, y, 3.4 * u, k, 0.28 * dark as f32 / 255.0); }
    }
}
/// What is drawn on wired buildings, panels, combinators and speakers, above everything solid.
pub fn above(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui, list: &[&Ent]) {
    let (p, z) = (&*g.p, ui.scale());
    let u = z as f32;
    if z < 12 { return; }
    let at = if g.s.player.aim_world { g.entity_under(g.s.player.aim.0, g.s.player.aim.1) } else { 0 };
    for e in list {
        let q = &p.ents[e.p as usize];
        let wired = g.wired(e.id);
        let c = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2);
        let (sx, sy) = ui.to_screen(g, e.x * T, e.y * T);
        match q.kind {
            Kind::Belt if wired => {
                // A cage over the belt, with a light that runs along it while it reads.
                let gold = rgb(0xe8b52c); let i = (u * 0.06) as i32;
                for (w, col) in [((u * 0.14).max(3.0), INK), ((u * 0.07).max(1.5), gold)] { for (a, b) in [((0.1, 0.1), (0.9, 0.1)), ((0.9, 0.1), (0.9, 0.9)), ((0.9, 0.9), (0.1, 0.9)), ((0.1, 0.9), (0.1, 0.1))] { let f = |q: (f32, f32)| (sx as f32 + q.0 * u, sy as f32 + (q.1 - 0.16) * u); let (a, b) = (f(a), f(b)); if e.dir % 2 == 0 && a.1 == b.1 || e.dir % 2 == 1 && a.0 == b.0 { cv.line(a.0, a.1, b.0, b.1, w, col); } } }
                let _ = i;
                if e.setup.circuit.as_ref().map_or(false, |c| c.has(Op::Contents)) { let t = (g.s.world.tick % 60) as f32 / 60.0; let k = 0.15 + 0.7 * if t < 0.5 { 2.0 * t } else { 2.0 - 2.0 * t }; let (x, y) = if e.dir % 2 == 0 { (sx as f32 + k * u, sy as f32 + 0.4 * u) } else { (sx as f32 + 0.5 * u, sy as f32 + (k - 0.1) * u) }; cv.line(x, y, x + 0.1, y, 0.14 * u, rgb(0xff3b2a)); }
            }
            Kind::Wall if wired => { let k = z / 3; cv.rect(c.0 - k / 2 - 1, c.1 - (u * 0.72) as i32 - 1, k + 2, k * 3 / 4 + 2, INK); cv.rect(c.0 - k / 2, c.1 - (u * 0.72) as i32, k, k * 3 / 4, rgb(0xe8b52c)); }
            Kind::Panel => if let Some((icon, text)) = g.shown(e) {
                let k = z * 5 / 8;
                if let Some(s) = icon { cv.rect(c.0 - k / 2 - 1, c.1 - (u * 0.62) as i32 - 1, k + 2, k + 2, [12, 20, 26, 235]); sign(cv, sp, p, s, c.0 - k / 2, c.1 - (u * 0.62) as i32, k); }
                let always = matches!(e.setup.circuit.as_deref().map(|c| &c.part), Some(Part::Panel(l)) if l.always);
                // Above it only the first line; all of it while the pointer is on it.
                let text = if at == e.id { &text[..] } else { text.lines().next().unwrap_or("") };
                if !text.is_empty() && (always || at == e.id) { bubble(cv, sp, p, text, c.0, c.1 - (u * 0.85) as i32); }
            },
            Kind::Combinator => if let Some(c0) = e.setup.circuit.as_deref().filter(|c| ui.alt || at == e.id || !matches!(c.part, Part::Constant { .. })) {
                let k = z * 7 / 16;
                let word = match &c0.part { Part::Arith(a) => a.sum.sign().to_string(), Part::Decide(d) => if d.when.len() > 1 { format!("{}…", d.when[0].cond.cmp.sign()) } else { d.when.first().map_or("", |w| w.cond.cmp.sign()).into() }, Part::Selector(s) => match s.mode { Select::Input => if s.rising { "▲" } else { "▼" }, Select::Count => "#", Select::Random => "?", Select::Stack => "≡", Select::Time => "◷" }.into(), _ => String::new() };
                if let Part::Constant { on, groups } = &c0.part {
                    let l: Vec<Sig> = groups.iter().filter(|g| g.on).flat_map(|g| g.rows.iter().flatten()).map(|r| r.0).take(4).collect();
                    let n = if l.len() < 2 { 1 } else { 2 }; let k = z * 3 / 4 / n;
                    for (i, s) in l.iter().enumerate() { let i = i as i32; sign(cv, sp, p, *s, c.0 - n * k / 2 + i % n * k, c.1 - (u * 0.3) as i32 - n * k / 2 + i / n * k, k); }
                    if !on { cv.text_o(c.0 - 10, c.1 - 8, "off", 11, BAD); }
                } else { let size = (k as u8).max(9); let tw = cv.text_width(&word, size, true); cv.rect(c.0 - tw / 2 - 3, c.1 - (u * 0.3) as i32 - size as i32 / 2 - 2, tw + 6, size as i32 + 5, [10, 26, 18, 230]); cv.text(c.0 - tw / 2, c.1 - (u * 0.3) as i32 - size as i32 / 2 - 2, &word, size, true, rgb(0x7dff9c)); }
            },
            Kind::Speaker => if let Some(s) = g.s.circuits.sounding.get(&e.id) { let age = (g.s.world.tick - s.1).min(40) as f32; if age < 40.0 && s.2 > 0 { cv.text_o(c.0 + 4 + (age * 0.3) as i32, c.1 - (u * 1.1) as i32 - age as i32, &format!("{} {}", if s.2 % 2 == 0 { "♪" } else { "♫" }, note(e, s.2)), 14, rgb(0xffe27a)); } },
            _ => {}
        }
    }
}
/// A line of text with pictures in it, in pieces that fit the width.
fn lines_of(cv: &mut Canvas, p: &Protos, t: &str, wide: i32) -> Vec<Vec<(crate::train_ui::Bit, i32)>> {
    use crate::train_ui::Bit as Piece;
    let mut out = vec![];
    for t in t.lines() {
        let (mut line, mut x) = (vec![], 0);
        for b in crate::train_ui::bits(p, t) {
            let words: Vec<Piece> = match b { Piece::Text(t) => t.split_inclusive(' ').map(|w| Piece::Text(w.into())).collect(), b => vec![b] };
            for b in words {
                let w = match &b { Piece::Text(t) => cv.text_width(t, 12, true), _ => 19 };
                if x + w > wide && x > 0 { out.push(std::mem::take(&mut line)); x = 0; }
                line.push((b, x)); x += w;
            }
        }
        out.push(line);
    }
    out
}
fn wide_of(cv: &mut Canvas, l: &[(crate::train_ui::Bit, i32)]) -> i32 { l.last().map_or(0, |(b, x)| x + match b { crate::train_ui::Bit::Text(t) => cv.text_width(t.trim_end(), 12, true), _ => 18 }) }
fn write(cv: &mut Canvas, sp: &mut Sprites, p: &Protos, l: &[(crate::train_ui::Bit, i32)], x: i32, y: i32) {
    for (b, dx) in l { match b { crate::train_ui::Bit::Text(t) => { cv.text_o(x + dx, y, t, 12, TEXT); } crate::train_ui::Bit::Sign(s) => sign(cv, sp, p, *s, x + dx, y, 18) } }
}
fn bubble(cv: &mut Canvas, sp: &mut Sprites, p: &Protos, t: &str, x: i32, y: i32) {
    let l = lines_of(cv, p, t, 270); let wide: Vec<i32> = l.iter().map(|l| wide_of(cv, l)).collect();
    let (w, h) = (wide.iter().copied().max().unwrap_or(0), l.len() as i32 * 19 + 5);
    cv.rect(x - w / 2 - 6, y - h - 1, w + 12, h + 2, INK); cv.rect(x - w / 2 - 5, y - h, w + 10, h, [24, 34, 42, 235]);
    for (i, l) in l.iter().enumerate() { write(cv, sp, p, l, x - wide[i] / 2, y - h + 2 + i as i32 * 19); }
}

/// What a speaker plays just now, in words: an ear for those who have none.
fn note(e: &Ent, n: i32) -> String { match e.setup.circuit.as_deref().map(|c| &c.part) { Some(Part::Speaker(k)) => { let i = k.instrument as usize % INSTRUMENTS.len(); crate::circuit_view::note_name(i, (n - 1).max(0) as usize) } _ => String::new() } }
/// What speakers raise an alert about, above the quickbar.
pub fn alerts(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let mut seen: Vec<(Option<Sig>, String, u32)> = vec![];
    for (_, i, t, _) in g.speaker_alerts() { match seen.iter_mut().find(|s| s.0 == i && s.1 == t) { Some(s) => s.2 += 1, None => seen.push((i, t, 1)) } }
    let y0 = ui.h - 2 * (S + 2) - 6 - if g.s.player.tool == Tool::None { 0 } else { 78 };
    for (k, (i, t, n)) in seen.iter().take(5).enumerate() {
        let t = if *n > 1 { format!("{t}  ({n} speakers)") } else { t.clone() }; let t = if t.is_empty() { "Speaker alert".to_string() } else { t };
        let tw = cv.text_width(&t, 13, true) + 38; let (x, y) = (ui.w / 2 - tw / 2, y0 - 34 - k as i32 * 30);
        cv.rect(x - 2, y - 2, tw + 4, 28, if g.s.world.tick / 30 % 2 == 0 { rgb(0xffb52e) } else { rgb(0x8a5a10) }); cv.rect(x, y, tw, 24, rgb(0x2a2418));
        sign(cv, sp, &g.p, i.unwrap_or(Sig::virt("alert")), x + 4, y + 2, 20); cv.text(x + 30, y + 3, &t, 13, true, rgb(0xffe9b0));
    }
}
/// Panels and alerts that are shown on the map; `at` says where a tile is on the screen.
pub fn map(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    if !g.layout.web.any { return; }
    let at = |e: &Ent| ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2);
    let mut put = |cv: &mut Canvas, e: &Ent, i: Option<Sig>, t: &str, c: C| { let (x, y) = at(e); if x < 0 || y < 0 || x > ui.w || y > ui.h { return; } cv.rect(x - 11, y - 11, 22, 22, c); cv.rect(x - 10, y - 10, 20, 20, rgb(0x1b2025)); sign(cv, sp, &g.p, i.unwrap_or(Sig::virt("info")), x - 8, y - 8, 16); if !t.is_empty() { let l = lines_of(cv, &g.p, t.lines().next().unwrap_or(""), 400); if let Some(l) = l.first() { write(cv, sp, &g.p, l, x + 14, y - 9); } } };
    for id in &g.layout.web.users { let Some(e) = g.s.world.get(*id) else { continue }; if let Some(Part::Panel(l)) = e.setup.circuit.as_deref().map(|c| &c.part) { if l.on_map { if let Some((i, t)) = g.shown(e) { put(cv, e, i, &t, ACCENT); } } } }
    for (id, i, t, on) in g.speaker_alerts() { if on { if let Some(e) = g.s.world.get(id) { put(cv, e, i.or(Some(Sig::virt("alert"))), &t, rgb(0xffb52e)); } } }
}

/// What the panel at the right says of the wires of what the pointer is over.
pub fn told(g: &Game, e: &Ent, lines: &mut Vec<(Option<Id>, String, C)>) {
    let p = &g.p;
    if let Some(c) = e.setup.circuit.as_deref() {
        if !c.note.is_empty() { lines.push((None, c.note.clone(), rgb(0xffe9b0))); }
        let k = p.ents[e.p as usize].kind;
        if c.enable && g.wired(e.id) { if let Some(t) = heeds(k) { lines.push((None, format!("{t} {}", c.cond.text(p)), TEXT)); } }
        if c.robots { lines.push((None, format!("If robots have {}", c.stock.text(p)), TEXT)); }
        match &c.part {
            Part::Arith(a) => lines.push((None, format!("{} {} {} gives {}", a.a.text(p), a.sum.sign(), a.b.text(p), a.out.map_or("nothing".into(), |s| s.name(p))), TEXT)),
            Part::Decide(d) => { for (i, w) in d.when.iter().take(4).enumerate() { lines.push((None, format!("{}{}", if i == 0 { "If " } else if w.or { "or " } else { "and " }, w.cond.text(p)), TEXT)); } }
            Part::Selector(s) => lines.push((None, Select::ALL.iter().find(|m| m.0 == s.mode).unwrap().1.into(), TEXT)), _ => {}
        }
    }
    let Some(at) = g.layout.web.at.get(&e.id) else { return };
    let two = two_sided(p, e.p);
    for (i, n) in at.iter().enumerate() {
        if *n < 0 { continue; }
        let s = &g.live.nets.get(*n as usize).cloned().unwrap_or_default();
        let c = hue(if i % 2 == 0 { Hue::Red } else { Hue::Green });
        lines.push((None, format!("{}{} network {}{}", if two { if i < 2 { "Input, " } else { "Output, " } } else { "" }, if i % 2 == 0 { "red" } else { "green" }, n + 1, if s.is_empty() { ": no signals" } else { "" }), c));
        let l = s.listed(p); let most = if two { 5 } else { 9 };
        for (k, v) in l.iter().take(most) { lines.push((k.item(), format!("{}  {v}", k.name(p)), TEXT)); }
        if l.len() > most { lines.push((None, format!("and {} more", l.len() - most), SOFT)); }
    }
}
