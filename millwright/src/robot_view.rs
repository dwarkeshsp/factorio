//! What the player sees of robots: the areas of roboports, robots in the air, and the windows of roboports and logistic chests.
use crate::gfx::*;
use crate::hud::short;
use crate::proto::*;
use crate::robots::{asked, Job, F};
use crate::sim::Game;
use crate::ui::*;
use crate::view::Sprites;
use crate::world::*;

/// Logistic areas are orange and construction areas green, as in the real game.
const CARRY: C = rgb(0xf2a03d);
const BUILD: C = rgb(0x6fd08c);

fn label(v: &mut Vec<Elem>, x: i32, y: i32, t: impl Into<String>) { v.push(Elem::Label { x, y, size: 12, bold: false, text: t.into(), c: SOFT }); }

/// How many of an item a chest holds.
fn has(e: &Ent, i: Id) -> u32 { e.slots.iter().filter(|s| s.n > 0 && s.item == i).map(|s| s.n).sum() }

/// The areas of all roboports, when one is in the hand or under the pointer, or something the robots use is. `at` turns half tiles into pixels, `half` is pixels to half a tile.
fn areas(cv: &mut Canvas, g: &Game, at: &dyn Fn(i32, i32) -> (i32, i32), half: f32, more: Option<(i32, i32, i32, i32)>) {
    let list: Vec<(i32, i32, i32, i32)> = g.layout.robots.ports.iter().map(|o| (o.cx, o.cy, o.reach, o.builds)).chain(more).collect();
    for (pick, c) in [(1, BUILD), (0, CARRY)] {
        // One flat tint for all areas together: a row at a time, so that where two overlap it is no stronger.
        let boxes: Vec<(i32, i32, i32, i32)> = list.iter().map(|o| { let r = if pick == 1 { o.3 } else { o.2 }; let (a, b) = (at(o.0 - r, o.1 - r), at(o.0 + r, o.1 + r)); (a.0.max(0), a.1.max(0), b.0.min(cv.w), b.1.min(cv.h)) }).filter(|b| b.0 < b.2 && b.1 < b.3).collect();
        let mut cuts: Vec<i32> = boxes.iter().flat_map(|b| [b.1, b.3]).collect(); cuts.sort(); cuts.dedup();
        for w in cuts.windows(2) {
            let mut spans: Vec<(i32, i32)> = boxes.iter().filter(|b| b.1 <= w[0] && b.3 >= w[1]).map(|b| (b.0, b.2)).collect(); spans.sort();
            let mut last = 0;
            for (a0, b0) in spans { let a0 = a0.max(last); if b0 > a0 { cv.rect(a0, w[0], b0 - a0, w[1] - w[0], a(c, 24)); last = b0; } }
        }
        for o in &list { let r = if pick == 1 { o.3 } else { o.2 }; let q = at(o.0 - r, o.1 - r); let n = (2.0 * r as f32 * half) as i32; cv.frame(q.0, q.1, n, n, 2, a(c, 170)); }
    }
}

/// On the world, under the pointer's outline.
pub fn ground(cv: &mut Canvas, g: &Game, ui: &Ui) {
    let p = &*g.p;
    let ghost = g.ghost().filter(|_| g.s.player.aim_world).map(|q| (&p.ents[q.0 as usize], q.1, q.2));
    let uses = |q: &EntP| q.kind == Kind::Roboport || q.role.is_some();
    let under = g.s.player.aim_world.then(|| g.s.world.get(g.entity_under(g.s.player.aim.0, g.s.player.aim.1))).flatten().map_or(false, |e| p.ents[e.p as usize].kind == Kind::Roboport);
    if !under && !ghost.map_or(false, |q| uses(q.0)) { return; }
    let more = ghost.filter(|q| q.0.kind == Kind::Roboport).map(|(q, x, y)| (2 * x + q.w, 2 * y + q.h, q.supply, q.area));
    areas(cv, g, &|x, y| ui.to_screen(g, x * T / 2, y * T / 2), ui.scale() as f32 / 2.0, more);
}

/// Robots in the air, with their shadows and what they carry.
pub fn flying(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let (p, z, t) = (&*g.p, ui.scale(), g.s.world.tick);
    // Robots on the same errand would hide each other, so each flies a little to one side.
    let mut list: Vec<_> = g.s.robots.list.iter().chain(&g.s.garage.squad).filter_map(|r| { let k = if r.charge.map_or(false, |c| c.1.is_some()) { 0 } else { hash(7, r.id as i32, 0) as i32 }; let (x, y) = ui.to_screen(g, r.x / (F / T) + (k & 127) - 63, r.y / (F / T) + (k >> 8 & 127) - 63); (x > -2 * z && y > -3 * z && x < ui.w + 2 * z && y < ui.h + 4 * z).then_some((y, x, r)) }).collect();
    list.sort_by_key(|l| (l.0, l.2.id));
    let u = z as f32;
    for (y, x, _) in &list { cv.disc_shade(*x as f32 + 0.9 * u, *y as f32 + 0.32 * u, 0.26 * u, 85); }
    cv.settle();
    for (y, x, r) in list {
        // At a charger it hangs low; in the air it bobs.
        let docked = matches!(r.charge, Some((_, Some(_)))) && r.job == Job::Rest;
        let bob = (((t + r.id as u64 * 17) % 60) as f32 / 60.0 * std::f32::consts::TAU).sin() * 0.04;
        let cy = y as f32 - if docked { 0.95 } else { 1.25 + bob } * u;
        let id = &p.items[r.item as usize].id;
        if let Some(s) = r.load.first() { let k = (z * 7 / 16).max(5); let i = sp.icon(p, s.item, k); cv.blit(&i, x - k / 2, (cy + 0.12 * u) as i32); }
        if let Some(s) = sp.flyer(r.item, id, (t / 2 % 2) as u8, z) { cv.blit(&s.0, x - z / 2, cy as i32 - z / 2); }
        else {
            let c = p.items[r.item as usize].color; let c = [c[0], c[1], c[2], 255];
            for (dx, dy) in [(-0.24, -0.14), (0.24, -0.14), (-0.24, 0.14), (0.24, 0.14)] { let q = (x as f32 + dx * u, cy + dy * u); cv.line(x as f32, cy, q.0, q.1, (0.07 * u).max(1.0), rgb(0x2c2b29)); cv.line(q.0 - 0.1 * u, q.1, q.0 + 0.1 * u, q.1, (0.05 * u).max(1.0), [220, 224, 226, 170]); }
            for (w, c) in [(0.3, rgb(0x1d1c1a)), (0.23, c)] { cv.line(x as f32, cy - 0.02 * u, x as f32 + 0.01, cy, w * u, c); }
        }
        // Mending throws sparks on the building below.
        if matches!(r.job, Job::Work(crate::robots::Task::Mend(_))) && (r.used > 0 || r.home == 0) && t / 4 % 2 == 0 { let k = hash(t / 4, r.id as i32, 0); cv.line(x as f32, cy + 0.2 * u, x as f32 + ((k % 9) as f32 - 4.0) * 0.08 * u, y as f32 - (k / 9 % 5) as f32 * 0.08 * u, (0.05 * u).max(1.0), [255, 214, 110, 230]); }
    }
}

/// On the map: the areas, and a dot for each robot.
pub fn map(cv: &mut Canvas, g: &Game, ui: &Ui) {
    let z = ui.map_zoom;
    let at = |x: i64, y: i64, one: i64| ((ui.w / 2) as i64 + ((x - (g.s.player.x - ui.map_pan.0) as i64 * one / T as i64) * z as i64).div_euclid(one), (ui.h / 2) as i64 + ((y - (g.s.player.y - ui.map_pan.1) as i64 * one / T as i64) * z as i64).div_euclid(one));
    areas(cv, g, &|x, y| { let q = at(x as i64, y as i64, 2); (q.0 as i32, q.1 as i32) }, z as f32 / 2.0, None);
    for r in &g.s.robots.list { let q = at(r.x as i64, r.y as i64, F as i64); let k = (z / 2).max(2); cv.rect(q.0 as i32 - k / 2, q.1 as i32 - k / 2, k, k, if g.p.items[r.item as usize].robot.map_or(false, |q| q.builds) { BUILD } else { rgb(0x7cc4ff) }); }
}

/// Lines about a roboport or a logistic chest, for the hover panel and windows.
pub fn facts(g: &Game, e: &Ent, all: bool, f: &mut Vec<String>) {
    let q = &g.p.ents[e.p as usize];
    if q.kind == Kind::Roboport {
        f.push(format!("Charge {}%", e.energy * 100 / q.store.max(1)));
        if let Some(o) = g.layout.robots.port(e.id) {
            let [b, c] = g.robot_count(o.net);
            let n = g.layout.robots.ports.iter().filter(|k| k.net == o.net).count();
            f.push(format!("Network of {n} roboport{}", if n == 1 { "" } else { "s" }));
            f.push(format!("Construction robots: {} of {} free", b.0, b.1));
            f.push(format!("Logistic robots: {} of {} free", c.0, c.1));
            let (mut ch, mut wait) = (0, 0);
            for r in &g.s.robots.list { match r.charge { Some((id, Some(_))) if id == e.id => ch += 1, Some((id, None)) if id == e.id => wait += 1, _ => {} } }
            if ch + wait > 0 { f.push(format!("Charging {ch}{}", if wait > 0 { format!(", {wait} waiting") } else { String::new() })); }
        }
        return;
    }
    let Some(role) = q.role else { return };
    if g.layout.robots.chest_net(e.id).is_none() { f.push("No roboport reaches this chest".into()); }
    if !all { return; }
    if role.asks() { for (i, n) in &e.setup.asks { f.push(format!("Asks for {n} {} (has {})", g.p.items[*i as usize].name.to_lowercase(), has(e, *i))); } if e.setup.asks.is_empty() { f.push("Asks for nothing yet".into()); } }
    if let (Role::Storage, Some(i)) = (role, e.setup.filters.first()) { f.push(format!("Only for {}", g.p.items[*i as usize].name.to_lowercase())); }
}
/// One line on what the logistic robots do with each chest.
pub fn about(r: Role) -> &'static str {
    match r {
        Role::Passive => "Robots take from it what is asked for elsewhere", Role::Active => "Robots empty it: what nobody asks for goes to storage", Role::Storage => "Robots bring here what has no other place, and take from it",
        Role::Buffer => "Robots bring what it asks for, and builders take it from here", Role::Requester => "Robots bring what it asks for",
    }
}

impl Ui {
    /// The part of a logistic chest's window below its slots. Returns how tall it is.
    pub fn logistic(&self, g: &Game, e: &Ent, x: i32, y: i32, v: &mut Vec<Elem>) -> i32 {
        let Some(role) = g.p.ents[e.p as usize].role else { return 0 };
        v.push(Elem::Line { x0: x + 12, y0: y, x1: x + 420, y1: y, c: rgb(0x3a444e) });
        label(v, x + 12, y + 8, if g.layout.robots.chest_net(e.id).is_some() { about(role) } else { "No roboport reaches this chest: robots will not come here" });
        let mut ly = y + 32;
        if role == Role::Storage {
            label(v, x + 12, ly + 12, "Only for");
            v.push(Elem::Slot { r: R::new(x + 66, ly, S, S), item: e.setup.filters.first().copied(), n: 0, act: Act::Sieve(0), dim: false, mark: false });
            if e.setup.filters.is_empty() { label(v, x + 118, ly + 12, "Nothing set: robots bring anything"); }
            return ly + S + 10 - y;
        }
        if !role.asks() { return ly - y; }
        // A second row of requests comes once the first is full.
        let n = if e.setup.asks.len() >= 10 { 20 } else { 10 };
        for k in 0..n { let r = R::new(x + 11 + (k as i32 % 10) * (S + 1), ly + k as i32 / 10 * (S + 1), S, S); let a = e.setup.asks.get(k); v.push(Elem::Slot { r, item: a.map(|a| a.0), n: a.map_or(0, |a| a.1), act: Act::Ask(k), dim: false, mark: self.asking == Some(k) && a.is_some() }); }
        ly += n as i32 / 10 * (S + 1) + 8;
        match self.asking.and_then(|k| e.setup.asks.get(k)) {
            Some((i, n)) => {
                let name = &g.p.items[*i as usize].name;
                label(v, x + 12, ly + 5, format!("{name}: has {}, asks for", short(has(e, *i) as u64)));
                let on = self.field == Some(Field::Amount);
                v.push(Elem::Button { r: R::new(x + 288, ly, 28, 26), text: "-".into(), act: Act::AskMore(-1), on: true });
                v.push(Elem::Field { r: R::new(x + 320, ly, 66, 26), text: if on { self.search.clone() } else { n.to_string() }, hint: "0", field: Field::Amount, on, all: self.all });
                v.push(Elem::Button { r: R::new(x + 390, ly, 28, 26), text: "+".into(), act: Act::AskMore(1), on: true });
            }
            None => label(v, x + 12, ly + 5, if e.setup.asks.is_empty() { "Click a slot to choose what robots bring here" } else { "Click a request to change how many.  Right-click: no more" }),
        }
        ly += 36;
        let mut bx = x + 12;
        for (t, on, act) in [("From buffer chests", e.setup.from_buffers, Act::Buffers), ("Take the rest away", e.setup.trash, Act::Rid)] {
            if act == Act::Buffers && role != Role::Requester { continue; }
            v.push(Elem::Tab { r: R::new(bx, ly, 202, 26), text: format!("{t}: {}", if on { "on" } else { "off" }), act, on }); bx += 206;
        }
        ly + 36 - y
    }
    /// A roboport's robots and repair packs, and what its network holds. Returns where the next part goes.
    pub fn roboport(&self, g: &Game, e: &Ent, x: i32, y: i32, v: &mut Vec<Elem>) -> i32 {
        let q = &g.p.ents[e.p as usize];
        let mut ly = y;
        for (t, at) in [("Robots", 0), ("Repair", q.slots)] {
            label(v, x + 14, ly + 12, t);
            for i in 0..q.slots { let s = &e.slots[at + i]; v.push(Elem::Slot { r: R::new(x + 74 + i as i32 * (S + 2), ly, S, S), item: s.get(), n: s.n, act: Act::Ent(SlotRef::Slot(at + i)), dim: false, mark: false }); }
            ly += S + 6;
        }
        v.push(Elem::Line { x0: x + 12, y0: ly + 2, x1: x + 420, y1: ly + 2, c: rgb(0x3a444e) });
        let stock = g.layout.robots.port(e.id).map_or(vec![], |o| g.robot_stock(o.net));
        label(v, x + 14, ly + 10, if stock.is_empty() { "Nothing in the network's logistic chests" } else { "In the network's logistic chests" });
        ly += 32;
        for (k, (i, n)) in stock.iter().take(30).enumerate() { v.push(Elem::Slot { r: R::new(x + 11 + (k as i32 % 10) * (S + 1), ly + k as i32 / 10 * (S + 1), S, S), item: Some(*i), n: *n, act: Act::Panel, dim: false, mark: false }); }
        ly + (stock.len().min(30) as i32 + 9) / 10 * (S + 1) + 8
    }
    /// Clicks on a chest's requests.
    pub fn ask_click(&mut self, g: &mut Game, id: u32, k: usize, right: bool) {
        let Some(e) = g.s.world.get(id) else { return };
        let now = e.setup.asks.get(k).copied();
        match now {
            Some(_) if right => { g.adjust(id, |s| { s.asks.remove(k); }); self.asking = None; }
            Some((_, n)) => { self.asking = Some(k); self.field = Some(Field::Amount); self.search = n.to_string(); self.all = true; }
            None if right => {}
            None => { let held = g.s.player.hand.get(); self.pick = Some(Pick::Ask); self.search.clear(); if let Some(i) = held { self.ask_for(g, id, i); } }
        }
    }
    /// Add an item to the requests, or go to it if it is there.
    pub fn ask_for(&mut self, g: &mut Game, id: u32, i: Id) {
        self.pick = None;
        let n = g.p.stack(i);
        let there = g.s.world.get(id).and_then(|e| e.setup.asks.iter().position(|a| a.0 == i));
        if there.is_none() { g.adjust(id, |s| if s.asks.len() < 20 { s.asks.push((i, n)); }); }
        if let Some(k) = g.s.world.get(id).and_then(|e| e.setup.asks.iter().position(|a| a.0 == i)) { self.ask_click(g, id, k, false); }
    }
    /// The number being typed goes into force as it is typed.
    pub fn typed_amount(&mut self, g: &mut Game) {
        let (Open::Entity(id), Some(k)) = (self.open, self.asking) else { return };
        let n = self.search.parse::<u32>().unwrap_or(0).min(999_999);
        if let Some(a) = g.s.world.get_mut(id).and_then(|e| e.setup.asks.get_mut(k)) { a.1 = n; }
    }
    pub fn ask_more(&mut self, g: &mut Game, by: i32) {
        let (Open::Entity(id), Some(k)) = (self.open, self.asking) else { return };
        let Some((i, n)) = g.s.world.get(id).and_then(|e| e.setup.asks.get(k).copied()) else { return };
        // By stacks, or one at a time with Shift.
        let step = if self.shift { 1 } else { (g.p.stack(i) as i32 / 2).max(1) };
        let to = if self.shift { n as i32 + by } else { (n as i32 + if by > 0 { step } else { -1 }).div_euclid(step) * step }.max(0) as u32;
        g.adjust(id, |s| s.asks[k].1 = to);
        self.search = to.to_string();
    }
}

impl Game {
    /// What a requester should hold for a machine with this recipe: half a minute's worth.
    pub fn half_minute(&self, machine: Id, recipe: usize) -> Vec<(Id, u32)> {
        let (q, r) = (&self.p.ents[machine as usize], &self.p.recipes[recipe]);
        r.solid.iter().map(|(i, n)| (*i, (*n as i64 * 1800 * q.speed_pm).div_euclid((r.ticks * 1000).max(1)).max(*n as i64) as u32)).collect()
    }
    /// Is this item asked for by the chest that has it?
    pub fn asked_by(&self, id: u32, i: Id) -> u32 { self.s.world.get(id).map_or(0, |e| asked(&e.setup, i)) }
}
