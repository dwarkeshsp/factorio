//! Cars, tanks and spidertrons: driving, crashing, fuel, what they carry, their guns, and the remote.
//!
//! They stand on no tile. Places are in 1/256 of a tile like the player's, with a remainder in 1/65536 so that slow movement adds
//! up; speeds are in 1/65536 of a tile a tick; headings run clockwise from north, a full circle being 65536.
use crate::combat::*;
use crate::equipment::*;
use crate::layout::is_belt;
use crate::ordnance::Aim;
use crate::player::inset;
use crate::proto::*;
use crate::robots::Robot;
use crate::sim::Game;
use crate::weapons::Foe;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const F: i64 = 65536;
/// Vehicles are told from entities by this bit where both can be meant, as in the work of robots.
pub const CAR: u32 = 1 << 31;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Make { Car, Tank, Spider }
/// One gun: the ammunition loaded, the magazine in use with the shots left in it, and thousandths of a tick until it can fire again.
#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug)]
pub struct Mount { pub ammo: Stack, pub open: Stack, pub wait: i64 }
/// Where a spidertron was sent.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Goal { To(i32, i32), Player, Car(u32), Ent(u32), Coach(u32), Unit(u32) }
/// A foot: where it stands or stood, where it steps to, and when it set out.
#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug)]
pub struct Foot { pub from: (i32, i32), pub to: (i32, i32), pub at: u64 }

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct Car {
    pub id: u32, pub item: Id, pub x: i32, pub y: i32, #[serde(default)] rest: (i32, i32), pub heading: i32, /** Forwards, or less than nothing backwards. */ pub speed: i64,
    /// A spidertron moves any way it likes.
    #[serde(default)] pub vel: (i64, i64),
    pub fuel: Vec<Stack>, /** Joules left of the piece that burns, and how much it speeds up, in percent. */ pub energy: i64, pub burning: i64, pub quick: i64,
    pub trunk: Vec<Stack>, /** Slots kept for one item. */ #[serde(default)] pub kept: BTreeMap<u16, Id>, /** The first slot closed to machines and robots. */ #[serde(default)] pub limit: Option<u16>,
    pub guns: Vec<Mount>, pub gun: usize, /** Where the turret points. */ pub turret: i32,
    /// Health lost, in thousandths, and when it was last hurt.
    pub harm: i64, pub hurt_at: u64,
    pub grid: Grid, #[serde(default)] pub aid: Aid, #[serde(default)] pub name: String, #[serde(default)] pub color: u8,
    /// It has braked to a stop: the key must be let go before it sets off the other way.
    #[serde(default)] held: bool, /** Ticks it still backs away from what it ran into. */ #[serde(default)] back: u8,
    /// Acid sticking to it: its harm a second, and until when.
    #[serde(default)] pub acid: (i64, u64),
    /// Looks for targets by itself while somebody drives, and while nobody does.
    #[serde(default)] pub auto: [bool; 2], #[serde(default)] pub goals: Vec<Goal>, /** Where it walks beside what it follows. */ #[serde(default)] pub beside: (i32, i32), /** The nearest it has come to where it goes, and when. */ #[serde(default)] nearest: Option<(i32, u64)>, #[serde(default)] pub feet: Vec<Foot>, #[serde(default)] pub legs_off: bool,
    /// What it asks robots for, and its trash slots.
    #[serde(default)] pub logi: crate::personal::Logi,
    /// It moved in the last tick, for the picture.
    #[serde(default)] pub rolled: i64,
}

/// Everything about vehicles, equipment and what is worn that a saved game keeps.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Garage {
    /// In order of id.
    pub cars: Vec<Car>, next: u32,
    /// The vehicle the character sits in, and the one driven from afar.
    pub riding: Option<u32>, pub pilot: Option<u32>,
    /// Spidertrons the remote is connected to.
    pub picked: Vec<u32>,
    /// What is in armors and vehicles that are items at the moment, and in the grid of the armor that is worn.
    pub kept: BTreeMap<Id, Kept>, pub suit: Grid, pub aid: Aid,
    pub legs_off: bool, pub port_off: bool,
    /// The vehicle being taken down, and how far along that is.
    pub mining: Option<(u32, i64)>,
    /// Construction robots that belong to a personal roboport, and the last number given out.
    pub squad: Vec<Robot>, pub squad_id: u32,
    /// Kinds of armors and vehicles that needed another set of stand-ins, in the order they were made.
    pub more: Vec<Id>,
    /// Cars and tanks turn and roll towards the side of the screen whose key is pressed, instead of being steered.
    pub by_heading: bool,
    /// Remotes in the quickbar: the spidertrons each is connected to.
    pub remotes: BTreeMap<u32, Vec<u32>>,
    /// Vehicles that are planned, those to be taken away, and the equipment some still wait for.
    pub ghosts: BTreeMap<u32, crate::motorpool::CarPlan>, pub last_ghost: u32, pub marked: std::collections::BTreeSet<u32>, pub gaps: BTreeMap<u32, Vec<(Id, u8, u8)>>,
    /// The vehicle whose settings were copied.
    pub copied: Option<crate::motorpool::CarPlan>,
}

/// Sines of a quarter circle in steps of a 256th.
const SINE: [i64; 65] = [0, 1608, 3216, 4821, 6424, 8022, 9616, 11204, 12785, 14359, 15924, 17479, 19024, 20557, 22078, 23586, 25080, 26558, 28020, 29466, 30893, 32303, 33692, 35062, 36410, 37736, 39040, 40320, 41576, 42806, 44011, 45190, 46341, 47464, 48559, 49624, 50660, 51665, 52639, 53581, 54491, 55368, 56212, 57022, 57798, 58538, 59244, 59914, 60547, 61145, 61705, 62228, 62714, 63162, 63572, 63944, 64277, 64571, 64827, 65043, 65220, 65358, 65457, 65516, 65536];
pub fn sine(h: i32) -> i64 {
    let h = h & 65535;
    let r = if h >> 14 & 1 == 1 { 16384 - (h & 16383) } else { h & 16383 };
    let (i, f) = ((r >> 8) as usize, (r & 255) as i64);
    let v = SINE[i] + (SINE[(i + 1).min(64)] - SINE[i]) * f / 256;
    if h >= 32768 { -v } else { v }
}
/// The way a heading points, as a vector of length 65536.
pub fn way(h: i32) -> (i64, i64) { (sine(h), -sine(h + 16384)) }
/// The heading that points along a vector.
pub fn heading(dx: i64, dy: i64) -> i32 {
    let dot = |h: i32| { let w = way(h); w.0 * dx + w.1 * dy };
    let mut best = (0..8).map(|k| k * 8192).max_by_key(|h| dot(*h)).unwrap();
    let mut step = 4096;
    while step > 16 { for h in [best - step, best + step] { if dot(h) > dot(best) { best = h; } } step /= 2; }
    best & 65535
}
/// The shorter way from one heading to another.
pub fn turn(from: i32, to: i32) -> i32 { let d = (to - from) & 65535; if d > 32768 { d - 65536 } else { d } }

impl Make {
    /// Half the width and half the length, in 1/256 tiles.
    pub fn half(self) -> (i64, i64) { match self { Make::Car => (179, 256), Make::Tank => (230, 333), Make::Spider => (230, 230) } }
    fn guns(self) -> &'static [&'static str] { match self { Make::Car => &["vehicle-machine-gun"], Make::Tank => &["tank-cannon", "vehicle-machine-gun", "tank-flamethrower"], Make::Spider => &["spidertron-rocket-launcher"; 4] } }
    /// Percent of the fuel's energy that becomes movement, and what the brakes take, in watts.
    fn engine(self) -> (i64, i64) { match self { Make::Car => (60, 200_000), _ => (90, 800_000) } }
}
/// How far off a main direction a vehicle still falls into it: 4 degrees.
const NEARLY: i32 = 728;
/// Where the keys point on the screen.
fn gas_x(k: [bool; 4]) -> i64 { k[1] as i64 - k[3] as i64 }
fn gas_y(k: [bool; 4]) -> i64 { k[2] as i64 - k[0] as i64 }
/// How much faster than on coal a vehicle picks up speed, in percent.
fn spirit(id: &str) -> i64 { match id { "solid-fuel" => 120, "rocket-fuel" => 180, "nuclear-fuel" => 250, _ => 100 } }

/// What a vehicle has run into.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Hit { Ent(u32), Unit(u32), Car(u32), /** Water, cliffs and the edge of the world. */ Wall }

/// Do a turned box around the origin (its way `u`, half width and length) and an upright one meet? `d` is the way from the first to the second.
fn meet(u: (i64, i64), half: (i64, i64), d: (i64, i64), other: (i64, i64)) -> bool {
    let v = (-u.1, u.0);
    let (hw, hl) = half;
    let (rw, rh) = other;
    d.0.abs() < rw + (hl * u.0.abs() + hw * v.0.abs()) / F && d.1.abs() < rh + (hl * u.1.abs() + hw * v.1.abs()) / F
        && (d.0 * u.0 + d.1 * u.1).abs() / F < hl + (rw * u.0.abs() + rh * u.1.abs()) / F
        && (d.0 * v.0 + d.1 * v.1).abs() / F < hw + (rw * v.0.abs() + rh * v.1.abs()) / F
}

impl Car {
    pub fn at(&self) -> (i32, i32) { (self.x, self.y) }
    fn has_room(&self, i: usize, item: Id) -> bool { self.kept.get(&(i as u16)).map_or(true, |k| *k == item) }
    /// Put things in the trunk; slots kept for the item come first. Returns how many went in.
    pub fn stow(&mut self, p: &Protos, more: Stack) -> u32 { let n = self.trunk.len(); self.stow_in(p, more, n) }
    /// The slots machines and robots may fill.
    pub fn open(&self) -> usize { self.limit.map_or(self.trunk.len(), |n| (n as usize).min(self.trunk.len())) }
    /// Into the first `open` slots only.
    pub fn stow_in(&mut self, p: &Protos, more: Stack, open: usize) -> u32 {
        let Stack { item, n, .. } = more;
        let cap = p.stack(item);
        let mut left = n;
        for pass in 0..3 { for i in 0..open {
            if left == 0 { return n; }
            let mine = self.kept.get(&(i as u16)) == Some(&item);
            let s = self.trunk[i];
            let ok = match pass { 0 => s.n > 0 && s.item == item, 1 => s.n == 0 && mine, _ => s.n == 0 && self.has_room(i, item) };
            if ok { let k = left.min(cap.saturating_sub(s.n)); if k > 0 { self.trunk[i].pour(more, k); left -= k; } }
        } }
        n - left
    }
    /// How many more of an item robots can put in the trunk.
    pub fn space(&self, p: &Protos, item: Id) -> u32 { let cap = p.stack(item); self.trunk.iter().take(self.open()).enumerate().map(|(i, s)| if s.n > 0 { if s.item == item { cap.saturating_sub(s.n) } else { 0 } } else if self.has_room(i, item) { cap } else { 0 }).sum() }
    /// Put the trunk in order, as a spidertron does by itself.
    fn tidy(&mut self) {
        let key = |s: &Stack| if s.n == 0 { (u16::MAX, 0) } else { (s.item, u32::MAX - s.n) };
        if self.kept.is_empty() && self.trunk.windows(2).all(|w| key(&w[0]) <= key(&w[1])) { return; }
        self.trunk.sort_by_key(key);
        if !self.kept.is_empty() { let only: BTreeMap<usize, Id> = self.kept.iter().map(|k| (*k.0 as usize, *k.1)).collect(); crate::keys::settle(&mut self.trunk, &only); }
    }
    pub fn count(&self, item: Id) -> u32 { self.trunk.iter().filter(|s| s.n > 0 && s.item == item).map(|s| s.n).sum() }
    pub fn draw(&mut self, item: Id, n: u32) -> Stack { let mut got = Stack::new(item, 0); for s in self.trunk.iter_mut().rev() { if got.n < n && s.n > 0 && s.item == item { let k = (n - got.n).min(s.n); got.pour(*s, k); s.n -= k; } } got }
}

impl Game {
    pub fn make(&self, item: Id) -> Option<Make> { match self.p.items[item as usize].vehicle.as_ref()?.kind.as_str() { "car" => Some(Make::Car), "tank" => Some(Make::Tank), "spider" => Some(Make::Spider), _ => None } }
    pub fn car(&self, id: u32) -> Option<&Car> { let c = &self.s.garage.cars; c.binary_search_by_key(&id, |c| c.id).ok().map(|i| &c[i]) }
    pub fn car_mut(&mut self, id: u32) -> Option<&mut Car> { let c = &mut self.s.garage.cars; c.binary_search_by_key(&id, |c| c.id).ok().map(|i| &mut c[i]) }
    fn hull(&self, item: Id) -> &VehicleP { self.p.items[item as usize].vehicle.as_ref().expect("a vehicle") }
    pub fn car_health(&self, c: &Car) -> (i64, i64) { let m = self.hull(c.item).health * 1000; ((m - c.harm).max(0), m) }
    pub fn car_name(&self, c: &Car) -> String { if c.name.is_empty() { self.p.items[c.item as usize].name.clone() } else { c.name.clone() } }
    /// The vehicle that answers to the keys, whether the character sits in it or not.
    pub fn driven(&self) -> Option<u32> { self.s.garage.pilot.or(self.s.garage.riding) }
    /// What the screen is centred on.
    pub fn eye(&self) -> (i32, i32) { if let Some(s) = self.s.trains.pilot.and_then(|id| self.spot_of(id)) { return (s.x, s.y); } self.s.garage.pilot.and_then(|id| self.car(id)).map_or((self.s.player.x, self.s.player.y), |c| c.at()) }
    /// How far a point is from a vehicle's side.
    pub fn car_gap(&self, c: &Car, x: i32, y: i32) -> i32 {
        let (u, (hw, hl)) = (way(c.heading), self.make(c.item).unwrap().half());
        let (dx, dy) = ((x - c.x) as i64, (y - c.y) as i64);
        let (a, b) = ((dx * u.0 + dy * u.1).abs() / F - hl, (dx * -u.1 + dy * u.0).abs() / F - hw);
        isqrt(a.max(0).pow(2) + b.max(0).pow(2)) as i32
    }
    pub fn car_in_reach(&self, id: u32) -> bool { self.s.garage.riding == Some(id) || self.car(id).map_or(false, |c| self.car_gap(c, self.s.player.x, self.s.player.y) <= self.p.character.reach * T) }
    /// The vehicle under a point. A spidertron's body hangs above the ground it stands over.
    pub fn car_under(&self, x: i32, y: i32) -> Option<u32> { self.s.garage.cars.iter().filter(|c| if self.make(c.item) == Some(Make::Spider) { self.car_gap(c, x, y + 3 * T / 2) == 0 || self.car_gap(c, x, y) == 0 } else { self.car_gap(c, x, y) == 0 }).max_by_key(|c| (c.y, c.id)).map(|c| c.id) }
    /// The car or tank that covers the middle of a tile, for inserters.
    fn car_on(&self, x: i32, y: i32) -> Option<u32> { let (x, y) = (x * T + T / 2, y * T + T / 2); self.s.garage.cars.iter().find(|c| (c.x - x).abs() < 2 * T && (c.y - y).abs() < 2 * T && self.make(c.item) != Some(Make::Spider) && self.car_gap(c, x, y) == 0).map(|c| c.id) }
    /// Does a vehicle stand in the way of an upright box?
    pub fn car_blocks(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
        let (m, r) = ((((x0 + x1) / 2) as i64, ((y0 + y1) / 2) as i64), (((x1 - x0) / 2) as i64, ((y1 - y0) / 2) as i64));
        self.s.garage.cars.iter().any(|c| { let k = self.make(c.item).unwrap(); k != Make::Spider && meet(way(c.heading), k.half(), (m.0 - c.x as i64, m.1 - c.y as i64), r) })
    }

    // ---- setting down, taking up, getting in and out ----

    /// The heading a vehicle in hand is set down with.
    pub fn car_dir(&self) -> i32 { self.s.player.hand_dir as i32 * 16384 }
    /// Why the vehicle in hand cannot be set down at the pointer.
    pub fn car_problem(&self) -> Option<&'static str> {
        let k = self.make(self.s.player.hand.get()?)?;
        let ((x, y), dir, _) = self.car_berth();
        if self.dist_to(x, y) > self.p.character.reach * T { return Some("Too far away to build"); }
        if k == Make::Spider { return if self.footing(x, y) { None } else { Some("Cannot stand on water") }; }
        match self.hits(x, y, dir, k, 0).first() { None => { let (u, s) = (way(dir), &self.s.player); if meet(u, k.half(), ((s.x - x) as i64, (s.y - y) as i64), (51, 51)) { Some("You are standing in the way") } else { None } } Some(Hit::Wall) => Some("Cannot build there"), Some(_) => Some("Something is in the way") }
    }
    /// Set down the vehicle in hand. True if there was one.
    pub fn place_car(&mut self) -> bool {
        let Some(k) = self.s.player.hand.get().and_then(|i| self.make(i)) else { return false };
        if let Some(why) = self.car_problem() { self.say(why); return true; }
        let (item, hurt, ((x, y), h, ghost)) = (self.s.player.hand.item, self.s.player.hand.hurt as i64, self.car_berth());
        let pl = &mut self.s.player;
        pl.hand.n -= 1;
        if pl.hand.n == 0 { let n = self.p.stack(item); pl.hand = pl.draw(item, n); }
        let new = self.add_car(item, x, y, if k == Make::Spider { 0 } else { h });
        self.car_mut(new).unwrap().harm = hurt;
        if let Some(k) = ghost { self.fill_car_ghost(new, k, true); }
        self.car_built(item);
        self.s.player.spent = Some((self.s.player.aim, self.s.world.tick));
        true
    }
    /// Where the vehicle in the hand would stand: at the pointer, or just where a ghost of it is planned there.
    pub fn car_berth(&self) -> ((i32, i32), i32, Option<u32>) {
        let (x, y) = self.s.player.aim;
        let g = self.s.player.hand.get().and_then(|i| self.car_ghost_at(x, y, Some(self.p.base_of(i))));
        g.map_or(((x, y), self.car_dir(), None), |k| { let c = &self.s.garage.ghosts[&k]; ((c.x, c.y), c.heading, Some(k)) })
    }
    pub(crate) fn car_built(&mut self, item: Id) {
        let id = self.p.items[self.p.base_of(item) as usize].id.clone();
        *self.s.stats.built.entry(id.clone()).or_insert(0) += 1;
        self.first(format!("built:{id}"));
    }
    pub fn add_car(&mut self, item: Id, x: i32, y: i32, heading: i32) -> u32 {
        let kept = self.unkeep(item);
        let item = self.p.base_of(item);
        let q = self.hull(item).clone();
        let k = self.make(item).unwrap();
        self.s.garage.next += 1;
        let id = self.s.garage.next;
        let mut c = Car { id, item, x, y, heading, turret: heading, quick: 100, fuel: vec![Stack::default(); q.fuel_slots], trunk: vec![Stack::default(); q.slots], guns: vec![Mount::default(); k.guns().len()], grid: kept.grid, name: kept.name, color: kept.color, kept: kept.only, limit: kept.limit, logi: kept.logi.unwrap_or_else(|| crate::personal::Logi { trash: vec![Stack::default(); 20], ..Default::default() }), auto: kept.auto.unwrap_or([false, true]), ..Default::default() };
        if k == Make::Spider { c.feet = (0..8).map(|i| { let a = self.foot_spot(x, y, 0, i, (0, 0)); Foot { from: a, to: a, at: 0 } }).collect(); }
        self.s.garage.cars.push(c);
        id
    }
    /// Everything in a vehicle.
    fn car_contents(&self, c: &Car) -> Vec<Stack> { c.trunk.iter().chain(&c.logi.trash).chain(&c.fuel).copied().chain(c.guns.iter().flat_map(|g| g.loaded(&self.p))).filter(|s| s.n > 0).collect() }
    /// Hold the right button on a vehicle to take it up with everything in it. True if that is what the button is doing.
    pub fn mine_car(&mut self) -> bool {
        let (ax, ay) = self.s.player.aim;
        let Some(id) = self.car_under(ax, ay) else { self.s.garage.mining = None; return false };
        if self.driven() == Some(id) || self.s.garage.riding == Some(id) { return true; }
        if !self.car_in_reach(id) { self.say("Too far away to mine"); return true; }
        let had = self.s.garage.mining.filter(|m| m.0 == id).map_or(0, |m| m.1) + self.p.character.mining_speed_pm * self.s.player.mining_pct / 100;
        self.s.garage.mining = Some((id, had));
        if had < self.car_mining(id) { return true; }
        self.s.garage.mining = None;
        let c = self.car(id).unwrap().clone();
        let mut gain = self.car_contents(&c);
        gain.push(Stack::new(c.item, 1));
        let p = self.p.clone();
        if !self.s.player.fits(&p, &gain.iter().map(|s| (s.item, s.n)).collect::<Vec<_>>()) { self.say("Inventory is full"); return true; }
        let gain = self.take_apart(id);
        let p = self.p.clone();
        for s in gain { self.s.player.stow(&p, s); self.gained(s.item, s.n); }
        self.s.player.right = false;
        true
    }
    /// A vehicle becomes an item again, with what was in it.
    pub(crate) fn take_apart(&mut self, id: u32) -> Vec<Stack> {
        let Some(c) = self.car(id).cloned() else { return vec![] };
        let mut gain = self.car_contents(&c);
        gain.push(Stack { item: c.item, n: 1, hurt: c.harm.max(0) as u32 });
        self.s.garage.cars.retain(|o| o.id != id);
        self.forget_car(id);
        let logi = c.logi.sections.iter().any(|s| !s.asks.is_empty() || !s.name.is_empty()) || c.logi.rid || !c.logi.on;
        let logi = logi.then(|| crate::personal::Logi { trash: vec![Stack::default(); c.logi.trash.len()], ..c.logi });
        let item = self.keep(c.item, Kept { grid: c.grid, name: c.name, color: c.color, logi, only: c.kept, limit: c.limit, auto: (c.auto != [false, true]).then_some(c.auto) });
        gain.last_mut().unwrap().item = item;
        gain
    }
    /// Work it takes to take up a vehicle, in the same measure as `mine_need`.
    pub fn car_mining(&self, id: u32) -> i64 { self.car(id).map_or(1, |c| self.hull(c.item).mine_ms * 60) }
    fn forget_car(&mut self, id: u32) {
        let g = &mut self.s.garage;
        if g.pilot == Some(id) { g.pilot = None; }
        if g.riding == Some(id) { g.riding = None; }
        g.picked.retain(|i| *i != id); g.marked.remove(&id); g.gaps.remove(&id);
        for v in g.remotes.values_mut() { v.retain(|i| *i != id); }
        for c in &mut g.cars { c.goals.retain(|o| *o != Goal::Car(id)); }
    }
    /// Enter: into the nearest vehicle, out of the one the character is in, or back from the remote.
    pub fn get_in(&mut self) {
        let (x, y) = (self.s.player.x, self.s.player.y);
        let car = self.s.garage.cars.iter().map(|c| self.car_gap(c, x, y)).min().filter(|d| *d <= 3 * T);
        let coach = self.coach_gap(x, y).filter(|d| *d <= 3 * T);
        let on_foot = self.driven().is_none() && self.s.garage.riding.is_none();
        if self.s.player.down.is_none() && self.s.garage.pilot.is_none() && self.s.trains.pilot.is_none() && (self.riding() || on_foot && coach.map_or(false, |d| car.map_or(true, |c| d < c))) { self.board(); } else { self.enter(); }
    }
    pub fn enter(&mut self) {
        if self.s.player.down.is_some() { return; }
        if self.s.garage.pilot.take().is_some() || self.s.trains.pilot.take().is_some() { return; }
        if self.s.garage.riding.is_some() { self.get_out(false); return; }
        let (x, y) = (self.s.player.x, self.s.player.y);
        let near = self.s.garage.cars.iter().filter(|c| !self.s.garage.marked.contains(&c.id)).map(|c| (self.car_gap(c, x, y), c.id)).filter(|k| k.0 <= 3 * T).min();
        let Some((_, id)) = near else { self.say("No vehicle close enough to get in"); return };
        self.s.garage.riding = Some(id);
        self.s.player.mining = None;
        let at = self.car(id).unwrap().at();
        (self.s.player.x, self.s.player.y) = at;
        self.s.player.walking = false;
        if let Some(c) = self.car_mut(id) { c.goals.clear(); c.nearest = None; }
    }
    /// Step out beside the vehicle. When it is lost there is always a way out.
    fn get_out(&mut self, must: bool) {
        let Some(id) = self.s.garage.riding else { return };
        let (x, y, h) = match self.car(id) { Some(c) => (c.x, c.y, c.heading), None => (self.s.player.x, self.s.player.y, 0) };
        // The driver's door first, then further and further around.
        let spot = (3..if must { 60 } else { 13 }).flat_map(|r| (0..16).map(move |k| (r, k))).map(|(r, k)| { let k = if k % 2 == 1 { -(k + 1) / 2 } else { k / 2 }; let w = way(h - 16384 + k * 4096); (x + (w.0 * r as i64 * 80 / F) as i32, y + (w.1 * r as i64 * 80 / F) as i32) }).find(|q| !self.solid(q.0, q.1));
        match spot {
            Some(q) => { (self.s.player.x, self.s.player.y) = q; self.s.garage.riding = None; self.s.player.face = 4; }
            None if must => self.s.garage.riding = None,
            None => self.say("There is no room to get out here"),
        }
    }

    // ---- fuel, ammunition and cargo ----

    /// Would this gun take this ammunition?
    pub fn gun_takes(&self, make: Make, gun: usize, item: Id) -> bool { let a = self.p.combat.ammo_of[item as usize]; make.guns().get(gun).and_then(|g| self.p.combat.gun(g)).map_or(false, |g| a.map_or(false, |a| a.fits == g.fits)) }
    pub fn car_gun(&self, make: Make, gun: usize) -> Option<(&'static str, GunP)> { let id = *make.guns().get(gun)?; self.p.combat.gun(id).map(|g| (id, g)) }
    /// Put things in a vehicle: fuel and ammunition where they are used, as long as there is room, the rest in the trunk. Returns how many went in.
    pub fn load_car(&mut self, id: u32, more: Stack, by_hand: bool) -> u32 {
        let Stack { item, n, .. } = more;
        let p = self.p.clone();
        let Some(c) = self.car(id) else { return 0 };
        let make = self.make(c.item).unwrap();
        let fits: Vec<usize> = (0..c.guns.len()).filter(|k| self.gun_takes(make, *k, item)).collect();
        let fuel = p.items[item as usize].fuel_j > 0 && p.items[item as usize].fuel_kind.is_empty();
        let cap = p.stack(item);
        let c = self.car_mut(id).unwrap();
        let mut left = n;
        let mut fill = |s: &mut Stack, most: u32| if s.n == 0 || s.item == item { let k = left.min(most.saturating_sub(s.n)); if k > 0 { s.pour(more, k); left -= k; } };
        if fuel { for s in &mut c.fuel { fill(s, if by_hand { cap } else { cap.min(5) }); } }
        for k in fits { fill(&mut c.guns[k].ammo, if by_hand { cap } else { cap.min(10) }); }
        if left > 0 { let open = if by_hand { c.trunk.len() } else { c.open() }; left -= c.stow_in(&p, more.some(left), open); }
        n - left
    }
    /// For an inserter: would a car or tank standing on this tile take the item?
    pub fn car_wants(&self, x: i32, y: i32, item: Id) -> Option<bool> { let c = self.car(self.car_on(x, y)?)?; let cap = self.p.stack(item); Some(c.trunk.iter().take(c.open()).enumerate().any(|(i, s)| (s.n == 0 && c.has_room(i, item)) || (s.n > 0 && s.item == item && s.n < cap))) }
    pub fn car_put(&mut self, x: i32, y: i32, more: Stack) -> Option<u32> { let id = self.car_on(x, y)?; Some(self.load_car(id, more, false)) }
    pub fn car_take(&mut self, x: i32, y: i32, ok: &dyn Fn(&Game, Id) -> bool) -> Option<Stack> {
        let id = self.car_on(x, y)?;
        let i = self.car(id)?.trunk.iter().find(|s| s.n > 0 && ok(self, s.item))?.item;
        Some(self.car_mut(id)?.draw(i, 1))
    }

    // ---- being hurt ----

    pub fn hurt_car(&mut self, id: u32, harm: Harm, d: i64) {
        let t = self.s.world.tick;
        let Some(item) = self.car(id).map(|c| c.item) else { return };
        let d = self.hull(item).resist.apply(harm, d);
        let p = self.p.clone();
        let most = self.hull(item).health * 1000;
        let c = self.car_mut(id).unwrap();
        let d = c.grid.soak(&p, d);
        if d <= 0 { return; }
        c.harm += d; c.hurt_at = t;
        if c.harm >= most { self.wreck(id); }
    }
    /// Lost with everything in it. Whoever sat in it is thrown out unhurt.
    fn wreck(&mut self, id: u32) {
        let c = self.car(id).unwrap().clone();
        let t = self.s.world.tick;
        self.s.garage.cars.retain(|o| o.id != id);
        let rode = self.s.garage.riding == Some(id);
        if rode { self.get_out(true); }
        self.car_remains(&c);
        self.forget_car(id);
        self.s.combat.show(c.x, c.y, t, Show::Burst { r: 2 * T });
        self.s.combat.ruin(c.x, c.y, 2);
        *self.s.combat.lost.entry(self.p.items[c.item as usize].id.clone()).or_insert(0) += 1;
        self.alarm(c.x, c.y, Alarm::Destroyed);
        let name = self.car_name(&c);
        self.tell(if rode { format!("Your {} was destroyed", name.to_lowercase()) } else { format!("Destroyed: {name}") });
    }
    /// Vehicles within `r` of an explosion or of acid coming down. The one that is driven counts too.
    pub fn hurt_cars(&mut self, x: i32, y: i32, r: i32, harm: Harm, d: i64) {
        let coaches: Vec<u32> = self.yard.spots.values().flatten().filter(|s| (s.x - x).abs() < r + 5 * T && (s.y - y).abs() < r + 5 * T && self.coach_dist(s, x, y) <= r).map(|s| s.id).collect();
        for id in coaches { self.hurt_coach(id, harm, d); }
        if self.s.garage.cars.is_empty() { return; }
        let hit: Vec<u32> = self.s.garage.cars.iter().filter(|c| (c.x - x).abs() < r + 2 * T && (c.y - y).abs() < r + 2 * T && self.car_gap(c, x, y) <= r).map(|c| c.id).collect();
        for id in hit { self.hurt_car(id, harm, d); }
    }
    /// Puddles of acid eat at vehicles and trains that stand in them, driven or not, and go on for two seconds after.
    pub fn cars_in_acid(&mut self) {
        let t = self.s.world.tick;
        if t % 6 != 0 { return; }
        let pools = &self.s.combat.pools;
        let mut hit = vec![];
        for c in &self.s.garage.cars {
            let worst = pools.iter().filter(|o| (c.x - o.x).abs() < o.r + 2 * T && (c.y - o.y).abs() < o.r + 2 * T && self.car_gap(c, o.x, o.y) <= o.r).map(|o| o.harm).max();
            let acid = worst.map_or(c.acid, |h| (h, t + 120));
            if acid.1 > t { hit.push((c.id, acid)); }
        }
        for (id, acid) in hit { if let Some(c) = self.car_mut(id) { c.acid = acid; } self.hurt_car(id, Harm::Acid, acid.0 / 10); }
        if self.s.combat.pools.is_empty() || self.yard.spots.is_empty() { return; }
        let on: Vec<(u32, i64)> = self.yard.spots.values().flatten().filter_map(|s| self.s.combat.pools.iter().filter(|o| (s.x - o.x).abs() < o.r + 5 * T && (s.y - o.y).abs() < o.r + 5 * T && self.coach_dist(s, o.x, o.y) <= o.r).map(|o| o.harm).max().map(|h| (s.id, h))).collect();
        for (id, h) in on { self.hurt_coach(id, Harm::Acid, h / 10); }
    }
    pub fn mend_car(&mut self, id: u32, by: i64) -> i64 { let Some(c) = self.car_mut(id) else { return 0 }; let k = by.min(c.harm); c.harm -= k; k }

    // ---- moving ----

    /// What a car or tank would run into with its middle here.
    pub(crate) fn hits(&self, x: i32, y: i32, h: i32, make: Make, me: u32) -> Vec<Hit> {
        let (u, half) = (way(h), make.half());
        let r = (half.0 + half.1) as i32;
        let mut v = vec![];
        for ty in (y - r).div_euclid(T)..=(y + r).div_euclid(T) { for tx in (x - r).div_euclid(T)..=(x + r).div_euclid(T) {
            let tile = |i: i64, x0: i32, y0: i32, w: i32, h: i32| meet(u, half, (((2 * x0 + w) * T / 2 - x) as i64, ((2 * y0 + h) * T / 2 - y) as i64), ((w * T / 2) as i64 - i, (h * T / 2) as i64 - i));
            if World::ix(tx, ty).is_none() || self.s.world.is_water(tx, ty) { if tile(0, tx, ty, 1, 1) && !v.contains(&Hit::Wall) { v.push(Hit::Wall); } continue; }
            let Some(e) = self.s.world.at(tx, ty) else { continue };
            if v.contains(&Hit::Ent(e.id)) || !self.blocks(e) { continue; }
            let Some(i) = inset(self.p.ents[e.p as usize].kind, e.w) else { continue };
            if tile(i as i64, e.x, e.y, e.w, e.h) { let k = if self.p.ents[e.p as usize].kind == Kind::Cliff { Hit::Wall } else { Hit::Ent(e.id) }; if !v.contains(&k) { v.push(k); } }
        } }
        for o in &self.s.garage.cars { if o.id != me && o.id != 0 && (o.x - x).abs() < 4 * T && (o.y - y).abs() < 4 * T && self.make(o.item) != Some(Make::Spider) {
            // Two turned boxes: close enough to try the one against a few points of the other.
            let (w, q) = (way(o.heading), self.make(o.item).unwrap().half());
            if (-2..=2).any(|a| (-1..=1).any(|b| { let (l, s) = (q.1 * a / 2, q.0 * b); meet(u, half, ((o.x - x) as i64 + (w.0 * l - w.1 * s) / F, (o.y - y) as i64 + (w.1 * l + w.0 * s) / F), (20, 20)) })) { v.push(Hit::Car(o.id)); }
        } }
        // Locomotives and wagons.
        if self.yard.spots.values().flatten().any(|s| (s.x - x).abs() < 6 * T && (s.y - y).abs() < 6 * T && (-4..=4).any(|a| (-1..=1).any(|b| { let (l, k) = (a * crate::trains::HALF as i64 * T as i64 / 4, b * T as i64 * 3 / 4); meet(u, half, ((s.x - x) as i64 + (s.dir.0 as i64 * l - s.dir.1 as i64 * k) / F, (s.y - y) as i64 + (s.dir.1 as i64 * l + s.dir.0 as i64 * k) / F), (60, 60)) }))) && !v.contains(&Hit::Wall) { v.push(Hit::Wall); }
        for k in &self.s.combat.units { if k.health > 0 && (k.x - x).abs() < r + 2 * T && (k.y - y).abs() < r + 2 * T { let s = (self.p.combat.units[k.kind as usize].scale * T / 260) as i64; if meet(u, half, ((k.x - x) as i64, (k.y - y) as i64), (s, s)) { v.push(Hit::Unit(k.id)); } } }
        v
    }
    /// Joules out of the tank, which is filled again from the trunk when it is empty. False when there is no fuel left.
    fn burn_fuel(&self, c: &mut Car, j: i64) -> bool {
        if c.energy < j && c.fuel.iter().all(|s| s.n == 0) {
            let burns = |i: Id| { let q = &self.p.items[i as usize]; q.fuel_j > 0 && q.fuel_kind.is_empty() };
            if let (Some(s), Some(to)) = (c.trunk.iter_mut().find(|s| s.n > 0 && burns(s.item)), c.fuel.first_mut()) { *to = std::mem::take(s); }
        }
        if c.energy < j { if let Some(s) = c.fuel.iter_mut().find(|s| s.n > 0) { let q = &self.p.items[s.item as usize]; s.n -= 1; c.energy += q.fuel_j; c.burning = q.fuel_j; c.quick = spirit(&q.id); } }
        if c.energy < j { return false; }
        c.energy -= j;
        true
    }
    /// How hard a vehicle rolls on the ground under it: 100 is a paved road's.
    fn drag(&self, x: i32, y: i32) -> i64 {
        let (tx, ty) = (x.div_euclid(T), y.div_euclid(T));
        if let Some(i) = self.s.world.floor.get(&(tx, ty)) { return if self.p.items[*i as usize].floor >= 140 { 80 } else { 110 }; }
        match crate::ground::surface(self.s.world.seed, &self.p.terms, tx, ty) { 3 => 180, 2 => 140, _ => 160 }
    }

    pub fn vehicles_tick(&mut self) {
        self.suit_tick();
        if self.s.garage.cars.is_empty() { return; }
        let t = self.s.world.tick;
        let sun = daylight(t);
        let p = self.p.clone();
        let driven = if self.s.player.down.is_none() { self.driven() } else { None };
        let ids: Vec<u32> = self.s.garage.cars.iter().map(|c| c.id).collect();
        for id in ids {
            let Ok(i) = self.s.garage.cars.binary_search_by_key(&id, |c| c.id) else { continue };
            let keys = if driven == Some(id) { self.s.player.keys } else { [false; 4] };
            let make = self.make(self.s.garage.cars[i].item).unwrap();
            let c = &mut self.s.garage.cars[i];
            if !c.grid.gear.is_empty() { let moving = c.speed != 0 || c.vel != (0, 0) || keys.contains(&true); let on = !c.legs_off; c.aid = c.grid.power(&p, sun, moving, sun < 700, on); let (mut g, x, y) = (std::mem::take(&mut c.grid), c.x, c.y); self.grid_lasers(&mut g, x, y); if let Some(c) = self.car_mut(id) { c.grid = g; } } else { c.aid = Aid::default(); }
            for g in &mut self.s.garage.cars[i].guns { if g.wait > 0 { g.wait -= 1000; } }
            if make == Make::Spider { self.stride(id, keys); } else { self.roll(id, make, keys); }
            if make == Make::Spider && (t + id as u64) % 10 == 0 { if let Some(c) = self.car_mut(id) { c.tidy(); } }
            if make == Make::Spider && (t + id as u64) % 15 == 0 { if let Some(c) = self.car(id) { let (x, y) = (c.x.div_euclid(T), c.y.div_euclid(T)); self.s.world.chart(x, y); } }
            self.car_guard(id, make, driven == Some(id));
        }
        if let Some(c) = self.s.garage.riding.and_then(|id| self.car(id)) { let (at, v) = (c.at(), c.vel); self.s.player.speed = ((v.0 / 256) as i32, (v.1 / 256) as i32); (self.s.player.x, self.s.player.y) = at; }
        self.trigger_car();
    }

    /// The key that braked was let go, even if it is pressed again in the same instant: the next press sets off.
    pub fn let_go_of_brake(&mut self) { if let Some(c) = self.driven().and_then(|id| self.car_mut(id)) { c.held = false; } }
    /// A car or a tank rolls: the engine, the brakes, the wheel, and what is in the way.
    fn roll(&mut self, id: u32, make: Make, k: [bool; 4]) {
        let mut c = self.car(id).unwrap().clone();
        let idle = !k.contains(&true) && c.speed == 0;
        let under = self.s.world.at(c.x.div_euclid(T), c.y.div_euclid(T)).filter(|e| is_belt(self.p.ents[e.p as usize].kind)).map(|e| (e.dir as usize, self.p.ents[e.p as usize].speed));
        c.rolled = 0;
        if idle && (under.is_none() || c.aid.still) { let c = self.car_mut(id).unwrap(); c.rolled = 0; c.held = false; c.vel = (0, 0); return; }
        let q = self.hull(c.item).clone();
        let (gain, brake) = make.engine();
        let (mut gas, side) = (k[0] as i64 - k[2] as i64, k[1] as i32 - k[3] as i32);
        // By heading: the way to turn, and forwards, or backwards for a moment after running into something.
        let mut veer = None;
        if self.s.garage.by_heading {
            gas = 0;
            if (gas_x(k), gas_y(k)) != (0, 0) { let d = turn(c.heading, heading(gas_x(k), gas_y(k))); veer = Some(d); gas = if c.back > 0 { -1 } else { 1 }; c.held = false; }
            c.back = c.back.saturating_sub(1);
        }
        // Energy turned into speed: v² grows by twice the joules for each kilogram, on the game's own scale of 361.5.
        let push = |j: i64| (j as i128 * (F * F) as i128 * 20 / (q.weight * 3615) as i128) as i64;
        if gas == 0 { c.held = false; }
        let j = q.power_w / 60;
        if gas != 0 && c.speed.signum() == -gas {
            let v = isqrt((c.speed * c.speed - push(brake / 60)).max(0));
            c.speed = v * -gas;
            if v == 0 { c.held = true; }
        } else if gas != 0 && !c.held {
            if self.burn_fuel(&mut c, j) { let e = j * gain / 100 * c.quick / 100 / if gas < 0 { 2 } else { 1 }; c.speed = gas * isqrt(c.speed * c.speed + push(e)); }
            else if self.s.world.tick % 60 == 0 { self.say(format!("The {} is out of fuel", q_name(self, c.item))); }
        }
        // Rolling resistance. Tanks hardly feel the ground, and exoskeletons in their grid take some of it off.
        let drag = self.drag(c.x, c.y);
        let drag = if make == Make::Tank { 100 + (drag - 100) / 5 } else { drag };
        // In acid it rolls half as badly again.
        let drag = if c.acid.1 > self.s.world.tick { drag * 3 / 2 } else { drag };
        let legs = 100 + c.aid.legs;
        c.speed -= c.speed * 20 * drag * 10_000 / (legs * legs) / 100_000;
        if gas == 0 && c.speed.abs() < 150 { c.speed = 0; }
        // The wheel. A car has to roll to turn, a tank turns where it stands. Left alone near one of the eight main directions, they fall into it.
        let off = turn(c.heading, (c.heading + 4096) & 0xe000);
        if veer.is_none() && (side == 0 || self.s.garage.by_heading) && off != 0 && off.abs() <= NEARLY && c.speed != 0 { veer = Some(off); }
        if side != 0 && !self.s.garage.by_heading || veer.map_or(false, |d| d != 0) {
            let by = match make { Make::Tank => { if c.speed != 0 || self.burn_fuel(&mut c, j / 2) { 229 } else { 0 } } _ => (983 * c.speed.abs() / 9830).min(983) as i32 * if c.speed < 0 { -1 } else { 1 } };
            let d = veer.map_or(side * by, |d| d.clamp(-by.abs(), by.abs()));
            let h = (c.heading + d) & 65535;
            if by != 0 && (self.hits(c.x, c.y, h, make, id).is_empty() || !self.hits(c.x, c.y, c.heading, make, id).is_empty()) { c.heading = h; c.turret = (c.turret + d) & 65535; }
        }
        let u = way(c.heading);
        let (mut dx, mut dy) = (c.speed * u.0 / F, c.speed * u.1 / F);
        if let Some((d, v)) = under.filter(|_| !c.aid.still) { dx += DX[d] as i64 * v as i64 * 256; dy += DY[d] as i64 * v as i64 * 256; }
        let full = |a: i32, r: i32, d: i64| a as i64 * 256 + r as i64 + d;
        let (nx, ny) = (full(c.x, c.rest.0, dx), full(c.y, c.rest.1, dy));
        let to = (nx.div_euclid(256) as i32, ny.div_euclid(256) as i32);
        let hits = if to == (c.x, c.y) { vec![] } else { self.hits(to.0, to.1, c.heading, make, id) };
        // One that is inside of something already, however that came about, can always leave.
        let stuck = !hits.is_empty() && self.hits(c.x, c.y, c.heading, make, id).iter().any(|h| !matches!(h, Hit::Unit(_)));
        let mut cost = 0;
        let mut go = hits.is_empty() || stuck;
        if !go { 
            // Up to the speed that a few ticks of the engine give, it only leans on what is there.
            let lean = c.speed as i128 * c.speed as i128 <= 4 * push(j * gain / 100 * c.quick.max(100) / 100) as i128;
            (go, cost) = self.ram(&mut c, &q, make, hits, lean);
        }
        if go { (c.x, c.y) = to; c.rest = (nx.rem_euclid(256) as i32, ny.rem_euclid(256) as i32); }
        c.vel = if go { (dx, dy) } else { (0, 0) };
        if !go && gas > 0 && veer.map_or(false, |d| d.abs() > 2048) { c.back = 40; }
        c.rolled = c.speed;
        c.rest.0 &= 255; c.rest.1 &= 255;
        if let Some(o) = self.car_mut(id) { let (harm, at) = (o.harm, o.hurt_at); *o = c; o.harm = harm; o.hurt_at = at; }
        if cost > 0 { self.hurt_car(id, Harm::Impact, cost); }
    }
    /// Run into things. Both sides are hurt by the force of it; what breaks is out of the way and costs only the speed it took.
    /// One that only leans on it takes no harm and does none to what the player built. Trees and enemies give way in time.
    /// Returns whether the way is clear now, and the harm to the vehicle.
    fn ram(&mut self, c: &mut Car, q: &VehicleP, make: Make, hits: Vec<Hit>, lean: bool) -> (bool, i64) {
        let force = (1500 * q.weight as i128 * (c.speed as i128 * c.speed as i128) / (F * F) as i128) as i64;
        let (mut clear, mut took) = (true, 0);
        for h in hits {
            let left = match h {
                Hit::Wall => true,
                Hit::Car(_) if lean => true,
                Hit::Ent(id) if lean && self.s.world.get(id).map_or(false, |e| self.is_ours(e)) => true,
                Hit::Ent(id) => { let had = self.s.world.get(id).map_or(0, |e| self.health(e)); if force > 0 { self.hurt_entity(id, Harm::Impact, force); } if self.s.world.get(id).is_none() { took += had.min(force); false } else { true } }
                Hit::Unit(id) => { let had = self.s.combat.unit(id).map_or(0, |u| u.health); if force > 0 { self.hurt_foe(Foe::Unit(id), Harm::Impact, force); } if self.s.combat.unit(id).map_or(true, |u| u.health <= 0) { took += had.min(force); false } else { true } }
                Hit::Car(id) => { self.hurt_car(id, Harm::Impact, force); true }
            };
            if left { clear = false; took += force; }
        }
        let took = took.min(force);
        // A car bounces off what holds; a tank leans on it.
        c.speed = if clear { c.speed.signum() * isqrt((c.speed * c.speed - (took as i128 * (F * F) as i128 / (1500 * q.weight) as i128) as i64).max(0)) } else if make == Make::Car { -c.speed / 4 } else { 0 };
        (clear, if lean { 0 } else { took })
    }

    // ---- spidertrons ----

    /// Where foot `i` would like to stand, a little ahead of a body on its way.
    fn foot_spot(&self, x: i32, y: i32, h: i32, i: usize, vel: (i64, i64)) -> (i32, i32) { let w = way(h + (2 * i as i32 + 1) * 4096); (x + (w.0 * 880 / F) as i32 + (vel.0 / 256 * 9) as i32, y + (w.1 * 880 / F) as i32 + (vel.1 / 256 * 9) as i32) }
    /// Enough dry land for the legs to stand on around here?
    pub(crate) fn footing(&self, x: i32, y: i32) -> bool {
        let dry = |a: i32, b: i32| { let t = (a.div_euclid(T), b.div_euclid(T)); World::ix(t.0, t.1).is_some() && !self.s.world.is_water(t.0, t.1) };
        x > 4 * T && y > 4 * T && x < (SIZE - 4) * T && y < (SIZE - 4) * T && (0..8).filter(|i| { let w = way((2 * i + 1) * 4096); [500, 880, 1300].iter().any(|r| dry(x + (w.0 * r / F) as i32, y + (w.1 * r / F) as i32)) }).count() >= 3
    }
    /// A spidertron's top speed in 1/65536 of a tile a tick: 46 km/h, and 11 more for each exoskeleton at full power.
    fn pace(c: &Car) -> i64 { (4600 + 1100 * c.aid.legs / 30) * F / 21600 }
    /// Where that is which a spidertron goes to or follows; None once it is gone.
    pub fn goal_spot(&self, g: &Goal) -> Option<(i32, i32)> {
        match *g {
            Goal::To(x, y) => Some((x, y)), Goal::Player => Some((self.s.player.x, self.s.player.y)), Goal::Car(o) => self.car(o).map(|o| o.at()), Goal::Coach(o) => self.spot_of(o).map(|s| (s.x, s.y)),
            Goal::Unit(u) => self.s.combat.unit(u).filter(|u| u.health > 0).map(|u| (u.x, u.y)), Goal::Ent(e) => self.s.world.get(e).map(|e| (e.cx2() * T / 2, e.cy2() * T / 2)),
        }
    }
    /// What stands at a spot that a spidertron can follow.
    fn to_follow(&self, x: i32, y: i32, not: &[u32]) -> Option<Goal> {
        if self.s.player.down.is_none() && self.driven().is_none() && !self.riding() && self.dist_to(x, y) < T { return Some(Goal::Player); }
        if let Some(id) = self.car_under(x, y).filter(|id| !not.contains(id)) { return Some(Goal::Car(id)); }
        if let Some(id) = self.coach_under(x, y) { return Some(Goal::Coach(id)); }
        if let Some(Foe::Unit(id)) = self.foe_under(x, y) { return Some(Goal::Unit(id)); }
        self.s.world.get(self.entity_under(x, y)).filter(|e| !matches!(self.p.ents[e.p as usize].kind, Kind::Tree | Kind::Rock | Kind::Cliff)).map(|e| Goal::Ent(e.id))
    }
    /// A place to walk beside what is followed, away from the others that follow it.
    fn place_beside(&self, id: u32, g: Goal) -> (i32, i32) {
        let taken: Vec<(i32, i32)> = self.s.garage.cars.iter().filter(|c| c.id != id && c.goals.contains(&g)).map(|c| c.beside).collect();
        let t = self.s.world.tick as i32;
        (0..24).map(|k| { let h = hash(71, id as i32 * 31 + k, t); let w = way((h % 65536) as i32); let r = (3 * T) as i64 + (h >> 16) as i64 % (T as i64 * if taken.len() < 8 { 3 } else { 9 }); ((w.0 * r / F) as i32, (w.1 * r / F) as i32) })
            .max_by_key(|a| (taken.iter().map(|b| ((a.0 - b.0) as i64).pow(2) + ((a.1 - b.1) as i64).pow(2)).min().unwrap_or(0), a.0, a.1)).unwrap()
    }
    fn stride(&mut self, id: u32, k: [bool; 4]) {
        let t = self.s.world.tick;
        let c = self.car(id).unwrap();
        let top = Self::pace(c);
        let (mut wx, mut wy) = (k[1] as i64 - k[3] as i64, k[2] as i64 - k[0] as i64);
        let steered = wx != 0 || wy != 0;
        let l = if wx != 0 && wy != 0 { 46341 } else { F };
        wx = wx * top * l / F; wy = wy * top * l / F;
        let (mut arrived, mut left) = (false, 0);
        if !steered { if let Some(g) = c.goals.first() {
            // Go to a spot, or walk beside something.
            match self.goal_spot(g) {
                None => arrived = true,
                Some((x, y)) => {
                    let to = matches!(g, Goal::To(..));
                    let (x, y) = if to { (x, y) } else { (x + c.beside.0, y + c.beside.1) };
                    let (dx, dy) = ((x - c.x) as i64, (y - c.y) as i64); let d = isqrt(dx * dx + dy * dy);
                    if d <= 24 { arrived = to; } else { let v = top.min(d * 256 / 14 + 600); wx = dx * v / d; wy = dy * v / d; }
                    if to { left = d as i32; }
                }
            }
        } }
        // Feet that stand on belts are carried along, and the body with them.
        let mut drift = (0i64, 0i64);
        if !c.aid.still { for f in &c.feet { if let Some(e) = self.s.world.at(f.to.0.div_euclid(T), f.to.1.div_euclid(T)) { let q = &self.p.ents[e.p as usize]; if is_belt(q.kind) { drift.0 += DX[e.dir as usize] as i64 * q.speed as i64 * 32; drift.1 += DY[e.dir as usize] as i64 * q.speed as i64 * 32; } } } }
        if !steered && wx == 0 && wy == 0 && c.vel == (0, 0) && !arrived && drift == (0, 0) { return; }
        let mut c = c.clone();
        if steered { c.goals.clear(); c.nearest = None; }
        if arrived { c.goals.remove(0); c.nearest = None; }
        let ease = (top / 24).max(1);
        c.vel.0 += (wx - c.vel.0).clamp(-ease, ease); c.vel.1 += (wy - c.vel.1).clamp(-ease, ease);
        let (nx, ny) = (c.x as i64 * 256 + c.rest.0 as i64 + c.vel.0 + drift.0, c.y as i64 * 256 + c.rest.1 as i64 + c.vel.1 + drift.1);
        let to = (nx.div_euclid(256) as i32, ny.div_euclid(256) as i32);
        if self.footing(to.0, to.1) || !self.footing(c.x, c.y) { (c.x, c.y) = to; c.rest = (nx.rem_euclid(256) as i32, ny.rem_euclid(256) as i32); }
        else if self.footing(to.0, c.y) { c.x = to.0; c.vel.1 = 0; } else if self.footing(c.x, to.1) { c.y = to.1; c.vel.0 = 0; }
        else { c.vel = (0, 0); }
        // Water in the way: it slides along the shore as long as that brings it nearer, then goes on to its next stop.
        if left > 0 && !arrived {
            let (best, at) = c.nearest.unwrap_or((i32::MAX, t));
            if left < best - 32 { c.nearest = Some((left.min(best), t)); }
            else if t > at + 120 && !self.footing(c.x + (wx * T as i64 / 2 / top.max(1)) as i32, c.y + (wy * T as i64 / 2 / top.max(1)) as i32) { c.goals.remove(0); c.nearest = None; self.say(format!("{} cannot get across the water", self.car_name(&c))); }
        }
        c.speed = isqrt(c.vel.0 * c.vel.0 + c.vel.1 * c.vel.1);
        if c.speed > 1500 { let d = turn(c.heading, heading(c.vel.0, c.vel.1)); c.heading = (c.heading + d.clamp(-700, 700)) & 65535; }
        // Every other leg steps while the rest carry.
        for i in 0..8 {
            let to = self.foot_spot(c.x, c.y, c.heading, i, c.vel);
            let f = c.feet[i];
            let far = isqrt(((f.to.0 - to.0) as i64).pow(2) + ((f.to.1 - to.1) as i64).pow(2));
            if t >= f.at + STEP && (far > 420 || (c.speed < 600 && far > 60)) && (0..8).all(|o| o % 2 == i % 2 || t >= c.feet[o].at + STEP || far > 800) { c.feet[i] = Foot { from: f.to, to, at: t }; }
        }
        *self.car_mut(id).unwrap() = c;
    }

    // ---- guns ----

    /// Load a gun that has run dry out of the trunk: what it had before, or else whatever fits. The player's own supplies serve a tank they sit in.
    fn reload(&mut self, id: u32, make: Make, k: usize) -> bool {
        let c = self.car(id).unwrap();
        if c.guns[k].open.n > 0 || c.guns[k].ammo.n > 0 { return true; }
        let last = c.guns[k].open.item;
        let own = make == Make::Tank && self.s.garage.riding == Some(id);
        let mut have: Vec<Id> = c.trunk.iter().filter(|s| s.n > 0).map(|s| s.item).chain(self.s.player.inv.iter().filter(|s| own && s.n > 0).map(|s| s.item)).filter(|i| self.gun_takes(make, k, *i)).collect();
        have.sort(); have.dedup();
        let Some(i) = have.iter().copied().find(|i| *i == last).or(have.first().copied()) else { return false };
        let most = self.p.stack(i).min(10);
        let c = self.car_mut(id).unwrap();
        let mut got = c.draw(i, most);
        if got.n == 0 { got = self.s.player.draw(i, most); }
        self.car_mut(id).unwrap().guns[k].ammo = got;
        true
    }
    /// The ammunition a gun fires next.
    fn loaded(&self, id: u32, k: usize) -> Option<Id> { let g = self.car(id)?.guns.get(k)?; g.open.get().or(g.ammo.get()) }
    /// Use up a shot and wait for the next.
    fn use_shot(&mut self, id: u32, k: usize, q: &GunP) -> Option<Id> {
        let i = self.loaded(id, k)?;
        let shots = self.p.combat.ammo_of[i as usize]?.shots;
        let pause = self.pause(q, i);
        let g = &mut self.car_mut(id)?.guns[k];
        if g.open.n == 0 { g.open = g.ammo.unpack(shots); }
        g.open.n -= 1;
        g.wait += pause;
        Some(i)
    }
    /// Where a gun's shot leaves the vehicle.
    fn muzzle(&self, c: &Car, make: Make) -> (i32, i32) { let l = match make { Make::Tank => 480, Make::Car => 200, Make::Spider => 0 }; let w = way(if make == Make::Tank { c.turret } else { c.heading }); (c.x + (w.0 * l / F) as i32, c.y + (w.1 * l / F) as i32 - if make == Make::Spider { T } else { 0 }) }
    /// The trigger, for whoever drives.
    fn trigger_car(&mut self) {
        let Some(id) = self.driven().filter(|_| self.s.player.down.is_none()) else { return };
        let Some(c) = self.car(id) else { return };
        let make = self.make(c.item).unwrap();
        let (ax, ay) = self.s.player.aim;
        let (x, y, at) = (c.x, c.y, c.gun.min(c.guns.len() - 1));
        if make == Make::Tank && self.s.player.aim_world { let h = heading((ax - x) as i64, (ay - y) as i64); let c = self.car_mut(id).unwrap(); let d = turn(c.turret, h); c.turret = (c.turret + d.clamp(-650, 650)) & 65535; }
        let Some(exact) = self.s.player.trigger else { return };
        // The four launchers of a spidertron take turns.
        let k = if make == Make::Spider { if self.car(id).unwrap().hurried(self.s.world.tick) { return; } (0..4).map(|n| (at + n) % 4).find(|k| self.car(id).unwrap().guns[*k].wait <= 0 && self.reload(id, make, *k)).unwrap_or(at) } else { at };
        // None is ready, but one is loaded: it only has to cool down.
        if make == Make::Spider && self.car(id).unwrap().guns.iter().any(|g| g.wait > 0 && (g.open.n > 0 || g.ammo.n > 0)) && !self.reload(id, make, k) { return; }
        if self.car(id).unwrap().guns[k].wait > 0 { return; }
        let Some((name, q)) = self.car_gun(make, k) else { return };
        if !self.reload(id, make, k) { let n = gun_name(name); self.say(format!("No ammunition for the {n}")); return; }
        let ammo = self.loaded(id, k).unwrap();
        // A tank's own turret has to come round first.
        let c = self.car(id).unwrap();
        if name == "tank-cannon" && turn(c.turret, heading((ax - x) as i64, (ay - y) as i64)).abs() > 2000 { return; }
        let from = self.muzzle(c, make);
        match self.aim_gun(from, &q, ammo, (ax, ay), exact) {
            Ok(aim) => { while self.car(id).map_or(false, |c| c.guns[k].wait <= 0) && self.reload(id, make, k) { let Some(i) = self.use_shot(id, k, &q) else { break }; self.shoot(&q, i, from, aim); } if make == Make::Spider { if let Some(c) = self.car_mut(id) { c.gun = (k + 1) % 4; } } }
            Err("") => {}
            Err(why) => self.say(why),
        }
    }
    /// A spidertron that looks for its own targets.
    fn car_guard(&mut self, id: u32, make: Make, driven: bool) {
        let t = self.s.world.tick;
        if make != Make::Spider || (t + id as u64) % 15 != 0 { return; }
        let Some(c) = self.car(id) else { return };
        if !c.auto[!driven as usize] || (driven && self.s.player.trigger.is_some()) { return; }
        let from = self.muzzle(c, make);
        let Some(k) = (0..4).find(|k| self.car(id).unwrap().guns[*k].wait <= 0 && self.reload(id, make, *k)) else { return };
        let (Some((_, q)), Some(ammo)) = (self.car_gun(make, k), self.loaded(id, k)) else { return };
        // It never lets off an atomic bomb of its own accord.
        if self.p.combat.ammo_of[ammo as usize].map_or(true, |a| a.nuke) { return; }
        let Some((_, foe)) = self.nearest_foe(from.0, from.1, self.reach_of(&q, Some(ammo)), &|_, _| true) else { return };
        let Some((x, y)) = self.foe_spot(foe) else { return };
        if let Some(i) = self.use_shot(id, k, &q) { self.shoot(&q, i, from, Aim { foe: Some(foe), x, y }); }
    }
    /// Tab in a vehicle: the next gun. False if the player's own guns are meant.
    pub fn next_car_gun(&mut self) -> bool {
        let Some(id) = self.driven() else { return false };
        let Some(make) = self.car(id).and_then(|c| self.make(c.item)) else { return false };
        let n = make.guns().len();
        let c = self.car_mut(id).unwrap();
        c.gun = (c.gun + 1) % n;
        if let Some((name, _)) = self.car_gun(make, self.car(id).unwrap().gun) { if make == Make::Tank { let n = gun_name(name); self.say(format!("{}{}", n[..1].to_uppercase(), &n[1..])); } }
        true
    }

    // ---- the remote ----

    /// Connect the remote to the spidertrons in an area, given in 1/256 tiles; with `more` to those besides the ones it has.
    pub fn pick_spiders(&mut self, a: (i32, i32), b: (i32, i32), more: bool) {
        let (x0, y0, x1, y1) = (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1));
        let mut v: Vec<u32> = self.s.garage.cars.iter().filter(|c| self.make(c.item) == Some(Make::Spider) && c.x + T >= x0 && c.x - T <= x1 && c.y + T >= y0 && c.y - 5 * T / 2 <= y1).map(|c| c.id).collect();
        if more { v.extend(&self.s.garage.picked); }
        v.sort(); v.dedup();
        let n = v.len();
        if n == 0 { self.say("No spidertron there"); return; }
        self.s.garage.picked = v;
        self.say(format!("Remote connected to {n} spidertron{}", if n == 1 { "" } else { "s" }));
    }
    /// Keep the spidertrons the remote in the hand is connected to for one in the quickbar. Returns its number.
    pub fn store_remote(&mut self) -> u32 {
        // Those that lie in no quickbar any more are forgotten.
        let used: Vec<u32> = self.s.player.quick.iter().filter_map(|l| match l { Some(crate::player::Link::Spiders(n)) => Some(*n), _ => None }).collect();
        let g = &mut self.s.garage;
        g.remotes.retain(|n, _| used.contains(n));
        let n = (1..).find(|n| !g.remotes.contains_key(n)).unwrap();
        g.remotes.insert(n, g.picked.clone());
        n
    }
    /// The spidertrons a remote in the quickbar is connected to.
    pub fn remote(&self, n: u32) -> Vec<u32> { self.s.garage.remotes.get(&n).cloned().unwrap_or_default() }
    /// Send the connected spidertrons somewhere; with `then` once they are done with where they go already, and after what stands there if something does.
    pub fn send_spiders(&mut self, x: i32, y: i32, then: bool) {
        let list = self.s.garage.picked.clone();
        if list.is_empty() { self.say("The remote is not connected: drag over a spidertron first"); return; }
        let what = Some(()).filter(|_| then).and_then(|_| self.to_follow(x, y, &list)).unwrap_or(Goal::To(x, y));
        // Several keep the places they have to one another.
        let at: Vec<(i32, i32)> = list.iter().filter_map(|i| self.car(*i)).map(|c| c.at()).collect();
        let n = at.len().max(1) as i64;
        let mid = ((at.iter().map(|a| a.0 as i64).sum::<i64>() / n) as i32, (at.iter().map(|a| a.1 as i64).sum::<i64>() / n) as i32);
        for id in list { if let Some(c) = self.car_mut(id) { let g = match what { Goal::To(x, y) => Goal::To(x + (c.x - mid.0).clamp(-8 * T, 8 * T), y + (c.y - mid.1).clamp(-8 * T, 8 * T)), g => g }; if !then { c.goals.clear(); c.nearest = None; } if c.goals.len() < 32 { c.goals.push(g); } }
            if what != Goal::To(x, y) { let b = self.place_beside(id, what); if let Some(c) = self.car_mut(id) { c.beside = b; } }
        }
        if what != Goal::To(x, y) { self.say(if self.s.garage.picked.len() == 1 { "It will follow" } else { "They will follow" }); }
    }
}
/// How long a leg takes for a step, in ticks.
pub const STEP: u64 = 9;
impl Car {
    /// Has one of the launchers fired within the last quarter of a second?
    fn hurried(&self, _t: u64) -> bool { self.guns.iter().any(|g| g.wait > 45_000) }
}
fn q_name(g: &Game, i: Id) -> String { g.p.items[i as usize].name.to_lowercase() }
pub fn gun_name(id: &str) -> &'static str { match id { "tank-cannon" => "tank cannon", "tank-flamethrower" => "vehicle flamethrower", "spidertron-rocket-launcher" => "rocket launcher", _ => "vehicle machine gun" } }
