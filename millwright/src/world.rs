//! The world: terrain, everything built on it, and where things may be placed.
use crate::proto::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SIZE: i32 = 2048;
/// Maps were once this wide. The middle of a map is still made as it was then, for the plans and starts that lie on it.
pub const OLD: i32 = 1024;
const RIM: i32 = (SIZE - OLD) / 2;
/// A day is this many ticks; a game begins at noon.
pub const DAY: u64 = 25_200;
/// How bright the sun is, 0 to 1000: full for half the day, dark for a tenth of it, with a fifth each for dusk and dawn.
pub fn daylight(tick: u64) -> i64 { let t = (tick % DAY) as i64; let dusk = (11_340 - t) * 1000 / 5040; let dawn = (t - 13_860) * 1000 / 5040; dusk.max(dawn).clamp(0, 1000) }
/// Sub-tile positions are in 1/256 of a tile.
pub const T: i32 = 256;
pub const DX: [i32; 4] = [0, 1, 0, -1];
pub const DY: [i32; 4] = [-1, 0, 1, 0];

#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug)]
pub struct Stack {
    pub item: Id, pub n: u32,
    /// Health a building lost before it was picked up, in thousandths: the average over the stack.
    #[serde(default, skip_serializing_if = "unhurt")] pub hurt: u32,
}
fn unhurt(h: &u32) -> bool { *h == 0 }
impl Stack {
    pub fn new(item: Id, n: u32) -> Stack { Stack { item, n, hurt: 0 } }
    /// `n` of the same, as worn as these.
    pub fn some(&self, n: u32) -> Stack { Stack { n, ..*self } }
    /// Put `k` more on top, or start the stack with them. Damage is shared out over all of it.
    pub fn pour(&mut self, more: Stack, k: u32) {
        let hurt = if self.n == 0 { more.hurt } else { ((self.n as u64 * self.hurt as u64 + k as u64 * more.hurt as u64) / (self.n + k).max(1) as u64) as u32 };
        *self = Stack { item: more.item, n: self.n + k, hurt };
    }
    pub fn get(&self) -> Option<Id> { if self.n > 0 { Some(self.item) } else { None } }
}

/// The two lanes of one belt tile, front item first. Lane 0 is on the left of the direction of travel.
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct Track { pub lanes: [Vec<(Id, i32)>; 2] }

#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug)]
pub enum Status { #[default] Idle, Working, NoFuel, NoPower, LowPower, NoIngredients, OutputFull, NoRecipe, NoResources, NoWater, NoSteam, NoScience, NoResearch, NoFluid, WrongFluid, Ready, Marked, NoAmmo, TooCold, TooLong, NoAcid, Disabled }
impl Status {
    pub fn text(&self) -> &'static str {
        use Status::*;
        match self {
            Idle => "Idle", Working => "Working", NoFuel => "No fuel", NoPower => "No power: not connected", LowPower => "Low power", NoIngredients => "Waiting for ingredients",
            OutputFull => "Output full", NoRecipe => "No recipe set", NoResources => "No minable resources", NoWater => "No water", NoSteam => "No steam",
            NoScience => "Missing science packs", NoResearch => "No research selected", NoAmmo => "No ammunition", TooCold => "Too cold: works from 500 °C", TooLong => "Pipeline over 320 tiles long: it needs a pump", NoAcid => "No sulfuric acid", Disabled => "Disabled by circuit network",
            NoFluid => "Waiting for fluid", WrongFluid => "Wrong fluid in the pipe", Ready => "Rocket ready to launch", Marked => "Stopped: marked for removal",
        }
    }
    pub fn bad(&self) -> bool { matches!(self, Status::NoFuel | Status::NoPower | Status::LowPower | Status::NoResources | Status::WrongFluid | Status::NoAmmo | Status::TooLong | Status::NoAcid) }
}

/// What a player has set on an inserter, splitter or chest.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Setup {
    /// Items an inserter moves (or, with `except`, leaves alone); the one item a splitter sends to its preferred side.
    pub filters: Vec<Id>, pub except: bool,
    /// A splitter's preferred input and output: -1 left of travel, 1 right, 0 neither.
    pub prio: [i8; 2],
    /// How many of a chest's slots machines may fill, and the most an inserter's hand may hold (0: all it can).
    pub limit: Option<u16>, pub hand: u8,
    /// A silo that launches as soon as it can.
    #[serde(default)] pub auto: bool,
    /// What a requester or buffer chest asks the logistic robots for, whether it may be served from buffer chests, and whether they take away the rest.
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub asks: Vec<(Id, u32)>, #[serde(default, skip_serializing_if = "no")] pub from_buffers: bool, #[serde(default, skip_serializing_if = "no")] pub trash: bool,
    /// A train stop's name and the rest that is set on it.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub stop: Option<Box<crate::dispatch::Halt>>,
    /// What it does with red and green wires, and what only combinators, lamps and the like have.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub circuit: Option<Box<crate::circuits::Circuit>>,
    /// How far a mine lies from the middle of its tile: they keep to no grid.
    #[serde(default, skip_serializing_if = "level")] pub nudge: (i16, i16),
    /// The enemies a turret aims at first, best first, and whether it leaves all others alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub targets: Vec<crate::aims::Prey>, #[serde(default, skip_serializing_if = "no")] pub only_targets: bool,
    /// The most of each of those that may stay, and further groups of requests.
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub caps: Vec<(Id, u32)>, #[serde(default, skip_serializing_if = "Vec::is_empty")] pub groups: Vec<crate::personal::Section>,
    /// The fewest idle robots a roboport wants to have in it: those that carry, and those that build.
    #[serde(default, skip_serializing_if = "idle")] pub berths: [u16; 2],
    /// Roboports with the same name here want the same.
    #[serde(default, skip_serializing_if = "String::is_empty")] pub berth_name: String,
    /// What its wires have it do just now, and what was set by hand meanwhile.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub told: Option<Box<Told>>,
}
/// Signals rule only while the wire is there: what they cover up is kept here, and what they ask for comes on top of the chest's own requests.
#[derive(Clone, PartialEq, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Told {
    #[serde(skip_serializing_if = "Vec::is_empty")] pub asks: Vec<(Id, u32)>,
    #[serde(skip_serializing_if = "Option::is_none")] pub filters: Option<Vec<Id>>, #[serde(skip_serializing_if = "Option::is_none")] pub hand: Option<u8>,
    pub prio: [Option<i8>; 2],
    #[serde(skip_serializing_if = "Option::is_none")] pub targets: Option<Vec<crate::aims::Prey>>, #[serde(skip_serializing_if = "Option::is_none")] pub only_targets: Option<bool>,
}
fn idle(b: &[u16; 2]) -> bool { *b == [0, 0] }
pub fn no(b: &bool) -> bool { !*b }
fn level(n: &(i16, i16)) -> bool { *n == (0, 0) }
fn nil(n: &i64) -> bool { *n == 0 }
fn none(n: &u32) -> bool { *n == 0 }
impl Setup {
    /// The settings as they were made by hand, without what the wires say.
    pub fn by_hand(&self) -> Setup {
        let mut s = self.clone();
        if let Some(t) = s.told.take() {
            if let Some(v) = t.filters { s.filters = v; }
            if let Some(v) = t.hand { s.hand = v; }
            for k in 0..2 { if let Some(v) = t.prio[k] { s.prio[k] = v; } }
            if let Some(v) = t.targets { s.targets = v; }
            if let Some(v) = t.only_targets { s.only_targets = v; }
        }
        s
    }
    pub fn plain(&self) -> bool { *self == Setup::default() }
    /// Does an inserter's filter let this through?
    pub fn passes(&self, i: Id) -> bool { (self.filters.is_empty() && (self.except || !self.told_filters())) || !self.filters.is_empty() && self.filters.contains(&i) != self.except }
    /// Do signals choose the filters? Then none chosen means that nothing passes.
    fn told_filters(&self) -> bool { self.circuit.as_ref().map_or(false, |c| c.has(crate::circuits::Op::SetFilters)) }
    /// The slots of a chest that machines may fill.
    pub fn open(&self, n: usize) -> usize { self.limit.map_or(n, |k| (k as usize).min(n)) }
}

/// Everything an entity remembers. Fields a kind does not use stay empty.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Ent {
    pub id: u32, pub p: Id, pub x: i32, pub y: i32, pub w: i32, pub h: i32, pub dir: u8,
    /// Built as its mirror image, left for right as seen facing north.
    #[serde(default, skip_serializing_if = "no")] pub flip: bool,
    pub status: Status,
    /// Joules left from the fuel now burning, and the size of that fuel (for the gauge).
    pub energy: i64, pub energy_max: i64,
    pub fuel: Stack, pub slots: Vec<Stack>, pub out: Vec<Stack>, pub recipe: Option<u16>, pub prog: i64, pub active: bool,
    pub tracks: Vec<Track>, pub toggle: [u8; 2],
    /// Underground ends: true for the end that goes down. `pair` is the other end, 0 if none.
    pub entrance: bool, pub pair: u32,
    pub phase: i32, pub held: Stack,
    /// Items a launched rocket is still to send back.
    #[serde(default, skip_serializing_if = "none")] pub back: u32,
    pub wires: Vec<u32>,
    /// Red and green wires, and copper ones to power switches.
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub cables: Vec<crate::circuits::Cable>,
    pub cursor: u32,
    /// What each fluid box holds: the fluid and its amount in thousandths of a unit. A crafting machine has one box for each
    /// fluid of its recipe, inputs first. Pipes and tanks show their share of the pipe network as it was when last rebuilt.
    pub fl: Vec<(Id, i64)>,
    /// Heat held above that of the surroundings, for reactors and what they warm; and heat in the steam that `fl` holds. In joules.
    #[serde(default, skip_serializing_if = "nil")] pub heat: i64, #[serde(default, skip_serializing_if = "nil")] pub hot: i64,
    /// Modules in place, and progress towards the next free product, in ten-thousandths.
    pub mods: Vec<Stack>, pub bonus: i64,
    #[serde(default, skip_serializing_if = "Setup::plain")] pub setup: Setup,
}
/// Does a mine with its middle here lie on a building's ground? A mine is four fifths of a tile wide, and buildings leave a little room.
pub fn juts(m: (i32, i32), b: (i32, i32, i32, i32)) -> bool { let k = T * 3 / 10; m.0 > b.0 * T - k && m.0 < (b.0 + b.2) * T + k && m.1 > b.1 * T - k && m.1 < (b.1 + b.3) * T + k }
impl Ent {
    /// Its middle, in 1/256 tiles.
    pub fn mid(&self) -> (i32, i32) { (self.cx2() * T / 2 + self.setup.nudge.0 as i32, self.cy2() * T / 2 + self.setup.nudge.1 as i32) }
    pub fn cx2(&self) -> i32 { self.x * 2 + self.w }
    pub fn cy2(&self) -> i32 { self.y * 2 + self.h }
    pub fn covers(&self, x: i32, y: i32) -> bool { x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h }
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Ore { pub item: Id, pub n: u32 }

#[derive(Clone, Serialize, Deserialize)]
#[serde(from = "Saved", into = "Saved")]
pub struct World {
    pub seed: u64, pub tick: u64,
    pub water: Vec<bool>, pub ore: Vec<Ore>, pub grid: Vec<u32>, pub ents: Vec<Option<Ent>>, pub free: Vec<u32>,
    pub ground: BTreeMap<(i32, i32), Id>,
    /// Paving, by the item it was laid from; and how rich each oil well was when it was first pumped.
    pub floor: BTreeMap<(i32, i32), Id>, pub wells: BTreeMap<(i32, i32), u32>,
    pub charted: Vec<bool>,
    /// When each area was last looked at, and nests that have come where nobody looked since.
    pub seen: BTreeMap<u32, u64>, pub unseen: Vec<u32>,
    pub start: (i32, i32),
    /// Bumped whenever something is built or removed, so cached layouts know to refresh.
    pub version: u64,
    /// Everything standing that is not a tree or a rock, in order of id.
    pub built: Vec<u32>,
    /// Belts that may have been changed since belts last moved. Not saved.
    pub touched: Vec<u32>,
    /// Stands for the plan whose window is open: see `standin.rs`.
    pub standin: Option<Box<Ent>>,
    /// Tracks by the tiles they cover, for they may cross. They are not in `grid`. And a number bumped whenever a track, signal or stop comes or goes.
    pub rail_tiles: BTreeMap<u32, Vec<u32>>, pub rail_version: u64,
    /// Health lost by whatever has been damaged, in thousandths, by entity id.
    pub hurt: BTreeMap<u32, i64>,
    /// Items that came onto wired belts this tick, and the last item that moved from one belt to the next. Not saved.
    pub entered: Vec<(u32, Id)>, pub last_moved: Option<Id>, /** May plans go over water, to be filled first? */ pub landfill: bool,
}

/// A world as it is written to a save: long runs of the same thing are counted, and trees and rocks keep only what they need.
#[derive(Serialize, Deserialize)]
struct Saved {
    seed: u64, tick: u64, water: Vec<(u32, bool)>, ore: Vec<(u32, Id, u32)>, count: u32, ents: Vec<Ent>, wild: Vec<(u32, Id, i32, i32, i32)>, free: Vec<u32>,
    ground: Vec<(i32, i32, Id)>, charted: Vec<(u32, bool)>, start: (i32, i32), version: u64,
    /// Nests and worms, which remember more than trees do, and damage.
    /// Tracks, as (id, kind, shape, x, y).
    #[serde(default, skip_serializing_if = "Vec::is_empty")] rails: Vec<(u32, Id, u8, i32, i32)>,
    #[serde(default)] seen: Vec<(u32, u64)>, #[serde(default)] unseen: Vec<u32>, #[serde(default)] nests: Vec<Ent>, #[serde(default)] hurt: BTreeMap<u32, i64>,
    #[serde(default)] floor: Vec<(i32, i32, Id)>, #[serde(default)] wells: Vec<(i32, i32, u32)>,
}
fn runs<T: Copy + PartialEq>(v: &[T]) -> Vec<(u32, T)> { let mut o: Vec<(u32, T)> = vec![]; for x in v { match o.last_mut() { Some(l) if l.1 == *x => l.0 += 1, _ => o.push((1, *x)) } } o }
fn unrun<T: Copy>(v: &[(u32, T)]) -> Vec<T> { v.iter().flat_map(|x| std::iter::repeat(x.1).take(x.0 as usize)).collect() }
impl From<World> for Saved {
    fn from(w: World) -> Saved {
        let is_built: std::collections::HashSet<u32> = w.built.iter().copied().collect();
        let rails: std::collections::BTreeSet<u32> = w.rail_tiles.values().flatten().copied().collect();
        Saved { rails: rails.iter().filter_map(|i| w.get(*i)).map(|e| (e.id, e.p, e.dir, e.x, e.y)).collect(), seed: w.seed, tick: w.tick, water: runs(&w.water), ore: runs(&w.ore.iter().map(|o| (o.item, o.n)).collect::<Vec<_>>()).into_iter().map(|x| (x.0, x.1 .0, x.1 .1)).collect(), count: w.ents.len() as u32,
            wild: w.ents.iter().flatten().filter(|e| !is_built.contains(&e.id) && e.status == Status::Idle).map(|e| (e.id, e.p, e.x, e.y, e.w)).collect(), ents: w.built.iter().filter(|i| !rails.contains(i)).filter_map(|i| w.get(*i).cloned()).collect(), free: w.free,
            ground: w.ground.iter().map(|(k, v)| (k.0, k.1, *v)).collect(), charted: runs(&w.charted), seen: w.seen.into_iter().collect(), unseen: w.unseen, start: w.start, version: w.version,
            nests: w.ents.iter().flatten().filter(|e| !is_built.contains(&e.id) && e.status != Status::Idle).cloned().collect(), hurt: w.hurt,
            floor: w.floor.iter().map(|(k, v)| (k.0, k.1, *v)).collect(), wells: w.wells.iter().map(|(k, v)| (k.0, k.1, *v)).collect() }
    }
}
impl From<Saved> for World {
    fn from(mut s: Saved) -> World {
        // A map from before maps grew keeps its place in the corner; beyond its edges lies water.
        if s.water.iter().map(|x| x.0 as i64).sum::<i64>() == (OLD as i64).pow(2) {
            fn widen<T: Copy>(v: Vec<T>, from: usize, to: usize, fill: T) -> Vec<T> { let mut o = vec![fill; to * to]; for y in 0..from { o[y * to..y * to + from].copy_from_slice(&v[y * from..(y + 1) * from]); } o }
            let (a, b) = (OLD as usize, SIZE as usize);
            s.water = runs(&widen(unrun(&s.water), a, b, true));
            let ore: Vec<(Id, u32)> = s.ore.iter().flat_map(|x| std::iter::repeat((x.1, x.2)).take(x.0 as usize)).collect();
            s.ore = runs(&widen(ore, a, b, (0, 0))).into_iter().map(|x| (x.0, x.1 .0, x.1 .1)).collect();
            s.charted = runs(&widen(unrun(&s.charted), a / 32, b / 32, false));
        }
        let mut w = World { seed: s.seed, tick: s.tick, water: unrun(&s.water), ore: s.ore.iter().flat_map(|x| std::iter::repeat(Ore { item: x.1, n: x.2 }).take(x.0 as usize)).collect(), grid: vec![0; (SIZE * SIZE) as usize], ents: vec![None; s.count as usize], free: s.free,
            ground: s.ground.iter().map(|x| ((x.0, x.1), x.2)).collect(), charted: unrun(&s.charted), seen: s.seen.into_iter().collect(), unseen: s.unseen, start: s.start, version: s.version, built: s.ents.iter().map(|e| e.id).collect(), touched: vec![], standin: None, hurt: s.hurt, rail_tiles: BTreeMap::new(), rail_version: 1, entered: vec![], last_moved: None, landfill: false,
            floor: s.floor.iter().map(|x| ((x.0, x.1), x.2)).collect(), wells: s.wells.iter().map(|x| ((x.0, x.1), x.2)).collect() };
        let wild = s.wild.into_iter().map(|(id, p, x, y, n)| Ent { id, p, x, y, w: n, h: n, ..Ent::default() });
        for e in s.ents.into_iter().chain(s.nests).chain(wild) { for y in e.y..e.y + e.h { for x in e.x..e.x + e.w { w.grid[(y * SIZE + x) as usize] = e.id; } } let i = e.id as usize; w.ents[i] = Some(e); }
        for (id, p, dir, x, y) in s.rails { let q = crate::rails::shape(dir); w.index_rail(id, dir, x, y, true); w.ents[id as usize] = Some(Ent { id, p, x, y, w: q.w, h: q.h, dir, ..Ent::default() }); w.built.push(id); }
        w.built.sort();
        w
    }
}

pub fn hash(seed: u64, x: i32, y: i32) -> u32 {
    let mut h = seed ^ (x as u32 as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ (y as u32 as u64).wrapping_mul(0xC2B2AE3D27D4EB4F);
    h ^= h >> 30; h = h.wrapping_mul(0xBF58476D1CE4E5B9); h ^= h >> 27; h = h.wrapping_mul(0x94D049BB133111EB); h ^= h >> 31;
    h as u32
}
/// Smooth integer noise in 0..1024 with features about `cell` tiles wide.
pub fn noise(seed: u64, x: i32, y: i32, cell: i32) -> i32 {
    let (gx, gy) = (x.div_euclid(cell), y.div_euclid(cell));
    let (fx, fy) = (x.rem_euclid(cell) * 1024 / cell, y.rem_euclid(cell) * 1024 / cell);
    let s = |t: i32| ((t as i64 * t as i64 * (3 * 1024 - 2 * t as i64)) >> 20) as i32;
    let (sx, sy) = (s(fx), s(fy));
    let v = |a, b| (hash(seed, gx + a, gy + b) & 1023) as i32;
    let top = v(0, 0) + (v(1, 0) - v(0, 0)) * sx / 1024;
    let bot = v(0, 1) + (v(1, 1) - v(0, 1)) * sx / 1024;
    top + (bot - top) * sy / 1024
}
/// The radius of a field that covers so many percent of the ground.
fn wider(r: i32, percent: u32) -> i32 { (r as i64 * isqrt(percent as i64 * 100) / 100).max(2) as i32 }
pub fn isqrt(n: i64) -> i64 { if n <= 0 { return 0; } let mut x = (n as f64).sqrt() as i64; while x * x > n { x -= 1; } while (x + 1) * (x + 1) <= n { x += 1; } x }

impl World {
    pub fn ix(x: i32, y: i32) -> Option<usize> { if x >= 0 && y >= 0 && x < SIZE && y < SIZE { Some((y * SIZE + x) as usize) } else { None } }
    pub fn is_water(&self, x: i32, y: i32) -> bool { World::ix(x, y).map_or(true, |i| self.water[i]) }
    pub fn at(&self, x: i32, y: i32) -> Option<&Ent> { World::ix(x, y).and_then(|i| self.get(self.grid[i])) }
    pub fn id_at(&self, x: i32, y: i32) -> u32 { World::ix(x, y).map_or(0, |i| self.grid[i]) }
    pub fn get(&self, id: u32) -> Option<&Ent> { if id == 0 { None } else { match self.ents.get(id as usize) { Some(e) => e.as_ref(), None => self.standin.as_deref().filter(|e| e.id == id) } } }
    /// To change an entity. Belts handed out here are noted, so that a belt at rest is looked at again.
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Ent> {
        if id == 0 { return None; }
        if id as usize >= self.ents.len() { return self.standin.as_deref_mut().filter(|e| e.id == id); }
        let e = self.ents.get_mut(id as usize)?.as_mut()?;
        if !e.tracks.is_empty() && self.touched.last() != Some(&id) { self.touched.push(id); }
        Some(e)
    }
    /// Everything built, in order of id. Trees and rocks are left out.
    pub fn iter(&self) -> impl Iterator<Item = &Ent> { self.built.iter().filter_map(|i| self.ents[*i as usize].as_ref()) }
    /// Everything standing in a box of tiles, trees included, each once.
    pub fn within(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<&Ent> {
        let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(SIZE - 1), y1.min(SIZE - 1));
        let mut v = vec![];
        for y in y0..=y1 { for x in x0..=x1 { let i = self.grid[(y * SIZE + x) as usize]; if i != 0 { let e = self.ents[i as usize].as_ref().unwrap(); if (x, y) == (e.x.max(x0), e.y.max(y0)) { v.push(e); } } } }
        v
    }

    pub fn generate(p: &Protos, seed: u64) -> World {
        let n = (SIZE * SIZE) as usize;
        let c = SIZE / 2;
        let mut w = World { seed, tick: 0, water: vec![false; n], ore: vec![Ore::default(); n], grid: vec![0; n], ents: vec![None], free: vec![], ground: BTreeMap::new(), floor: BTreeMap::new(), wells: BTreeMap::new(),
            charted: vec![false; (SIZE / 32 * SIZE / 32) as usize], seen: BTreeMap::new(), unseen: vec![], start: (c, c), version: 1, built: vec![], touched: vec![], standin: None, hurt: BTreeMap::new(), rail_tiles: BTreeMap::new(), rail_version: 1, entered: vec![], last_moved: None, landfill: false };
        // Eight compass points, shuffled by the seed, hold the starting lake and the starting ore fields.
        let mut spots: Vec<usize> = (0..8).collect();
        for i in (1..8).rev() { spots.swap(i, hash(seed ^ 77, i as i32, 3) as usize % (i + 1)); }
        let t = &p.terms;
        let (wide_water, more_water, kind) = (t.get("water.scale") as i32, t.steps("water.coverage"), t.get("map.type"));
        let wet = t.get("water.coverage") > 0;
        let dry = 1010 - more_water * if more_water > 0 { 75 } else { 45 };
        let (high, across) = (t.get("map.height") as i32, t.get("map.width") as i32);
        const DIRS: [(i32, i32); 8] = [(0, -10), (7, -7), (10, 0), (7, 7), (0, 10), (-7, 7), (-10, 0), (-7, -7)];
        let spot = |k: usize, r: i32| (c + DIRS[spots[k]].0 * r / 10, c + DIRS[spots[k]].1 * r / 10);
        let lake = spot(0, 58);
        for y in 0..SIZE { for x in 0..SIZE {
            let i = (y * SIZE + x) as usize;
            let (ax, ay) = (x - RIM, y - RIM);
            let far = isqrt(((x - c) as i64).pow(2) + ((y - c) as i64).pow(2)) as i32;
            let l = isqrt(((x - lake.0) as i64).pow(2) + ((y - lake.1) as i64).pow(2)) as i32;
            let wob = noise(seed ^ 11, ax, ay, 9) * 8 / 1024;
            // There is a lake at the start even where there is no other water.
            w.water[i] = l + wob < 21 || (far > 95 && wet && if kind == 1 { noise(seed ^ 8, ax, ay, (64 * wide_water / 100).max(8)) + noise(seed ^ 6, ax, ay, 13) / 8 > 760 - more_water * 45 } else { noise(seed ^ 5, ax, ay, 38 * wide_water / 100) + noise(seed ^ 6, ax, ay, (13 * wide_water / 100).max(3)) / 4 > dry })
                || kind == 2 && far + noise(seed ^ 9, ax, ay, 60) / 10 > 420 || high > 0 && (2 * (y - c) + 1).abs() > high || across > 0 && (2 * (x - c) + 1).abs() > across;
        } }
        let ores = [(p.item("iron-ore"), 1, 34, 14, 420u32), (p.item("copper-ore"), 2, 40, 12, 380), (p.item("coal"), 3, 38, 12, 380), (p.item("stone"), 4, 44, 9, 300)];
        let mut fields: Vec<(Id, i32, i32, i32, u32)> = ores.iter().filter(|o| t.ore(&p.items[o.0 as usize].id)[0] > 0).map(|&(it, k, r, rad, rich)| { let s = spot(k, r); let q = t.ore(&p.items[it as usize].id); (it, s.0, s.1, wider(rad, q[1].min(200)), rich * q[2] / 100) }).collect();
        // A field of the usual world stands for as many as its ore is frequent; more than one lie elsewhere.
        let copies = |o: &str, k: i32, salt: u64| { let f = t.ore(o)[0]; (f / 100 + (f % 100 > 0 && hash(seed ^ salt, k, 77) % 100 < f % 100) as u32) as i32 };
        // Fields further out are larger and richer.
        for k0 in 0..600 { let it = ores[[0usize, 0, 1, 2, 3][k0 as usize % 5]].0; let q = t.ore(&p.items[it as usize].id); for j in 0..copies(&p.items[it as usize].id, k0, 21) {
            let (k, m) = (k0, k0 + j * 1000);
            let wide = if k < 150 { OLD } else { SIZE };
            let (x, y) = ((hash(seed ^ 21, m, 0) % wide as u32) as i32 + (SIZE - wide) / 2, (hash(seed ^ 21, m, 1) % wide as u32) as i32 + (SIZE - wide) / 2);
            if k >= 150 && (x - c).abs().max((y - c).abs()) < OLD / 2 + 40 { continue; }
            let far = (x - c).abs().max((y - c).abs());
            if far < 95 { continue; }
            fields.push((it, x, y, wider(11 + (hash(seed ^ 21, m, 2) % 9) as i32 + far / 80, q[1]), (900 + hash(seed ^ 21, m, 3) % 1200) * (100 + far as u32) / 200 * q[2] / 100));
        } }
        // Uranium: a few small rich fields, none near the start.
        if let Some(u) = p.find_item("uranium-ore") { for k0 in 0..60 { let q = t.ore("uranium-ore"); for j in 0..copies("uranium-ore", k0, 23) {
            let k = k0 + j * 1000;
            let (x, y) = ((hash(seed ^ 23, k, 0) % SIZE as u32) as i32, (hash(seed ^ 23, k, 1) % SIZE as u32) as i32);
            let far = (x - c).abs().max((y - c).abs());
            if far < 180 || k >= 4 && hash(seed ^ 23, k, 2) % 100 < 60 { continue; }
            fields.push((u, x, y, wider(7 + (hash(seed ^ 23, k, 3) % 5) as i32 + far / 200, q[1]), (500 + hash(seed ^ 23, k, 4) % 700) * (100 + far as u32) / 300 * q[2] / 100));
        } } }
        for (it, fx, fy, rad, rich) in fields {
            for y in fy - rad - 4..fy + rad + 5 { for x in fx - rad - 4..fx + rad + 5 {
                if let Some(i) = World::ix(x, y) {
                    let d = isqrt(((x - fx) as i64).pow(2) + ((y - fy) as i64).pow(2)) as i32 + noise(seed ^ it as u64, x - RIM, y - RIM, 5) * 5 / 1024 - 2;
                    if d < rad && !w.water[i] && w.ore[i].n == 0 { w.ore[i] = Ore { item: it, n: rich * (rad - d + 3) as u32 / rad as u32 + hash(seed, x - RIM, y - RIM) % 40 }; }
                }
            } }
        }
        // Oil: groups of wells, the nearest a walk away from the start. A well's number is its yield, 300 to the percent.
        if p.crude != Id::MAX { for k0 in 0..56 { let q = t.ore("crude-oil"); for j in 0..copies("crude-oil", k0, 41) {
            let k = k0 + j * 1000;
            let wide = if k0 < 14 { OLD } else { SIZE };
            let (mut ox, mut oy) = ((hash(seed ^ 41, k, 0) % (wide as u32 - 60)) as i32 + 30 + (SIZE - wide) / 2, (hash(seed ^ 41, k, 1) % (wide as u32 - 60)) as i32 + 30 + (SIZE - wide) / 2);
            if k < 2 { let d = DIRS[hash(seed ^ 41, k, 2) as usize % 8]; let r = 135 + k * 70; ox = c + d.0 * r / 10; oy = c + d.1 * r / 10; }
            else if (ox - c).abs().max((oy - c).abs()) < if k0 < 14 { 150 } else { OLD / 2 + 20 } { continue; }
            let mut wells: Vec<(i32, i32)> = vec![];
            for j in 0..60 {
                if wells.len() >= ((4 + (hash(seed ^ 42, k, 0) % 4)) * q[1] / 100).max(1) as usize { break; }
                let (x, y) = (ox + (hash(seed ^ 43, k, j) % 23) as i32 - 11, oy + (hash(seed ^ 44, k, j) % 23) as i32 - 11);
                let clear = (-1..=1).all(|dy| (-1..=1).all(|dx| !w.is_water(x + dx, y + dy) && w.ore[World::ix(x + dx, y + dy).unwrap()].n == 0));
                if !clear || wells.iter().any(|q| (q.0 - x).abs() < 5 && (q.1 - y).abs() < 5) { continue; }
                wells.push((x, y));
                let far = (x - c).abs().max((y - c).abs()) as u32;
                w.ore[World::ix(x, y).unwrap()] = Ore { item: p.crude, n: 300 * (70 + hash(seed ^ 45, k, j) % 120) * (150 + far) / 300 * q[2] / 100 };
            }
        } } }
        crate::terrain::raise(&mut w, p);
        // The ship the player came in lies near the start, with a few things worth taking in it and around it.
        if let (Some(ship), Some(bit)) = (p.ents.iter().position(|q| q.id == "crash-ship"), p.ents.iter().position(|q| q.id == "crash-debris")) {
            let mut lay = |e: usize, x: i32, y: i32, item: &str, n: u32| {
                let q = &p.ents[e];
                let free = (y..y + q.h).all(|b| (x..x + q.w).all(|a| World::ix(a, b).map_or(false, |i| !w.water[i] && w.grid[i] == 0 && w.ore[i].n == 0)));
                if let (true, Some(i)) = (free, p.find_item(item)) { let id = w.place_raw(p, e as Id, x, y, 0); w.get_mut(id).unwrap().slots[0] = Stack::new(i, n); }
            };
            lay(ship, c - 13, c - 11, "firearm-magazine", 8);
            for (k, (x, y)) in [(-17, -7), (-7, -14), (-16, -14), (-20, -12)].into_iter().enumerate() { lay(bit, c + x, c + y, "iron-plate", 2 + k as u32 % 2); }
        }
        let (stand, thick) = (24 * t.get("trees.scale") as i32 / 100, t.steps("trees.coverage") * 70);
        let woods = t.get("trees.coverage") > 0;
        let (tree, rock) = (p.ent("tree"), p.ent("rock"));
        let or = |k: &str, e: Id| p.ents.iter().position(|q| q.id == k).map_or(e, |i| i as Id);
        let (dead, huge) = (or("dead-tree", tree), or("huge-rock", rock));
        for y in 1..SIZE - 2 { for x in 1..SIZE - 2 {
            let i = (y * SIZE + x) as usize;
            if w.water[i] || w.grid[i] != 0 || (-1..=1).any(|dy| (-1..=1).any(|dx| { let o = w.ore[World::ix(x + dx, y + dy).unwrap()]; o.n > 0 && (o.item == p.crude || (dx, dy) == (0, 0)) })) { continue; }
            let near = (x - c).abs().max((y - c).abs());
            if near < 7 { continue; }
            let f = if woods { noise(seed ^ 31, x - RIM, y - RIM, stand.max(4)) + thick } else { 0 };
            let h = hash(seed ^ 32, x - RIM, y - RIM) % 1000;
            if f > 640 && h < ((f - 600) as u32).min(260) { w.place_raw(p, if hash(3, x, y) % 8 == 7 { dead } else { tree }, x, y, 0); }
            else if h == 999 && !w.water[i + 1] && !w.is_water(x, y + 1) && !w.is_water(x + 1, y + 1) && w.id_at(x + 1, y) == 0 && w.id_at(x, y + 1) == 0 && w.id_at(x + 1, y + 1) == 0 {
                // Every fourth is a huge one, where nine tiles are free.
                let room = hash(seed ^ 33, x, y) % 4 == 0 && x + 3 < SIZE && y + 3 < SIZE && (0..3).all(|b| (0..3).all(|a| !w.is_water(x + a, y + b) && w.id_at(x + a, y + b) == 0 && w.ore[World::ix(x + a, y + b).unwrap()].n == 0));
                w.place_raw(p, if room { huge } else { rock }, x, y, 0);
            }
        } }
        crate::combat::place_nests(&mut w, p);
        w.chart(c, c);
        w
    }

    /// Reveal the map around a tile, as a walking character does.
    pub fn chart(&mut self, x: i32, y: i32) {
        for cy in y / 32 - 2..=y / 32 + 2 { for cx in x / 32 - 2..=x / 32 + 2 { self.chart_one(cx, cy); } }
    }
    pub fn chart_one(&mut self, cx: i32, cy: i32) { let k = SIZE / 32; if cx >= 0 && cy >= 0 && cx < k && cy < k {
        let i = (cy * k + cx) as usize;
        self.charted[i] = true; self.seen.insert(i as u32, self.tick);
        if !self.unseen.is_empty() { let mut u = std::mem::take(&mut self.unseen); u.retain(|id| self.get(*id).map_or(false, |e| (e.x / 32, e.y / 32) != (cx, cy))); self.unseen = u; }
    } }
    pub fn last_seen(&self, x: i32, y: i32) -> u64 { self.seen.get(&((y / 32 * (SIZE / 32) + x / 32) as u32)).copied().unwrap_or(0) }
    /// Is this place seen as it is now? What has been looked at stays in sight for ten seconds.
    pub fn in_sight(&self, x: i32, y: i32) -> bool { World::ix(x, y).is_some() && self.seen.get(&((y / 32 * (SIZE / 32) + x / 32) as u32)).map_or(false, |t| self.tick < t + 600) }
    pub fn is_charted(&self, x: i32, y: i32) -> bool { World::ix(x, y).is_some() && self.charted[(y / 32 * (SIZE / 32) + x / 32) as usize] }

    pub fn dims(p: &Protos, e: Id, dir: u8) -> (i32, i32) { let q = &p.ents[e as usize]; if q.kind == Kind::Rail { let s = crate::rails::shape(dir); (s.w, s.h) } else if dir % 2 == 1 { (q.h, q.w) } else { (q.w, q.h) } }

    /// A new building of this kind, empty and as it is set at first, not standing anywhere yet.
    pub fn blank(&self, p: &Protos, id: u32, e: Id, x: i32, y: i32, dir: u8) -> Ent {
        let (w, h) = World::dims(p, e, dir);
        let q = &p.ents[e as usize];
        let (slots, out, tracks) = match q.kind {
            Kind::Chest | Kind::Pad => (q.slots, 0, 0), Kind::Furnace => (1, 1, 0), Kind::Turret | Kind::Artillery => (1, 0, 0), Kind::Roboport => (2 * q.slots, 0, 0), Kind::Assembler | Kind::Reactor => (0, 1, 0), Kind::Lab => (p.packs.len(), 0, 0), Kind::Silo => (0, 1, 0),
            Kind::Belt | Kind::Underground => (0, 0, 1), Kind::Splitter => (0, 0, 2), _ => (0, 0, 0),
        };
        let boxes = match q.kind { Kind::Boiler | Kind::Exchanger => 2, Kind::Drill if self.needs_acid(p, e, x, y) => 1, Kind::Pipe | Kind::PipeGround | Kind::Pump | Kind::Engine | Kind::Turbine | Kind::Tank | Kind::Mover | Kind::Pumpjack | Kind::Flame => 1, _ => 0 };
        let mut ent = Ent { id, p: e, x, y, w, h, dir, slots: vec![Stack::default(); slots], out: vec![Stack::default(); out], tracks: vec![Track::default(); tracks], entrance: true, fl: vec![(0, 0); boxes], mods: vec![Stack::default(); q.modules], ..Ent::default() };
        // A burner inserter comes with enough in it to fetch its first fuel.
        if q.kind == Kind::Inserter && q.burner { ent.energy = 500_000; ent.energy_max = 500_000; }
        // A silo makes one thing only, and has a slot more for what the rocket carries.
        if q.kind == Kind::Silo { if let Some(r) = (0..p.recipes.len()).find(|r| p.makes(e, *r)) { ent.recipe = Some(r as u16); ent.slots = vec![Stack::default(); p.recipes[r].solid.len() + 1]; } }
        if q.kind == Kind::TrainStop { ent.setup.stop = Some(Box::new(crate::dispatch::Halt::fresh(hash(self.seed ^ self.tick, x, y)))); }
        if matches!(q.kind, Kind::Combinator | Kind::Switch | Kind::Speaker | Kind::Panel) { ent.setup.circuit = Some(Box::new(crate::circuits::Circuit::fresh(p, e))); }
        ent
    }
    pub fn place_raw(&mut self, p: &Protos, e: Id, x: i32, y: i32, dir: u8) -> u32 {
        let id = match self.free.pop() { Some(i) => i, None => { self.ents.push(None); self.ents.len() as u32 - 1 } };
        let ent = self.blank(p, id, e, x, y, dir);
        let (w, h, q) = (ent.w, ent.h, &p.ents[e as usize]);
        if q.kind.rail() { self.rail_version += 1; }
        if q.kind == Kind::Rail { self.index_rail(id, dir, x, y, true); } else { for ty in y..y + h { for tx in x..x + w { self.grid[(ty * SIZE + tx) as usize] = id; } } }
        self.ents[id as usize] = Some(ent);
        if !q.kind.wild() { if let Err(i) = self.built.binary_search(&id) { self.built.insert(i, id); } self.version += 1; }
        id
    }

    /// Does any ore under this drill take acid to mine? Only then has the drill pipe openings.
    pub fn needs_acid(&self, p: &Protos, e: Id, x: i32, y: i32) -> bool {
        let q = &p.ents[e as usize];
        if q.kind != Kind::Drill || q.burner { return false; }
        let k = (q.area - q.w) / 2;
        (y - k..y - k + q.area).any(|ty| (x - k..x - k + q.area).any(|tx| World::ix(tx, ty).map_or(false, |i| self.ore[i].n > 0 && self.ore[i].item == p.uranium)))
    }
    /// The landing pad, if one stands anywhere.
    pub fn pad(&self, p: &Protos) -> Option<u32> { self.iter().find(|e| p.ents[e.p as usize].kind == Kind::Pad).map(|e| e.id) }

    pub fn remove(&mut self, id: u32) -> Option<Ent> {
        let e = self.ents.get_mut(id as usize)?.take()?;
        if self.id_at(e.x, e.y) != id && self.rails_on(e.x + crate::rails::shape(e.dir).tiles[0].0, e.y + crate::rails::shape(e.dir).tiles[0].1).contains(&id) { self.index_rail(id, e.dir, e.x, e.y, false); }
        else { for ty in e.y..e.y + e.h { for tx in e.x..e.x + e.w { self.grid[(ty * SIZE + tx) as usize] = 0; } } }
        for w in &e.wires { if let Some(o) = self.get_mut(*w) { o.wires.retain(|k| *k != id); } }
        for c in &e.cables { if let Some(o) = self.get_mut(c.to) { o.cables.retain(|k| k.to != id); } }
        self.free.push(id); self.hurt.remove(&id);
        if let Ok(i) = self.built.binary_search(&id) { self.built.remove(i); self.version += 1; self.rail_version += 1; }
        Some(e)
    }

    /// Why an entity cannot go here, or None if it can.
    pub fn blocked(&self, p: &Protos, e: Id, x: i32, y: i32, dir: u8) -> Option<&'static str> { self.blocked_but(p, e, x, y, dir, &|_| false) }
    /// The same with some of what stands there left out of account.
    pub fn blocked_but(&self, p: &Protos, e: Id, x: i32, y: i32, dir: u8, gone: &dyn Fn(u32) -> bool) -> Option<&'static str> {
        let (w, h) = World::dims(p, e, dir);
        let kind = p.ents[e as usize].kind;
        if kind == Kind::Rail { return self.rail_blocked_but(p, dir, x, y, crate::rails::Over::Free, gone); }
        for ty in y..y + h { for tx in x..x + w {
            if World::ix(tx, ty).is_none() { return Some("Outside the map"); }
            let (id, track) = (self.id_at(tx, ty), self.rails_on(tx, ty));
            if id != 0 && !gone(id) || !track.iter().all(|i| gone(*i)) && !(kind == Kind::Gate && self.level_crossing(tx, ty, dir)) { return Some("Something is in the way"); }
        } }
        // A mine lying across the edge of the next tile.
        for ty in y - 1..=y + h { for tx in x - 1..=x + w {
            if (y..y + h).contains(&ty) && (x..x + w).contains(&tx) { continue; }
            if let Some(o) = self.at(tx, ty).filter(|o| o.setup.nudge != (0, 0) && p.ents[o.p as usize].kind == Kind::Mine && !gone(o.id)) { if kind != Kind::Mine && juts(o.mid(), (x, y, w, h)) { return Some("Something is in the way"); } }
        } }
        if kind == Kind::Pump {
            // The outlet end stands on the shore, the other end in the water.
            let (ox, oy) = pump_outlet(x, y, dir);
            let (ix, iy) = (ox - DX[dir as usize], oy - DY[dir as usize]);
            if self.is_water(ox, oy) || !self.is_water(ix, iy) { return Some("Must be placed on a shore, with its outlet on land"); }
            return None;
        }
        for ty in y..y + h { for tx in x..x + w { if self.is_water(tx, ty) { return Some("Cannot build on water"); } } }
        if kind == Kind::Pad && self.pad(p).map_or(false, |o| !gone(o)) { return Some("There can be only one landing pad"); }
        if kind == Kind::Pumpjack { let o = self.ore[World::ix(x + 1, y + 1).unwrap()]; if o.n == 0 || o.item != p.crude { return Some("Must be placed on the middle of an oil well"); } }
        if kind == Kind::Drill { let q = &p.ents[e as usize]; let k = (q.area - q.w) / 2; if !(y - k..y - k + q.area).any(|ty| (x - k..x - k + q.area).any(|tx| World::ix(tx, ty).map_or(false, |i| self.ore[i].n > 0 && p.drills(e, self.ore[i].item)))) { return Some("No ore here to mine"); } }
        None
    }

    /// The poles that a pole here is wired to, nearest first, skipping any already joined through a neighbour it has just been wired to. The middle is in half tiles.
    pub fn wires_from(&self, p: &Protos, proto: Id, cx: i32, cy: i32, not: u32) -> Vec<u32> {
        let reach = p.ents[proto as usize].wire_x10;
        let mut near: Vec<(i64, u32)> = self.iter().filter(|o| o.id != not && p.ents[o.p as usize].kind == Kind::Pole).filter_map(|o| {
            let d2 = ((o.cx2() - cx) as i64).pow(2) + ((o.cy2() - cy) as i64).pow(2);
            let r = reach.min(p.ents[o.p as usize].wire_x10) as i64;
            if d2 * 100 <= 4 * r * r { Some((d2, o.id)) } else { None }
        }).collect();
        near.sort();
        let mut linked: Vec<u32> = vec![];
        for (_, o) in near { if linked.len() < WIRES && !self.get(o).unwrap().wires.iter().any(|k| linked.contains(k)) { linked.push(o); } }
        linked
    }
    /// Connect a new pole to the poles in reach.
    pub fn wire_up(&mut self, p: &Protos, id: u32) {
        let (e, cx, cy) = { let e = self.get(id).unwrap(); (e.p, e.cx2(), e.cy2()) };
        let linked = self.wires_from(p, e, cx, cy, id);
        for o in &linked { self.get_mut(*o).unwrap().wires.push(id); }
        self.get_mut(id).unwrap().wires = linked;
    }
}

/// Wires a pole gets by itself at most.
pub const WIRES: usize = 5;
/// The land tile of an offshore pump.
pub fn pump_outlet(x: i32, y: i32, dir: u8) -> (i32, i32) { match dir { 0 => (x, y), 1 => (x + 1, y), 2 => (x, y + 1), _ => (x, y) } }
