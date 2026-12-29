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

fn disc(cv: &mut Canvas, x: f32, y: f32, r: f32, c: C) { cv.line(x, y, x + 0.01, y, r * 2.0, c); }
fn ring(cv: &mut Canvas, x: f32, y: f32, r: f32, w: f32, c: C) { let n = 72; for i in 0..n { let (a, b) = (i as f32 / n as f32 * std::f32::consts::TAU, (i + 1) as f32 / n as f32 * std::f32::consts::TAU); cv.line(x + a.cos() * r, y + a.sin() * r, x + b.cos() * r, y + b.sin() * r, w, c); } }

/// What lies on the ground: acid, bodies and wreckage.
pub fn floor(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let u = ui.scale() as f32;
    let t = g.s.world.tick;
    let on = |x: i32, y: i32| { let (sx, sy) = ui.to_screen(g, x, y); if sx > -200 && sy > -200 && sx < ui.w + 200 && sy < ui.h + 200 && g.s.world.is_charted(x / T, y / T) { Some((sx as f32, sy as f32)) } else { None } };
    for o in &g.s.combat.pools { if let Some((x, y)) = on(o.x, o.y) {
        let r = o.r as f32 / T as f32 * u; let k = ((o.until - t).min(300) * 150 / 300) as u8;
        for i in 0..5 { let h = hash(9, o.x + i, o.y); let (a, b) = ((h % 100) as f32 / 100.0 - 0.5, (h / 100 % 100) as f32 / 100.0 - 0.5); disc(cv, x + a * r * 1.1, y + b * r * 0.8, r * (0.42 + (h / 10000 % 20) as f32 / 100.0), [126, 158, 40, k / 2 + 20]); }
        disc(cv, x, y, r * 0.35, [190, 214, 80, k / 2]);
    } }
    for (x, y, at, s) in &g.s.combat.shows {
        let Some((sx, sy)) = on(*x, *y) else { continue };
        let fade = (1500 - (t - at).min(1500)).min(300) as u32 * 255 / 300;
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
                let r = *w as f32 * 0.5 * u;
                disc(cv, sx, sy, r * 0.95, [24, 20, 18, (fade * 110 / 255) as u8]);
                for i in 0..4 + *w as i32 * 3 { let h = hash(23, x + i, *y); let (a, b) = (((h % 100) as f32 / 50.0 - 1.0) * r, ((h / 100 % 100) as f32 / 50.0 - 1.0) * r); let c = [rgb(0x6b655c), rgb(0x4a4642), rgb(0x8a7358)][(h / 10000 % 3) as usize]; let l = (0.08 + (h / 30000 % 12) as f32 / 100.0) * u; cv.line(sx + a, sy + b, sx + a + l, sy + b + l * 0.5, 0.09 * u, crate::gfx::a(c, fade as u8)); }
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

/// What flies and flashes, and how much health is left.
pub fn above(cv: &mut Canvas, g: &Game, ui: &Ui) {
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
        let c = p(k, high); if !seen(c) { continue; }
        let g0 = p(k, 0.0); disc(cv, g0.0, g0.1, 0.12 * u, [0, 0, 0, 70]);
        if s.by.is_none() { disc(cv, c.0, c.1, 0.14 * u, rgb(0x23271c)); disc(cv, c.0 - 0.02 * u, c.1 - 0.03 * u, 0.09 * u, rgb(0x5f6b3c)); continue; }
        for i in (0..5).rev() { let kk = (k - i as f32 * 0.035).max(0.0); let q = p(kk, 4.0 * kk * (1.0 - kk) * 1.6 * u); disc(cv, q.0, q.1, (0.2 - i as f32 * 0.03) * u, [150 + i * 8, 190, 50, 230 - i * 36]); }
        disc(cv, c.0 - 0.04 * u, c.1 - 0.05 * u, 0.07 * u, [232, 248, 160, 230]);
    }
    // Health, shown only where some is missing.
    let bar = |cv: &mut Canvas, cx: f32, top: f32, w: f32, now: i64, most: i64| { let w = w.max(12.0) as i32; let h = (z / 9).clamp(3, 6); let (x, y) = (cx as i32 - w / 2, top as i32); let k = (now * 100 / most.max(1)) as i32; cv.rect(x - 1, y - 1, w + 2, h + 2, rgb(0x14110f)); cv.rect(x, y, (w * k / 100).max(1), h, if k > 60 { rgb(0x4fc25a) } else if k > 30 { rgb(0xe0b036) } else { RED }); };
    if z >= 12 {
        for id in g.s.world.hurt.keys() { if let Some(e) = g.s.world.get(*id) { let c = at(e.cx2() * T / 2, e.cy2() * T / 2); if seen(c) && g.s.world.is_charted(e.x, e.y) { let m = g.max_health(e); if g.health(e) < m { bar(cv, c.0, c.1 + e.h as f32 * u / 2.0 - 0.16 * u, e.w as f32 * u * 0.8, g.health(e), m); } } } }
        for v in &g.s.combat.units { let q = &g.p.combat.units[v.kind as usize]; if v.health < q.health { let c = at(v.x, v.y); if seen(c) && g.s.world.is_charted(v.x / T, v.y / T) { bar(cv, c.0, c.1 + 0.42 * u * q.scale as f32 / 100.0, 0.7 * u * q.scale as f32 / 100.0, v.health.max(0), q.health); } } }
    }
    // Where a turret about to be built, or under the pointer, reaches.
    let r = g.p.combat.turret.range as f32 * u;
    if g.s.player.aim_world {
        if let Some((e, x, y, d)) = g.ghost() { if g.p.ents[e as usize].kind == Kind::Turret { let (w, h) = World::dims(&g.p, e, d); let c = at(x * T + w * T / 2, y * T + h * T / 2); ring(cv, c.0, c.1, r, 1.5, [255, 214, 120, 190]); } }
        else if let Some(e) = g.s.world.get(g.entity_under(g.s.player.aim.0, g.s.player.aim.1)) { if g.p.ents[e.p as usize].kind == Kind::Turret { let c = at(e.cx2() * T / 2, e.cy2() * T / 2); ring(cv, c.0, c.1, r, 1.5, [255, 214, 120, 190]); } }
        if g.s.player.hand.get().is_some() && g.s.player.hand.get() == g.p.combat.grenade_item {
            let (a, b) = (g.p.combat.grenade.range as f32 * u, g.p.combat.grenade.radius_x100 as f32 * u / 100.0); let c = at(g.s.player.aim.0, g.s.player.aim.1); let ok = g.dist_to(g.s.player.aim.0, g.s.player.aim.1) <= g.p.combat.grenade.range * T;
            ring(cv, ui.w as f32 / 2.0, ui.h as f32 / 2.0, a, 1.5, [255, 214, 120, 130]); ring(cv, c.0, c.1, b, 1.5, if ok { [255, 214, 120, 210] } else { [240, 90, 70, 210] });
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
pub fn map_color(k: Kind) -> Option<C> { Some(match k { Kind::Nest | Kind::Worm => rgb(0xff2a1e), Kind::Turret => rgb(0xd6b02a), Kind::Pad => rgb(0x60b2e8), Kind::Wall => rgb(0xd2dcd0), Kind::Radar => rgb(0x2f8fc0), _ => return None }) }
/// Creatures in sight of the player or a radar, bodies with things in them, and flashing alarms, as (tile, colour, size).
pub fn dots(g: &Game) -> Vec<((i32, i32), C, i32)> {
    let (px, py) = g.s.player.tile();
    let mut v = vec![];
    let radars: Vec<(i32, i32)> = g.guns.1.iter().filter_map(|i| g.s.world.get(*i)).filter(|e| g.p.ents[e.p as usize].kind == Kind::Radar && e.status == Status::Working).map(|e| (e.x, e.y)).collect();
    for u in &g.s.combat.units { let (x, y) = (u.x / T, u.y / T); let near = |a: i32, b: i32, d: i32| (a - x).abs() < d && (b - y).abs() < d; if g.s.world.is_charted(x, y) && (near(px, py, 80) || radars.iter().any(|r| near(r.0, r.1, 112))) { v.push(((x, y), rgb(0xff5a48), 2)); } }
    for c in &g.s.combat.corpses { v.push(((c.x / T, c.y / T), rgb(0xffffff), 5)); }
    let t = g.s.world.tick;
    for a in &g.s.combat.alarms { if t - a.2 < 600 && t / 20 % 2 == 0 { v.push(((a.0 / T, a.1 / T), if a.3 == Alarm::NoAmmo { rgb(0xffc832) } else { rgb(0xff3020) }, 7)); } }
    v
}

/// The gun rack beside the quickbar, the health bar and the alarms.
pub fn scene(g: &Game, ui: &Ui, v: &mut Vec<Elem>) {
    if g.p.combat.player.health == 0 { return; }
    const S: i32 = 40;
    let pl = &g.s.player;
    // To the right of the quickbars and the shortcut bar.
    let (x, y) = (ui.w / 2 + 10 * (S + 2) + 32, ui.h - 2 * (S + 2) - 6);
    v.push(Elem::Area { r: R::new(x - 6, y - 6, 3 * (S + 2) + 10, 2 * (S + 2) + 12), act: Act::Rack });
    for i in 0..3 {
        let r = |k: i32| R::new(x + i as i32 * (S + 2), y + k * (S + 2), S, S);
        v.push(Elem::Slot { r: r(0), item: pl.guns[i].get(), n: 0, act: Act::Gun(i), dim: false, mark: i == pl.gun && pl.guns[i].n > 0 });
        v.push(Elem::Slot { r: r(1), item: pl.ammo[i].get().or(pl.open_mag[i].get()), n: pl.ammo[i].n, act: Act::Ammo(i), dim: pl.ammo[i].n == 0, mark: false });
        if pl.open_mag[i].n > 0 { let most = g.p.combat.ammo_of[pl.open_mag[i].item as usize].map_or(10, |a| a.shots) as i32; v.push(Elem::Bar { r: R::new(r(1).x + 3, r(1).y + S - 5, S - 6, 3), k: pl.open_mag[i].n as i32 * 100 / most, c: rgb(0xe0b036) }); }
    }
    let (now, most) = g.player_health();
    if now < most { let k = (now * 100 / most) as i32; v.push(Elem::Bar { r: R::new(ui.w / 2 - 210, if pl.tool == crate::plans::Tool::None { y - 18 } else { y - 46 }, 420, 9), k, c: if k > 50 { rgb(0x4fc25a) } else if k > 25 { rgb(0xe0b036) } else { RED } }); }
    let t = g.s.world.tick;
    let mut row = 0;
    // Said once, for two minutes: from here on there will be attacks.
    if g.s.combat.reached_at.map_or(false, |k| t < k + 7200) && !g.s.combat.calm {
        v.push(Elem::Area { r: R::new(10, 32, 390, 26), act: Act::Alarm });
        v.push(Elem::Label { x: 42, y: 36, size: 13, bold: true, text: "Your smog has reached a nest: expect attacks".into(), c: rgb(0xffd75a) });
        row = 1;
    }
    for (a, one, many) in [(Alarm::Destroyed, "Building destroyed", "Buildings destroyed"), (Alarm::Attacked, "Building under attack", "Buildings under attack"), (Alarm::NoAmmo, "Turret out of ammunition", "Turrets out of ammunition")] {
        let n = g.s.combat.alarms.iter().filter(|x| x.3 == a && t - x.2 < 600).count();
        if n == 0 { continue; }
        v.push(Elem::Area { r: R::new(10, 32 + row * 30, 250, 26), act: Act::Alarm });
        v.push(Elem::Label { x: 42, y: 36 + row * 30, size: 13, bold: true, text: if n == 1 { one.into() } else { format!("{many}, {n} places") }, c: if a == Alarm::NoAmmo { rgb(0xffd75a) } else { rgb(0xffb4a4) } });
        row += 1;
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
    let p = &g.p;
    if let Some(crate::weapons::Foe::Unit(id)) = g.foe_under(x, y) {
        let u = g.s.combat.unit(id)?; let q = &p.combat.units[u.kind as usize];
        return Some((q.name.clone(), vec![(None, format!("Health {} of {}", (u.health.max(0) + 999) / 1000, q.health / 1000), TEXT)]));
    }
    if let Some(k) = g.corpse_under() {
        let mut v = vec![(None, "Hold right click to take what fits".to_string(), SOFT)];
        for s in g.s.combat.corpses[k].items.iter().take(10) { v.push((Some(s.item), format!("{} {}", s.n, p.items[s.item as usize].name.to_lowercase()), TEXT)); }
        return Some(("Your body".into(), v));
    }
    None
}
/// Lines about fighting for an entity's hover panel and window.
pub fn facts(g: &Game, e: &Ent, f: &mut Vec<String>) {
    let q = &g.p.ents[e.p as usize];
    let (now, most) = (g.health(e), g.max_health(e));
    if now < most || matches!(q.kind, Kind::Nest | Kind::Worm | Kind::Turret | Kind::Wall) { f.push(format!("Health {} of {}", (now + 999) / 1000, most / 1000)); }
    if q.kind == Kind::Turret {
        let c = &g.s.combat; let r = &g.p.combat.turret;
        if let Some(a) = e.held.get().or(e.slots[0].get()).and_then(|i| g.p.combat.ammo_of[i as usize]) { let d = a.damage * (100 + c.bullet_pct) / 100 * (100 + c.turret_pct) / 100; f.push(format!("Damage {}.{} a shot", d / 1000, d % 1000 / 100)); }
        f.push(format!("Range {}, {} shots a second", r.range, r.per_second * (100 + c.rate_pct) / 100));
        if e.held.n > 0 { f.push(format!("{} shots left in the open magazine", e.held.n)); }
    }
}
/// Trees in thick smog lose their leaves: how a tree at a place should be tinted.
pub fn withered(g: &Game, e: &Ent) -> Option<C> { let a = g.s.combat.areas.get((e.y / CHUNK * CHUNKS + e.x / CHUNK) as usize)?; if a.bare == 0 || a.trees == 0 { return None; } if hash(41, e.x, e.y) % (a.trees * 3) < a.bare { Some(rgb(0x6d5f50)) } else { None } }
