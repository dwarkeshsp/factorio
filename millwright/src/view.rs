//! Turning the world and the interface into a frame.
use crate::art;
use crate::gfx::*;
use crate::layout::{self, is_belt};
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::world::*;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Default)]
pub struct Sprites { map: HashMap<(u16, u16, i32), Rc<Sprite>>, small_map: Option<(u64, Vec<C>)> }

const PANEL: C = rgb(0x262c33);
const PANEL_HI: C = rgb(0x323a43);
const EDGE: C = rgb(0x12161a);
const SLOT: C = rgb(0x3d4650);

impl Sprites {
    fn get(&mut self, k: (u16, u16, i32), f: impl FnOnce() -> Art) -> Rc<Sprite> { let px = k.2 as f32; self.map.entry(k).or_insert_with(|| Rc::new(f().render(px))).clone() }
    fn icon(&mut self, p: &Protos, i: Id, px: i32) -> Rc<Sprite> { self.get((0x8000 | i, 0, px), || art::icon(p, i)) }
}

fn ground(w: &World, x: i32, y: i32) -> C {
    if w.is_water(x, y) { let k = hash(9, x, y) % 6; return mix(rgb(0x2f6f93), rgb(0x3b80a4), k as i32 * 16); }
    let k = (hash(5, x / 3, y / 3) % 40 + hash(6, x, y) % 26) as i32;
    mix(rgb(0x6f7f4a), rgb(0x86834f), k)
}
fn ore_color(p: &Protos, i: Id) -> C { let c = p.items[i as usize].color; [c[0], c[1], c[2], 255] }

pub fn draw(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    if ui.open == Open::Map { map(cv, g, ui); } else { world(cv, sp, g, ui); }
    let scene = ui.scene(g);
    if ui.open != Open::Map { minimap(cv, sp, g); }
    interface(cv, sp, g, ui, &scene);
}

fn world(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let z = ui.scale();
    let (p, w) = (&*g.p, &g.s.world);
    let (x0, y0) = ui.to_world(g, (0, 0));
    let (x1, y1) = ui.to_world(g, (ui.w, ui.h));
    let (tx0, ty0, tx1, ty1) = (x0.div_euclid(T) - 1, y0.div_euclid(T) - 1, x1.div_euclid(T) + 1, y1.div_euclid(T) + 1);
    let at = |x: i32, y: i32| ui.to_screen(g, x * T, y * T);
    for y in ty0..=ty1 { for x in tx0..=tx1 {
        let (sx, sy) = at(x, y);
        if !w.is_charted(x, y) { cv.rect(sx, sy, z, z, rgb(0x0c0e10)); continue; }
        cv.rect(sx, sy, z, z, ground(w, x, y));
        let o = w.ore[World::ix(x, y).unwrap()];
        if o.n > 0 {
            let c = ore_color(p, o.item);
            if z < 12 { cv.rect(sx, sy, z, z, c); continue; }
            let blobs = if o.n > 600 { 5 } else if o.n > 200 { 4 } else if o.n > 60 { 3 } else { 2 };
            for k in 0..blobs { let h = hash(40 + k, x, y); let s = z * 3 / 10 + (h % 3) as i32 * z / 32; let (bx, by) = (sx + (h >> 4) as i32 % (z - s).max(1), sy + (h >> 12) as i32 % (z - s).max(1)); cv.rect(bx, by, s, s, mix(c, art::INK, 55)); cv.rect(bx, by, s - z / 16 - 1, s - z / 16 - 1, if k % 2 == 0 { c } else { mix(c, rgb(0xffffff), 20) }); }
        }
    } }
    let ph = (w.tick / 2 % 8) as u8;
    let seen = |e: &Ent| e.x <= tx1 + 1 && e.y <= ty1 + 1 && e.x + e.w >= tx0 - 1 && e.y + e.h >= ty0 - 1 && w.is_charted(e.x, e.y);
    let list: Vec<&Ent> = w.iter().filter(|e| seen(e)).collect();
    let belts: Vec<&&Ent> = list.iter().filter(|e| is_belt(p.ents[e.p as usize].kind)).collect();
    for e in &belts {
        let q = &p.ents[e.p as usize];
        let (sx, sy) = at(e.x, e.y);
        let fast = q.speed > 8;
        let fr = if fast { ((w.tick / 2) % 8) as u8 } else { ((w.tick / 4) % 8) as u8 };
        if q.kind == Kind::Belt { let b = layout::bend(w, p, e); let s = sp.get((1000 + fast as u16, e.dir as u16 | (b.map_or(7, |x| x as u16)) << 3 | (fr as u16) << 6, z), || art::belt(e.dir, b, fr, fast)); cv.blit(&s, sx, sy); }
        else if q.kind == Kind::Splitter { let s = sp.get((e.p, e.dir as u16, z), || art::entity(p, e.p, e.dir, 0, true, 0)); cv.blit(&s, sx, sy); }
        else { let s = sp.get((e.p, e.dir as u16 | (e.entrance as u16) << 3, z), || art::entity(p, e.p, e.dir, 0, e.entrance, 0)); cv.blit(&s, sx, sy); }
    }
    // Items on belts.
    let isz = (z * 7 / 16).max(3);
    for e in &belts {
        let q = &p.ents[e.p as usize];
        let b = layout::bend(w, p, e);
        for (t, tr) in e.tracks.iter().enumerate() {
            let (ox, oy) = layout::track_tile(p, e, t);
            let (sx, sy) = at(ox, oy);
            for l in 0..2 {
                let len = g.layout.link_ix.get(&(e.id, t)).map_or(T, |i| g.layout.links[*i].len[l]);
                for (item, pos) in &tr.lanes[l] {
                    if q.kind == Kind::Underground && ((e.entrance && *pos > T * 6 / 10) || (!e.entrance && *pos < T * 4 / 10)) { continue; }
                    let len = if q.kind == Kind::Underground { T } else { len };
                    let (fx, fy) = art::belt_point(e.dir, b, *pos as f32 / len as f32, if l == 0 { -0.23 } else { 0.23 });
                    if z < 12 { cv.rect(sx + (fx * z as f32) as i32 - 1, sy + (fy * z as f32) as i32 - 1, 2, 2, ore_color(p, *item)); continue; }
                    let s = sp.icon(p, *item, isz);
                    cv.blit(&s, sx + (fx * z as f32) as i32 - isz / 2, sy + (fy * z as f32) as i32 - isz / 2);
                }
            }
        }
    }
    for ((x, y), i) in w.ground.range((tx0, i32::MIN)..=(tx1, i32::MAX)) { if *y >= ty0 && *y <= ty1 { let (sx, sy) = at(*x, *y); let s = sp.icon(p, *i, isz.max(5)); cv.blit(&s, sx + z / 2 - isz / 2, sy + z / 2 - isz / 2); } }
    let person = |cv: &mut Canvas| {
        let (cx, cy) = (ui.w / 2, ui.h / 2);
        let u = z as f32;
        let step = if g.s.player.walking { ((w.tick / 6 % 2) as f32 - 0.5) * 0.14 * u } else { 0.0 };
        let (fx, fy) = (cx as f32, cy as f32);
        cv.line(fx - 0.24 * u, fy + 0.08 * u, fx + 0.24 * u, fy + 0.08 * u, 0.34 * u, [0, 0, 0, 90]);
        cv.line(fx - 0.11 * u, fy - 0.2 * u, fx - 0.11 * u, fy + 0.05 * u + step, 0.17 * u, rgb(0x2f3a4a));
        cv.line(fx + 0.11 * u, fy - 0.2 * u, fx + 0.11 * u, fy + 0.05 * u - step, 0.17 * u, rgb(0x2f3a4a));
        cv.line(fx, fy - 0.62 * u, fx, fy - 0.3 * u, 0.5 * u, rgb(0x14181c));
        cv.line(fx, fy - 0.62 * u, fx, fy - 0.3 * u, 0.42 * u, rgb(0x2fb3a0));
        cv.line(fx, fy - 0.98 * u, fx, fy - 0.96 * u, 0.42 * u, rgb(0x14181c));
        cv.line(fx, fy - 0.98 * u, fx, fy - 0.96 * u, 0.34 * u, rgb(0xf0c9a0));
    };
    // Everything solid, back to front, with the character in its place.
    let mut solid: Vec<&&Ent> = list.iter().filter(|e| !is_belt(p.ents[e.p as usize].kind)).collect();
    solid.sort_by_key(|e| (e.y + e.h, e.x));
    let mut drawn = false;
    for e in solid {
        if !drawn && (e.y + e.h) * T > g.s.player.y { person(cv); drawn = true; }
        let q = &p.ents[e.p as usize];
        let (sx, sy) = at(e.x, e.y);
        let on = e.status == Status::Working || e.status == Status::LowPower;
        let mask = match q.kind {
            Kind::Pipe => { let mut m = 0; for d in 0..4 { if let Some(o) = w.at(e.x + DX[d], e.y + DY[d]) { if layout::ports(p, o).iter().any(|t| (t.1, t.2) == (e.x + DX[d], e.y + DY[d]) && t.3 as usize == (d + 2) % 4) { m |= 1 << d; } } } m }
            Kind::Tree => (hash(3, e.x, e.y) % 4) as u8, _ => 0,
        };
        let fr = if on { ph } else { 0 };
        let s = sp.get((e.p, e.dir as u16 | (fr as u16) << 3 | (on as u16) << 6 | (mask as u16) << 7, z), || art::entity(p, e.p, e.dir, fr, on, mask));
        if q.kind == Kind::Tree { cv.blit(&s, sx - z / 5, sy - z / 3); } else { cv.blit(&s, sx, sy); }
    }
    if !drawn { person(cv); }
    // Inserter arms, over the machines they reach into.
    for e in &list {
        let q = &p.ents[e.p as usize];
        if q.kind != Kind::Inserter { continue; }
        let k = e.phase as f32 / (q.cycle as f32 / 2.0 * 1000.0);
        let base = [(0.0f32, -1.0f32), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)][e.dir as usize];
        let ang = (1.0 - k) * std::f32::consts::PI;
        let v = (base.0 * ang.cos() - base.1 * ang.sin(), base.0 * ang.sin() + base.1 * ang.cos());
        let (sx, sy) = at(e.x, e.y);
        let u = z as f32;
        let (cx, cy) = (sx as f32 + u / 2.0, sy as f32 + u / 2.0);
        let r = if q.range == 2 { 1.75 } else { 0.85 };
        let (hx, hy) = (cx + v.0 * r * u, cy + v.1 * r * u);
        cv.line(cx, cy, hx, hy, 0.2 * u, art::INK);
        cv.line(cx, cy, hx, hy, 0.12 * u, art::inserter_color(&q.id));
        let n = (-v.1 * 0.14 * u, v.0 * 0.14 * u);
        cv.line(hx - n.0, hy - n.1, hx + n.0, hy + n.1, 0.1 * u, rgb(0xc9d1d8));
        if e.held.n > 0 && z >= 12 { let s = sp.icon(p, e.held.item, isz); cv.blit(&s, hx as i32 - isz / 2, hy as i32 - isz / 2); }
    }
    // Wires hang between pole tops.
    for e in w.iter() {
        for o in &e.wires { if *o < e.id { let o = w.get(*o).unwrap(); let c = |k: &Ent| ui.to_screen(g, k.cx2() * T / 2, k.cy2() * T / 2); let (a0, b0) = (c(e), c(o)); if a0.0.max(b0.0) < 0 || a0.0.min(b0.0) > ui.w || a0.1.max(b0.1) < 0 || a0.1.min(b0.1) > ui.h { continue; } cv.line(a0.0 as f32, a0.1 as f32, b0.0 as f32, b0.1 as f32, (z as f32 / 20.0).max(1.0), [0xe0, 0x8a, 0x50, 200]); } }
    }
    // What each machine makes, and what is wrong with it.
    for e in &list {
        let q = &p.ents[e.p as usize];
        let c = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2);
        if ui.alt && z >= 12 && matches!(q.kind, Kind::Assembler | Kind::Furnace | Kind::Chest) {
            let show = match q.kind { Kind::Assembler => e.recipe.map(|r| p.recipes[r as usize].item), Kind::Furnace => e.out[0].get().or(if e.active { e.recipe.map(|r| p.recipes[r as usize].item) } else { None }), _ => e.slots.iter().filter(|s| s.n > 0).max_by_key(|s| s.n).map(|s| s.item) };
            if let Some(i) = show { let k = if q.kind == Kind::Assembler { z * 5 / 4 } else { z * 5 / 8 }; cv.rect(c.0 - k / 2 - 1, c.1 - k / 2 - 1, k + 2, k + 2, [20, 24, 28, 170]); let s = sp.icon(p, i, k); cv.blit(&s, c.0 - k / 2, c.1 - k / 2); }
        }
        if e.status.bad() && z >= 12 {
            let k = (z * 3 / 4).max(12);
            let (x, y) = (c.0 - k / 2, c.1 - k / 2);
            let fuel = e.status == Status::NoFuel;
            cv.rect(x - 2, y - 2, k + 4, k + 4, art::INK);
            cv.rect(x, y, k, k, if e.status == Status::LowPower { rgb(0xd9a52f) } else { rgb(0xd0453c) });
            let u = k as f32;
            let l = |cv: &mut Canvas, a0: f32, b0: f32, a1: f32, b1: f32, t: f32| cv.line(x as f32 + a0 * u, y as f32 + b0 * u, x as f32 + a1 * u, y as f32 + b1 * u, t * u, rgb(0xffffff));
            if fuel { l(cv, 0.5, 0.3, 0.5, 0.72, 0.3); l(cv, 0.5, 0.14, 0.5, 0.3, 0.12); }
            else if e.status == Status::NoResources { l(cv, 0.24, 0.24, 0.76, 0.76, 0.14); l(cv, 0.76, 0.24, 0.24, 0.76, 0.14); }
            else { l(cv, 0.6, 0.12, 0.36, 0.52, 0.12); l(cv, 0.36, 0.52, 0.64, 0.5, 0.12); l(cv, 0.64, 0.5, 0.4, 0.9, 0.12); }
        }
    }
    let over_world = g.s.player.aim_world;
    // The hand: an outline of what would be built.
    if let (Some((e, x, y, dir)), true) = (g.ghost(), over_world) {
        let q = &p.ents[e as usize];
        let bad = g.ghost_problem().is_some();
        let tint = if bad { rgb(0xff3a2a) } else { rgb(0x58f08a) };
        let (gw, gh) = World::dims(p, e, dir);
        let (sx, sy) = at(x, y);
        if q.kind == Kind::Drill { let (ax, ay, a0) = g.drill_area(e, x, y); let (qx, qy) = at(ax, ay); cv.rect(qx, qy, a0 * z, a0 * z, [90, 160, 255, 50]); cv.frame(qx, qy, a0 * z, a0 * z, 1, [150, 200, 255, 200]); }
        if q.kind == Kind::Pole { let n = q.supply * z; let (cx, cy) = (sx + gw * z / 2, sy + gh * z / 2); cv.rect(cx - n / 2, cy - n / 2, n, n, [90, 160, 255, 50]); cv.frame(cx - n / 2, cy - n / 2, n, n, 1, [150, 200, 255, 200]); }
        let s = if q.kind == Kind::Belt { sp.get((1000 + (q.speed > 8) as u16, dir as u16 | 7 << 3, z), || art::belt(dir, None, 0, q.speed > 8)) } else { let mask = if q.kind == Kind::Pipe { 15 } else { 0 }; sp.get((e, dir as u16 | (mask as u16) << 7 | 1 << 14, z), || art::entity(p, e, dir, 0, true, mask)) };
        cv.blit_a(&s, sx, sy, 190, Some(tint));
        cv.frame(sx, sy, gw * z, gh * z, 2, tint);
        if q.kind == Kind::Inserter { for (k, c) in [(-q.range, rgb(0x6fb7ff)), (q.range, rgb(0xffd75a))] { let (ix, iy) = at(x + DX[dir as usize] * k, y + DY[dir as usize] * k); cv.frame(ix + 3, iy + 3, z - 6, z - 6, 2, c); cv.text_o(ix + 5, iy + 3, if k < 0 { "from" } else { "to" }, (z / 3).clamp(8, 14) as u8, c); } }
        for (_, tx, ty, d) in layout::ports(p, &probe(e, x, y, dir)) { if q.kind != Kind::Pipe { let (ix, iy) = at(tx + DX[d as usize], ty + DY[d as usize]); cv.frame(ix + 4, iy + 4, z - 8, z - 8, 2, rgb(0x6fc7ff)); } }
        if q.kind == Kind::Drill { let (ox, oy) = g.drill_out(e, x, y, dir); let (ix, iy) = at(ox, oy); cv.frame(ix + 3, iy + 3, z - 6, z - 6, 2, rgb(0xffd75a)); }
        // Right after building, the pointer still rests on what was built: that needs no words.
        let just_built = w.at(x, y).map_or(false, |o| o.p == e && (o.x, o.y) == (x, y));
        if let (Some(why), false) = (g.ghost_problem(), just_built) { let tw = cv.text_width(why, 12, true); cv.text_o((sx + gw * z / 2 - tw / 2).max(4), sy + gh * z + 6, why, 12, rgb(0xff9a8c)); }
    } else if over_world {
        // Corners around whatever is under the pointer.
        let (wx, wy) = g.s.player.aim;
        let id = g.entity_under(wx, wy);
        let mark = |cv: &mut Canvas, x: i32, y: i32, ew: i32, eh: i32, c: C| { let (sx, sy) = at(x, y); let (pw, phh) = (ew * z, eh * z); let k = (z / 3).max(4); for (cx, cy, dx, dy) in [(sx, sy, 1, 1), (sx + pw, sy, -1, 1), (sx, sy + phh, 1, -1), (sx + pw, sy + phh, -1, -1)] { cv.rect(cx.min(cx + dx * k), cy.min(cy + dy * 2), k, 2, c); cv.rect(cx.min(cx + dx * 2), cy.min(cy + dy * k), 2, k, c); } };
        if let Some(e) = w.get(id) { mark(cv, e.x, e.y, e.w, e.h, if g.in_reach(id) { rgb(0xffe27a) } else { rgb(0xff7a6a) });
            let q = &p.ents[e.p as usize];
            if q.kind == Kind::Pole { let n = q.supply * z; let c = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2); cv.frame(c.0 - n / 2, c.1 - n / 2, n, n, 1, [150, 200, 255, 220]); }
            if q.kind == Kind::Inserter { for (k, c) in [(-q.range, rgb(0x6fb7ff)), (q.range, rgb(0xffd75a))] { let (ix, iy) = at(e.x + DX[e.dir as usize] * k, e.y + DY[e.dir as usize] * k); cv.frame(ix + 3, iy + 3, z - 6, z - 6, 2, c); } }
        } else { let (x, y) = (wx.div_euclid(T), wy.div_euclid(T)); if World::ix(x, y).map_or(false, |i| w.ore[i].n > 0) { let near = g.dist_to(x * T + T / 2, y * T + T / 2) * 10 <= p.character.resource_reach_x10 * T; mark(cv, x, y, 1, 1, if near { rgb(0xffe27a) } else { rgb(0xff7a6a) }); } }
    }
    if g.s.player.mining.is_some() { let k = (g.s.player.mine_prog * 60 / g.mine_need().max(1)) as i32; let (x, y) = (ui.w / 2 - 30, ui.h / 2 + z / 2 + 4); cv.rect(x - 1, y - 1, 62, 8, EDGE); cv.rect(x, y, k, 6, rgb(0xffe27a)); }
}
/// A stand-in for something not yet built, to ask where its pipes would join.
fn probe(p: Id, x: i32, y: i32, dir: u8) -> Ent { Ent { id: 0, p, x, y, w: 0, h: 0, dir, status: Status::Idle, energy: 0, energy_max: 0, fuel: Stack::default(), slots: vec![], out: vec![], recipe: None, prog: 0, active: false, tracks: vec![], toggle: [0; 2], entrance: true, pair: 0, phase: 0, held: Stack::default(), wires: vec![], cursor: 0, fl: [0; 2], steam: false } }

fn map_color(g: &Game, x: i32, y: i32) -> C {
    let w = &g.s.world;
    if !w.is_charted(x, y) { return rgb(0x0c0e10); }
    if let Some(e) = w.at(x, y) { return match g.p.ents[e.p as usize].kind { Kind::Tree => rgb(0x46683a), Kind::Rock => rgb(0x8d867a), k if is_belt(k) => rgb(0xe0c05a), Kind::Pipe | Kind::PipeGround => rgb(0x9fc3d8), Kind::Pole => rgb(0xf08a4a), _ => rgb(0x4fd0ff) }; }
    let o = w.ore[World::ix(x, y).unwrap()];
    if o.n > 0 { return ore_color(&g.p, o.item); }
    if w.is_water(x, y) { rgb(0x2f6f93) } else { rgb(0x77804d) }
}
fn minimap(cv: &mut Canvas, sp: &mut Sprites, g: &Game) {
    let (x, y, n) = (cv.w - 211, 9, 200);
    let (px, py) = g.s.player.tile();
    // Redrawn a few times a second; it covers 200 tiles each way at one pixel a tile.
    let key = g.s.world.tick / 20 * 1_000_003 + (px * 1000 + py) as u64;
    if sp.small_map.as_ref().map_or(true, |m| m.0 != key) { let mut v = Vec::with_capacity((n * n) as usize); for j in 0..n { for i in 0..n { v.push(map_color(g, px + i - n / 2, py + j - n / 2)); } } sp.small_map = Some((key, v)); }
    cv.rect(x - 3, y - 3, n + 6, n + 6, EDGE);
    let v = &sp.small_map.as_ref().unwrap().1;
    for j in 0..n { for i in 0..n { cv.dot(x + i, y + j, v[(j * n + i) as usize]); } }
    cv.rect(x + n / 2 - 2, y + n / 2 - 2, 5, 5, EDGE);
    cv.rect(x + n / 2 - 1, y + n / 2 - 1, 3, 3, rgb(0xffffff));
}
pub fn map_tile(g: &Game, ui: &Ui, m: (i32, i32)) -> (i32, i32) { let z = ui.map_zoom; ((g.s.player.x - ui.map_pan.0 + (m.0 - ui.w / 2) * T / z).div_euclid(T), (g.s.player.y - ui.map_pan.1 + (m.1 - ui.h / 2) * T / z).div_euclid(T)) }
fn map(cv: &mut Canvas, g: &Game, ui: &Ui) {
    for y in 0..ui.h { let mut last = ((i32::MIN, 0), rgb(0)); for x in 0..ui.w { let t = map_tile(g, ui, (x, y)); if t != last.0 { last = (t, map_color(g, t.0, t.1)); } cv.dot(x, y, last.1); } }
    let z = ui.map_zoom;
    let (cx, cy) = (ui.w / 2 + ui.map_pan.0 * z / T, ui.h / 2 + ui.map_pan.1 * z / T);
    cv.rect(cx - 5, cy - 5, 11, 11, EDGE); cv.rect(cx - 3, cy - 3, 7, 7, rgb(0xffffff));
    cv.text_o(cx + 9, cy - 8, "You", 12, TEXT);
    let t = map_tile(g, ui, ui.mouse);
    if g.s.world.is_charted(t.0, t.1) {
        let (px, py) = g.s.player.tile();
        let (dx, dy) = (t.0 - px, t.1 - py);
        let mut s = format!("{} {}, {} {}", dx.abs(), if dx < 0 { "west" } else { "east" }, dy.abs(), if dy < 0 { "north" } else { "south" });
        let o = g.s.world.ore[World::ix(t.0, t.1).unwrap()];
        if o.n > 0 {
            // Add up the whole field the pointer is on.
            let mut seen = std::collections::HashSet::new(); let mut todo = vec![t]; let mut sum = 0u64;
            while let Some((x, y)) = todo.pop() { if !g.s.world.is_charted(x, y) || !seen.insert((x, y)) { continue; } let q = g.s.world.ore[World::ix(x, y).unwrap()]; if q.n == 0 || q.item != o.item { continue; } sum += q.n as u64; for (a0, b0) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { todo.push((x + a0, y + b0)); } }
            s = format!("{}: {} in this field.  {}", g.p.items[o.item as usize].name, short(sum), s);
        }
        let tw = cv.text_width(&s, 13, true);
        let (x, y) = ((ui.mouse.0 + 16).min(ui.w - tw - 16), (ui.mouse.1 + 16).min(ui.h - 40));
        cv.rect(x - 6, y - 4, tw + 12, 26, a(PANEL, 235)); cv.text(x, y, &s, 13, true, TEXT);
    }
}
pub fn short(n: u64) -> String { if n >= 10_000_000 { format!("{}M", n / 1_000_000) } else if n >= 10_000 { format!("{}k", n / 1000) } else if n >= 1000 { format!("{}.{}k", n / 1000, n % 1000 / 100) } else { n.to_string() } }

fn interface(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui, scene: &[Elem]) {
    let p = &*g.p;
    // Research box and quickbar backs.
    for e in scene { if let Elem::Area { r, act } = e { if *act == Act::OpenTech || (*act == Act::Panel && r.y > 300) { cv.rect(r.x, r.y, r.w, r.h, a(PANEL, 235)); cv.frame(r.x, r.y, r.w, r.h, 1, EDGE); } } }
    hover_panel(cv, sp, g, ui);
    for (i, m) in g.messages.iter().rev().filter(|m| g.s.world.tick - m.1 < 300).take(5).enumerate() { cv.text_o(12, ui.h - 84 - i as i32 * 20, &m.0, 13, rgb(0xffe9b0)); }
    for e in scene {
        match e {
            Elem::Panel { r, title } => { cv.rect(r.x - 2, r.y - 2, r.w + 4, r.h + 4, EDGE); cv.rect(r.x, r.y, r.w, r.h, PANEL); cv.rect(r.x, r.y, r.w, 32, PANEL_HI); cv.rect(r.x, r.y + 32, r.w, 2, ACCENT); cv.text(r.x + 12, r.y + 7, title, 14, true, TEXT); }
            Elem::Label { x, y, size, bold, text, c } => { cv.text(*x, *y, text, *size, *bold, *c); }
            Elem::Slot { r, item, n, dim, mark, act } => {
                let hot = r.has(ui.mouse) && *act != Act::Panel;
                cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if hot { rgb(0x5a6a76) } else if *mark { rgb(0x2f6f68) } else { SLOT });
                if let Some(i) = item { let k = r.w - 8; let s = sp.icon(p, *i, k); cv.blit_a(&s, r.x + 4, r.y + 3, if *dim { 90 } else { 255 }, None); }
                if *n > 0 && item.is_some() { let t = short(*n as u64); let tw = cv.text_width(&t, 11, true); cv.text_o(r.x + r.w - tw - 3, r.y + r.h - 16, &t, 11, TEXT); }
            }
            Elem::Bar { r, k, c } => { cv.rect(r.x - 1, r.y - 1, r.w + 2, r.h + 2, EDGE); cv.rect(r.x, r.y, r.w, r.h, rgb(0x1a1f24)); cv.rect(r.x, r.y, r.w * k.clamp(&0, &100) / 100, r.h, *c); }
            Elem::Button { r, text, on, .. } => { let hot = r.has(ui.mouse); cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if !on { rgb(0x39424b) } else if hot { rgb(0x4fd0bd) } else { rgb(0x2b8a7d) }); let tw = cv.text_width(text, 12, true); cv.text(r.x + (r.w - tw) / 2, r.y + (r.h - 17) / 2, text, 12, true, TEXT); }
            Elem::Line { x0, y0, x1, y1, c } => { cv.line(*x0 as f32, *y0 as f32, *x1 as f32, *y1 as f32, 2.0, *c); }
            Elem::TechCard { r, t, sel } => {
                let tech = &p.techs[*t];
                let c = if g.s.research.done[*t] { rgb(0x2c5a43) } else if g.can_research(*t) || (tech.trigger.is_some() && tech.prereqs.iter().all(|q| g.s.research.done[*q])) { rgb(0x5a512c) } else { rgb(0x4a2f33) };
                cv.rect(r.x - 2, r.y - 2, r.w + 4, r.h + 4, if *sel { ACCENT } else { EDGE }); cv.rect(r.x, r.y, r.w, r.h, if r.has(ui.mouse) { mix(c, TEXT, 15) } else { c });
                let ic = tech.unlocks.first().or(tech.packs.last()).copied();
                if let Some(i) = ic { let s = sp.icon(p, i, 34); cv.blit(&s, r.x + 6, r.y + 30); }
                // Names that do not fit on one line go onto two.
                let (mut a0, mut b0) = (String::new(), String::new());
                for word in tech.name.split(' ') { if b0.is_empty() && cv.text_width(&format!("{a0} {word}"), 11, true) < r.w - 12 { if !a0.is_empty() { a0.push(' '); } a0 += word; } else { if !b0.is_empty() { b0.push(' '); } b0 += word; } }
                cv.text(r.x + 6, r.y + 2, &a0, 11, true, TEXT); cv.text(r.x + 6, r.y + 15, &b0, 11, true, TEXT);
                let st = if g.s.research.done[*t] { "Researched" } else if g.s.research.current == Some(*t) { "In progress" } else if tech.trigger.is_some() { "Make items" } else if g.can_research(*t) { "Available" } else { "Locked" };
                cv.text(r.x + 48, r.y + 48, st, 11, false, SOFT);
            }
            Elem::Area { .. } => {}
        }
    }
    // Tooltip for the slot under the pointer.
    let tip = scene.iter().rev().find_map(|e| match e { Elem::Slot { r, item: Some(i), act, .. } if r.has(ui.mouse) => Some((*i, *act)), _ => None });
    if let Some((i, act)) = tip { tooltip(cv, sp, g, ui, i, act); }
    // The pointer, with what is in the hand beside it.
    let (mx, my) = ui.mouse;
    if let Some(i) = g.s.player.hand.get() { let s = sp.icon(p, i, 28); cv.blit(&s, mx + 12, my + 12); let t = g.s.player.hand.n.to_string(); cv.text_o(mx + 30, my + 28, &t, 12, TEXT); }
    for (c, o) in [(EDGE, 1), (rgb(0xffffff), 0)] { for k in 0..14 { let len = if k < 11 { k * 7 / 10 + 1 } else { (13 - k).max(1) }; cv.rect(mx - o, my + k - o, len + 2 * o, 1 + 2 * o, c); } }
}

fn tooltip(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui, item: Id, act: Act) {
    let p = &*g.p;
    let it = &p.items[item as usize];
    let recipe = matches!(act, Act::Recipe(_) | Act::Pick(_) | Act::Panel | Act::Quick(_)).then(|| p.recipe_for(item)).flatten();
    let mut lines: Vec<(Option<Id>, String, C)> = vec![];
    if let Some(r) = recipe {
        let rec = &p.recipes[r];
        lines.push((None, format!("Takes {}.{} s{}", rec.ticks / 60, rec.ticks % 60 / 6, if rec.count > 1 { format!(", makes {}", rec.count) } else { String::new() }), SOFT));
        let have = g.stock();
        for (i, n) in &rec.ingr { let h = have[*i as usize]; lines.push((Some(*i), format!("{} x {}   (have {})", n, p.items[*i as usize].name, h), if h >= *n as i64 { TEXT } else { BAD })); }
        if rec.smelt { lines.push((None, "Smelted in a furnace".into(), SOFT)); }
    }
    if it.fuel_j > 0 { lines.push((None, format!("Fuel: {} MJ", it.fuel_j / 1_000_000), SOFT)); }
    if let Some(e) = it.place {
        let q = &p.ents[e as usize];
        lines.push((None, format!("Builds a {} by {} building", q.w, q.h), SOFT));
        let t = match q.kind {
            Kind::Drill => format!("Mines {}.{:02} ore a second from a {} by {} area", q.speed_pm / 1000, q.speed_pm % 1000 / 10, q.area, q.area), Kind::Inserter => format!("Moves {}.{:02} items a second, {} tile reach", 60 / q.cycle, 6000 / q.cycle % 100, q.range),
            Kind::Furnace | Kind::Assembler => format!("Crafting speed {}.{:02}", q.speed_pm / 1000, q.speed_pm % 1000 / 10), Kind::Belt | Kind::Splitter => format!("Carries {} items a second", q.speed * 15 / 8), Kind::Underground => format!("Runs up to {} tiles", q.range),
            Kind::Chest => format!("Holds {} stacks", q.slots), Kind::Pole => format!("Powers a {} by {} area, wire reach {}.{}", q.supply, q.supply, q.wire_x10 / 10, q.wire_x10 % 10), Kind::Engine => "Turns steam into 900 kW of electricity".into(),
            Kind::Boiler => "Burns fuel to turn water into steam for two engines".into(), Kind::Pump => "Stands on a shore and pumps water".into(), Kind::Lab => "Uses science packs to research".into(), Kind::PipeGround => format!("Runs up to {} tiles underground", q.range), _ => String::new(),
        };
        if !t.is_empty() { lines.push((None, t, SOFT)); }
        if q.power > 0 && q.kind != Kind::Engine { lines.push((None, format!("Uses {} kW {}", q.power * 60 / 1000, if q.burner { "of fuel" } else { "of electricity" }), SOFT)); }
    }
    let tw = lines.iter().map(|l| cv.text_width(&l.1, 12, false) + if l.0.is_some() { 26 } else { 0 }).max().unwrap_or(0).max(cv.text_width(&it.name, 14, true)) + 24;
    let th = 34 + lines.len() as i32 * 22;
    let (x, y) = (if ui.mouse.0 + 20 + tw > ui.w { ui.mouse.0 - tw - 12 } else { ui.mouse.0 + 20 }.max(4), (ui.mouse.1 + 14).min(ui.h - th - 4));
    cv.rect(x - 2, y - 2, tw + 4, th + 4, ACCENT); cv.rect(x, y, tw, th, rgb(0x1b2025));
    cv.text(x + 12, y + 6, &it.name, 14, true, TEXT);
    for (k, (ic, t, c)) in lines.iter().enumerate() { let yy = y + 30 + k as i32 * 22; let mut xx = x + 12; if let Some(i) = ic { let s = sp.icon(p, *i, 20); cv.blit(&s, xx, yy); xx += 26; } cv.text(xx, yy + 1, t, 12, false, *c); }
}

/// The panel at the right that describes what the pointer is over.
fn hover_panel(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    if !g.s.player.aim_world || ui.open == Open::Map { return; }
    let p = &*g.p;
    let (wx, wy) = g.s.player.aim;
    let (tx, ty) = (wx.div_euclid(T), wy.div_euclid(T));
    let mut lines: Vec<(Option<Id>, String, C)> = vec![];
    let title;
    if !g.s.world.is_charted(tx, ty) { return; }
    if let Some(e) = g.s.world.get(g.entity_under(wx, wy)) {
        let q = &p.ents[e.p as usize];
        title = q.name.clone();
        if !matches!(q.kind, Kind::Tree | Kind::Rock | Kind::Chest | Kind::Pole | Kind::Pipe | Kind::PipeGround) && !is_belt(q.kind) { lines.push((None, e.status.text().into(), if e.status.bad() { BAD } else if e.status == Status::Working { GOOD } else { SOFT })); }
        if let Some(r) = e.recipe { if q.kind == Kind::Assembler { let r = &p.recipes[r as usize]; lines.push((Some(r.item), format!("Makes {}", p.items[r.item as usize].name.to_lowercase()), TEXT)); } }
        let mut held: Vec<(Id, u32)> = vec![];
        for s in e.slots.iter().chain(&e.out) { if s.n > 0 { match held.iter_mut().find(|h| h.0 == s.item) { Some(h) => h.1 += s.n, None => held.push((s.item, s.n)) } } }
        for t in &e.tracks { for l in &t.lanes { for i in l { match held.iter_mut().find(|h| h.0 == i.0) { Some(h) => h.1 += 1, None => held.push((i.0, 1)) } } } }
        for (i, n) in held.iter().take(8) { lines.push((Some(*i), format!("{} {}", n, p.items[*i as usize].name.to_lowercase()), TEXT)); }
        if q.burner { lines.push(match e.fuel.get() { Some(i) => (Some(i), format!("{} as fuel", e.fuel.n), TEXT), None => (None, "No fuel in stock".into(), SOFT) }); }
        for f in ui.facts(g, e) { lines.push((None, f, SOFT)); }
        for (i, n) in &q.drops { lines.push((Some(*i), format!("Gives {} {}", n, p.items[*i as usize].name.to_lowercase()), TEXT)); }
    } else {
        let Some(i) = World::ix(tx, ty) else { return };
        let o = g.s.world.ore[i];
        if o.n == 0 { return; }
        title = p.items[o.item as usize].name.clone();
        lines.push((Some(o.item), format!("{} in this tile", o.n), TEXT));
    }
    let (x, y, w, h) = (ui.w - 214, 270, 206, 32 + lines.len() as i32 * 21);
    cv.rect(x, y, w, h, a(PANEL, 235)); cv.frame(x, y, w, h, 1, EDGE);
    cv.text(x + 10, y + 5, &title, 13, true, TEXT);
    for (k, (ic, t, c)) in lines.iter().enumerate() { let yy = y + 28 + k as i32 * 21; let mut xx = x + 10; if let Some(i) = ic { let s = sp.icon(p, *i, 18); cv.blit(&s, xx, yy); xx += 23; } cv.text(xx, yy, t, 11, false, *c); }
}
