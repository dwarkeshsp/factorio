//! Drawing enemies and fighting, and the parts of the interface that belong to them: guns, health, alarms, smog on the map.
use crate::combat::*;
use crate::gfx::*;
use crate::pack::{self, Shade};
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::view::Sprites;
use crate::world::*;
use std::rc::Rc;

pub type Pic = Rc<(Sprite, Shade)>;
const RED: C = rgb(0xe0483c);

/// A picture made for a box `side` tiles wide, drawn so that its middle falls on the point it is put at.
fn centred(key: &str, side: f32, px: i32) -> Option<(Sprite, Shade)> {
    let mut s = pack::load(key, px)?;
    let h = (side * px as f32 / 2.0) as i32;
    s.0.ox -= h; s.0.oy -= h; s.1.ox -= h; s.1.oy -= h;
    Some(s)
}
fn tint(s: &mut Sprite, c: C, k: i32) { for p in s.px.iter_mut() { if p[3] > 0 { let a = p[3]; *p = mix(*p, c, k); p[3] = a; } } }
/// How wide the box around a creature's picture is, in tiles, and whether it was drawn at that size.
fn side(id: &str) -> (f32, bool) { match id { "medium-spitter" => (1.3, true), "big-spitter" | "big-biter" => (1.8, true), "behemoth-spitter" | "behemoth-biter" => (2.5, true), _ => (1.0, false) } }
/// The picture of a creature: `face` one of eight ways, `step` one of eight strides, or 8 for a dead one.
pub fn creature(q: &UnitP, face: u8, step: u8, z: i32) -> (Sprite, Shade) {
    let (w, own) = side(&q.id);
    let px = if own { z } else { (z * q.scale / 100).max(4) };
    if step == 8 {
        let size = q.id.split('-').next().unwrap();
        let mut s = centred(&format!("{size}-dead"), match size { "big" => 1.8, "behemoth" => 2.5, _ => 1.0 }, if size == "medium" { px.max(z * q.scale / 100) } else { px }).expect("dead creature");
        if q.look == "spitter" { tint(&mut s.0, rgb(0x8a9440), 25); }
        return s;
    }
    centred(&format!("{}/{face}/{}", q.id, if own { step & 6 } else { step }), w, px).or_else(|| centred(&format!("medium-biter/{face}/{step}"), 1.0, px)).expect("creature")
}
/// A worm: the same animal in four sizes and colours.
pub fn worm(q: &UnitP, tier: usize, face: u8, step: u8, z: i32) -> (Sprite, Shade) {
    let mut s = centred(&format!("worm/{face}/{step}"), 2.0, (z * [80, 100, 125, 150][tier.min(3)] / 100).max(4)).expect("worm");
    let _ = q;
    if tier > 0 { tint(&mut s.0, [0, 0xa8503a, 0x4a68b0, 0x4f9a48].map(rgb)[tier.min(3)], 34); }
    s
}
/// Everyone on foot but the player: how far down the map they stand, the picture and where it goes.
pub fn walkers(sp: &mut Sprites, g: &Game, ui: &Ui) -> Vec<(i32, Pic, i32, i32)> {
    let z = ui.scale();
    let mut v = vec![];
    for u in &g.s.combat.units {
        if !g.s.world.is_charted(u.x / T, u.y / T) { continue; }
        let (sx, sy) = ui.to_screen(g, u.x, u.y);
        if sx < -2 * z || sy < -2 * z || sx > ui.w + 2 * z || sy > ui.h + 3 * z { continue; }
        let q = &g.p.combat.units[u.kind as usize];
        let step = if u.walking { ((g.s.world.tick / 3 + u.id as u64) % 8) as u8 } else { (u.id % 8) as u8 };
        v.push((u.y, sp.creature(q, u.kind, u.face, step, z), sx, sy));
    }
    for id in &g.s.combat.worms {
        let Some(e) = g.s.world.get(*id) else { continue };
        let Some(k) = g.p.combat.worm_of[e.p as usize] else { continue };
        let (sx, sy) = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2);
        if sx < -3 * z || sy < -3 * z || sx > ui.w + 3 * z || sy > ui.h + 4 * z || !g.s.world.is_charted(e.x, e.y) { continue; }
        v.push((e.cy2() * T / 2, sp.worm(&g.p.combat.worms[k], k, e.phase.rem_euclid(8) as u8, ((g.s.world.tick / 12 + *id as u64) % 4) as u8, z), sx, sy));
    }
    v
}

pub fn fallen(z: i32) -> (Sprite, Shade) { centred("fallen", 1.0, z).expect("fallen character") }

pub fn disc(cv: &mut Canvas, x: f32, y: f32, r: f32, c: C) { cv.line(x, y, x + 0.01, y, r * 2.0, c); }
pub fn ring(cv: &mut Canvas, x: f32, y: f32, r: f32, w: f32, c: C) { let n = 72; for i in 0..n { let (a, b) = (i as f32 / n as f32 * std::f32::consts::TAU, (i + 1) as f32 / n as f32 * std::f32::consts::TAU); cv.line(x + a.cos() * r, y + a.sin() * r, x + b.cos() * r, y + b.sin() * r, w, c); } }

/// What lies on the ground: acid, bodies and wreckage.
pub fn floor(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let u = ui.scale() as f32;
    crate::ordnance_view::below(cv, g, ui);
    let t = g.s.world.tick;
    let on = |x: i32, y: i32| { let (sx, sy) = ui.to_screen(g, x, y); if sx > -200 && sy > -200 && sx < ui.w + 200 && sy < ui.h + 200 && g.s.world.is_charted(x / T, y / T) { Some((sx as f32, sy as f32)) } else { None } };
    for o in &g.s.combat.pools { if let Some((x, y)) = on(o.x, o.y) {
        let r = o.r as f32 / T as f32 * u; let k = ((o.until - t).min(300) * 150 / 300) as u8;
        for i in 0..5 { let h = hash(9, o.x + i, o.y); let (a, b) = ((h % 100) as f32 / 100.0 - 0.5, (h / 100 % 100) as f32 / 100.0 - 0.5); disc(cv, x + a * r * 1.1, y + b * r * 0.8, r * (0.42 + (h / 10000 % 20) as f32 / 100.0), [126, 158, 40, k / 2 + 20]); }
        disc(cv, x, y, r * 0.35, [190, 214, 80, k / 2]);
    } }
    let ruins: Vec<_> = g.s.combat.ruins.iter().map(|(k, w)| { let q = crate::plans::untile(*k); (q.0 * T + T / 2 * (*w as i32 % 2), q.1 * T + T / 2 * (*w as i32 % 2), t, Show::Wreck { w: *w }) }).collect();
    let c = &g.s.combat;
    for (life, (x, y, at, s)) in ruins.iter().map(|s| (1500, s)).chain(c.bodies.iter().map(|s| (crate::combat::LIES, s))).chain(c.shows.iter().map(|s| (1500, s))) {
        let Some((sx, sy)) = on(*x, *y) else { continue };
        let fade = (life - (t - at).min(life)).min(300) as u32 * 255 / 300;
        match s {
            Show::Body { unit, face } => {
                let q = &g.p.combat.units[*unit as usize]; let r = q.scale as f32 / 100.0 * u;
                disc(cv, sx, sy, r * 0.42, [96, 26, 22, (fade * 120 / 255) as u8]);
                for i in 0..3 { let h = hash(17, x + i, *y); disc(cv, sx + ((h % 100) as f32 / 100.0 - 0.5) * r * 1.3, sy + ((h / 100 % 100) as f32 / 100.0 - 0.5) * r, r * 0.1, [96, 26, 22, (fade * 120 / 255) as u8]); }
                let _ = face;
                let pic = sp.creature(q, *unit, 0, 8, ui.scale());
                cv.blit_a(&pic.0, sx as i32, sy as i32, fade, None);
            }
            Show::Wreck { w } => {
                // Soot in ragged patches, and bent plates and stumps lying in it.
                let r = *w as f32 * 0.5 * u;
                let part = |k: i32| { let h = hash(23, x + k, *y); (((h % 100) as f32 / 50.0 - 1.0), ((h / 100 % 100) as f32 / 50.0 - 1.0), h / 10_000) };
                for i in 0..5 + 3 * *w as i32 { let (a, b, h) = part(100 + i); disc(cv, sx + a * r * 0.7, sy + b * r * 0.6, r * 0.22 + (0.1 + (h % 10) as f32 / 50.0) * u, [26, 22, 19, (fade * 46 / 255) as u8]); }
                let dim = |c: C, k: u32| [c[0], c[1], c[2], (fade * k / 255) as u8];
                for i in 0..5 + *w as i32 * 4 {
                    let (a, b, h) = part(i);
                    let (px, py) = (sx + a * r * 0.85, sy + b * r * 0.75);
                    let c = [rgb(0x7d766b), rgb(0x57524c), rgb(0x8a6a48), rgb(0x3f3b37)][(h % 4) as usize];
                    let turn = (h / 7 % 16) as f32 / 16.0 * std::f32::consts::TAU; let (vx, vy) = (turn.cos(), turn.sin() * 0.7);
                    let (l, t) = ((0.09 + (h / 5 % 10) as f32 / 90.0) * u, (0.06 + (h / 11 % 5) as f32 / 60.0) * u);
                    cv.line(px - vx * l + 0.05 * u, py - vy * l + 0.06 * u, px + vx * l + 0.05 * u, py + vy * l + 0.06 * u, t * 1.15, dim(rgb(0x120f0d), 120));
                    cv.line(px - vx * l, py - vy * l, px + vx * l, py + vy * l, t, dim(c, 255));
                    cv.line(px - vx * l * 0.8, py - vy * l * 0.8 - t * 0.28, px + vx * l * 0.8, py + vy * l * 0.8 - t * 0.28, t * 0.3, dim(mix(c, rgb(0xffffff), 30), 200));
                }
            }
            _ => {}
        }
    }
    for c in &g.s.combat.corpses { if let Some((x, y)) = on(c.x, c.y) {
        disc(cv, x, y, 0.45 * u, [60, 16, 14, 110]);
        let pic = sp.fallen(ui.scale());
        cv.blit(&pic.0, x as i32, y as i32);
    } }
}

/// Which of the five ways, 0 to 4, a flamethrower turret's nozzle points; 2 is straight ahead.
pub fn sweep(e: &Ent) -> u8 { let k = (e.phase - 12 - 4 * e.dir as i32).rem_euclid(16); let k = if k > 8 { k - 16 } else { k }; (2 + k.signum() * if k.abs() > 2 { 2 } else { k.abs().min(1) }) as u8 }
/// Tenths of what is counted in thousandths, without a needless ".0".
pub fn tenths(v: i64) -> String { if v % 1000 < 100 { format!("{}", v / 1000) } else { format!("{}.{}", v / 1000, v % 1000 / 100) } }
/// A flickering fire standing on a point.
pub fn flame(cv: &mut Canvas, c: (f32, f32), u: f32, seed: i32, t: u64, size: f32) {
    disc(cv, c.0, c.1, 0.5 * size * u, [255, 110, 20, 60]);
    for i in 0..5 {
        let h = hash(53, seed, i); let age = ((t as u32 + h % 40) % 30) as f32 / 30.0;
        let x = c.0 + ((h % 100) as f32 / 100.0 - 0.5) * 0.7 * size * u; let y = c.1 + ((h / 100 % 100) as f32 / 100.0 - 0.5) * 0.4 * size * u - age * 0.75 * size * u;
        disc(cv, x, y, (0.24 - 0.17 * age) * size * u, [240, 100 - (50.0 * age) as u8, 20, (190.0 * (1.0 - age)) as u8]); disc(cv, x, y + 0.05 * u, (0.13 - 0.1 * age) * size * u, [255, 214, 110, (220.0 * (1.0 - age)) as u8]);
    }
}

/// What flies and flashes, and how much health is left.
pub fn above(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let z = ui.scale(); let u = z as f32; let t = g.s.world.tick;
    let at = |x: i32, y: i32| { let s = ui.to_screen(g, x, y); (s.0 as f32, s.1 as f32) };
    let seen = |p: (f32, f32)| p.0 > -300.0 && p.1 > -300.0 && p.0 < ui.w as f32 + 300.0 && p.1 < ui.h as f32 + 300.0;
    for (x, y, start, s) in &g.s.combat.shows {
        let (a, age) = (at(*x, *y), (t - start) as f32);
        if !seen(a) { continue; }
        match s {
            Show::Tracer { x: bx, y: by } => {
                let b = at(*bx, *by); let l = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt().max(1.0); let d = ((b.0 - a.0) / l, (b.1 - a.1) / l);
                let from = (a.0 + d.0 * 0.95 * u, a.1 + d.1 * 0.95 * u - 0.5 * u);
                if age < 2.0 { disc(cv, from.0, from.1, 0.2 * u, [255, 214, 110, 220]); disc(cv, from.0, from.1, 0.1 * u, [255, 250, 225, 255]); disc(cv, b.0, b.1, 0.09 * u, [255, 226, 140, 230]); }
                let k = (age / 4.0).min(0.7); cv.line(from.0 + (b.0 - from.0) * k, from.1 + (b.1 - from.1) * k, from.0 + (b.0 - from.0) * (k + 0.3), from.1 + (b.1 - from.1) * (k + 0.3), (0.05 * u).max(1.0), [255, 232, 150, 210]);
            }
            Show::Beam { x: bx, y: by } => {
                let b = at(*bx, *by); let k = 1.0 - age / 14.0; let from = (a.0, a.1 - 0.75 * u);
                cv.line(from.0, from.1, b.0, b.1, 0.2 * u, [255, 60, 40, (70.0 * k) as u8]); cv.line(from.0, from.1, b.0, b.1, (0.09 * u).max(1.0), [255, 90, 60, (220.0 * k) as u8]); cv.line(from.0, from.1, b.0, b.1, (0.03 * u).max(1.0), [255, 225, 205, (255.0 * k) as u8]);
                disc(cv, b.0, b.1, 0.16 * u, [255, 150, 110, (200.0 * k) as u8]);
            }
            Show::Burst { r } => {
                let r = *r as f32 / T as f32 * u; let k = age / 26.0; let f = 1.0 - k;
                disc(cv, a.0, a.1, r * (0.35 + 0.6 * k), [70, 62, 56, (130.0 * f) as u8]);
                if k < 0.5 { let q = 1.0 - 2.0 * k; disc(cv, a.0, a.1, r * (0.3 + 0.7 * k), [255, 140, 40, (210.0 * q) as u8]); disc(cv, a.0, a.1, r * (0.2 + 0.4 * k), [255, 232, 160, (240.0 * q) as u8]); }
            }
            Show::Bite => { let k = (255.0 * (1.0 - age / 8.0)) as u8; for i in -1..=1 { let o = i as f32 * 0.12 * u; cv.line(a.0 - 0.16 * u + o, a.1 - 0.2 * u, a.0 + 0.06 * u + o, a.1 + 0.16 * u, 0.05 * u, [250, 240, 220, k]); } }
            _ => {}
        }
    }
    for s in &g.s.combat.shots {
        let k = (t - s.start) as f32 / (s.land - s.start).max(1) as f32;
        let (a, b) = (at(s.from.0, s.from.1), at(s.to.0, s.to.1));
        let high = 4.0 * k * (1.0 - k) * 1.6 * u; let p = |k: f32, h: f32| (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k - h);
        if s.fuel > 0 {
            // A stream of burning oil, wider and redder towards its end.
            let high = 4.0 * k * (1.0 - k) * 1.1 * u + 0.7 * u * (1.0 - k); let c = p(k, high); if !seen(c) { continue; }
            let h = hash(61, s.start as i32, s.to.0); let j = ((h % 100) as f32 / 100.0 - 0.5) * 0.3 * k * u;
            disc(cv, c.0 + j, c.1 - j, (0.09 + 0.24 * k) * u, [236, 96, 22, 110]); disc(cv, c.0 + j, c.1 - j, (0.05 + 0.13 * k) * u, [255, 206, 96, 170]);
            continue;
        }
        let c = p(k, high); if !seen(c) { continue; }
        let g0 = p(k, 0.0); disc(cv, g0.0, g0.1, 0.12 * u, [0, 0, 0, 70]);
        if crate::ordnance_view::flying(cv, g, s, k, (a, b), c, u) { continue; }
        if s.by.is_none() { disc(cv, c.0, c.1, 0.14 * u, rgb(0x23271c)); disc(cv, c.0 - 0.02 * u, c.1 - 0.03 * u, 0.09 * u, rgb(0x5f6b3c)); continue; }
        for i in (0..5).rev() { let kk = (k - i as f32 * 0.035).max(0.0); let q = p(kk, 4.0 * kk * (1.0 - kk) * 1.6 * u); disc(cv, q.0, q.1, (0.2 - i as f32 * 0.03) * u, [150 + i * 8, 190, 50, 230 - i * 36]); }
        disc(cv, c.0 - 0.04 * u, c.1 - 0.05 * u, 0.07 * u, [232, 248, 160, 230]);
    }
    for f in &g.s.combat.fires { let c = at(f.x * T + T / 2, f.y * T + T / 2); if seen(c) && g.s.world.is_charted(f.x, f.y) { flame(cv, c, u, (f.x * 31 + f.y * 17) as i32, t, 0.55 + 0.45 * ((f.until - t).min(60) as f32 / 60.0) * (f.heat as f32 / 3000.0).min(1.3)); } }
    for v in &g.s.combat.units { if v.burning.0 > t { let c = at(v.x, v.y); if seen(c) && g.s.world.is_charted(v.x / T, v.y / T) { flame(cv, (c.0, c.1 - 0.1 * u), u, v.id as i32, t, 0.5 * g.p.combat.units[v.kind as usize].scale as f32 / 100.0); } } }
    crate::ordnance_view::over(cv, sp, g, ui);
    // Health, shown only where some is missing.
    let bar = |cv: &mut Canvas, cx: f32, top: f32, w: f32, now: i64, most: i64| { let w = w.max(12.0) as i32; let h = (z / 9).clamp(3, 6); let (x, y) = (cx as i32 - w / 2, top as i32); let k = (now * 100 / most.max(1)) as i32; cv.rect(x - 1, y - 1, w + 2, h + 2, rgb(0x14110f)); cv.rect(x, y, (w * k / 100).max(1), h, if k > 60 { rgb(0x4fc25a) } else if k > 30 { rgb(0xe0b036) } else { RED }); };
    if z >= 12 {
        for id in g.s.world.hurt.keys() { if let Some(e) = g.s.world.get(*id) { let c = at(e.cx2() * T / 2, e.cy2() * T / 2); if seen(c) && g.s.world.is_charted(e.x, e.y) { let m = g.max_health(e); if g.health(e) < m { bar(cv, c.0, c.1 + e.h as f32 * u / 2.0 - 0.16 * u, e.w as f32 * u * 0.8, g.health(e), m); } } } }
        for v in &g.s.combat.units { let q = &g.p.combat.units[v.kind as usize]; if v.health < q.health { let c = at(v.x, v.y); if seen(c) && g.s.world.is_charted(v.x / T, v.y / T) { bar(cv, c.0, c.1 + 0.42 * u * q.scale as f32 / 100.0, 0.7 * u * q.scale as f32 / 100.0, v.health.max(0), q.health); } } }
    }
    // Where a turret about to be built, or under the pointer, reaches.
    if g.s.player.aim_world {
        let c: C = [255, 214, 120, 190];
        let mut reach = |k: Kind, (x, y): (i32, i32), dir: u8| {
            let o = at(x, y); let rules = &g.p.combat;
            match k {
                Kind::Turret => ring(cv, o.0, o.1, rules.turret.range as f32 * u, 1.5, c), Kind::Laser => ring(cv, o.0, o.1, rules.laser.range as f32 * u, 1.5, c),
                Kind::Artillery => { ring(cv, o.0, o.1, rules.artillery.near as f32 * u, 1.5, c); } Kind::Mine => ring(cv, o.0, o.1, rules.mine.reach_x100 as f32 * u / 100.0, 1.5, c),
                Kind::Flame => {
                    let mid = (dir as f32 - 1.0) * std::f32::consts::FRAC_PI_2; let w = std::f32::consts::PI / 3.0; let (r0, r1) = (rules.flame.near as f32 * u, rules.flame.range as f32 * u);
                    let p = |a: f32, r: f32| (o.0 + a.cos() * r, o.1 + a.sin() * r);
                    for r in [r0, r1] { for i in 0..32 { let (a, b) = (p(mid - w + w * i as f32 / 16.0, r), p(mid - w + w * (i + 1) as f32 / 16.0, r)); cv.line(a.0, a.1, b.0, b.1, 1.5, c); } }
                    for s in [-w, w] { let (a, b) = (p(mid + s, r0), p(mid + s, r1)); cv.line(a.0, a.1, b.0, b.1, 1.5, c); }
                }
                _ => {}
            }
        };
        // With a turret in hand, those that stand show their reach too.
        if g.ghost().map_or(false, |k| crate::aims::chooses(g.p.ents[k.0 as usize].kind)) {
            let m = 40 * T;
            let (a, b) = (ui.to_world(g, (0, 0)), ui.to_world(g, (ui.w, ui.h)));
            for id in &g.guns.1 { if let Some(o) = g.s.world.get(*id) { let (x, y) = o.mid(); if x > a.0 - m && y > a.1 - m && x < b.0 + m && y < b.1 + m && g.s.world.is_charted(o.x, o.y) { reach(g.p.ents[o.p as usize].kind, (x, y), o.dir); } } }
        }
        if let Some((e, x, y, d)) = g.ghost() { let (w, h) = World::dims(&g.p, e, d); let k = g.p.ents[e as usize].kind; let n = if k == Kind::Mine { g.nudge() } else { (0, 0) }; reach(k, ((2 * x + w) * T / 2 + n.0 as i32, (2 * y + h) * T / 2 + n.1 as i32), d); }
        else if let Some(e) = g.s.world.get(g.entity_under(g.s.player.aim.0, g.s.player.aim.1)) { reach(g.p.ents[e.p as usize].kind, e.mid(), e.dir); }
        if let Some(c) = g.s.player.hand.get().and_then(|i| g.p.combat.capsule_of[i as usize].as_ref()) {
            let (a, b) = (c.range as f32 * u, c.radius_x100.max(50) as f32 * u / 100.0); let c2 = at(g.s.player.aim.0, g.s.player.aim.1); let ok = g.dist_to(g.s.player.aim.0, g.s.player.aim.1) <= c.range * T;
            ring(cv, ui.w as f32 / 2.0, ui.h as f32 / 2.0, a, 1.5, [255, 214, 120, 130]); ring(cv, c2.0, c2.1, b, 1.5, if ok { [255, 214, 120, 210] } else { [240, 90, 70, 210] });
        }
    }
    // The edges of the screen redden when the player has just been hurt.
    let pl = &g.s.player;
    if pl.harm > 0 && t < pl.hurt_at + 40 { let k = ((pl.hurt_at + 40 - t) * 110 / 40) as i32; for i in 0..14 { cv.frame(i * 4, i * 4, ui.w - i * 8, ui.h - i * 8, 4, [200, 30, 20, (k * (14 - i) / 14).max(0) as u8]); } }
    if let Some(back) = pl.down {
        cv.rect(0, 0, ui.w, ui.h, [30, 8, 6, 130]);
        for (y, s, size) in [(300, "You died".to_string(), 30u8), (344, format!("Back at the starting point in {} s", (back.saturating_sub(t) + 59) / 60), 16)] { let w = cv.text_width(&s, size, true); cv.text_o(ui.w / 2 - w / 2, y, &s, size, rgb(0xffe0d4)); }
    }
}

/// How pollution colours the map.
pub fn haze(g: &Game, x: i32, y: i32, c: C) -> C { let s = g.s.combat.smog(x, y) / UNIT; if s < 1 { c } else { mix(c, rgb(0xd8301c), (8 + isqrt(s * 4)).min(52) as i32) } }
pub fn map_color(k: Kind) -> Option<C> { Some(match k { Kind::Nest | Kind::Worm => rgb(0xff2a1e), Kind::Turret => rgb(0xd6b02a), Kind::Laser => rgb(0xe05a4a), Kind::Flame => rgb(0xe08a2a), Kind::Artillery => rgb(0xd68a2a), Kind::Gate => rgb(0x9aa89a), Kind::Mine => rgb(0xa8a04a), Kind::Pad => rgb(0x60b2e8), Kind::Wall => rgb(0xd2dcd0), Kind::Radar => rgb(0x2f8fc0), _ => return None }) }
/// Creatures in sight of the player or a radar, bodies with things in them, and flashing alarms, as (tile, colour, size).
pub fn dots(g: &Game) -> Vec<((i32, i32), C, i32)> {
    let mut v = crate::vehicle_view::dots(g);
    for u in &g.s.combat.units { let (x, y) = (u.x / T, u.y / T); if g.s.world.in_sight(x, y) { v.push(((x, y), rgb(0xff5a48), 2)); } }
    for c in &g.s.combat.corpses { v.push(((c.x / T, c.y / T), rgb(0xffffff), 5)); }
    v
}

/// The things in a body, beside the inventory.
pub fn body(g: &Game, at: (i32, i32), x: i32, y: i32, v: &mut Vec<Elem>) {
    let Some(c) = g.body_at(at).map(|k| &g.s.combat.corpses[k]) else { return };
    let h = (c.items.len() as i32 + 9) / 10 * (crate::ui::S + 1);
    panel(v, R::new(x, y, 432, h + 72), "Your body");
    for (i, s) in c.items.iter().enumerate() { let r = R::new(x + 11 + i as i32 % 10 * (crate::ui::S + 1), y + 40 + i as i32 / 10 * (crate::ui::S + 1), crate::ui::S, crate::ui::S); v.push(Elem::Slot { r, item: s.get(), n: s.n, act: Act::Body(i), dim: false, mark: false }); worn(g, v, r, s); }
    v.push(Elem::Label { x: x + 14, y: y + h + 48, size: 12, bold: false, text: "Shift+click moves a stack".into(), c: SOFT });
}

/// The gun rack beside the quickbar, the health bar and the alarms.
pub fn scene(g: &Game, ui: &Ui, v: &mut Vec<Elem>) {
    if g.p.combat.player.health == 0 { return; }
    const S: i32 = 40;
    let pl = &g.s.player;
    // To the right of the quickbars and the shortcut bar.
    let (x, y) = (ui.w / 2 + 10 * (S + 2) + 32, ui.h - 2 * (S + 2) - 6);
    v.push(Elem::Area { r: R::new(x - 6, y - 6, 4 * (S + 2) + 14, 2 * (S + 2) + 12), act: Act::Rack });
    let driving = crate::vehicle_view::rack(g, x, y, v);
    if !driving { v.push(Elem::Slot { r: R::new(x + 3 * (S + 2) + 4, y + (S + 2) / 2, S, S), item: pl.armor.get(), n: 0, act: Act::Armor, dim: false, mark: false }); }
    for i in 0..if driving { 0 } else { 3 } {
        let r = |k: i32| R::new(x + i as i32 * (S + 2), y + k * (S + 2), S, S);
        v.push(Elem::Slot { r: r(0), item: pl.guns[i].get(), n: 0, act: Act::Gun(i), dim: false, mark: i == pl.gun && pl.guns[i].n > 0 });
        v.push(Elem::Slot { r: r(1), item: pl.ammo[i].get().or(pl.open_mag[i].get()), n: pl.ammo[i].n, act: Act::Ammo(i), dim: pl.ammo[i].n == 0, mark: false });
        if pl.open_mag[i].n > 0 { let most = g.p.combat.ammo_of[pl.open_mag[i].item as usize].map_or(10, |a| a.shots) as i32; v.push(Elem::Bar { r: R::new(r(1).x + 3, r(1).y + S - 5, S - 6, 3), k: pl.open_mag[i].n as i32 * 100 / most, c: rgb(0xe0b036) }); }
    }
    // Robots that follow the player, counted above the rack.
    if let Some(item) = g.s.combat.helpers.iter().filter(|h| g.p.combat.helpers[h.kind as usize].follows).last().and_then(|h| (0..g.p.items.len()).find(|i| g.p.combat.capsule_of[*i].as_ref().map_or(false, |c| c.helper == g.p.combat.helpers[h.kind as usize].id))) {
        v.push(Elem::Slot { r: R::new(x + 3 * (S + 2) + 4, y - 2 * S - 20, S, S), item: Some(item as Id), n: g.followers() as u32, act: Act::Followers, dim: false, mark: false });
    }
    crate::vehicle_view::bars(g, ui.w / 2 - 210, if pl.tool == crate::plans::Tool::None { y - 18 } else { y - 46 }, v);
    let t = g.s.world.tick;
    let mut row = 0;
    // Said once, for two minutes: from here on there will be attacks.
    if g.s.combat.reached_at.map_or(false, |k| t < k + 7200) && !g.s.combat.calm {
        let (nx, ny) = g.s.combat.reached;
        let side = if (nx, ny) == (0, 0) { "" } else { heading(nx - pl.x / T, ny - pl.y / T) };
        v.push(Elem::Area { r: R::new(10, 32, if side.len() > 12 { 470 } else { 434 }, 26), act: Act::Alarm });
        v.push(Elem::Label { x: 42, y: 36, size: 13, bold: true, text: format!("Smog has reached a nest{side}: expect attacks"), c: rgb(0xffd75a) });
        row = 1;
    }
    let _ = row;
    ui.alert_row(g, v);
}
/// Which way something lies, in eight directions.
fn heading(dx: i32, dy: i32) -> &'static str {
    let (ax, ay) = (dx.abs(), dy.abs());
    match (if 5 * ax < 2 * ay { 0 } else { dx.signum() }, if 5 * ay < 2 * ax { 0 } else { dy.signum() }) {
        (0, -1) => " to the north", (1, -1) => " to the northeast", (1, 0) => " to the east", (1, 1) => " to the southeast",
        (0, 1) => " to the south", (-1, 1) => " to the southwest", (-1, 0) => " to the west", (-1, -1) => " to the northwest", _ => "",
    }
}
/// Backs for the areas `scene` adds, drawn before their contents.
pub fn backs(cv: &mut Canvas, g: &Game, e: &Elem) {
    let Elem::Area { r, act } = e else { return };
    match act {
        Act::Rack => { cv.rect(r.x, r.y, r.w, r.h, a(crate::hud::PANEL, 235)); cv.frame(r.x, r.y, r.w, r.h, 1, crate::hud::EDGE); }
        Act::Alarm => { cv.rect(r.x, r.y, r.w, r.h, [38, 14, 12, 225]); let c = if g.s.world.tick / 20 % 2 == 0 { RED } else { rgb(0x8a2a22) }; cv.rect(r.x, r.y, 26, r.h, c); cv.rect(r.x + 11, r.y + 5, 4, 10, rgb(0xffffff)); cv.rect(r.x + 11, r.y + 18, 4, 4, rgb(0xffffff)); }
        _ => {}
    }
}

/// Lines for the hover panel: a creature or a body under the pointer.
pub fn describe(g: &Game, x: i32, y: i32) -> Option<(String, Vec<(Option<Id>, String, C)>)> {
    if let Some(d) = crate::vehicle_view::describe(g, x, y) { return Some(d); }
    let p = &g.p;
    if let Some(crate::weapons::Foe::Unit(id)) = g.foe_under(x, y) {
        let u = g.s.combat.unit(id)?; let q = &p.combat.units[u.kind as usize];
        return Some((q.name.clone(), vec![(None, format!("Health {} of {}", (u.health.max(0) + 999) / 1000, q.health / 1000), TEXT)]));
    }
    if let Some(k) = g.corpse_under() {
        let mut v = vec![(None, "Click to open it, hold right click to take what fits".to_string(), SOFT)];
        for s in g.s.combat.corpses[k].items.iter().take(10) { v.push((Some(s.item), format!("{} {}", s.n, p.items[s.item as usize].name.to_lowercase()), TEXT)); }
        return Some(("Your body".into(), v));
    }
    None
}
/// Lines about fighting for an entity's hover panel and window.
pub fn facts(g: &Game, e: &Ent, f: &mut Vec<String>) {
    let q = &g.p.ents[e.p as usize];
    let (now, most) = (g.health(e), g.max_health(e));
    if now < most || matches!(q.kind, Kind::Nest | Kind::Worm | Kind::Turret | Kind::Laser | Kind::Flame | Kind::Wall | Kind::Gate | Kind::Mine | Kind::Artillery) { f.push(format!("Health {} of {}", (now + 999) / 1000, most / 1000)); }
    let c = &g.s.combat;
    if g.p.combat.smoke[e.p as usize] > 0 {
        let fx = g.fx(e.id); let k = (g.p.combat.smoke[e.p as usize] * 3600 / BEAT + UNIT / 2000) / (UNIT / 1000) * (100 + fx.power) / 100 * (100 + fx.pollution) / 100;
        f.push(format!("Smokes {}.{} a minute at work", k / 1000, k % 1000 / 100));
    }
    if q.kind == Kind::Laser {
        let r = &g.p.combat.laser; let d = r.damage * (100 + c.laser_pct) / 100;
        f.push(format!("Damage {}.{} a shot", d / 1000, d % 1000 / 100));
        f.push(format!("Range {}, {} shots a second", r.range, tenths(r.per_second * (100 + c.laser_rate_pct) / 100)));
        f.push(format!("Stored {} of {} kJ, {} a shot", e.energy / 1000, q.store / 1000, r.shot_kj));
    }
    if q.kind == Kind::Flame { let r = &g.p.combat.flame; f.push(format!("Range {} to {}, only ahead of it", r.near, r.range)); if c.fire_pct > 0 { f.push(format!("Fire damage +{}%", c.fire_pct)); } }
    if q.kind == Kind::Turret {
        let r = &g.p.combat.turret;
        if let Some(a) = e.held.get().or(e.slots[0].get()).and_then(|i| g.p.combat.ammo_of[i as usize]) { let d = a.damage * (100 + c.bullet_pct) / 100 * (100 + c.turret_pct) / 100; f.push(format!("Damage {}.{} a shot", d / 1000, d % 1000 / 100)); }
        f.push(format!("Range {}, {} shots a second", r.range, r.per_second * (100 + c.rate_pct) / 100));
        if e.held.n > 0 { f.push(format!("{} shots left in the open magazine", e.held.n)); }
    }
    crate::ordnance_view::facts(g, e, f);
}
/// Trees in thick smog lose their leaves: how a tree at a place should be tinted.
pub fn withered(g: &Game, e: &Ent) -> Option<C> { let a = g.s.combat.areas.get((e.y / CHUNK * CHUNKS + e.x / CHUNK) as usize)?; if a.bare == 0 || a.trees == 0 { return None; } if hash(41, e.x, e.y) % (a.trees * 3) < a.bare { Some(rgb(0x6d5f50)) } else { None } }
