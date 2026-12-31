//! Vehicles in the planners: ghosts of them in the world and in blueprints, marks to take them away, the settings that are
//! copied from one to another, and what robots do about all of it.
use crate::personal::{Ask, Section};
use crate::plans::*;
use crate::proto::*;
use crate::robots::*;
use crate::sim::Game;
use crate::vehicles::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// What is set on a vehicle: slots kept for one item, the red limit, its requests, colour and name, and the equipment in its grid.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Trim {
    pub only: BTreeMap<u16, Id>, pub limit: Option<u16>,
    pub asks: Vec<Section>, pub quiet: bool, pub rid: bool,
    pub color: u8, pub name: String, pub auto: Option<[bool; 2]>, pub gear: Vec<(Id, u8, u8)>,
}
/// A vehicle as part of a plan: where its middle is, in 1/256 tiles from the plan's corner or in the world.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct CarPlan { pub item: Id, pub x: i32, pub y: i32, pub heading: i32, #[serde(default)] pub trim: Trim }
/// What can be undone about vehicles.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum CarStep { Add(CarPlan), Del(CarPlan), Set { id: u32, from: Trim, to: Trim } }

impl CarPlan {
    pub fn moved(&self, tx: i32, ty: i32) -> CarPlan { CarPlan { x: self.x + tx * T, y: self.y + ty * T, ..self.clone() } }
    pub fn tile(&self) -> (i32, i32) { (self.x.div_euclid(T), self.y.div_euclid(T)) }
}
impl Trim {
    pub fn of(c: &Car) -> Trim {
        Trim { only: c.kept.clone(), limit: c.limit, asks: if c.logi.sections.iter().any(|s| !s.asks.is_empty() || !s.name.is_empty()) { c.logi.sections.clone() } else { vec![] }, quiet: !c.logi.on, rid: c.logi.rid, color: c.color, name: c.name.clone(), auto: (c.auto != [false, true]).then_some(c.auto), gear: c.grid.gear.iter().map(|g| (g.id, g.x, g.y)).collect() }
    }
}
/// Turn the vehicles of a print a quarter clockwise; `h` is its height in tiles before.
pub fn turn_cars(l: &mut [CarPlan], h: i32) { for c in l { (c.x, c.y) = (h * T - c.y, c.x); c.heading = (c.heading + 16384) & 65535; } }
pub fn flip_cars(l: &mut [CarPlan], w: i32, h: i32, vertical: bool) { for c in l { if vertical { c.y = h * T - c.y; c.heading = (32768 - c.heading) & 65535; } else { c.x = w * T - c.x; c.heading = -c.heading & 65535; } } }
/// How many of each vehicle there are.
pub fn count_cars(l: &[CarPlan]) -> Vec<(Id, u32)> { let mut m: BTreeMap<Id, u32> = BTreeMap::new(); for c in l { *m.entry(c.item).or_insert(0) += 1; } m.into_iter().collect() }

impl Game {
    fn car_plan(&self, c: &Car) -> CarPlan { CarPlan { item: c.item, x: c.x, y: c.y, heading: c.heading, trim: Trim::of(c) } }
    /// The vehicle in the hand, or the one a ghost in the hand is of.
    pub fn car_held(&self) -> Option<Id> { let i = match self.s.player.tool { Tool::Ghost(i) => i, Tool::None => self.s.player.hand.get()?, _ => return None }; self.make(i).map(|_| i) }
    /// The ghost of a vehicle near a point.
    pub fn car_ghost_at(&self, x: i32, y: i32, item: Option<Id>) -> Option<u32> {
        self.s.garage.ghosts.iter().filter(|(_, g)| item.map_or(true, |i| i == g.item)).map(|(id, g)| { let dy = (g.y - y).abs(); ((g.x - x).abs().max(if self.make(g.item) == Some(Make::Spider) { dy.min((g.y - y - 9 * T / 8).abs()) } else { dy }), *id) }).filter(|k| k.0 <= T).min().map(|k| k.1)
    }

    // ---- choosing and marking ----

    /// The vehicles and ghosts of them that a planning tool would act on in an area of tiles.
    pub fn chosen_cars(&self, t: Tool, other: bool, a: (i32, i32), b: (i32, i32)) -> (Vec<u32>, Vec<u32>) {
        let g = &self.s.garage;
        if g.cars.is_empty() && g.ghosts.is_empty() || matches!(t, Tool::Upgrade | Tool::Downgrade) { return (vec![], vec![]); }
        let within = |x: i32, y: i32| { let (x, y) = (x.div_euclid(T), y.div_euclid(T)); x >= a.0.min(b.0) && x <= a.0.max(b.0) && y >= a.1.min(b.1) && y <= a.1.max(b.1) };
        let ok = |i: Id| t != Tool::Decon || self.decon_rules().takes_car(i);
        // To let go of a mark no filter counts.
        if t == Tool::Decon && other { return (g.cars.iter().filter(|c| within(c.x, c.y) && g.marked.contains(&c.id)).map(|c| c.id).collect(), vec![]); }
        (g.cars.iter().filter(|c| within(c.x, c.y) && ok(c.item) && !g.marked.contains(&c.id)).map(|c| c.id).collect(), g.ghosts.iter().filter(|(_, c)| within(c.x, c.y) && (ok(c.item) || self.decon_rules().takes_sort(5))).map(|c| *c.0).collect())
    }
    /// Mark vehicles to be taken away and drop their ghosts, or with `other` let them stay.
    pub fn mark_cars(&mut self, cars: &[u32], ghosts: &[u32], other: bool, steps: &mut Vec<Step>) {
        for id in cars {
            let Some(p) = self.car(*id).map(|c| self.car_plan(c)) else { continue };
            if other { self.s.garage.marked.remove(id); steps.push(Step::Car(CarStep::Add(p))); } else if self.s.garage.marked.insert(*id) { steps.push(Step::Car(CarStep::Del(p))); }
        }
        for id in ghosts { if let Some(p) = self.s.garage.ghosts.remove(id) { steps.push(Step::Car(CarStep::Del(p))); } }
    }
    /// The plans of what was chosen, for a print.
    pub fn plans_of(&self, cars: &[u32], ghosts: &[u32]) -> Vec<CarPlan> { cars.iter().filter_map(|i| self.car(*i)).map(|c| self.car_plan(c)).chain(ghosts.iter().map(|i| self.s.garage.ghosts[i].clone())).collect() }

    // ---- ghosts ----

    /// The vehicle that stands where one is planned.
    fn car_there(&self, g: &CarPlan) -> Option<u32> { self.s.garage.cars.iter().filter(|c| c.item == g.item && (c.x - g.x).abs().max((c.y - g.y).abs()) <= T).min_by_key(|c| ((c.x - g.x).abs().max((c.y - g.y).abs()), c.id)).map(|c| c.id) }
    /// How a planned vehicle fits where it is meant to go.
    pub fn fit_car(&self, g: &CarPlan) -> Fit {
        if self.car_there(g).map_or(false, |id| !self.s.garage.marked.contains(&id)) { return Fit::Same; }
        let (x, y) = g.tile();
        if World::ix(x, y).is_none() || !self.s.world.is_charted(x, y) { return Fit::Blocked; }
        let make = self.make(g.item).unwrap();
        if make == Make::Spider { return if self.footing(g.x, g.y) { Fit::Free } else { Fit::Blocked }; }
        let mut fit = Fit::Free;
        for h in self.hits(g.x, g.y, g.heading, make, 0) { match h {
            Hit::Unit(_) => {}
            Hit::Ent(id) if self.s.player.plans.decon.contains_key(&id) => {}
            Hit::Ent(id) if self.s.world.get(id).map_or(false, |e| self.clears(self.p.ents[e.p as usize].kind)) => fit = Fit::Wild,
            _ => return Fit::Blocked,
        } }
        fit
    }
    /// Whether a planned vehicle can be set down now: what was marked has gone.
    fn car_ready(&self, g: &CarPlan) -> bool { self.fit_car(g) == Fit::Free && (self.make(g.item) == Some(Make::Spider) || !self.hits(g.x, g.y, g.heading, self.make(g.item).unwrap(), 0).iter().any(|h| matches!(h, Hit::Ent(_)))) }
    fn add_car_ghost(&mut self, g: CarPlan) {
        // One ghost of a kind to a place.
        if let Some(id) = self.car_ghost_at(g.x, g.y, Some(g.item)) { self.s.garage.ghosts.remove(&id); }
        self.s.garage.last_ghost += 1;
        let id = self.s.garage.last_ghost;
        self.s.garage.ghosts.insert(id, g);
    }
    /// Lay the vehicles of a print down; they are in the world's measure already. `force` as for buildings.
    pub fn place_car_plans(&mut self, list: Vec<CarPlan>, force: u8, steps: &mut Vec<Step>) {
        for g in list {
            let f = self.fit_car(&g);
            match f {
                Fit::Same => if g.trim != Trim::default() { let id = self.car_there(&g).unwrap(); self.trim_car(id, &g.trim, true, steps); }
                Fit::Blocked if force < 2 => {}
                _ => {
                    if f != Fit::Free { let make = self.make(g.item).unwrap(); if make != Make::Spider { for h in self.hits(g.x, g.y, g.heading, make, 0) { match h {
                        Hit::Ent(id) => if self.mark(id) { let e = self.s.world.get(id).unwrap(); if !wild(self.p.ents[e.p as usize].kind) { steps.push(Step::Del(self.as_ghost(e))); } },
                        Hit::Car(id) => self.mark_cars(&[id], &[], false, steps),
                        _ => {}
                    } } } }
                    self.add_car_ghost(g.clone());
                    steps.push(Step::Car(CarStep::Add(g)));
                }
            }
        }
    }
    /// Plan the vehicle in the hand at the pointer, as a ghost.
    pub fn plan_car(&mut self, force: u8) {
        let Some(item) = self.car_held().map(|i| self.p.base_of(i)) else { return };
        let (x, y) = self.s.player.aim;
        let g = CarPlan { item, x, y, heading: if self.make(item) == Some(Make::Spider) { 0 } else { self.car_dir() }, trim: Trim::default() };
        match self.fit_car(&g) { Fit::Same => return self.say("One stands there already"), Fit::Blocked if force < 2 => return self.say("Something is in the way"), Fit::Wild if force == 0 => return self.say("Something is in the way. Hold Shift to build around it"), _ => {} }
        let mut steps = vec![];
        self.place_car_plans(vec![g], force, &mut steps);
        let n = self.p.items[item as usize].name.to_lowercase();
        self.did(&format!("Planned {n}"), steps);
    }
    /// Take back the ghost of a vehicle under the pointer. True if there was one.
    pub fn unplan_car(&mut self) -> bool {
        let (x, y) = self.s.player.aim;
        let Some(id) = self.car_ghost_at(x, y, None) else { return false };
        let g = self.s.garage.ghosts.remove(&id).unwrap();
        self.did("Removed plans", vec![Step::Car(CarStep::Del(g))]);
        true
    }
    /// A new vehicle takes over from the ghost it was set down on. By hand, equipment comes out of the inventory.
    pub fn fill_car_ghost(&mut self, car: u32, ghost: u32, by_hand: bool) { if let Some(g) = self.s.garage.ghosts.remove(&ghost) { if g.trim != Trim::default() { self.trim_car(car, &g.trim, true, &mut vec![]); } if by_hand { self.fit_from_hand(car); } } }
    /// What a destroyed vehicle leaves for robots to build again.
    pub fn car_remains(&mut self, c: &Car) { if self.s.robots.leaves && !self.s.garage.marked.contains(&c.id) { let g = self.car_plan(c); self.add_car_ghost(g); } }
    /// Undo or redo one step.
    pub fn car_step(&mut self, s: &CarStep, forward: bool) {
        match (s, forward) {
            (CarStep::Add(g), true) | (CarStep::Del(g), false) => match self.car_there(g) { Some(id) => { self.s.garage.marked.remove(&id); } None => self.add_car_ghost(g.clone()) },
            (CarStep::Add(g), false) | (CarStep::Del(g), true) => match self.car_ghost_at(g.x, g.y, Some(g.item)) { Some(id) => { self.s.garage.ghosts.remove(&id); } None => if let Some(id) = self.car_there(g) { self.s.garage.marked.insert(id); } },
            (CarStep::Set { id, from, to }, f) => { let t = if f { to } else { from }.clone(); self.set_trim(*id, &t, true); }
        }
    }

    // ---- settings ----

    /// Settings as far as a vehicle can have them. With `whole` its name too.
    fn set_trim(&mut self, id: u32, t: &Trim, whole: bool) {
        let Some(make) = self.car(id).and_then(|c| self.make(c.item)) else { return };
        let known = self.groups();
        let c = self.car_mut(id).unwrap();
        c.kept = t.only.iter().filter(|k| (*k.0 as usize) < c.trunk.len()).map(|k| (*k.0, *k.1)).collect();
        if make != Make::Spider { c.limit = t.limit; }
        if make != Make::Car {
            c.logi.sections = if t.asks.is_empty() { vec![Section::new()] } else { t.asks.clone() };
            // A group that exists already keeps what it holds.
            for s in &mut c.logi.sections { if let Some(a) = known.get(&s.name).filter(|_| !s.name.is_empty()) { s.asks = a.clone(); } }
            c.logi.on = !t.quiet; c.logi.rid = t.rid;
        }
        if make == Make::Spider { c.color = t.color; c.auto = t.auto.unwrap_or([false, true]); }
        if whole { c.name = t.name.clone(); }
    }
    /// Give a vehicle settings and note what changed. The equipment it lacks is asked for.
    pub fn trim_car(&mut self, id: u32, t: &Trim, whole: bool, steps: &mut Vec<Step>) {
        let Some(from) = self.car(id).map(Trim::of) else { return };
        self.set_trim(id, t, whole);
        let to = Trim::of(self.car(id).unwrap());
        if from != to { steps.push(Step::Car(CarStep::Set { id, from, to })); }
        let c = self.car(id).unwrap();
        if c.grid.w > 0 && !t.gear.is_empty() { self.s.garage.gaps.insert(id, t.gear.clone()); if self.gear_wanted(id).is_empty() { self.s.garage.gaps.remove(&id); } }
    }
    /// Remember the settings of the vehicle under the pointer.
    pub fn copy_car(&mut self, id: u32) { if let Some(c) = self.car(id) { let g = self.car_plan(c); self.s.garage.copied = Some(g); self.say("Settings copied"); } }
    /// Put the copied settings on a vehicle, or on the ghost of one.
    pub fn paste_car(&mut self, id: u32) {
        let Some(g) = self.s.garage.copied.clone() else { self.say("No settings of a vehicle copied yet"); return };
        let (was, now) = (self.make(g.item).unwrap(), self.make(self.car(id).unwrap().item).unwrap());
        // What the one it was copied from cannot have stays as it is.
        let mut t = Trim::of(self.car(id).unwrap());
        let gear = std::mem::take(&mut t.gear); let _ = gear;
        t.only = g.trim.only.clone();
        if was != Make::Spider { t.limit = g.trim.limit; }
        if was != Make::Car { t.asks = g.trim.asks.clone(); t.quiet = g.trim.quiet; t.rid = g.trim.rid; t.gear = g.trim.gear.clone(); }
        if was == now && was == Make::Spider { t.color = g.trim.color; t.auto = g.trim.auto; }
        let mut steps = vec![];
        self.trim_car(id, &t, false, &mut steps);
        self.say("Settings pasted");
        self.fit_from_hand(id);
        if !steps.is_empty() { self.did("Pasted settings", steps); }
    }
    pub fn paste_car_ghost(&mut self, id: u32) {
        let (Some(from), Some(g)) = (self.s.garage.copied.clone(), self.s.garage.ghosts.get_mut(&id)) else { return };
        g.trim = Trim { name: g.trim.name.clone(), ..from.trim };
        self.say("Settings pasted");
    }

    // ---- equipment that is still to come ----

    /// The pieces a vehicle waits for that would still fit.
    pub fn gear_wanted(&self, id: u32) -> Vec<(Id, u8, u8)> {
        let (Some(l), Some(c)) = (self.s.garage.gaps.get(&id), self.car(id)) else { return vec![] };
        l.iter().filter(|(i, x, y)| self.p.items[*i as usize].equip.is_some() && c.grid.fits(&self.p, *i, *x as i32, *y as i32)).copied().collect()
    }
    /// Put in one piece a vehicle waits for.
    fn put_gear(&mut self, id: u32, item: Id) -> bool {
        let Some((i, x, y)) = self.gear_wanted(id).into_iter().find(|k| k.0 == item) else { return false };
        self.car_mut(id).unwrap().grid.put(i, x as i32, y as i32);
        if self.gear_wanted(id).is_empty() { self.s.garage.gaps.remove(&id); }
        true
    }
    /// Fit a vehicle out with what the player carries, and say what is missing.
    fn fit_from_hand(&mut self, id: u32) {
        if self.car_in_reach(id) { for (i, _, _) in self.gear_wanted(id) { if self.s.player.take(i, 1) == 1 && !self.put_gear(id, i) { let p = self.p.clone(); self.s.player.add(&p, i, 1); } } }
        let left: Vec<Id> = self.gear_wanted(id).iter().map(|k| k.0).collect();
        if !left.is_empty() { let t = self.modules_text(&left); self.say(format!("Missing equipment: {t}")); }
    }

    // ---- robots ----

    /// Everything about vehicles that construction robots can do: the task, what it takes, how many flights or pieces, and where.
    pub fn car_jobs(&self) -> Vec<(Task, Option<Id>, u32, (i32, i32))> {
        let g = &self.s.garage;
        let mut v = vec![];
        let cargo = self.robot_cargo();
        for id in &g.marked { if let Some(c) = self.car(*id) { if g.riding != Some(*id) && g.pilot != Some(*id) { let n: u32 = c.trunk.iter().chain(&c.logi.trash).filter(|s| s.n > 0).map(|s| s.n.div_ceil(cargo)).sum(); v.push((Task::Remove(*id | CAR), None, n.max(1), c.at())); } } }
        for (id, c) in &g.ghosts { if self.car_ready(c) { v.push((Task::Build(*id | CAR), Some(c.item), 1, (c.x, c.y))); } }
        for id in g.gaps.keys() { if let Some(c) = self.car(*id).filter(|_| !g.marked.contains(id)) { let l = self.gear_wanted(*id); if let Some(k) = l.first() { v.push((Task::Fill(*id | CAR), Some(k.0), l.iter().filter(|o| o.0 == k.0).count() as u32, c.at())); } } }
        v
    }
    /// The item to build a planned vehicle from: one that has the planned equipment in it, a plain one, or any.
    pub fn car_for(&self, ghost: u32, has: &dyn Fn(Id) -> bool) -> Option<Id> {
        let g = self.s.garage.ghosts.get(&ghost)?;
        let gear = |i: Id| self.s.garage.kept.get(&i).map_or(vec![], |k| k.grid.gear.iter().map(|g| (g.id, g.x, g.y)).collect::<Vec<_>>());
        let mut l: Vec<Id> = std::iter::once(g.item).chain(self.s.garage.kept.keys().copied().filter(|i| self.p.base_of(*i) == g.item)).filter(|i| has(*i)).collect();
        l.sort_by_key(|i| (gear(*i) != g.trim.gear, *i != g.item, *i));
        l.first().copied()
    }
    /// Where a task about a vehicle is done, if it still needs doing.
    pub fn car_spot(&self, t: Task) -> Option<(i32, i32)> {
        let g = &self.s.garage;
        let (x, y) = match t {
            Task::Build(k) => g.ghosts.get(&(k ^ CAR)).map(|c| (c.x, c.y))?,
            Task::Remove(k) => { let id = k ^ CAR; if !g.marked.contains(&id) || g.riding == Some(id) || g.pilot == Some(id) { return None; } self.car(id)?.at() }
            Task::Fill(k) => { if self.gear_wanted(k ^ CAR).is_empty() { return None; } self.car(k ^ CAR)?.at() }
            _ => return None,
        };
        Some((x * (65536 / T), y * (65536 / T)))
    }
    /// What a robot carries off first.
    pub fn car_first(&self, id: u32) -> Option<Id> { let c = self.car(id)?; Some(c.trunk.iter().chain(&c.logi.trash).find(|s| s.n > 0).map_or(c.item, |s| s.item)) }
    /// Do what a robot came to a vehicle for.
    pub fn car_work(&mut self, r: &mut Robot, t: Task) {
        match t {
            Task::Build(k) => {
                let k = k ^ CAR;
                let Some(g) = self.s.garage.ghosts.get(&k).cloned() else { return };
                let Some(s) = r.load.first().copied().filter(|s| self.p.base_of(s.item) == g.item) else { return };
                if !self.car_ready(&g) { return; }
                r.load.clear();
                let id = self.add_car(s.item, g.x, g.y, g.heading);
                self.car_mut(id).unwrap().harm = s.hurt as i64;
                self.fill_car_ghost(id, k, false);
                self.car_built(g.item);
            }
            Task::Fill(k) => { let id = k ^ CAR; while r.load.first().map_or(false, |s| s.n > 0) && self.put_gear(id, r.load[0].item) { r.load[0].n -= 1; } r.load.retain(|s| s.n > 0); }
            Task::Remove(k) => {
                let id = k ^ CAR;
                let most = self.robot_cargo();
                let Some(c) = self.car_mut(id) else { return };
                if let Some(s) = c.trunk.iter_mut().chain(&mut c.logi.trash).find(|s| s.n > 0) { let k = s.n.min(most); r.load.push(s.some(k)); s.n -= k; return; }
                let l = self.take_apart(id);
                r.load.extend(l);
            }
            _ => {}
        }
    }

    // ---- strings ----

    /// A planned vehicle as the real game writes it.
    pub fn car_json(&self, c: &CarPlan, k: usize) -> Value {
        let name = |i: Id| self.p.items[i as usize].id.clone();
        let t = &c.trim;
        let mut v = json!({ "entity_number": k, "name": name(c.item), "position": { "x": c.x as f64 / T as f64, "y": c.y as f64 / T as f64 }, "orientation": c.heading as f64 / 65536.0 });
        if !t.only.is_empty() || t.limit.is_some() {
            v["trunk_inventory"] = json!({ "filters": t.only.iter().map(|(i, n)| json!({ "index": i + 1, "name": name(*n) })).collect::<Vec<_>>() });
            if let Some(n) = t.limit { v["trunk_inventory"]["bar"] = json!(n); }
        }
        if !t.asks.is_empty() || t.quiet || t.rid {
            let list: Vec<Value> = t.asks.iter().enumerate().map(|(n, s)| { let mut q = json!({ "index": n + 1, "filters": s.asks.iter().enumerate().map(|(n, a)| { let mut q = json!({ "index": n + 1, "name": name(a.item), "count": a.min }); if let Some(m) = a.max { q["max_count"] = json!(m); } q }).collect::<Vec<_>>() }); if !s.name.is_empty() { q["group"] = json!(s.name); } if !s.on { q["active"] = json!(false); } if s.times != 1000 { q["multiplier"] = json!(s.times as f64 / 1000.0); } q }).collect();
            v["request_filters"] = json!({ "sections": list, "enabled": !t.quiet, "trash_not_requested": t.rid });
        }
        if !t.gear.is_empty() { v["grid"] = json!(t.gear.iter().map(|(i, x, y)| json!({ "equipment": { "name": name(*i) }, "position": { "x": x, "y": y } })).collect::<Vec<_>>()); }
        if !t.name.is_empty() { v["label"] = json!(t.name); }
        if let Some(a) = t.auto { v["automatic_targeting_parameters"] = json!({ "auto_target_with_gunner": a[0], "auto_target_without_gunner": a[1] }); }
        if t.color > 0 { v["millwright-color"] = json!(t.color); }
        v
    }
    /// Read one, if this entity of a string is a vehicle.
    pub fn car_from(&self, e: &Value) -> Option<CarPlan> {
        let item = |v: &Value| v.as_str().and_then(|n| self.p.find_item(n));
        let i = item(&e["name"]).filter(|i| self.make(*i).is_some())?;
        let at = |v: &Value| (v.as_f64().unwrap_or(0.0).clamp(-100_000.0, 100_000.0) * T as f64).round() as i32;
        let small = |v: &Value| v.as_u64().unwrap_or(0).min(65535);
        let req = &e["request_filters"];
        let asks = req["sections"].as_array().into_iter().flatten().take(100).map(|s| Section { name: s["group"].as_str().unwrap_or("").chars().take(60).collect(), on: s["active"].as_bool() != Some(false), times: s["multiplier"].as_f64().map_or(1000, |n| (n * 1000.0).round().clamp(-1e9, 1e9) as i32), asks: s["filters"].as_array().into_iter().flatten().filter_map(|f| Some(Ask { item: item(&f["name"])?, min: f["count"].as_u64().unwrap_or(0).min(1_000_000) as u32, max: f["max_count"].as_u64().map(|n| n.min(1_000_000) as u32) })).take(100).collect() }).collect();
        let auto = &e["automatic_targeting_parameters"];
        Some(CarPlan { item: i, x: at(&e["position"]["x"]), y: at(&e["position"]["y"]), heading: (e["orientation"].as_f64().unwrap_or(0.0).clamp(-8.0, 8.0) * 65536.0).round() as i32 & 65535, trim: Trim {
            only: e["trunk_inventory"]["filters"].as_array().into_iter().flatten().filter_map(|f| Some((small(&f["index"]).checked_sub(1)? as u16, item(&f["name"])?))).filter(|f| f.0 < 200).collect(),
            limit: e["trunk_inventory"]["bar"].as_u64().map(|n| n.min(1000) as u16), asks, quiet: req["enabled"].as_bool() == Some(false), rid: req["trash_not_requested"].as_bool() == Some(true),
            color: small(&e["millwright-color"]).min(7) as u8, name: e["label"].as_str().unwrap_or("").chars().take(60).collect(),
            auto: auto.is_object().then(|| [auto["auto_target_with_gunner"].as_bool() == Some(true), auto["auto_target_without_gunner"].as_bool() == Some(true)]),
            gear: e["grid"].as_array().into_iter().flatten().filter_map(|k| Some((item(&k["equipment"]["name"]).filter(|i| self.p.items[*i as usize].equip.is_some())?, small(&k["position"]["x"]).min(255) as u8, small(&k["position"]["y"]).min(255) as u8))).take(100).collect(),
        } })
    }
}
