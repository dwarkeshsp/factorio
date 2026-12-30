//! Drawing the world and the map.
use crate::art;
use crate::art::INK;
use crate::gfx::*;
use crate::ground;
use crate::hud::{interface, short, EDGE, PANEL};
use crate::combat_view;
use crate::heat;
use crate::layout::{self, is_belt};
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::world::*;
use std::collections::HashMap;
use crate::ground::Ground;
use crate::player::layout_free;
use crate::pack::{self, Shade};
use std::rc::Rc;

pub type Pic = Rc<(Sprite, Shade)>;
#[derive(Default)]
pub struct Sprites { preys: HashMap<(crate::aims::Prey, i32), Option<Rc<Sprite>>>, rigs: HashMap<(String, i32), Option<Pic>>, map: HashMap<(u16, u16, i32), Pic>, icons: HashMap<(Id, i32), Rc<Sprite>>, recipes: HashMap<(usize, i32), Rc<Sprite>>, belts: HashMap<(u16, i32), Rc<Sprite>>, people: HashMap<(u8, u8, i32), Pic>, ground: Ground, small_map: Option<(u64, Vec<C>)>, pub cars: HashMap<(String, [u8; 3], i32), Pic>, creatures: HashMap<(u8, u8, u8, i32), Pic>, pub rails: HashMap<(u8, u8, i32), Rc<Sprite>> }

impl Sprites {
    pub fn creature(&mut self, q: &crate::combat::UnitP, kind: u8, face: u8, step: u8, z: i32) -> Pic { self.creatures.entry((kind, face, step, z)).or_insert_with(|| Rc::new(crate::combat_view::creature(q, face, step, z))).clone() }
    pub fn worm(&mut self, q: &crate::combat::UnitP, tier: usize, face: u8, step: u8, z: i32) -> Pic { self.creatures.entry((100 + tier as u8, face, step, z)).or_insert_with(|| Rc::new(crate::combat_view::worm(q, tier, face, step, z))).clone() }
    pub fn fallen(&mut self, z: i32) -> Pic { self.creatures.entry((200, 0, 0, z)).or_insert_with(|| Rc::new(crate::combat_view::fallen(z))).clone() }
    /// A robot in the air; None until its picture is baked.
    pub fn flyer(&mut self, item: Id, id: &str, frame: u8, z: i32) -> Option<Pic> { if !pack::has(&format!("{id}/fly/0")) { return None; } Some(self.creatures.entry((210 + (item % 40) as u8, frame, 0, z)).or_insert_with(|| Rc::new(pack::load(&format!("{id}/fly/{frame}"), z).unwrap())).clone()) }
    pub fn icon(&mut self, p: &Protos, i: Id, px: i32) -> Rc<Sprite> { self.icons.entry((i, px)).or_insert_with(|| Rc::new(art::icon(p, i, px))).clone() }
    pub fn prey(&mut self, p: &Protos, q: crate::aims::Prey, px: i32) -> Option<Rc<Sprite>> { self.preys.entry((q, px)).or_insert_with(|| q.icon(p, px).map(Rc::new)).clone() }
    /// A recipe's picture: its product, marked so that recipes for the same thing can be told apart.
    pub fn recipe(&mut self, p: &Protos, r: usize, px: i32) -> Rc<Sprite> { self.recipes.entry((r, px)).or_insert_with(|| Rc::new(crate::windows::recipe_art(p, r, px))).clone() }
    pub fn entity(&mut self, p: &Protos, id: Id, pose: u8, frame: u8, on: bool, z: i32) -> Pic { self.map.entry((id, pose as u16 | (frame as u16) << 5 | (on as u16) << 10, z)).or_insert_with(|| Rc::new(art::entity(p, id, pose, frame, on, z))).clone() }
    pub fn belt(&mut self, dir: u8, bend: Option<u8>, frame: u8, tier: usize, part: u8, z: i32) -> Rc<Sprite> {
        self.belts.entry((dir as u16 | bend.map_or(7, |b| b as u16) << 2 | (frame as u16) << 5 | (tier as u16) << 9 | (part as u16) << 11, z)).or_insert_with(|| Rc::new(art::belt(dir, bend, frame, tier, part, z))).clone()
    }
    /// A picture made for a box `side` tiles wide, to be put at its middle; None until it is baked.
    pub fn rig(&mut self, key: String, side: f32, z: i32) -> Option<Pic> { self.rigs.entry((key, z)).or_insert_with_key(|k| pack::load(&k.0, z).map(|mut s| { let h = (side * z as f32 / 2.0) as i32; s.0.ox -= h; s.0.oy -= h; s.1.ox -= h; s.1.oy -= h; Rc::new(s) })).clone() }
    fn person(&mut self, face: u8, step: u8, z: i32) -> Pic { self.people.entry((face, step, z)).or_insert_with(|| Rc::new(pack::load(&if step > 7 { format!("person/{face}/idle") } else { format!("person/{face}/{step}") }, z).unwrap())).clone() }
}

/// How dark it is, 0 to 255.
pub fn darkness(tick: u64) -> u32 { ((1000 - daylight(tick)) * 255 / 1000) as u32 }
/// How high the wires hang on a pole, in tiles.
pub fn pole_top(id: &str) -> f32 { match id { "small-electric-pole" => 2.2, "medium-electric-pole" => 2.75, "big-electric-pole" => 4.5, _ => 2.0 } }

fn ore_color(p: &Protos, i: Id) -> C { if p.items[i as usize].id == "iron-ore" { return rgb(0xa3b2bc); } let c = p.items[i as usize].color; [c[0], c[1], c[2], 255] }

pub fn draw(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    if ui.more.chart { map(cv, sp, g, ui); crate::remote::chart(cv, g, ui); } else { world(cv, sp, g, ui); }
    let scene = ui.scene(g);
    if !ui.more.chart && ui.option(0) { minimap(cv, sp, g, ui); }
    interface(cv, sp, g, ui, &scene);
}

fn world(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let z = ui.scale();
    let (p, w) = (&*g.p, &g.s.world);
    let (x0, y0) = ui.to_world(g, (0, 0));
    let (x1, y1) = ui.to_world(g, (ui.w, ui.h));
    let (tx0, ty0, tx1, ty1) = (x0.div_euclid(T) - 1, y0.div_euclid(T) - 1, x1.div_euclid(T) + 1, y1.div_euclid(T) + 1);
    let at = |x: i32, y: i32| ui.to_screen(g, x * T, y * T);
    sp.ground.begin();
    for by in ty0.div_euclid(ground::B)..=ty1.div_euclid(ground::B) { for bx in tx0.div_euclid(ground::B)..=tx1.div_euclid(ground::B) {
        let (sx, sy) = at(bx * ground::B, by * ground::B);
        let n = ground::B * z;
        if sx >= ui.w || sy >= ui.h || sx + n <= 0 || sy + n <= 0 { continue; }
        // Discovery goes by areas of 32 tiles, so a block is seen whole or not at all.
        if !w.is_charted(bx * ground::B, by * ground::B) { cv.rect(sx, sy, n, n, rgb(0x0c0e10)); continue; }
        cv.blit(sp.ground.block(w, p, bx, by, z), sx, sy);
    } }
    if z >= 16 { for y in ty0..=ty1 { for x in tx0..=tx1 { if w.is_charted(x, y) && w.is_water(x, y) && w.is_water(x, y - 1) && w.is_water(x, y + 1) && w.is_water(x + 1, y) {
        // Glints that come and go on open water.
        let k = hash(31, x, y); if k % 3 != 0 { continue; }
        let t = ((w.tick + (k >> 6) as u64) % 160) as f32 / 160.0; let g = (t * std::f32::consts::PI).sin();
        let (sx, sy) = at(x, y); let u = z as f32; let (fx, fy) = (sx as f32 + ((k >> 3) % 10) as f32 * 0.08 * u + t * 0.2 * u, sy as f32 + ((k >> 12) % 10) as f32 * 0.09 * u);
        let l = (0.12 + ((k >> 20) % 5) as f32 * 0.05) * u; cv.line(fx, fy, fx + l, fy - 0.02 * u, 0.045 * u, [186, 214, 208, (g * 62.0) as u8]);
    } } } }
    crate::train_view::tracks(cv, sp, g, ui);
    crate::overlay::fish(cv, g, &|x, y| ui.to_screen(g, x, y), z, (tx0, ty0, tx1, ty1));
    let ph = (w.tick / 2 % 16) as u8;
    let list: Vec<&Ent> = w.within(tx0 - 5, ty0 - 2, tx1 + 1, ty1 + 6).into_iter().filter(|e| w.is_charted(e.x, e.y)).collect();
    let belts: Vec<&&Ent> = list.iter().filter(|e| is_belt(p.ents[e.p as usize].kind)).collect();
    for e in &belts {
        let q = &p.ents[e.p as usize];
        let b = layout::bend(w, p, e);
        // One picture for every 1/32 of a tile that things on the belt travel, so belt and cargo move as one.
        let fr = (w.tick * q.speed as u64 / 8 % 16) as u8;
        for t in 0..e.tracks.len() {
            let (ox, oy) = layout::track_tile(p, e, t);
            let (sx, sy) = at(ox, oy);
            let part = if q.kind == Kind::Underground { if e.entrance { 1 } else { 2 } } else { 0 };
            let s = sp.belt(e.dir, b, fr, art::tier(q.speed), part, z); cv.blit(&s, sx, sy);
        }
    }
    // Items on belts.
    let isz = (z / 2).max(3);
    for e in &belts {
        let q = &p.ents[e.p as usize];
        let b = layout::bend(w, p, e);
        for (t, tr) in e.tracks.iter().enumerate() {
            let (ox, oy) = layout::track_tile(p, e, t);
            let (sx, sy) = at(ox, oy);
            for l in 0..2 {
                let len = g.layout.link_ix.get(&(e.id, t)).map_or(T, |i| g.layout.links[i].len[l]);
                for (item, pos) in &tr.lanes[l] {
                    if q.kind == Kind::Underground && ((e.entrance && *pos > T * 6 / 10) || (!e.entrance && *pos < T * 4 / 10)) { continue; }
                    let len = if q.kind == Kind::Underground { T } else { len };
                    let (fx, fy) = art::belt_point(e.dir, b, *pos as f32 / len as f32, if l == 0 { -0.21 } else { 0.21 });
                    if z < 12 { cv.rect(sx + (fx * z as f32) as i32 - 1, sy + (fy * z as f32) as i32 - 1, 2, 2, ore_color(p, *item)); continue; }
                    let s = sp.icon(p, *item, isz);
                    cv.blit(&s, sx + (fx * z as f32) as i32 - isz / 2, sy + (fy * z as f32) as i32 - isz * 9 / 16);
                }
            }
        }
    }
    for ((x, y), i) in w.ground.range((tx0, i32::MIN)..=(tx1, i32::MAX)) { if *y >= ty0 && *y <= ty1 { let (sx, sy) = at(*x, *y); let k = isz.max(5); let s = sp.icon(p, *i, k); cv.blit(&s, sx + z / 2 - k / 2, sy + z / 2 - k / 2); } }
    combat_view::floor(cv, sp, g, ui);
    // Everything solid: first all the shadows, then back to front with the character in its place.
    let mut solid: Vec<(&&Ent, Pic)> = list.iter().filter(|e| !matches!(p.ents[e.p as usize].kind, Kind::Belt | Kind::Worm)).map(|e| {
        let q = &p.ents[e.p as usize];
        let on = if q.kind == Kind::Underground { e.entrance } else { e.status == Status::Working || e.status == Status::LowPower };
        let pose = match q.kind {
            Kind::Pipe => { let mut m = 0; for d in 0..4 { if let Some(o) = w.at(e.x + DX[d], e.y + DY[d]) { if layout::ports(p, o).iter().any(|t| (t.1, t.2) == (e.x + DX[d], e.y + DY[d]) && t.3 as usize == (d + 2) % 4) { m |= 1 << d; } } } m }
            Kind::Wall => (0..4).fold(0, |m, d| if w.at(e.x + DX[d], e.y + DY[d]).map_or(false, |o| o.p == e.p || p.ents[o.p as usize].kind == Kind::Gate && (o.dir % 2 == 0) == (d % 2 == 1)) { m | 1 << d } else { m }),
            Kind::HeatPipe => heat::joints(p, e).iter().fold(0, |m, (x, y, d)| { let to = (x + DX[*d as usize], y + DY[*d as usize], (d + 2) % 4); if w.at(to.0, to.1).map_or(false, |o| heat::joints(p, o).contains(&to)) { m | 1 << d } else { m } }),
            Kind::Cliff => crate::terrain::run(w, e) | (hash(3, e.x, e.y) % 2 * 16) as u8,
            // A reactor's lamp shows that it burns, the pipes around it whether they are hot.
            Kind::Reactor => (on != (g.degrees(e) >= heat::WORKS)) as u8,
            Kind::Tree => (hash(3, e.x, e.y) % if q.id == "tree" { 6 } else { 2 }) as u8, Kind::Rock => (hash(3, e.x, e.y) % 4) as u8, Kind::Chest if q.id == "crash-debris" => (hash(3, e.x, e.y) % 3) as u8, Kind::Silo => (e.phase >= Game::PARTS) as u8, Kind::Turret => e.phase as u8, Kind::Laser => ((e.phase + 1) / 2 % 8) as u8, Kind::Gate => e.dir % 2, Kind::Mine => g.armed(e) as u8, Kind::Artillery => (e.phase / 2 % 32) as u8, _ => if e.flip { e.dir + 4 } else { e.dir },
        };
        let frame = if q.kind == Kind::Flame { combat_view::sweep(e) } else if q.kind == Kind::Gate { (e.phase * 4 / crate::gates::OPEN).clamp(0, 4) as u8 } else if q.kind.guard() && q.kind != Kind::Laser && q.kind != Kind::Turret { 0 } else if on && q.kind != Kind::Laser { ph } else { 0 };
        let on = if q.kind == Kind::HeatPipe { g.degrees(e) >= heat::WORKS } else { on || q.kind.guard() || q.kind == Kind::Gate };
        (e, if q.kind == Kind::TrainStop { crate::train_view::stop_pic(sp, e, z) } else { sp.entity(p, e.p, pose, frame, on, z) })
    }).collect();
    solid.sort_by_key(|(e, _)| (e.y + e.h, e.x));
    let lies = |e: &Ent| { let (n, q) = (e.setup.nudge, at(e.x, e.y)); (q.0 + n.0 as i32 * z / T, q.1 + n.1 as i32 * z / T) };
    for (e, s) in &solid { let (sx, sy) = lies(e); cv.cast(&s.1, sx, sy); }
    // Assembling machines grow a pipe stub at each opening their recipe uses.
    let stubs = |cv: &mut Canvas, e: &Ent, north: bool| if p.ents[e.p as usize].kind == Kind::Assembler && layout_free(p, e.p) || p.ents[e.p as usize].kind == Kind::Drill && !e.fl.is_empty() { for (_, x, y, d) in layout::ports(p, e) { if (d == 0) == north { if let Some(s) = pack::load(&format!("nozzle/{d}/0"), z) { let (sx, sy) = at(x, y); cv.blit(&s.0, sx, sy); } } } };
    let u = z as f32;
    // Inserter arms in three dimensions: base, elbow and hand, as (x, y, height) in tiles from the base's middle.
    let arms: Vec<(&&Ent, [(f32, f32, f32); 3])> = list.iter().filter(|e| p.ents[e.p as usize].kind == Kind::Inserter).map(|e| {
        let q = &p.ents[e.p as usize];
        let k = e.phase as f32 / (q.cycle as f32 / 2.0 * 1000.0);
        let base = [(0.0f32, -1.0f32), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)][e.dir as usize];
        let ang = (1.0 - k) * std::f32::consts::PI;
        let v = (base.0 * ang.cos() - base.1 * ang.sin(), base.0 * ang.sin() + base.1 * ang.cos());
        let mid = (k * std::f32::consts::PI).sin();
        let r = q.range as f32 * (1.0 - 0.22 * mid);
        (e, [(0.0, 0.0, 0.42), (v.0 * r * 0.42, v.1 * r * 0.42, 0.95 + 0.12 * mid), (v.0 * r, v.1 * r, 0.42 + 0.3 * mid)])
    }).collect();
    for (e, j) in &arms { let (sx, sy) = at(e.x, e.y); let g = j.map(|q| (sx as f32 + (0.5 + q.0 + q.2 * art::SUN.0) * u, sy as f32 + (0.5 + q.1 + q.2 * art::SUN.1) * u)); for i in 0..2 { cv.cast_line(g[i].0, g[i].1, g[i + 1].0, g[i + 1].1, 0.13 * u, 110); } }
    let pic = sp.person(g.s.player.face % 8, if g.s.player.walking { (w.tick / 3 % 8) as u8 } else { 9 }, z);
    let step = if g.s.player.walking { (w.tick / 3 % 8).to_string() } else { "idle".into() };
    let (pic, half) = match crate::vehicle_view::suit(g) { "person" => (pic, z / 2), s => sp.rig(format!("{s}/{}/{step}", g.s.player.face % 8), 1.0, z).map_or((pic, z / 2), |s| (s, 0)) };
    let feet = ui.to_screen(g, g.s.player.x, g.s.player.y); let feet = (feet.0 - half, feet.1 - half);
    let mut walkers = combat_view::walkers(sp, g, ui);
    walkers.extend(crate::train_view::cars(sp, g, ui));
    walkers.append(&mut crate::vehicle_view::rollers(sp, g, ui));
    if g.s.player.down.is_none() && g.s.garage.riding.is_none() && !g.riding() { walkers.push((g.s.player.y, pic, feet.0, feet.1)); }
    walkers.sort_by_key(|k| k.0);
    for k in &walkers { cv.cast(&k.1 .1, k.2, k.3); }
    cv.settle();
    let mut next = 0;
    for (e, s) in &solid {
        while next < walkers.len() && (e.y + e.h) * T > walkers[next].0 + T / 4 { let k = &walkers[next]; cv.blit(&k.1 .0, k.2, k.3); next += 1; }
        let (sx, sy) = lies(e);
        stubs(cv, e, true);
        match if p.ents[e.p as usize].kind == Kind::Tree { combat_view::withered(g, e) } else { None } { Some(c) => cv.blit_a(&s.0, sx, sy, 255, Some(c)), None => cv.blit(&s.0, sx, sy) }
        stubs(cv, e, false);
    }
    for k in &walkers[next..] { cv.blit(&k.1 .0, k.2, k.3); }
    for (e, j) in &arms {
        let q = &p.ents[e.p as usize];
        let (sx, sy) = at(e.x, e.y);
        let s = j.map(|q| (sx as f32 + (0.5 + q.0) * u, sy as f32 + (0.5 + q.1 - q.2 * art::RISE) * u));
        let c = art::inserter_color(&q.id);
        if e.held.n > 0 && z >= 12 { let ic = sp.icon(p, e.held.item, isz); cv.blit(&ic, s[2].0 as i32 - isz / 2, (s[2].1 + 0.13 * u) as i32 - isz / 2); }
        for (i, wd) in [(1, 0.125), (0, 0.16)] {
            let (a0, b0) = (s[i], s[i + 1]);
            cv.line(a0.0, a0.1, b0.0, b0.1, (wd + 0.05) * u, [20, 18, 16, 235]);
            cv.line(a0.0, a0.1, b0.0, b0.1, wd * u, mix(c, INK, 22));
            cv.line(a0.0 - 0.02 * u, a0.1 - 0.03 * u, b0.0 - 0.02 * u, b0.1 - 0.03 * u, wd * 0.42 * u, mix(c, rgb(0xffffff), 26));
        }
        cv.line(s[1].0, s[1].1, s[1].0 + 0.01, s[1].1, 0.2 * u, rgb(0x2c2b29)); cv.line(s[1].0 - 0.02 * u, s[1].1 - 0.03 * u, s[1].0, s[1].1 - 0.03 * u, 0.09 * u, rgb(0x8d8b85));
        // The hand: a bar across the arm with two fingers hanging from it.
        let d = (j[2].0 - j[0].0, j[2].1 - j[0].1); let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(0.01); let n = (-d.1 / l * 0.15 * u, d.0 / l * 0.15 * u);
        let h = s[2];
        for k in [-1.0, 1.0] { cv.line(h.0 + n.0 * k, h.1 + n.1 * k, h.0 + n.0 * k * 0.8, h.1 + n.1 * k * 0.8 + 0.17 * u, 0.085 * u, rgb(0x24221f)); cv.line(h.0 + n.0 * k, h.1 + n.1 * k, h.0 + n.0 * k * 0.8, h.1 + n.1 * k * 0.8 + 0.15 * u, 0.045 * u, rgb(0xb4b2aa)); }
        cv.line(h.0 - n.0, h.1 - n.1, h.0 + n.0, h.1 + n.1, 0.12 * u, rgb(0x24221f)); cv.line(h.0 - n.0, h.1 - n.1, h.0 + n.0, h.1 + n.1, 0.06 * u, rgb(0x9a988f));
    }
    // Wires sag between pole tops.
    for e in w.iter() {
        for o in &e.wires { if *o < e.id { let o = w.get(*o).unwrap();
            let top = |k: &Ent| { let c = ui.to_screen(g, k.cx2() * T / 2, k.cy2() * T / 2); (c.0 as f32, c.1 as f32 - pole_top(&p.ents[k.p as usize].id) * art::RISE * u) };
            let (a0, b0) = (top(e), top(o));
            if a0.0.max(b0.0) < 0.0 || a0.0.min(b0.0) > ui.w as f32 || a0.1.max(b0.1) + 2.0 * u < 0.0 || a0.1.min(b0.1) > ui.h as f32 { continue; }
            let sag = ((a0.0 - b0.0).powi(2) + (a0.1 - b0.1).powi(2)).sqrt() * 0.07 + 0.08 * u;
            let mut last = a0;
            for i in 1..=12 { let t = i as f32 / 12.0; let q = (a0.0 + (b0.0 - a0.0) * t, a0.1 + (b0.1 - a0.1) * t + 4.0 * sag * t * (1.0 - t)); cv.line(last.0, last.1, q.0, q.1, (u / 22.0).max(1.0), rgb(0xb06a38)); last = q; }
        } }
    }
    crate::vehicle_view::spiders(cv, sp, g, ui);
    crate::circuit_draw::wires(cv, g, ui);
    crate::circuit_draw::above(cv, sp, g, ui, &list);
    crate::robot_view::flying(cv, sp, g, ui);
    let dark = crate::vehicle_view::dark(g, darkness(w.tick));
    if dark > 0 {
        // The player's lamp: a glow all around, and a beam the way they look.
        let mut lights = vec![];
        if g.s.player.down.is_none() && g.s.garage.pilot.is_none() && g.s.trains.pilot.is_none() {
            let (sx, sy) = ui.to_screen(g, g.s.player.x, g.s.player.y);
            let f = [(0.0, -1.0), (0.7, -0.7), (1.0, 0.0), (0.7, 0.7), (0.0, 1.0), (-0.7, 0.7), (-1.0, 0.0), (-0.7, -0.7)][g.s.player.face as usize % 8];
            for (d, r, k) in [(0.0, 6.0, 0.6), (4.0, 4.0, 0.6), (8.5, 5.5, 0.6)] { lights.push((sx as f32 + f.0 * d * u, sy as f32 + f.1 * d * u, r * u, k)); }
        }
        crate::vehicle_view::lights(g, ui, &mut lights);
        for e in &list { let q = &p.ents[e.p as usize]; let c = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2); let on = e.status == Status::Working || e.status == Status::LowPower;
            let l = match q.kind { Kind::Furnace | Kind::Boiler => (3.2, 0.6), Kind::Lab => (3.6, 0.5), Kind::Reactor => (5.0, 0.8), Kind::Exchanger => (2.6, 0.5), Kind::HeatPipe => (1.3, 0.45), Kind::Lamp => (6.5, 0.95), Kind::Assembler | Kind::Drill | Kind::Pumpjack | Kind::Silo => (2.6, 0.22), _ => continue };
            if on || q.kind == Kind::HeatPipe && g.degrees(e) >= heat::WORKS { lights.push((c.0 as f32, c.1 as f32, l.0 * u, l.1)); } }
        // Uranium ore glows by itself.
        for y in ty0..=ty1 { for x in tx0..=tx1 { if (x + y) % 2 == 0 { if let Some(i) = World::ix(x, y) { if w.ore[i].n > 0 && w.ore[i].item == p.uranium && w.grid[i] == 0 { let (sx, sy) = at(x, y); lights.push(((sx + z / 2) as f32, (sy + z / 2) as f32, 1.5 * u, 0.4)); } } } } }
        crate::train_view::beams(g, ui, &mut lights);
        cv.night(dark, &lights);
    }
    crate::train_view::above(cv, sp, g, ui);
    crate::circuit_draw::lights(cv, g, ui, &list, dark);
    // What each machine makes, and what is wrong with it.
    for e in &list {
        let q = &p.ents[e.p as usize];
        let c = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2);
        if ui.alt && z >= 12 && matches!(q.kind, Kind::Assembler | Kind::Furnace | Kind::Chest | Kind::Pad) {
            let show = match q.kind { Kind::Assembler => e.recipe.map(|r| p.recipes[r as usize].item), Kind::Furnace => e.out[0].get().or(if e.active { e.recipe.map(|r| p.recipes[r as usize].item) } else { None }), _ if !e.setup.asks.is_empty() || !e.setup.filters.is_empty() => None, _ => e.slots.iter().filter(|s| s.n > 0).max_by_key(|s| s.n).map(|s| s.item) };
            if let Some(i) = show { let k = if q.kind == Kind::Assembler { z * 5 / 4 } else { z * 5 / 8 }; let made = e.recipe.filter(|_| q.kind == Kind::Assembler); cv.rect(c.0 - k / 2 - 1, c.1 - k / 2 - 1, k + 2, k + 2, [20, 24, 28, 170]); let s = match made { Some(r) => sp.recipe(p, r as usize, k), None => sp.icon(p, i, k) }; cv.blit(&s, c.0 - k / 2, c.1 - k / 2); }
        }
        // A flamethrower turret without oil is as useless as a gun turret without bullets.
        let dry = q.kind == Kind::Flame && e.status == Status::NoFluid;
        if ui.alt && z >= 12 && matches!(q.kind, Kind::Assembler | Kind::Pumpjack) { signs(cv, sp, p, e, &at, z); }
        if (e.status.bad() || dry) && z >= 12 {
            let k = (z * 3 / 4).max(12);
            let (x, y) = (c.0 - k / 2, c.1 - k / 2);
            let fuel = e.status == Status::NoFuel || dry;
            cv.rect(x - 2, y - 2, k + 4, k + 4, art::INK);
            cv.rect(x, y, k, k, if e.status == Status::LowPower { rgb(0xd9a52f) } else { rgb(0xd0453c) });
            let u = k as f32;
            let l = |cv: &mut Canvas, a0: f32, b0: f32, a1: f32, b1: f32, t: f32| cv.line(x as f32 + a0 * u, y as f32 + b0 * u, x as f32 + a1 * u, y as f32 + b1 * u, t * u, rgb(0xffffff));
            if fuel { l(cv, 0.5, 0.3, 0.5, 0.72, 0.3); l(cv, 0.5, 0.14, 0.5, 0.3, 0.12); }
            else if e.status == Status::NoAmmo { for a in [0.24, 0.5, 0.76] { l(cv, a, 0.42, a, 0.78, 0.17); l(cv, a, 0.2, a, 0.42, 0.09); } }
            else if matches!(e.status, Status::NoResources | Status::WrongFluid) { l(cv, 0.24, 0.24, 0.76, 0.76, 0.14); l(cv, 0.76, 0.24, 0.24, 0.76, 0.14); }
            else { l(cv, 0.6, 0.12, 0.36, 0.52, 0.12); l(cv, 0.36, 0.52, 0.64, 0.5, 0.12); l(cv, 0.64, 0.5, 0.4, 0.9, 0.12); }
        }
    }
    // A rocket on its way up, gathering speed, in front of every sign and lit by its own fire.
    for e in list.iter().filter(|e| p.ents[e.p as usize].kind == Kind::Silo && e.cursor > Game::READY) {
        let t = Game::TURN.saturating_sub(e.cursor) as f32 / 60.0;
        let (sx, sy) = at(e.x + 3, e.y + 3);
        if let Some(s) = pack::load("rocket", z) { cv.blit(&s.0, sx, sy - (t * t * 0.14 * u) as i32); }
    }
    crate::robot_view::ground(cv, g, ui);
    crate::remote::fog(cv, g, ui);
    // Trains are seen everywhere.
    if ui.afar() { for k in crate::train_view::cars(sp, g, ui) { let q = ui.to_world(g, (k.2, k.3)); if !g.s.world.in_sight(q.0.div_euclid(T), q.1.div_euclid(T)) { cv.blit(&k.1 .0, k.2, k.3); } } }
    crate::overlay::plans(cv, sp, g, ui);
    combat_view::above(cv, sp, g, ui);
    crate::vehicle_view::over(cv, sp, g, ui);
    let over_world = g.s.player.aim_world && g.s.player.down.is_none();
    // The hand: an outline of what would be built.
    if let (Some((e, x, y, dir)), true) = (g.ghost(), over_world) {
        let q = &p.ents[e as usize];
        let bad = g.ghost_problem().is_some();
        let tint = if bad { rgb(0xff3a2a) } else { rgb(0x58f08a) };
        let (gw, gh) = World::dims(p, e, dir);
        let (sx, sy) = at(x, y);
        let (sx, sy) = if q.kind == Kind::Mine { let n = g.nudge(); (sx + n.0 as i32 * z / T, sy + n.1 as i32 * z / T) } else { (sx, sy) };
        if q.kind == Kind::Drill { let (ax, ay, a0) = g.drill_area(e, x, y); let (qx, qy) = at(ax, ay); cv.rect(qx, qy, a0 * z, a0 * z, [90, 160, 255, 50]); cv.frame(qx, qy, a0 * z, a0 * z, 1, [150, 200, 255, 200]); }
        // Where power already reaches, for whatever carries or uses it, and the wires a new pole would get.
        if q.kind == Kind::Pole || (q.power > 0 && !q.burner) {
            for o in &list { let k = &p.ents[o.p as usize]; if k.kind == Kind::Pole { let n = k.supply * z; let c = ui.to_screen(g, o.cx2() * T / 2, o.cy2() * T / 2); cv.rect(c.0 - n / 2, c.1 - n / 2, n, n, [90, 160, 255, 26]); cv.frame(c.0 - n / 2, c.1 - n / 2, n, n, 1, [150, 200, 255, 110]); } }
        }
        if q.kind == Kind::Pole { for id in w.wires_from(p, e, 2 * x + gw, 2 * y + gh, 0) { let o = w.get(id).unwrap(); let c = ui.to_screen(g, o.cx2() * T / 2, o.cy2() * T / 2); cv.line(c.0 as f32, c.1 as f32, (sx + gw * z / 2) as f32, (sy + gh * z / 2) as f32, 2.0, rgb(0xffd75a)); } }
        if q.kind == Kind::Pole { let n = q.supply * z; let (cx, cy) = (sx + gw * z / 2, sy + gh * z / 2); cv.rect(cx - n / 2, cy - n / 2, n, n, [90, 160, 255, 50]); cv.frame(cx - n / 2, cy - n / 2, n, n, 1, [150, 200, 255, 200]); }
        if q.kind == Kind::Belt { let s = sp.belt(dir, None, 0, art::tier(q.speed), 0, z); cv.blit_a(&s, sx, sy, 190, Some(tint)); } else { let s = sp.entity(p, e, if q.kind == Kind::Pipe { 15 } else if g.flip_for(e) { dir + 4 } else { dir }, 0, true, z); cv.blit_a(&s.0, sx, sy, 190, Some(tint)); }
        cv.frame(sx, sy, gw * z, gh * z, 2, tint);
        // Which way things will run: an arrowhead just past the front, clear of the pointer.
        if matches!(q.kind, Kind::Belt | Kind::Underground | Kind::Splitter) {
            let (fx, fy) = (DX[dir as usize] as f32, DY[dir as usize] as f32);
            let u = z as f32;
            let (hx, hy) = (sx as f32 + (gw * z) as f32 / 2.0 + fx * u * 0.95, sy as f32 + (gh * z) as f32 / 2.0 + fy * u * 0.95);
            for (w, c) in [((u * 0.26).max(4.0), art::INK), ((u * 0.14).max(2.0), rgb(0xffd75a))] { for s in [-1.0, 1.0] { cv.line(hx, hy, hx - fx * u * 0.3 + s * fy * u * 0.3, hy - fy * u * 0.3 + s * fx * u * 0.3, w, c); } }
        }
        if q.kind == Kind::Inserter { let o = |k: i32| at(x + DX[dir as usize] * k, y + DY[dir as usize] * k); throw(cv, o(-q.range), o(q.range), z); }
        if let Some(t) = g.tunnel(e, x, y, dir, g.goes_down(e, x, y, dir)) { tunnel(cv, (sx, sy), t, z); }
        if q.kind == Kind::PipeGround { let (ix, iy) = at(x + DX[dir as usize], y + DY[dir as usize]); cv.frame(ix + 4, iy + 4, z - 8, z - 8, 2, rgb(0x6fc7ff)); }
        signs(cv, sp, p, &Ent { flip: g.flip_for(e), ..probe(e, x, y, dir) }, &at, z);
        if q.kind == Kind::Drill { let (ox, oy) = g.drill_out(e, x, y, dir); let (ix, iy) = at(ox, oy); cv.frame(ix + 3, iy + 3, z - 6, z - 6, 2, rgb(0xffd75a)); }
        // Right after building, the pointer still rests on what was built: that needs no words.
        let just_built = w.at(x, y).map_or(false, |o| o.p == e && (o.x, o.y) == (x, y));
        if let (Some(why), false) = (g.problem_text(), just_built) { let tw = cv.text_width(&why, 12, true); let up = if q.kind == Kind::Inserter && dir % 2 == 0 { q.range * z } else { 0 }; let (wx, wy) = ((sx + gw * z / 2 - tw / 2).max(8), (sy - up - 24).max(6)); cv.rect(wx - 5, wy - 2, tw + 10, 20, [18, 22, 26, 215]); cv.text(wx, wy, &why, 12, true, rgb(0xff9a8c)); }
    } else if over_world && g.track_in_hand().is_some() { crate::train_view::hand(cv, sp, g, ui);
    } else if over_world && g.car_in_hand().is_some() { crate::train_view::hand_car(cv, sp, g, ui);
    } else if let (Some(i), true) = (g.paver(), over_world) {
        let (x, y, n) = g.brush();
        let bad = g.paving_problem();
        let (sx, sy) = at(x, y);
        let c = if bad.is_some() { rgb(0xff3a2a) } else { rgb(0x58f08a) };
        cv.rect(sx, sy, n * z, n * z, a(c, 70)); cv.frame(sx, sy, n * z, n * z, 2, c);
        let s = sp.icon(p, i, z.max(16)); cv.blit(&s, sx + n * z / 2 - z.max(16) / 2, sy + n * z / 2 - z.max(16) / 2);
        let t = bad.map_or(format!("{n} by {n}.  - and = change the size.  Right-click takes floors up"), |t| t.into());
        let tw = cv.text_width(&t, 12, true); cv.text_o((sx + n * z / 2 - tw / 2).max(4), sy + n * z + 6, &t, 12, if bad.is_some() { rgb(0xff9a8c) } else { TEXT });
    } else if over_world {
        // Corners around whatever is under the pointer.
        let (wx, wy) = g.s.player.aim;
        let id = g.entity_under(wx, wy);
        let mark = |cv: &mut Canvas, x: i32, y: i32, ew: i32, eh: i32, c: C| { let (sx, sy) = at(x, y); let (pw, phh) = (ew * z, eh * z); let k = (z / 3).max(4); for (cx, cy, dx, dy) in [(sx, sy, 1, 1), (sx + pw, sy, -1, 1), (sx, sy + phh, 1, -1), (sx + pw, sy + phh, -1, -1)] { cv.rect(cx.min(cx + dx * k), cy.min(cy + dy * 2), k, 2, c); cv.rect(cx.min(cx + dx * 2), cy.min(cy + dy * k), 2, k, c); } };
        if let Some(e) = w.get(id) { mark(cv, e.x, e.y, e.w, e.h, if ui.touch(g, id) { rgb(0xffe27a) } else { rgb(0xff7a6a) });
            let q = &p.ents[e.p as usize];
            if q.kind == Kind::Pole { let n = q.supply * z; let c = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2); cv.frame(c.0 - n / 2, c.1 - n / 2, n, n, 1, [150, 200, 255, 220]); }
            signs(cv, sp, p, e, &at, z);
            if let Some(t) = g.tunnel(e.p, e.x, e.y, e.dir, e.entrance) { tunnel(cv, at(e.x, e.y), t, z); }
            if q.kind == Kind::Inserter { let o = |k: i32| at(e.x + DX[e.dir as usize] * k, e.y + DY[e.dir as usize] * k); throw(cv, o(-q.range), o(q.range), z); }
        } else { let (x, y) = (wx.div_euclid(T), wy.div_euclid(T)); if World::ix(x, y).map_or(false, |i| w.ore[i].n > 0) { let near = g.dist_to(x * T + T / 2, y * T + T / 2) * 10 <= p.character.resource_reach_x10 * T; mark(cv, x, y, 1, 1, if near { rgb(0xffe27a) } else { rgb(0xff7a6a) }); } }
    }
    if g.s.player.mining.is_some() { let k = (g.s.player.mine_prog * 60 / g.mine_need().max(1)) as i32; let (x, y) = { let q = ui.to_screen(g, g.s.player.x, g.s.player.y); (q.0 - 30, q.1 + z / 2 + 4) }; cv.rect(x - 1, y - 1, 62, 8, EDGE); cv.rect(x, y, k, 6, rgb(0xffe27a)); }
}
/// Signs at a machine's pipe openings: an arrow in or out, with the fluid that belongs there.
fn signs(cv: &mut Canvas, sp: &mut Sprites, p: &Protos, e: &Ent, at: &dyn Fn(i32, i32) -> (i32, i32), z: i32) {
    if z < 12 { return; }
    for (x, y, d, f, goes_in) in layout::openings(p, e) {
        let (sx, sy) = at(x, y);
        let u = z as f32;
        let c = match goes_in { Some(true) => rgb(0x6fc7ff), Some(false) => rgb(0xffb04a), None => rgb(0xd8dde2) };
        cv.rect(sx + 2, sy + 2, z - 4, z - 4, [20, 24, 28, 150]);
        cv.frame(sx + 2, sy + 2, z - 4, z - 4, 2, c);
        // The arrow sits by the machine and the picture of the fluid beyond it.
        let v = (DX[d as usize] as f32, DY[d as usize] as f32);
        let m = (sx as f32 + u * (0.5 - v.0 * 0.26), sy as f32 + u * (0.5 - v.1 * 0.26));
        let mut heads = vec![];
        if goes_in != Some(false) { heads.push(-1.0); }
        if goes_in != Some(true) { heads.push(1.0); }
        for (w, c) in [((u * 0.2).max(4.0), art::INK), ((u * 0.1).max(2.0), c)] { for k in &heads {
            let tip = (m.0 + v.0 * k * u * 0.12, m.1 + v.1 * k * u * 0.12);
            for s in [-1.0, 1.0] { cv.line(tip.0, tip.1, tip.0 - v.0 * k * u * 0.18 - v.1 * s * u * 0.2, tip.1 - v.1 * k * u * 0.18 + v.0 * s * u * 0.2, w, c); }
        } }
        if let Some(f) = f { let k = z * 5 / 8; let s = sp.icon(p, f, k); cv.blit(&s, sx + z / 2 - k / 2 + (v.0 * u * 0.2) as i32, sy + z / 2 - k / 2 + (v.1 * u * 0.2) as i32); }
    }
}
/// The way something runs below ground: up to its other end, or in dashes as far as it can reach if that is still missing.
fn tunnel(cv: &mut Canvas, from: (i32, i32), (d, most, end): (u8, i32, Option<i32>), z: i32) {
    let (dx, dy) = (DX[d as usize], DY[d as usize]);
    let c = if end.is_some() { rgb(0xffd75a) } else { rgb(0xd8dde2) };
    let m = |h: i32| ((from.0 + z / 2 + dx * h * z / 4) as f32, (from.1 + z / 2 + dy * h * z / 4) as f32);
    for k in 1..=end.map_or(most, |k| k - 1) {
        let (a, b) = (m(k * 4 - if end.is_some() { 2 } else { 1 }), m(k * 4 + if end.is_some() { 2 } else { 1 }));
        for (w, c) in [(5.0, art::INK), (2.5, c)] { cv.line(a.0, a.1, b.0, b.1, w, c); }
    }
    if let Some(k) = end { cv.frame(from.0 + dx * k * z, from.1 + dy * k * z, z, z, 2, c); }
}
/// Which way an inserter works: the tile it takes from, the tile it puts on, and an arrow from one to the other.
fn throw(cv: &mut Canvas, from: (i32, i32), to: (i32, i32), z: i32) {
    for (q, c) in [(from, rgb(0x6fb7ff)), (to, rgb(0xffd75a))] { cv.frame(q.0 + 3, q.1 + 3, z - 6, z - 6, 2, c); }
    let u = z as f32;
    let mid = |q: (i32, i32)| (q.0 as f32 + u / 2.0, q.1 as f32 + u / 2.0);
    let (a0, b) = (mid(from), mid(to));
    let l = ((b.0 - a0.0).powi(2) + (b.1 - a0.1).powi(2)).sqrt().max(1.0);
    let (dx, dy) = ((b.0 - a0.0) / l, (b.1 - a0.1) / l);
    let k = u * 0.34;
    for (w, c) in [((u * 0.2).max(4.0), art::INK), ((u * 0.1).max(2.0), rgb(0xffd75a))] {
        cv.line(a0.0, a0.1, b.0, b.1, w, c);
        for s in [-1.0, 1.0] { cv.line(b.0, b.1, b.0 - dx * k - dy * k * s, b.1 - dy * k + dx * k * s, w, c); }
    }
}
/// A stand-in for something not yet built, to ask where its pipes would join.
fn probe(p: Id, x: i32, y: i32, dir: u8) -> Ent { Ent { p, x, y, dir, entrance: true, ..Ent::default() } }

/// Bare ground on the map. Smog reddens only this, so that ore, water and machines keep the colors they are known by.
const LAND: C = [0x77, 0x80, 0x4d, 255];
pub fn map_color(g: &Game, x: i32, y: i32) -> C { if g.s.world.is_charted(x, y) { let c = plain_color(g, x, y); if c == LAND { combat_view::haze(g, x, y, c) } else { c } } else { rgb(0x0c0e10) } }
/// The oil well whose mark on the map, three tiles across, covers this tile.
fn well_by(g: &Game, x: i32, y: i32) -> Option<(i32, i32)> {
    (0..9).map(|k| (x + k % 3 - 1, y + k / 3 - 1)).find(|q| World::ix(q.0, q.1).map_or(false, |i| { let o = g.s.world.ore[i]; o.n > 0 && o.item == g.p.crude }))
}
fn plain_color(g: &Game, x: i32, y: i32) -> C {
    let w = &g.s.world;
    if !w.is_charted(x, y) { return rgb(0x0c0e10); }
    if let Some(e) = w.at(x, y).filter(|e| w.unseen.is_empty() || !w.unseen.contains(&e.id)) { return match g.p.ents[e.p as usize].kind { Kind::Tree => rgb(0x46683a), Kind::Rock => rgb(0x8d867a), Kind::Cliff => rgb(0xb09c74), Kind::HeatPipe => rgb(0xe08a5a), k if is_belt(k) => rgb(0xe0c05a), Kind::Pipe | Kind::PipeGround => rgb(0x9fc3d8), Kind::Pole => rgb(0xf08a4a), k if combat_view::map_color(k).is_some() => combat_view::map_color(k).unwrap(), _ => rgb(0x4fd0ff) }; }
    if well_by(g, x, y).is_some() { return rgb(0xd63fd0); }
    let o = w.ore[World::ix(x, y).unwrap()];
    if o.n > 0 { return ore_color(&g.p, o.item); }
    if w.is_water(x, y) { rgb(0x1f5573) } else { LAND }
}
fn minimap(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let (x, y, n) = (cv.w - 211, 9, 200);
    let (px, py) = { let e = g.eye(); (e.0.div_euclid(T), e.1.div_euclid(T)) };
    // Redrawn a few times a second; it covers 200 tiles each way at one pixel a tile.
    let key = (g.s.world.tick / 20 * 1_000_003 + (px * 1000 + py) as u64) * 4 + (ui.more.small + 1) as u64;
    if sp.small_map.as_ref().map_or(true, |m| m.0 != key) { let mut v = Vec::with_capacity((n * n) as usize); for j in 0..n { for i in 0..n { v.push(map_color(g, px + ui.small_tiles(i - n / 2), py + ui.small_tiles(j - n / 2))); } } sp.small_map = Some((key, v)); }
    cv.rect(x - 3, y - 3, n + 6, n + 6, EDGE);
    let v = &sp.small_map.as_ref().unwrap().1;
    for j in 0..n { for i in 0..n { cv.dot(x + i, y + j, v[(j * n + i) as usize]); } }
    { let was = cv.clip; cv.clip = (x, y, x + n, y + n); let (ox, oy) = (px * T, py * T); crate::train_view::on_map(cv, g, &|a, b| (x + n / 2 + ui.small_pixels((a - ox).div_euclid(T)), y + n / 2 + ui.small_pixels((b - oy).div_euclid(T))), 1, false, None); cv.clip = was; }
    for (t, c, s) in combat_view::dots(g).into_iter().chain(crate::alerts::dots(g, None)) { let at = (ui.small_pixels(t.0 - px) + n / 2, ui.small_pixels(t.1 - py) + n / 2); let (i, j) = (at.0.clamp(0, n - 1), at.1.clamp(0, n - 1)); if s < 7 && (i, j) != at { continue; } cv.rect((x + i - s / 2).max(x), (y + j - s / 2).max(y), s, s, c); }
    cv.rect(x + n / 2 - 2, y + n / 2 - 2, 5, 5, EDGE);
    cv.rect(x + n / 2 - 1, y + n / 2 - 1, 3, 3, rgb(0xffffff));
}
pub fn map_tile(g: &Game, ui: &Ui, m: (i32, i32)) -> (i32, i32) { let q = ui.to_world(g, m); (q.0.div_euclid(T), q.1.div_euclid(T)) }
fn map(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let smog = ui.layer(crate::standin::POLLUTION);
    for y in 0..ui.h { let mut last = ((i32::MIN, 0), rgb(0)); for x in 0..ui.w { let t = map_tile(g, ui, (x, y)); if t != last.0 { last = (t, if smog || !g.s.world.is_charted(t.0, t.1) { map_color(g, t.0, t.1) } else { plain_color(g, t.0, t.1) }); } cv.dot(x, y, last.1); } }
    if ui.layer(crate::standin::ROBOTS) { crate::robot_view::map(cv, g, ui); }
    { let z = ui.map_zoom; crate::train_view::on_map(cv, g, &|x, y| ui.to_screen(g, x, y), z, z >= 2, g.helm().and_then(|c| g.car_at(c)).map(|x| x.0.id)); }
    crate::ordnance_view::map(cv, g, ui);
    crate::vehicle_view::map(cv, g, ui);
    let z = ui.map_zoom;
    crate::keys::layers(cv, g, ui);
    let (cx, cy) = ui.to_screen(g, g.s.player.x, g.s.player.y);
    for (t, c, s) in combat_view::dots(g).into_iter().chain(if ui.layer(crate::standin::TROUBLE) { crate::alerts::dots(g, Some(ui)) } else { vec![] }) { let (x, y) = ui.to_screen(g, t.0 * T + T / 2, t.1 * T + T / 2); let k = s.max(z); cv.rect(x - k / 2, y - k / 2, k, k, c); }
    crate::circuit_draw::map(cv, sp, g, ui);
    cv.rect(cx - 5, cy - 5, 11, 11, EDGE); cv.rect(cx - 3, cy - 3, 7, 7, rgb(0xffffff));
    cv.text_o(cx + 9, cy - 8, "You", 12, TEXT);
    let t = map_tile(g, ui, ui.mouse);
    if g.s.world.is_charted(t.0, t.1) {
        let (px, py) = g.s.player.tile();
        let (dx, dy) = (t.0 - px, t.1 - py);
        let mut s = format!("{} {}, {} {}", dx.abs(), if dx < 0 { "west" } else { "east" }, dy.abs(), if dy < 0 { "north" } else { "south" });
        s += " of you";
        let o = g.s.world.ore[World::ix(t.0, t.1).unwrap()];
        if let Some(first) = well_by(g, t.0, t.1) {
            // The wells of a field stand a few tiles apart.
            let mut seen = std::collections::BTreeSet::from([first]); let mut todo = vec![first]; let mut sum = 0;
            while let Some((x, y)) = todo.pop() { for b in y - 9..=y + 9 { for a0 in x - 9..=x + 9 { if let Some(i) = World::ix(a0, b) { let q = g.s.world.ore[i]; if q.n > 0 && q.item == g.p.crude && g.s.world.is_charted(a0, b) && seen.insert((a0, b)) { todo.push((a0, b)); } } } } }
            for q in &seen { sum += g.s.world.ore[World::ix(q.0, q.1).unwrap()].n / 300; }
            s = format!("{}: {} in this field, {sum}% yield in all.  {}", g.p.items[g.p.crude as usize].name, if seen.len() == 1 { "1 well".into() } else { format!("{} wells", seen.len()) }, s);
        } else if o.n > 0 {
            // Add up the whole field the pointer is on.
            let mut seen = std::collections::HashSet::new(); let mut todo = vec![t]; let mut sum = 0u64;
            while let Some((x, y)) = todo.pop() { if !g.s.world.is_charted(x, y) || !seen.insert((x, y)) { continue; } let q = g.s.world.ore[World::ix(x, y).unwrap()]; if q.n == 0 || q.item != o.item { continue; } sum += q.n as u64; for (a0, b0) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { todo.push((x + a0, y + b0)); } }
            s = format!("{}: {} in this field.  {}", g.p.items[o.item as usize].name, short(sum), s);
        }
        if g.s.world.is_water(t.0, t.1) { s = format!("Water.  {s}"); }
        let smog = g.s.combat.smog(t.0, t.1) / crate::combat::UNIT;
        if smog > 0 { s += &format!(".  Pollution {smog}"); }
        let tw = cv.text_width(&s, 13, true);
        let off = if g.s.player.hand.n > 0 || g.s.player.tool != crate::plans::Tool::None { 48 } else { 16 };
        let (x, y) = ((ui.mouse.0 + off).min(ui.w - tw - 16), (ui.mouse.1 + 16).min(ui.h - 40));
        cv.rect(x - 6, y - 4, tw + 12, 26, a(PANEL, 235)); cv.text(x, y, &s, 13, true, TEXT);
    }
}
