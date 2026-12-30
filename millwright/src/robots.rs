//! Construction and logistic robots: the networks that roboports form, who is sent to do what, flying and charging.
//! Who has been promised what is worked out from the robots themselves each time, so there is nothing else to keep in step.
use crate::personal::ME;
use crate::alerts::Alarm;
use crate::plans::{untile, Wish};
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Robots' places are in 1/65536 of a tile.
pub const F: i32 = 65536;
/// Work is handed out every so many ticks, and robots change the world only every so many, since the layout is worked out afresh each time.
const BEAT: u64 = 10;
const ACT: u64 = 6;
/// The most robots each network sends out at a time.
const SENDS: usize = 30;
/// Where the four chargers are, from the middle of the port, in eighths of a tile.
const BAYS: [(i32, i32); 4] = [(-14, -14), (14, -14), (-14, 14), (14, 14)];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Debug)]
pub enum Task { /** A ghost, by its number. */ Build(u32), /** The rest are about something that stands, by its id. */ Upgrade(u32), Fill(u32), Mend(u32), Remove(u32), Give(u32), /** A floor to lay or take up, or a thing on the ground, by its tile. */ Floor(u32), Lift(u32), Litter(u32), /** A fish, by the middle of its round. */ Fish(u32), /** Things asked for from afar, to put into a building or take out of it. */ Bring(u32), Take(u32) }
impl Task {
    /// Is it about a car of a train?
    pub fn of_coach(self) -> bool { matches!(self, Task::Build(k) | Task::Remove(k) | Task::Fill(k) if crate::trains::is_coach(k)) }
    /// Is it about a vehicle instead of a building? Mending and bringing things see to both themselves.
    pub fn of_car(self) -> bool { matches!(self, Task::Build(k) | Task::Remove(k) | Task::Fill(k) if k & crate::vehicles::CAR != 0) }
}
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Job { Rest, Fetch { from: u32, item: Id, n: u32, task: Task }, Work(Task), Store(u32), /** To another port that wants idle robots. */ Move(u32) }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Robot {
    pub id: u32, pub item: Id, pub x: i32, pub y: i32, pub energy: i64, pub load: Vec<Stack>, pub job: Job,
    /// The port it set out from or heads for, which also tells its network; the port it charges at, and the charger once it has one.
    pub home: u32, pub charge: Option<(u32, Option<u8>)>,
    /// How much of the repair pack it carries is used up.
    pub used: i64,
    /// Further tiles to see to on the same flight.
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub more: Vec<u32>,
    /// Health lost, in thousandths.
    #[serde(default)] pub hurt: i64,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Robots {
    pub speed_pct: i64, pub cargo: u32,
    /// Destroyed buildings leave plans to build them again.
    pub leaves: bool,
    pub list: Vec<Robot>, next: u32,
    /// Bits of repair packs used by robots that brought the rest back, and when the player was last told of trouble.
    worn: i64, told: u64,
}

/// A roboport, its middle and the half sides of its areas in half tiles.
#[derive(Clone, Copy, Debug)]
pub struct Port { pub id: u32, pub net: usize, pub cx: i32, pub cy: i32, pub reach: i32, pub builds: i32 }
#[derive(Default, Debug)]
pub struct Net { pub ports: Vec<Port>, pub chests: Vec<(u32, usize)>, pub n: usize }
impl Net {
    pub fn of(w: &World, p: &Protos) -> Net {
        let mut ports: Vec<Port> = w.iter().filter(|e| p.ents[e.p as usize].kind == Kind::Roboport).map(|e| { let q = &p.ents[e.p as usize]; Port { id: e.id, net: usize::MAX, cx: e.cx2(), cy: e.cy2(), reach: q.supply, builds: q.area } }).collect();
        let mut n = 0;
        for i in 0..ports.len() {
            if ports[i].net != usize::MAX { continue; }
            ports[i].net = n;
            let mut todo = vec![i];
            // Logistic areas that touch make one network.
            while let Some(a) = todo.pop() { for b in 0..ports.len() { let (q, o) = (ports[a], ports[b]); if o.net == usize::MAX && (q.cx - o.cx).abs().max((q.cy - o.cy).abs()) <= q.reach + o.reach { ports[b].net = n; todo.push(b); } } }
            n += 1;
        }
        let chests = if n == 0 { vec![] } else { w.iter().filter(|e| p.ents[e.p as usize].role.is_some()).filter_map(|e| ports.iter().find(|o| (e.cx2() - o.cx).abs().max((e.cy2() - o.cy).abs()) < o.reach).map(|o| (e.id, o.net))).collect() };
        Net { ports, chests, n }
    }
    /// Is this place, in half tiles, in a network's construction area?
    pub fn builds_at(&self, net: usize, cx: i32, cy: i32) -> bool { self.ports.iter().any(|o| o.net == net && (o.cx - cx).abs().max((o.cy - cy).abs()) < o.builds) }
    pub fn port(&self, id: u32) -> Option<&Port> { self.ports.binary_search_by_key(&id, |o| o.id).ok().map(|i| &self.ports[i]) }
    pub fn chest_net(&self, id: u32) -> Option<usize> { self.chests.binary_search_by_key(&id, |o| o.0).ok().map(|i| self.chests[i].1) }
}

/// Something to be had: where, how soon it is used compared with others, and how much is not promised yet.
struct Source { id: u32, rank: u8, buffer: bool, x: i32, y: i32, n: u32 }
/// What one network has and who is free, while work is handed out.
struct Shelf { net: usize, stock: BTreeMap<Id, Vec<Source>>, coming: BTreeMap<(u32, Id), u32>, full: BTreeMap<u32, u32>, sent: usize, more: Vec<u32> }

fn dist2(a: (i32, i32), b: (i32, i32)) -> i64 { ((a.0 - b.0) as i64).pow(2) + ((a.1 - b.1) as i64).pow(2) }
fn mid(cx2: i32, cy2: i32) -> (i32, i32) { (cx2 * (F / 2), cy2 * (F / 2)) }
fn at_units(x: i32, y: i32) -> (i32, i32) { let m = mid(1, 1).0 * 2 / T; (x * m, y * m) }
fn tile_mid(t: u32) -> (i32, i32) { let q = untile(t); mid(2 * q.0 + 1, 2 * q.1 + 1) }
fn count(e: &Ent, i: Id) -> u32 { e.slots.iter().filter(|s| s.n > 0 && s.item == i).map(|s| s.n).sum() }

impl Game {
    /// The slots of a roboport that take this item: robots in the first half, repair packs in the second.
    pub fn port_slots(&self, id: u32, item: Id) -> Option<std::ops::Range<usize>> {
        let n = self.p.ents[self.s.world.get(id)?.p as usize].slots;
        if self.p.items[item as usize].robot.is_some() { Some(0..n) } else if Some(item) == self.p.combat.repair_item { Some(n..2 * n) } else { None }
    }
    /// A roboport fills its store from the wires, lives off it when they fail, and keeps the land around it on the map.
    pub fn port_power(&mut self, id: u32, s: i64) {
        let q = &self.p.clone().ents[self.s.world.get(id).unwrap().p as usize];
        let on = self.layout.net[id as usize] >= 0;
        let e = self.s.world.get_mut(id).unwrap();
        e.energy = if s == 0 { (e.energy - q.drain).max(0) } else { (e.energy + (q.store - e.energy).min(q.power) * s / 1000).min(q.store) };
        e.status = if e.energy == 0 || !on { if on { Status::LowPower } else { Status::NoPower } } else if s < 1000 { Status::LowPower } else { Status::Working };
        e.prog += 1;
        if e.prog % 60 == 1 { let (cx, cy) = ((e.x + 2) / 32, (e.y + 2) / 32); for y in -2..=2 { for x in -2..=2 { self.s.world.chart_one(cx + x, cy + y); } } }
    }
    pub fn robot_cargo(&self) -> u32 { 1 + self.s.robots.cargo }
    fn robot(&self, i: Id) -> RobotP { self.p.items[i as usize].robot.expect("a robot") }

    pub fn robots_tick(&mut self) {
        if self.layout.robots.ports.is_empty() && self.s.robots.list.is_empty() { return; }
        // Something may have been built or lost since the layout was made.
        self.refresh();
        let t = self.s.world.tick;
        if t % BEAT == 0 { for n in 0..self.layout.robots.n { self.send_out(n); } }
        let mut list = std::mem::take(&mut self.s.robots.list);
        // Which chargers are taken, and how many robots charge at each port or are on the way there.
        let mut busy: BTreeMap<u32, (u8, i64)> = BTreeMap::new();
        for r in &list { if let Some((q, bay)) = r.charge { let b = busy.entry(q).or_default(); b.1 += 1; if let Some(k) = bay { b.0 |= 1 << k; } } }
        list.retain_mut(|r| self.robot_tick(r, &mut busy));
        self.s.robots.list = list;
    }

    // ---- one robot ----

    /// Fly towards a place. True once there.
    pub fn fly(&self, r: &mut Robot, to: (i32, i32)) -> bool {
        let q = self.robot(r.item);
        let v = q.speed * (100 + self.s.robots.speed_pct) / 100;
        let v = if r.energy > 0 { v } else { v / 5 };
        let (dx, dy) = ((to.0 - r.x) as i64, (to.1 - r.y) as i64);
        let d = isqrt(dx * dx + dy * dy);
        let step = d.min(v);
        r.energy = (r.energy - q.idle - q.tile * step / F as i64).max(0);
        if d <= v { r.x = to.0; r.y = to.1; true } else { r.x += (dx * v / d) as i32; r.y += (dy * v / d) as i32; false }
    }
    /// One robot's tick. False when it has gone into a port.
    fn robot_tick(&mut self, r: &mut Robot, busy: &mut BTreeMap<u32, (u8, i64)>) -> bool {
        let q = self.robot(r.item);
        let idle = r.job == Job::Rest && r.load.is_empty();
        if self.layout.robots.port(r.home).is_none() { match self.near_port((r.x, r.y), None) { Some(id) => r.home = id, None => { self.fly(r, (r.x, r.y)); return true; } } }
        if r.charge.map_or(false, |c| self.layout.robots.port(c.0).is_none()) { r.charge = None; }
        if r.charge.is_none() && (r.energy * 5 < q.battery || (idle && r.energy * 100 < q.battery * 97)) {
            // A port further off only if the queue at the near one makes it worth the way.
            let net = self.layout.robots.port(r.home).unwrap().net;
            let best = self.layout.robots.ports.iter().filter(|o| o.net == net && self.s.world.get(o.id).unwrap().energy > 0).min_by_key(|o| (isqrt(dist2(mid(o.cx, o.cy), (r.x, r.y))) + busy.get(&o.id).map_or(0, |b| b.1) * F as i64 / 2, o.id)).map(|o| o.id);
            if let Some(id) = best { r.charge = Some((id, None)); busy.entry(id).or_default().1 += 1; }
        }
        if let Some((id, bay)) = r.charge {
            let o = *self.layout.robots.port(id).unwrap();
            let m = mid(o.cx, o.cy);
            if let Some(k) = bay {
                let to = (m.0 + BAYS[k as usize].0 * F / 8, m.1 + BAYS[k as usize].1 * F / 8);
                if (r.x, r.y) != to { self.fly(r, to); return true; }
                let rate = self.p.ents[self.s.world.get(id).unwrap().p as usize].rate / 60;
                let e = self.s.world.get_mut(id).unwrap();
                let k = rate.min(q.battery - r.energy).min(e.energy);
                e.energy -= k; r.energy += k;
                if r.energy >= q.battery { r.charge = None; }
                return true;
            }
            // Waiting robots spread out around the port.
            let h = hash(9, r.id as i32, 0) as i32;
            let to = (m.0 + (h % 48 - 24) * F / 8, m.1 + (h / 64 % 48 - 24) * F / 8);
            let there = self.fly(r, to);
            let b = busy.entry(id).or_default();
            if there || dist2((r.x, r.y), m) < (3 * F as i64).pow(2) { if let Some(k) = (0..4).find(|k| b.0 & 1 << k == 0) { b.0 |= 1 << k; r.charge = Some((id, Some(k))); } }
            return true;
        }
        match r.job {
            Job::Rest => {
                // With something nobody has room for it can only wait.
                if !r.load.is_empty() { self.fly(r, (r.x, r.y)); return true; }
                if self.s.world.tick % BEAT == 0 || !self.port_room(r.home, r.item) { if let Some(id) = self.near_port((r.x, r.y), Some(r.item)) { r.home = id; } else { self.alarm(r.x / (F / T), r.y / (F / T), Alarm::NoBerth); } }
                let o = *self.layout.robots.port(r.home).unwrap();
                if self.fly(r, mid(o.cx, o.cy)) && self.insert(o.id, r.item, 1, false) == 1 { return false; }
            }
            Job::Fetch { from, item, n, task } => {
                let at = if from == ME || from & crate::vehicles::CAR != 0 { self.rover_spot(from) } else { self.s.world.get(from).map(|e| mid(e.cx2(), e.cy2())) };
                let Some(at) = at.filter(|_| self.spot(task).is_some()) else { r.job = Job::Rest; return true };
                if !self.fly(r, at) { return true; }
                let mut got = Stack::new(item, 0);
                let slots = if from == ME || from & crate::vehicles::CAR != 0 { &mut self.logi_mut(from).unwrap().trash } else { &mut self.s.world.get_mut(from).unwrap().slots };
                for s in slots.iter_mut().rev() { if s.n > 0 && s.item == item && got.n < n { let k = s.n.min(n - got.n); got.pour(*s, k); s.n -= k; } }
                r.job = if got.n == 0 { Job::Rest } else { r.load.push(got); Job::Work(task) };
            }
            Job::Work(task) => {
                let Some(to) = self.spot(task) else { self.go_on(r, task); return true };
                if !self.fly(r, to) { return true; }
                if matches!(task, Task::Build(_) | Task::Upgrade(_) | Task::Fill(_) | Task::Remove(_) | Task::Floor(_) | Task::Fish(_)) && self.s.world.tick % ACT != 0 { return true; }
                if self.work(r, task) { self.go_on(r, task); }
            }
            Job::Move(id) => {
                let Some(o) = self.layout.robots.port(id).copied().filter(|_| self.port_room(id, r.item)) else { r.job = Job::Rest; return true };
                r.home = id;
                if self.fly(r, mid(o.cx, o.cy)) { if self.insert(id, r.item, 1, false) == 1 { return false; } r.job = Job::Rest; }
            }
            Job::Store(id) => {
                let Some(e) = self.s.world.get(id) else { r.job = Job::Rest; return true };
                if !self.fly(r, mid(e.cx2(), e.cy2())) { return true; }
                r.job = Job::Rest;
                let port = self.p.ents[e.p as usize].kind == Kind::Roboport;
                if port && r.used > 0 {
                    // What is left of a pack goes back whole, and one is taken off once enough of them have been used.
                    self.s.robots.worn += r.used; r.used = 0;
                    if self.s.robots.worn >= self.p.combat.repair.per_pack { self.s.robots.worn -= self.p.combat.repair.per_pack; r.load[0].n -= 1; }
                }
                self.unload(r, id);
            }
        }
        true
    }
    /// The network whose orange area the player stands in.
    pub fn my_net(&self) -> Option<usize> { self.rover_net(ME) }
    /// The same for the player or a vehicle.
    pub fn rover_net(&self, who: u32) -> Option<usize> { let (x, y) = self.rover_spot(who)?; self.layout.robots.ports.iter().find(|o| { let m = mid(o.cx, o.cy); let r = o.reach as i64 * (F / 2) as i64; ((m.0 - x) as i64).abs() < r && ((m.1 - y) as i64).abs() < r }).map(|o| o.net) }
    /// Where robots meet the player, while there is one, inside a logistic area.
    fn rover_spot(&self, who: u32) -> Option<(i32, i32)> {
        let pl = &self.s.player;
        let q = if who == ME { (pl.x, pl.y) } else { self.car(who ^ crate::vehicles::CAR)?.at() };
        let at = (q.0 * (F / T), q.1 * (F / T));
        ((who != ME || pl.down.is_none()) && self.layout.robots.ports.iter().any(|o| { let m = mid(o.cx, o.cy); let r = o.reach as i64 * (F / 2) as i64; ((m.0 - at.0) as i64).abs() < r && ((m.1 - at.1) as i64).abs() < r })).then_some(at)
    }
    /// One tile is done: on to the next of the same flight, or home.
    fn go_on(&self, r: &mut Robot, t: Task) {
        while let Some(k) = r.more.pop() {
            let next = match t { Task::Floor(_) => Task::Floor(k), Task::Lift(_) => Task::Lift(k), Task::Litter(_) => Task::Litter(k), _ => break };
            if self.spot(next).is_some() && (!matches!(next, Task::Floor(_)) || self.s.player.plans.floors.get(&k) == r.load.first().map(|s| &s.item)) { r.job = Job::Work(next); return; }
        }
        r.more.clear(); r.job = Job::Rest;
    }
    fn unload(&mut self, r: &mut Robot, id: u32) { for s in &mut r.load { if s.n > 0 { s.n -= self.insert_worn(id, *s, false); } } r.load.retain(|s| s.n > 0); }
    fn port_room(&self, id: u32, item: Id) -> bool { let (Some(e), Some(at)) = (self.s.world.get(id), self.port_slots(id, item)) else { return false }; e.slots[at].iter().any(|s| s.n == 0 || (s.item == item && s.n < self.p.stack(item))) }
    /// The nearest port, or the nearest with room for a robot.
    fn near_port(&self, at: (i32, i32), room: Option<Id>) -> Option<u32> { self.layout.robots.ports.iter().filter(|o| room.map_or(true, |i| self.port_room(o.id, i))).min_by_key(|o| (dist2(mid(o.cx, o.cy), at), o.id)).map(|o| o.id) }
    /// Where a task is done, if it still needs doing.
    pub fn spot(&self, t: Task) -> Option<(i32, i32)> {
        if let Some(at) = self.coach_task(t) { return at.map(|q| at_units(q.0, q.1)); }
        let l = &self.s.player.plans;
        if t.of_car() { return self.car_spot(t); }
        let id = match t {
            Task::Build(g) => { let g = l.ghosts.get(&g)?; let (w, h) = World::dims(&self.p, g.p, g.dir); return Some(mid(2 * g.x + w, 2 * g.y + h)); }
            Task::Upgrade(id) => { if !l.upgrade.contains_key(&id) { return None; } id } Task::Fill(id) => { if !l.wants.contains_key(&id) { return None; } id }
            Task::Remove(id) => { if !l.decon.contains_key(&id) { return None; } id } Task::Mend(id) if id & crate::vehicles::CAR != 0 => { let c = self.car(id ^ crate::vehicles::CAR).filter(|c| c.harm > 0)?; return Some((c.x * (F / T), c.y * (F / T))); }
            Task::Mend(id) if id & crate::trains::COACH != 0 => { let s = self.spot_of(id ^ crate::trains::COACH).filter(|s| self.coach(s.id).map_or(false, |c| c.hurt > 0) && self.car_at(s.id).map_or(false, |t| t.0.speed == 0))?; return Some((s.x * (F / T), s.y * (F / T))); }
            Task::Mend(id) => { if !self.s.world.hurt.contains_key(&id) { return None; } id } Task::Give(id) if id == ME || id & crate::vehicles::CAR != 0 => return self.rover_spot(id),
            Task::Floor(t) => return l.floors.contains_key(&t).then(|| tile_mid(t)), Task::Lift(t) => return l.lifts.contains(&t).then(|| tile_mid(t)), Task::Litter(t) => return l.litter.contains(&t).then(|| tile_mid(t)), Task::Fish(t) => return l.fish.contains_key(&t).then(|| { let q = self.swims(untile(t)); at_units(q.0, q.1) }), Task::Give(id) => id,
            Task::Bring(id) => { if l.orders.get(&id).map_or(true, |o| o.put.is_empty()) { return None; } id } Task::Take(id) => { if l.orders.get(&id).map_or(true, |o| o.out.is_empty()) { return None; } id }
        };
        self.s.world.get(id).map(|e| mid(e.cx2(), e.cy2()))
    }

    /// Do what the robot came for. True when there is no more to do.
    pub fn work(&mut self, r: &mut Robot, task: Task) -> bool {
        if let Some(done) = self.work_coach(r, task) { return done; }
        let p = self.p.clone();
        if task.of_car() { self.car_work(r, task); return true; }
        match task {
            Task::Build(k) => {
                let g = self.s.player.plans.ghosts[&k].clone();
                if r.load.first().map(|s| s.item) != p.ents[g.p as usize].item || r.load[0].n < crate::rails::cost(&p, g.p, g.dir) || self.no_room(g.p, g.x, g.y, g.dir, g.flip).is_some() { return true; }
                let (id, spill) = self.raise(g.p, g.x, g.y, g.dir, g.entrance, g.flip);
                self.worn(id, r.load.first().map_or(0, |s| s.hurt));
                r.load.clear(); r.load.extend(spill);
                self.fill_ghosts(id, false);
                self.robot_built(g.p);
            }
            Task::Upgrade(id) => {
                let to = self.s.player.plans.upgrade[&id].3;
                if r.load.first().map(|s| s.item) != p.ents[to as usize].item { return true; }
                self.s.player.plans.upgrade.remove(&id);
                let dir = self.s.world.get(id).unwrap().dir;
                let (id, spill) = self.swap_in(id, to, dir);
                self.worn(id, r.load.first().map_or(0, |s| s.hurt));
                r.load.clear(); r.load.extend(spill);
                self.robot_built(to);
            }
            Task::Fill(id) => {
                let Some(s) = r.load.first().copied() else { return true };
                for _ in 0..s.n { match self.put_module(id, s.item) { Some(old) => { r.load[0].n -= 1; if let Some(o) = old { match r.load[1..].iter_mut().find(|k| k.item == o) { Some(k) => k.n += 1, None => r.load.push(Stack::new(o, 1)) } } } None => break } }
                r.load.retain(|s| s.n > 0);
                if self.lacks(id).is_empty() { self.s.player.plans.wants.remove(&id); self.s.player.plans.swaps.remove(&id); }
            }
            Task::Mend(id) => {
                if id & crate::trains::COACH != 0 {
                    let c = id ^ crate::trains::COACH; let k = self.mend_coach(c, p.combat.repair.per_tick); r.used += k;
                    if r.used >= p.combat.repair.per_pack { r.used = 0; r.load[0].n -= 1; r.load.retain(|s| s.n > 0); }
                    return r.load.is_empty() || self.coach(c).map_or(true, |c| c.hurt == 0);
                }
                let car = (id & crate::vehicles::CAR != 0).then_some(id ^ crate::vehicles::CAR);
                let k = match car { Some(c) => self.mend_car(c, p.combat.repair.per_tick), None => self.mend(id, p.combat.repair.per_tick) };
                r.used += k;
                if r.used >= p.combat.repair.per_pack { r.used = 0; r.load[0].n -= 1; r.load.retain(|s| s.n > 0); }
                return r.load.is_empty() || match car { Some(c) => self.car(c).map_or(true, |c| c.harm == 0), None => !self.s.world.hurt.contains_key(&id) };
            }
            Task::Remove(id) => {
                let e = self.s.world.get(id).unwrap().clone();
                let q = &p.ents[e.p as usize];
                if q.kind == Kind::Cliff { let at = self.blaster(); if r.load.first().map(|s| s.item) != at { return true; } r.load.clear(); if let Some(c) = at.and_then(|i| p.combat.capsule_of[i as usize].clone()) { self.open(&c, e.cx2() * T / 2, e.cy2() * T / 2); } self.s.world.remove(id); self.s.player.plans.decon.remove(&id); return true; }
                // Chests are emptied first, a load at a time; anything else comes away with what is in it.
                if q.slots > 0 && q.kind != Kind::Roboport { let most = self.robot_cargo(); if let Some(s) = self.s.world.get_mut(id).unwrap().slots.iter_mut().find(|s| s.n > 0) { let k = s.n.min(most); r.load.push(s.some(k)); s.n -= k; return true; } }
                for m in self.stacks(&e).into_iter().chain(self.drops_of(&e).iter().map(|d| Stack::new(d.0, d.1))) { match r.load.iter_mut().find(|s| s.item == m.item) { Some(s) => s.pour(m, m.n), None => r.load.push(m) } }
                for (i, n) in self.drops_of(&e) { self.made(i, n, false); }
                if let Some(k) = self.s.player.history.taken.get_mut(e.p as usize) { *k += 1; }
                self.s.player.plans.decon.remove(&id);
                self.bridge(id);
                self.s.world.remove(id);
            }
            Task::Bring(id) => self.order_in(r, id), Task::Take(id) => self.order_out(r, id),
            // What does not fit goes back to the network.
            Task::Give(id) if id == ME || id & crate::vehicles::CAR != 0 => { for s in &mut r.load { let k = self.rover_add(id, *s); s.n -= k; if k > 0 && id == ME { self.gained(s.item, k); } } r.load.retain(|s| s.n > 0); }
            Task::Give(id) => self.unload(r, id),
            Task::Floor(t) => {
                let ((x, y), i) = (untile(t), self.s.player.plans.floors[&t]);
                if r.load.first().map(|s| s.item) != Some(i) { return true; }
                if matches!(self.fit_floor(i, x, y), crate::plans::Fit::Free | crate::plans::Fit::Swap) {
                    r.load[0].n -= 1;
                    if p.items[i as usize].fills { self.s.world.water[t as usize] = false; self.s.terrain.filled.insert((x, y)); while let Some(k) = self.fish_on(x, y) { self.lose_fish(k); } }
                    else if let Some(o) = self.s.world.floor.insert((x, y), i) { match r.load[1..].iter_mut().find(|s| s.item == o) { Some(s) => s.n += 1, None => r.load.push(Stack::new(o, 1)) } }
                    self.s.world.version += 1;
                }
                self.s.player.plans.set_wish(x, y, Wish::None);
                // The first load stays first while there is more to lay.
                if r.load[0].n == 0 { r.more.clear(); r.load.retain(|s| s.n > 0); }
            }
            Task::Lift(t) => { let (x, y) = untile(t); if let Some(i) = self.s.world.floor.remove(&(x, y)) { self.s.world.version += 1; match r.load.iter_mut().find(|s| s.item == i) { Some(s) => s.n += 1, None => r.load.push(Stack::new(i, 1)) } } else if let Some(i) = self.landfill().filter(|_| self.can_dig(x, y)) { self.dig_out(x, y); r.load.push(Stack::new(i, 1)); } self.s.player.plans.set_wish(x, y, Wish::None); }
            Task::Fish(t) => { let q = untile(t); let k = self.fish().binary_search_by_key(&(q.1, q.0), |h| (h.1, h.0)); if let (Ok(k), Some(i)) = (k, p.find_item("raw-fish")) { self.lose_fish(k); r.load.push(Stack::new(i, crate::terrain::CATCH)); } self.s.player.plans.fish.remove(&t); }
            Task::Litter(t) => { if let Some(i) = self.s.world.ground.remove(&untile(t)) { match r.load.iter_mut().find(|s| s.item == i) { Some(s) => s.n += 1, None => r.load.push(Stack::new(i, 1)) } } self.s.player.plans.litter.remove(&t); }
        }
        true
    }
    fn robot_built(&mut self, e: Id) {
        if let Some(k) = self.s.player.history.placed.get_mut(e as usize) { *k += 1; }
        let name = self.p.ents[e as usize].id.clone();
        *self.s.stats.built.entry(name.clone()).or_insert(0) += 1;
        self.first(format!("built:{name}"));
    }

    // ---- by hand ----

    /// The robot nearest a place, in quarter tiles, no further from it than half a tile.
    pub fn robot_near(&self, x: i32, y: i32) -> Option<u32> {
        let at = (x * (F / T), y * (F / T));
        self.s.robots.list.iter().map(|r| (dist2((r.x, r.y), at), r.id)).filter(|d| d.0 <= (F as i64 * 3 / 4).pow(2)).min().map(|d| d.1)
    }
    /// Take a robot out of the air, with what it carries. Says whether there was one.
    pub fn catch_robot(&mut self, x: i32, y: i32) -> bool {
        let Some(id) = self.robot_near(x, y) else { return false };
        if self.dist_to(x, y) > self.p.character.reach * T { self.say("Too far away to catch"); return true; }
        let k = self.s.robots.list.iter().position(|r| r.id == id).unwrap();
        let (p, r) = (self.p.clone(), self.s.robots.list[k].clone());
        let mut all: Vec<(Id, u32)> = r.load.iter().map(|s| (s.item, s.n)).collect(); all.push((r.item, 1));
        if !self.s.player.fits(&p, &all) { self.say("Inventory is full"); return true; }
        self.s.robots.list.remove(k);
        for s in r.load { self.s.player.stow(&p, s); }
        self.s.player.add(&p, r.item, 1);
        self.gained(r.item, 1);
        true
    }
    /// Let a robot in the hand go: it flies to the nearest roboport that has room, or stays where it is.
    pub fn release_robot(&mut self, x: i32, y: i32) {
        let Some(item) = self.s.player.hand.get().filter(|i| self.p.items[*i as usize].robot.is_some()) else { return };
        if self.dist_to(x, y) > self.p.character.reach * T { self.say("Too far away to build: walk closer"); return; }
        self.s.player.hand.n -= 1;
        self.s.robots.next += 1;
        let at = (x * (F / T), y * (F / T));
        let r = Robot { id: self.s.robots.next, item, x: at.0, y: at.1, energy: self.robot(item).battery, load: vec![], job: Job::Rest, home: self.near_port(at, Some(item)).unwrap_or(0), charge: None, used: 0, more: vec![], hurt: 0 };
        self.s.robots.list.push(r);
    }

    // ---- handing out work ----

    fn send_out(&mut self, net: usize) {
        let p = self.p.clone();
        let (mut some, mut lost, mut packs) = ([false; 2], vec![], vec![]);
        for o in self.layout.robots.ports.iter().filter(|o| o.net == net) { let e = self.s.world.get(o.id).unwrap(); if e.energy > 0 { for s in &e.slots { if s.n > 0 { if let Some(q) = p.items[s.item as usize].robot { some[q.builds as usize] = true; } } } } }
        for (i, r) in self.s.robots.list.iter().enumerate() {
            if self.layout.robots.port(r.home).map_or(true, |o| o.net != net) { continue; }
            if r.job == Job::Rest && r.load.is_empty() { some[self.robot(r.item).builds as usize] = true; }
            if r.job == Job::Rest && !r.load.is_empty() { lost.push(i); }
            if r.load.len() == 1 && Some(r.load[0].item) == p.combat.repair_item && matches!(r.job, Job::Rest | Job::Store(_)) { packs.push(i); }
        }
        if !some[1] && self.s.world.tick % 60 < BEAT { self.no_builders(net); }
        if !some[0] && !some[1] && lost.is_empty() { return; }
        let mut claims: BTreeMap<Task, u32> = BTreeMap::new();
        let mut held: BTreeMap<(u32, Id), u32> = BTreeMap::new();
        let mut sh = Shelf { net, stock: BTreeMap::new(), coming: BTreeMap::new(), full: BTreeMap::new(), sent: 0, more: vec![] };
        for r in &self.s.robots.list {
            let kind = match r.job { Job::Fetch { task, .. } | Job::Work(task) => Some(task), _ => None };
            for k in &r.more { let t = match kind { Some(Task::Floor(_)) => Task::Floor(*k), Some(Task::Lift(_)) => Task::Lift(*k), _ => Task::Litter(*k) }; *claims.entry(t).or_insert(0) += 1; }
            let mut bring = |id: u32, i: Id, n: u32| { *sh.coming.entry((id, i)).or_insert(0) += n; *sh.full.entry(id).or_insert(0) += n; };
            match r.job {
                Job::Rest | Job::Move(_) => {}
                Job::Fetch { from, item, n, task } => { *held.entry((from, item)).or_insert(0) += n; *claims.entry(task).or_insert(0) += 1; if let Task::Give(to) = task { bring(to, item, n); } }
                Job::Work(task) => { *claims.entry(task).or_insert(0) += 1; if let Task::Give(to) = task { for s in &r.load { bring(to, s.item, s.n); } } }
                Job::Store(to) => for s in &r.load { bring(to, s.item, s.n); },
            }
        }
        for r in &self.s.garage.squad { if let Job::Work(t) = r.job { *claims.entry(t).or_insert(0) += 1; } }
        // Everything robots may take, less what is promised. What a trashing chest did not ask for is given away first.
        for (id, _) in self.layout.robots.chests.iter().filter(|c| c.1 == net) {
            let e = self.s.world.get(*id).unwrap();
            let role = p.ents[e.p as usize].role.unwrap();
            if shut(&e.setup) { continue; }
            let mut sum: BTreeMap<Id, u32> = BTreeMap::new();
            for s in &e.slots { if s.n > 0 { *sum.entry(s.item).or_insert(0) += s.n; } }
            for (i, n) in sum {
                let mut n = n.saturating_sub(held.get(&(*id, i)).copied().unwrap_or(0));
                let mut rank = match role { Role::Active => 0, Role::Storage | Role::Buffer => 1, Role::Passive => 2, Role::Requester => 9 };
                if role.asks() && (e.setup.trash || !e.setup.caps.is_empty() || !e.setup.groups.is_empty()) {
                    let a = e.setup.wanted().into_iter().find(|a| a.item == i);
                    let keep = match (a, e.setup.trash) { (Some(a), true) => a.max.unwrap_or(a.min), (Some(a), false) => a.max.unwrap_or(u32::MAX), (None, true) => 0, (None, false) => u32::MAX };
                    let over = n.saturating_sub(keep);
                    if over > 0 { rank = 0; n = over; }
                }
                if n > 0 && rank < 9 { sh.stock.entry(i).or_default().push(Source { id: *id, rank, buffer: role == Role::Buffer && rank > 0, x: e.cx2() * (F / 2), y: e.cy2() * (F / 2), n }); }
            }
        }
        // The trash of the player and of vehicles goes the same way.
        for who in self.rovers().into_iter().filter(|w| *w == ME || self.logi(*w).map_or(false, |l| l.on)) { if self.rover_net(who) == Some(net) {
            let (x, y) = self.rover_spot(who).unwrap();
            let mut sum: BTreeMap<Id, u32> = BTreeMap::new();
            for s in &self.logi(who).unwrap().trash { if s.n > 0 { *sum.entry(s.item).or_insert(0) += s.n; } }
            for (i, n) in sum { let n = n.saturating_sub(held.get(&(who, i)).copied().unwrap_or(0)); if n > 0 { sh.stock.entry(i).or_default().push(Source { id: who, rank: 0, buffer: false, x, y, n }); } }
        } }
        // Robots that carry something without a place for it.
        let mut stuck = None;
        for i in lost {
            let (s, builds) = { let r = &self.s.robots.list[i]; (r.load[0], self.robot(r.item).builds) };
            let at = (self.s.robots.list[i].x, self.s.robots.list[i].y);
            let port = if builds && Some(s.item) == p.combat.repair_item { self.near_port_with(net, at, s.item) } else { None };
            match port.or_else(|| self.store_for(&sh, s.item, builds)) { Some(to) => { *sh.coming.entry((to, s.item)).or_insert(0) += s.n; *sh.full.entry(to).or_insert(0) += s.n; self.s.robots.list[i].job = Job::Store(to); } None => { stuck = Some(s.item); self.alarm(at.0 / (F / T), at.1 / (F / T), Alarm::NoStorage); } }
        }
        if some[1] || !packs.is_empty() { self.send_builders(&mut sh, claims, packs, &mut stuck); }
        if some[0] { self.send_carriers(&mut sh); }
        self.fill_berths(net);
        if let Some(i) = stuck { let t = self.s.world.tick; if t >= self.s.robots.told + 3600 || self.s.robots.told == 0 { self.s.robots.told = t; self.tell(format!("Robots have nowhere to put {}: they need a storage chest with room", p.items[i as usize].name.to_lowercase())); } }
    }
    /// Send idle robots from other ports to those that want more of them.
    /// Give a roboport's requests a name. If others go by it already, theirs hold here too.
    pub fn name_berths(&mut self, id: u32, name: String) {
        let known = self.s.world.iter().find(|e| e.id != id && !name.is_empty() && e.setup.berth_name == name).map(|e| e.setup.berths);
        self.adjust(id, |s| { s.berth_name = name; if let Some(k) = known { s.berths = k; } });
    }
    /// What was changed at one roboport is so at all others of that name.
    pub fn share_berths(&mut self, id: u32) {
        let Some((name, b)) = self.s.world.get(id).map(|e| (e.setup.berth_name.clone(), e.setup.berths)) else { return };
        if name.is_empty() { return; }
        for e in self.s.world.ents.iter_mut().flatten() { if e.setup.berth_name == name { e.setup.berths = b; } }
    }
    fn fill_berths(&mut self, net: usize) {
        let ports: Vec<u32> = self.layout.robots.ports.iter().filter(|o| o.net == net).map(|o| o.id).collect();
        if ports.iter().all(|i| self.s.world.get(*i).unwrap().setup.berths == [0, 0]) { return; }
        let p = self.p.clone();
        for builds in [false, true] {
            let k = builds as usize;
            let of = |i: Id| p.items[i as usize].robot.map_or(false, |q| q.builds == builds);
            let mut have: Vec<(u32, u32, u32)> = ports.iter().map(|i| { let e = self.s.world.get(*i).unwrap(); let here: u32 = e.slots.iter().filter(|s| s.n > 0 && of(s.item)).map(|s| s.n).sum(); let come = self.s.robots.list.iter().filter(|r| r.job == Job::Move(*i) && of(r.item)).count() as u32; (*i, here, here + come) }).collect();
            for a in 0..have.len() {
                let want = self.s.world.get(have[a].0).unwrap().setup.berths[k] as u32;
                let to = self.layout.robots.port(have[a].0).copied().unwrap();
                // A few at a time, from the nearest port with more than it wants itself.
                for _ in 0..8 {
                    if have[a].2 >= want { break; }
                    let from = (0..have.len()).filter(|b| *b != a && have[*b].1 > self.s.world.get(have[*b].0).unwrap().setup.berths[k] as u32).min_by_key(|b| { let o = self.layout.robots.port(have[*b].0).unwrap(); (dist2((o.cx, o.cy), (to.cx, to.cy)), *b) });
                    let Some(b) = from else { break };
                    let o = *self.layout.robots.port(have[b].0).unwrap();
                    let s = self.s.world.get_mut(o.id).unwrap().slots.iter_mut().find(|s| s.n > 0 && of(s.item)).unwrap();
                    s.n -= 1; let item = s.item;
                    self.s.robots.next += 1;
                    let (x, y) = mid(o.cx, o.cy);
                    self.s.robots.list.push(Robot { id: self.s.robots.next, item, x, y, energy: self.robot(item).battery, load: vec![], job: Job::Move(to.id), home: to.id, charge: None, used: 0, more: vec![], hurt: 0 });
                    have[b].1 -= 1; have[b].2 -= 1; have[a].2 += 1;
                }
            }
        }
    }
    /// Plans in a network that has no construction robot at all.
    fn no_builders(&mut self, net: usize) {
        if self.robot_count(net)[0].1 > 0 { return; }
        let l = &self.s.player.plans;
        let mut v: Vec<(i32, i32)> = l.ghosts.values().map(|g| { let (w, h) = World::dims(&self.p, g.p, g.dir); (2 * g.x + w, 2 * g.y + h) }).collect();
        v.extend(l.decon.keys().chain(l.upgrade.keys()).filter_map(|i| self.s.world.get(*i)).map(|e| (e.cx2(), e.cy2())));
        v.extend(l.floors.keys().chain(&l.lifts).map(|t| { let q = untile(*t); (2 * q.0 + 1, 2 * q.1 + 1) }));
        v.retain(|q| self.layout.robots.builds_at(net, q.0, q.1));
        for q in v { self.alarm(q.0 * T / 2, q.1 * T / 2, Alarm::NoBuilders); }
    }
    fn near_port_with(&self, net: usize, at: (i32, i32), item: Id) -> Option<u32> { self.layout.robots.ports.iter().filter(|o| o.net == net && self.port_room(o.id, item)).min_by_key(|o| (dist2(mid(o.cx, o.cy), at), o.id)).map(|o| o.id) }

    /// How many more of an item fit in a chest, with everything on its way there counted.
    fn room(&self, sh: &Shelf, id: u32, i: Id) -> u32 {
        let e = self.s.world.get(id).unwrap();
        let cap = self.p.stack(i);
        let n: u32 = e.slots[..e.setup.open(e.slots.len())].iter().map(|s| if s.n == 0 { cap } else if s.item == i { cap.saturating_sub(s.n) } else { 0 }).sum();
        n.saturating_sub(sh.full.get(&id).copied().unwrap_or(0))
    }
    /// Where something nobody asked for is put away: the storage chest set aside for it, one that has some already, or the first with room. What builders bring back goes first to a chest that asks for it.
    fn store_for(&self, sh: &Shelf, i: Id, builder: bool) -> Option<u32> {
        let mut best: Option<(u8, u32)> = None;
        for (id, _) in self.layout.robots.chests.iter().filter(|c| c.1 == sh.net) {
            let e = self.s.world.get(*id).unwrap();
            let rank = match self.p.ents[e.p as usize].role.unwrap() {
                Role::Storage => match e.setup.filters.first() { Some(f) if *f == i => 1, Some(_) => continue, None => if count(e, i) > 0 { 2 } else if e.slots.iter().all(|s| s.n == 0) { 3 } else { 4 } },
                k if builder && k.asks() && !shut(&e.setup) && asked(&e.setup, i) > count(e, i) + sh.coming.get(&(*id, i)).copied().unwrap_or(0) => 0,
                _ => continue,
            };
            if best.map_or(true, |b| rank < b.0) && self.room(sh, *id, i) > 0 { best = Some((rank, *id)); }
        }
        best.map(|b| b.1)
    }
    /// Take the nearest free robot of a kind, out of the air or out of a port.
    fn nearest_robot(&mut self, net: usize, builds: bool, at: (i32, i32)) -> Option<usize> {
        let p = self.p.clone();
        let mut best: Option<(i64, usize, u32, Id)> = None;
        for (k, r) in self.s.robots.list.iter().enumerate() {
            let q = self.robot(r.item);
            if q.builds != builds || r.job != Job::Rest || !r.load.is_empty() || r.energy * 2 < q.battery || self.layout.robots.port(r.home).map_or(true, |o| o.net != net) { continue; }
            let d = dist2((r.x, r.y), at);
            if best.map_or(true, |b| d < b.0) { best = Some((d, k, 0, r.item)); }
        }
        for o in self.layout.robots.ports.iter().filter(|o| o.net == net) {
            let d = dist2(mid(o.cx, o.cy), at);
            if best.map_or(false, |b| d >= b.0) { continue; }
            let e = self.s.world.get(o.id).unwrap();
            if e.energy == 0 { continue; }
            if let Some(s) = e.slots.iter().find(|s| s.n > 0 && p.items[s.item as usize].robot.map_or(false, |q| q.builds == builds)) { best = Some((d, usize::MAX, o.id, s.item)); }
        }
        let (_, k, port, item) = best?;
        if k != usize::MAX { self.s.robots.list[k].charge = None; return Some(k); }
        let o = *self.layout.robots.port(port).unwrap();
        self.s.world.get_mut(port).unwrap().slots.iter_mut().find(|s| s.n > 0 && s.item == item).unwrap().n -= 1;
        self.s.robots.next += 1;
        let (x, y) = mid(o.cx, o.cy);
        let r = Robot { id: self.s.robots.next, item, x, y, energy: self.robot(item).battery, load: vec![], job: Job::Rest, home: port, charge: None, used: 0, more: vec![], hurt: 0 };
        self.s.robots.list.push(r);
        Some(self.s.robots.list.len() - 1)
    }
    /// Send a robot of the network to fetch something and do a task with it. False when none is free.
    fn send(&mut self, sh: &mut Shelf, builds: bool, src: Option<(usize, Id, u32)>, task: Task) -> bool {
        let at = match src { Some((k, i, _)) => { let s = &sh.stock[&i][k]; (s.x, s.y) } None => match self.spot(task) { Some(at) => at, None => return true } };
        let Some(r) = self.nearest_robot(sh.net, builds, at) else { return false };
        self.s.robots.list[r].more = std::mem::take(&mut sh.more);
        self.s.robots.list[r].job = match src {
            Some((k, item, n)) => { let s = &mut sh.stock.get_mut(&item).unwrap()[k]; s.n -= n; Job::Fetch { from: s.id, item, n, task } }
            None => Job::Work(task),
        };
        sh.sent += 1;
        true
    }
    /// The chest closest to a place that has some of an item to spare.
    fn source(&self, sh: &Shelf, i: Id, at: (i32, i32), n: u32) -> Option<usize> { sh.stock.get(&i)?.iter().enumerate().filter(|s| s.1.n >= n).min_by_key(|s| (dist2((s.1.x, s.1.y), at), s.1.id)).map(|s| s.0) }

    fn send_builders(&mut self, sh: &mut Shelf, claims: BTreeMap<Task, u32>, packs: Vec<usize>, stuck: &mut Option<Id>) {
        let p = self.p.clone();
        let done = |t: Task| claims.contains_key(&t);
        let here = |g: &Game, e: &Ent| g.layout.robots.builds_at(sh.net, e.cx2(), e.cy2());
        // Mending comes first: what is damaged is likely under attack.
        let mut jobs: Vec<(Task, Option<(Id, u32)>)> = vec![];
        if let Some(pack) = p.combat.repair_item {
            let mut hurt: Vec<u32> = self.s.world.hurt.keys().copied().filter(|id| !done(Task::Mend(*id)) && !self.s.player.plans.decon.contains_key(id) && self.s.world.get(*id).map_or(false, |e| self.is_ours(e) && here(self, e))).collect();
            hurt.extend(self.s.garage.cars.iter().filter(|c| c.harm > 0 && !self.s.garage.marked.contains(&c.id) && !done(Task::Mend(c.id | crate::vehicles::CAR)) && self.layout.robots.builds_at(sh.net, c.x * 2 / T, c.y * 2 / T)).map(|c| c.id | crate::vehicles::CAR));
            for s in self.s.trains.list.iter().filter(|t| t.speed == 0 && t.cars.iter().any(|c| c.hurt > 0)).filter_map(|t| self.yard.spots.get(&t.id)).flatten() { if self.coach(s.id).map_or(false, |c| c.hurt > 0) && !done(Task::Mend(s.id | crate::trains::COACH)) && self.layout.robots.builds_at(sh.net, s.x * 2 / T, s.y * 2 / T) { hurt.push(s.id | crate::trains::COACH); } }
            for k in packs { if hurt.is_empty() { break; } let r = &mut self.s.robots.list[k]; r.job = Job::Work(Task::Mend(hurt.remove(0))); }
            if !hurt.is_empty() {
                for o in self.layout.robots.ports.iter().filter(|o| o.net == sh.net) {
                    let e = self.s.world.get(o.id).unwrap();
                    let gone: u32 = self.s.robots.list.iter().map(|r| match r.job { Job::Fetch { from, item, n, .. } if from == o.id && item == pack => n, _ => 0 }).sum();
                    let n = count(e, pack).saturating_sub(gone);
                    if n > 0 { let (x, y) = mid(o.cx, o.cy); sh.stock.entry(pack).or_default().push(Source { id: o.id, rank: 1, buffer: false, x, y, n }); }
                }
                jobs.extend(hurt.into_iter().map(|id| (Task::Mend(id), Some((pack, 1)))));
            }
        }
        // Taking away what is marked, if there is somewhere to put it.
        let cargo = self.robot_cargo();
        for id in self.s.player.plans.decon.keys() {
            let Some(e) = self.s.world.get(*id) else { continue };
            let q = &p.ents[e.p as usize];
            if !here(self, e) || matches!(q.kind, Kind::Nest | Kind::Worm) { continue; }
            if q.kind == Kind::Cliff { if let (false, Some(i)) = (done(Task::Remove(*id)), self.blaster()) { jobs.push((Task::Remove(*id), Some((i, 1)))); } continue; }
            let inside: u32 = if q.slots > 0 && q.kind != Kind::Roboport { e.slots.iter().map(|s| s.n).sum() } else { 0 };
            let trips = inside.div_ceil(cargo) + (inside == 0) as u32;
            for _ in claims.get(&Task::Remove(*id)).copied().unwrap_or(0)..trips.min(SENDS as u32) { jobs.push((Task::Remove(*id), None)); }
        }
        for (id, m) in &self.s.player.plans.upgrade { if let (false, Some(i), Some(e)) = (done(Task::Upgrade(*id)), p.ents[m.3 as usize].item, self.s.world.get(*id)) { if here(self, e) && !self.s.player.plans.decon.contains_key(id) { jobs.push((Task::Upgrade(*id), Some((i, 1)))); } } }
        for (id, g) in &self.s.player.plans.ghosts {
            let (w, h) = World::dims(&p, g.p, g.dir);
            if let (false, Some(i)) = (done(Task::Build(*id)), p.ents[g.p as usize].item) { if self.layout.robots.builds_at(sh.net, 2 * g.x + w, 2 * g.y + h) { jobs.push((Task::Build(*id), Some((i, crate::rails::cost(&p, g.p, g.dir))))); } }
        }
        for (t, need) in self.coach_jobs() { if done(t) { continue; } if let Some((x, y)) = self.coach_task(t).flatten() { if self.layout.robots.builds_at(sh.net, x * 2 / T, y * 2 / T) { jobs.push((t, need)); } } }
        for id in self.s.player.plans.wants.keys() { if let (false, Some(e)) = (done(Task::Fill(*id)), self.s.world.get(*id)) { if here(self, e) { let l = self.lacks(*id); if let Some(i) = l.first() { jobs.push((Task::Fill(*id), Some((*i, (l.iter().filter(|k| *k == i).count() as u32).min(cargo))))); } } } }
        for (id, o) in &self.s.player.plans.orders { if let Some(e) = self.s.world.get(*id) { if here(self, e) { let had = |t: Task| claims.get(&t).copied().unwrap_or(0); if let Some((i, n)) = o.put.first() { for _ in had(Task::Bring(*id))..n.div_ceil(cargo).min(SENDS as u32) { jobs.push((Task::Bring(*id), Some((*i, (*n).min(cargo))))); } } if let Some((_, n)) = o.out.first() { for _ in had(Task::Take(*id))..n.div_ceil(cargo).min(SENDS as u32) { jobs.push((Task::Take(*id), None)); } } } } }
        for (t, need, n, at) in self.car_jobs() {
            if !self.layout.robots.builds_at(sh.net, at.0 * 2 / T, at.1 * 2 / T) { continue; }
            let had = claims.get(&t).copied().unwrap_or(0);
            match (t, need) {
                (_, None) => for _ in had..n.min(SENDS as u32) { jobs.push((t, None)); },
                (Task::Build(k), Some(i)) if had == 0 => { let i = self.car_for(k ^ crate::vehicles::CAR, &|i| sh.stock.get(&i).map_or(false, |v| v.iter().any(|s| s.n > 0))).unwrap_or(i); jobs.push((t, Some((i, 1)))); }
                (_, Some(i)) => if had == 0 { jobs.push((t, Some((i, n.min(cargo))))); }
            }
        }
        // Floors and things on the ground: up to four to a flight, along a row.
        let mut flights: BTreeMap<Task, Vec<u32>> = BTreeMap::new();
        {
            let l = &self.s.player.plans;
            let ours = |t: u32| { let q = untile(t); self.layout.robots.builds_at(sh.net, 2 * q.0 + 1, 2 * q.1 + 1) };
            let mut last: Option<(Task, u32, Id)> = None;
            let mut add = |t: u32, task: Task, i: Id, lay: bool, jobs: &mut Vec<(Task, Option<(Id, u32)>)>| {
                if done(task) || !ours(t) { return; }
                if let Some((first, at, j)) = last { let f = flights.entry(first).or_default(); if std::mem::discriminant(&first) == std::mem::discriminant(&task) && j == i && t == at + 1 && f.len() < 3 { f.push(t); last = Some((first, t, i)); if let (true, Some(j)) = (lay, jobs.last_mut()) { j.1 = Some((i, 1 + f.len() as u32)); } return; } }
                last = Some((task, t, i));
                jobs.push((task, lay.then_some((i, 1))));
            };
            for (t, i) in &l.floors { add(*t, Task::Floor(*t), *i, true, &mut jobs); }
            for t in &l.lifts { if let Some(i) = self.s.world.floor.get(&untile(*t)).copied().or_else(|| self.landfill().filter(|_| { let q = untile(*t); self.can_dig(q.0, q.1) })) { add(*t, Task::Lift(*t), i, false, &mut jobs); } }
            for t in l.fish.keys() { if !done(Task::Fish(*t)) && ours(*t) { jobs.push((Task::Fish(*t), None)); } }
            for t in &l.litter { if let Some(i) = self.s.world.ground.get(&untile(*t)) { add(*t, Task::Litter(*t), *i, false, &mut jobs); } }
        }
        let mut none: BTreeSet<Id> = BTreeSet::new();
        for (task, need) in jobs {
            if sh.sent >= SENDS { break; }
            sh.more = flights.get(&task).cloned().unwrap_or_default();
            let src = if let Some((i, n)) = need {
                let short = |g: &mut Game| if let Some(at) = g.spot(task) { g.alarm(at.0 / (F / T), at.1 / (F / T), if matches!(task, Task::Mend(_)) { Alarm::NoRepair } else { Alarm::NoMaterial }); };
                if none.contains(&i) { short(self); continue; }
                if let (Task::Build(k), false) = (task, task.of_car() || task.of_coach()) { let g = &self.s.player.plans.ghosts[&k]; if self.no_room(g.p, g.x, g.y, g.dir, g.flip).is_some() { continue; } }
                let Some(at) = self.spot(task) else { continue };
                let Some(k) = self.source(sh, i, at, if matches!(task, Task::Build(_)) { n } else { 1 }) else { none.insert(i); short(self); continue };
                Some((k, i, n.min(sh.stock[&i][k].n)))
            } else {
                if let Task::Remove(id) = task { let i = if task.of_coach() { self.coach_yields(id) } else if task.of_car() { self.car_first(id ^ crate::vehicles::CAR) } else { let e = self.s.world.get(id).unwrap(); let q = &p.ents[e.p as usize]; e.slots.iter().find(|s| s.n > 0 && q.kind != Kind::Roboport).map(|s| s.item).or(q.item).or(q.drops.first().map(|d| d.0)) }; if let Some(i) = i { if self.store_for(sh, i, true).is_none() { *stuck = Some(i); if let Some(at) = self.spot(task) { self.alarm(at.0 / (F / T), at.1 / (F / T), Alarm::NoStorage); } continue; } } }
                if let Some(i) = match task { Task::Lift(t) => self.s.world.floor.get(&untile(t)).copied().or(self.landfill()), Task::Fish(_) => p.find_item("raw-fish"), Task::Litter(t) => self.s.world.ground.get(&untile(t)).copied(), Task::Take(id) => self.s.player.plans.orders.get(&id).and_then(|o| o.out.first()).map(|o| o.0), _ => None } { if self.store_for(sh, i, true).is_none() { *stuck = Some(i); if let Some(at) = self.spot(task) { self.alarm(at.0 / (F / T), at.1 / (F / T), Alarm::NoStorage); } continue; } }
                None
            };
            // With fewer at hand than tiles to lay, the rest wait for another flight.
            if let (Task::Floor(_), Some((_, _, n))) = (task, src) { sh.more.truncate(n as usize - 1); }
            if !self.send(sh, true, src, task) { break; }
        }
    }

    fn send_carriers(&mut self, sh: &mut Shelf) {
        let p = self.p.clone();
        let cargo = self.robot_cargo();
        // The player comes before all chests, then vehicles.
        for who in self.rovers() { if self.rover_net(who) == Some(sh.net) && self.logi(who).unwrap().on {
            let at = self.rover_spot(who).unwrap();
            for a in self.logi(who).unwrap().wanted() {
                let i = a.item;
                while sh.sent < SENDS {
                    let there = self.rover_has(who, i) + sh.coming.get(&(who, i)).copied().unwrap_or(0);
                    if there >= a.min { break; }
                    let Some(l) = sh.stock.get(&i) else { break };
                    let Some(k) = l.iter().enumerate().filter(|s| s.1.n > 0 && s.1.id != who).min_by_key(|s| (s.1.rank, dist2((s.1.x, s.1.y), at), s.1.id)).map(|s| s.0) else { break };
                    let m = cargo.min(l[k].n).min(a.max.map_or(u32::MAX, |m| m.saturating_sub(there))).min(self.rover_room(who, i).saturating_sub(sh.full.get(&who).copied().unwrap_or(0)));
                    if m == 0 { break; }
                    if !self.send(sh, false, Some((k, i, m)), Task::Give(who)) { return; }
                    *sh.coming.entry((who, i)).or_insert(0) += m; *sh.full.entry(who).or_insert(0) += m;
                }
            }
        } }
        // Chests that ask, in turns: first those that may also be served from buffers, then the other requesters, then buffers.
        let mut ask: Vec<(u8, u32)> = self.layout.robots.chests.iter().filter(|c| c.1 == sh.net).filter_map(|c| { let e = self.s.world.get(c.0)?; if !e.setup.asks_any() || shut(&e.setup) { return None; } match p.ents[e.p as usize].role? { Role::Requester => Some((!e.setup.from_buffers as u8, c.0)), Role::Buffer => Some((2, c.0)), _ => None } }).collect();
        if !ask.is_empty() { let k = (self.s.world.tick / BEAT) as usize % ask.len(); ask.rotate_left(k); }
        ask.sort_by_key(|a| a.0);
        for (kind, id) in ask {
            let e = self.s.world.get(id).unwrap();
            let (at, list) = (mid(e.cx2(), e.cy2()), e.setup.wanted());
            for (i, n) in list.into_iter().map(|a| (a.item, a.min)) {
                loop {
                    let e = self.s.world.get(id).unwrap();
                    let have = count(e, i) + sh.coming.get(&(id, i)).copied().unwrap_or(0);
                    if have >= n || sh.sent >= SENDS { break; }
                    let Some(l) = sh.stock.get(&i) else { break };
                    let Some(k) = l.iter().enumerate().filter(|s| s.1.n > 0 && s.1.id != id && (!s.1.buffer || kind == 0)).min_by_key(|s| (s.1.rank, dist2((s.1.x, s.1.y), at), s.1.id)).map(|s| s.0) else { break };
                    let m = cargo.min(l[k].n).min(self.room(sh, id, i));
                    if m == 0 { break; }
                    if !self.send(sh, false, Some((k, i, m)), Task::Give(id)) { return; }
                    *sh.coming.entry((id, i)).or_insert(0) += m; *sh.full.entry(id).or_insert(0) += m;
                }
            }
        }
        // What active providers hold, and what other chests want rid of, goes into storage.
        let away: Vec<(Id, usize)> = sh.stock.iter().flat_map(|(i, l)| l.iter().enumerate().filter(|s| s.1.rank == 0).map(move |s| (*i, s.0))).collect();
        for (i, k) in away { while sh.stock[&i][k].n > 0 && sh.sent < SENDS {
            let Some(to) = self.store_for(sh, i, false) else { break };
            let m = cargo.min(sh.stock[&i][k].n).min(self.room(sh, to, i));
            if !self.send(sh, false, Some((k, i, m)), Task::Give(to)) { return; }
            *sh.coming.entry((to, i)).or_insert(0) += m; *sh.full.entry(to).or_insert(0) += m;
        } }
    }

    // ---- for the player ----

    /// Robots of a network, as (free, all) for builders and carriers.
    pub fn robot_count(&self, net: usize) -> [(u32, u32); 2] {
        let mut n = [(0, 0); 2];
        for o in self.layout.robots.ports.iter().filter(|o| o.net == net) { for s in &self.s.world.get(o.id).unwrap().slots { if s.n > 0 { if let Some(q) = self.p.items[s.item as usize].robot { let k = &mut n[!q.builds as usize]; k.0 += s.n; k.1 += s.n; } } } }
        for r in &self.s.robots.list { if self.layout.robots.port(r.home).map_or(false, |o| o.net == net) { let k = &mut n[!self.robot(r.item).builds as usize]; k.1 += 1; if r.job == Job::Rest && r.load.is_empty() { k.0 += 1; } } }
        n
    }
    /// What a network's chests hold that robots may take, most first.
    pub fn robot_stock(&self, net: usize) -> Vec<(Id, u32)> {
        let mut m: BTreeMap<Id, u32> = BTreeMap::new();
        for (id, _) in self.layout.robots.chests.iter().filter(|c| c.1 == net) { let e = self.s.world.get(*id).unwrap(); if self.p.ents[e.p as usize].role != Some(Role::Requester) && !shut(&e.setup) { for s in &e.slots { if s.n > 0 { *m.entry(s.item).or_insert(0) += s.n; } } } }
        let mut v: Vec<_> = m.into_iter().collect(); v.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0)); v
    }
    /// What the robots will do about a plan or a mark at a place, given in half tiles, and the item it takes.
    pub fn robots_say(&self, cx: i32, cy: i32, item: Option<Id>, tasks: &[Task]) -> Option<String> {
        if let Some(t) = self.squad_say(cx, cy, item, tasks) { return Some(t); }
        let l = &self.layout.robots;
        if l.ports.is_empty() { return None; }
        if self.s.robots.list.iter().any(|r| match r.job { Job::Work(t) | Job::Fetch { task: t, .. } => tasks.contains(&t), _ => false }) { return Some("A robot is on its way".into()); }
        let nets: Vec<usize> = (0..l.n).filter(|n| l.builds_at(*n, cx, cy)).collect();
        if nets.is_empty() { return Some("Out of reach of the roboports".into()); }
        let nets: Vec<usize> = nets.into_iter().filter(|n| self.robot_count(*n)[0].1 > 0).collect();
        if nets.is_empty() { return Some("The roboport here has no construction robots".into()); }
        if let Some(i) = item { if !nets.iter().any(|n| self.robot_stock(*n).iter().any(|s| s.0 == i)) { return Some(format!("Robots find no {} in the logistic chests", self.p.items[i as usize].name.to_lowercase())); } }
        Some("Waiting for a robot".into())
    }
}
/// Has its circuit condition closed this chest to the robots?
fn shut(s: &Setup) -> bool { s.circuit.as_ref().map_or(false, |c| c.shut) }
pub fn asked(s: &Setup, i: Id) -> u32 { s.wanted().iter().filter(|a| a.item == i).map(|a| a.min).sum() }
