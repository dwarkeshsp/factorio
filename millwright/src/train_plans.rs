//! What is set on locomotives and wagons, copied from one to another, and trains in plans: in blueprints, as ghosts, and marked to be taken away.
use crate::dispatch::*;
use crate::plans::{Print, Step, Tool};
use crate::proto::*;
use crate::rails::*;
use crate::robots::{Robot, Task};
use crate::sim::Game;
use crate::trains::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Everything that is set on a car. The schedule and group are those of its train, and only locomotives hand them on.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct CarSet { pub item: Id, pub color: Option<[u8; 3]>, pub painted: bool, #[serde(rename = "filters")] pub sieve: Vec<Option<Id>>, pub limit: Option<u16>, pub held: bool, pub plan: Plan, pub group: Option<String> }

/// A car that is planned: where its middle goes, in sub-tile units, and which way its front points in 64ths of a turn from east.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct CoachPlan { pub x: i32, pub y: i32, pub way: i32, pub set: CarSet, /** The fuel it is to be given. */ #[serde(rename = "asks")] pub fuel: Vec<(Id, u32)>, /** Cars with the same number make one train. */ pub train: u32 }
impl CoachPlan {
    pub fn moved(&self, dx: i32, dy: i32) -> CoachPlan { CoachPlan { x: self.x + dx, y: self.y + dy, ..self.clone() } }
    /// Which way its front points, in 1/65536.
    pub fn dir(&self) -> (i64, i64) { aim64(self.way) }
    /// The point `k` tiles ahead of its middle.
    fn at(&self, k: i32) -> (i32, i32) { let d = self.dir(); (self.x + (d.0 * (k * T) as i64 >> 16) as i32, self.y + (d.1 * (k * T) as i64 >> 16) as i32) }
    /// The tiles it lies in: left, top, and one past right and bottom.
    fn span(&self) -> (i32, i32, i32, i32) {
        let (a, b) = (self.at(3), self.at(-3));
        let (lo, hi) = (|a: i32, b: i32| (a.min(b) - T / 2).div_euclid(T), |a: i32, b: i32| (a.max(b) + T / 2 + T - 1).div_euclid(T));
        (lo(a.0, b.0), lo(a.1, b.1), hi(a.0, b.0), hi(a.1, b.1))
    }
    fn touches(&self, r: (i32, i32, i32, i32)) -> bool { (-3..=3).any(|k| { let q = self.at(k); let (x, y) = (q.0.div_euclid(T), q.1.div_euclid(T)); x >= r.0 && y >= r.1 && x <= r.2 && y <= r.3 }) }
}
/// Which way a direction points in 64ths of a turn from east, to the nearest.
pub fn heading(d: (i64, i64)) -> i32 {
    let (a, b) = (d.0.abs(), d.1.abs());
    let k = if a >= b { (b * 16 / a.max(1) + 1) / 2 } else { 16 - (a * 16 / b + 1) / 2 } as i32;
    (match (d.0 >= 0, d.1 >= 0) { (true, true) => k, (false, true) => 32 - k, (false, false) => 32 + k, (true, false) => 64 - k }) % 64
}
/// The way back from `heading`.
fn aim64(k: i32) -> (i64, i64) {
    // Along the sides of a square, as `heading` goes, and then to length one.
    let k = k.rem_euclid(64);
    let (x, y): (i64, i64) = match k { 0..=7 => (8, k as i64), 8..=23 => (16 - k as i64, 8), 24..=39 => (-8, 32 - k as i64), 40..=55 => (k as i64 - 48, -8), _ => (8, k as i64 - 64) };
    let l = isqrt((x * x + y * y) << 32).max(1);
    ((x << 32) / l, (y << 32) / l)
}

impl Print {
    /// Where the cars in it lie, in tiles.
    pub fn coaches_span(&self) -> Option<(i32, i32, i32, i32)> { self.coaches.iter().map(|c| c.span()).reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))) }
    pub fn turn_coaches(&mut self) { for c in &mut self.coaches { (c.x, c.y) = (self.h * T - c.y, c.x); c.way = (c.way + 16) % 64; } }
    pub fn flip_coaches(&mut self, vertical: bool) { for c in &mut self.coaches { if vertical { c.y = self.h * T - c.y; c.way = (64 - c.way) % 64; } else { c.x = self.w * T - c.x; c.way = (96 - c.way) % 64; } } }
    pub fn count_coaches(&self) -> Vec<(Id, u32)> { let mut m: BTreeMap<Id, u32> = BTreeMap::new(); for c in &self.coaches { *m.entry(c.set.item).or_insert(0) += 1; } m.into_iter().collect() }
}

impl Game {
    // ---- plans ----

    /// A car as a plan of itself, and the fuel in it as what it is to be given.
    pub fn coach_plan(&self, id: u32) -> Option<CoachPlan> {
        let ((t, k), s) = (self.car_at(id)?, self.spot_of(id)?);
        let c = &t.cars[k];
        let mut fuel: BTreeMap<Id, u32> = c.want.iter().copied().collect();
        for f in c.fuel.iter().filter(|f| f.n > 0) { let have: u32 = c.fuel.iter().filter(|o| o.n > 0 && o.item == f.item).map(|o| o.n).sum(); let e = fuel.entry(f.item).or_insert(0); *e = (*e).max(have); }
        let mut way = heading(s.dir);
        if c.back { way = (way + 32) % 64; }
        Some(CoachPlan { x: s.x, y: s.y, way, set: self.car_set(id)?, fuel: fuel.into_iter().collect(), train: t.id })
    }
    pub fn coach_ghost_at(&self, x: i32, y: i32) -> Option<u32> { self.s.trains.plans.iter().find(|(_, c)| { let s = Spot { x: c.x, y: c.y, dir: c.dir(), ..Spot::default() }; let (f, side) = along_across(&s, x, y); f.abs() < HALF * T as i64 && side.abs() < T as i64 }).map(|x| *x.0) }
    /// The cars and planned cars that a planning tool would act on in an area of tiles.
    pub fn chosen_coaches(&self, t: Tool, other: bool, a: (i32, i32), b: (i32, i32)) -> (Vec<u32>, Vec<u32>) {
        let r = (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1));
        let (l, rules) = (&self.s.trains, self.decon_rules());
        let stand = |f: &dyn Fn(u32) -> bool| -> Vec<u32> { let mut v: Vec<u32> = self.yard.spots.values().flatten().filter(|s| CoachPlan { x: s.x, y: s.y, way: heading(s.dir), ..CoachPlan::default() }.touches(r) && f(s.id)).map(|s| s.id).collect(); v.sort(); v };
        let planned = || -> Vec<u32> { l.plans.iter().filter(|c| c.1.touches(r)).map(|c| *c.0).collect() };
        match t {
            Tool::Decon if other => (stand(&|i| l.marked.contains(&i)), vec![]),
            Tool::Decon => (stand(&|i| !l.marked.contains(&i) && self.coach(i).map_or(false, |c| rules.takes_car(c.item))), planned().into_iter().filter(|i| rules.takes_car(l.plans[i].set.item) || rules.takes_sort(5)).collect()),
            Tool::Copy | Tool::Cut | Tool::NewPrint => (stand(&|i| !l.marked.contains(&i)), planned()),
            _ => (vec![], vec![]),
        }
    }
    /// The same cars in a print, still where they are in the world.
    pub fn coaches_for(&self, cars: &(Vec<u32>, Vec<u32>)) -> Vec<CoachPlan> { cars.0.iter().filter_map(|i| self.coach_plan(*i)).chain(cars.1.iter().map(|i| self.s.trains.plans[i].clone())).collect() }
    /// Mark cars to be taken away, or with `other` let them be; plans of cars are dropped.
    pub fn mark_coaches(&mut self, cars: &(Vec<u32>, Vec<u32>), other: bool, steps: &mut Vec<Step>) {
        for i in &cars.0 {
            let Some(c) = self.coach_plan(*i) else { continue };
            if other { self.s.trains.marked.remove(i); } else { self.s.trains.marked.insert(*i); }
            steps.push(Step::Coach { id: *i, plan: c, add: other });
        }
        for i in &cars.1 { if let Some(c) = self.s.trains.plans.remove(i) { steps.push(Step::Coach { id: 0, plan: c, add: false }); } }
    }
    fn plan_coach(&mut self, c: CoachPlan) { self.s.trains.last_id += 1; let id = self.s.trains.last_id; self.s.trains.plans.insert(id, c); }
    /// Is there track, or a plan for some, under a planned car?
    fn track_for(&self, c: &CoachPlan) -> bool { let (x, y) = (c.x.div_euclid(T), c.y.div_euclid(T)); (-1..=1).any(|a| (-1..=1).any(|b| !self.s.world.rails_on(x + a, y + b).is_empty() || self.s.player.plans.ghosts_at(x + a, y + b).iter().any(|i| self.p.ents[self.s.player.plans.ghosts[i].p as usize].kind == Kind::Rail))) }
    /// Lay down the cars of a print. One like it that stands there already only takes over the settings.
    pub fn place_coaches(&mut self, pr: &Print, tx: i32, ty: i32, force: u8, steps: &mut Vec<Step>) {
        let mut crews: BTreeMap<u32, u32> = BTreeMap::new();
        let mut off = 0;
        // Interrupts it brings along; those known here by the same name stay as they are.
        for (n, i) in &pr.interrupts { self.s.trains.interrupts.entry(n.clone()).or_insert_with(|| i.clone()); }
        for c in &pr.coaches {
            let mut c = c.moved(tx * T, ty * T);
            if !self.track_for(&c) { off += 1; continue; }
            if let Some(i) = self.coach_under(c.x, c.y) {
                if self.coach(i).map(|x| x.item) == Some(c.set.item) && self.spot_of(i).map_or(false, |s| (s.x - c.x).abs() < T && (s.y - c.y).abs() < T) { self.paste_set(i, &c.set); self.s.trains.marked.remove(&i); } else { off += 1; }
                continue;
            }
            if let Some(i) = self.coach_ghost_at(c.x, c.y) { if force < 2 && self.s.trains.plans[&i].set.item != c.set.item { off += 1; continue; } let old = self.s.trains.plans.remove(&i).unwrap(); steps.push(Step::Coach { id: 0, plan: old, add: false }); }
            c.train = *crews.entry(c.train).or_insert_with(|| { self.s.trains.last_id += 1; self.s.trains.last_id });
            steps.push(Step::Coach { id: 0, plan: c.clone(), add: true });
            self.plan_coach(c);
        }
        if off > 0 { self.say(if off == 1 { "One car found no free track".to_string() } else { format!("{off} cars found no free track") }); }
    }
    /// Undo or redo the planning of a car, or the marking of one that stands.
    pub fn step_coach(&mut self, id: u32, c: &CoachPlan, on: bool) {
        let ghost = self.s.trains.plans.iter().find(|q| q.1.set.item == c.set.item && (q.1.x, q.1.y) == (c.x, c.y)).map(|q| *q.0);
        let real = if self.coach(id).is_some() { Some(id) } else { self.coach_under(c.x, c.y).filter(|i| self.coach(*i).map(|x| x.item) == Some(c.set.item)) };
        match (on, ghost, real) {
            (true, _, Some(i)) => { self.s.trains.marked.remove(&i); }
            (true, None, None) => self.plan_coach(c.clone()),
            (false, Some(g), _) => { self.s.trains.plans.remove(&g); }
            (false, None, Some(i)) => { self.s.trains.marked.insert(i); }
            _ => {}
        }
    }
    /// Drop the plan of a car under a point.
    pub fn unplan_coach(&mut self, x: i32, y: i32) -> bool {
        let Some(i) = self.coach_ghost_at(x, y) else { return false };
        let c = self.s.trains.plans.remove(&i).unwrap();
        self.did("Removed plans", vec![Step::Coach { id: 0, plan: c, add: false }]);
        true
    }

    // ---- carrying them out ----

    /// The track a planned car goes on and how far along it, or None while there is none or something stands there.
    pub fn berth_of(&self, c: &CoachPlan) -> Option<(Vec<Run>, i64, bool)> {
        let q = ((c.x as i64) << 8, (c.y as i64) << 8);
        let (tx, ty) = (c.x.div_euclid(T), c.y.div_euclid(T));
        let ids: BTreeSet<u32> = (-1..=1).flat_map(|a| (-1..=1).map(move |b| (tx + a, ty + b))).flat_map(|(x, y)| self.s.world.rails_on(x, y).to_vec()).collect();
        let mut best: Option<(i64, Vec<Run>, i64, bool)> = None;
        for id in ids {
            let (Some(e), true) = (self.s.world.get(id), self.net.at.contains_key(&id)) else { continue };
            let (d, at) = near(e.dir, e.x, e.y, q);
            if d > 65536i64.pow(2) { continue; }
            for way in self.both_ways((id, false), at) {
                let (way, at) = way;
                if self.net.total(&way) < at + HALF * FX || at < HALF * FX { continue; }
                let s = self.spot_at(&way, at, 0);
                let k = (heading(s.dir) - c.way).rem_euclid(64);
                let (turn, back) = (k.min(64 - k).min((k - 32).abs()), k > 16 && k < 48);
                let miss = ((s.x - c.x) as i64).pow(2) + ((s.y - c.y) as i64).pow(2) + (turn as i64 * 60).pow(2);
                if turn <= 3 && best.as_ref().map_or(true, |b| miss < b.0) { best = Some((miss, way, at, back)); }
            }
        }
        let (_, way, at, back) = best?;
        let s = self.spot_at(&way, at, 0);
        (!self.car_hits(&s)).then_some((way, at, back))
    }
    /// Put a planned car on the track, coupled to what stands right before and behind it.
    fn raise_coach(&mut self, k: u32) -> bool {
        self.refresh();
        let Some((way, at, back)) = self.s.trains.plans.get(&k).and_then(|c| self.berth_of(c)) else { return false };
        let c = self.s.trains.plans[&k].clone();
        let mut car = self.new_car(c.set.item);
        car.back = back;
        let id = car.id;
        let t = self.new_train(vec![car], way, at - HALF * FX);
        self.trim_train(t);
        self.fill_coach_ghost(k, id);
        while self.join_up(t, FX * 3 / 2) {}
        true
    }
    /// A car just built takes over what was planned for it.
    pub fn fill_coach_ghost(&mut self, k: u32, car: u32) {
        let Some(c) = self.s.trains.plans.remove(&k) else { return };
        self.give_set(car, &c.set);
        let Some((t, i)) = self.car_at(car).map(|x| (x.0.id, x.1)) else { return };
        let t = self.train_mut(t).unwrap();
        if t.plan == Plan::default() { t.plan = c.set.plan; t.group = c.set.group; }
        t.cars[i].crew = c.train; t.cars[i].want = c.fuel;
    }
    /// Fuel that a car from a plan still lacks.
    pub fn coach_lacks(&self, c: &Car) -> Option<(Id, u32)> { c.want.iter().find_map(|(i, n)| { let have: u32 = c.fuel.iter().filter(|s| s.n > 0 && s.item == *i).map(|s| s.n).sum(); (have < *n).then(|| (*i, (n - have).min(self.car_room(c, *i, true)))) }).filter(|x| x.1 > 0) }
    /// A planned train that is complete and has its fuel sets out by itself, if it has a schedule.
    pub fn crews_tick(&mut self) {
        let tr = &mut self.s.trains;
        if !tr.marked.is_empty() { let there: BTreeSet<u32> = tr.list.iter().flat_map(|t| &t.cars).map(|c| c.id).collect(); tr.marked.retain(|i| there.contains(i)); }
        let ids: Vec<u32> = self.s.trains.list.iter().filter(|t| t.cars.iter().any(|c| c.crew != 0 || !c.want.is_empty())).map(|t| t.id).collect();
        for id in ids {
            let t = self.train(id).unwrap();
            let waits = t.cars.iter().any(|c| self.coach_lacks(c).is_some() || self.s.trains.plans.values().any(|p| p.train == c.crew));
            if waits && !t.auto { continue; }
            let go = !t.auto && !t.plan.orders.is_empty() && t.cars.iter().any(|c| c.crew != 0);
            for c in &mut self.train_mut(id).unwrap().cars { c.crew = 0; c.want.clear(); }
            if go { self.set_auto(id, true); }
        }
    }
    /// Where work on a car is done, for the numbers of tasks that are about cars; the outer None is for all others.
    pub fn coach_task(&self, t: Task) -> Option<Option<(i32, i32)>> {
        let stands = |i: u32| self.spot_of(i).filter(|_| self.car_at(i).map_or(false, |t| t.0.speed == 0)).map(|s| (s.x, s.y));
        Some(match t {
            Task::Build(k) if is_coach(k) => self.s.trains.plans.get(&(k ^ COACH)).map(|c| (c.x, c.y)),
            Task::Remove(k) if is_coach(k) => stands(k ^ COACH).filter(|_| self.s.trains.marked.contains(&(k ^ COACH))),
            Task::Fill(k) if is_coach(k) => stands(k ^ COACH).filter(|_| self.coach(k ^ COACH).map_or(false, |c| self.coach_lacks(c).is_some())),
            _ => return None,
        })
    }
    /// All such work there is to do just now, with what it takes.
    pub fn coach_jobs(&self) -> Vec<(Task, Option<(Id, u32)>)> {
        let tr = &self.s.trains;
        if tr.plans.is_empty() && tr.marked.is_empty() && !tr.list.iter().any(|t| t.cars.iter().any(|c| !c.want.is_empty())) { return vec![]; }
        let most = self.robot_cargo();
        let mut v: Vec<(Task, Option<(Id, u32)>)> = tr.marked.iter().map(|i| Task::Remove(i | COACH)).filter(|t| self.coach_task(*t).flatten().is_some()).map(|t| (t, None)).collect();
        v.extend(tr.plans.iter().filter(|c| self.berth_of(c.1).is_some()).map(|(k, c)| (Task::Build(k | COACH), Some((c.set.item, 1)))));
        v.extend(tr.list.iter().filter(|t| t.speed == 0).flat_map(|t| &t.cars).filter(|c| !c.want.is_empty() && !tr.marked.contains(&c.id)).filter_map(|c| self.coach_lacks(c).map(|(i, n)| (Task::Fill(c.id | COACH), Some((i, n.min(most)))))));
        v
    }
    /// What a robot that takes a car away would carry off next.
    pub fn coach_yields(&self, id: u32) -> Option<Id> { self.coach(id ^ COACH).map(|c| c.slots.iter().find(|s| s.n > 0).map_or(c.item, |s| s.item)) }
    /// A robot does its work on a car. None if the task is about something else, or else whether it is done.
    pub fn work_coach(&mut self, r: &mut Robot, t: Task) -> Option<bool> {
        self.coach_task(t)?;
        let p = self.p.clone();
        match t {
            Task::Build(k) => {
                let k = k ^ COACH;
                let item = self.s.trains.plans.get(&k)?.set.item;
                if r.load.first().map(|s| s.item) != Some(item) || !self.raise_coach(k) { return Some(true); }
                r.load.clear();
                let name = p.items[item as usize].id.clone();
                *self.s.stats.built.entry(name.clone()).or_insert(0) += 1;
                self.first(format!("built:{name}"));
            }
            Task::Remove(k) => {
                let k = k ^ COACH;
                // What it carries goes first, a load at a time.
                let most = self.robot_cargo();
                let load = |c: &mut Car| c.slots.iter_mut().find(|s| s.n > 0).map(|s| { let n = s.n.min(most); let out = Stack::new(s.item, n); s.n -= n; out });
                if let Some(s) = self.coach_mut(k).and_then(load) { r.load.push(s); return Some(true); }
                let c = self.take_car(k)?;
                for (i, n) in self.coach_contents(&c) { match r.load.iter_mut().find(|s| s.item == i) { Some(s) => s.n += n, None => r.load.push(Stack::new(i, n)) } }
            }
            Task::Fill(k) => { let s = r.load.first().copied()?; r.load[0].n -= self.load_coach(k ^ COACH, s.item, s.n, true); r.load.retain(|s| s.n > 0); }
            _ => {}
        }
        Some(true)
    }

    // ---- copying ----

    pub fn car_set(&self, id: u32) -> Option<CarSet> {
        let (t, k) = self.car_at(id)?;
        let c = &t.cars[k];
        let loco = car_kind(&self.p, c.item) == Some(CarKind::Loco);
        Some(CarSet { item: c.item, color: c.color, painted: c.painted, sieve: c.sieve.clone(), limit: c.limit, held: c.held, plan: if loco { t.plan.clone() } else { Plan::default() }, group: t.group.clone().filter(|_| loco) })
    }
    /// Shift+right-click on a car copies what is set on it, Shift+left-click gives it to another of its kind.
    pub fn copy_coach(&mut self, right: bool, afar: bool) -> bool {
        if self.car_in_hand().is_some() || (!right && self.ghost().is_some()) { return false; }
        let Some(id) = self.coach_under(self.s.player.aim.0, self.s.player.aim.1) else { return false };
        if right { self.s.trains.copied = self.car_set(id); self.say("Settings copied"); return true; }
        let Some(s) = self.s.trains.copied.clone() else { return true };
        let p = self.p.clone();
        let (kind, item) = (|i| car_kind(&p, i), self.coach(id).unwrap().item);
        if kind(item) != kind(s.item) { self.say("Those settings are for another kind of car"); return true; }
        if !afar && !self.car_near(id) { self.say("Too far away to reach"); return true; }
        self.paste_set(id, &s);
        self.say("Settings pasted");
        true
    }
    fn paste_set(&mut self, id: u32, s: &CarSet) {
        self.give_set(id, s);
        if self.coach(id).map_or(false, |c| car_kind(&self.p, c.item) == Some(CarKind::Loco)) {
            let t = self.car_at(id).unwrap().0.id;
            // Out of its old group first, so that the others there keep their orders.
            self.join_group(t, None);
            self.edit_plan(t, |p| *p = s.plan.clone());
            if s.group.is_some() { self.join_group(t, s.group.clone()); }
        }
    }
    /// Everything but the schedule.
    pub fn give_set(&mut self, id: u32, s: &CarSet) {
        let Some(c) = self.coach_mut(id) else { return };
        (c.color, c.painted, c.held) = (s.color, s.painted, s.held);
        if !c.sieve.is_empty() { c.limit = s.limit; for (k, f) in c.sieve.iter_mut().enumerate() { *f = s.sieve.get(k).copied().flatten(); } }
    }
}
