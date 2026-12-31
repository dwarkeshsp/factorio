//! Pollution, nests, evolution and what they send: everything about enemies except how one creature moves
//! (`creatures.rs`) and how things are shot at (`weapons.rs`). All of it reads the "combat" section of the rules.
use crate::artillery::*;
use crate::creatures::*;
use crate::helpers::*;
use crate::ordnance::*;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const CHUNK: i32 = 32;
pub const CHUNKS: i32 = SIZE / CHUNK;
/// Pollution is counted in millionths of a unit.
pub const UNIT: i64 = 1_000_000;
/// Stand for the ground and the water where kinds of things are counted, and `BEASTS` and up for kinds of creatures.
pub const SOIL: Id = 60_000;
pub const POND: Id = 60_001;
pub const BEASTS: Id = 61_000;
/// Pollution moves, and nests feed on it, once every this many ticks.
pub const BEAT: i64 = 64;
/// Evolution is counted in 1e-12 parts before it is squeezed between 0 and 1.
const EVO: i128 = 1_000_000_000_000;

// ---- rules ----

fn milli<'de, D: serde::Deserializer<'de>>(d: D) -> Result<i64, D::Error> { Ok((f64::deserialize(d)? * 1000.0).round() as i64) }
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Harm { #[serde(alias = "physical")] Physical, #[serde(alias = "explosion")] Explosion, #[serde(alias = "acid")] Acid, #[serde(alias = "fire")] Fire, #[serde(alias = "laser")] Laser, #[serde(alias = "impact")] Impact, #[serde(alias = "electric")] Electric, #[serde(alias = "poison")] Poison }
/// What is taken off each kind of harm: a flat amount in thousandths, then a percentage.
#[derive(Clone, Copy, Default, Debug)]
pub struct Resist(pub [(i64, i64); 8]);
impl<'de> Deserialize<'de> for Resist {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Resist, D::Error> {
        let m = BTreeMap::<String, (f64, i64)>::deserialize(d)?;
        let mut r = Resist::default();
        for (k, (flat, pct)) in m { let i = NAMES.iter().position(|n| *n == k).ok_or(serde::de::Error::custom(format!("unknown damage type {k}")))?; r.0[i] = ((flat * 1000.0).round() as i64, pct); }
        Ok(r)
    }
}
/// How much of each kind of harm something does, in thousandths of a point of health.
#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize)]
pub struct Harms(pub [i64; 8]);
pub const HARMS: [Harm; 8] = [Harm::Physical, Harm::Explosion, Harm::Acid, Harm::Fire, Harm::Laser, Harm::Impact, Harm::Electric, Harm::Poison];
impl Harms {
    pub fn of(k: Harm, d: i64) -> Harms { let mut h = Harms::default(); h.0[k as usize] = d; h }
    /// The same scaled to so many percent.
    pub fn pct(&self, p: i64) -> Harms { let mut h = *self; for v in h.0.iter_mut() { *v = *v * p / 100; } h }
    pub fn sum(&self) -> i64 { self.0.iter().sum() }
    pub fn each(&self) -> impl Iterator<Item = (Harm, i64)> + '_ { HARMS.iter().map(|k| (*k, self.0[*k as usize])).filter(|x| x.1 > 0) }
}
impl<'de> Deserialize<'de> for Harms {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Harms, D::Error> {
        let mut h = Harms::default();
        for (k, v) in BTreeMap::<String, f64>::deserialize(d)? { let i = NAMES.iter().position(|n| *n == k).ok_or(serde::de::Error::custom(format!("unknown damage type {k}")))?; h.0[i] = (v * 1000.0).round() as i64; }
        Ok(h)
    }
}
pub const NAMES: [&str; 8] = ["physical", "explosion", "acid", "fire", "laser", "impact", "electric", "poison"];
impl Resist {
    /// Damage left after resistance, all in thousandths. A flat reduction never quite reaches zero.
    pub fn apply(&self, kind: Harm, d: i64) -> i64 {
        let (r, p) = self.0[kind as usize];
        let left = if r == 0 || r + 1000 < d { d - r } else if d > 1000 { 1_000_000 / (r - d + 2000) } else { (1_000_000 / (r + 1000)).min(d) };
        left * (100 - p) / 100
    }
}
#[derive(Deserialize, Clone)]
pub struct AcidP { pub radius_x100: i32, #[serde(deserialize_with = "milli")] pub pool: i64, pub slow_pct: i64 }
/// A creature or a worm.
#[derive(Deserialize, Clone)]
pub struct UnitP {
    pub id: String, pub name: String, pub look: String, pub scale: i32,
    #[serde(deserialize_with = "milli")] pub health: i64, #[serde(deserialize_with = "milli")] pub regen: i64, #[serde(deserialize_with = "milli")] pub damage: i64,
    pub speed: i32, pub cost: i64, pub cooldown: i32, pub range_x100: i32, #[serde(default)] pub resist: Resist, #[serde(default)] pub acid: Option<AcidP>,
    #[serde(default)] pub from_evolution: i64, #[serde(default)] pub from_tiles: i32,
}
#[derive(Deserialize, Clone)]
pub struct NestP { pub id: String, pub name: String, #[serde(deserialize_with = "milli")] pub health: i64, #[serde(deserialize_with = "milli")] pub regen: i64, #[serde(default)] pub resist: Resist, pub most: usize, pub makes: BTreeMap<String, Vec<(i64, i64)>> }
#[derive(Deserialize, Clone, Default)]
pub struct EvolutionP { pub second_e12: i64, pub pollution_e12: i64, pub nest_e12: i64 }
/// Which ammunition goes with which gun.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum Fits { #[default] Bullet, Shell, Rocket, Flame, Cannon, Artillery }
/// `damage` is physical harm to what is struck and `hit` any other harm to it; `area` is done to everything within the radius.
#[derive(Deserialize, Clone, Copy)]
pub struct AmmoP { #[serde(default, deserialize_with = "milli")] pub damage: i64, pub shots: u32, #[serde(default = "one")] pub pellets: i64, #[serde(default)] pub fits: Fits, /** The older way to say that it fits a shotgun. */ #[serde(default)] shell: bool,
    #[serde(default)] pub hit: Harms, #[serde(default)] pub area: Harms, #[serde(default)] pub radius_x100: i32, /** A cannon shell flies on until it has done this much. */ #[serde(default, deserialize_with = "milli")] pub pierce: i64, #[serde(default = "hundred")] pub range_pct: i32, #[serde(default = "hundred")] pub rate_pct: i32, #[serde(default)] pub nuke: bool }
fn one() -> i64 { 1 }
fn hundred() -> i32 { 100 }
/// `per_second` is in thousandths of a shot.
#[derive(Deserialize, Clone, Copy)]
pub struct GunP { pub range: i32, #[serde(deserialize_with = "milli")] pub per_second: i64, #[serde(default)] pub fits: Fits, #[serde(default)] shell: bool, #[serde(default = "hundred")] pub damage_pct: i32, /** How much slower the player walks while firing it. */ #[serde(default)] pub slow_pct: i32, /** Its fire sets nothing alight. */ #[serde(default)] pub dry: bool }
/// Something thrown by hand: what it does where it lands.
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct CapsuleP { pub range: i32, #[serde(deserialize_with = "milli")] pub per_second: i64, pub radius_x100: i32, pub area: Harms, /** Bursts into this many of another. */ pub splits: i32, pub into: String, /** Harm done every so many ticks for so many ticks to all that breathe. */ pub cloud: Harms, pub every: u64, pub ticks: u64, /** Creatures walk at this percentage of their speed. */ pub slow_pct: i64, pub helper: String, pub helpers: i32, pub cliffs: bool }
/// A robot that fights.
#[derive(Deserialize, Clone)]
pub struct HelperP { pub id: String, pub name: String, #[serde(deserialize_with = "milli")] pub health: i64, #[serde(default)] pub resist: Resist, pub ticks: u64, #[serde(deserialize_with = "milli")] pub damage: i64, pub harm: Harm, pub range: i32, #[serde(deserialize_with = "milli")] pub per_second: i64, pub follows: bool }
#[derive(Deserialize, Clone, Default)]
pub struct MineP { pub arms: i64, pub reach_x100: i32, pub radius_x100: i32, pub area: Harms, pub stun: u64 }
#[derive(Deserialize, Clone, Copy, Default)]
pub struct ArtilleryP { pub range: i32, pub far: i32, pub near: i32, #[serde(deserialize_with = "milli")] pub per_second: i64, pub holds: u32, /** Ticks a spot marked with the remote is kept. */ pub flare: u64 }
#[derive(Deserialize, Clone, Copy, Default)]
pub struct LaserP { pub range: i32, #[serde(deserialize_with = "milli")] pub per_second: i64, #[serde(deserialize_with = "milli")] pub damage: i64, pub shot_kj: i64 }
/// Flamethrower turrets: fluid used a second, damage on touch, of a burning creature a second and of burning ground a second.
#[derive(Deserialize, Clone, Default)]
pub struct FlameP { pub range: i32, pub near: i32, #[serde(rename = "use", deserialize_with = "milli")] pub use_: i64, #[serde(deserialize_with = "milli")] pub touch: i64, #[serde(deserialize_with = "milli")] pub burn: i64, pub burn_ticks: u64, #[serde(deserialize_with = "milli")] pub ground: i64, pub ground_ticks: (u64, u64), pub hotter: i64, pub fuels: BTreeMap<String, i64> }
#[derive(Deserialize, Clone, Copy, Default)]
pub struct TurretP { pub range: i32, pub per_second: i64, pub magazines: u32 }
#[derive(Deserialize, Clone, Copy, Default)]
pub struct GrenadeP { pub range: i32, pub radius_x100: i32, #[serde(deserialize_with = "milli")] pub damage: i64 }
#[derive(Deserialize, Clone, Default)]
pub struct RepairP { #[serde(deserialize_with = "milli")] pub per_pack: i64, #[serde(deserialize_with = "milli")] pub per_tick: i64,
    /// Buildings that mend this many times as fast.
    #[serde(default)] pub quick: BTreeMap<String, i64> }
#[derive(Deserialize, Clone, Default)]
pub struct PlayerP { #[serde(deserialize_with = "milli")] pub health: i64, #[serde(deserialize_with = "milli")] pub regen: i64, pub regen_after: u64, pub respawn: u64, pub kit: BTreeMap<String, u32> }
#[derive(Deserialize, Clone, Default)]
pub struct GroupsP { pub gather: (u32, u32), pub late: u64, pub most: usize, pub groups: usize, pub vision: i32 }
#[derive(Deserialize, Clone, Default)]
pub struct ExpansionP { /** Ticks between parties. */ pub wait: (u32, u32), pub size: (i64, i64), pub chunks: (i32, i32) }
#[derive(Deserialize, Clone, Default)]
pub struct MapP { pub clear: i32, pub cell: i32, /** Bases for every ten million tiles at the start, and how many more for every hundred tiles away from it. */ #[serde(default)] pub bases: (i64, i64), /** Two bases always stand this far from the start. */ #[serde(default)] pub two: (i32, i32), /** The most nests in a base near the start and far away. */ pub nests: (i32, i32) }

/// The "combat" section. Without one there is no fighting at all and nothing can be hurt.
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct Rules {
    pub enemies: bool, health: BTreeMap<String, i64>, resist: BTreeMap<String, Resist>, pollution: BTreeMap<String, f64>,
    pub evolution: EvolutionP, pub units: Vec<UnitP>, pub worms: Vec<UnitP>, pub nests: Vec<NestP>, pub nest_cooldown: (i64, i64),
    ammo: BTreeMap<String, AmmoP>, guns: BTreeMap<String, GunP>, pub turret: TurretP, armors: BTreeMap<String, Resist>, pub laser: LaserP, pub flame: FlameP, grenade: GrenadeP, capsules: BTreeMap<String, CapsuleP>, pub helpers: Vec<HelperP>, pub mine: MineP, pub artillery: ArtilleryP, pub repair: RepairP, pub player: PlayerP,
    pub groups: GroupsP, pub expansion: ExpansionP, pub map: MapP,
    // What the settings of the world make of it: nests that send nobody, enemies that only fight back, enemies that found new bases, and percent of pollution the land takes up.
    #[serde(skip)] pub quiet: bool, #[serde(skip)] pub peace: bool, #[serde(skip)] pub settle: bool, #[serde(skip)] pub absorbed: i64,
    /// Smog that damages trees and what a tree takes up as it sickens, and how much of it goes to each side, in percent.
    #[serde(skip)] pub trees: (i64, i64), #[serde(skip)] pub spread: i64,
    // The same by entity and by item number, filled in by `index`.
    #[serde(skip)] pub hp: Vec<i64>, #[serde(skip)] pub armor: Vec<Resist>, #[serde(skip)] pub smoke: Vec<i64>, #[serde(skip)] pub ammo_of: Vec<Option<AmmoP>>, #[serde(skip)] pub gun_of: Vec<Option<GunP>>, #[serde(skip)] pub armor_of: Vec<Option<Resist>>, /** Percent of full fire damage, for fluids that burn. */ #[serde(skip)] pub fuel_of: Vec<i64>,
    /// Which nest or worm rule an entity follows.
    #[serde(skip)] pub nest_of: Vec<Option<usize>>, #[serde(skip)] pub worm_of: Vec<Option<usize>>, #[serde(skip)] pub makes: Vec<Vec<(usize, Vec<(i64, i64)>)>>, #[serde(skip)] pub capsule_of: Vec<Option<CapsuleP>>, #[serde(skip)] pub grenade_item: Option<Id>, #[serde(skip)] pub shell_item: Option<Id>, #[serde(skip)] pub repair_item: Option<Id>,
}
impl Rules {
    pub fn name(&self, id: &str) -> Option<&str> { self.nests.iter().map(|n| (&n.id, &n.name)).chain(self.worms.iter().map(|w| (&w.id, &w.name))).find(|x| x.0 == id).map(|x| x.1.as_str()) }
    pub fn health_of(&self, id: &str) -> i64 { self.health.get(id).copied().unwrap_or(200) * 1000 }
    pub fn resist_of(&self, id: &str) -> Resist { self.resist.get(id).copied().unwrap_or_default() }
    /// A gun by its name, for those built into vehicles, which are not items.
    pub fn gun(&self, id: &str) -> Option<GunP> { self.guns.get(id).copied() }
    pub fn helper(&self, id: &str) -> Option<usize> { self.helpers.iter().position(|h| h.id == id) }
    pub fn index(&mut self, ents: &[EntP], items: &[Item]) -> Result<(), String> {
        for e in ents {
            let (n, w) = (self.nests.iter().position(|x| x.id == e.id), self.worms.iter().position(|x| x.id == e.id));
            self.hp.push(n.map(|i| self.nests[i].health).or(w.map(|i| self.worms[i].health)).unwrap_or(self.health.get(&e.id).copied().unwrap_or(200) * 1000));
            self.armor.push(n.map(|i| self.nests[i].resist).or(w.map(|i| self.worms[i].resist)).unwrap_or(self.resist.get(&e.id).copied().unwrap_or_default()));
            self.smoke.push((self.pollution.get(&e.id).copied().unwrap_or(0.0) * 1000.0).round() as i64 * (UNIT / 1000) * BEAT / 3600);
            self.nest_of.push(n); self.worm_of.push(w);
        }
        for a in self.ammo.values_mut() { if a.shell { a.fits = Fits::Shell; } a.hit.0[Harm::Physical as usize] += a.damage; if a.damage == 0 { a.damage = a.hit.sum() + a.area.sum(); } }
        for g in self.guns.values_mut() { if g.shell { g.fits = Fits::Shell; } }
        // Rules written before there were other things to throw have only the grenade.
        if self.grenade.range > 0 && !self.capsules.contains_key("grenade") { let g = self.grenade; self.capsules.insert("grenade".into(), CapsuleP { range: g.range, per_second: 2000, radius_x100: g.radius_x100, area: Harms::of(Harm::Explosion, g.damage), ..Default::default() }); }
        for i in items { self.ammo_of.push(self.ammo.get(&i.id).copied()); self.gun_of.push(self.guns.get(&i.id).copied()); self.capsule_of.push(self.capsules.get(&i.id).cloned()); self.armor_of.push(self.armors.get(&i.id).copied()); self.fuel_of.push(self.flame.fuels.get(&i.id).copied().unwrap_or(0)); }
        for n in &self.nests {
            let mut v = vec![];
            for (k, w) in &n.makes { v.push((self.units.iter().position(|u| u.id == *k).ok_or(format!("unknown creature {k}"))?, w.clone())); }
            v.sort_by_key(|x| x.0);
            self.makes.push(v);
        }
        self.grenade_item = items.iter().position(|i| i.id == "grenade").map(|i| i as Id);
        self.shell_item = items.iter().position(|i| self.ammo.get(&i.id).map_or(false, |a| a.fits == Fits::Artillery)).map(|i| i as Id);
        self.repair_item = items.iter().position(|i| i.id == "repair-pack").map(|i| i as Id);
        Ok(())
    }
}

// ---- state ----

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Area { pub smog: i64, pub trees: u32, /** Thirds of a tree's leaves lost to pollution. */ pub bare: u32, pub water: u32,
    /** Trees long dead, which take in a tenth as much and can lose nothing. */ #[serde(default)] pub dead: u32,
    /** Floor laid on the ground and landfill, which take in nothing. */ #[serde(default)] pub paved: u32, /** Bare ground burnt by atomic bombs. */ #[serde(default)] pub burnt: u32 }

/// Creatures gathering for an attack, on their way to one, or off to found a new nest.
#[derive(Clone, Serialize, Deserialize)]
pub struct Group { pub id: u32, pub x: i32, pub y: i32, pub leave: u64, pub marching: bool, pub settle: bool, pub path: Vec<(i16, i16)>, pub rear: u32, pub next_settler: u64 }
/// Something flying: acid from a creature, or a thrown grenade.
#[derive(Clone, Serialize, Deserialize)]
pub struct Shot { pub from: (i32, i32), pub to: (i32, i32), pub start: u64, pub land: u64, /** Creature or worm that spat it; none for a grenade. */ pub by: Option<(bool, u8)>, /** Burning oil: percent of full fire damage. */ #[serde(default)] pub fuel: i64, /** The ammunition or capsule it is, its damage in percent, and what it follows. */ #[serde(default)] pub what: Option<Id>, #[serde(default)] pub pct: i64, #[serde(default)] pub foe: Option<crate::weapons::Foe>, /** Fire that sets nothing alight. */ #[serde(default)] pub dry: bool }
/// Burning ground, one tile of it: how hot in thousandths, and when it was last fed.
#[derive(Clone, Serialize, Deserialize)]
pub struct Fire { pub x: i32, pub y: i32, pub heat: i64, pub fed: u64, pub until: u64, pub pct: i64 }
#[derive(Clone, Serialize, Deserialize)]
pub struct Pool { pub x: i32, pub y: i32, pub r: i32, pub until: u64, pub harm: i64, pub slow: i64 }
#[derive(Clone, Serialize, Deserialize)]
pub struct Corpse { pub x: i32, pub y: i32, pub items: Vec<Stack>, /** The requests to the robots were on, and are again once the body is empty. */ #[serde(default)] pub asked: bool }
/// Things only drawn: shots, bursts and bodies.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Show { Tracer { x: i32, y: i32 }, Beam { x: i32, y: i32 }, Burst { r: i32 }, Body { unit: u8, face: u8 }, /** Smoke from a cannon. */ Puff, Slime { r: i32 }, Nuke, Spark { x: i32, y: i32 }, /** An artillery gun has fired, pointing one of 64 ways. */ Muzzle { way: u8 }, Wreck { w: u8 }, Bite }
pub use crate::alerts::Alarm;

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Combat {
    pub areas: Vec<Area>,
    /// Evolution from time, from pollution and from nests destroyed, before squeezing.
    pub evo: [i64; 3],
    pub made_total: i64,
    pub units: Vec<Unit>, pub groups: Vec<Group>, pub nests: Vec<u32>, pub worms: Vec<u32>, pub shots: Vec<Shot>, pub pools: Vec<Pool>, pub fires: Vec<Fire>, pub corpses: Vec<Corpse>,
    pub shells: Vec<Shell>, pub clouds: Vec<Cloud>, pub blazes: BTreeMap<u32, Blaze>, pub nukes: Vec<Nuke>, pub scars: Vec<Scar>, pub helpers: Vec<Helper>, pub flares: Vec<Flare>, pub barrels: BTreeMap<u32, Barrel>,
    pub shows: Vec<(i32, i32, u64, Show)>,
    /// Dead enemies and what is left of nests, for a quarter of an hour.
    pub bodies: std::collections::VecDeque<(i32, i32, u64, Show)>,
    /// What is left of the player's buildings, by the tile of its middle, with its width. It stays until something is built there.
    pub ruins: BTreeMap<u32, u8>,
    /// Trees and rocks destroyed, not mined, and pollution in all by the kind of thing it came from and what took it up: `SOIL` and `POND` are the ground and water.
    pub felled: BTreeMap<String, u64>, pub smoked: BTreeMap<Id, i64>, pub soaked: BTreeMap<Id, i64>,
    pub last_id: u32, pub rolls: i32, pub expand_at: u64, pub settle_group: u32,
    pub kills: BTreeMap<String, u64>, pub lost: BTreeMap<String, u64>, pub deaths: u32, pub attacks: u32,
    pub bullet_pct: i64, pub turret_pct: i64, pub rate_pct: i64, pub laser_pct: i64, pub laser_rate_pct: i64, pub fire_pct: i64, pub grenade_pct: i64,
    /// Nothing attacks, spreads or bites, as in a prepared factory that has no defences.
    #[serde(default)] pub calm: bool,
    /// When smog first reached a nest.
    pub reached_at: Option<u64>,
    /// The tile of that nest.
    #[serde(default)] pub reached: (i32, i32),
}

/// `n` halved once for each chunk of a distance given by its square.
fn halved(n: i64, far2: i32) -> i64 { let q = isqrt(16 * far2 as i64); (n * [1000, 841, 707, 595][(q % 4) as usize] / 1000) >> (q / 4).min(12) }
fn chunk_of(x: i32, y: i32) -> usize { ((y / CHUNK).clamp(0, CHUNKS - 1) * CHUNKS + (x / CHUNK).clamp(0, CHUNKS - 1)) as usize }
/// Straight lines between points along the evolution factor (thousandths).
fn weight(points: &[(i64, i64)], evo: i64) -> i64 {
    let Some(first) = points.first() else { return 0 };
    if evo < first.0 { return 0; }
    for w in points.windows(2) { if evo <= w[1].0 { return w[0].1 + (w[1].1 - w[0].1) * (evo - w[0].0) / (w[1].0 - w[0].0).max(1); } }
    points.last().unwrap().1
}
/// Ten to the power of an evolution factor in thousandths, times 1000: how much tougher nests have grown.
fn tougher(evo: i64) -> i64 { const P: [i64; 11] = [1000, 1259, 1585, 1995, 2512, 3162, 3981, 5012, 6310, 7943, 10000]; let i = (evo / 100).clamp(0, 9) as usize; P[i] + (P[i + 1] - P[i]) * (evo - i as i64 * 100).clamp(0, 100) / 100 }

/// Bodies lie for a quarter of an hour; so many of them, and so many ruins, are kept at most.
pub const LIES: u64 = 15 * 3600;
const BODIES: usize = 4000;
const RUINS: usize = 20_000;

impl Combat {
    pub fn new(p: &Protos, w: &World) -> Combat {
        let mut c = Combat { areas: vec![Area::default(); (CHUNKS * CHUNKS) as usize], ..Default::default() };
        for e in w.ents.iter().flatten() { match p.ents[e.p as usize].kind { Kind::Nest => c.nests.push(e.id), Kind::Worm => c.worms.push(e.id), _ => {} } }
        for k in 0..CHUNKS * CHUNKS { c.survey(p, w, &Default::default(), k); }
        let (a, b) = p.combat.expansion.wait;
        c.expand_at = a as u64 + (hash(w.seed ^ 901, 0, 0) % (b.saturating_sub(a) + 1)) as u64;
        c
    }
    /// Count what soaks up pollution in one chunk.
    fn survey(&mut self, p: &Protos, w: &World, filled: &std::collections::BTreeSet<(i32, i32)>, k: i32) {
        let (cx, cy) = (k % CHUNKS * CHUNK, k / CHUNKS * CHUNK);
        let (mut trees, mut water, mut dead) = (0, 0, 0);
        for y in cy..cy + CHUNK { for x in cx..cx + CHUNK { if w.is_water(x, y) { water += 1; } else if let Some(e) = w.at(x, y) { let q = &p.ents[e.p as usize]; if q.kind == Kind::Tree { if q.id == "dead-tree" { dead += 1; } else { trees += 1; } } } } }
        let a = &mut self.areas[k as usize];
        a.trees = trees; a.water = water; a.dead = dead;
        if !w.floor.is_empty() || !filled.is_empty() || a.paved > 0 { a.paved = (cx..cx + CHUNK).map(|x| (w.floor.range((x, cy)..(x, cy + CHUNK)).count() + filled.range((x, cy)..(x, cy + CHUNK)).filter(|q| !w.floor.contains_key(q)).count()) as u32).sum(); } a.bare = a.bare.min(trees * 3);
        let near = self.scars.iter().any(|s| { let (x, y) = (s.x.div_euclid(T), s.y.div_euclid(T)); x > cx - 13 && x < cx + CHUNK + 13 && y > cy - 10 && y < cy + CHUNK + 10 });
        let n = if near { (cy..cy + CHUNK).map(|y| (cx..cx + CHUNK).filter(|x| self.burnt(*x, y) && !w.is_water(*x, y) && !w.floor.contains_key(&(*x, y)) && !filled.contains(&(*x, y))).count() as u32).sum() } else { 0 };
        self.areas[k as usize].burnt = n;
    }
    /// Did an atomic bomb burn this tile? Each burns an oval of 24 by 17.
    pub fn burnt(&self, tx: i32, ty: i32) -> bool { self.scars.iter().any(|s| { let (dx, dy) = ((tx - s.x.div_euclid(T)) as i64, (ty - s.y.div_euclid(T)) as i64); dx * dx * 289 + dy * dy * 576 <= 144 * 289 }) }
    /// The evolution factor in thousandths.
    pub fn evolution(&self) -> i64 { let t = self.evo.iter().map(|v| *v as i128).sum::<i128>(); (t * 1000 / (EVO + t)) as i64 }
    pub fn add_smog(&mut self, x: i32, y: i32, n: i64) { self.made_total += n; if let Some(a) = self.areas.get_mut(chunk_of(x, y)) { a.smog += n; } }
    pub fn smog(&self, x: i32, y: i32) -> i64 { self.areas.get(chunk_of(x, y)).map_or(0, |a| a.smog) }
    pub fn unit(&self, id: u32) -> Option<&Unit> { self.units.binary_search_by_key(&id, |u| u.id).ok().map(|i| &self.units[i]) }
    pub fn dice(&mut self, w: &World, n: u32) -> u32 { self.rolls = self.rolls.wrapping_add(1); if n == 0 { 0 } else { hash(w.seed ^ 0xC0B7, w.tick as i32, self.rolls) % n } }
    /// Something of an enemy's stays behind.
    pub fn lie(&mut self, x: i32, y: i32, t: u64, s: Show) { self.bodies.push_back((x, y, t, s)); if self.bodies.len() > BODIES { self.bodies.pop_front(); } }
    /// Something of the player's is a ruin now.
    pub fn ruin(&mut self, x: i32, y: i32, w: u8) { let (x, y) = (x.div_euclid(T), y.div_euclid(T)); if World::ix(x, y).is_some() && self.ruins.len() < RUINS { self.ruins.insert(crate::plans::tile(x, y), w); } }
    /// A new building takes the place of ruins.
    pub fn clear_ruins(&mut self, x: i32, y: i32, w: i32, h: i32) {
        if self.ruins.is_empty() { return; }
        for b in y - 5..y + h + 5 { for a in x - 5..x + w + 5 { if World::ix(a, b).is_none() { continue; } let k = crate::plans::tile(a, b); if let Some(r) = self.ruins.get(&k) { let (r0, r1) = (*r as i32 / 2, (*r as i32 - 1) / 2); if a + r1 >= x && a - r0 < x + w && b + r1 >= y && b - r0 < y + h { self.ruins.remove(&k); } } } }
    }
    pub fn show(&mut self, x: i32, y: i32, t: u64, s: Show) { self.shows.push((x, y, t, s)); }
}

/// Put nests and worms on a new map, in clusters that grow with distance from the start.
pub fn place_nests(w: &mut World, p: &Protos) {
    let r = &p.combat;
    if !r.enemies || r.nests.is_empty() || r.map.cell == 0 { return; }
    let (seed, cell) = (w.seed ^ 0x4E57, r.map.cell);
    let nest = |k: usize| p.ents.iter().position(|e| e.id == r.nests[k].id).map(|i| i as Id);
    let worm = |k: usize| p.ents.iter().position(|e| e.id == r.worms[k].id).map(|i| i as Id);
    let (sx, sy) = w.start;
    let away = |x: i32, y: i32| isqrt(((x - sx) as i64).pow(2) + ((y - sy) as i64).pow(2)) as i32;
    // One base around a point: nests first, then worms. `key` tells bases apart. Gives the number of nests that found room.
    let base = |w: &mut World, bx: i32, by: i32, key: (i32, i32)| {
        let far = away(bx, by);
        let grow = ((far - r.map.clear) * 100 / (OLD / 2)).clamp(0, 100);
        let most = r.map.nests.0 + (r.map.nests.1 - r.map.nests.0) * grow / 100;
        let n = 1 + (hash(seed, key.0 + 3, key.1) % most.max(1) as u32) as i32;
        let worms = 1 + (hash(seed, key.0 + 4, key.1) % (n as u32 + 1)) as i32;
        let spread = 6 + 3 * n;
        let mut stood = 0;
        for k in 0..n + worms {
            for attempt in 0..6 {
                let q = |j: i32| hash(seed ^ 77, key.0 + k * 20 + attempt, key.1 * 10 + j);
                let (x, y) = (bx + (q(0) % (2 * spread as u32 + 1)) as i32 - spread, by + (q(1) % (2 * spread as u32 + 1)) as i32 - spread);
                if away(x, y) < r.map.clear { continue; }
                let e = if k < n { nest((q(2) % 100 < 40) as usize % r.nests.len()) } else {
                    let ok: Vec<usize> = (0..r.worms.len()).filter(|i| r.worms[*i].from_tiles <= far).collect();
                    if ok.is_empty() { None } else { worm(ok[q(2) as usize % ok.len()]) }
                };
                if let Some(e) = e { if settle(w, p, e, x, y) != 0 { stood += (k < n) as i32; break; } }
            }
        }
        stood
    };
    // Every map has two bases at much the same distance, on different sides, so that no start is much safer than another.
    let (from, edge) = r.map.two;
    let mut first: Option<(i32, i32)> = None;
    let (mut tries, mut stand) = (0, 0);
    while edge > 0 && stand < 2 && tries < 400 {
        tries += 1;
        let h = |j: i32| (hash(seed ^ 91, tries, j) % (2 * edge as u32 + 1)) as i32 - edge;
        let (dx, dy) = (h(0), h(1));
        if !(from..edge).contains(&(isqrt((dx * dx + dy * dy) as i64) as i32)) || first.map_or(false, |f| f.0 * dx + f.1 * dy > 0) { continue; }
        if base(w, sx + dx, sy + dy, (-1000 * tries, -1)) > 0 { stand += 1; first = Some((dx, dy)); }
    }
    for cy in 0..SIZE / cell { for cx in 0..SIZE / cell {
        let rim = (SIZE - OLD) / 2 / cell; // the middle of the map keeps the bases it always had
        let h = |k: i32| hash(seed, (cx - rim) * 1000 + k, cy - rim);
        let (bx, by) = (cx * cell + (h(1) % cell as u32) as i32, cy * cell + (h(2) % cell as u32) as i32);
        let far = away(bx, by);
        if far < edge.max(r.map.clear - 30) + 30 { continue; }
        let odds = (r.map.bases.0 + r.map.bases.1 * far as i64 / 100) * (cell as i64 * cell as i64) / 1000;
        if h(0) as i64 % 10_000 < odds { base(w, bx, by, ((cx - rim) * 1000, cy - rim)); }
    } }
}
/// Stand a nest or worm somewhere, clearing trees and rocks. Returns 0 if it does not fit.
fn settle(w: &mut World, p: &Protos, e: Id, x: i32, y: i32) -> u32 {
    let q = &p.ents[e as usize];
    for ty in y - 1..y + q.h + 1 { for tx in x - 1..x + q.w + 1 {
        if World::ix(tx, ty).is_none() || w.is_water(tx, ty) { return 0; }
        if let Some(o) = w.at(tx, ty) { if !matches!(p.ents[o.p as usize].kind, Kind::Tree | Kind::Rock | Kind::Cliff) { return 0; } }
    } }
    for ty in y - 1..y + q.h + 1 { for tx in x - 1..x + q.w + 1 { let id = w.id_at(tx, ty); if id != 0 { w.remove(id); } } }
    let id = w.place_raw(p, e, x, y, 0);
    w.get_mut(id).unwrap().status = Status::Working;
    // The map goes on showing what it did until somebody looks again.
    if w.is_charted(x, y) && w.tick > 0 && !w.in_sight(x, y) { w.unseen.push(id); }
    id
}

/// Take away nests and worms close to anything built, as the ground around the start is kept clear on a new map. For factories
/// that are put down whole rather than grown.
pub fn make_room(w: &mut World, p: &Protos) {
    let near: std::collections::BTreeSet<(i32, i32)> = w.iter().map(|e| (e.x / 16, e.y / 16)).collect();
    let k = p.combat.map.clear;
    let out: Vec<u32> = w.ents.iter().flatten().filter(|e| matches!(p.ents[e.p as usize].kind, Kind::Nest | Kind::Worm) && near.iter().any(|n| ((n.0 * 16 + 8 - e.x).pow(2) + (n.1 * 16 + 8 - e.y).pow(2)) < k * k)).map(|e| e.id).collect();
    for id in out { w.remove(id); }
}

/// A map without enemies.
pub fn no_nests(w: &mut World, p: &Protos) {
    let out: Vec<u32> = w.ents.iter().flatten().filter(|e| matches!(p.ents[e.p as usize].kind, Kind::Nest | Kind::Worm)).map(|e| e.id).collect();
    for id in out { w.remove(id); }
}

// ---- the running game ----

impl Game {
    /// Can this be hurt by enemies, and does it belong to the player?
    pub fn is_ours(&self, e: &Ent) -> bool { !self.p.ents[e.p as usize].kind.wild() }
    pub fn max_health(&self, e: &Ent) -> i64 { let h = self.p.combat.hp[e.p as usize]; if self.p.combat.nest_of[e.p as usize].is_some() { h * tougher(self.s.combat.evolution()) / 1000 } else { h } }
    pub fn health(&self, e: &Ent) -> i64 { (self.max_health(e) - self.s.world.hurt.get(&e.id).copied().unwrap_or(0)).max(0) }

    pub fn combat_tick(&mut self) {
        if self.p.combat.units.is_empty() { return; }
        let t = self.s.world.tick;
        if self.s.combat.areas.is_empty() { self.s.combat = Combat::new(&self.p.clone(), &self.s.world); }
        if t as i64 % BEAT == 0 { self.pollution_beat(); }
        // One chunk is counted again every tick, so felled trees are noticed within half a minute.
        { let p = self.p.clone(); self.s.combat.survey(&p, &self.s.world, &self.s.terrain.filled, (t % (CHUNKS * CHUNKS) as u64) as i32); }
        if self.p.combat.enemies && !self.s.combat.calm {
            if t % 10 == 0 && !self.p.combat.quiet { self.nests_tick(); }
            self.groups_tick();
            if t >= self.s.combat.expand_at && self.p.combat.settle { self.expand(); }
            self.creatures_tick();
            self.worms_tick();
        }
        self.weapons_tick();
        let c = &mut self.s.combat;
        while c.bodies.front().map_or(false, |b| t >= b.2 + LIES) { c.bodies.pop_front(); }
        c.shows.retain(|s| t < s.2 + match s.3 { Show::Tracer { .. } => 4, Show::Beam { .. } => 14, Show::Bite => 8, Show::Burst { .. } => 26, Show::Body { .. } => 1500, Show::Wreck { .. } => 1500, Show::Puff | Show::Muzzle { .. } => 30, Show::Slime { .. } => 60, Show::Nuke => 240, Show::Spark { .. } => 8 });
    }

    fn pollution_beat(&mut self) {
        let p = self.p.clone();
        let w = &self.s.world;
        let c = &mut self.s.combat;
        let mut made = 0;
        for e in w.iter() {
            // More energy, more smoke; productivity modules add their own on top.
            let fx = self.layout.fx.get(e.id as usize).copied().unwrap_or_default();
            let mut k = p.combat.smoke[e.p as usize] * (100 + fx.power) / 100 * (100 + fx.pollution) / 100;
            // A machine short of electricity smokes as little as it works.
            if e.status == Status::LowPower {
                let (need, can) = self.layout.net.get(e.id as usize).and_then(|n| self.s.power.get(*n as usize)).copied().unwrap_or((0, 0));
                k = k * (can * 1000 / need.max(1)).min(1000) / 1000;
            }
            if k == 0 || !matches!(e.status, Status::Working | Status::LowPower) { continue; }
            made += k;
            *c.smoked.entry(e.p).or_insert(0) += k;
            c.areas[chunk_of(e.cx2() / 2, e.cy2() / 2)].smog += k;
        }
        c.made_total += made;
        let ev = &p.combat.evolution;
        c.evo[0] += ev.second_e12 * BEAT / 60;
        c.evo[1] += (made as i128 * ev.pollution_e12 as i128 / UNIT as i128) as i64;
        let absorbed = p.combat.absorbed;
        // Spread: from 15 units on, two in every hundred go to each neighbour.
        let old: Vec<i64> = c.areas.iter().map(|a| a.smog).collect();
        for y in 0..CHUNKS { for x in 0..CHUNKS {
            let i = (y * CHUNKS + x) as usize;
            if old[i] < 15 * UNIT { continue; }
            let k = old[i] * p.combat.spread / 100;
            for d in 0..4 { let (nx, ny) = (x + DX[d], y + DY[d]); c.areas[i].smog -= k; if nx >= 0 && ny >= 0 && nx < CHUNKS && ny < CHUNKS { c.areas[(ny * CHUNKS + nx) as usize].smog += k; } }
        } }
        let mut soaked = [0i64; 3];
        // The ground, water and trees soak it up; thick smog strips the trees.
        for (i, a) in c.areas.iter_mut().enumerate() {
            if a.smog <= 0 { continue; }
            let leaves = a.trees as i64 * 3 - a.bare as i64;
            // Burnt ground takes in two thirds of what other ground does.
            let soil = (((CHUNK * CHUNK) as i64 - a.water as i64 - a.paved as i64).max(0) * 36 - a.burnt as i64 * 11) / 2;
            let part = [a.water as i64 * 25 * BEAT / 60 * absorbed / 100, soil * BEAT / 60 * absorbed / 100];
            let soak = (a.water as i64 * 25 + soil + leaves * 1000 / 3 + a.dead as i64 * 100) * BEAT / 60 * absorbed / 100;
            // When there is less than all of them could take, each gets its share.
            let had = a.smog; let took = soak.min(had); let mut left = took;
            for (n, w) in [(POND, part[0]), (SOIL, part[1])] { let k = if soak > 0 { (w as i128 * took as i128 / soak as i128) as i64 } else { 0 }; soaked[(n == SOIL) as usize] += k; left -= k; }
            soaked[2] += left;
            a.smog -= took;
            if a.smog > p.combat.trees.0 * UNIT && a.trees > 0 && (a.bare as i64) < a.trees as i64 * 5 / 2 {
                let n = (a.trees / 40 + (hash(w.seed ^ 5150, w.tick as i32, i as i32) % 40 < a.trees % 40) as u32).min(6);
                let k = (n as i64 * p.combat.trees.1 * UNIT).min(a.smog);
                a.bare += n; a.smog -= k; soaked[2] += k;
            }
        }
        let tree = p.ents.iter().position(|e| e.kind == Kind::Tree).map_or(SOIL, |e| e as Id);
        for (n, k) in [(POND, soaked[0]), (SOIL, soaked[1]), (tree, soaked[2])] { if k > 0 { *c.soaked.entry(n).or_insert(0) += k; } }
        // Damaged trees grow back, slowly.
        let sick: Vec<u32> = self.s.world.hurt.keys().copied().filter(|i| !c.blazes.contains_key(i) && self.s.world.get(*i).map_or(false, |e| p.ents[e.p as usize].kind == Kind::Tree)).collect();
        for i in sick { let h = self.s.world.hurt.get_mut(&i).unwrap(); *h -= 500; if *h <= 0 { self.s.world.hurt.remove(&i); } }
        // Nests eat it and save it up for attackers.
        if !p.combat.enemies || c.calm { return; }
        let evo = c.evolution();
        let nests = c.nests.clone();
        for id in nests {
            let Some(e) = self.s.world.get(id) else { continue };
            let ep = e.p;
            let Some(k) = p.combat.nest_of[e.p as usize] else { continue };
            let i = chunk_of(e.cx2() / 2, e.cy2() / 2);
            let smog = self.s.combat.areas[i].smog;
            let top = p.combat.makes[k].iter().filter(|m| weight(&m.1, evo) > 0).map(|m| p.combat.units[m.0].cost).max().unwrap_or(0) * UNIT;
            if smog > 0 && e.energy <= 3 * top {
                let eat = (20 * UNIT + smog / 100).min(smog);
                self.s.combat.areas[i].smog -= eat;
                *self.s.combat.soaked.entry(ep).or_insert(0) += eat;
                self.s.world.get_mut(id).unwrap().energy += eat;
                if self.s.combat.reached_at.is_none() { self.s.combat.reached_at = Some(self.s.world.tick); self.s.combat.reached = (self.s.world.get(id).unwrap().cx2() / 2, self.s.world.get(id).unwrap().cy2() / 2); }
            }
            self.mend(id, p.combat.nests[k].regen * BEAT / 60);
        }
        for id in self.s.combat.worms.clone() { if let Some(k) = self.s.world.get(id).and_then(|e| p.combat.worm_of[e.p as usize]) { self.mend(id, p.combat.worms[k].regen * BEAT / 60); } }
    }
    /// Give an entity some of its health back. Returns how much it could use.
    pub fn mend(&mut self, id: u32, by: i64) -> i64 {
        let by = by * self.s.world.get(id).and_then(|e| self.p.combat.repair.quick.get(&self.p.ents[e.p as usize].id)).copied().unwrap_or(1);
        let Some(h) = self.s.world.hurt.get_mut(&id) else { return 0 };
        let k = by.min(*h); *h -= k;
        if *h <= 0 { self.s.world.hurt.remove(&id); }
        k
    }

    /// Nests keep a few creatures around them, and send some off once they have eaten enough pollution.
    /// `prog` counts down to the next one, `energy` is what has been eaten.
    fn nests_tick(&mut self) {
        let p = self.p.clone();
        let evo = self.s.combat.evolution();
        let (px, py) = self.s.player.tile();
        let mut homes: std::collections::HashMap<u32, usize> = Default::default();
        let mut ready: std::collections::HashMap<u32, Vec<u32>> = Default::default();
        for u in &self.s.combat.units { if matches!(u.mode, Mode::Rest | Mode::Home) { *homes.entry(u.nest).or_insert(0) += 1; } if u.mode == Mode::Rest { ready.entry(u.nest).or_default().push(u.id); } }
        for id in self.s.combat.nests.clone() {
            let Some(e) = self.s.world.get(id) else { continue };
            let Some(k) = p.combat.nest_of[e.p as usize] else { continue };
            let (cx, cy, fed) = (e.cx2() / 2, e.cy2() / 2, e.energy);
            // Nests far from everything sleep: nothing they do could be noticed.
            if fed == 0 && ((cx - px).abs() > 100 || (cy - py).abs() > 100) { continue; }
            let wait = { let e = self.s.world.get_mut(id).unwrap(); e.prog -= 10; e.prog };
            let mine = homes.get(&id).copied().unwrap_or(0);
            if wait <= 0 && mine < p.combat.nests[k].most {
                let (a, b) = p.combat.nest_cooldown;
                self.s.world.get_mut(id).unwrap().prog = a + (b - a) * evo / 1000;
                let list: Vec<(usize, i64)> = p.combat.makes[k].iter().map(|m| (m.0, weight(&m.1, evo))).filter(|m| m.1 > 0).collect();
                let sum: i64 = list.iter().map(|m| m.1).sum();
                if sum > 0 {
                    let mut r = self.s.combat.dice(&self.s.world, sum as u32) as i64;
                    let mut kind = list[0].0;
                    for (u, w) in list { if r < w { kind = u; break; } r -= w; }
                    if let Some((x, y)) = self.free_spot(cx, cy, 4, 9) { self.hatch(kind as u8, x, y, id); }
                }
            }
            // The one that has waited longest joins an attack once it can be paid for from the pollution eaten. Taking whoever is
            // cheapest would send only small creatures and leave the others at home.
            if p.combat.peace { continue; }
            let ready = ready.get(&id).into_iter().flatten().filter_map(|k| self.s.combat.units.binary_search_by_key(k, |u| u.id).ok()).next().filter(|i| p.combat.units[self.s.combat.units[*i].kind as usize].cost * UNIT <= fed);
            if let Some(i) = ready {
                if let Some(g) = self.muster(cx, cy) {
                    let cost = p.combat.units[self.s.combat.units[i].kind as usize].cost * UNIT;
                    self.s.world.get_mut(id).unwrap().energy -= cost;
                    let u = &mut self.s.combat.units[i];
                    u.mode = Mode::Join; u.group = g; u.path.clear(); u.target = Target::None;
                }
            }
        }
    }
    pub fn hatch(&mut self, kind: u8, x: i32, y: i32, nest: u32) -> u32 {
        let c = &mut self.s.combat;
        c.last_id += 1;
        let u = Unit { id: c.last_id, kind, x: x * T + T / 2, y: y * T + T / 2, burning: (0, 0), slowed: (0, 100), stunned: 0, health: self.p.combat.units[kind as usize].health, face: (c.last_id % 8) as u8, nest, group: 0, mode: Mode::Rest, target: Target::None, path: vec![], step: 0, cool: 0, stuck: 0, walking: false, patience: 0, look: 0, straight: false };
        c.units.push(u);
        c.last_id
    }
    /// A clear tile between `near` and `far` tiles from a point.
    pub fn free_spot(&mut self, x: i32, y: i32, near: i32, far: i32) -> Option<(i32, i32)> {
        for _ in 0..24 {
            let n = (2 * far + 1) as u32;
            let (dx, dy) = (self.s.combat.dice(&self.s.world, n) as i32 - far, self.s.combat.dice(&self.s.world, n) as i32 - far);
            if dx.abs().max(dy.abs()) < near { continue; }
            let (tx, ty) = (x + dx, y + dy);
            if tx > 1 && ty > 1 && tx < SIZE - 2 && ty < SIZE - 2 && !self.s.world.is_water(tx, ty) && self.s.world.id_at(tx, ty) == 0 { return Some((tx, ty)); }
        }
        None
    }

    /// The attack group gathering near a nest, or a new one.
    fn muster(&mut self, x: i32, y: i32) -> Option<u32> {
        let r = self.p.combat.groups.clone();
        let most = r.most;
        let c = &self.s.combat;
        let waiting = |g: &&Group| !g.marching && !g.settle;
        let near = c.groups.iter().filter(waiting).filter(|g| (g.x - x).abs().max((g.y - y).abs()) < 64 && self.s.world.tick < g.leave).find(|g| c.units.iter().filter(|u| u.group == g.id).count() < most);
        if let Some(g) = near { return Some(g.id); }
        if c.groups.iter().filter(waiting).count() >= r.groups { return None; }
        let (gx, gy) = self.free_spot(x, y, 9, 16)?;
        let wait = r.gather.0 as u64 + self.s.combat.dice(&self.s.world, r.gather.1 - r.gather.0) as u64;
        let c = &mut self.s.combat;
        c.last_id += 1;
        c.groups.push(Group { id: c.last_id, x: gx, y: gy, leave: self.s.world.tick + wait, marching: false, settle: false, path: vec![], rear: 0, next_settler: 0 });
        Some(c.last_id)
    }

    fn groups_tick(&mut self) {
        let t = self.s.world.tick;
        if t % 30 != 0 { return; }
        let late = self.p.combat.groups.late;
        for i in 0..self.s.combat.groups.len() {
            let g = self.s.combat.groups[i].clone();
            let members: Vec<usize> = (0..self.s.combat.units.len()).filter(|k| self.s.combat.units[*k].group == g.id).collect();
            if g.marching {
                self.s.combat.groups[i].rear = members.iter().map(|k| &self.s.combat.units[*k]).filter(|u| u.mode == Mode::March).map(|u| u.step).min().unwrap_or(0);
                if g.settle { self.settlers(i, &members); }
                continue;
            }
            if members.is_empty() { continue; }
            if t < g.leave { continue; }
            let here = |g: &Game, k: usize| { let u = &g.s.combat.units[k]; (u.x / T - g.s.combat.groups[i].x).abs().max((u.y / T - g.s.combat.groups[i].y).abs()) <= 8 };
            let (come, missing): (Vec<usize>, Vec<usize>) = members.iter().partition(|k| here(self, **k));
            if !missing.is_empty() && t < g.leave + late { continue; }
            for k in missing { let u = &mut self.s.combat.units[k]; u.group = 0; u.mode = Mode::Home; u.path.clear(); }
            if come.is_empty() { continue; }
            let path = if g.settle { Some(g.path.clone()) } else { self.prey(g.x, g.y).and_then(|id| { let e = self.s.world.get(id).unwrap(); let r = (e.x, e.y, e.w, e.h); self.route((g.x, g.y), r, 600_000) }) };
            match path {
                Some(path) => {
                    let g = &mut self.s.combat.groups[i]; g.marching = true; g.path = path;
                    if !g.settle { self.s.combat.attacks += 1; }
                    for k in come { let u = &mut self.s.combat.units[k]; u.mode = Mode::March; u.step = 0; u.path.clear(); u.target = Target::None; }
                }
                // Nothing to attack, or no way over land.
                None => for k in come { let u = &mut self.s.combat.units[k]; u.group = 0; u.mode = Mode::Home; },
            }
        }
        let alive: std::collections::BTreeSet<u32> = self.s.combat.units.iter().map(|u| u.group).collect();
        self.s.combat.groups.retain(|g| alive.contains(&g.id) || (!g.marching && t < g.leave));
    }

    /// What an attack from here goes for: follow the smog to where it is thickest, then the nearest thing that smokes.
    fn prey(&self, x: i32, y: i32) -> Option<u32> {
        let c = &self.s.combat;
        let (mut cx, mut cy) = (x / CHUNK, y / CHUNK);
        loop {
            let at = |a: i32, b: i32| if a >= 0 && b >= 0 && a < CHUNKS && b < CHUNKS { c.areas[(b * CHUNKS + a) as usize].smog } else { -1 };
            let mut best = (at(cx, cy), cx, cy);
            for b in cy - 1..=cy + 1 { for a in cx - 1..=cx + 1 { if at(a, b) > best.0 { best = (at(a, b), a, b); } } }
            if (best.1, best.2) == (cx, cy) { break; }
            cx = best.1; cy = best.2;
        }
        let m = (cx * CHUNK + CHUNK / 2, cy * CHUNK + CHUNK / 2);
        self.s.world.iter().filter(|e| self.p.combat.smoke[e.p as usize] > 0).min_by_key(|e| (((e.x - m.0) as i64).pow(2) + ((e.y - m.1) as i64).pow(2), e.id)).map(|e| e.id)
    }

    // ---- new nests ----

    fn expand(&mut self) {
        let p = self.p.clone();
        let r = &p.combat.expansion;
        let evo = self.s.combat.evolution();
        // Parties come more often as evolution goes on.
        let (a, b) = (r.wait.0 as i64, r.wait.1 as i64);
        let top = b + (a - b) * evo / 1000;
        self.s.combat.expand_at = self.s.world.tick + a as u64 + self.s.combat.dice(&self.s.world, (top - a).max(1) as u32) as u64;
        let n = (CHUNKS * CHUNKS) as usize;
        let (mut nest, mut ours) = (vec![false; n], vec![false; n]);
        for e in self.s.world.iter() { ours[chunk_of(e.x, e.y)] = true; }
        for e in self.s.combat.nests.iter().filter_map(|i| self.s.world.get(*i)) { nest[chunk_of(e.x, e.y)] = true; }
        // Score a chunk by how empty its surroundings are: what a neighbour takes off halves with every chunk of distance. Things
        // the player has built keep parties away, but not for certain.
        let mut list: Vec<(usize, i64)> = vec![];
        for k in 0..n {
            let (cx, cy) = (k as i32 % CHUNKS, k as i32 / CHUNKS);
            if nest[k] || self.s.combat.areas[k].water * 5 > (CHUNK * CHUNK) as u32 { continue; }
            let (mut near, mut crowd) = (i32::MAX, 0i64);
            for y in (cy - 6).max(0)..=(cy + 6).min(CHUNKS - 1) { for x in (cx - 6).max(0)..=(cx + 6).min(CHUNKS - 1) {
                let q = (y * CHUNKS + x) as usize; let d = (x - cx).abs() + (y - cy).abs(); let far2 = (x - cx).pow(2) + (y - cy).pow(2);
                if nest[q] { near = near.min(far2); if d <= 6 { crowd += halved(3000, far2); } }
                if ours[q] && d <= 3 { crowd += halved(500, far2); }
            } }
            let score = 1_000_000 / (1000 + crowd);
            if near > r.chunks.0.pow(2) && near < r.chunks.1.pow(2) && score >= 200 { list.push((k, score)); }
        }
        if list.is_empty() { return; }
        let sum: i64 = list.iter().map(|l| l.1).sum();
        let mut roll = self.s.combat.dice(&self.s.world, sum as u32) as i64;
        let mut k = list[0].0;
        for (c, s) in list { if roll < s { k = c; break; } roll -= s; }
        let goal = (k as i32 % CHUNKS * CHUNK + CHUNK / 2, k as i32 / CHUNKS * CHUNK + CHUNK / 2);
        // The nearest nest sends the party.
        let from = self.s.combat.nests.iter().filter_map(|i| self.s.world.get(*i)).min_by_key(|e| (((e.x - goal.0) as i64).pow(2) + ((e.y - goal.1) as i64).pow(2), e.id)).map(|e| (e.id, e.cx2() / 2, e.cy2() / 2, p.combat.nest_of[e.p as usize].unwrap_or(0)));
        let Some((id, nx, ny, kind)) = from else { return };
        let Some((gx, gy)) = self.free_spot(nx, ny, 5, 12) else { return };
        let Some(path) = self.route((gx, gy), (goal.0, goal.1, 1, 1), 200_000) else { return };
        let size = r.size.0 + (r.size.1 - r.size.0) * evo / 1000 + self.s.combat.dice(&self.s.world, 3) as i64;
        let mut size = size.min(r.size.1);
        self.s.combat.last_id += 1;
        let g = self.s.combat.last_id;
        self.s.combat.groups.push(Group { id: g, x: gx, y: gy, leave: self.s.world.tick, marching: false, settle: true, path, rear: 0, next_settler: 0 });
        let list: Vec<(usize, i64)> = p.combat.makes[kind].iter().map(|m| (m.0, weight(&m.1, evo))).filter(|m| m.1 > 0).collect();
        // Whoever is at home in the nests around there goes, the nearest nests first. Nests that slept make up the number.
        let mut homes: Vec<(i64, u32)> = self.s.combat.nests.iter().filter_map(|i| self.s.world.get(*i)).filter(|e| (e.x - nx).abs().max((e.y - ny).abs()) < 2 * CHUNK).map(|e| (((e.x - goal.0) as i64).pow(2) + ((e.y - goal.1) as i64).pow(2), e.id)).collect();
        homes.sort_unstable();
        for (_, n) in homes { for u in self.s.combat.units.iter_mut().filter(|u| u.nest == n && u.mode == Mode::Rest) { if size == 0 { break; } size -= 1; u.group = g; u.mode = Mode::Join; u.path.clear(); u.step = 0; u.target = Target::None; } }
        for _ in 0..size {
            let Some((x, y)) = self.free_spot(gx, gy, 0, 4) else { continue };
            let u = list[self.s.combat.dice(&self.s.world, list.len() as u32) as usize].0;
            self.hatch(u as u8, x, y, id);
            let u = self.s.combat.units.last_mut().unwrap(); u.group = g; u.mode = Mode::Join;
        }
    }
    /// A party that has arrived turns into nests and worms, one creature at a time.
    fn settlers(&mut self, i: usize, members: &[usize]) {
        let p = self.p.clone();
        let g = self.s.combat.groups[i].clone();
        let t = self.s.world.tick;
        // Nests put up by the first of them can stand in the way of the rest: held up there is as good as arrived.
        let there = members.iter().copied().find(|k| { let u = &self.s.combat.units[*k]; u.step as usize + 1 >= g.path.len() || g.next_settler > 0 && u.stuck > 60 });
        let (Some(k), true) = (there, t >= g.next_settler) else { return };
        let (cx, cy) = (g.path.last().unwrap().0 as i32, g.path.last().unwrap().1 as i32);
        let evo = self.s.combat.evolution();
        let first = g.next_settler == 0;
        self.s.combat.groups[i].next_settler = t + 240;
        self.s.combat.units.remove(k);
        let nest = first || self.s.combat.dice(&self.s.world, 2) == 0;
        let id = if nest { p.combat.nests[self.s.combat.dice(&self.s.world, p.combat.nests.len() as u32) as usize].id.clone() } else {
            let ok: Vec<usize> = (0..p.combat.worms.len()).filter(|w| p.combat.worms[*w].from_evolution <= evo).collect();
            if ok.is_empty() { return; }
            p.combat.worms[ok[self.s.combat.dice(&self.s.world, ok.len() as u32) as usize]].id.clone()
        };
        for _ in 0..12 {
            let (x, y) = (cx + self.s.combat.dice(&self.s.world, 19) as i32 - 9, cy + self.s.combat.dice(&self.s.world, 19) as i32 - 9);
            // What the player has built there is broken to make room.
            let e = p.ent(&id);
            let (w, h) = (p.ents[e as usize].w, p.ents[e as usize].h);
            let spots: Vec<(i32, i32)> = (y - 1..y + h + 1).flat_map(|b| (x - 1..x + w + 1).map(move |a| (a, b))).collect();
            if spots.iter().any(|q| World::ix(q.0, q.1).is_none() || self.s.world.is_water(q.0, q.1) || self.s.world.at(q.0, q.1).map_or(false, |o| matches!(p.ents[o.p as usize].kind, Kind::Nest | Kind::Worm))) { continue; }
            for q in &spots { if let Some(o) = self.s.world.at(q.0, q.1).filter(|o| self.is_ours(o)) { let o = o.id; self.hurt_entity(o, Harm::Physical, 1_000_000_000_000); } }
            let e = settle(&mut self.s.world, &p, e, x, y);
            if e != 0 { if nest { self.s.combat.nests.push(e); } else { self.s.combat.worms.push(e); } break; }
        }
    }

    // ---- harm ----

    /// Hurt an entity (damage in thousandths before resistance), and take it off the map if that kills it.
    pub fn hurt_entity(&mut self, id: u32, harm: Harm, d: i64) {
        let Some(e) = self.s.world.get(id) else { return };
        let p = self.p.clone();
        let q = &p.ents[e.p as usize];
        let d = p.combat.armor[e.p as usize].apply(harm, d);
        let (x, y, w, ours, pid) = (e.cx2() * T / 2, e.cy2() * T / 2, e.w, self.is_ours(e), e.p as usize);
        let most = self.max_health(e);
        let h = self.s.world.hurt.entry(id).or_insert(0);
        *h += d;
        let dead = *h >= most;
        let t = self.s.world.tick;
        if ours { self.alarm(x, y, if dead { Alarm::Destroyed } else { Alarm::Attacked }); }
        if q.kind == Kind::Nest { self.call_help(x / T, y / T); }
        if !dead { return; }
        if q.kind == Kind::Mine && self.armed(self.s.world.get(id).unwrap()) { self.detonate(id); return; }
        // Once builder robots are known, what is lost leaves a plan to build it again.
        let left = (ours && self.s.robots.leaves && q.item.is_some() && !self.s.player.plans.decon.contains_key(&id)).then(|| self.as_ghost(self.s.world.get(id).unwrap()));
        // A hot reactor goes up like an atomic bomb.
        if q.kind == Kind::Reactor && self.degrees(self.s.world.get(id).unwrap()) >= crate::heat::GOES_UP { self.s.combat.nukes.push(crate::ordnance::Nuke { x, y, start: t, pct: 100 }); }
        self.s.world.remove(id);
        if let Some(g) = left { self.leave_ghost(g); }
        self.s.combat.show(x, y, t, Show::Burst { r: w * T * 2 / 3 });
        match q.kind { Kind::Tree => {} Kind::Nest | Kind::Worm => self.s.combat.lie(x, y, t, Show::Wreck { w: w as u8 }), _ if ours => self.s.combat.ruin(x, y, w as u8), _ => self.s.combat.show(x, y, t, Show::Wreck { w: w as u8 }) }
        match q.kind {
            Kind::Nest => { self.s.combat.nests.retain(|k| *k != id); self.s.combat.evo[2] += p.combat.evolution.nest_e12; let n = p.combat.nests[p.combat.nest_of[pid].unwrap()].id.clone(); *self.s.combat.kills.entry(n).or_insert(0) += 1; }
            Kind::Worm => { self.s.combat.worms.retain(|k| *k != id); let n = p.combat.worms[p.combat.worm_of[pid].unwrap()].id.clone(); *self.s.combat.kills.entry(n).or_insert(0) += 1; }
            Kind::Tree | Kind::Rock => *self.s.combat.felled.entry(q.id.clone()).or_insert(0) += 1,
            _ => { *self.s.combat.lost.entry(q.id.clone()).or_insert(0) += 1; let at = self.from_player(x, y); self.tell(format!("Destroyed: {}{at}", q.name.to_lowercase())); self.first("lost:building".into()); }
        }
    }
    /// Where a spot is from the character, in tiles, for a message that is read later.
    fn from_player(&self, x: i32, y: i32) -> String {
        let (dx, dy) = ((x - self.s.player.x) / T, (y - self.s.player.y) / T);
        let mut way = Vec::new();
        if dx != 0 { way.push(format!("{} {}", dx.abs(), if dx < 0 { "west" } else { "east" })); }
        if dy != 0 { way.push(format!("{} {}", dy.abs(), if dy < 0 { "north" } else { "south" })); }
        if way.is_empty() { String::new() } else { format!(", {} of you", way.join(", ")) }
    }
}
