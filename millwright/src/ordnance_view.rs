//! Drawing what is fired, thrown and set alight, the robots that fight, and what the interface says about weapons.
use crate::combat::*;
use crate::combat_view::{disc, flame, ring, tenths};
use crate::gfx::*;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::world::*;

/// "50 explosion", or "1000 physical and 100 explosion".
fn harms(h: &Harms, pct: i64) -> String { h.pct(pct).each().map(|(k, d)| format!("{} {}", tenths(d), NAMES[k as usize])).collect::<Vec<_>>().join(" and ") }
fn r100(v: i32) -> String { if v % 100 == 0 { format!("{}", v / 100) } else { format!("{}.{}", v / 100, v % 100 / 10) } }
/// What an item does in a fight.
pub fn about(g: &Game, item: Id) -> Vec<String> {
    let p = &*g.p;
    let mut v = vec![];
    if let Some(a) = p.combat.ammo_of[item as usize] {
        let pct = 100 + g.power(a.fits).0;
        let hit = harms(&a.hit, pct);
        v.push(match a.fits {
            Fits::Bullet => format!("{} shots of {hit} damage", a.shots), Fits::Shell => format!("{} shots of {} pellets, {hit} damage each", a.shots, a.pellets),
            Fits::Flame => format!("Burns for {}.{} s of holding the trigger", a.shots / 60, a.shots % 60 / 6), Fits::Artillery => "For artillery turrets and wagons".into(), _ => format!("{hit} damage to what it hits"),
        });
        if a.area.sum() > 0 { v.push(format!("{} damage within {} tiles", harms(&a.area, pct), r100(a.radius_x100))); }
        if a.pierce > 0 { v.push(format!("Flies on through what it kills, up to {} damage", a.pierce / 1000)); }
        if a.nuke { v.push("Lays waste to everything within 35 tiles, yourself included".into()); }
        if a.fits == Fits::Flame { let f = &p.combat.flame; v.push(format!("Sets fire to what it touches: {} damage a second", f.burn * pct / 100_000)); }
        v.push(match a.fits { Fits::Bullet => "For pistols, submachine guns, gun turrets and vehicles", Fits::Shell => "For shotguns", Fits::Rocket => "For rocket launchers", Fits::Flame => "For flamethrowers", Fits::Cannon => "For tanks", Fits::Artillery => return v }.into());
    }
    if let Some(q) = p.combat.gun_of[item as usize] {
        v.push(format!("Range {}, {} shots a second", q.range, tenths(q.per_second * (100 + g.power(q.fits).1) / 100)));
        if q.damage_pct != 100 { v.push(format!("{}% more damage", q.damage_pct - 100)); }
        if matches!(q.fits, Fits::Shell | Fits::Flame) { v.push("Shoots towards the pointer, and hits your own things too".into()); }
    }
    if let Some(c) = &p.combat.capsule_of[item as usize] {
        v.push(format!("Hold it and right-click to throw, up to {} tiles", c.range));
        if c.area.sum() > 0 { v.push(format!("{} damage to everything within {} tiles", harms(&c.area, 100 + g.s.combat.grenade_pct), r100(c.radius_x100))); }
        if c.splits > 0 { v.push(format!("Bursts into {} grenades over {} tiles", c.splits, r100(c.radius_x100))); }
        if c.cloud.sum() > 0 { v.push(format!("Poisons all that lives within {} tiles:", r100(c.radius_x100))); v.push(format!("{} damage a second for {} s, you included", c.cloud.sum() / 1000 * 60 / c.every as i64, c.ticks / 60)); }
        if c.slow_pct > 0 { v.push(format!("Slows creatures within {} tiles by {}% for {} s", r100(c.radius_x100), 100 - c.slow_pct, c.ticks / 60)); }
        if c.cliffs { v.push("Blows a gap in a cliff".into()); }
        if let Some(k) = p.combat.helper(&c.helper) {
            let h = &p.combat.helpers[k];
            v.push(format!("{} that {} for {} s", if c.helpers == 1 { "A robot".into() } else { format!("{} robots", c.helpers) }, match (h.follows, c.helpers) { (true, 1) => "follows you", (true, _) => "follow you", (false, _) => "hold their place" }, h.ticks / 60));
            v.push(format!("{} {} damage, range {}, {} shots a second", tenths(g.helper_damage(k)), NAMES[h.harm as usize], h.range, tenths(h.per_second)));
            if h.follows { v.push(format!("{} of {} followers with you", g.followers(), g.most_followers())); }
        }
    }
    v
}
/// Lines for the hover panel and window of gates, mines and artillery.
pub fn facts(g: &Game, e: &Ent, f: &mut Vec<String>) {
    match g.p.ents[e.p as usize].kind {
        Kind::Mine => { let r = &g.p.combat.mine; f.push(if g.armed(e) { "Armed and buried".into() } else { format!("Armed in {} s", (r.arms - e.prog + 59) / 60) }); f.push(format!("{} damage within {} tiles, none to your own things", harms(&r.area, 100 + g.bonus_of("mine_damage_pct")), r100(r.radius_x100))); }
        Kind::Gate => f.push(if e.phase >= crate::gates::OPEN { "Open".into() } else { "Opens for you and your vehicles".into() }),
        Kind::Artillery => { let (a, b) = g.artillery_range(); f.push(format!("Finds nests {} to {} tiles away", g.p.combat.artillery.near, a)); f.push(format!("By remote up to {b} tiles away")); f.push(format!("{} shells of {} at hand", e.slots[0].n, g.p.combat.artillery.holds)); }
        _ => {}
    }
}

/// A shell, rocket or capsule in the air. False if it is not one of these.
pub fn flying(cv: &mut Canvas, g: &Game, s: &Shot, k: f32, (a, b): ((f32, f32), (f32, f32)), c: (f32, f32), u: f32) -> bool {
    let Some(i) = s.what else { return false };
    let p = &g.p;
    let l = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt().max(1.0); let d = ((b.0 - a.0) / l, (b.1 - a.1) / l);
    let col = p.items[i as usize].color; let col: C = [col[0], col[1], col[2], 255];
    if let Some(q) = p.combat.ammo_of[i as usize] {
        let big = if q.fits == Fits::Artillery { 1.6 } else { 1.0 };
        let c = if q.fits == Fits::Artillery { c } else { (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k - 0.4 * u) };
        // Smoke, a flame, the body and its nose.
        for j in 1..7 { let f = j as f32; disc(cv, c.0 - d.0 * f * 0.24 * u, c.1 - d.1 * f * 0.24 * u, (0.05 + 0.025 * f) * u * big, [150, 146, 140, 150 - j as u8 * 20]); }
        if q.fits == Fits::Rocket { disc(cv, c.0 - d.0 * 0.26 * u, c.1 - d.1 * 0.26 * u, 0.12 * u, [255, 170, 60, 230]); }
        cv.line(c.0 - d.0 * 0.2 * u * big, c.1 - d.1 * 0.2 * u * big, c.0 + d.0 * 0.14 * u * big, c.1 + d.1 * 0.14 * u * big, 0.13 * u * big, rgb(0x4a4d48));
        cv.line(c.0 + d.0 * 0.1 * u * big, c.1 + d.1 * 0.1 * u * big, c.0 + d.0 * 0.24 * u * big, c.1 + d.1 * 0.24 * u * big, 0.1 * u * big, col);
    } else { disc(cv, c.0, c.1, 0.15 * u, rgb(0x20241f)); disc(cv, c.0, c.1, 0.11 * u, col); disc(cv, c.0 - 0.03 * u, c.1 - 0.04 * u, 0.04 * u, [255, 255, 255, 170]); }
    true
}

/// Marks left on the ground.
pub fn below(cv: &mut Canvas, g: &Game, ui: &Ui) {
    let u = ui.scale() as f32;
    for s in &g.s.combat.scars {
        let (x, y) = ui.to_screen(g, s.x, s.y);
        if x < -600 || y < -600 || x > ui.w + 600 || y > ui.h + 600 { continue; }
        for i in 0..26 { let h = hash(71, s.x + i, s.y); let (a, b) = ((h % 200) as f32 / 100.0 - 1.0, (h / 200 % 200) as f32 / 100.0 - 1.0); if a * a + b * b > 1.0 { continue; } disc(cv, x as f32 + a * 9.0 * u, y as f32 + b * 6.5 * u, (2.2 + (h / 40000 % 20) as f32 / 10.0) * u, [38, 34, 30, 70]); }
        disc(cv, x as f32, y as f32, 5.0 * u, [30, 27, 24, 90]);
    }
}

/// Everything in the air: robots, shells, clouds, fires in the trees, and marks for the artillery.
pub fn over(cv: &mut Canvas, sp: &mut crate::view::Sprites, g: &Game, ui: &Ui) {
    let u = ui.scale() as f32; let t = g.s.world.tick; let c = &g.s.combat;
    let at = |x: i32, y: i32| { let s = ui.to_screen(g, x, y); (s.0 as f32, s.1 as f32) };
    let seen = |p: (f32, f32), r: f32| p.0 > -r && p.1 > -r && p.0 < ui.w as f32 + r && p.1 < ui.h as f32 + r;
    for (id, b) in &c.blazes { let Some(e) = g.s.world.get(*id) else { continue }; let o = at(e.x * T + T / 2, e.y * T + T / 2); if !seen(o, 200.0) || !g.s.world.is_charted(e.x, e.y) { continue; } let k = ((t - b.since) as f32 / 120.0).min(1.0); flame(cv, (o.0, o.1 - 0.9 * u), u, *id as i32, t, 0.6 + 0.8 * k); flame(cv, (o.0, o.1 - 0.2 * u), u, *id as i32 + 7, t, 0.4 + 0.6 * k); }
    for s in &c.shells {
        let (x, y) = ((s.x / 256) as i32, (s.y / 256) as i32); let o = at(x, y); if !seen(o, 100.0) { continue; }
        let l = ((s.vx * s.vx + s.vy * s.vy) as f32).sqrt().max(1.0); let d = (s.vx as f32 / l, s.vy as f32 / l);
        cv.line(o.0 - d.0 * 1.3 * u, o.1 - d.1 * 1.3 * u - 0.4 * u, o.0, o.1 - 0.4 * u, 0.06 * u, [255, 220, 150, 130]);
        cv.line(o.0 - d.0 * 0.3 * u, o.1 - d.1 * 0.3 * u - 0.4 * u, o.0, o.1 - 0.4 * u, 0.14 * u, rgb(0xd8b04a));
    }
    for (x, y, start, s) in &c.shows {
        let (o, age) = (at(*x, *y), (t - start) as f32);
        if !seen(o, 1600.0) { continue; }
        match s {
            Show::Puff => { let k = age / 30.0; for i in 0..4 { let h = hash(5, *x + i, *y); disc(cv, o.0 + ((h % 100) as f32 / 100.0 - 0.5) * u * (0.4 + k), o.1 - 0.4 * u + ((h / 100 % 100) as f32 / 100.0 - 0.5) * u * (0.4 + k), (0.25 + 0.4 * k) * u, [196, 190, 180, (150.0 * (1.0 - k)) as u8]); } if age < 3.0 { disc(cv, o.0, o.1 - 0.4 * u, 0.4 * u, [255, 214, 110, 230]); } }
            Show::Muzzle { way } => { let a = *way as f32 / 64.0 * std::f32::consts::TAU; let k = age / 30.0; let m = (o.0 + a.cos() * 2.4 * u, o.1 + a.sin() * 2.0 * u - 1.2 * u); if age < 5.0 { disc(cv, m.0, m.1, 0.8 * u, [255, 214, 110, 230]); disc(cv, m.0, m.1, 0.4 * u, [255, 250, 225, 255]); } for i in 0..6 { let h = hash(6, *x + i, *start as i32); disc(cv, m.0 + ((h % 100) as f32 / 100.0 - 0.5) * u * (0.6 + 2.0 * k), m.1 + ((h / 100 % 100) as f32 / 100.0 - 0.5) * u * (0.6 + 2.0 * k), (0.4 + 0.7 * k) * u, [186, 180, 170, (150.0 * (1.0 - k)) as u8]); } }
            Show::Slime { r } => { let k = age / 60.0; let r = *r as f32 / T as f32 * u; disc(cv, o.0, o.1, r * (0.4 + 0.6 * k.min(0.5) * 2.0).min(1.0), [214, 196, 60, (90.0 * (1.0 - k)) as u8]); ring(cv, o.0, o.1, r, 2.0, [230, 214, 90, (200.0 * (1.0 - k)) as u8]); }
            Show::Spark { x: bx, y: by } => {
                let b = at(*bx, *by); let (mut px, mut py) = o; let n = 7; let f = (255.0 * (1.0 - age / 8.0)) as u8;
                for i in 1..=n { let h = hash(8, *start as i32 + i, *x); let k = i as f32 / n as f32; let j = if i == n { 0.0 } else { 0.35 * u }; let (qx, qy) = (o.0 + (b.0 - o.0) * k + ((h % 100) as f32 / 50.0 - 1.0) * j, o.1 + (b.1 - o.1) * k + ((h / 100 % 100) as f32 / 50.0 - 1.0) * j); cv.line(px, py, qx, qy, 0.12 * u, [120, 150, 255, f / 2]); cv.line(px, py, qx, qy, (0.04 * u).max(1.0), [230, 238, 255, f]); px = qx; py = qy; }
            }
            Show::Nuke => {
                // A flash, a ring running outwards, then a column of smoke with a cap on it.
                if age < 24.0 { cv.rect(0, 0, ui.w, ui.h, [255, 250, 230, (230.0 * (1.0 - age / 24.0)) as u8]); }
                let k = age / 240.0; let r = (age / 70.0).min(1.0) * 35.0 * u; if age < 90.0 { ring(cv, o.0, o.1, r, 0.8 * u, [255, 190, 90, (200.0 * (1.0 - age / 90.0)) as u8]); }
                let f = ((1.0 - k) * 1.6).min(1.0); let up = k.min(0.5) * 2.0 * 14.0 * u;
                for i in 0..7 { let h = hash(12, *x + i, *y); disc(cv, o.0 + ((h % 100) as f32 / 50.0 - 1.0) * u, o.1 - up * i as f32 / 7.0, (2.0 + k * 1.5) * u, [92, 82, 74, (190.0 * f) as u8]); }
                for i in 0..12 { let h = hash(13, *x + i, *y); let a = i as f32 / 12.0 * std::f32::consts::TAU; let w = (3.0 + 5.0 * k) * u; let hot = 1.0 - (k * 2.4).min(1.0); disc(cv, o.0 + a.cos() * w, o.1 - up + a.sin() * w * 0.5, (2.4 + 1.4 * k + (h % 10) as f32 / 10.0) * u, [(96.0 + 150.0 * hot) as u8, (84.0 + 60.0 * hot) as u8, (76.0 - 20.0 * hot) as u8, (210.0 * f) as u8]); }
            }
            _ => {}
        }
    }
    for o in &c.clouds {
        let m = at(o.x, o.y); let r = o.r as f32 / T as f32 * u; if !seen(m, r + 100.0) { continue; }
        let f = ((o.until - t).min(120) as f32 / 120.0) * ((t - o.start).min(30) as f32 / 30.0);
        for i in 0..34 { let h = hash(19, o.x + i, o.y); let a = (h % 628) as f32 / 100.0 + (t as f32 / 400.0) * if i % 2 == 0 { 1.0 } else { -1.0 }; let q = ((h / 700 % 100) as f32 / 100.0).sqrt() * 0.82; disc(cv, m.0 + a.cos() * q * r, m.1 + a.sin() * q * r, r * (0.2 + (h / 70000 % 10) as f32 / 60.0), [92, 170, 70, (34.0 * f) as u8]); }
    }
    let z = ui.scale();
    for h in &c.helpers {
        let o = at(h.x, h.y); if !seen(o, 100.0) { continue; }
        let col = [rgb(0x8f969c), rgb(0x3a8fd0), rgb(0xa04fc4)][(h.kind as usize).min(2)]; let bob = (((t + h.id as u64 * 13) % 80) as f32 / 80.0 * std::f32::consts::TAU).sin() * 0.05 * u; let y = o.1 - 0.9 * u + bob;
        disc(cv, o.0, o.1, 0.2 * u, [0, 0, 0, 70]);
        let q = &g.p.combat.helpers[h.kind as usize]; let id = ["defender", "distractor", "destroyer"][(h.kind as usize).min(2)];
        if let Some(s) = sp.flyer(110 + h.kind as Id, id, (t / 2 % 2) as u8, z) { cv.blit(&s.0, o.0 as i32 - z / 2, y as i32 - z / 2); } else {
        let spin = t as f32 * 0.9 + h.id as f32; for k in 0..3 { let a = spin + k as f32 * 2.094; cv.line(o.0, y - 0.16 * u, o.0 + a.cos() * 0.34 * u, y - 0.16 * u + a.sin() * 0.12 * u, 0.05 * u, [210, 214, 218, 130]); }
        disc(cv, o.0, y, 0.22 * u, rgb(0x23262a)); disc(cv, o.0, y, 0.18 * u, col); disc(cv, o.0 - 0.05 * u, y - 0.06 * u, 0.07 * u, [255, 255, 255, 90]);
        let (fx, fy) = [(0.0, -1.0), (0.7, -0.7), (1.0, 0.0), (0.7, 0.7), (0.0, 1.0), (-0.7, 0.7), (-1.0, 0.0), (-0.7, -0.7)][h.face as usize % 8]; cv.line(o.0 + fx * 0.1 * u, y + fy * 0.08 * u, o.0 + fx * 0.32 * u, y + fy * 0.24 * u, 0.07 * u, rgb(0x2c3034)); disc(cv, o.0 + fx * 0.12 * u, y + fy * 0.1 * u, 0.045 * u, rgb(0xff5038));
        }
        if h.health < q.health { let w = (0.6 * u) as i32; cv.rect(o.0 as i32 - w / 2, (o.1 - 0.4 * u) as i32, w, 3, rgb(0x14110f)); cv.rect(o.0 as i32 - w / 2, (o.1 - 0.4 * u) as i32, (w as i64 * h.health.max(0) / q.health) as i32, 3, rgb(0x4fc25a)); }
    }
    for f in &c.flares { let o = at(f.x, f.y); if seen(o, 200.0) { target(cv, o, u, t); } }
    if g.s.player.tool == crate::plans::Tool::Artillery && g.s.player.aim_world { let a = g.s.player.aim; let n = g.guns_for(a.0, a.1); let o = at(a.0, a.1); target(cv, o, u, t); let s = format!("{n} in range"); cv.text_o(o.0 as i32 + 42, o.1 as i32 + 14, &s, 13, if n > 0 { rgb(0xffe0a0) } else { rgb(0xff8a7a) }); }
}
/// The cross the remote leaves.
fn target(cv: &mut Canvas, o: (f32, f32), u: f32, t: u64) { let k = 0.8 + 0.2 * (t as f32 / 12.0).sin(); let c: C = [255, 90, 50, 220]; ring(cv, o.0, o.1, 0.9 * u * k, 2.0, c); for (a, b) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] { cv.line(o.0 + a * 0.5 * u, o.1 + b * 0.5 * u, o.0 + a * 1.3 * u, o.1 + b * 1.3 * u, 2.0, c); } }

/// Shells on their way and spots marked for them, on the big map, and how many guns reach the pointer.
pub fn map(cv: &mut Canvas, g: &Game, ui: &Ui) {
    let z = ui.map_zoom;
    let at = |x: i32, y: i32| ((ui.w / 2 + (((x - g.s.player.x + ui.map_pan.0) as i64 * z as i64).div_euclid(T as i64)) as i32) as f32, (ui.h / 2 + (((y - g.s.player.y + ui.map_pan.1) as i64 * z as i64).div_euclid(T as i64)) as i32) as f32);
    let c = &g.s.combat; let t = g.s.world.tick;
    for s in &c.scars { let o = at(s.x, s.y); disc(cv, o.0, o.1, 12.0 * z as f32, [40, 34, 30, 200]); }
    for s in c.shots.iter().filter(|s| s.what.is_some() && s.what == g.p.combat.shell_item) { let k = (t - s.start) as f32 / (s.land - s.start).max(1) as f32; let (a, b) = (at(s.from.0, s.from.1), at(s.to.0, s.to.1)); let o = (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k); cv.line(a.0, a.1, o.0, o.1, 1.0, [255, 190, 90, 110]); disc(cv, o.0, o.1, 3.0, rgb(0xffd070)); }
    for f in &c.flares { let o = at(f.x, f.y); target(cv, o, 9.0, t); }
    if g.s.player.tool == crate::plans::Tool::Artillery {
        let m = crate::view::map_tile(g, ui, ui.mouse); let n = g.guns_for(m.0 * T, m.1 * T);
        for b in g.big_guns() { let o = at(b.0, b.1); let r = g.artillery_range(); for q in [r.0, r.1, g.p.combat.artillery.near] { ring(cv, o.0, o.1, (q * z) as f32, 1.0, [255, 190, 90, 120]); } }
        target(cv, (ui.mouse.0 as f32, ui.mouse.1 as f32), 9.0, t);
        cv.text_o(ui.mouse.0 + 34, ui.mouse.1 + 14, &format!("{n} in range"), 13, if n > 0 { rgb(0xffe0a0) } else { rgb(0xff8a7a) });
    }
}
