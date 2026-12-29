//! One tick of the world: machines, inserters, power, fluids, research.
use crate::belts;
use crate::layout::*;
use crate::player::Player;
use crate::proto::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::rc::Rc;

/// Heat carried by a thousandth of a unit of steam, in joules.
const STEAM_J: i64 = 30;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Stats {
    pub machine_made: Vec<u64>, pub machine_used: Vec<u64>, pub hand_made: Vec<u64>, pub hand_mined: Vec<u64>, pub science_used: Vec<u64>,
    /// Net value added by machines, in thousandths, and its running total at the end of each game minute.
    pub value: i64, pub value_by_minute: Vec<i64>,
    /// Totals of everything made, by minute, for the production screen.
    pub made_by_minute: Vec<Vec<u64>>,
    /// First time of each thing: "made:x", "built:x", "tech:x".
    pub firsts: BTreeMap<String, u64>,
    pub built: BTreeMap<String, u64>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Research { pub done: Vec<bool>, pub progress: Vec<i64>, pub current: Option<usize>, pub enabled: Vec<bool>, pub lab_speed_pct: i64 }

#[derive(Clone, Serialize, Deserialize)]
pub struct State { pub world: World, pub player: Player, pub stats: Stats, pub research: Research, pub power: Vec<(i64, i64)> }

pub struct Game { pub p: Rc<Protos>, pub s: State, pub layout: Layout, pub messages: Vec<(String, u64)> }

impl Game {
    pub fn new(p: Protos, seed: u64) -> Game {
        let p = Rc::new(p);
        let world = World::generate(&p, seed);
        let n = p.items.len();
        let player = Player::new(&p, world.start);
        let stats = Stats { machine_made: vec![0; n], machine_used: vec![0; n], hand_made: vec![0; n], hand_mined: vec![0; n], science_used: vec![0; n], ..Default::default() };
        let research = Research { done: vec![false; p.techs.len()], progress: vec![0; p.techs.len()], current: None, enabled: p.recipes.iter().map(|r| r.enabled).collect(), lab_speed_pct: 100 };
        Game { p, s: State { world, player, stats, research, power: vec![] }, layout: Layout::default(), messages: vec![] }
    }
    pub fn from_state(p: Protos, s: State) -> Game { Game { p: Rc::new(p), s, layout: Layout::default(), messages: vec![] } }
    pub fn say(&mut self, m: impl Into<String>) { let t = self.s.world.tick; let m = m.into(); self.messages.retain(|x| x.0 != m && t - x.1 < 600); self.messages.push((m, t)); }

    pub fn refresh(&mut self) { if self.layout.version != self.s.world.version { self.layout = Layout::rebuild(&mut self.s.world, &self.p, &self.layout); } }

    pub fn first(&mut self, key: String) -> bool { let t = self.s.world.tick; if self.s.stats.firsts.contains_key(&key) { false } else { self.s.stats.firsts.insert(key, t); true } }

    /// Record that something was made, by hand or by a machine, and let it trigger technologies.
    pub fn made(&mut self, item: Id, n: u32, machine: bool) {
        let i = item as usize;
        if machine { self.s.stats.machine_made[i] += n as u64; self.s.stats.value += self.p.price[i] * n as i64; } else { self.s.stats.hand_made[i] += n as u64; }
        let p = self.p.clone();
        self.first(format!("made:{}", p.items[i].id));
        for (t, tech) in p.techs.iter().enumerate() {
            if let Some((it, need)) = tech.trigger {
                if it != item || self.s.research.done[t] || !tech.prereqs.iter().all(|q| self.s.research.done[*q]) { continue; }
                if self.s.stats.machine_made[i] + self.s.stats.hand_made[i] >= need as u64 { self.finish_tech(t); }
            }
        }
    }
    fn used(&mut self, item: Id, n: u32) { self.s.stats.machine_used[item as usize] += n as u64; self.s.stats.value -= self.p.price[item as usize] * n as i64; }

    pub fn finish_tech(&mut self, t: usize) {
        let p = self.p.clone();
        let tech = &p.techs[t];
        self.s.research.done[t] = true;
        if self.s.research.current == Some(t) { self.s.research.current = None; }
        for it in &tech.unlocks { for (i, r) in p.recipes.iter().enumerate() { if r.item == *it { self.s.research.enabled[i] = true; } } }
        for (k, v) in &tech.bonus {
            match k.as_str() {
                "mining_speed_pct" => self.s.player.mining_pct += v,
                "inventory_slots" => { let n = self.s.player.inv.len() + *v as usize; self.s.player.inv.resize(n, Stack::default()); }
                "lab_speed_pct" => self.s.research.lab_speed_pct += v,
                _ => {}
            }
        }
        self.first(format!("tech:{}", tech.id));
        self.say(format!("Research finished: {}", tech.name));
        // A trigger already met by earlier production counts as soon as its prerequisites are done.
        for (u, x) in p.techs.iter().enumerate() {
            if let Some((it, need)) = x.trigger {
                if !self.s.research.done[u] && x.prereqs.iter().all(|q| self.s.research.done[*q]) && self.s.stats.machine_made[it as usize] + self.s.stats.hand_made[it as usize] >= need as u64 { self.finish_tech(u); }
            }
        }
    }
    pub fn can_research(&self, t: usize) -> bool { !self.s.research.done[t] && self.p.techs[t].trigger.is_none() && self.p.techs[t].prereqs.iter().all(|q| self.s.research.done[*q]) }

    pub fn smelts(&self, item: Id) -> Option<usize> { self.p.recipes.iter().position(|r| r.smelt && r.ingr[0].0 == item) }

    /// Put items into an entity. By hand a slot fills to a whole stack; machines stop at a small working stock.
    pub fn insert(&mut self, id: u32, item: Id, n: u32, by_hand: bool) -> u32 {
        let p = self.p.clone();
        let smelt = self.smelts(item).filter(|r| self.s.research.enabled[*r]);
        let Some(e) = self.s.world.get_mut(id) else { return 0 };
        let q = &p.ents[e.p as usize];
        let stack = p.stack(item);
        let put = |s: &mut Stack, cap: u32| -> u32 { if s.n > 0 && s.item != item { return 0; } let k = n.min(cap.saturating_sub(s.n)); if k > 0 { *s = Stack::new(item, s.n + k); } k };
        let fuel = p.items[item as usize].fuel_j > 0;
        match q.kind {
            Kind::Chest => {
                let mut left = n;
                for pass in 0..2 { for s in e.slots.iter_mut() { if left > 0 && ((pass == 0 && s.n > 0 && s.item == item) || (pass == 1 && s.n == 0)) { let k = left.min(stack - s.n.min(stack)); if k > 0 { *s = Stack::new(item, s.n + k); left -= k; } } } }
                n - left
            }
            Kind::Furnace => {
                if let Some(r) = smelt { return put(&mut e.slots[0], if by_hand { stack } else { p.recipes[r].ingr[0].1 * 2 }); }
                if fuel { put(&mut e.fuel, if by_hand { stack } else { 5 }) } else { 0 }
            }
            Kind::Assembler => { let Some(r) = e.recipe else { return 0 }; match p.recipes[r as usize].ingr.iter().position(|x| x.0 == item) { Some(i) => { let need = p.recipes[r as usize].ingr[i].1; put(&mut e.slots[i], if by_hand { stack.max(need) } else { need * 2 }) } None => 0 } }
            Kind::Lab => match lab_packs(&p).iter().position(|x| *x == item) { Some(i) => put(&mut e.slots[i], if by_hand { stack } else { 2 }), None => 0 },
            Kind::Drill | Kind::Boiler | Kind::Inserter if q.burner && fuel => put(&mut e.fuel, if by_hand { stack } else { 5 }),
            _ => 0,
        }
    }

    /// Would an inserter's drop spot take this item now? Used before picking it up.
    fn wants(&self, x: i32, y: i32, item: Id) -> bool {
        let Some(e) = self.s.world.at(x, y) else { return !self.s.world.is_water(x, y) };
        let p = &self.p;
        let q = &p.ents[e.p as usize];
        let room = |s: &Stack, cap: u32| s.n == 0 || (s.item == item && s.n < cap);
        let fuel = p.items[item as usize].fuel_j > 0;
        match q.kind {
            Kind::Belt | Kind::Underground | Kind::Splitter => true,
            Kind::Chest => e.slots.iter().any(|s| room(s, p.stack(item))),
            Kind::Furnace => match self.smelts(item).filter(|r| self.s.research.enabled[*r]) { Some(r) => room(&e.slots[0], p.recipes[r].ingr[0].1 * 2), None => fuel && room(&e.fuel, 5) },
            Kind::Assembler => e.recipe.map_or(false, |r| p.recipes[r as usize].ingr.iter().enumerate().any(|(i, x)| x.0 == item && room(&e.slots[i], x.1 * 2))),
            Kind::Lab => lab_packs(p).iter().position(|x| *x == item).map_or(false, |i| room(&e.slots[i], 2)),
            Kind::Drill | Kind::Boiler | Kind::Inserter => q.burner && fuel && room(&e.fuel, 5),
            _ => false,
        }
    }

    /// Put one item down at a tile: into whatever stands there, onto a belt, or on the ground. `dir` is the direction of the throw.
    fn put_down(&mut self, x: i32, y: i32, item: Id, dir: u8, near: bool) -> bool {
        let id = self.s.world.id_at(x, y);
        if id == 0 {
            if self.s.world.is_water(x, y) || self.s.world.ground.contains_key(&(x, y)) { return false; }
            self.s.world.ground.insert((x, y), item);
            return true;
        }
        let e = self.s.world.get(id).unwrap();
        if is_belt(self.p.ents[e.p as usize].kind) {
            let t = track_at(&self.p, e, x, y);
            // The far lane, seen from the hand; the right-hand lane when in line with the belt. Drills use the near lane.
            let lane = if e.dir % 2 == dir % 2 { 1 } else { let left_is_away = (e.dir + 3) % 4 == dir; if left_is_away != near { 0 } else { 1 } };
            let len = self.layout.link_ix.get(&(id, t)).map_or(T, |i| self.layout.links[*i].len[lane]);
            return belts::drop_on(&mut self.s.world.get_mut(id).unwrap().tracks[t].lanes[lane], item, len);
        }
        self.insert(id, item, 1, false) == 1
    }

    /// Take one item an inserter can use from a tile.
    fn pick_up(&mut self, x: i32, y: i32, dir: u8, ok: &dyn Fn(&Game, Id) -> bool) -> Option<Id> {
        let id = self.s.world.id_at(x, y);
        if id == 0 { let it = *self.s.world.ground.get(&(x, y))?; if ok(self, it) { self.s.world.ground.remove(&(x, y)); return Some(it); } return None; }
        let e = self.s.world.get(id).unwrap();
        let kind = self.p.ents[e.p as usize].kind;
        if is_belt(kind) {
            let t = track_at(&self.p, e, x, y);
            let first = if e.dir % 2 == dir % 2 { 0 } else if (e.dir + 3) % 4 == dir { 0 } else { 1 };
            for lane in [first, 1 - first] {
                let hit = e.tracks[t].lanes[lane].iter().position(|(it, pos)| *pos < T && ok(self, *it));
                if let Some(j) = hit { return Some(self.s.world.get_mut(id).unwrap().tracks[t].lanes[lane].remove(j).0); }
            }
            return None;
        }
        let from_out = matches!(kind, Kind::Furnace | Kind::Assembler);
        if !from_out && !matches!(kind, Kind::Chest | Kind::Lab) { return None; }
        let list = if from_out { &e.out } else { &e.slots };
        let j = list.iter().position(|s| s.n > 0 && ok(self, s.item))?;
        let e = self.s.world.get_mut(id).unwrap();
        let s = if from_out { &mut e.out[j] } else { &mut e.slots[j] };
        s.n -= 1;
        Some(s.item)
    }

    /// Draw `j` joules from a burner's fuel. Returns false when it has run dry.
    fn burn(&mut self, id: u32, j: i64) -> bool {
        let p = self.p.clone();
        let e = self.s.world.get_mut(id).unwrap();
        if e.energy < j && e.fuel.n > 0 { let f = p.items[e.fuel.item as usize].fuel_j; e.energy += f; e.energy_max = f; e.fuel.n -= 1; }
        if e.energy < j { return false; }
        e.energy -= j;
        true
    }

    pub fn tick(&mut self) {
        self.refresh();
        self.s.world.tick += 1;
        self.player_tick();
        self.refresh();
        let sat = self.power_tick();
        let ids: Vec<u32> = self.s.world.iter().filter(|e| matches!(self.p.ents[e.p as usize].kind, Kind::Inserter | Kind::Pump | Kind::Boiler | Kind::Drill | Kind::Furnace | Kind::Assembler | Kind::Lab)).map(|e| e.id).collect();
        for id in ids {
            let e = self.s.world.get(id).unwrap();
            let q = e.p as usize;
            // Share of full speed this machine's power allows, in thousandths.
            let s = if self.p.ents[q].burner { 1000 } else { let n = self.layout.net[id as usize]; if n < 0 { 0 } else { sat[n as usize] } };
            match self.p.ents[q].kind {
                Kind::Inserter => self.inserter(id, s), Kind::Pump => self.pump(id), Kind::Boiler => self.boiler(id), Kind::Drill => self.drill(id, s),
                Kind::Furnace => self.furnace(id, s), Kind::Assembler => self.assembler(id, s), Kind::Lab => self.lab(id, s), _ => {}
            }
        }
        belts::step(&mut self.s.world, &self.layout);
        if self.s.world.tick % 3600 == 0 {
            let st = &mut self.s.stats;
            st.value_by_minute.push(st.value);
            let made = (0..st.machine_made.len()).map(|i| st.machine_made[i] + st.hand_made[i]).collect();
            st.made_by_minute.push(made);
        }
    }

    /// Add up demand and supply on each network, burn the steam, and return how much of the demand is met (thousandths).
    fn power_tick(&mut self) -> Vec<i64> {
        let p = self.p.clone();
        let n = self.layout.nets;
        let (mut need, mut can) = (vec![0i64; n], vec![0i64; n]);
        let mut engines: Vec<(u32, usize, i64)> = vec![];
        let mut spare: BTreeMap<usize, i64> = BTreeMap::new();
        for e in self.s.world.iter() {
            let q = &p.ents[e.p as usize];
            let net = self.layout.net[e.id as usize];
            match q.kind {
                Kind::Engine => {
                    let Some(&s) = self.layout.seg_of.get(&(e.id, 0)) else { continue };
                    let seg = &self.layout.segs[s];
                    let left = spare.entry(s).or_insert(if seg.steam { seg.amount } else { 0 });
                    let most = (*left).min(q.power / STEAM_J);
                    if net >= 0 { *left -= most; can[net as usize] += most * STEAM_J; }
                    engines.push((e.id, s, most));
                }
                Kind::Inserter | Kind::Drill | Kind::Assembler | Kind::Lab if !q.burner && net >= 0 => need[net as usize] += q.drain + if e.active { q.power } else { 0 },
                _ => {}
            }
        }
        for (id, s, most) in engines {
            let net = self.layout.net[id as usize];
            let e = self.s.world.get_mut(id).unwrap();
            if net < 0 { e.status = Status::NoPower; continue; }
            let k = net as usize;
            let use_ = if can[k] > 0 { most * need[k].min(can[k]) / can[k] } else { 0 };
            self.layout.segs[s].amount -= use_.min(self.layout.segs[s].amount);
            e.status = if most == 0 { Status::NoSteam } else if use_ > 0 { Status::Working } else { Status::Idle };
            e.prog = use_ * STEAM_J * 60; // watts now, for the information panel
        }
        self.s.power = (0..n).map(|i| (need[i] * 60, can[i] * 60)).collect();
        (0..n).map(|i| if need[i] == 0 { if can[i] > 0 { 1000 } else { 0 } } else { (can[i] * 1000 / need[i]).min(1000) }).collect()
    }

    fn no_power(&mut self, id: u32, s: i64) { let on = self.layout.net[id as usize] >= 0; self.s.world.get_mut(id).unwrap().status = if on { let _ = s; Status::LowPower } else { Status::NoPower }; }

    fn pump(&mut self, id: u32) {
        let rate = self.p.ents[self.s.world.get(id).unwrap().p as usize].rate * 1000 / 60;
        if let Some(&s) = self.layout.seg_of.get(&(id, 0)) { let g = &mut self.layout.segs[s]; g.amount = (g.amount + rate).min(g.cap); }
        self.s.world.get_mut(id).unwrap().status = Status::Working;
    }

    fn boiler(&mut self, id: u32) {
        let (Some(&a), Some(&b)) = (self.layout.seg_of.get(&(id, 0)), self.layout.seg_of.get(&(id, 1))) else { return };
        let power = self.p.ents[self.s.world.get(id).unwrap().p as usize].power;
        let steam = power / STEAM_J; // ten units of steam from each unit of water
        let status = if self.layout.segs[a].steam || self.layout.segs[a].amount < steam / 10 { Status::NoWater }
            else if !self.layout.segs[b].steam || self.layout.segs[b].amount + steam > self.layout.segs[b].cap { Status::OutputFull }
            else if !self.burn(id, power) { Status::NoFuel }
            else { self.layout.segs[a].amount -= steam / 10; self.layout.segs[b].amount += steam; Status::Working };
        self.s.world.get_mut(id).unwrap().status = status;
    }

    /// Ore tiles under a drill's reach.
    pub fn drill_area(&self, pid: Id, x: i32, y: i32) -> (i32, i32, i32) { let q = &self.p.ents[pid as usize]; let o = (q.area - q.w) / 2; (x - o, y - o, q.area) }
    pub fn drill_out(&self, pid: Id, x: i32, y: i32, dir: u8) -> (i32, i32) {
        let w = self.p.ents[pid as usize].w;
        if w == 2 { match dir { 0 => (x, y - 1), 1 => (x + 2, y), 2 => (x + 1, y + 2), _ => (x - 1, y + 1) } } else { let c = w / 2; match dir { 0 => (x + c, y - 1), 1 => (x + w, y + c), 2 => (x + c, y + w), _ => (x - 1, y + c) } }
    }
    fn drill(&mut self, id: u32, s: i64) {
        let (pid, x, y, dir, held) = { let e = self.s.world.get(id).unwrap(); (e.p, e.x, e.y, e.dir, e.held) };
        let (speed, power, burner) = { let q = &self.p.ents[pid as usize]; (q.speed_pm, q.power, q.burner) };
        if held.n > 0 {
            let (ox, oy) = self.drill_out(pid, x, y, dir);
            if self.put_down(ox, oy, held.item, dir, true) { self.s.world.get_mut(id).unwrap().held.n = 0; }
            else { let e = self.s.world.get_mut(id).unwrap(); e.status = Status::OutputFull; e.active = false; return; }
        }
        let (ax, ay, a) = self.drill_area(pid, x, y);
        let start = self.s.world.get(id).unwrap().cursor as i32;
        let spot = (0..a * a).map(|k| (start + k) % (a * a)).find(|k| World::ix(ax + k % a, ay + k / a).map_or(false, |i| self.s.world.ore[i].n > 0));
        let Some(k) = spot else { let e = self.s.world.get_mut(id).unwrap(); e.status = Status::NoResources; e.active = false; return };
        self.s.world.get_mut(id).unwrap().active = true;
        if burner { if !self.burn(id, power) { self.s.world.get_mut(id).unwrap().status = Status::NoFuel; return; } }
        else if s == 0 { self.no_power(id, s); return; }
        let e = self.s.world.get_mut(id).unwrap();
        e.status = if s < 1000 { Status::LowPower } else { Status::Working };
        e.prog += speed * s / 1000;
        if e.prog >= 60_000 {
            e.prog -= 60_000;
            e.cursor = ((k + 1) % (a * a)) as u32;
            let i = World::ix(ax + k % a, ay + k / a).unwrap();
            let item = self.s.world.ore[i].item;
            self.s.world.ore[i].n -= 1;
            self.s.world.get_mut(id).unwrap().held = Stack::new(item, 1);
            self.made(item, 1, true);
        }
    }

    fn furnace(&mut self, id: u32, s: i64) {
        let p = self.p.clone();
        let e = self.s.world.get(id).unwrap();
        let q = &p.ents[e.p as usize];
        if !e.active {
            let Some(r) = e.slots[0].get().and_then(|i| self.smelts(i)) else { self.s.world.get_mut(id).unwrap().status = Status::NoIngredients; return };
            let rec = &p.recipes[r];
            let status = if e.slots[0].n < rec.ingr[0].1 { Some(Status::NoIngredients) }
                else if e.out[0].n > 0 && (e.out[0].item != rec.item || e.out[0].n + rec.count > p.stack(rec.item)) { Some(Status::OutputFull) }
                else if q.burner && e.energy < q.power && e.fuel.n == 0 { Some(Status::NoFuel) } else { None };
            let (item, n) = rec.ingr[0];
            let e = self.s.world.get_mut(id).unwrap();
            if let Some(st) = status { e.status = st; return; }
            e.slots[0].n -= n; e.recipe = Some(r as u16); e.active = true; e.prog = 0;
            self.used(item, n);
        }
        if q.burner && !self.burn(id, q.power) { self.s.world.get_mut(id).unwrap().status = Status::NoFuel; return; }
        self.craft_step(id, q.speed_pm * s / 1000);
    }
    /// Advance a craft in progress and hand over the product when it is done.
    fn craft_step(&mut self, id: u32, speed: i64) {
        let p = self.p.clone();
        let e = self.s.world.get_mut(id).unwrap();
        e.status = Status::Working;
        e.prog += speed;
        let rec = &p.recipes[e.recipe.unwrap() as usize];
        if e.prog >= rec.ticks * 1000 {
            e.active = false; e.prog = 0;
            e.out[0] = Stack::new(rec.item, e.out[0].n + rec.count);
            self.made(rec.item, rec.count, true);
        }
    }

    fn assembler(&mut self, id: u32, s: i64) {
        let p = self.p.clone();
        let e = self.s.world.get(id).unwrap();
        let q = &p.ents[e.p as usize];
        let Some(r) = e.recipe else { let e = self.s.world.get_mut(id).unwrap(); e.status = Status::NoRecipe; e.active = false; return };
        let rec = &p.recipes[r as usize];
        if !e.active {
            let status = if e.out[0].n > 0 && e.out[0].n + rec.count > p.stack(rec.item).min(rec.count * 20) { Some(Status::OutputFull) }
                else if rec.ingr.iter().enumerate().any(|(i, x)| e.slots[i].n < x.1) { Some(if self.layout.net[id as usize] < 0 { Status::NoPower } else { Status::NoIngredients }) } else { None };
            let e = self.s.world.get_mut(id).unwrap();
            if let Some(st) = status { e.status = st; return; }
            if s == 0 { self.no_power(id, s); let e = self.s.world.get_mut(id).unwrap(); if e.status == Status::LowPower { e.active = false; } return; }
            for (i, x) in rec.ingr.iter().enumerate() { e.slots[i].n -= x.1; }
            e.active = true; e.prog = 0;
            for x in &rec.ingr { self.used(x.0, x.1); }
        }
        if s == 0 { self.no_power(id, s); return; }
        self.craft_step(id, q.speed_pm * s / 1000);
        if s < 1000 { self.s.world.get_mut(id).unwrap().status = Status::LowPower; }
    }

    fn lab(&mut self, id: u32, s: i64) {
        let p = self.p.clone();
        let speed = p.ents[self.s.world.get(id).unwrap().p as usize].speed_pm * self.s.research.lab_speed_pct / 100 * s / 1000;
        let Some(t) = self.s.research.current else { let e = self.s.world.get_mut(id).unwrap(); e.status = Status::NoResearch; e.active = false; return };
        let tech = &p.techs[t];
        let packs = lab_packs(&p);
        let e = self.s.world.get_mut(id).unwrap();
        // `prog` is the research left in the packs now being used; `cursor` remembers which technology they were for.
        if e.prog <= 0 || e.cursor != t as u32 {
            let idx: Vec<usize> = tech.packs.iter().map(|k| packs.iter().position(|q| q == k).unwrap()).collect();
            if idx.iter().any(|i| e.slots[*i].n == 0) { e.status = Status::NoScience; e.active = false; return; }
            e.active = true;
            if s == 0 { self.no_power(id, s); return; }
            for i in &idx { e.slots[*i].n -= 1; }
            e.prog = tech.unit_ticks * 1000; e.cursor = t as u32;
            for k in &tech.packs { self.s.stats.science_used[*k as usize] += 1; }
        }
        if s == 0 { self.no_power(id, s); return; }
        let e = self.s.world.get_mut(id).unwrap();
        e.active = true;
        e.status = if s < 1000 { Status::LowPower } else { Status::Working };
        let k = speed.min(e.prog);
        e.prog -= k;
        self.s.research.progress[t] += k;
        if self.s.research.progress[t] >= tech.count as i64 * tech.unit_ticks * 1000 { self.finish_tech(t); }
    }

    fn inserter(&mut self, id: u32, s: i64) {
        let p = self.p.clone();
        let (x, y, dir, held, phase, q) = { let e = self.s.world.get(id).unwrap(); (e.x, e.y, e.dir, e.held, e.phase, &p.ents[e.p as usize]) };
        let d = dir as usize;
        let full = q.cycle / 2 * 1000;
        let (tx, ty) = (x + DX[d] * q.range, y + DY[d] * q.range);
        let (fx, fy) = (x - DX[d] * q.range, y - DY[d] * q.range);
        if !q.burner && s == 0 { self.s.world.get_mut(id).unwrap().active = self.layout.net[id as usize] >= 0 && (held.n > 0 || phase > 0); if held.n > 0 || phase > 0 || self.layout.net[id as usize] < 0 { self.no_power(id, s); return; } }
        let moving = (held.n > 0 && phase < full) || (held.n == 0 && phase > 0);
        if moving {
            if q.burner && !self.burn(id, q.power) {
                // A burner inserter may light the fuel in its own hand.
                let e = self.s.world.get_mut(id).unwrap();
                if held.n > 0 && p.items[held.item as usize].fuel_j > 0 { e.fuel = held; e.held.n = 0; } else { e.status = Status::NoFuel; }
                return;
            }
            let step = s as i32;
            let e = self.s.world.get_mut(id).unwrap();
            e.active = true;
            e.status = if s < 1000 { Status::LowPower } else { Status::Working };
            e.phase = if held.n > 0 { (phase + step).min(full) } else { (phase - step).max(0) };
            // Arriving and handing over happen in the same tick.
            if e.phase != 0 && e.phase != full { return; }
        }
        if held.n > 0 {
            let ok = self.put_down(tx, ty, held.item, dir, false);
            let e = self.s.world.get_mut(id).unwrap();
            if ok { e.held.n = 0; e.status = Status::Working; } else { e.status = Status::OutputFull; e.active = false; }
            return;
        }
        if q.burner && self.s.world.get(id).unwrap().fuel.n == 0 {
            if let Some(f) = self.pick_up(fx, fy, dir, &|g, i| g.p.items[i as usize].fuel_j > 0) { self.s.world.get_mut(id).unwrap().fuel = Stack::new(f, 1); return; }
            if self.s.world.get(id).unwrap().energy < q.power { self.s.world.get_mut(id).unwrap().status = Status::NoFuel; return; }
        }
        let got = self.pick_up(fx, fy, dir, &|g, i| g.wants(tx, ty, i));
        let on = q.burner || self.layout.net[id as usize] >= 0;
        let e = self.s.world.get_mut(id).unwrap();
        match got { Some(i) => { e.held = Stack::new(i, 1); e.status = Status::Working; e.active = true; } None => { e.status = if on { Status::Idle } else { Status::NoPower }; e.active = false; } }
    }
}
