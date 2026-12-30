//! Trains that run by themselves: stops, signals, schedules and finding the way.
use crate::circuits::*;
use crate::proto::*;
use crate::rails::*;
use crate::sim::Game;
use crate::trains::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap};

/// What a train is doing.
#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub enum Doing { #[default] Idle, Going, /** Waiting at a signal. */ Signal, /** At a station. */ Stop, NoPath, /** Every stop it could go to is full or switched off. */ Full, NoOrders, NoFuel }

/// One condition of leaving a stop, or of an interrupt.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum What {
    /// Seconds since it arrived, and since anything was last loaded or unloaded.
    Time(u32), Idle(u32), Full, Empty, Cargo, Items(Cond), Fluid(Cond), FullFuel, AnyFuel(Cond), AllFuel(Cond), Rider, NoRider, StopFull(String), StopFree(String), Circuit(Cond),
    /// Only for interrupts: which station it is leaving, and that it cannot go on.
    At(String), NotAt(String), Stuck,
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Term { /** Begins a new group: it and the terms after it, up to the next of these, must all hold. */ pub or: bool, pub what: What }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Place { /** All stops of this name. */ Named(String), /** Anywhere on the track. */ Spot(Joint) }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Order { pub to: Place, pub waits: Vec<Term> }
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Plan { pub orders: Vec<Order>, /** Interrupts by name, the most urgent first. */ pub interrupts: Vec<String> }
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Interrupt { pub when: Vec<Term>, pub orders: Vec<Order>, /** It may also break into another interrupt. */ pub inside: bool }

/// The settings of a train stop.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Halt { pub name: String, /** How many trains may be on their way to it or in it. */ pub limit: Option<u32>, pub priority: u8, pub color: Option<[u8; 3]> }
impl Halt {
    /// A name nobody had to think of.
    pub fn fresh(n: u32) -> Halt {
        const A: [&str; 40] = ["Alder", "Amber", "Ash", "Birch", "Bramble", "Bridge", "Brook", "Cedar", "Clay", "Copper", "Crane", "Dale", "Elm", "Fern", "Field", "Flint", "Fox", "Glen", "Grey", "Harbor", "Hazel", "Heather", "Heron", "Iron", "Juniper", "Kestrel", "Lime", "Maple", "Marsh", "Mill", "Moss", "North", "Oak", "Otter", "Pine", "Quarry", "Rowan", "South", "Thorn", "Willow"];
        const B: [&str; 24] = ["bank", "borough", "bridge", "by", "combe", "cross", "dale", "end", "field", "ford", "gate", "ham", "haven", "hill", "hollow", "hurst", "lea", "mere", "mouth", "ridge", "stead", "ton", "well", "wick"];
        Halt { name: format!("{}{}", A[(n % 40) as usize], B[(n / 40 % 24) as usize]), limit: None, priority: 50, color: None }
    }
}

/// Lights of a signal.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Light { Green, Yellow, Red, /** Some ways on from a chain signal are open, others not. */ Blue, /** It does nothing where it stands. */ Broken }
/// Lights of a stop.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lamps { /** Both lit: nothing there. */ Free, /** By turns: a train is on its way. */ Coming, /** Together: a train stands there. */ Here, /** Switched off. */ Closed, /** Not by a track. */ Broken }

/// Distances in searches are in 1/256 tiles.
const ONE: i64 = 256;

/// Four signs that stand for something found in the train or on the wires, in interrupts only.
pub const WILD: [&str; 4] = ["item-parameter", "fuel-parameter", "fluid-parameter", "signal-parameter"];

/// What a search for a way found.
pub enum Found { Way { runs: Vec<Run>, /** It starts from the train's rear. */ back: bool, stop: Option<u32> }, Full, Nothing }

impl Game {
    // ---- stops and signals ----

    pub fn halt(&self, id: u32) -> Option<&Halt> { self.s.world.get(id)?.setup.stop.as_deref() }
    /// Every stop that stands by a track, with its name.
    pub fn stops(&self) -> impl Iterator<Item = (u32, &Halt)> + '_ { self.net.stop_at.keys().filter_map(|i| self.halt(*i).map(|h| (*i, h))) }
    /// A setting that the wires may choose.
    fn told(&self, id: u32, op: Op) -> Option<i32> { let s = self.s.world.get(id)?.setup.circuit.as_deref()?.sig(op)?; self.wired(id).then(|| self.signals(id).get(s)) }
    pub fn stop_limit(&self, id: u32) -> Option<u32> { self.told(id, Op::SetLimit).map(|n| n.max(0) as u32).or(self.halt(id)?.limit) }
    pub fn stop_priority(&self, id: u32) -> u8 { self.told(id, Op::SetPriority).map(|n| n.clamp(0, 255) as u8).unwrap_or(self.halt(id).map_or(50, |h| h.priority)) }
    /// Trains that are at a stop or on their way to it.
    pub fn bound_for(&self, stop: u32) -> usize { self.s.trains.list.iter().filter(|t| t.stop == Some(stop)).count() }
    pub fn stop_full(&self, id: u32) -> bool { self.off(id) || self.stop_limit(id).map_or(false, |k| self.bound_for(id) >= k as usize) }
    /// The train standing at a stop.
    pub fn train_at(&self, stop: u32) -> Option<&Train> { self.s.trains.list.iter().find(|t| t.stop == Some(stop) && t.at_stop()) }

    fn block_free(&self, b: usize, me: u32) -> bool { self.yard.here.get(b).map_or(true, |v| v.iter().all(|i| *i == me)) && self.yard.kept.get(b).map_or(true, |k| *k == 0 || *k == me) }
    pub fn light(&self, id: u32) -> Light { self.light_in(id, &mut vec![]) }
    fn light_in(&self, id: u32, seen: &mut Vec<u32>) -> Light {
        let Some(s) = self.net.signs.get(&id).filter(|s| s.good()) else { return Light::Broken };
        if self.told_to(id) { return Light::Red; }
        let b = s.after.unwrap();
        if self.yard.here.get(b).map_or(false, |v| !v.is_empty()) { return Light::Red; }
        // Only the signal it will pass turns yellow; the other ways into that block are shut.
        let kept = match self.yard.kept.get(b) { Some(k) if *k != 0 => { if !self.train(*k).map_or(false, |t| t.route[..t.held.min(t.route.len())].iter().any(|r| self.net.gate(*r).0 == Some(id))) { return Light::Red; } true } _ => false };
        if !s.chain { return if kept { Light::Yellow } else { Light::Green }; }
        if kept { return Light::Yellow; }
        if seen.contains(&id) || seen.len() > 24 { return Light::Green; }
        seen.push(id);
        let ways: Vec<Light> = self.net.exits.get(&id).into_iter().flatten().map(|x| self.light_in(*x, seen)).collect();
        seen.pop();
        let shut = ways.iter().filter(|l| matches!(l, Light::Red | Light::Yellow)).count();
        if ways.is_empty() || (shut == 0 && !ways.contains(&Light::Blue)) { Light::Green } else if shut == ways.len() { Light::Red } else { Light::Blue }
    }
    pub fn lamps(&self, id: u32) -> Lamps {
        if !self.net.stop_at.contains_key(&id) { return Lamps::Broken; }
        if self.off(id) { return Lamps::Closed; }
        if self.train_at(id).is_some() { return Lamps::Here; }
        if self.bound_for(id) > 0 { Lamps::Coming } else { Lamps::Free }
    }
    /// What stops and signals tell the wires.
    pub fn rail_tells(&self, e: &Ent, op: Op, sig: Option<Sig>, o: &mut Signals) {
        let mut tell = |n: i64| if let Some(s) = sig { o.add(s, wrap(n)); };
        match op {
            // One that the wires hold shut says nothing.
            Op::Red | Op::Yellow | Op::Green | Op::Blue if self.told_to(e.id) => {}
            Op::Red | Op::Yellow | Op::Green | Op::Blue => { let l = self.light(e.id); if matches!((op, l), (Op::Red, Light::Red) | (Op::Yellow, Light::Yellow) | (Op::Green, Light::Green) | (Op::Blue, Light::Blue)) { tell(1); } }
            Op::TrainCount => tell(self.bound_for(e.id) as i64),
            Op::TrainId => if let Some(t) = self.train_at(e.id) { tell(t.id as i64); },
            Op::TrainLoad => if let Some(t) = self.train_at(e.id) { for (i, n) in self.load_of(t) { o.add(Sig::Item(i), n as i32); } },
            _ => {}
        }
    }

    // ---- what a train holds ----

    /// Everything in a train's wagons; fluids in whole units, but at least one.
    pub fn load_of(&self, t: &Train) -> BTreeMap<Id, i64> {
        let mut m: BTreeMap<Id, i64> = BTreeMap::new();
        for c in &t.cars { for s in &c.slots { if s.n > 0 { *m.entry(s.item).or_insert(0) += s.n as i64; } } if c.fl.1 > 0 { *m.entry(c.fl.0).or_insert(0) += c.fl.1; } }
        for (i, n) in m.iter_mut() { if self.p.fluid(*i) { *n = (*n / 1000).max(1); } }
        m
    }
    fn fuel_of(&self, c: &Car) -> BTreeMap<Id, i64> { let mut m = BTreeMap::new(); for s in &c.fuel { if s.n > 0 { *m.entry(s.item).or_insert(0) += s.n as i64; } } m }
    fn cars_full(&self, t: &Train) -> bool {
        t.cars.iter().all(|c| match car_kind(&self.p, c.item) {
            Some(CarKind::Cargo) => c.slots.iter().zip(&c.sieve).take(c.limit.map_or(usize::MAX, |k| k as usize)).all(|(s, _)| s.n > 0 && s.n >= self.p.stack(s.item)),
            Some(CarKind::Fluid) => c.fl.1 >= self.p.items[c.item as usize].vehicle.as_ref().unwrap().fluid * 1000,
            Some(CarKind::Gun) => c.slots[0].n >= 100,
            _ => true,
        })
    }
    /// Does the condition hold for one of these amounts? A sign that stands for anything holds if it does for any of them.
    fn weigh(&self, c: &Cond, m: &BTreeMap<Id, i64>) -> bool {
        let right = match c.right { Value::Num(n) => n, Value::Sig(Sig::Item(i)) => m.get(&i).copied().unwrap_or(0) as i32, _ => 0 };
        match c.left {
            Some(Sig::Item(i)) => c.cmp.test(m.get(&i).copied().unwrap_or(0).min(i32::MAX as i64) as i32, right),
            Some(Sig::Virt(_)) => m.values().any(|n| c.cmp.test(*n as i32, right)),
            None => false,
        }
    }
    /// Do these conditions let the train go? Terms joined by "and" bind closer than "or".
    pub fn holds(&self, t: &Train, terms: &[Term], from: Option<&str>, stuck: bool) -> bool {
        let mut i = 0;
        if terms.is_empty() { return true; }
        while i < terms.len() {
            let mut j = i + 1;
            while j < terms.len() && !terms[j].or { j += 1; }
            if terms[i..j].iter().all(|x| self.term(t, &x.what, from, stuck)) { return true; }
            i = j;
        }
        false
    }
    /// Does one condition hold for a train just now?
    pub fn term(&self, t: &Train, w: &What, from: Option<&str>, stuck: bool) -> bool {
        let now = self.s.world.tick;
        let locos = || t.cars.iter().filter(|c| car_kind(&self.p, c.item) == Some(CarKind::Loco));
        let named = |n: &String| self.stops().filter(|s| s.1.name == *n).map(|s| s.0).collect::<Vec<u32>>();
        match w {
            What::Time(s) => now >= t.since + *s as u64 * 60, What::Idle(s) => now >= t.moved.max(t.since) + *s as u64 * 60,
            What::Full => self.cars_full(t), What::Empty => self.load_of(t).is_empty(), What::Cargo => !self.load_of(t).is_empty(),
            What::Items(c) => { let mut m = self.load_of(t); m.retain(|i, _| !self.p.fluid(*i)); self.weigh(c, &m) }
            What::Fluid(c) => { let mut m = self.load_of(t); m.retain(|i, _| self.p.fluid(*i)); self.weigh(c, &m) }
            What::FullFuel => locos().all(|c| c.fuel.iter().all(|s| s.n > 0 && s.n >= self.p.stack(s.item))),
            What::AnyFuel(c) => locos().any(|l| self.weigh(c, &self.fuel_of(l))), What::AllFuel(c) => locos().all(|l| self.weigh(c, &self.fuel_of(l))),
            What::Rider => self.s.trains.rider.map_or(false, |r| t.cars.iter().any(|c| c.id == r)), What::NoRider => !self.term(t, &What::Rider, from, stuck),
            What::StopFull(n) => { let v = named(n); !v.is_empty() && v.iter().all(|i| self.stop_limit(*i).is_some() && self.stop_full(*i)) }
            What::StopFree(n) => { let v = named(n); v.iter().any(|i| self.stop_limit(*i).is_none() || !self.stop_full(*i)) }
            What::Circuit(c) => t.stop.map_or(false, |s| self.wired(s) && self.circuit(self.s.world.get(s).unwrap()).has(Op::SendTrain) && c.test(&self.signals(s))),
            What::At(n) => from == Some(n.as_str()), What::NotAt(n) => from != Some(n.as_str()),
            What::Stuck => stuck,
        }
    }

    // ---- running ----

    /// The order a train is carrying out.
    pub fn order_of<'a>(&self, t: &'a Train) -> Option<&'a Order> { t.extra.first().or_else(|| t.plan.orders.get(t.at)) }
    /// The distance a train needs to stop.
    fn to_stop(v: i64, brake: i64) -> i64 { (v as i128 * v as i128 / (2 * brake.max(1)) as i128) as i64 }
    /// The most it may go now if it is to stop within `d`.
    fn within(d: i64, brake: i64) -> i64 {
        if d <= brake { return d; }
        // v * v / 2b + 3v / 2 = d
        ((isqrt(9 * brake * brake + 8 * brake * d) - 3 * brake) / 2).clamp(1, d)
    }

    /// Switch between driving by hand and by schedule.
    pub fn set_auto(&mut self, id: u32, on: bool) {
        let now = self.s.world.tick;
        let Some(i) = self.s.trains.list.iter().position(|t| t.id == id) else { return };
        let mut t = std::mem::take(&mut self.s.trains.list[i]);
        t.auto = on; t.route.clear(); t.held = 0; t.stop = None; t.tried = None; t.since = now;
        if on { if t.at >= t.plan.orders.len() { t.at = 0; } self.set_out(&mut t); } else { t.doing = Doing::Idle; t.extra.clear(); t.cut_in = false; }
        self.s.trains.list[i] = t;
        self.yard.stale = true;
    }
    /// Let a train look for its way again, after its orders were changed.
    pub fn send_again(&mut self, id: u32) {
        let Some(i) = self.s.trains.list.iter().position(|t| t.id == id) else { return };
        let mut t = std::mem::take(&mut self.s.trains.list[i]);
        if t.auto { t.at = t.at.min(t.plan.orders.len().saturating_sub(1)); self.set_out(&mut t); }
        self.s.trains.list[i] = t;
        self.yard.stale = true;
    }

    /// A tick of a train that runs by itself.
    pub fn run_train(&mut self, t: &mut Train) {
        let now = self.s.world.tick;
        // One that is to be taken away comes to a stand and stays.
        if !self.s.trains.marked.is_empty() && t.cars.iter().any(|c| self.s.trains.marked.contains(&c.id)) { if t.speed > 0 { let (d, _) = self.drive(t, false); let v = (t.speed - d.brake).max(0); self.coast(t, v); } return; }
        match t.doing {
            Doing::Stop => {
                let ready = match self.order_of(t) { Some(o) => self.holds(t, &o.waits, None, false), None => true };
                // Leaves at once if the stop it stands at is taken away.
                let gone = t.stop.map_or(false, |s| self.s.world.get(s).is_none());
                if gone || (ready && self.park_guns(t)) { self.depart(t); }
                return;
            }
            Doing::NoPath | Doing::Full | Doing::NoOrders | Doing::Idle => { if t.stop.map_or(false, |s| self.s.world.get(s).is_none()) { t.stop = None; } if t.speed > 0 { let (d, _) = self.drive(t, false); let v = (t.speed - d.brake).max(0); self.coast(t, v); } return; }
            Doing::Going | Doing::Signal | Doing::NoFuel => {}
        }
        if t.speed == 0 && !self.park_guns(t) { return; }
        // Is the way still good, and the stop still there?
        let name = match self.order_of(t) { Some(Order { to: Place::Named(n), .. }) => Some(n.clone()), _ => None };
        let lost = match (t.stop, name) { (Some(s), Some(n)) => self.halt(s).map_or(true, |h| h.name != n) || !self.net.stop_at.contains_key(&s), _ => false };
        if lost || t.route.iter().any(|r| !self.net.at.contains_key(&r.0)) || t.route.iter().any(|r| !self.net.gate(*r).1) { t.held = 0; self.set_out(t); if t.doing != Doing::Going { return; } }
        let (d, who) = self.drive(t, true);
        let mut left = self.net.total(&t.way) - t.front() + self.net.total(&t.route[..t.held.min(t.route.len())]);
        // Reserve what lies ahead as soon as it could no longer stop before it.
        let need = Game::to_stop(t.speed, d.brake) + 3 * t.speed + FX;
        let mut blocked = false;
        loop {
            if t.held >= t.route.len() { if left > need || !self.next_leg(t) { break; } continue; }
            if self.net.gate(t.route[t.held]).0.is_none() { left += self.net.len(t.route[t.held].0); t.held += 1; continue; }
            if left > need { break; }
            let was = t.held;
            if !self.clear(t) {
                // Another way may be open. It is looked for once for every signal, and then every few seconds before a chain signal.
                let at = Some(t.route[t.held]);
                if t.tried != at { t.tried = at; if self.look_again(t) { continue; } }
                blocked = true; break;
            }
            left += self.net.total(&t.route[was..t.held]);
        }
        if who.is_empty() {
            if t.speed == 0 { if t.doing != Doing::NoFuel { t.doing = Doing::NoFuel; t.since = now; self.tell_train(t, "is out of fuel"); } return; }
        } else if t.doing == Doing::NoFuel { t.doing = Doing::Going; }
        if left == 0 {
            t.speed = 0;
            if t.held >= t.route.len() && !blocked { self.arrive(t); return; }
            if t.doing != Doing::Signal { t.doing = Doing::Signal; t.since = now; }
            let waited = now - t.since;
            let chain = t.route.get(t.held).and_then(|r| self.net.gate(*r).0).and_then(|s| self.net.signs.get(&s)).map_or(false, |s| s.chain);
            if chain && waited > 0 && waited % 300 == 0 { let many = match self.order_of(t) { Some(Order { to: Place::Named(n), .. }) => self.stops().filter(|s| s.1.name == *n).count() > 1, _ => false }; if many || waited % 1800 == 0 { self.look_again(t); } }
            return;
        }
        if t.doing == Doing::Signal { t.doing = Doing::Going; }
        let v = Game::sped(&self.p, t, &d, &who, Game::within(left, d.brake)).min(left);
        self.advance(t, v, 0);
    }
    /// Roll on along what is reserved while braking.
    fn coast(&mut self, t: &mut Train, v: i64) { let left = self.net.total(&t.way) - t.front() + self.net.total(&t.route[..t.held.min(t.route.len())]); let v = v.min(left); self.advance(t, v, 0); }

    /// Reserve the track behind the next signal, up to the one after it; behind a chain signal, on to where the train may stop.
    fn clear(&mut self, t: &mut Train) -> bool {
        let (mut i, mut take) = (t.held, vec![]);
        loop {
            let (Some(s), true) = self.net.gate(t.route[i]) else { return false };
            if self.told_to(s) { return false; }
            let b = self.net.block[&t.route[i].0];
            if !self.block_free(b, t.id) { return false; }
            take.push(b);
            let mut j = i + 1;
            while j < t.route.len() && self.net.gate(t.route[j]).0.is_none() { j += 1; }
            if self.net.signs.get(&s).map_or(false, |s| s.chain) && j < t.route.len() { i = j; continue; }
            t.held = j;
            for b in take { self.keep_block(b, t.id); }
            return true;
        }
    }
    /// Look for a better way from the end of what is reserved. True if there is a new one.
    fn look_again(&mut self, t: &mut Train) -> bool {
        let Some(o) = self.order_of(t).cloned() else { return false };
        let kept = t.route[..t.held].to_vec();
        let was = t.stop.take();
        match self.seek(t, &o.to, false) {
            Found::Way { runs, stop, .. } => { let mut r = kept; r.extend(runs); let new = r != t.route; t.route = r; t.stop = stop; new }
            _ => { t.stop = was; false }
        }
    }
    /// A stop without conditions is only passed: go on to the next before getting there. False if it must stop.
    fn next_leg(&mut self, t: &mut Train) -> bool {
        let Some(o) = self.order_of(t) else { return false };
        if !o.waits.is_empty() || (t.extra.is_empty() && t.plan.orders.iter().all(|o| o.waits.is_empty()) && t.plan.orders.len() < 2) || t.route.len() > 4000 { return false; }
        let was = (t.at, t.extra.clone(), t.stop, t.cut_in);
        // Interrupts count here as well.
        self.turn_over(t, false);
        t.stop = None;
        let Some(o) = self.order_of(t).cloned() else { (t.at, t.extra, t.stop, t.cut_in) = was; return false };
        match self.seek(t, &o.to, false) {
            Found::Way { runs, stop, .. } if !runs.is_empty() => { t.route.extend(runs); t.stop = stop; true }
            _ => { (t.at, t.extra, t.stop, t.cut_in) = was; false }
        }
    }
    fn arrive(&mut self, t: &mut Train) {
        t.route.clear(); t.held = 0; t.doing = Doing::Stop; t.since = self.s.world.tick; t.moved = t.since; t.tried = None;
        self.yard.stale = true;
    }
    fn next_order(&mut self, t: &mut Train) { if !t.extra.is_empty() { t.extra.remove(0); if t.extra.is_empty() { t.cut_in = false; } } else if !t.plan.orders.is_empty() { t.at = (t.at + 1) % t.plan.orders.len(); } }
    /// Leave a station: on to the next order, unless an interrupt comes first.
    fn depart(&mut self, t: &mut Train) { self.turn_over(t, true); self.set_out(t); }
    fn turn_over(&mut self, t: &mut Train, stands: bool) {
        let from = t.stop.and_then(|s| self.halt(s)).map(|h| h.name.clone());
        let signs = t.stop.filter(|s| self.wired(*s) && self.circuit(self.s.world.get(*s).unwrap()).has(Op::SendTrain)).map(|s| self.signals(s)).unwrap_or_default();
        self.next_order(t);
        // Which way it would go now decides whether it is stuck.
        let stuck = t.plan.interrupts.iter().any(|n| self.s.trains.interrupts.get(n).map_or(false, |i| i.when.iter().any(|w| w.what == What::Stuck))) && { let o = self.order_of(t).cloned(); let keep = t.stop.take(); let r = o.map_or(false, |o| !matches!(self.seek(t, &o.to, stands), Found::Way { .. })); t.stop = keep; r };
        self.interrupt(t, from.as_deref(), &signs, stuck);
    }
    /// Let the first interrupt whose conditions hold break into a train's schedule.
    fn interrupt(&mut self, t: &mut Train, from: Option<&str>, signs: &Signals, stuck: bool) -> bool {
        for n in t.plan.interrupts.clone() {
            let Some(i) = self.s.trains.interrupts.get(&n).cloned() else { continue };
            if (t.cut_in && !i.inside) || i.orders.is_empty() || !self.holds(t, &i.when, from, stuck) { continue; }
            let orders: Vec<Order> = i.orders.iter().map(|o| self.fill_in(t, &i.when, signs, o)).collect();
            t.extra = orders; t.cut_in = true;
            return true;
        }
        false
    }
    /// Put what a train carries, burns or was told in place of the signs that stand for it in an interrupt's stations.
    fn fill_in(&self, t: &Train, when: &[Term], signs: &Signals, o: &Order) -> Order {
        let mut o = o.clone();
        let p = &self.p;
        let load = self.load_of(t);
        let mut fuel = BTreeMap::new(); for c in &t.cars { for (i, n) in self.fuel_of(c) { *fuel.entry(i).or_insert(0i64) += n; } }
        // The one that made the condition hold, if there is such a condition.
        let pick = |k: usize, m: Vec<(Id, i64)>| -> Option<Id> {
            let sig = Sig::virt(WILD[k]);
            let c = when.iter().find_map(|w| match &w.what { What::Items(c) | What::Fluid(c) | What::AnyFuel(c) | What::AllFuel(c) if c.left == Some(sig) => Some(*c), _ => None });
            m.iter().find(|(_, n)| c.map_or(true, |c| c.cmp.test(*n as i32, if let Value::Num(r) = c.right { r } else { 0 }))).map(|x| x.0)
        };
        let found = [pick(0, load.iter().filter(|x| !p.fluid(*x.0)).map(|x| (*x.0, *x.1)).collect()), pick(1, fuel.into_iter().collect()), pick(2, load.iter().filter(|x| p.fluid(*x.0)).map(|x| (*x.0, *x.1)).collect())];
        let told = signs.listed(p).into_iter().find(|x| x.1 > 0).map(|x| x.0);
        let icon = |s: Sig| match s { Sig::Item(i) => format!("[{}={}]", if p.fluid(i) { "fluid" } else { "item" }, p.items[i as usize].id), Sig::Virt(v) => format!("[virtual-signal={}]", VIRTUAL[v as usize].0) };
        let put = |s: &mut String| for (k, w) in WILD.iter().enumerate() { let with = if k < 3 { found[k].map(Sig::Item) } else { told }; if let Some(x) = with { *s = s.replace(&format!("[virtual-signal={w}]"), &icon(x)); } };
        if let Place::Named(n) = &mut o.to { put(n); }
        for w in &mut o.waits { match &mut w.what {
            What::StopFull(n) | What::StopFree(n) => put(n),
            What::Items(c) | What::Fluid(c) | What::AnyFuel(c) | What::AllFuel(c) | What::Circuit(c) => for (k, w) in WILD.iter().enumerate() { if c.left == Some(Sig::virt(w)) { if let Some(x) = if k < 3 { found[k].map(Sig::Item) } else { told } { c.left = Some(x); } } },
            _ => {}
        } }
        o
    }

    /// Find the way for the present order and start, or note why not.
    pub fn set_out(&mut self, t: &mut Train) {
        let now = self.s.world.tick;
        let was = t.doing;
        // At a station it keeps its place until there is a way on.
        let here = t.stop.take().filter(|s| t.speed == 0 && matches!(was, Doing::Stop | Doing::Full | Doing::NoPath) && self.net.stop_at.contains_key(s));
        t.tried = None;
        let Some(o) = self.order_of(t).cloned() else { t.doing = Doing::NoOrders; t.route.clear(); t.held = 0; return };
        let kept = t.route[..t.held.min(t.route.len())].to_vec();
        match self.seek(t, &o.to, t.speed == 0) {
            Found::Way { runs, back, stop } => {
                if back { self.flip_train(t); t.route = runs; } else { let mut r = kept; r.extend(runs); t.route = r; }
                t.stop = stop; t.doing = Doing::Going; t.since = now;
            }
            f => {
                let full = matches!(f, Found::Full);
                t.route.truncate(t.held); t.stop = here;
                t.doing = if full { Doing::Full } else { Doing::NoPath };
                if was != t.doing { t.since = now; if !full { let to = match &o.to { Place::Named(n) => format!("has no way to {n}"), _ => "has no way to the spot it was sent to".into() }; self.tell_train(t, &to); } }
            }
        }
        self.yard.stale = true;
    }
    fn tell_train(&mut self, t: &Train, what: &str) { let m = format!("Train {} {what}", t.id); self.tell(m); }
    /// Trains without a way try again: those that left the more important station first.
    pub fn dispatch_waiting(&mut self) {
        let mut v: Vec<(Reverse<u8>, u64, u32)> = self.s.trains.list.iter().filter(|t| t.auto && t.speed == 0 && matches!(t.doing, Doing::NoPath | Doing::Full)).map(|t| (Reverse(self.stand_priority(t)), t.since, t.id)).collect();
        v.sort();
        for (_, _, id) in v {
            let i = self.s.trains.list.iter().position(|t| t.id == id).unwrap();
            let mut t = std::mem::take(&mut self.s.trains.list[i]);
            self.set_out(&mut t);
            if matches!(t.doing, Doing::NoPath | Doing::Full) {
                let from = t.way.last().and_then(|r| self.net.stops.get(r)).and_then(|s| self.halt(*s)).map(|h| h.name.clone());
                if self.interrupt(&mut t, from.as_deref(), &Signals::default(), true) { self.set_out(&mut t); }
            }
            self.s.trains.list[i] = t;
        }
    }
    fn stand_priority(&self, t: &Train) -> u8 { t.way.last().and_then(|r| self.net.stops.get(r)).map_or(0, |s| self.stop_priority(*s)) }

    // ---- finding the way ----

    /// How much each block is best avoided, for the trains in it: a sum to add, and whether it is occupied.
    fn tolls(&self, me: u32) -> HashMap<usize, i64> {
        let now = self.s.world.tick;
        let mut m = HashMap::new();
        for t in &self.s.trains.list {
            if t.id == me || t.cars.is_empty() { continue; }
            let rider = self.s.trains.rider.map_or(false, |r| t.cars.iter().any(|c| c.id == r));
            let k = if !t.auto { if t.speed > 0 { 0 } else if rider { 2000 } else { 7000 } } else { match t.doing {
                Doing::NoOrders | Doing::Idle => 7000, Doing::NoPath | Doing::Full => 1000, Doing::Stop => if t.plan.orders.len() > 1 { 500 } else { 1000 },
                Doing::Signal => 100 + (now - t.since) as i64 / 10, _ => if t.held >= t.route.len() || self.net.gate(t.route[t.held]).0.is_some() && t.speed < FX / 4 { 100 } else { 0 },
            } };
            let mut done = BTreeSet::new();
            for r in &t.way { if let Some(b) = self.net.block.get(&r.0) { if done.insert(*b) { *m.entry(*b).or_insert(0) += k * ONE; } } }
        }
        m
    }
    /// The best way for a train to a place, from its front or, if it stands and has a locomotive for it, from its rear.
    pub fn seek(&self, t: &Train, to: &Place, turn: bool) -> Found {
        // Runs that end where it is to stop, with the stop and how much that one is preferred.
        let mut goals: BTreeMap<Run, (Option<u32>, u8)> = BTreeMap::new();
        let mut shut = false;
        match to {
            Place::Named(n) => for (id, h) in self.stops() {
                if h.name != *n { continue; }
                if self.stop_full(id) && t.stop != Some(id) { shut = true; continue; }
                goals.insert(self.net.stop_at[&id], (Some(id), self.stop_priority(id)));
            },
            Place::Spot(j) => for k in [*j, (j.0, j.1, back(j.2))] { for r in self.net.from((k.0, k.1, back(k.2))) { goals.insert((r.0, !r.1), (None, 50)); } }
        }
        let none = if shut { Found::Full } else { Found::Nothing };
        if goals.is_empty() { return none; }
        let most = goals.values().map(|g| g.1).max().unwrap();
        let loco = |back: bool| t.cars.iter().any(|c| c.back == back && car_kind(&self.p, c.item) == Some(CarKind::Loco));
        let mut starts = vec![];
        let kept = &t.route[..t.held.min(t.route.len())];
        if loco(false) { starts.push((*kept.last().or(t.way.last()).unwrap(), false, if kept.is_empty() { self.net.total(&t.way) - t.front() } else { 0 })); }
        if turn && kept.is_empty() && loco(true) { let r = t.way[0]; starts.push(((r.0, !r.1), true, t.tail)); }
        let tolls = self.tolls(t.id);
        // Cost, blocks from the start, where from, and whether from the rear.
        let mut seen: HashMap<Run, (i64, i64, Option<Run>, bool)> = HashMap::new();
        let mut open = BinaryHeap::new();
        let mut best: Option<(Reverse<u8>, i64, Vec<Run>, bool, Option<u32>)> = None;
        for (r, back, left) in &starts {
            // It may be there already.
            if let Some(g) = goals.get(r) { if g.1 == most || best.is_none() { best = Some((Reverse(g.1), left / (FX / ONE), vec![], *back, g.0)); } if *left == 0 && g.1 == most { return Found::Way { runs: vec![], back: *back, stop: g.0 }; } }
            self.fan(*r, left / (FX / ONE), 0, None, *back, true, &tolls, &mut seen, &mut open);
        }
        let mut n = 0;
        while let Some(Reverse((c, r))) = open.pop() {
            let s = seen[&r];
            if c > s.0 { continue; }
            n += 1;
            if n > 200_000 { break; }
            if let Some(b) = &best { if b.0 == Reverse(most) && c >= b.1 { break; } }
            if let Some(g) = goals.get(&r) {
                // Trains that go on their way there already make it farther.
                if best.as_ref().map_or(true, |b| (Reverse(g.1), c) < (b.0, b.1)) {
                    let (mut v, mut at) = (vec![], Some(r));
                    while let Some(x) = at { v.push(x); at = seen[&x].2; }
                    v.reverse();
                    best = Some((Reverse(g.1), c, v, s.3, g.0));
                    if g.1 == most { break; }
                }
            }
            self.fan(r, c, s.1, Some(r), s.3, false, &tolls, &mut seen, &mut open);
        }
        match best { Some((_, _, runs, back, stop)) => Found::Way { runs, back, stop }, None => none }
    }
    /// Go on from a run to all that follow it.
    fn fan(&self, r: Run, cost: i64, depth: i64, from: Option<Run>, back: bool, first: bool, tolls: &HashMap<usize, i64>, seen: &mut HashMap<Run, (i64, i64, Option<Run>, bool)>, open: &mut BinaryHeap<Reverse<(i64, Run)>>) {
        let here = self.net.block.get(&r.0).copied();
        // Passing a stop on the way is best avoided.
        let pass = if !first && self.net.stops.contains_key(&r) { 2000 * ONE } else { 0 };
        for n in self.net.next(r) {
            let (s, ok) = self.net.gate(n);
            if !ok { continue; }
            let b = self.net.block.get(&n.0).copied();
            let mut c = cost + pass + self.net.len(n.0) / (FX / ONE);
            let mut k = depth;
            if b != here || first { if b != here { k += 1; } if b != here { if let Some(x) = b.and_then(|b| tolls.get(&b).map(|x| (b, x))) { c += x.1 + 2 * self.net.blocks[x.0].1 / (FX / ONE) / k.max(1); } } }
            if s.map_or(false, |s| self.told_to(s)) { c += 1000 * ONE; }
            if seen.get(&n).map_or(true, |o| c < o.0) { seen.insert(n, (c, k, from, back)); open.push(Reverse((c, n))); }
        }
    }

    // ---- orders ----

    /// Change a train's schedule, and that of every train of its group with it.
    pub fn edit_plan(&mut self, id: u32, f: impl Fn(&mut Plan)) {
        let Some(t) = self.train_mut(id) else { return };
        let was = t.plan.clone();
        f(&mut t.plan);
        let (plan, group) = (t.plan.clone(), t.group.clone());
        if plan == was { return; }
        let ids: Vec<u32> = self.s.trains.list.iter().filter(|o| o.id == id || (group.is_some() && o.group == group)).map(|o| o.id).collect();
        for i in ids {
            let t = self.train_mut(i).unwrap();
            // It goes on with the same order as long as that is still there.
            let now = was.orders.get(t.at).cloned();
            t.plan = plan.clone();
            let same = plan.orders.iter().enumerate().filter(|(_, o)| now.as_ref().map_or(false, |n| n.to == o.to)).min_by_key(|(k, _)| k.abs_diff(t.at)).map(|x| x.0);
            let (auto, extra) = (t.auto, !t.extra.is_empty());
            let standing = t.doing == Doing::Stop;
            match same { Some(k) => { t.at = k; if auto && !extra && !standing && matches!(t.doing, Doing::NoOrders | Doing::NoPath | Doing::Full) { self.send_again(i); } } None => { t.at = t.at.min(plan.orders.len().saturating_sub(1)); if auto && !extra { self.send_again(i); } } }
        }
    }
    /// Send a train to one of its orders now.
    pub fn go_to_order(&mut self, id: u32, k: usize) { if let Some(t) = self.train_mut(id) { t.extra.clear(); t.cut_in = false; t.at = k; t.auto = true; } self.set_auto(id, true); }
    /// Put a train into a group: it takes over the group's schedule, or gives it its own if it is the first.
    pub fn join_group(&mut self, id: u32, name: Option<String>) {
        let plan = name.as_ref().and_then(|n| self.s.trains.list.iter().find(|t| t.id != id && t.group.as_ref() == Some(n)).map(|t| t.plan.clone()));
        let Some(t) = self.train_mut(id) else { return };
        t.group = name;
        if let Some(p) = plan { let same = t.plan == p; t.plan = p; t.at = 0; if !same && t.auto { self.send_again(id); } }
    }
    pub fn train_groups(&self) -> BTreeMap<String, usize> { let mut m = BTreeMap::new(); for t in &self.s.trains.list { if let Some(g) = &t.group { *m.entry(g.clone()).or_insert(0) += 1; } } m }
    /// A stop on the open track, for once: it goes there next and waits five seconds.
    pub fn send_to_spot(&mut self, id: u32, j: Joint) { self.send_to(id, Place::Spot(j)); }
    /// The same for a stop: once, and before anything else.
    pub fn send_to(&mut self, id: u32, to: Place) {
        let Some(t) = self.train_mut(id) else { return };
        t.extra.insert(0, Order { to, waits: vec![Term { or: false, what: What::Time(5) }] });
        let e = std::mem::take(&mut t.extra);
        self.set_auto(id, true);
        if let Some(t) = self.train_mut(id) { t.extra = e; }
        self.send_again(id);
    }
    /// The names of all stops.
    pub fn stop_names(&self) -> BTreeMap<String, usize> { let mut m = BTreeMap::new(); for (_, h) in self.stops() { *m.entry(h.name.clone()).or_insert(0) += 1; } m }
    /// Rename a stop, or with `all` every stop that has its name. Schedules follow only when every stop of the old name was renamed.
    pub fn rename_stop(&mut self, id: u32, name: &str, all: bool) {
        let Some(old) = self.halt(id).map(|h| h.name.clone()) else { return };
        if old == name || name.is_empty() { return; }
        let ids: Vec<u32> = if all { self.s.world.iter().filter(|e| e.setup.stop.as_ref().map_or(false, |h| h.name == old)).map(|e| e.id).collect() } else { vec![id] };
        // It takes the color of a stop that has the name already.
        let like = self.s.world.iter().find_map(|e| e.setup.stop.as_ref().filter(|h| h.name == name).map(|h| h.color));
        for i in ids { if let Some(h) = self.s.world.get_mut(i).and_then(|e| e.setup.stop.as_mut()) { h.name = name.into(); if let Some(c) = like { h.color = c; } } }
        let left = self.s.world.iter().any(|e| e.setup.stop.as_ref().map_or(false, |h| h.name == old));
        if left { return; }
        let fix = |o: &mut Order| if o.to == Place::Named(old.clone()) { o.to = Place::Named(name.into()); };
        for t in &mut self.s.trains.list { t.plan.orders.iter_mut().for_each(fix); t.extra.iter_mut().for_each(fix); }
        for i in self.s.trains.interrupts.values_mut() { i.orders.iter_mut().for_each(fix); }
        // Conditions name stations too.
        let term = |t: &mut Term| if let What::StopFull(n) | What::StopFree(n) | What::At(n) | What::NotAt(n) = &mut t.what { if *n == old { *n = name.into(); } };
        for t in &mut self.s.trains.list { t.plan.orders.iter_mut().chain(&mut t.extra).flat_map(|o| &mut o.waits).for_each(term); }
        for i in self.s.trains.interrupts.values_mut() { i.when.iter_mut().chain(i.orders.iter_mut().flat_map(|o| &mut o.waits)).for_each(term); }
    }
    /// What a stop is doing, in words.
    pub fn stop_status(&self, id: u32) -> String {
        match self.lamps(id) { Lamps::Broken => "Not beside a track".into(), Lamps::Closed => "Switched off".into(), Lamps::Here => "A train is here".into(), Lamps::Coming => "A train is on its way".into(), Lamps::Free => "No train is coming".into() }
    }
    /// What a train is doing, in words.
    pub fn train_status(&self, t: &Train) -> String {
        let to = || match self.order_of(t) { Some(Order { to: Place::Named(n), .. }) => n.clone(), Some(_) => "a spot on the track".into(), None => "nowhere".into() };
        if !t.auto { return if t.speed > 0 { format!("Driven by hand, {} km/h", kmh(t.speed)) } else { "Manual".into() }; }
        match t.doing {
            Doing::Going => format!("On its way to {}, {} km/h", to(), kmh(t.speed)), Doing::Signal => format!("Waiting at a signal, on its way to {}", to()), Doing::Stop => if t.stop.is_some() { format!("At {}", to()) } else { "At a temporary stop".into() },
            Doing::NoPath => format!("No path to {}", to()), Doing::Full => format!("Destination full: {}", to()), Doing::NoOrders | Doing::Idle => "No schedule".into(), Doing::NoFuel => "Out of fuel".into(),
        }
    }
}
