//! The character: walking, mining, building, carrying and crafting by hand.
use crate::layout::*;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// One hand-craft of one recipe, with the intermediate steps it needs.
#[derive(Clone, Serialize, Deserialize)]
pub struct Job { pub recipe: u16, pub steps: Vec<(u16, u32)>, pub used: Vec<(Id, u32)>, pub spare: Vec<(Id, u32)>, pub prog: i64 }

#[derive(Clone, Serialize, Deserialize)]
pub struct Player {
    /// Position of the character's feet, in 1/256 of a tile.
    pub x: i32, pub y: i32, pub face: u8, pub walking: bool,
    pub inv: Vec<Stack>, pub hand: Stack, pub hand_dir: u8, pub quick: Vec<Option<Id>>,
    pub jobs: Vec<Job>,
    /// What is being mined and how far along, in tick-thousandths.
    pub mining: Option<(u32, i32, i32)>, pub mine_prog: i64, pub mining_pct: i64,
    /// Held keys and buttons, as (left, right) and [w, d, s, a].
    pub keys: [bool; 4], pub left: bool, pub right: bool, pub aim: (i32, i32), pub aim_world: bool,
    pub last_built: Option<(i32, i32)>,
    pub copied: Option<u16>,
    #[serde(flatten)] pub f: crate::weapons::Fighter,
}
impl std::ops::Deref for Player { type Target = crate::weapons::Fighter; fn deref(&self) -> &crate::weapons::Fighter { &self.f } }
impl std::ops::DerefMut for Player { fn deref_mut(&mut self) -> &mut crate::weapons::Fighter { &mut self.f } }

impl Player {
    pub fn new(p: &Protos, start: (i32, i32)) -> Player {
        let mut pl = Player { x: start.0 * T + T / 2, y: start.1 * T + T / 2, face: 4, walking: false, inv: vec![Stack::default(); p.character.inventory_slots], hand: Stack::default(), hand_dir: 0,
            quick: vec![None; 20], jobs: vec![], mining: None, mine_prog: 0, mining_pct: 100, keys: [false; 4], left: false, right: false, aim: (start.0 * T, start.1 * T), aim_world: false, last_built: None, copied: None, f: Default::default() };
        for (i, n) in &p.start_items { pl.add(p, *i, *n); }
        pl
    }
    pub fn count(&self, item: Id) -> u32 { self.inv.iter().filter(|s| s.n > 0 && s.item == item).map(|s| s.n).sum() }
    /// Add to the inventory; returns how many fitted.
    pub fn add(&mut self, p: &Protos, item: Id, n: u32) -> u32 {
        let mut left = n;
        let cap = p.stack(item);
        for pass in 0..2 { for s in self.inv.iter_mut() { if left > 0 && ((pass == 0 && s.n > 0 && s.item == item && s.n < cap) || (pass == 1 && s.n == 0)) { let k = left.min(cap - s.n); *s = Stack::new(item, s.n + k); left -= k; } } }
        self.sort();
        n - left
    }
    pub fn take(&mut self, item: Id, n: u32) -> u32 {
        let mut left = n;
        for s in self.inv.iter_mut().rev() { if left > 0 && s.n > 0 && s.item == item { let k = left.min(s.n); s.n -= k; left -= k; } }
        self.sort();
        n - left
    }
    pub fn sort(&mut self) { self.inv.sort_by_key(|s| if s.n == 0 { (u16::MAX, 0) } else { (s.item, u32::MAX - s.n) }); }
    pub fn tile(&self) -> (i32, i32) { (self.x.div_euclid(T), self.y.div_euclid(T)) }
}

/// How far an entity's solid part sits inside its tiles; None if it can be walked over.
fn inset(k: Kind, w: i32) -> Option<i32> { match k { Kind::Belt | Kind::Underground | Kind::Splitter => None, Kind::Pole | Kind::Inserter => Some(90), Kind::Tree => Some(80), Kind::Pipe | Kind::PipeGround | Kind::Chest => Some(38), _ => Some(if w == 1 { 38 } else { 70 }) } }
const HALF: i32 = 51;

/// Does it matter which way this faces?
fn turns(k: Kind) -> bool { !matches!(k, Kind::Chest | Kind::Pole | Kind::Pipe | Kind::Furnace | Kind::Lab | Kind::Solar | Kind::Accumulator | Kind::Lamp | Kind::Beacon | Kind::Silo | Kind::Wall | Kind::Turret | Kind::Radar | Kind::Tree | Kind::Rock) }
/// Assembling machines have pipe openings only once their recipe needs them.
fn layout_free(p: &Protos, e: Id) -> bool { p.ents[e as usize].crafts.iter().any(|c| c == "craft") }

impl Game {
    pub fn solid(&self, x: i32, y: i32) -> bool {
        for ty in (y - HALF).div_euclid(T)..=(y + HALF).div_euclid(T) { for tx in (x - HALF).div_euclid(T)..=(x + HALF).div_euclid(T) {
            if self.s.world.is_water(tx, ty) { return true; }
            if let Some(e) = self.s.world.at(tx, ty) { if let Some(i) = inset(self.p.ents[e.p as usize].kind, e.w) {
                if x + HALF > e.x * T + i && x - HALF < (e.x + e.w) * T - i && y + HALF > e.y * T + i && y - HALF < (e.y + e.h) * T - i { return true; }
            } }
        } }
        false
    }
    fn shift(&mut self, dx: i32, dy: i32) -> bool {
        let stuck = self.solid(self.s.player.x, self.s.player.y);
        let (nx, ny) = (self.s.player.x + dx, self.s.player.y + dy);
        if stuck || !self.solid(nx, ny) { self.s.player.x = nx.clamp(T, (SIZE - 1) * T); self.s.player.y = ny.clamp(T, (SIZE - 1) * T); true } else { false }
    }
    pub fn dist_to(&self, x: i32, y: i32) -> i32 { let (dx, dy) = ((x - self.s.player.x) as i64, (y - self.s.player.y) as i64); isqrt(dx * dx + dy * dy) as i32 }
    pub fn dist_ent(&self, e: &Ent) -> i32 { let x = self.s.player.x.clamp(e.x * T, (e.x + e.w) * T); let y = self.s.player.y.clamp(e.y * T, (e.y + e.h) * T); self.dist_to(x, y) }
    pub fn in_reach(&self, id: u32) -> bool { self.s.world.get(id).map_or(false, |e| self.dist_ent(e) <= self.p.character.reach * T) }

    pub fn player_tick(&mut self) {
        if self.s.player.down.is_some() { return; }
        let was = (self.s.player.x, self.s.player.y);
        // Walking.
        let k = self.s.player.keys;
        let (mut dx, mut dy) = (k[1] as i32 - k[3] as i32, k[2] as i32 - k[0] as i32);
        let sp = self.p.character.walk * self.s.player.slow.0 as i32 / 100;
        self.s.player.walking = dx != 0 || dy != 0;
        if self.s.player.walking {
            self.s.player.face = [[7, 0, 1], [6, self.s.player.face, 2], [5, 4, 3]][(dy.signum() + 1) as usize][(dx.signum() + 1) as usize];
            let v = if dx != 0 && dy != 0 { sp * 181 / 256 } else { sp };
            dx *= v; dy *= v;
            if dx != 0 && !self.shift(dx, 0) && dy == 0 { let _ = self.shift(0, v / 2) || self.shift(0, -v / 2); }
            if dy != 0 && !self.shift(0, dy) && dx == 0 { let _ = self.shift(v / 2, 0) || self.shift(-v / 2, 0); }
        }
        self.s.player.speed = (self.s.player.x - was.0, self.s.player.y - was.1);
        let (tx, ty) = self.s.player.tile();
        if let Some(e) = self.s.world.at(tx, ty) { let q = &self.p.ents[e.p as usize]; if q.kind == Kind::Belt { let (d, v) = (e.dir as usize, q.speed); self.shift(DX[d] * v, DY[d] * v); } }
        if self.s.world.tick % 15 == 0 { self.s.world.chart(tx, ty); }
        if self.s.player.left && self.s.player.aim_world { self.build_at_aim(); }
        self.mine_tick();
        self.craft_tick();
    }

    /// The entity under a world position, or None.
    pub fn entity_under(&self, wx: i32, wy: i32) -> u32 { self.s.world.id_at(wx.div_euclid(T), wy.div_euclid(T)) }

    fn mine_tick(&mut self) {
        let pl = &self.s.player;
        if !pl.right || !pl.aim_world { self.s.player.mining = None; self.s.player.mine_prog = 0; return; }
        if self.loot() { return; }
        let pl = &self.s.player;
        let (tx, ty) = (pl.aim.0.div_euclid(T), pl.aim.1.div_euclid(T));
        let id = self.entity_under(pl.aim.0, pl.aim.1);
        if self.s.world.get(id).map_or(false, |e| matches!(self.p.ents[e.p as usize].kind, Kind::Nest | Kind::Worm)) { return; }
        let target = if id != 0 { if !self.in_reach(id) { self.say("Too far away to mine"); None } else { Some((id, 0, 0)) } }
            else if World::ix(tx, ty).map_or(false, |i| self.s.world.ore[i].n > 0 && self.s.world.ore[i].item != self.p.crude) {
                if self.dist_to(tx * T + T / 2, ty * T + T / 2) * 10 <= self.p.character.resource_reach_x10 * T { Some((0, tx, ty)) } else { self.say("Too far away to mine: walk closer to the ore"); None }
            } else { None };
        if target != self.s.player.mining { self.s.player.mining = target; self.s.player.mine_prog = 0; }
        let Some((id, x, y)) = target else { return };
        let speed = self.p.character.mining_speed_pm * self.s.player.mining_pct / 100;
        self.s.player.mine_prog += speed;
        let need = self.mine_need();
        if self.s.player.mine_prog < need { return; }
        self.s.player.mine_prog = 0;
        if id == 0 {
            let i = World::ix(x, y).unwrap();
            let item = self.s.world.ore[i].item;
            if self.s.player.add(&self.p.clone(), item, 1) == 0 { self.say("Inventory is full"); return; }
            self.s.world.ore[i].n -= 1;
            self.s.stats.hand_mined[item as usize] += 1;
            self.made(item, 1, false);
        } else { self.mine_entity(id); self.s.player.mining = None; }
    }
    pub fn mine_need(&self) -> i64 { match self.s.player.mining { Some((0, _, _)) => 60_000, Some((id, _, _)) => self.s.world.get(id).map_or(1, |e| self.p.ents[e.p as usize].mine_ticks * 1000), None => 1 } }

    fn mine_entity(&mut self, id: u32) {
        let p = self.p.clone();
        let e = self.s.world.get(id).unwrap().clone();
        let q = &p.ents[e.p as usize];
        let mut gain: Vec<(Id, u32)> = vec![];
        if let Some(i) = q.item { gain.push((i, 1)); }
        for s in e.slots.iter().chain(&e.out).chain(&e.mods).chain([&e.fuel, &e.held]) { if s.n > 0 && !(q.kind == Kind::Turret && std::ptr::eq(s, &e.held)) { gain.push((s.item, s.n)); } }
        // A craft cut short gives its ingredients back.
        if e.active && matches!(q.kind, Kind::Furnace | Kind::Assembler | Kind::Silo) { if let Some(r) = e.recipe { gain.extend(p.recipes[r as usize].solid.iter().copied()); } }
        for t in &e.tracks { for l in &t.lanes { for it in l { gain.push((it.0, 1)); } } }
        let mut trial = self.s.player.clone();
        for (i, n) in &gain { if trial.add(&p, *i, *n) < *n { self.say("Inventory is full"); return; } }
        if !q.drops.is_empty() { let d = q.drops.clone(); for (i, n) in d { self.s.player.add(&p, i, n); self.s.stats.hand_mined[i as usize] += n as u64; self.made(i, n, false); } }
        for (i, n) in gain { self.s.player.add(&p, i, n); }
        self.s.world.remove(id);
    }

    /// What the hand would build, where, for the current aim: (entity, x, y, direction).
    pub fn ghost(&self) -> Option<(Id, i32, i32, u8)> {
        let e = self.s.player.hand.get().and_then(|i| self.p.items[i as usize].place)?;
        let dir = match self.p.ents[e as usize].kind { k if !turns(k) || (k == Kind::Assembler && layout_free(&self.p, e)) => 0, _ => self.s.player.hand_dir };
        let (w, h) = World::dims(&self.p, e, dir);
        let (ax, ay) = self.s.player.aim;
        let x = if w % 2 == 1 { ax.div_euclid(T) - w / 2 } else { (ax + T / 2).div_euclid(T) - w / 2 };
        let y = if h % 2 == 1 { ay.div_euclid(T) - h / 2 } else { (ay + T / 2).div_euclid(T) - h / 2 };
        Some((e, x, y, dir))
    }
    /// Why the thing in hand cannot be built at the aim, or None.
    pub fn ghost_problem(&self) -> Option<&'static str> {
        let (e, x, y, dir) = self.ghost()?;
        let (w, h) = World::dims(&self.p, e, dir);
        if self.dist_to(x * T + w * T / 2, y * T + h * T / 2) > self.p.character.reach * T { return Some("Too far away to build"); }
        if self.replaceable(e, x, y, dir) { return None; }
        if let Some(b) = self.s.world.blocked(&self.p, e, x, y, dir) { return Some(b); }
        let mut e2 = Ent { p: e, x, y, w, h, dir, ..Ent::default() }; e2.fl = vec![(0, 0); 2];
        if let Some((a, b)) = would_mix(&self.s.world, &self.p, &self.layout, &e2) { let _ = (a, b); return Some("That would join pipes holding different fluids"); }
        // Not on top of the character, unless it can be walked over.
        if let Some(i) = inset(self.p.ents[e as usize].kind, w) {
            let (px, py) = (self.s.player.x, self.s.player.y);
            if px + HALF > x * T + i && px - HALF < (x + w) * T - i && py + HALF > y * T + i && py - HALF < (y + h) * T - i { return Some("You are standing in the way"); }
        }
        if self.s.combat.units.iter().any(|u| u.x + HALF > x * T && u.x - HALF < (x + w) * T && u.y + HALF > y * T && u.y - HALF < (y + h) * T) && inset(self.p.ents[e as usize].kind, w).is_some() { return Some("A creature is in the way"); }
        None
    }
    /// Belts over belts, inserters over inserters and so on are swapped in place.
    fn replaceable(&self, e: Id, x: i32, y: i32, dir: u8) -> bool {
        let Some(o) = self.s.world.at(x, y) else { return false };
        let (a, b) = (&self.p.ents[e as usize], &self.p.ents[o.p as usize]);
        let same = a.kind == b.kind || (is_belt(a.kind) && is_belt(b.kind) && a.w == 1 && b.w == 1);
        same && a.crafts.first() == b.crafts.first() && matches!(a.kind, Kind::Belt | Kind::Underground | Kind::Splitter | Kind::Inserter | Kind::Chest | Kind::Furnace | Kind::Assembler) && (o.x, o.y) == (x, y) && (o.w, o.h) == World::dims(&self.p, e, dir) && (o.p != e || (o.dir != dir && matches!(a.kind, Kind::Belt | Kind::Inserter | Kind::Splitter)))
    }

    pub fn drag_build(&mut self) { self.build_at_aim(); }
    fn build_at_aim(&mut self) {
        let Some((e, x, y, _)) = self.ghost() else { return };
        if self.s.player.last_built == Some((x, y)) { return; }
        let q = &self.p.ents[e as usize];
        // While dragging, poles are spaced as far apart as their wires allow.
        if q.kind == Kind::Pole { if let Some((lx, ly)) = self.s.player.last_built { let d = ((x - lx).pow(2) + (y - ly).pow(2)) * 100; let step = q.wire_x10 - 5; if d < (step - 10).max(10).pow(2) { return; } } }
        self.build(true);
    }
    /// Build what is in hand at the aim. Returns whether it worked.
    pub fn build(&mut self, quiet: bool) -> bool {
        let Some((e, x, y, mut dir)) = self.ghost() else { return false };
        if let Some(why) = self.ghost_problem() { if !quiet { self.say(why); } return false; }
        let p = self.p.clone();
        let item = self.s.player.hand.item;
        let kind = p.ents[e as usize].kind;
        if self.s.world.at(x, y).is_some() {
            let old = self.s.world.at(x, y).unwrap().clone();
            if old.p == e { let o = self.s.world.get_mut(old.id).unwrap(); o.dir = dir; self.s.world.version += 1; self.s.player.last_built = Some((x, y)); return true; }
            self.s.world.remove(old.id);
            let id = self.s.world.place_raw(&p, e, x, y, dir);
            let n = self.s.world.get_mut(id).unwrap();
            n.slots = old.slots; n.out = old.out; n.fuel = old.fuel; n.recipe = old.recipe; n.held = old.held;
            if n.tracks.len() == old.tracks.len() { n.tracks = old.tracks; }
            if kind == Kind::Chest { let k = p.ents[e as usize].slots; let extra: Vec<Stack> = n.slots.drain(k.min(n.slots.len())..).collect(); n.slots.resize(k, Stack::default()); for s in extra { if s.n > 0 { self.s.player.add(&p, s.item, s.n); } } }
            n.fl = old.fl;
            // Modules move across as far as there are slots; a recipe the new machine cannot make is dropped.
            let mut spare = old.mods; let k = n.mods.len().min(spare.len()); for (i, m) in spare.drain(..k).enumerate() { n.mods[i] = m; }
            for m in spare { if m.n > 0 { self.s.player.add(&p, m.item, m.n); } }
            if kind == Kind::Assembler && old.recipe.map_or(false, |r| !p.makes(e, r as usize)) { for b in self.set_recipe(id, None) { self.s.player.add(&p, b.item, b.n); } }
            if let Some(i) = p.ents[old.p as usize].item { self.s.player.add(&p, i, 1); }
        } else {
            // The second end of an underground comes out if the first is in line behind it.
            let mut entrance = true;
            if kind == Kind::Underground {
                let d = dir as usize;
                for k in 1..=p.ents[e as usize].range { if let Some(o) = self.s.world.at(x - DX[d] * k, y - DY[d] * k) { if o.p == e && o.dir == dir { entrance = !(o.entrance && o.pair == 0); break; } } }
            }
            let id = self.s.world.place_raw(&p, e, x, y, dir);
            self.s.world.get_mut(id).unwrap().entrance = entrance;
            if kind == Kind::Pole { self.s.world.wire_up(&p, id); }
            if kind == Kind::PipeGround { dir = (dir + 2) % 4; self.s.player.hand_dir = dir; }
            // Items lying where it stands are picked up.
            let (w, h) = World::dims(&p, e, self.s.world.get(id).unwrap().dir);
            for ty in y..y + h { for tx in x..x + w { if let Some(i) = self.s.world.ground.remove(&(tx, ty)) { self.s.player.add(&p, i, 1); } } }
        }
        self.s.player.hand.n -= 1;
        if self.s.player.hand.n == 0 { let k = self.s.player.take(item, p.stack(item)); self.s.player.hand = Stack::new(item, k); }
        self.s.player.last_built = Some((x, y));
        let name = p.ents[e as usize].id.clone();
        *self.s.stats.built.entry(name.clone()).or_insert(0) += 1;
        self.first(format!("built:{name}"));
        self.refresh();
        true
    }

    pub fn rotate_entity(&mut self, id: u32, back: bool) {
        let p = self.p.clone();
        let Some(e) = self.s.world.get_mut(id) else { return };
        let q = &p.ents[e.p as usize];
        let piped = e.recipe.map_or(false, |r| p.recipes[r as usize].has_fluid());
        if !matches!(q.kind, Kind::Belt | Kind::Underground | Kind::Splitter | Kind::Inserter | Kind::Drill | Kind::Pumpjack | Kind::Tank | Kind::Mover) && !(q.kind == Kind::Assembler && (piped || !layout_free(&p, e.p))) { return; }
        if q.kind == Kind::Underground { e.entrance = !e.entrance; e.dir = (e.dir + 2) % 4; } else { let by = if q.w != q.h { 2 } else if back { 3 } else { 1 }; e.dir = (e.dir + by) % 4; }
        self.s.world.version += 1;
    }

    pub fn put_hand_away(&mut self) {
        let h = self.s.player.hand;
        if h.n == 0 { return; }
        let k = self.s.player.add(&self.p.clone(), h.item, h.n);
        self.s.player.hand.n -= k;
    }
    pub fn grab(&mut self, item: Id) {
        self.put_hand_away();
        if self.s.player.hand.n > 0 { return; }
        let k = self.s.player.take(item, self.p.stack(item));
        self.s.player.hand = Stack::new(item, k);
    }

    pub fn pick_ground(&mut self) {
        let (x, y) = self.s.player.tile();
        let p = self.p.clone();
        for ty in y - 2..=y + 2 { for tx in x - 2..=x + 2 {
            if let Some(i) = self.s.world.ground.get(&(tx, ty)).copied() { if self.s.player.add(&p, i, 1) == 1 { self.s.world.ground.remove(&(tx, ty)); } }
            let id = self.s.world.id_at(tx, ty);
            if id != 0 && is_belt(p.ents[self.s.world.get(id).unwrap().p as usize].kind) {
                let t = track_at(&p, self.s.world.get(id).unwrap(), tx, ty);
                for l in 0..2 { if let Some(it) = self.s.world.get_mut(id).unwrap().tracks[t].lanes[l].pop() { if self.s.player.add(&p, it.0, 1) == 0 { self.s.world.get_mut(id).unwrap().tracks[t].lanes[l].push(it); } } }
            }
        } }
    }

    // ---- crafting by hand ----

    /// Work out how to make one craft of a recipe from `have`, taking what it uses. None if something is missing.
    fn plan(&self, r: usize, times: u32, have: &mut Vec<i64>, steps: &mut Vec<(u16, u32)>, depth: u32) -> bool {
        let rec = &self.p.recipes[r];
        if !rec.hand || !self.s.research.enabled[r] || depth > 12 { return false; }
        for (i, n) in &rec.ingr {
            let need = *n as i64 * times as i64;
            let gap = need - have[*i as usize];
            if gap > 0 {
                let Some(sub) = self.p.recipe_for(*i) else { return false };
                let c = self.p.recipes[sub].count as i64;
                let k = (gap + c - 1) / c;
                if !self.plan(sub, k as u32, have, steps, depth + 1) { return false; }
                have[*i as usize] += k * c;
            }
            have[*i as usize] -= need;
        }
        steps.push((r as u16, times));
        true
    }
    pub fn stock(&self) -> Vec<i64> { let mut v = vec![0i64; self.p.items.len()]; for s in self.s.player.inv.iter().chain([&self.s.player.hand]) { if s.n > 0 { v[s.item as usize] += s.n as i64; } } v }
    /// How many crafts of a recipe the inventory allows, up to `most`.
    pub fn craftable(&self, r: usize, most: u32) -> u32 {
        let mut have = self.stock();
        let mut k = 0;
        while k < most { let mut t = have.clone(); if !self.plan(r, 1, &mut t, &mut vec![], 0) { break; } have = t; k += 1; }
        k
    }
    pub fn craft(&mut self, r: usize, times: u32) -> u32 {
        let p = self.p.clone();
        let mut done = 0;
        for _ in 0..times {
            let before = self.stock();
            let mut have = before.clone();
            let mut steps = vec![];
            if !self.plan(r, 1, &mut have, &mut steps, 0) { break; }
            let (mut used, mut spare) = (vec![], vec![]);
            for i in 0..have.len() { let d = have[i] - before[i]; if d < 0 { used.push((i as Id, -d as u32)); } else if d > 0 { spare.push((i as Id, d as u32)); } }
            for (i, n) in &used {
                let k = self.s.player.take(*i, *n);
                if k < *n { self.s.player.hand.n -= n - k; }
            }
            self.s.player.jobs.push(Job { recipe: r as u16, steps, used, spare, prog: 0 });
            done += 1;
        }
        if done == 0 { let name = &p.items[p.recipes[r].item as usize].name; self.say(format!("Not enough ingredients to craft {name}")); }
        done
    }
    pub fn cancel_job(&mut self, i: usize) {
        if i >= self.s.player.jobs.len() { return; }
        let j = self.s.player.jobs.remove(i);
        for (k, n) in j.used { self.s.player.add(&self.p.clone(), k, n); }
    }
    pub fn job_ticks(&self, j: &Job) -> i64 { j.steps.iter().map(|(r, n)| self.p.recipes[*r as usize].ticks * *n as i64).sum() }
    fn craft_tick(&mut self) {
        let Some(j) = self.s.player.jobs.first() else { return };
        if j.prog + 1 < self.job_ticks(j) { self.s.player.jobs[0].prog += 1; return; }
        let j = self.s.player.jobs[0].clone();
        let p = self.p.clone();
        let rec = &p.recipes[j.recipe as usize];
        let mut trial = self.s.player.clone();
        if trial.add(&p, rec.item, rec.count) < rec.count { self.say("Inventory is full: crafting has stopped"); return; }
        self.s.player.jobs.remove(0);
        self.s.player.add(&p, rec.item, rec.count);
        for (i, n) in &j.spare { self.s.player.add(&p, *i, *n); }
        for (r, n) in &j.steps { let q = &p.recipes[*r as usize]; self.made(q.item, q.count * n, false); }
    }
}
