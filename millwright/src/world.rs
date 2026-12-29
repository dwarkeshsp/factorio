//! The world: terrain, everything built on it, and where things may be placed.
use crate::proto::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SIZE: i32 = 512;
/// Sub-tile positions are in 1/256 of a tile.
pub const T: i32 = 256;
pub const DX: [i32; 4] = [0, 1, 0, -1];
pub const DY: [i32; 4] = [-1, 0, 1, 0];

#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug)]
pub struct Stack { pub item: Id, pub n: u32 }
impl Stack {
    pub fn new(item: Id, n: u32) -> Stack { Stack { item, n } }
    pub fn get(&self) -> Option<Id> { if self.n > 0 { Some(self.item) } else { None } }
}

/// The two lanes of one belt tile, front item first. Lane 0 is on the left of the direction of travel.
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct Track { pub lanes: [Vec<(Id, i32)>; 2] }

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub enum Status { Idle, Working, NoFuel, NoPower, LowPower, NoIngredients, OutputFull, NoRecipe, NoResources, NoWater, NoSteam, NoScience, NoResearch }
impl Status {
    pub fn text(&self) -> &'static str {
        use Status::*;
        match self {
            Idle => "Idle", Working => "Working", NoFuel => "No fuel", NoPower => "No power: not connected", LowPower => "Low power", NoIngredients => "Waiting for ingredients",
            OutputFull => "Output full", NoRecipe => "No recipe set", NoResources => "No minable resources", NoWater => "No water", NoSteam => "No steam",
            NoScience => "Missing science packs", NoResearch => "No research selected",
        }
    }
    pub fn bad(&self) -> bool { matches!(self, Status::NoFuel | Status::NoPower | Status::LowPower | Status::NoResources) }
}

/// Everything an entity remembers. Fields a kind does not use stay empty.
#[derive(Clone, Serialize, Deserialize)]
pub struct Ent {
    pub id: u32, pub p: Id, pub x: i32, pub y: i32, pub w: i32, pub h: i32, pub dir: u8,
    pub status: Status,
    /// Joules left from the fuel now burning, and the size of that fuel (for the gauge).
    pub energy: i64, pub energy_max: i64,
    pub fuel: Stack, pub slots: Vec<Stack>, pub out: Vec<Stack>, pub recipe: Option<u16>, pub prog: i64, pub active: bool,
    pub tracks: Vec<Track>, pub toggle: [u8; 2],
    /// Underground ends: true for the end that goes down. `pair` is the other end, 0 if none.
    pub entrance: bool, pub pair: u32,
    pub phase: i32, pub held: Stack,
    pub wires: Vec<u32>,
    pub cursor: u32,
    /// Fluid held by each of the entity's fluid boxes, in thousandths of a unit, and whether it is steam.
    pub fl: [i64; 2], pub steam: bool,
}
impl Ent {
    pub fn cx2(&self) -> i32 { self.x * 2 + self.w }
    pub fn cy2(&self) -> i32 { self.y * 2 + self.h }
    pub fn covers(&self, x: i32, y: i32) -> bool { x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h }
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Ore { pub item: Id, pub n: u32 }

#[derive(Clone, Serialize, Deserialize)]
pub struct World {
    pub seed: u64, pub tick: u64,
    pub water: Vec<bool>, pub ore: Vec<Ore>, pub grid: Vec<u32>, pub ents: Vec<Option<Ent>>, pub free: Vec<u32>,
    pub ground: BTreeMap<(i32, i32), Id>,
    pub charted: Vec<bool>,
    pub start: (i32, i32),
    /// Bumped whenever something is built or removed, so cached layouts know to refresh.
    pub version: u64,
}

pub fn hash(seed: u64, x: i32, y: i32) -> u32 {
    let mut h = seed ^ (x as u32 as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ (y as u32 as u64).wrapping_mul(0xC2B2AE3D27D4EB4F);
    h ^= h >> 30; h = h.wrapping_mul(0xBF58476D1CE4E5B9); h ^= h >> 27; h = h.wrapping_mul(0x94D049BB133111EB); h ^= h >> 31;
    h as u32
}
/// Smooth integer noise in 0..1024 with features about `cell` tiles wide.
fn noise(seed: u64, x: i32, y: i32, cell: i32) -> i32 {
    let (gx, gy) = (x.div_euclid(cell), y.div_euclid(cell));
    let (fx, fy) = (x.rem_euclid(cell) * 1024 / cell, y.rem_euclid(cell) * 1024 / cell);
    let s = |t: i32| ((t as i64 * t as i64 * (3 * 1024 - 2 * t as i64)) >> 20) as i32;
    let (sx, sy) = (s(fx), s(fy));
    let v = |a, b| (hash(seed, gx + a, gy + b) & 1023) as i32;
    let top = v(0, 0) + (v(1, 0) - v(0, 0)) * sx / 1024;
    let bot = v(0, 1) + (v(1, 1) - v(0, 1)) * sx / 1024;
    top + (bot - top) * sy / 1024
}
pub fn isqrt(n: i64) -> i64 { if n <= 0 { return 0; } let mut x = (n as f64).sqrt() as i64; while x * x > n { x -= 1; } while (x + 1) * (x + 1) <= n { x += 1; } x }

impl World {
    pub fn ix(x: i32, y: i32) -> Option<usize> { if x >= 0 && y >= 0 && x < SIZE && y < SIZE { Some((y * SIZE + x) as usize) } else { None } }
    pub fn is_water(&self, x: i32, y: i32) -> bool { World::ix(x, y).map_or(true, |i| self.water[i]) }
    pub fn at(&self, x: i32, y: i32) -> Option<&Ent> { World::ix(x, y).and_then(|i| self.get(self.grid[i])) }
    pub fn id_at(&self, x: i32, y: i32) -> u32 { World::ix(x, y).map_or(0, |i| self.grid[i]) }
    pub fn get(&self, id: u32) -> Option<&Ent> { if id == 0 { None } else { self.ents.get(id as usize).and_then(|e| e.as_ref()) } }
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Ent> { if id == 0 { None } else { self.ents.get_mut(id as usize).and_then(|e| e.as_mut()) } }
    pub fn iter(&self) -> impl Iterator<Item = &Ent> { self.ents.iter().filter_map(|e| e.as_ref()) }

    pub fn generate(p: &Protos, seed: u64) -> World {
        let n = (SIZE * SIZE) as usize;
        let c = SIZE / 2;
        let mut w = World { seed, tick: 0, water: vec![false; n], ore: vec![Ore::default(); n], grid: vec![0; n], ents: vec![None], free: vec![], ground: BTreeMap::new(),
            charted: vec![false; (SIZE / 32 * SIZE / 32) as usize], start: (c, c), version: 1 };
        // Eight compass points, shuffled by the seed, hold the starting lake and the starting ore fields.
        let mut spots: Vec<usize> = (0..8).collect();
        for i in (1..8).rev() { spots.swap(i, hash(seed ^ 77, i as i32, 3) as usize % (i + 1)); }
        const DIRS: [(i32, i32); 8] = [(0, -10), (7, -7), (10, 0), (7, 7), (0, 10), (-7, 7), (-10, 0), (-7, -7)];
        let spot = |k: usize, r: i32| (c + DIRS[spots[k]].0 * r / 10, c + DIRS[spots[k]].1 * r / 10);
        let lake = spot(0, 58);
        for y in 0..SIZE { for x in 0..SIZE {
            let i = (y * SIZE + x) as usize;
            let far = isqrt(((x - c) as i64).pow(2) + ((y - c) as i64).pow(2)) as i32;
            let l = isqrt(((x - lake.0) as i64).pow(2) + ((y - lake.1) as i64).pow(2)) as i32;
            let wob = noise(seed ^ 11, x, y, 9) * 8 / 1024;
            w.water[i] = l + wob < 21 || (far > 95 && noise(seed ^ 5, x, y, 38) + noise(seed ^ 6, x, y, 13) / 4 > 1010);
        } }
        let ores = [(p.item("iron-ore"), 1, 34, 14, 420u32), (p.item("copper-ore"), 2, 40, 12, 380), (p.item("coal"), 3, 38, 12, 380), (p.item("stone"), 4, 44, 9, 300)];
        let mut fields: Vec<(Id, i32, i32, i32, u32)> = ores.iter().map(|&(it, k, r, rad, rich)| { let s = spot(k, r); (it, s.0, s.1, rad, rich) }).collect();
        for k in 0..36 {
            let (x, y) = ((hash(seed ^ 21, k, 0) % SIZE as u32) as i32, (hash(seed ^ 21, k, 1) % SIZE as u32) as i32);
            if (x - c).abs().max((y - c).abs()) < 95 { continue; }
            fields.push((ores[[0usize, 0, 1, 2, 3][k as usize % 5]].0, x, y, 11 + (hash(seed ^ 21, k, 2) % 9) as i32, 900 + hash(seed ^ 21, k, 3) % 1200));
        }
        for (it, fx, fy, rad, rich) in fields {
            for y in fy - rad - 4..fy + rad + 5 { for x in fx - rad - 4..fx + rad + 5 {
                if let Some(i) = World::ix(x, y) {
                    let d = isqrt(((x - fx) as i64).pow(2) + ((y - fy) as i64).pow(2)) as i32 + noise(seed ^ it as u64, x, y, 5) * 5 / 1024 - 2;
                    if d < rad && !w.water[i] && w.ore[i].n == 0 { w.ore[i] = Ore { item: it, n: rich * (rad - d + 3) as u32 / rad as u32 + hash(seed, x, y) % 40 }; }
                }
            } }
        }
        for y in 1..SIZE - 2 { for x in 1..SIZE - 2 {
            let i = (y * SIZE + x) as usize;
            if w.water[i] || w.ore[i].n > 0 || w.grid[i] != 0 { continue; }
            let near = (x - c).abs().max((y - c).abs());
            if near < 7 { continue; }
            let f = noise(seed ^ 31, x, y, 24);
            let h = hash(seed ^ 32, x, y) % 1000;
            if f > 640 && h < ((f - 600) as u32).min(260) { w.place_raw(p, p.ent("tree"), x, y, 0); }
            else if h == 999 && !w.water[i + 1] && !w.is_water(x, y + 1) && !w.is_water(x + 1, y + 1) && w.id_at(x + 1, y) == 0 && w.id_at(x, y + 1) == 0 && w.id_at(x + 1, y + 1) == 0 { w.place_raw(p, p.ent("rock"), x, y, 0); }
        } }
        w.chart(c, c);
        w
    }

    /// Reveal the map around a tile, as a walking character does.
    pub fn chart(&mut self, x: i32, y: i32) {
        let k = SIZE / 32;
        for cy in y / 32 - 2..=y / 32 + 2 { for cx in x / 32 - 2..=x / 32 + 2 { if cx >= 0 && cy >= 0 && cx < k && cy < k { self.charted[(cy * k + cx) as usize] = true; } } }
    }
    pub fn is_charted(&self, x: i32, y: i32) -> bool { World::ix(x, y).is_some() && self.charted[(y / 32 * (SIZE / 32) + x / 32) as usize] }

    pub fn dims(p: &Protos, e: Id, dir: u8) -> (i32, i32) { let q = &p.ents[e as usize]; if dir % 2 == 1 { (q.h, q.w) } else { (q.w, q.h) } }

    pub fn place_raw(&mut self, p: &Protos, e: Id, x: i32, y: i32, dir: u8) -> u32 {
        let (w, h) = World::dims(p, e, dir);
        let q = &p.ents[e as usize];
        let id = match self.free.pop() { Some(i) => i, None => { self.ents.push(None); self.ents.len() as u32 - 1 } };
        let (slots, out, tracks) = match q.kind {
            Kind::Chest => (q.slots, 0, 0), Kind::Furnace => (1, 1, 0), Kind::Assembler => (0, 1, 0), Kind::Lab => (lab_packs(p).len(), 0, 0),
            Kind::Belt | Kind::Underground => (0, 0, 1), Kind::Splitter => (0, 0, 2), Kind::Boiler | Kind::Engine => (0, 0, 0), _ => (0, 0, 0),
        };
        let ent = Ent { id, p: e, x, y, w, h, dir, status: Status::Idle, energy: 0, energy_max: 0, fuel: Stack::default(), slots: vec![Stack::default(); slots], out: vec![Stack::default(); out],
            recipe: None, prog: 0, active: false, tracks: vec![Track::default(); tracks], toggle: [0; 2], entrance: true, pair: 0, phase: 0, held: Stack::default(), wires: vec![], cursor: 0, fl: [0; 2], steam: false };
        for ty in y..y + h { for tx in x..x + w { self.grid[(ty * SIZE + tx) as usize] = id; } }
        self.ents[id as usize] = Some(ent);
        self.version += 1;
        id
    }

    pub fn remove(&mut self, id: u32) -> Option<Ent> {
        let e = self.ents.get_mut(id as usize)?.take()?;
        for ty in e.y..e.y + e.h { for tx in e.x..e.x + e.w { self.grid[(ty * SIZE + tx) as usize] = 0; } }
        for w in &e.wires { if let Some(o) = self.get_mut(*w) { o.wires.retain(|k| *k != id); } }
        self.free.push(id);
        self.version += 1;
        Some(e)
    }

    /// Why an entity cannot go here, or None if it can.
    pub fn blocked(&self, p: &Protos, e: Id, x: i32, y: i32, dir: u8) -> Option<&'static str> {
        let (w, h) = World::dims(p, e, dir);
        let kind = p.ents[e as usize].kind;
        for ty in y..y + h { for tx in x..x + w {
            if World::ix(tx, ty).is_none() { return Some("Outside the map"); }
            if self.id_at(tx, ty) != 0 { return Some("Something is in the way"); }
        } }
        if kind == Kind::Pump {
            // The outlet end stands on the shore, the other end in the water.
            let (ox, oy) = pump_outlet(x, y, dir);
            let (ix, iy) = (ox - DX[dir as usize], oy - DY[dir as usize]);
            if self.is_water(ox, oy) || !self.is_water(ix, iy) { return Some("Must be placed on a shore, with its outlet on land"); }
            return None;
        }
        for ty in y..y + h { for tx in x..x + w { if self.is_water(tx, ty) { return Some("Cannot build on water"); } } }
        None
    }

    /// Connect a new pole to the poles in reach, nearest first, skipping any already joined through a neighbour it has just been wired to.
    pub fn wire_up(&mut self, p: &Protos, id: u32) {
        let (cx, cy, reach) = { let e = self.get(id).unwrap(); (e.cx2(), e.cy2(), p.ents[e.p as usize].wire_x10) };
        let mut near: Vec<(i64, u32)> = self.iter().filter(|o| o.id != id && p.ents[o.p as usize].kind == Kind::Pole).filter_map(|o| {
            let d2 = ((o.cx2() - cx) as i64).pow(2) + ((o.cy2() - cy) as i64).pow(2);
            let r = reach.min(p.ents[o.p as usize].wire_x10) as i64;
            if d2 * 100 <= 4 * r * r { Some((d2, o.id)) } else { None }
        }).collect();
        near.sort();
        let mut linked: Vec<u32> = vec![];
        for (_, o) in near {
            if self.get(o).unwrap().wires.iter().any(|k| linked.contains(k)) { continue; }
            linked.push(o);
            self.get_mut(o).unwrap().wires.push(id);
        }
        self.get_mut(id).unwrap().wires = linked;
    }
}

pub fn lab_packs(p: &Protos) -> Vec<Id> { let mut v = vec![]; for t in &p.techs { for k in &t.packs { if !v.contains(k) { v.push(*k); } } } v }
/// The land tile of an offshore pump.
pub fn pump_outlet(x: i32, y: i32, dir: u8) -> (i32, i32) { match dir { 0 => (x, y), 1 => (x + 1, y), 2 => (x, y + 1), _ => (x, y) } }
