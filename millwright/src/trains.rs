//! Trains: rolling stock, how it moves, burns, is loaded, coupled, driven by hand, and what happens to whatever is in its way.
//! Where trains go by themselves is in `dispatch`.
use crate::alerts::Alarm;
use crate::artillery::Barrel;
use crate::combat::{Harm, Show};
use crate::creatures::{Mode, Target};
use crate::dispatch::{Doing, Order, Plan};
use crate::proto::*;
use crate::rails::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Tiles from the middle of one car to the next, and from its middle to its ends and to the middles of its bogies.
pub const SPACING: i64 = 7;
pub const HALF: i64 = 3;
const BOGIE: i64 = 2;
/// Joules a locomotive burns in a tick at full power: 600 kW.
const HUNGER: i64 = 10_000;
/// The top speed on coal or wood: 1.2 tiles a tick, 259.2 km/h.
pub const TOP: i64 = FX * 12 / 10;
/// Slots of shells in an artillery wagon, all in one stack.
pub const SHELLS: u32 = 100;
pub const PAINT: [u8; 3] = [234, 60, 12];
/// The colors a train or a stop can be painted.
pub const PAINTS: [[u8; 3]; 12] = [PAINT, [240, 150, 30], [242, 212, 48], [120, 190, 60], [40, 150, 90], [50, 180, 180], [60, 130, 220], [70, 80, 190], [150, 90, 200], [222, 110, 170], [225, 225, 222], [70, 74, 80]];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CarKind { Loco, Cargo, Fluid, Gun }
pub fn car_kind(p: &Protos, item: Id) -> Option<CarKind> {
    Some(match p.items.get(item as usize)?.vehicle.as_ref()?.kind.as_str() { "locomotive" => CarKind::Loco, "cargo" => CarKind::Cargo, "fluid" => CarKind::Fluid, "artillery" => CarKind::Gun, _ => return None })
}
/// Air resistance in ten-thousandths, and braking force.
fn drag(k: CarKind) -> (i64, i64) { match k { CarKind::Loco => (75, 10), CarKind::Gun => (150, 3), _ => (100, 3) } }
/// How much faster a fuel speeds a train up, and how much higher the top speed is on it, in percent.
pub fn fuel_bonus(p: &Protos, i: Id) -> (i64, i64) { match p.items.get(i as usize).map_or("", |i| i.id.as_str()) { "solid-fuel" => (120, 105), "rocket-fuel" => (180, 115), "nuclear-fuel" => (250, 115), _ => (100, 100) } }

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct Car {
    pub id: u32, pub item: Id,
    /// It faces the rear of the train.
    #[serde(default, skip_serializing_if = "no")] pub back: bool,
    /// Health lost, in thousandths.
    #[serde(default)] pub hurt: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub fuel: Vec<Stack>,
    /// Joules left of the fuel that is burning, how many it had, and what it is.
    #[serde(default)] pub energy: i64, #[serde(default)] pub energy_max: i64, #[serde(default)] pub burning: Id,
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub slots: Vec<Stack>,
    /// What each slot of a cargo wagon is kept for, and how many slots machines may fill.
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub sieve: Vec<Option<Id>>, #[serde(default)] pub limit: Option<u16>,
    /// The fluid it holds, in thousandths.
    #[serde(default)] pub fl: (Id, i64),
    #[serde(default)] pub color: Option<[u8; 3]>,
    #[serde(default)] pub barrel: Barrel, /** An artillery wagon that only fires when told to. */ #[serde(default, skip_serializing_if = "no")] pub held: bool,
    /// It was painted by hand, and does not take the color of the stop it goes to.
    #[serde(default, skip_serializing_if = "no")] pub painted: bool,
    /// The planned train it was built for, until that is complete, and the fuel it is to be given.
    #[serde(default)] pub crew: u32, #[serde(default, skip_serializing_if = "Vec::is_empty")] pub want: Vec<(Id, u32)>,
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct Train {
    pub id: u32,
    /// From the front to the rear.
    pub cars: Vec<Car>,
    /// The track under it from the rear to the front, and how far along the first piece its rear end is.
    pub way: Vec<Run>, pub tail: i64,
    /// Tiles a tick forwards, times `FX`. A train that is to go backwards is turned round in here first.
    pub speed: i64,
    pub auto: bool, pub plan: Plan, pub group: Option<String>,
    /// The order it is carrying out, orders to be carried out before that one, and whether these came from an interrupt.
    pub at: usize, pub extra: Vec<Order>, pub cut_in: bool,
    pub doing: Doing,
    /// The track ahead up to where it is going, how much of that is reserved for it, and the stop there.
    pub route: Vec<Run>, pub held: usize, pub stop: Option<u32>,
    /// Since when it has been doing this, and when something was last loaded or unloaded.
    pub since: u64, pub moved: u64,
    /// The signal it last looked for another way at.
    pub tried: Option<Run>,
    /// It is about to go, so its guns are turned back and fire no more.
    #[serde(skip)] pub leaves: bool,
}

/// All the trains.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Trains {
    pub list: Vec<Train>, pub last_id: u32,
    /// Interrupts by name; trains only name them.
    pub interrupts: BTreeMap<String, crate::dispatch::Interrupt>,
    /// The car the player sits in.
    pub rider: Option<u32>,
    /// What was copied from a car, to be given to others.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub copied: Option<crate::train_plans::CarSet>,
    /// Cars that are planned, and those that are to be taken away.
    pub plans: BTreeMap<u32, crate::train_plans::CoachPlan>, pub marked: BTreeSet<u32>,
    /// The car driven from afar.
    #[serde(default)] pub pilot: Option<u32>,
}

/// Where a car is: its middle and its two ends, in 1/256 tiles, and which way it points in 1/65536 of a tile.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spot { pub id: u32, pub x: i32, pub y: i32, pub a: (i32, i32), pub b: (i32, i32), pub dir: (i64, i64) }

/// What is worked out each tick from where the trains are. Not saved.
#[derive(Default)]
pub struct Yard {
    pub version: Option<u64>,
    /// Trains in each block, and the train each block is reserved for.
    pub here: Vec<Vec<u32>>, pub kept: Vec<u32>, touched: Vec<usize>,
    /// Cars by train.
    pub spots: BTreeMap<u32, Vec<Spot>>,
    /// Tiles beside or under which a car can be loaded: the train, and which of its cars.
    pub docks: HashMap<(i32, i32), (u32, usize)>, pub stale: bool,
    /// Pumps at each third of a fluid wagon.
    pub hoses: BTreeMap<(u32, u8), u32>,
    /// Gates to open for trains.
    pub gates: BTreeSet<u32>,
    /// Tiles filled by trains that stand, each with its car, and which those are for each train: enemies look for a way around.
    pub bulk: HashMap<(i32, i32), u32>, lying: BTreeMap<u32, Vec<(i32, i32)>>,
}

/// What moves a train and what holds it back, per tick.
pub struct Drive { pub weight: i64, pub friction: i64, pub brake: i64, pub air: i64, pub force: i64, pub top: i64 }

/// The square of the distance from a point to a line between two others.
fn off_line(p: (i32, i32), a: (i32, i32), b: (i32, i32)) -> i64 {
    let (vx, vy, wx, wy) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64, (p.0 - a.0) as i64, (p.1 - a.1) as i64);
    let l = (vx * vx + vy * vy).max(1);
    let t = ((wx * vx + wy * vy) * 1024 / l).clamp(0, 1024);
    let (dx, dy) = (wx - vx * t / 1024, wy - vy * t / 1024);
    dx * dx + dy * dy
}

impl Train {
    pub fn long(&self) -> i64 { (SPACING * self.cars.len() as i64 - 1) * FX }
    pub fn front(&self) -> i64 { self.tail + self.long() }
    /// Standing where inserters and pumps can reach it: anywhere when driven by hand, only at its station when it runs by itself.
    pub fn docked(&self) -> bool { self.speed == 0 && !self.cars.is_empty() && (!self.auto || self.doing == Doing::Stop || self.at_stop()) }
    /// At a station by its schedule. It stays there while there is no way on or no room where it is to go next.
    pub fn at_stop(&self) -> bool { self.auto && self.speed == 0 && (self.doing == Doing::Stop || self.stop.is_some() && matches!(self.doing, Doing::Full | Doing::NoPath)) }
}

impl Net {
    pub fn total(&self, way: &[Run]) -> i64 { way.iter().map(|r| self.len(r.0)).sum() }
    /// The point `d` along a string of runs, in 1/65536 of a tile.
    pub fn on_way(&self, way: &[Run], mut d: i64) -> (i64, i64) {
        for (i, r) in way.iter().enumerate() { let l = self.len(r.0); if d <= l || i + 1 == way.len() { return self.point(*r, d.max(0)); } d -= l; }
        (0, 0)
    }
    /// How far a run turns left (below 0) or right.
    pub fn bear(&self, r: Run) -> i32 { (self.exit(r).2 as i32 - self.entry(r).2 as i32 + 24) % 16 - 8 }
    /// Where a driver who holds left (-1), right (1) or neither goes on.
    pub fn steer(&self, from: Run, way: i32) -> Option<Run> {
        let v = self.next(from);
        match way { -1 => v.first().copied(), 1 => v.last().copied(), _ => v.into_iter().min_by_key(|r| (self.bear(*r).abs(), *r)) }
    }
}

impl Game {
    pub fn train(&self, id: u32) -> Option<&Train> { self.s.trains.list.iter().find(|t| t.id == id) }
    pub fn train_mut(&mut self, id: u32) -> Option<&mut Train> { self.s.trains.list.iter_mut().find(|t| t.id == id) }
    /// The train a car is in, and its place there.
    pub fn car_at(&self, id: u32) -> Option<(&Train, usize)> { self.s.trains.list.iter().find_map(|t| t.cars.iter().position(|c| c.id == id).map(|k| (t, k))) }
    pub fn coach(&self, id: u32) -> Option<&Car> { self.car_at(id).map(|(t, k)| &t.cars[k]) }
    pub fn coach_mut(&mut self, id: u32) -> Option<&mut Car> { self.s.trains.list.iter_mut().find_map(|t| t.cars.iter_mut().find(|c| c.id == id)) }
    pub fn riding(&self) -> bool { self.s.trains.rider.is_some() }
    /// The car whose train obeys the keys: the one driven from afar, else the one ridden.
    pub fn helm(&self) -> Option<u32> { self.s.trains.pilot.or(self.s.trains.rider) }
    pub fn spot_of(&self, car: u32) -> Option<&Spot> { self.yard.spots.values().flatten().find(|s| s.id == car) }

    pub fn new_car(&mut self, item: Id) -> Car {
        let p = self.p.clone();
        let v = p.items[item as usize].vehicle.as_ref().unwrap();
        let k = car_kind(&p, item).unwrap();
        self.s.trains.last_id += 1;
        let n = if k == CarKind::Cargo { v.slots } else if k == CarKind::Gun { 1 } else { 0 };
        Car { id: self.s.trains.last_id, item, fuel: vec![Stack::default(); v.fuel_slots], slots: vec![Stack::default(); n], sieve: if k == CarKind::Cargo { vec![None; n] } else { vec![] }, ..Car::default() }
    }
    pub fn new_train(&mut self, cars: Vec<Car>, way: Vec<Run>, tail: i64) -> u32 {
        self.s.trains.last_id += 1;
        let id = self.s.trains.last_id;
        self.s.trains.list.push(Train { id, cars, way, tail, since: self.s.world.tick, ..Train::default() });
        self.yard.stale = true;
        self.settle_train(id);
        id
    }
    /// Work out where a train's cars are after it was changed by hand.
    pub fn settle_train(&mut self, id: u32) { self.clear_way(id); let v = self.train(id).map(|t| self.spots_of(t)); match v { Some(v) if !v.is_empty() => { self.yard.spots.insert(id, v); } _ => { self.yard.spots.remove(&id); } } self.yard.stale = true; }

    fn clear_way(&mut self, id: u32) { for q in self.yard.lying.remove(&id).into_iter().flatten() { self.yard.bulk.remove(&q); } }
    fn lie_down(&mut self, id: u32) {
        if self.yard.lying.contains_key(&id) { return; }
        let mut v = vec![];
        for s in self.yard.spots.get(&id).into_iter().flatten() {
            let (tx, ty) = (s.x.div_euclid(T), s.y.div_euclid(T));
            for y in ty - 4..=ty + 4 { for x in tx - 4..=tx + 4 { let (f, side) = along_across(s, x * T + T / 2, y * T + T / 2); if f.abs() < HALF * T as i64 && side.abs() < T as i64 * 5 / 4 { v.push(((x, y), s.id)); } } }
        }
        self.yard.bulk.extend(v.iter().copied());
        self.yard.lying.insert(id, v.into_iter().map(|q| q.0).collect());
    }

    pub fn spots_of(&self, t: &Train) -> Vec<Spot> { let f = t.front(); (0..t.cars.len()).map(|k| self.spot_at(&t.way, f - (HALF + SPACING * k as i64) * FX, t.cars[k].id)).collect() }
    /// A car whose middle is `d` along a way.
    pub fn spot_at(&self, way: &[Run], d: i64, id: u32) -> Spot {
        let (a, b) = (self.net.on_way(way, d + BOGIE * FX), self.net.on_way(way, d - BOGIE * FX));
        let (vx, vy) = (a.0 - b.0, a.1 - b.1);
        let l = isqrt(vx * vx + vy * vy).max(1);
        let dir = (vx * 65536 / l, vy * 65536 / l);
        let (mx, my) = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
        let e = |s: i64| (((mx + dir.0 * HALF * s) >> 8) as i32, ((my + dir.1 * HALF * s) >> 8) as i32);
        Spot { id, x: (mx >> 8) as i32, y: (my >> 8) as i32, a: e(1), b: e(-1), dir }
    }

    // ---- power ----

    /// Light the next piece of fuel if there is not enough left for a tick. False if there is none.
    fn stoke(p: &Protos, c: &mut Car) -> bool {
        if c.energy < HUNGER { if let Some(s) = c.fuel.iter_mut().find(|s| s.n > 0) { let f = p.items[s.item as usize].fuel_j; c.energy += f; c.energy_max = f; c.burning = s.item; s.n -= 1; } }
        c.energy >= HUNGER
    }
    /// The forces on a train, once the locomotives that are to pull it have fuel burning. By hand, those that face the other way push as well if no other does.
    pub fn drive(&self, t: &mut Train, pulling: bool) -> (Drive, Vec<usize>) {
        let p = &self.p;
        let (mut weight, mut brake) = (0, 0);
        for c in &t.cars { let k = car_kind(p, c.item).unwrap(); weight += p.items[c.item as usize].vehicle.as_ref().unwrap().weight; brake += drag(k).1; }
        let air = t.cars.first().map_or(100, |c| drag(car_kind(p, c.item).unwrap()).0);
        let (mut force, mut tops, mut who) = (0, vec![], vec![]);
        if pulling { for (back, pct) in [(false, 100), (true, 60)] {
            for (i, c) in t.cars.iter_mut().enumerate() { if car_kind(p, c.item) == Some(CarKind::Loco) && c.back == back && Game::stoke(p, c) { let b = fuel_bonus(p, c.burning); force += 10 * b.0 * pct / 100; tops.push(b.1); who.push(i); } }
            if t.auto || !who.is_empty() { break; }
        } }
        let mut top = if tops.is_empty() { TOP } else { TOP * tops.iter().sum::<i64>() / tops.len() as i64 / 100 };
        // Without fuel a driver can still make it crawl.
        if who.is_empty() && pulling && !t.auto && t.cars.iter().any(|c| car_kind(p, c.item) == Some(CarKind::Loco)) { force = 200; top = FX / 20; }
        let brake = FX * brake * (100 + self.bonus_of("braking_pct")) / 100 / weight.max(1);
        (Drive { weight, friction: FX * t.cars.len() as i64 / 2 / weight.max(1), brake, air, force, top }, who)
    }
    /// The speed after one tick with the power on, never above `most` unless the brakes cannot hold it to that.
    pub fn sped(p: &Protos, t: &mut Train, d: &Drive, who: &[usize], most: i64) -> i64 {
        let rolling = (t.speed - d.friction).max(0);
        let full = FX * d.force / 100 / d.weight.max(1);
        let less = |v: i64| v - v * d.air / (d.weight * 10).max(1);
        let v = less(rolling + full).min(d.top.max(less(rolling))).min(most);
        if v < less(rolling) { return v.max(t.speed - d.brake).max(0); }
        // Only as much is burnt as this speed takes.
        let need = v + v * d.air / (d.weight * 10).max(1) - rolling;
        if full > 0 { for i in who { t.cars[*i].energy -= (HUNGER * need / full).clamp(0, HUNGER); } let _ = p; }
        v
    }

    // ---- moving ----

    pub fn trains_tick(&mut self) {
        if self.s.trains.list.is_empty() { if !self.yard.spots.is_empty() { self.yard = Yard::default(); } return; }
        self.refresh();
        if self.yard.version != self.net.version { self.check_ways(); self.yard.version = self.net.version; for i in 0..self.s.trains.list.len() { let id = self.s.trains.list[i].id; self.settle_train(id); } }
        self.traffic();
        if self.s.world.tick % 30 == 0 { self.dispatch_waiting(); self.crews_tick(); }
        let ids: Vec<u32> = self.s.trains.list.iter().map(|t| t.id).collect();
        for id in ids {
            let Some(mut t) = self.lift(id) else { continue };
            let (was, at) = (t.docked(), (t.tail, t.way.first().copied()));
            t.leaves = false;
            if t.auto { self.run_train(&mut t); } else { self.drive_train(&mut t); }
            if t.docked() && !t.leaves { self.guns_of(&mut t); }
            if let Some(color) = t.stop.filter(|_| t.auto && t.cars.iter().any(|c| !c.painted)).and_then(|s| self.halt(s)).map(|h| h.color) { for c in t.cars.iter_mut().filter(|c| !c.painted && car_kind(&self.p, c.item) == Some(CarKind::Loco)) { c.color = color; } }
            if t.docked() != was { self.yard.stale = true; }
            let still = at == (t.tail, t.way.first().copied());
            let moved = !still || !self.yard.spots.contains_key(&id);
            self.put(t);
            if moved { let stale = self.yard.stale; self.settle_train(id); self.yard.stale = stale; self.rest_guns(id); }
            if still { self.lie_down(id); }
        }
        self.s.trains.list.retain(|t| !t.cars.is_empty());
        let gone: Vec<u32> = self.yard.lying.keys().filter(|i| !self.yard.spots.contains_key(i)).copied().collect();
        for id in gone { self.clear_way(id); }
        if self.yard.stale { self.list_docks(); }
        if self.s.world.tick % 60 == 0 { self.train_alarms(); }
        self.gates_for_trains();
        self.run_over();
        self.carry_rider();
        // Whoever drives from afar sees where the train goes.
        if let Some(id) = self.s.trains.pilot { match self.spot_of(id).map(|s| (s.x.div_euclid(T), s.y.div_euclid(T))) { Some((x, y)) => if self.s.world.tick % 15 == 0 { for a in -1..=1 { for b in -1..=1 { self.s.world.chart_one(x / 32 + a, y / 32 + b); } } }, None => self.s.trains.pilot = None } }
    }
    /// Signs for trains that cannot go on.
    fn train_alarms(&mut self) {
        let bad: Vec<(u32, Alarm)> = self.s.trains.list.iter().filter(|t| t.auto).filter_map(|t| match t.doing { Doing::NoFuel => Some((t.id, Alarm::NoFuel)), Doing::NoPath => Some((t.id, Alarm::NoPath)), _ => None }).collect();
        for (id, a) in bad { if let Some(s) = self.yard.spots.get(&id).and_then(|v| v.first()).copied() { self.alarm(s.x, s.y, a); } }
    }
    /// Take a train out of the list to work on it, leaving an empty place, and put it back. It may have been wrecked in between.
    fn lift(&mut self, id: u32) -> Option<Train> { self.train_mut(id).map(std::mem::take) }
    fn put(&mut self, t: Train) { let l = &mut self.s.trains.list; match l.iter().position(|x| x.cars.is_empty()) { Some(i) if t.cars.is_empty() => { l.remove(i); } Some(i) => l[i] = t, None => if !t.cars.is_empty() { l.push(t); } } }
    /// Note which blocks are occupied and reserved.
    fn traffic(&mut self) {
        let y = &mut self.yard;
        let n = self.net.blocks.len();
        if y.here.len() != n { y.here = vec![vec![]; n]; y.kept = vec![0; n]; y.touched.clear(); }
        for b in y.touched.drain(..) { y.here[b].clear(); y.kept[b] = 0; }
        for t in &self.s.trains.list {
            for r in &t.way { if let Some(b) = self.net.block.get(&r.0) { if y.here[*b].last() != Some(&t.id) { y.here[*b].push(t.id); y.touched.push(*b); } } }
            for r in &t.route[..t.held.min(t.route.len())] { if let Some(b) = self.net.block.get(&r.0) { if y.kept[*b] == 0 { y.kept[*b] = t.id; y.touched.push(*b); } } }
        }
    }
    pub fn keep_block(&mut self, b: usize, id: u32) { self.yard.kept[b] = id; self.yard.touched.push(b); }

    /// By hand: the keys count for the train the player sits in.
    fn drive_train(&mut self, t: &mut Train) {
        let rider = self.helm().and_then(|r| t.cars.iter().position(|c| c.id == r));
        let k = if self.s.garage.pilot.is_some() { [false; 4] } else { self.s.player.keys };
        let mut push = if rider.is_some() { k[0] as i32 - k[2] as i32 } else { 0 };
        if rider.map_or(false, |r| t.cars[r].back) { push = -push; }
        if push < 0 && t.speed == 0 { self.flip_train(t); push = 1; }
        if t.speed == 0 && (push == 0 || !self.park_guns(t)) { return; }
        let (d, who) = self.drive(t, push > 0);
        let v = if push > 0 { Game::sped(&self.p, t, &d, &who, i64::MAX) } else { let v = (t.speed - d.friction).max(0); let v = v - v * d.air / (d.weight * 10).max(1); if push < 0 { (v - d.brake).max(0) } else { v } };
        self.advance(t, v, if rider.is_some() { k[1] as i32 - k[3] as i32 } else { 0 });
    }
    /// Turn round which end of a standing train counts as its front. Nothing moves.
    pub fn flip_train(&self, t: &mut Train) {
        t.tail = self.net.total(&t.way) - t.front();
        t.way.reverse(); for r in &mut t.way { r.1 = !r.1; }
        t.cars.reverse(); for c in &mut t.cars { c.back = !c.back; }
        t.route.clear(); t.held = 0;
    }
    /// Move a train forward, as far as there is track and nothing too heavy in the way.
    pub fn advance(&mut self, t: &mut Train, v: i64, steer: i32) {
        t.speed = v;
        if v == 0 { return; }
        let nose = self.net.on_way(&t.way, t.front());
        let mut total = self.net.total(&t.way);
        let (tail, long) = (t.tail, t.long());
        t.tail += v;
        let mut added = 0;
        while total < t.tail + long {
            let next = if t.auto { if t.route.is_empty() { None } else { t.held = t.held.saturating_sub(1); Some(t.route.remove(0)) } } else { self.net.steer(*t.way.last().unwrap(), steer) };
            match next { Some(r) if self.net.at.contains_key(&r.0) => { total += self.net.len(r.0); t.way.push(r); added += 1; } _ => { t.tail = total - long; t.speed = 0; } }
        }
        let to = self.net.on_way(&t.way, t.front());
        if self.hits_train(t, nose, to) { t.tail = tail; if t.auto { for _ in 0..added { let r = t.way.pop().unwrap(); t.route.insert(0, r); t.held += 1; } } return; }
        while t.way.len() > 1 { let l = self.net.len(t.way[0].0); if t.tail < l { break; } t.tail -= l; t.way.remove(0); }
    }
    /// Has the nose of a train just run into another train? Both are damaged, and it stops.
    fn hits_train(&mut self, t: &mut Train, from: (i64, i64), to: (i64, i64)) -> bool {
        let q = |p: (i64, i64)| ((p.0 >> 8) as i32, (p.1 >> 8) as i32);
        let (a, b) = (q(from), q(to));
        const NEAR: i64 = (T as i64 * 9 / 10) * (T as i64 * 9 / 10);
        let mut hit = None;
        if let Some(k) = self.net.block.get(&t.way.last().unwrap().0) { for o in &self.yard.here[*k] { if *o != t.id { if let Some(v) = self.yard.spots.get(o) { for s in v { let d = off_line(b, s.a, s.b); if d < NEAR && d < off_line(a, s.a, s.b) { hit = Some(s.id); } } } } } }
        // Its own rear, on a loop shorter than itself.
        if hit.is_none() && t.cars.len() > 2 { if let Some(v) = self.yard.spots.get(&t.id) { for s in v.iter().skip(2) { let d = off_line(b, s.a, s.b); if d < NEAR && d < off_line(a, s.a, s.b) { hit = Some(s.id); } } } }
        let Some(other) = hit else { return false };
        let weight: i64 = t.cars.iter().map(|c| self.p.items[c.item as usize].vehicle.as_ref().unwrap().weight).sum();
        let blow = blow(weight, t.speed);
        t.speed = 0;
        if blow > 1000 {
            let own = t.cars[0].id;
            // The train that struck is out of the list just now.
            let id = t.id;
            self.put(std::mem::take(t));
            self.hurt_coach(other, Harm::Impact, blow);
            self.hurt_coach(own, Harm::Impact, blow);
            if let Some(x) = self.lift(id) { *t = x; }
            self.tell("Two trains have crashed");
            let at = q(to); let now = self.s.world.tick;
            self.s.combat.show(at.0, at.1, now, Show::Burst { r: T * 2 });
        }
        true
    }
    /// Harm to a car, in thousandths. A car that is wrecked leaves its train in two.
    pub fn hurt_coach(&mut self, id: u32, harm: Harm, d: i64) {
        let p = self.p.clone();
        let Some(c) = self.coach_mut(id) else { return };
        c.hurt += p.items[c.item as usize].vehicle.as_ref().unwrap().resist.apply(harm, d);
        let dead = c.hurt >= p.items[c.item as usize].vehicle.as_ref().unwrap().health * 1000;
        if let Some((x, y)) = self.spot_of(id).map(|s| (s.x, s.y)) { self.alarm(x, y, if dead { Alarm::Destroyed } else { Alarm::Attacked }); }
        if !dead { return; }
        let Some(c) = self.coach(id) else { return };
        let (name, key) = (p.items[c.item as usize].name.to_lowercase(), p.items[c.item as usize].id.clone());
        *self.s.combat.lost.entry(key).or_insert(0) += 1;
        let at = self.yard.spots.values().flatten().find(|s| s.id == id).copied();
        self.take_car(id);
        if let Some(s) = at { let t = self.s.world.tick; self.s.combat.show(s.x, s.y, t, Show::Burst { r: T * 3 }); self.s.combat.ruin(s.x, s.y, 3); }
        self.tell(format!("Destroyed: {name}"));
    }

    /// Whoever stands in the way of a moving train, or is touched by its side.
    fn run_over(&mut self) {
        let fast: Vec<(u32, i64, i64)> = self.s.trains.list.iter().filter(|t| t.speed > 0).map(|t| (t.id, t.speed, t.cars.iter().map(|c| self.p.items[c.item as usize].vehicle.as_ref().unwrap().weight).sum())).collect();
        for (id, v, w) in fast {
            let Some(spots) = self.yard.spots.get(&id).cloned() else { continue };
            let mut left = blow(w, v);
            let whole = left;
            let head = spots[0];
            let reach = spots.len() as i32 * 7 * T + 2 * T;
            // The nose reaches from side to side and as far back as it moved.
            let step = (v >> 16) as i32 + T / 2;
            let inside = |s: &Spot, x: i32, y: i32, more: i32| { let (fx, fy) = along_across(s, x, y); (fx, fy.abs() < T as i64 + more as i64) };
            if !self.riding() && self.s.player.down.is_none() {
                let (x, y) = (self.s.player.x, self.s.player.y);
                let (f, side) = inside(&head, x, y, 40);
                let e = HALF * T as i64;
                if side && f > e - step as i64 && f < e + 64 {
                    let had = self.player_health().0;
                    let d = left.min(had * 4);
                    if d > 0 { self.hurt_player(Harm::Impact, d); left -= had.min(left); }
                }
                if self.s.player.down.is_none() { for s in &spots { self.push_aside(s); } }
            }
            // Cars and tanks on the track. Spidertrons stand above it.
            let on: Vec<u32> = self.s.garage.cars.iter().filter(|c| (c.x - head.x).abs() < 6 * T && (c.y - head.y).abs() < 6 * T && self.make(c.item) != Some(crate::vehicles::Make::Spider)).filter(|c| { let (f, side) = inside(&head, c.x, c.y, 160); side && f > HALF * T as i64 - step as i64 - 320 && f < HALF * T as i64 + 320 }).map(|c| c.id).collect();
            for id in on { if left <= 0 { break; } let Some(had) = self.car(id).map(|c| self.car_health(c).0) else { continue }; let d = left; self.hurt_car(id, Harm::Impact, d); left -= if self.car(id).is_none() { had.min(d) } else { d };
                // What holds is pushed along in front.
                if let Some(c) = self.car_mut(id) { let (f, _) = along_across(&head, c.x, c.y); let by = HALF as i64 * T as i64 + 330 - f; if by > 0 { c.x += (head.dir.0 as i64 * by / 65536) as i32; c.y += (head.dir.1 as i64 * by / 65536) as i32; c.speed = 0; } } }
            let mut dead = vec![];
            for (i, u) in self.s.combat.units.iter().enumerate() {
                if (u.x - head.x).abs() > 6 * T || (u.y - head.y).abs() > 6 * T || u.health <= 0 { continue; }
                let (f, side) = inside(&head, u.x, u.y, 60);
                if side && f > HALF * T as i64 - step as i64 - 64 && f < HALF * T as i64 + 96 { dead.push(i); }
            }
            for i in dead {
                if left > 0 { let h = self.s.combat.units[i].health; let d = h.min(left); left -= d; self.strike_unit(i, Harm::Impact, d); }
                // What is too tough stays in front of the nose, and is hit again as long as the train pushes on.
                if self.s.combat.units[i].health > 0 { self.push_on(i, &head); }
            }
            // Whatever got between or under the cars is pushed out at the side.
            for i in 0..self.s.combat.units.len() {
                let u = &self.s.combat.units[i];
                if u.health <= 0 || (u.x - head.x).abs() > reach || (u.y - head.y).abs() > reach { continue; }
                if let Some(s) = spots.iter().find(|s| { let (f, side) = along_across(s, u.x, u.y); f.abs() < HALF * T as i64 && side.abs() < T as i64 }) { self.push_off(i, s); }
            }
            if left < whole && !self.s.combat.units.is_empty() { self.anger(id, &head); }
            if left < whole { if let Some(t) = self.train_mut(id) { t.speed = isqrt(((t.speed as i128 * t.speed as i128) * left.max(0) as i128 / whole.max(1) as i128) as i64); } }
        }
        // A standing train is a wall; nobody is left inside one.
        if !self.riding() { let all: Vec<Spot> = self.yard.spots.values().flatten().copied().collect(); for s in all { self.push_aside(&s); } }
    }
    fn push_on(&mut self, i: usize, head: &Spot) {
        let u = &self.s.combat.units[i];
        let by = HALF * T as i64 + 24 - along_across(head, u.x, u.y).0;
        if by <= 0 { return; }
        let to = (u.x + (head.dir.0 as i64 * by / 65536) as i32, u.y + (head.dir.1 as i64 * by / 65536) as i32);
        if !self.solid_ground(to.0, to.1) { let u = &mut self.s.combat.units[i]; (u.x, u.y) = to; }
    }
    fn push_off(&mut self, i: usize, s: &Spot) {
        let u = &self.s.combat.units[i];
        let side = along_across(s, u.x, u.y).1;
        for k in if side >= 0 { [1, -1] } else { [-1, 1] } {
            let by = k * (T as i64 + 24) - side;
            // Across is to the right of along.
            let to = (u.x - (s.dir.1 as i64 * by / 65536) as i32, u.y + (s.dir.0 as i64 * by / 65536) as i32);
            if !self.solid_ground(to.0, to.1) { let u = &mut self.s.combat.units[i]; (u.x, u.y) = to; return; }
        }
    }
    /// Whoever was hit by a train and lives turns on it, and so do the others around.
    fn anger(&mut self, id: u32, head: &Spot) {
        let Some(car) = self.train(id).and_then(|t| t.cars.first()).map(|c| c.id) else { return };
        for u in &mut self.s.combat.units { if u.health > 0 && (u.x - head.x).abs() < 12 * T && (u.y - head.y).abs() < 12 * T && !(u.mode == Mode::Hunt && u.target != Target::None) { u.target = Target::Coach(car); u.mode = Mode::Hunt; u.path.clear(); u.step = 0; } }
    }
    /// How far a place is from the side of a car.
    pub fn coach_dist(&self, s: &Spot, x: i32, y: i32) -> i32 { (isqrt(off_line((x, y), s.a, s.b)) as i32 - T).max(0) }
    pub fn mend_coach(&mut self, id: u32, by: i64) -> i64 { let Some(c) = self.coach_mut(id) else { return 0 }; let k = by.min(c.hurt); c.hurt -= k; k }
    fn strike_unit(&mut self, i: usize, harm: Harm, d: i64) { let t = self.s.world.tick; let _ = harm; let u = &mut self.s.combat.units[i]; u.health -= d; let (x, y) = (u.x, u.y); self.s.combat.show(x, y, t, Show::Bite); }
    /// Move the player out of a car they stand in, to the nearer side.
    fn push_aside(&mut self, s: &Spot) {
        if self.s.player.down.is_some() { return; }
        let (x, y) = (self.s.player.x, self.s.player.y);
        if (x - s.x).abs() > 5 * T || (y - s.y).abs() > 5 * T { return; }
        let (f, side) = along_across(s, x, y);
        let (e, w) = (HALF * T as i64 + 30, T as i64 + 30);
        if f.abs() >= e || side.abs() >= w { return; }
        for k in [1, -1] {
            let go = if (side >= 0) == (k == 1) { w - side } else { -w - side };
            let (nx, ny) = (x - (s.dir.1 * go / 65536) as i32, y + (s.dir.0 * go / 65536) as i32);
            if !self.solid_ground(nx, ny) { self.s.player.x = nx; self.s.player.y = ny; return; }
        }
    }
    /// How far the nearest car is from a place, beyond half its width.
    pub fn coach_gap(&self, x: i32, y: i32) -> Option<i32> { self.yard.spots.values().flatten().map(|s| off_line((x, y), s.a, s.b)).min().map(|d| (isqrt(d) as i32 - T).max(0)) }
    /// Does a car fill this place, for someone on foot?
    pub fn coach_blocks(&self, x: i32, y: i32) -> bool { self.yard.spots.values().flatten().any(|s| (x - s.x).abs() < 5 * T && (y - s.y).abs() < 5 * T && { let (f, side) = along_across(s, x, y); f.abs() < HALF * T as i64 + 20 && side.abs() < T as i64 + 20 }) }

    /// Rails that went while a train stood on them: whatever stood there is lost, and the rest falls into pieces.
    fn check_ways(&mut self) {
        let ids: Vec<u32> = self.s.trains.list.iter().map(|t| t.id).collect();
        for id in ids {
            let Some(t) = self.train(id) else { continue };
            if t.way.iter().all(|r| self.net.at.contains_key(&r.0)) { continue; }
            let nose = self.yard.spots.get(&id).and_then(|v| v.first()).map(|s| s.a);
            let i = self.s.trains.list.iter().position(|t| t.id == id).unwrap();
            let t = self.s.trains.list.remove(i);
            self.yard.spots.remove(&id);
            let ok = |r: &Run| self.net.at.contains_key(&r.0);
            let (first, last) = (t.way.iter().position(|r| !ok(r)).unwrap(), t.way.iter().rposition(|r| !ok(r)).unwrap());
            let n = t.cars.len();
            // The rear is measured from its end of the track, the front from where its nose was.
            let (rear, fore) = (t.way[..first].to_vec(), t.way[last + 1..].to_vec());
            let whole = self.net.total(&rear);
            let r = (0..n).take_while(|k| !rear.is_empty() && t.tail + (SPACING * *k as i64 + 2 * HALF) * FX <= whole).count();
            let (whole, e) = match (fore.last(), nose) { (Some(l), Some(p)) => { let a = self.net.at[&l.0]; let d = near(a.0, a.1, a.2, ((p.0 as i64) << 8, (p.1 as i64) << 8)).1; (self.net.total(&fore), if l.1 { d } else { self.net.len(l.0) - d }) } _ => (0, 0) };
            let f = (0..n - r).take_while(|k| e + (SPACING * *k as i64 + 2 * HALF) * FX <= whole).count();
            let lost = n - r - f;
            let mut cars = t.cars;
            let back = cars.split_off(n - r);
            let gone = cars.split_off(f);
            if self.s.trains.rider.map_or(false, |r| gone.iter().any(|c| c.id == r)) { self.s.trains.rider = None; }
            for (cars, way, tail) in [(back, rear, t.tail), (cars, fore, whole - e - (SPACING * f as i64 - 1) * FX)] {
                if cars.is_empty() { continue; }
                let mut b = Train { cars, way, tail, plan: t.plan.clone(), group: t.group.clone(), ..Train::default() };
                self.trim(&mut b);
                let k = self.new_train(b.cars, b.way, b.tail);
                let g = self.train_mut(k).unwrap(); g.plan = b.plan; g.group = b.group;
            }
            if lost > 0 { if let Some(q) = nose { self.alarm(q.0, q.1, Alarm::Destroyed); } self.tell(format!("The track under a train was destroyed: {lost} of its cars are lost")); }
        }
    }

    // ---- loading ----

    fn list_docks(&mut self) {
        self.yard.stale = false;
        let mut m = HashMap::new();
        for t in self.s.trains.list.iter().filter(|t| t.docked()) { if let Some(v) = self.yard.spots.get(&t.id) { for (k, s) in v.iter().enumerate() {
            for y in s.y / T - 4..=s.y / T + 4 { for x in s.x / T - 4..=s.x / T + 4 { let (f, side) = along_across(s, x * T + T / 2, y * T + T / 2); if f.abs() < HALF * T as i64 && side.abs() < T as i64 { m.insert((x, y), (t.id, k)); } } }
        } } }
        self.yard.hoses.retain(|_, _| false);
        self.yard.docks = m;
    }
    /// The car standing on a tile, if it can be loaded now.
    pub fn docked(&self, x: i32, y: i32) -> Option<u32> { let (t, k) = self.yard.docks.get(&(x, y))?; self.train(*t).filter(|t| t.docked()).and_then(|t| t.cars.get(*k)).map(|c| c.id) }
    /// How many of an item a car would take: by hand, or from a machine, which keeps to the slots it is allowed.
    pub fn car_room(&self, c: &Car, item: Id, by_hand: bool) -> u32 {
        let p = &self.p;
        let room = |s: &Stack, cap: u32| if s.n == 0 { cap } else if s.item == item { cap.saturating_sub(s.n) } else { 0 };
        let it = &p.items[item as usize];
        match car_kind(p, c.item) {
            Some(CarKind::Loco) => if it.fuel_j > 0 && it.fuel_kind != "nuclear" { c.fuel.iter().map(|s| room(s, it.stack)).sum() } else { 0 },
            Some(CarKind::Cargo) if !it.fluid => { let open = if by_hand { c.slots.len() } else { c.limit.map_or(c.slots.len(), |k| k as usize) }; c.slots.iter().zip(&c.sieve).take(open).filter(|(_, f)| f.map_or(true, |f| f == item)).map(|(s, _)| room(s, it.stack)).sum() }
            Some(CarKind::Gun) => if p.combat.shell_item == Some(item) { room(&c.slots[0], SHELLS) } else { 0 },
            _ => 0,
        }
    }
    /// Put items into a car. Returns how many went in.
    pub fn load_coach(&mut self, id: u32, item: Id, n: u32, by_hand: bool) -> u32 {
        let p = self.p.clone();
        let Some(c) = self.coach(id) else { return 0 };
        let k = self.car_room(c, item, by_hand).min(n);
        if k == 0 { return 0; }
        let kind = car_kind(&p, c.item).unwrap();
        let cap = if kind == CarKind::Gun { SHELLS } else { p.stack(item) };
        let c = self.coach_mut(id).unwrap();
        let mut left = k;
        let open = if by_hand || kind != CarKind::Cargo { usize::MAX } else { c.limit.map_or(usize::MAX, |k| k as usize) };
        let sieve = c.sieve.clone();
        let list = if kind == CarKind::Loco { &mut c.fuel } else { &mut c.slots };
        // First where there is some already, then slots kept for it, then empty ones.
        for pass in 0..3 { for (i, s) in list.iter_mut().enumerate().take(open) {
            let f = sieve.get(i).copied().flatten();
            if left == 0 || f.map_or(false, |f| f != item) || match pass { 0 => s.n == 0 || s.item != item, 1 => s.n > 0 || f.is_none(), _ => s.n > 0 } { continue; }
            let m = left.min(cap.saturating_sub(s.n)); if m > 0 { *s = Stack::new(item, s.n + m); left -= m; }
        } }
        self.touch_train(id);
        k
    }
    /// Take one item an inserter can use out of a car.
    pub fn unload_car(&mut self, id: u32, ok: &dyn Fn(&Game, Id) -> bool) -> Option<Id> {
        let c = self.coach(id)?;
        // A locomotive has nothing but its fuel to give.
        let burns = !c.fuel.is_empty();
        let j = (if burns { &c.fuel } else { &c.slots }).iter().position(|s| s.n > 0 && ok(self, s.item))?;
        let c = self.coach_mut(id)?;
        let s = &mut (if burns { &mut c.fuel } else { &mut c.slots })[j];
        s.n -= 1;
        let i = s.item;
        self.touch_train(id);
        Some(i)
    }
    pub fn touch_train(&mut self, car: u32) { let t = self.s.world.tick; if let Some(t2) = self.s.trains.list.iter_mut().find(|t| t.cars.iter().any(|c| c.id == car)) { t2.moved = t; } }

    /// The fluid wagon at a pump's end, if one of its three tanks is there and no other pump has it.
    pub fn hose(&mut self, pump: u32, out: bool) -> Option<u32> {
        if self.yard.docks.is_empty() { return None; }
        let e = self.s.world.get(pump)?;
        let d = e.dir as usize;
        // A pump is one tile wide and two long; it lets out at the end it faces.
        let (x, y) = if out { match d { 0 => (e.x, e.y - 1), 1 => (e.x + e.w, e.y), 2 => (e.x, e.y + e.h), _ => (e.x - 1, e.y) } } else { match d { 0 => (e.x, e.y + e.h), 1 => (e.x - 1, e.y), 2 => (e.x, e.y - 1), _ => (e.x + e.w, e.y) } };
        let id = self.docked(x, y)?;
        let c = self.coach(id)?;
        if car_kind(&self.p, c.item) != Some(CarKind::Fluid) { return None; }
        let s = self.yard.spots.values().flatten().find(|s| s.id == id)?;
        let (f, _) = along_across(s, x * T + T / 2, y * T + T / 2);
        let part = ((f + HALF * T as i64) / (2 * T as i64)).clamp(0, 2) as u8;
        let who = *self.yard.hoses.entry((id, part)).or_insert(pump);
        (who == pump).then_some(id)
    }
    /// Move fluid between a pump and the wagon at its end. None if there is no wagon there; otherwise whether nothing stood against it.
    pub fn pump_car(&mut self, pump: u32, out: bool, most: i64, cap: i64, not: &dyn Fn(Id) -> bool) -> Option<bool> {
        let car = self.hose(pump, out)?;
        let have = self.s.world.get(pump)?.fl[0];
        let room = self.p.items[self.coach(car)?.item as usize].vehicle.as_ref()?.fluid * 1000;
        let c = self.coach_mut(car)?;
        let (from, to, cap) = if out { (have, c.fl, room) } else { (c.fl, have, cap) };
        if from.1 == 0 { return Some(true); }
        if (to.1 > 0 && to.0 != from.0) || (!out && not(from.0)) { return Some(false); }
        let k = from.1.min(most).min(cap - to.1).max(0);
        let (from, to) = ((from.0, from.1 - k), (from.0, to.1 + k));
        if out { c.fl = to; } else { c.fl = from; }
        self.s.world.get_mut(pump)?.fl[0] = if out { from } else { to };
        if k > 0 { self.touch_train(car); }
        Some(true)
    }

    /// Turn the guns of a train that is to go back along their wagons. True once all are.
    pub fn park_guns(&mut self, t: &mut Train) -> bool {
        t.leaves = true;
        let mut all = true;
        for k in 0..t.cars.len() {
            if car_kind(&self.p, t.cars[k].item) != Some(CarKind::Gun) { continue; }
            let Some(s) = self.yard.spots.get(&t.id).and_then(|v| v.get(k)) else { continue };
            let turn = (rest_way(s, t.cars[k].back) - t.cars[k].barrel.phase).rem_euclid(64);
            if turn == 0 { continue; }
            all = false;
            self.let_go(&mut t.cars[k].barrel);
            if self.s.world.tick % 3 == 0 { let b = &mut t.cars[k].barrel; b.phase = (b.phase + if turn <= 32 { 1 } else { -1 }).rem_euclid(64); }
        }
        all
    }
    /// The guns of a train on the move lie along its wagons.
    fn rest_guns(&mut self, id: u32) {
        let Some(v) = self.yard.spots.get(&id).cloned() else { return };
        let p = self.p.clone();
        if let Some(t) = self.train_mut(id) { for (c, s) in t.cars.iter_mut().zip(&v) { if car_kind(&p, c.item) == Some(CarKind::Gun) { c.barrel.phase = rest_way(s, c.back); } } }
    }
    /// Artillery wagons of a train that stands still fire by themselves.
    fn guns_of(&mut self, t: &mut Train) {
        if self.p.combat.shell_item.is_none() { return; }
        for k in 0..t.cars.len() {
            if car_kind(&self.p, t.cars[k].item) != Some(CarKind::Gun) { continue; }
            let Some(s) = self.yard.spots.get(&t.id).and_then(|v| v.get(k)).copied() else { continue };
            let mut b = std::mem::take(&mut t.cars[k].barrel);
            let shot = self.artillery((s.x, s.y), &mut b, t.cars[k].slots[0].n > 0, !t.cars[k].held);
            if shot { t.cars[k].slots[0].n -= 1; }
            if shot || b.at.is_some() { t.moved = self.s.world.tick; }
            t.cars[k].barrel = b;
        }
    }
    /// Loaded artillery wagons that could fire now, for the remote.
    pub fn wagon_guns(&self) -> Vec<(i32, i32)> {
        self.s.trains.list.iter().filter(|t| t.docked()).flat_map(|t| t.cars.iter().filter(|c| car_kind(&self.p, c.item) == Some(CarKind::Gun) && c.slots[0].n > 0).filter_map(|c| self.yard.spots.get(&t.id)?.iter().find(|s| s.id == c.id).map(|s| (s.x, s.y)))).collect()
    }
    /// Gates on the track a train stands on or will soon reach.
    fn gates_for_trains(&mut self) {
        self.yard.gates.clear();
        if self.arms.gates.is_empty() { return; }
        let mut runs: BTreeSet<u32> = BTreeSet::new();
        for t in &self.s.trains.list {
            runs.extend(t.way.iter().map(|r| r.0));
            if t.speed == 0 { continue; }
            // Far enough ahead that they are open when it gets there.
            let mut far = t.speed * (crate::gates::OPEN as i64 + 4) + 2 * FX - (self.net.total(&t.way) - t.front());
            let (mut last, mut k) = (*t.way.last().unwrap(), 0);
            while far > 0 { let n = if t.auto { let n = (k < t.held).then(|| t.route.get(k).copied()).flatten(); k += 1; n } else { self.net.steer(last, 0) }; let Some(n) = n else { break }; runs.insert(n.0); far -= self.net.len(n.0); last = n; }
        }
        for r in runs { if let Some((s, x, y)) = self.net.at.get(&r) { if !shape(*s).straight { continue; } for q in &shape(*s).tiles { if let Some(e) = self.s.world.at(x + q.0, y + q.1) { if self.p.ents[e.p as usize].kind == Kind::Gate { self.yard.gates.insert(e.id); } } } } }
    }

    // ---- the player ----

    fn carry_rider(&mut self) {
        let Some(id) = self.s.trains.rider else { return };
        let at = self.yard.spots.values().flatten().find(|s| s.id == id).copied();
        match at { Some(s) if self.s.player.down.is_none() => { self.s.player.x = s.x; self.s.player.y = s.y; } _ => self.s.trains.rider = None }
    }
    /// Enter: get into the nearest car, or out of the one ridden in. False if there is none.
    pub fn board(&mut self) -> bool {
        let (x, y) = (self.s.player.x, self.s.player.y);
        if let Some(id) = self.s.trains.rider {
            let Some(s) = self.yard.spots.values().flatten().find(|s| s.id == id).copied() else { self.s.trains.rider = None; return true };
            // Out on whichever side there is room, the left first.
            for d in [0, 1, -1, 2, -2] { for side in [-1, 1] { for far in [T + 70, T * 2, T * 3] {
                let (nx, ny) = (s.x - (s.dir.1 * (side * far) as i64 / 65536) as i32 + (s.dir.0 * (d * T) as i64 / 65536) as i32, s.y + (s.dir.0 * (side * far) as i64 / 65536) as i32 + (s.dir.1 * (d * T) as i64 / 65536) as i32);
                if !self.solid(nx, ny) { self.s.player.x = nx; self.s.player.y = ny; self.s.trains.rider = None; return true; }
            } } }
            self.say("There is no room to get out here");
            return true;
        }
        let near = self.yard.spots.values().flatten().map(|s| (off_line((x, y), s.a, s.b), s.id)).min();
        match near { Some((d, id)) if d < (4 * T as i64).pow(2) => { self.s.trains.rider = Some(id); self.s.player.walking = false; self.carry_rider(); true } _ => false }
    }
    /// The car under a point.
    pub fn coach_under(&self, x: i32, y: i32) -> Option<u32> { self.yard.spots.values().flatten().find(|s| (x - s.x).abs() < 5 * T && (y - s.y).abs() < 5 * T && { let (f, side) = along_across(s, x, y); f.abs() < HALF * T as i64 && side.abs() < T as i64 }).map(|s| s.id) }
    pub fn car_near(&self, id: u32) -> bool { self.s.trains.rider == Some(id) || self.yard.spots.values().flatten().find(|s| s.id == id).map_or(false, |s| off_line((self.s.player.x, self.s.player.y), s.a, s.b) <= ((self.p.character.reach * T) as i64).pow(2)) }
    /// A piece of rolling stock in the hand.
    pub fn car_in_hand(&self) -> Option<Id> { if self.s.player.tool != crate::plans::Tool::None { return None; } self.s.player.hand.get().filter(|i| car_kind(&self.p, *i).is_some()) }

    /// Where the car in the hand would go: the way under it, how far along its middle is, the train it would join and whether at its front, and what is wrong with that.
    pub fn car_place(&self) -> Option<Berth> {
        let item = self.car_in_hand()?;
        let (ax, ay) = self.s.player.aim;
        // On the plan for one like it, it goes just as planned.
        if let Some((k, c)) = self.coach_ghost_at(ax, ay).and_then(|k| Some((k, self.s.trains.plans.get(&k)?))).filter(|c| c.1.set.item == item) {
            if let Some((way, d, back)) = self.berth_of(c) { let s = self.spot_at(&way, d, 0); return Some(Berth { item, spot: s, d, way, back, join: None, plan: k, wrong: if self.dist_to(s.x, s.y) > (self.p.character.reach + 3) * T { Some("Too far away to build") } else { None } }); }
        }
        // By a train's end it is coupled on.
        let mut best: Option<(i64, Berth)> = None;
        for t in &self.s.trains.list { if t.speed > 0 { continue; } for front in [true, false] {
            let mut o = Train { way: t.way.clone(), tail: t.tail, cars: t.cars.clone(), ..Train::default() };
            if !front { self.flip_train(&mut o); }
            let end = o.front();
            for way in self.reach_out(&o.way, end + SPACING * FX) {
                let s = self.spot_at(&way, end + (1 + HALF) * FX, 0);
                let d = ((ax - s.x) as i64).pow(2) + ((ay - s.y) as i64).pow(2);
                if d < (T as i64 * 3).pow(2) && best.as_ref().map_or(true, |b| d < b.0) { best = Some((d, Berth { item, way: way.clone(), d: end + (1 + HALF) * FX, back: false, join: Some((t.id, front)), spot: s, plan: 0, wrong: None })); }
            }
        } }
        let mut b = match best {
            Some((_, b)) => b,
            None => {
                let q = ((ax as i64) << 8, (ay as i64) << 8);
                let (tx, ty) = (ax.div_euclid(T), ay.div_euclid(T));
                let mut near_by: Option<(i64, i64, u32)> = None;
                for y in ty - 1..=ty + 1 { for x in tx - 1..=tx + 1 { for i in self.s.world.rails_on(x, y) { let e = self.s.world.get(*i).unwrap(); let (d, at) = near(e.dir, e.x, e.y, q); if near_by.map_or(true, |n| (d, *i) < (n.0, n.2)) { near_by = Some((d, at, *i)); } } } }
                let (_, at, id) = near_by.filter(|n| n.0 < (2 * 65536i64).pow(2))?;
                // It faces north or east until it is turned with R.
                let h = self.net.at.get(&id).map(|_| self.net.exit((id, false)).2)?;
                let rev = (h > 7) != (self.s.player.rail.turn % 2 == 1);
                let len = self.net.len(id);
                let at = if rev { len - at } else { at };
                let run = (id, rev);
                // Track on both sides of it, as straight as there is.
                let far = HALF + 3 * SPACING;
                let mut way = self.reach_out(&[run], at + far * FX).into_iter().min_by_key(|w| w.iter().map(|r| self.net.bear(*r).abs()).sum::<i32>()).unwrap_or(vec![run]);
                let mut o: Vec<Run> = way.iter().rev().map(|r| (r.0, !r.1)).collect();
                let tot = self.net.total(&way);
                o = self.reach_out(&o, tot - at + far * FX).into_iter().min_by_key(|w| w.iter().map(|r| self.net.bear(*r).abs()).sum::<i32>()).unwrap_or(o);
                let new = self.net.total(&o);
                way = o.iter().rev().map(|r| (r.0, !r.1)).collect();
                // Moved along to fit on a short bit of track.
                let mut d = new - tot + at;
                if new >= 2 * HALF * FX { d = d.clamp(HALF * FX, new - HALF * FX); }
                // By a stop it goes where a car of a train that stops there would stand.
                if let Some(s) = self.stands_on(&way).into_iter().filter(|s| *s >= HALF * FX && *s <= new - HALF * FX).min_by_key(|s| (s - d).abs()).filter(|s| (s - d).abs() <= 2 * FX) { d = s; }
                let mut new = new;
                while way.len() > 1 && self.net.len(way[0].0) <= d - HALF * FX { let l = self.net.len(way.remove(0).0); d -= l; new -= l; }
                while way.len() > 1 && new - self.net.len(way.last().unwrap().0) >= d + HALF * FX { new -= self.net.len(way.pop().unwrap().0); }
                Berth { item, spot: self.spot_at(&way, d, 0), d, way, back: false, join: None, plan: 0, wrong: if new < 2 * HALF * FX { Some("There is not enough track here") } else { None } }
            }
        };
        // It faces north or east, whichever end of a train it joins, until it is turned.
        if b.join.is_some() { let (mut d, mut h) = (b.d, 0); for r in &b.way { h = self.net.exit(*r).2; d -= self.net.len(r.0); if d <= 0 { break; } } b.back = (h > 7) != (self.s.player.rail.turn % 2 == 1); }
        if b.wrong.is_none() && b.join.is_some() && self.net.total(&b.way) < b.d + HALF * FX { b.wrong = Some("There is not enough track here"); }
        // Room between other cars.
        let s = b.spot;
        if b.wrong.is_none() && self.car_hits(&s) { b.wrong = Some("Another car is in the way"); }
        if b.wrong.is_none() && self.dist_to(s.x, s.y) > (self.p.character.reach + 3) * T { b.wrong = Some("Too far away to build"); }
        Some(b)
    }
    /// Would a car here touch one that is there?
    pub fn car_hits(&self, s: &Spot) -> bool {
        let mine: Vec<(i32, i32)> = (-3..=3).map(|k| (s.x + (s.dir.0 * k * T as i64 / 65536) as i32, s.y + (s.dir.1 * k * T as i64 / 65536) as i32)).collect();
        self.yard.spots.values().flatten().any(|o| (o.x - s.x).abs() < 8 * T && (o.y - s.y).abs() < 8 * T && mine.iter().any(|m| off_line(*m, o.a, o.b) < (T as i64 * 9 / 10).pow(2)))
    }
    /// Every stretch of track with room for a car whose middle is `at` along a run, and how far along the stretch that is.
    pub fn both_ways(&self, run: Run, at: i64) -> Vec<(Vec<Run>, i64)> {
        let l = self.net.len(run.0);
        let turned = |w: &[Run]| -> Vec<Run> { w.iter().rev().map(|r| (r.0, !r.1)).collect() };
        self.reach_out(&[(run.0, !run.1)], l - at + HALF * FX).into_iter().flat_map(|back| { let d = self.net.total(&back) - l + at; self.reach_out(&turned(&back), d + HALF * FX).into_iter().map(move |w| (w, d)) }).collect()
    }
    /// Let go of track that no part of a train stands on.
    pub fn trim_train(&mut self, id: u32) { let Some(mut t) = self.lift(id) else { return }; self.trim(&mut t); self.put(t); self.settle_train(id); }
    /// Where the middles of the first four cars of a train would be along some track, for every stop beside it.
    fn stands_on(&self, way: &[Run]) -> Vec<i64> {
        let (mut d, mut v) = (0, vec![]);
        for r in way {
            let l = self.net.len(r.0);
            for k in 0..4 { let q = (HALF + SPACING * k) * FX; if self.net.stops.contains_key(r) { v.push(d + l - q); } if self.net.stops.contains_key(&(r.0, !r.1)) { v.push(d + q); } }
            d += l;
        }
        v
    }
    /// All ways on from the end of a string of runs until it is at least this long. Those that end sooner are given as far as they go.
    fn reach_out(&self, way: &[Run], long: i64) -> Vec<Vec<Run>> {
        let (mut out, mut open) = (vec![], vec![way.to_vec()]);
        while let Some(w) = open.pop() {
            if out.len() > 40 { break; }
            if self.net.total(&w) >= long { out.push(w); continue; }
            let n = self.net.next(*w.last().unwrap());
            if n.is_empty() { out.push(w); continue; }
            for r in n.into_iter().rev() { let mut v = w.clone(); v.push(r); open.push(v); }
        }
        out
    }
    /// Where up to `n` cars of a train would stand at a stop put here, the first of them the locomotive.
    pub fn stands_at(&self, (x, y, dir): (i32, i32, u8), n: i64) -> Vec<Spot> {
        let (s, px, py, rev, _) = stop_piece(x, y, dir);
        let Some(id) = self.s.world.rail_at(s, px, py).filter(|i| self.net.at.contains_key(i)) else { return vec![] };
        let Some(way) = self.reach_out(&[(id, !rev)], (SPACING * n) * FX).into_iter().min_by_key(|w| w.iter().map(|r| self.net.bear(*r).abs()).sum::<i32>()) else { return vec![] };
        let total = self.net.total(&way);
        (0..n).map(|k| (SPACING * k + HALF) * FX).take_while(|d| d + HALF * FX <= total).map(|d| self.spot_at(&way, d, 0)).collect()
    }
    /// Put the car in the hand on the track.
    pub fn place_coach(&mut self) -> bool {
        self.refresh();
        let Some(b) = self.car_place() else { self.say("Rolling stock goes on tracks"); return false };
        if let Some(w) = b.wrong { self.say(w); return false; }
        let mut c = self.new_car(b.item);
        let id = c.id;
        match b.join {
            None => { c.back = b.back; let t = self.new_train(vec![c], b.way, b.d - HALF * FX); self.trim_train(t); if b.plan != 0 { self.fill_coach_ghost(b.plan, id); } }
            Some((tid, front)) => {
                let i = self.s.trains.list.iter().position(|t| t.id == tid).unwrap();
                let mut t = std::mem::take(&mut self.s.trains.list[i]);
                if !front { self.flip_train(&mut t); }
                c.back = b.back;
                t.way = b.way; t.cars.insert(0, c);
                t.route.clear(); t.held = 0;
                if !front { self.flip_train(&mut t); }
                while t.way.len() > 1 && t.tail >= self.net.len(t.way[0].0) { t.tail -= self.net.len(t.way[0].0); t.way.remove(0); }
                self.trim(&mut t);
                self.s.trains.list[i] = t;
                self.set_auto(tid, false);
                self.settle_train(tid);
            }
        }
        // It couples to whatever stands right at its other end as well.
        if let Some(t) = self.car_at(id).map(|x| x.0.id) { while self.join_up(t, if b.plan != 0 { FX * 3 / 2 } else { FX + FX / 16 }) {} }
        let pl = &mut self.s.player;
        pl.hand.n -= 1;
        let p = self.p.clone();
        if pl.hand.n == 0 { let k = pl.take(b.item, p.stack(b.item)); pl.hand = Stack::new(b.item, k); }
        let name = p.items[b.item as usize].id.clone();
        *self.s.stats.built.entry(name.clone()).or_insert(0) += 1;
        self.first(format!("built:{name}"));
        true
    }
    /// Leave off track that no part of the train stands on.
    fn trim(&self, t: &mut Train) {
        while t.way.len() > 1 { let l = self.net.len(t.way[0].0); if t.tail < l { break; } t.tail -= l; t.way.remove(0); }
        while t.way.len() > 1 { let total = self.net.total(&t.way); if total - self.net.len(t.way.last().unwrap().0) < t.front() { break; } t.way.pop(); }
    }

    /// Cut a train behind its first `k` cars. The rear part becomes a train of its own, under manual control.
    pub fn split_train(&mut self, id: u32, k: usize) -> Option<u32> {
        let i = self.s.trains.list.iter().position(|t| t.id == id)?;
        if k == 0 || k >= self.s.trains.list[i].cars.len() { return None; }
        let mut t = std::mem::take(&mut self.s.trains.list[i]);
        let rear = t.cars.split_off(k);
        let mut b = Train { cars: rear, way: t.way.clone(), tail: t.tail, ..Train::default() };
        t.tail += SPACING * b.cars.len() as i64 * FX;
        self.trim(&mut b); self.trim(&mut t);
        self.s.trains.list[i] = t;
        self.set_auto(id, false);
        self.settle_train(id);
        Some(self.new_train(b.cars, b.way, b.tail))
    }
    /// Take a car off the track, wherever in its train it is.
    pub fn take_car(&mut self, id: u32) -> Option<Car> {
        let (t, k) = self.car_at(id)?;
        let mut tid = t.id;
        if k > 0 { tid = self.split_train(tid, k)?; }
        if self.train(tid)?.cars.len() > 1 { self.split_train(tid, 1); }
        let i = self.s.trains.list.iter().position(|t| t.id == tid)?;
        let mut t = self.s.trains.list.remove(i);
        self.yard.spots.remove(&tid); self.yard.stale = true;
        if self.s.trains.rider == Some(id) { self.s.trains.rider = None; }
        t.cars.pop()
    }
    /// The car that J and K are about: the one under the pointer, if it is in reach and not of another train than the one driven, or else the one driven or ridden in.
    pub fn coach_meant(&self) -> Option<u32> {
        let (a, helm) = (self.s.player.aim, self.helm());
        let mine = |c: u32| match helm { Some(h) => self.car_at(h).map(|x| x.0.id) == self.car_at(c).map(|x| x.0.id), None => self.car_near(c) };
        self.coach_under(a.0, a.1).filter(|c| self.s.player.aim_world && mine(*c)).or(helm)
    }
    /// J: couple the train to one that stands just before or behind it.
    pub fn couple(&mut self) -> bool {
        let Some(id) = self.coach_meant().and_then(|c| self.car_at(c)).map(|x| x.0.id) else { return false };
        if self.train(id).unwrap().speed > 0 { self.say("Stop the train first"); return true; }
        let ok = self.join_up(id, 4 * FX + FX / 4);
        self.say(if ok { "Coupled" } else { "Nothing near enough to couple to" });
        true
    }
    /// Couple a standing train to one at either end of it that is no farther off than this.
    pub fn join_up(&mut self, id: u32, most: i64) -> bool {
        for front in [true, false] {
            let mut a = self.train(id).unwrap().clone();
            if !front { self.flip_train(&mut a); }
            let end = a.front();
            for way in self.reach_out(&a.way, end + 6 * FX) {
                // The first car met along it.
                let total = self.net.total(&way);
                for o in &self.s.trains.list {
                    if o.id == id || o.speed > 0 { continue; }
                    for turned in [false, true] {
                        let mut b = o.clone();
                        if turned { self.flip_train(&mut b); }
                        // Does the rear of `b` lie on this way, going the same way?
                        let mut sum = 0;
                        let Some(j) = way.iter().position(|r| { let hit = *r == b.way[0]; if !hit { sum += self.net.len(r.0); } hit }) else { continue };
                        let gap = sum + b.tail - end;
                        if gap < 0 || gap > most || sum > total { continue; }
                        // The standing train stays put; this one is drawn up to it.
                        let mut n = a.clone();
                        n.way = way[..j].to_vec(); n.way.extend(&b.way);
                        n.tail += gap - FX;
                        if n.tail < 0 { continue; }
                        let mut cars = b.cars.clone(); cars.extend(n.cars.clone()); n.cars = cars;
                        n.route.clear(); n.held = 0; n.auto = false;
                        if n.plan.orders.is_empty() { n.plan = b.plan.clone(); n.group = b.group.clone(); }
                        if !front { self.flip_train(&mut n); }
                        self.trim(&mut n);
                        let other = o.id;
                        self.s.trains.list.retain(|t| t.id != other);
                        self.yard.spots.remove(&other);
                        *self.train_mut(id).unwrap() = n;
                        self.set_auto(id, false);
                        self.settle_train(id);
                        return true;
                    }
                }
            }
        }
        false
    }
    /// K: take a car off the rest of its train, on both sides. Every piece with a locomotive keeps the schedule.
    pub fn uncouple(&mut self) -> bool {
        let Some(car) = self.coach_meant() else { return false };
        let Some((t, k)) = self.car_at(car) else { return false };
        let (id, n, plan, group) = (t.id, t.cars.len(), t.plan.clone(), t.group.clone());
        if n < 2 { self.say("There is nothing to uncouple"); return true; }
        if t.speed > 0 { self.say("Stop the train first"); return true; }
        let mut parts = vec![id];
        if k > 0 { parts.extend(self.split_train(id, k)); }
        if k + 1 < n { let own = *parts.last().unwrap(); parts.extend(self.split_train(own, 1)); }
        let p = self.p.clone();
        let pulls = |t: &Train| t.cars.iter().any(|c| car_kind(&p, c.item) == Some(CarKind::Loco));
        if parts.iter().any(|i| self.train(*i).map_or(false, pulls)) { for i in parts { if let Some(t) = self.train_mut(i) { (t.plan, t.group) = if pulls(t) { (plan.clone(), group.clone()) } else { Default::default() }; } } }
        self.say("Uncoupled");
        true
    }
    /// R on a car on the track: it faces the other way. False if there is none.
    pub fn turn_coach(&mut self) -> bool {
        let Some(id) = self.coach_under(self.s.player.aim.0, self.s.player.aim.1).filter(|_| self.s.player.aim_world) else { return false };
        if !self.car_near(id) { self.say("Too far away to reach"); return true; }
        let (t, k) = self.car_at(id).unwrap();
        if t.speed > 0 { self.say("Stop the train first"); return true; }
        let (tid, again) = (t.id, t.auto && !t.at_stop());
        self.train_mut(tid).unwrap().cars[k].back ^= true;
        self.rest_guns(tid);
        if again { self.send_again(tid); }
        true
    }
    /// What taking a car away gives back.
    pub fn coach_contents(&self, c: &Car) -> Vec<(Id, u32)> { let mut v = vec![(c.item, 1)]; v.extend(c.fuel.iter().chain(&c.slots).filter(|s| s.n > 0).map(|s| (s.item, s.n))); v }
    /// The right button is held on a car: half a second, then it and what is in it are in the inventory.
    pub fn mine_coach(&mut self) -> bool {
        let (x, y) = self.s.player.aim;
        let Some(id) = self.coach_under(x, y) else { return false };
        const MINE: (i32, i32) = (-1, 0);
        if !self.car_near(id) { self.say("Too far away to mine"); return true; }
        let speed = self.p.character.mining_speed_pm * self.s.player.mining_pct / 100;
        // Cars have ids of their own, marked by a place that no ore has.
        let me = Some((0, MINE.0, id as i32));
        if self.s.player.mining != me { self.s.player.mining = me; self.s.player.mine_prog = 0; }
        self.s.player.mine_prog += speed;
        if self.s.player.mine_prog < 30_000 { return true; }
        self.s.player.mine_prog = 0; self.s.player.mining = None; self.s.player.mined = true;
        let p = self.p.clone();
        let gain = self.coach_contents(self.coach(id).unwrap());
        if !self.s.player.fits(&p, &gain) { self.say("Inventory is full"); return true; }
        self.take_car(id);
        for (i, n) in gain { self.s.player.add(&p, i, n); self.gained(i, n); }
        true
    }
    /// Is any train on, or booked over, this track?
    pub fn track_used(&self, rail: u32) -> bool { self.s.trains.list.iter().any(|t| t.way.iter().any(|r| r.0 == rail)) }
}

/// A place on the track for a car: see `Game::car_place`.
#[derive(Clone, Debug)]
pub struct Berth { pub item: Id, pub way: Vec<Run>, pub d: i64, pub back: bool, pub join: Option<(u32, bool)>, pub spot: Spot, /** The plan it carries out, or 0. */ pub plan: u32, pub wrong: Option<&'static str> }

/// How far a point lies ahead of a car's middle, and to its right, in 1/256 tiles.
pub fn along_across(s: &Spot, x: i32, y: i32) -> (i64, i64) { let (dx, dy) = ((x - s.x) as i64, (y - s.y) as i64); ((dx * s.dir.0 + dy * s.dir.1) / 65536, (dy * s.dir.0 - dx * s.dir.1) / 65536) }
/// The harm a train does, in thousandths: half its weight times its speed squared.
pub fn blow(weight: i64, speed: i64) -> i64 { let v = speed / (FX / 4096); weight * 500 * (v * v / 4096) / 4096 }
/// Marks a robot's task as being about a car of a train, not a building.
pub const COACH: u32 = 1 << 29;
pub fn is_coach(id: u32) -> bool { id & COACH != 0 && id & crate::vehicles::CAR == 0 }
/// The way a wagon's gun points when it is put away, in 64ths of a turn.
fn rest_way(s: &Spot, back: bool) -> i32 { (crate::artillery::way64(s.dir.0 as i32, s.dir.1 as i32) + if back { 32 } else { 0 }) % 64 }
/// A train's speed in km/h, as the game shows it.
pub fn kmh(speed: i64) -> i64 { speed * 216 / FX }
