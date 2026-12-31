//! One tick of the world: machines, inserters, power, fluids, research.
use crate::belts;
use crate::layout::*;
use crate::player::Player;
use crate::proto::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::heat::{HOT_J, STEAM_J};

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Stats {
    pub machine_made: Vec<u64>, pub machine_used: Vec<u64>, pub hand_made: Vec<u64>, pub hand_mined: Vec<u64>, pub science_used: Vec<u64>,
    /// Net value added by machines, in thousandths, and its running total at the end of each game minute.
    pub value: i64, pub value_by_minute: Vec<i64>,
    /// What is left of a whole unit of water made and used, and of steam, in thousandths.
    #[serde(default)] pub drips: [i64; 4],
    /// Totals of everything made, by minute, for the production screen.
    pub made_by_minute: Vec<Vec<u64>>,
    /// First time of each thing: "made:x", "built:x", "tech:x".
    pub firsts: BTreeMap<String, u64>,
    pub built: BTreeMap<String, u64>,
    /// Rockets launched.
    #[serde(default)] pub rockets: u32,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Research { pub done: Vec<bool>, pub progress: Vec<i64>, pub current: Option<usize>, pub enabled: Vec<bool>, pub lab_speed_pct: i64,
    /// Extra items in an inserter's hand, ordinary and bulk, and free ore from drills and pumpjacks, in percent.
    pub hand: i64, pub bulk_hand: i64, pub drill_productivity_pct: i64,
    /// Levels done of the technologies without a last level, by technology; and what everything done so far adds up to for the bonuses that have no field of their own.
    #[serde(default)] pub levels: Vec<u32>, #[serde(default)] pub bonus: BTreeMap<String, i64> }

#[derive(Clone, Serialize, Deserialize)]
pub struct State { pub world: World, pub player: Player, pub stats: Stats, pub research: Research, pub power: Vec<(i64, i64)>, /** What launched rockets are still to send back: when, and how many science packs. */ #[serde(default)] pub orbit: Vec<(u64, u32)>, #[serde(default)] pub combat: crate::combat::Combat, #[serde(default)] pub alerts: crate::alerts::Alerts,
    /// Machines without any power, and all machines that need it, when last counted.
    #[serde(default)] pub dark: (u32, u32),
    #[serde(default)] pub robots: crate::robots::Robots, #[serde(default)] pub garage: crate::vehicles::Garage, #[serde(default)] pub circuits: crate::circuits::Memory, #[serde(default)] pub terrain: crate::terrain::Terrain,
    #[serde(default)] pub trains: crate::trains::Trains }

/// Room in the counts for every item there is by now.
pub fn widen(p: &Protos, s: &mut State) {
    let (n, st) = (p.items.len(), &mut s.stats);
    for v in [&mut st.machine_made, &mut st.machine_used, &mut st.hand_made, &mut st.hand_mined, &mut st.science_used] { v.resize(n, 0); }
    for v in &mut st.made_by_minute { v.resize(n, 0); }
}
/// Make a game saved before something was added to the rules fit the rules as they are now.
fn catch_up(p: &Protos, s: &mut State) {
    // Rockets on their way when the silo itself still kept what they were to bring.
    let t = s.world.tick;
    for i in s.world.built.clone() { if let Some(e) = s.world.get_mut(i).filter(|e| e.back > 0) { s.orbit.push((t + e.cursor as u64, std::mem::take(&mut e.back))); e.cursor = e.cursor.min(Game::READY); } }
    s.orbit.sort();
    let t = p.techs.len();
    // The areas of a map from before maps grew.
    let (old, now) = ((OLD / 32) as usize, (SIZE / 32) as usize);
    if s.combat.areas.len() == old * old { let mut v = vec![Default::default(); now * now]; for y in 0..old { v[y * now..y * now + old].copy_from_slice(&s.combat.areas[y * old..(y + 1) * old]); } s.combat.areas = v; }
    widen(p, s);
    let r = &mut s.research;
    let was = r.done.len();
    r.done.resize(t, false); r.progress.resize(t, 0); r.levels.resize(t, 0);
    for x in r.enabled.len()..p.recipes.len() { r.enabled.push(p.recipes[x].enabled); }
    if was == t { return; }
    // Technologies done before they gave as much as they do now.
    for (i, x) in p.techs.iter().enumerate() { if r.done[i] { for u in &x.unlocks { r.enabled[*u] = true; } for (k, v) in &x.bonus { if ADDED.contains(&k.as_str()) { *r.bonus.entry(k.clone()).or_insert(0) += v; } } } }
}
/// Bonuses that came with the rest of the game and are kept in `Research::bonus`.
const ADDED: [&str; 13] = ["destroyer_damage_pct", "discharge_damage_pct", "shotgun_damage_pct", "cannon_damage_pct", "shotgun_speed_pct", "rocket_speed_pct", "cannon_speed_pct", "mine_damage_pct", "rocket_damage_pct", "braking_pct", "followers", "artillery_range_pct", "artillery_speed_pct"];

enum SlotAt { Slot(usize), Fuel }

pub struct Game { pub p: Rc<Protos>, pub s: State, pub layout: Layout, /** How the tracks join. */ pub net: crate::rails::Net, pub yard: crate::trains::Yard, pub messages: Vec<(String, u64)>, /** Things worth knowing that stay on the screen for a minute, and what the player has gained in the last seconds. */ pub news: Vec<(String, u64)>, pub gains: Vec<(Id, u32, u64)>, pub search: crate::creatures::Search, /** Turrets and radars, and the world version the list was made for. */ pub guns: (u64, Vec<u32>), pub arms: crate::ordnance::Arms, /** Values on the circuit networks. */ pub live: crate::circuits::Live }

/// Does a pump's filter keep this fluid out?
fn e_filter(s: &Setup, f: Id) -> bool { s.filters.first().map_or(s.circuit.as_ref().map_or(false, |c| c.has(crate::circuits::Op::SetFilter)), |k| *k != f) }

impl Game {
    pub fn new(p: Protos, seed: u64) -> Game {
        let p = Rc::new(p);
        let world = World::generate(&p, seed);
        let n = p.items.len();
        let player = Player::new(&p, world.start);
        let stats = Stats { machine_made: vec![0; n], machine_used: vec![0; n], hand_made: vec![0; n], hand_mined: vec![0; n], science_used: vec![0; n], ..Default::default() };
        let research = Research { done: vec![false; p.techs.len()], progress: vec![0; p.techs.len()], current: None, enabled: p.recipes.iter().map(|r| r.enabled).collect(), lab_speed_pct: 100, hand: 0, bulk_hand: 0, drill_productivity_pct: 0, levels: vec![0; p.techs.len()], bonus: Default::default() };
        let combat = crate::combat::Combat::new(&p, &world);
        let mut g = Game { p, s: State { world, player, stats, research, power: vec![], orbit: vec![], combat, alerts: Default::default(), dark: (0, 0), robots: Default::default(), garage: Default::default(), terrain: Default::default(), circuits: Default::default(), trains: Default::default() }, layout: Layout::default(), messages: vec![], news: vec![], gains: vec![], search: Default::default(), guns: Default::default(), arms: Default::default(), live: Default::default(), net: Default::default(), yard: Default::default() };
        g.load_up();
        g
    }
    pub fn from_state(mut p: Protos, mut s: State) -> Game { for b in &s.garage.more { p.add_spares(*b); } catch_up(&p, &mut s); s.player.plans.unpack(); Game { p: Rc::new(p), s, layout: Layout::default(), messages: vec![], news: vec![], gains: vec![], search: Default::default(), guns: Default::default(), arms: Default::default(), live: Default::default(), net: Default::default(), yard: Default::default() } }
    /// Say something that should not be missed.
    pub fn tell(&mut self, m: impl Into<String>) { let t = self.s.world.tick; let m = m.into(); self.news.retain(|x| x.0 != m && t - x.1 < 3600); self.news.push((m.clone(), t)); self.say(m); }
    /// Something new in the inventory, made or mined by hand.
    pub fn gained(&mut self, i: Id, n: u32) { let t = self.s.world.tick; self.gains.retain(|x| t - x.2 < 600); match self.gains.iter_mut().find(|x| x.0 == i) { Some(x) => { x.1 += n; x.2 = t; } None => self.gains.push((i, n, t)) } }
    pub fn say(&mut self, m: impl Into<String>) { let t = self.s.world.tick; let m = m.into(); self.messages.retain(|x| x.0 != m && t - x.1 < 600); self.messages.push((m, t)); }

    pub fn refresh(&mut self) { if self.layout.version != self.s.world.version { self.s.world.landfill = self.landfill().is_some(); self.layout = Layout::rebuild(&mut self.s.world, &self.p, &self.layout); if self.layout.web.any { self.hold_belts(); } self.layout.hold_all(self.s.player.plans.decon.keys()); } if self.net.version != Some(self.s.world.rail_version) { self.net = crate::rails::Net::build(&self.s.world, &self.p); } }

    pub fn first(&mut self, key: String) -> bool { let t = self.s.world.tick; if self.s.stats.firsts.contains_key(&key) { false } else { self.s.stats.firsts.insert(key, t); true } }

    /// Record that something was made, by hand or by a machine, and let it trigger technologies.
    pub fn made(&mut self, item: Id, n: u32, machine: bool) {
        let i = item as usize;
        if machine { self.s.stats.machine_made[i] += n as u64; self.s.stats.value += self.p.price[i] * n as i64; } else { self.s.stats.hand_made[i] += n as u64; }
        let p = self.p.clone();
        self.first(format!("made:{}", p.items[i].id));
        for (t, tech) in p.techs.iter().enumerate() {
            if let Some((it, need)) = tech.trigger.filter(|_| !tech.launched) {
                if it != item || self.s.research.done[t] || !tech.prereqs.iter().all(|q| self.s.research.done[*q]) { continue; }
                if self.s.stats.machine_made[i] + self.s.stats.hand_made[i] >= need as u64 { self.finish_tech(t); }
            }
        }
    }
    fn used(&mut self, item: Id, n: u32) { self.s.stats.machine_used[item as usize] += n as u64; self.s.stats.value -= self.p.price[item as usize] * n as i64; }

    /// Fuel burned: counted as used, though it adds nothing to anything.
    pub fn burned(&mut self, item: Id) { self.s.stats.machine_used[item as usize] += 1; }
    /// Water pumped or boiled away, and steam made or used up, in thousandths of a unit.
    pub fn ran(&mut self, item: Id, milli: i64, made: bool) {
        let k = &mut self.s.stats.drips[(item == self.p.steam) as usize * 2 + made as usize];
        *k += milli; let n = (*k / 1000) as u64; *k %= 1000;
        if made { self.s.stats.machine_made[item as usize] += n; } else { self.s.stats.machine_used[item as usize] += n; }
    }
    pub fn finish_tech(&mut self, t: usize) {
        let p = self.p.clone();
        let tech = &p.techs[t];
        self.s.research.done[t] = true;
        if self.s.research.current == Some(t) { self.s.research.current = None; }
        for r in &tech.unlocks { self.s.research.enabled[*r] = true; }
        for (k, v) in &tech.bonus {
            match k.as_str() {
                "mining_speed_pct" => self.s.player.mining_pct += v,
                "inventory_slots" => { let n = self.s.player.inv.len() + *v as usize; self.s.player.inv.resize(n, Stack::default()); }
                "lab_speed_pct" => self.s.research.lab_speed_pct += v,
                "hand" => self.s.research.hand += v, "bulk_hand" => self.s.research.bulk_hand += v,
                "drill_productivity_pct" => self.s.research.drill_productivity_pct += v,
                "robot_speed_pct" => self.s.robots.speed_pct += v, "robot_cargo" => self.s.robots.cargo += *v as u32, "leave_plans" => self.s.robots.leaves = true,
                "bullet_damage_pct" => self.s.combat.bullet_pct += v, "turret_damage_pct" => self.s.combat.turret_pct += v, "shooting_speed_pct" => self.s.combat.rate_pct += v,
                "laser_damage_pct" => self.s.combat.laser_pct += v, "laser_speed_pct" => self.s.combat.laser_rate_pct += v, "fire_damage_pct" => self.s.combat.fire_pct += v, "grenade_damage_pct" => self.s.combat.grenade_pct += v,
                _ => *self.s.research.bonus.entry(k.clone()).or_insert(0) += v,
            }
        }
        if tech.grow.is_some() { self.s.research.levels[t] += 1; self.s.research.done[t] = false; self.s.research.progress[t] = 0; let q = &mut self.s.player.plans.queue; if let Some(k) = q.iter().position(|k| *k == t) { q.remove(k); } }
        self.first(format!("tech:{}", tech.id));
        self.tell(format!("Research finished: {}", if tech.grow.is_some() { format!("{} {}", tech.name, self.level(t) - 1) } else { tech.name.clone() }));
        // A trigger already met by earlier production counts as soon as its prerequisites are done.
        for (u, x) in p.techs.iter().enumerate() {
            if let Some((it, need)) = x.trigger.filter(|_| !x.launched) {
                if !self.s.research.done[u] && x.prereqs.iter().all(|q| self.s.research.done[*q]) && self.s.stats.machine_made[it as usize] + self.s.stats.hand_made[it as usize] >= need as u64 { self.finish_tech(u); }
            }
        }
    }
    /// The level of an endless technology that comes next, and the units the next step of any technology takes.
    pub fn level(&self, t: usize) -> u32 { self.p.techs[t].level.unwrap_or(1) + self.s.research.levels[t] }
    pub fn cost(&self, t: usize) -> i64 { self.p.techs[t].cost(self.s.research.levels[t]) }
    /// A technology's name, with the level that comes next if it has no last one.
    pub fn tech_name(&self, t: usize) -> String { let x = &self.p.techs[t]; if x.grow.is_some() { format!("{} {}", x.name, self.level(t)) } else { x.name.clone() } }
    /// What research adds up to for a bonus without a field of its own, such as "braking_pct".
    pub fn bonus_of(&self, key: &str) -> i64 { self.s.research.bonus.get(key).copied().unwrap_or(0) }
    pub fn can_research(&self, t: usize) -> bool { !self.s.research.done[t] && self.p.techs[t].trigger.is_none() && self.p.techs[t].prereqs.iter().all(|q| self.s.research.done[*q]) }

    pub fn smelts(&self, item: Id) -> Option<usize> { self.p.recipes.iter().position(|r| r.smelt && r.solid[0].0 == item) }

    /// Speed of a machine with its modules, in thousandths of one.
    fn speed(&self, id: u32) -> i64 { let e = self.s.world.get(id).unwrap(); self.p.ents[e.p as usize].speed_pm * (100 + self.fx(id).speed) / 100 }
    pub fn fx(&self, id: u32) -> Effect { self.layout.fx.get(id as usize).copied().unwrap_or_default() }

    /// Where an entity keeps an item, and how much of it machines bring there: enough for the craft under way and all that
    /// could be finished while an inserter swings, at least two and at most a hundred.
    fn place_for(&self, e: &Ent, item: Id) -> Option<(SlotAt, u32)> {
        let p = &self.p;
        let q = &p.ents[e.p as usize];
        let fuel = q.burns(&p.items[item as usize]);
        let crafts = |ticks: i64| { let v = self.speed(e.id) * 70; ((v + ticks * 1000 - 1) / (ticks * 1000).max(1) + 1).clamp(2, 100) as u32 };
        match q.kind {
            Kind::Furnace => match self.smelts(item).filter(|r| self.s.research.enabled[*r]) { Some(r) => Some((SlotAt::Slot(0), p.recipes[r].solid[0].1 * crafts(p.recipes[r].ticks))), None => fuel.then_some((SlotAt::Fuel, 5)) },
            Kind::Assembler | Kind::Silo => {
                let r = &p.recipes[e.recipe? as usize];
                if let Some(i) = r.slot_of(item) { return Some((SlotAt::Slot(i), r.solid[i].1 * crafts(r.ticks))); }
                (q.kind == Kind::Silo && e.cursor <= Self::READY && matches!(p.items[item as usize].id.as_str(), "satellite" | "raw-fish")).then_some((SlotAt::Slot(r.solid.len()), 1))
            }
            Kind::Lab => { let i = p.packs.iter().position(|x| *x == item)?; let t = self.s.research.current.map_or(600, |t| p.techs[t].unit_ticks); Some((SlotAt::Slot(i), crafts(t * 100 / self.s.research.lab_speed_pct))) }
            Kind::Turret => p.combat.ammo_of[item as usize].map_or(false, |a| a.fits == crate::combat::Fits::Bullet).then_some((SlotAt::Slot(0), p.combat.turret.magazines)),
            Kind::Artillery => (Some(item) == p.combat.shell_item).then_some((SlotAt::Slot(0), 5.min(p.combat.artillery.holds))),
            Kind::Drill | Kind::Boiler | Kind::Inserter | Kind::Reactor => fuel.then_some((SlotAt::Fuel, 5)),
            _ => None,
        }
    }
    /// May this module go in this machine? Productivity modules work only where the product is a part of something else, and never in beacons.
    pub fn module_fits(&self, id: u32, item: Id) -> bool {
        let Some(m) = self.p.items[item as usize].module else { return false };
        let e = self.s.world.get(id).unwrap();
        let q = &self.p.ents[e.p as usize];
        q.modules > 0 && (m.productivity == 0 || (q.kind != Kind::Beacon && (q.kind != Kind::Assembler || e.recipe.map_or(true, |r| self.p.recipes[r as usize].productivity))))
    }

    /// Put items into an entity. By hand a slot fills to a whole stack; machines stop bringing once there is a small working stock.
    pub fn insert(&mut self, id: u32, item: Id, n: u32, by_hand: bool) -> u32 { self.insert_worn(id, Stack::new(item, n), by_hand) }
    /// The same for a stack that may be damaged.
    pub fn insert_worn(&mut self, id: u32, more: Stack, by_hand: bool) -> u32 {
        let Stack { item, n, .. } = more;
        let stack = self.p.stack(item);
        let Some(e) = self.s.world.get(id) else { return 0 };
        if self.p.ents[e.p as usize].kind == Kind::Pad && !by_hand { return 0; }
        if matches!(self.p.ents[e.p as usize].kind, Kind::Chest | Kind::Pad) {
            let e = self.s.world.get_mut(id).unwrap();
            let mut left = n;
            let open = if by_hand { e.slots.len() } else { e.setup.open(e.slots.len()) };
            for pass in 0..2 { for s in e.slots[..open].iter_mut() { if left > 0 && ((pass == 0 && s.n > 0 && s.item == item) || (pass == 1 && s.n == 0)) { let k = left.min(stack - s.n.min(stack)); if k > 0 { s.pour(more, k); left -= k; } } } }
            return n - left;
        }
        if self.p.ents[e.p as usize].kind == Kind::Roboport {
            let Some(at) = self.port_slots(id, item) else { return 0 };
            let mut left = n;
            for s in &mut self.s.world.get_mut(id).unwrap().slots[at] { if left > 0 && (s.n == 0 || s.item == item) { let k = left.min(stack - s.n.min(stack)); if k > 0 { s.pour(more, k); left -= k; } } }
            return n - left;
        }
        if let Some((at, cap)) = self.place_for(e, item) {
            let e = self.s.world.get_mut(id).unwrap();
            let most = if self.p.ents[e.p as usize].kind == Kind::Artillery { self.p.combat.artillery.holds } else { stack.max(cap) };
            let s = match at { SlotAt::Slot(i) => &mut e.slots[i], SlotAt::Fuel => &mut e.fuel };
            if s.n > 0 && s.item != item { return 0; }
            // A hand that arrives while there is room empties itself.
            let k = if cap == 1 { n.min(1 - s.n.min(1)) } else if by_hand { n.min(most.saturating_sub(s.n)) } else if s.n < cap { n } else { 0 };
            if k > 0 { s.pour(more, k); }
            return k;
        }
        if by_hand && self.module_fits(id, item) {
            let mut left = n;
            for m in self.s.world.get_mut(id).unwrap().mods.iter_mut() { if left > 0 && m.n == 0 { *m = Stack::new(item, 1); left -= 1; } }
            if left < n { self.s.world.version += 1; }
            return n - left;
        }
        0
    }

    /// Hand a stack to a building the quick way: better modules also take the place of lesser ones of their kind, which come back. Returns how many went in.
    pub fn hand_in(&mut self, id: u32, more: Stack) -> u32 {
        let mut k = self.insert_worn(id, more, true);
        // A machine that uses modules as an ingredient, or a chest, takes them as such.
        let p = self.p.clone();
        let rank = |i: Id| { let s = p.items[i as usize].id.as_str(); p.items[i as usize].module.map(|_| match s.rsplit_once('-') { Some((a, n)) if n.parse::<u32>().is_ok() => (a, n.parse::<u32>().unwrap()), _ => (s, 1) }) };
        let (Some(new), true) = (rank(more.item), self.s.world.get(id).is_some()) else { return k };
        if !self.module_fits(id, more.item) || self.place_for(self.s.world.get(id).unwrap(), more.item).is_some() { return k; }
        for j in 0..self.s.world.get(id).unwrap().mods.len() {
            if k >= more.n { break; }
            let old = self.s.world.get(id).unwrap().mods[j];
            if old.n == 0 || !rank(old.item).map_or(false, |o| o.0 == new.0 && o.1 < new.1) || self.s.player.stow(&p, old) == 0 { continue; }
            self.s.world.get_mut(id).unwrap().mods[j] = Stack::new(more.item, 1); self.s.world.version += 1; k += 1;
        }
        k
    }

    /// Why nothing of this item could be put in by hand.
    pub fn why_not(&self, id: u32, item: Id) -> String {
        let p = &self.p;
        let Some(e) = self.s.world.get(id) else { return String::new() };
        let q = &p.ents[e.p as usize];
        let (what, into) = (&p.items[item as usize].name, q.name.to_lowercase());
        let no = format!("{what} does not go in the {into}");
        if matches!(q.kind, Kind::Chest | Kind::Pad) { return format!("{no}: it is full"); }
        if q.kind == Kind::Roboport { return if self.port_slots(id, item).is_some() { format!("{no}: it is full") } else { format!("{no}: it holds robots and repair packs") }; }
        if let Some((at, _)) = self.place_for(e, item) {
            let (s, slot) = match at { SlotAt::Slot(i) => (&e.slots[i], "it"), SlotAt::Fuel => (&e.fuel, "its fuel slot") };
            return if s.item != item { format!("{no}: {slot} already holds {}", p.items[s.item as usize].name.to_lowercase()) } else { format!("{no}: {slot} is full, with {} of them", s.n) };
        }
        if self.module_fits(id, item) { return format!("{no}: its module slots are full"); }
        if q.modules > 0 && p.items[item as usize].module.map_or(false, |m| m.productivity > 0) {
            if q.kind == Kind::Beacon { return format!("{no}: a beacon can't pass on productivity"); }
            return match e.recipe { Some(r) => format!("{no}: productivity modules only work on intermediate products, and {} is not one", p.recipes[r as usize].name.to_lowercase()), None => format!("{no}: productivity modules only work on intermediate products") };
        }
        if q.kind == Kind::Assembler { return match e.recipe { None => format!("{no}: it has no recipe yet, click it to choose one"), Some(r) => format!("{no}: it is making {}, which does not use that", p.recipes[r as usize].name.to_lowercase()) }; }
        no
    }

    /// Would an inserter's drop spot take this item now? Used before picking it up.
    fn wants(&self, x: i32, y: i32, item: Id) -> bool {
        if let Some(c) = self.docked(x, y) { return self.coach(c).map_or(false, |c| self.car_room(c, item, false) > 0); }
        let Some(e) = self.s.world.at(x, y) else { return self.car_wants(x, y, item).unwrap_or(!self.s.world.is_water(x, y) && self.s.world.rails_on(x, y).is_empty() && self.s.player.plans.ghost_at(x, y).is_none()) };
        let room = |s: &Stack, cap: u32| s.n == 0 || (s.item == item && s.n < cap);
        let k = self.p.ents[e.p as usize].kind;
        if is_belt(k) { return true; }
        if k == Kind::Chest { return e.slots[..e.setup.open(e.slots.len())].iter().any(|s| room(s, self.p.stack(item))); }
        if k == Kind::Roboport { return self.port_slots(e.id, item).map_or(false, |at| e.slots[at].iter().any(|s| room(s, self.p.stack(item)))); }
        self.place_for(e, item).map_or(false, |(at, cap)| room(match at { SlotAt::Slot(i) => &e.slots[i], SlotAt::Fuel => &e.fuel }, cap))
    }

    /// Put items down at a tile: into whatever stands there, or one of them onto a belt or the ground. `dir` is the direction of the throw. Returns how many went.
    fn put_down(&mut self, x: i32, y: i32, more: Stack, dir: u8, near: bool) -> u32 {
        let Stack { item, n, .. } = more;
        let id = self.s.world.id_at(x, y);
        if id == 0 {
            if let Some(c) = self.docked(x, y) { return self.load_coach(c, item, n, false); }
            if let Some(k) = self.car_put(x, y, more) { return k; }
            if self.s.world.is_water(x, y) || !self.s.world.rails_on(x, y).is_empty() || self.s.world.ground.contains_key(&(x, y)) { return 0; }
            self.s.world.ground.insert((x, y), item);
            return 1;
        }
        let e = self.s.world.get(id).unwrap();
        if is_belt(self.p.ents[e.p as usize].kind) {
            let t = track_at(&self.p, e, x, y);
            // The far lane, seen from the hand; the right-hand lane when in line with the belt. Drills use the near lane.
            // On a curve it is the side of the curve away from the hand, whichever way that is.
            let bend = crate::layout::bend(&self.s.world, &self.p, e);
            let lane = if let (Some(from), true) = (bend, e.dir % 2 == dir % 2) { let inner = if (from + 3) % 4 == e.dir { 0 } else { 1 }; if (dir == e.dir) != near { inner } else { 1 - inner } }
                else if e.dir % 2 == dir % 2 { 1 } else { let left_is_away = (e.dir + 3) % 4 == dir; if left_is_away != near { 0 } else { 1 } };
            let len = if e.tracks.len() == 2 { belts::MID } else { self.layout.link_ix.get(&(id, t)).map_or(T, |i| self.layout.links[i].len[lane]) };
            let speed = self.p.ents[self.s.world.get(id).unwrap().p as usize].speed as i32;
            let on = &mut self.s.world.get_mut(id).unwrap().tracks[t].lanes[lane];
            let k = if near { belts::drop_on(on, item, len) } else { belts::let_go(on, item, len, speed) } as u32;
            if k > 0 && self.wired(id) { self.s.world.entered.push((id, item)); }
            return k;
        }
        // An inserter looks for room before it picks up. If another has filled it by the time this one arrives, it puts its things in all the same,
        // up to a whole stack: otherwise two inserters at one laboratory could leave a hand holding a pack for good.
        if !near { if let Some((at, cap)) = self.place_for(e, item).filter(|x| x.1 > 1) {
            let stack = self.p.stack(item).max(cap);
            let e = self.s.world.get_mut(id).unwrap();
            let s = match at { SlotAt::Slot(i) => &mut e.slots[i], SlotAt::Fuel => &mut e.fuel };
            if s.n > 0 && s.item != item { return 0; }
            let k = if s.n < cap { n } else { n.min(stack.saturating_sub(s.n)) };
            if k > 0 { s.pour(more, k); }
            return k;
        } }
        self.insert_worn(id, more, false)
    }

    /// Take one item an inserter can use from a tile.
    fn pick_up(&mut self, x: i32, y: i32, dir: u8, ok: &dyn Fn(&Game, Id) -> bool) -> Option<Stack> {
        let id = self.s.world.id_at(x, y);
        if id == 0 { if let Some(i) = self.car_take(x, y, ok) { return Some(i); } }
        // Inserters catch fish that swim under the hand.
        if id == 0 && self.s.world.is_water(x, y) {
            let fish = self.p.find_item("raw-fish").filter(|f| ok(self, *f))?;
            let i = self.fish_on(x, y)?;
            self.lose_fish(i);
            self.made(fish, 1, false);
            return Some(Stack::new(fish, 1));
        }
        if id == 0 { if let Some(c) = self.docked(x, y) { return self.unload_car(c, ok).map(|i| Stack::new(i, 1)); } let it = *self.s.world.ground.get(&(x, y))?; if ok(self, it) { self.s.world.ground.remove(&(x, y)); return Some(Stack::new(it, 1)); } return None; }
        let e = self.s.world.get(id).unwrap();
        let kind = self.p.ents[e.p as usize].kind;
        if is_belt(kind) {
            let t = track_at(&self.p, e, x, y);
            let first = if e.dir % 2 == dir % 2 || crate::layout::bend(&self.s.world, &self.p, e).is_some() { 0 } else if (e.dir + 3) % 4 == dir { 0 } else { 1 };
            for lane in [first, 1 - first] {
                let hit = e.tracks[t].lanes[lane].iter().position(|(it, pos)| *pos < T && ok(self, *it));
                if let Some(j) = hit { return Some(Stack::new(self.s.world.get_mut(id).unwrap().tracks[t].lanes[lane].remove(j).0, 1)); }
            }
            return None;
        }
        // Fuel can be handed on from boiler to boiler.
        if kind == Kind::Boiler { if e.fuel.n == 0 || !ok(self, e.fuel.item) { return None; } let e = self.s.world.get_mut(id).unwrap(); e.fuel.n -= 1; return Some(e.fuel.some(1)); }
        let from_out = matches!(kind, Kind::Furnace | Kind::Assembler | Kind::Silo | Kind::Reactor);
        if !from_out && !matches!(kind, Kind::Chest | Kind::Pad | Kind::Lab | Kind::Roboport | Kind::Artillery | Kind::Turret) { return None; }
        let list = if from_out { &e.out } else { &e.slots };
        let j = list.iter().position(|s| s.n > 0 && (kind != Kind::Roboport || self.p.items[s.item as usize].robot.is_some()) && ok(self, s.item))?;
        let e = self.s.world.get_mut(id).unwrap();
        let s = if from_out { &mut e.out[j] } else { &mut e.slots[j] };
        s.n -= 1;
        Some(s.some(1))
    }

    /// Draw `j` joules from a burner's fuel. Returns false when it has run dry.
    fn burn(&mut self, id: u32, j: i64) -> bool {
        let p = self.p.clone();
        let e = self.s.world.get_mut(id).unwrap();
        if e.energy < j && e.fuel.n > 0 { let f = p.items[e.fuel.item as usize].fuel_j; e.energy += f; e.energy_max = f; e.fuel.n -= 1; let i = e.fuel.item; self.burned(i); }
        let e = self.s.world.get_mut(id).unwrap();
        if e.energy < j { return false; }
        e.energy -= j;
        true
    }

    pub fn tick(&mut self) {
        self.stock_spares();
        self.refresh();
        self.s.world.tick += 1;
        self.circuits_heed();
        self.player_tick();
        self.vehicles_tick();
        self.refresh();
        let sat = self.power_tick();
        self.heat_tick();
        if self.s.world.tick % 60 == 0 { self.watch_power(&sat); }
        let ids = self.layout.works.clone();
        for id in ids {
            let e = self.s.world.get(id).unwrap();
            let q = e.p as usize;
            // What is marked for removal stops at once, but for the turrets.
            if self.s.player.plans.decon.contains_key(&id) && self.p.ents[q].kind != Kind::Laser { let e = self.s.world.get_mut(id).unwrap(); e.status = Status::Marked; e.active = false; continue; }
            if self.off(id) { let e = self.s.world.get_mut(id).unwrap(); e.status = Status::Disabled; continue; }
            // Share of full speed this machine's power allows, in thousandths.
            let s = if self.p.ents[q].wired() { self.supplied(id, &sat) } else { 1000 };
            match self.p.ents[q].kind {
                Kind::Inserter => self.inserter(id, s), Kind::Pump => self.pump(id), Kind::Boiler => self.boiler(id), Kind::Reactor => self.reactor(id), Kind::Exchanger => self.exchanger(id), Kind::Drill => self.drill(id, s),
                Kind::Furnace => self.furnace(id, s), Kind::Assembler => self.assembler(id, s), Kind::Lab => self.lab(id, s), Kind::Pumpjack => self.pumpjack(id, s), Kind::Mover => self.mover(id, s), Kind::Silo => self.silo(id, s),
                Kind::Radar => { self.steady(id, s); self.radar(id, s); } Kind::Pad => self.pad_view(id), Kind::Roboport => self.port_power(id, s), Kind::Beacon => { self.steady(id, s); let e = self.s.world.get_mut(id).unwrap(); let dark = (s == 0) as i32; if e.phase != dark { e.phase = dark; self.s.world.version += 1; } } Kind::Lamp | Kind::Combinator | Kind::Speaker => self.steady(id, s), Kind::Laser => self.charge(id, s), _ => {}
            }
        }
        belts::step(&mut self.s.world, &mut self.layout);
        self.trains_tick();
        self.combat_tick();
        self.robots_tick(); self.alerts_tick(); self.landings();
        self.squad_tick();
        self.terrain_tick();
        self.circuits_settle(&sat);
        if self.s.world.tick % 3600 == 0 {
            let st = &mut self.s.stats;
            st.value_by_minute.push(st.value);
            let made = (0..st.machine_made.len()).map(|i| st.machine_made[i] + st.hand_made[i]).collect();
            st.made_by_minute.push(made);
        }
    }

    /// Joules a tick an entity asks of its network.
    pub fn draw(&self, e: &Ent) -> i64 {
        let q = &self.p.ents[e.p as usize];
        if q.burner { return 0; }
        if self.off(e.id) { return if q.kind == Kind::Lamp { 0 } else { q.drain }; }
        match q.kind {
            Kind::Inserter | Kind::Drill | Kind::Furnace | Kind::Assembler | Kind::Lab | Kind::Pumpjack | Kind::Mover | Kind::Silo => q.drain + if e.active { q.power * (100 + self.fx(e.id).power) / 100 } else { 0 },
            Kind::Beacon => q.drain, Kind::Radar => q.power, Kind::Roboport => q.drain + (q.store - e.energy).clamp(0, q.power), Kind::Laser => q.drain + self.laser_draw(e), Kind::Lamp => if self.lit(e) { q.power } else { 0 }, Kind::Combinator | Kind::Speaker => q.power,
            _ => 0,
        }
    }

    /// Share out power on each network and return how much of the demand is met (thousandths). The sun is used first, then
    /// steam, and accumulators last; what is left over charges them.
    /// Say so when machines that had power lose it: they fall silent in the real game, and here nobody can hear that.
    fn watch_power(&mut self, sat: &[i64]) {
        let (px, py) = self.s.player.tile();
        let (mut dark, mut all, mut near) = (0, 0, (i32::MAX, 0, 0));
        for e in self.layout.electric.iter().filter_map(|i| self.s.world.get(*i)) {
            let q = &self.p.ents[e.p as usize];
            if !q.wired() || q.turns_steam() || matches!(q.kind, Kind::Solar | Kind::Accumulator) { continue; }
            all += 1;
            if self.supplied(e.id, sat) > 0 { continue; }
            dark += 1;
            let (dx, dy) = (e.x + e.w / 2 - px, e.y + e.h / 2 - py);
            near = near.min((dx.abs() + dy.abs(), dx, dy));
        }
        let was = std::mem::replace(&mut self.s.dark, (dark, all));
        let lost = dark as i32 - was.0 as i32 - (all as i32 - was.1 as i32).max(0);
        if lost > 0 {
            let (_, dx, dy) = near;
            self.tell(format!("{lost} machine{} lost power. The nearest without it: {} {}, {} {}", if lost == 1 { " has" } else { "s have" }, dx.abs(), if dx < 0 { "west" } else { "east" }, dy.abs(), if dy < 0 { "north" } else { "south" }));
        }
    }
    /// How much of what it asks for an entity gets, in thousandths: the best that any of its networks offers.
    fn supplied(&self, id: u32, sat: &[i64]) -> i64 {
        self.layout.nets_of(id).iter().map(|n| sat[*n as usize]).max().unwrap_or(0)
    }
    /// Whatever stands in the reach of several networks shares itself out evenly: what it asks for over those that have power.
    fn power_tick(&mut self) -> Vec<i64> {
        let p = self.p.clone();
        let n = self.layout.nets;
        let sun = daylight(self.s.world.tick);
        let z = || vec![0i64; n];
        let (mut need, mut solar, mut steam, mut store, mut room) = (z(), z(), z(), z(), z());
        let mut engines: Vec<(u32, usize, usize, i64, i64)> = vec![];
        let mut cells: Vec<(u32, usize, i64, i64)> = vec![];
        let mut panels: Vec<u32> = vec![];
        let mut spare: BTreeMap<usize, i64> = BTreeMap::new();
        for e in self.layout.electric.iter().filter_map(|i| self.s.world.get(*i)) {
            let q = &p.ents[e.p as usize];
            let nets = self.layout.nets_of(e.id);
            let parts = nets.len().max(1) as i64;
            match q.kind {
                Kind::Engine | Kind::Turbine => {
                    let Some(s) = self.layout.seg_of.get(&(e.id, 0)) else { continue };
                    let seg = &self.layout.segs[s];
                    let left = spare.entry(s).or_insert(if seg.fluid == Some(p.steam) && !seg.long { seg.amount } else { 0 });
                    // An engine makes no use of heat above 165 degrees, a turbine none above 500; both take the same amount of steam whatever its heat.
                    let top = if q.kind == Kind::Turbine { HOT_J } else { STEAM_J };
                    let (most, j) = ((*left).min(q.power / top) / parts, seg.warmth().min(top));
                    for net in nets { *left -= most; steam[*net as usize] += most * j; engines.push((e.id, *net as usize, s, most, j)); }
                    if nets.is_empty() { engines.push((e.id, usize::MAX, s, most, j)); }
                }
                Kind::Solar => { for net in nets { solar[*net as usize] += q.power * sun / 1000 / parts; } panels.push(e.id); }
                Kind::Accumulator => { let (d, c) = ((e.energy / parts).min(q.power), ((q.store - e.energy) / parts).min(q.power)); for net in nets { store[*net as usize] += d; room[*net as usize] += c; cells.push((e.id, *net as usize, d, c)); } if nets.is_empty() { cells.push((e.id, usize::MAX, d, c)); } }
                _ if nets.len() < 2 => for net in nets { need[*net as usize] += self.draw(e); },
                _ => {
                    let live: Vec<i32> = nets.iter().copied().filter(|n| self.s.power.get(*n as usize).map_or(false, |x| x.1 > 0)).collect();
                    let on = if live.is_empty() { &nets[..1] } else { &live[..] };
                    for net in on { need[*net as usize] += self.draw(e) / on.len() as i64; }
                }
            }
        }
        // What the engines must make and what accumulators give (or take, below zero).
        let burn: Vec<i64> = (0..n).map(|i| (need[i] + room[i] - solar[i]).clamp(0, steam[i])).collect();
        let give: Vec<i64> = (0..n).map(|i| { let left = need[i] - solar[i] - burn[i]; if left > 0 { left.min(store[i]) } else { left.max(-room[i]) } }).collect();
        let mut last = 0;
        for (id, k, s, most, j) in engines {
            let more = std::mem::replace(&mut last, id) == id;
            let e = self.s.world.get_mut(id).unwrap();
            if k == usize::MAX { e.status = Status::NoPower; e.prog = 0; continue; }
            let use_ = if steam[k] > 0 { most * burn[k] / steam[k] } else { 0 };
            let g = &mut self.layout.segs[s]; let use_ = use_.min(g.amount); g.take(use_); self.ran(p.steam, use_, false);
            let e = self.s.world.get_mut(id).unwrap();
            if !more { e.prog = 0; }
            e.prog += use_ * j * 60; // watts now, for the information panel
            e.status = if most == 0 { Status::NoSteam } else if e.prog > 0 { Status::Working } else { Status::Idle };
        }
        for id in panels { let on = self.layout.net[id as usize] >= 0; let e = self.s.world.get_mut(id).unwrap(); e.prog = p.ents[e.p as usize].power * sun / 1000 * 60; e.status = if !on { Status::NoPower } else if sun > 0 { Status::Working } else { Status::Idle }; }
        last = 0;
        for (id, k, d, c) in cells {
            let more = std::mem::replace(&mut last, id) == id;
            let e = self.s.world.get_mut(id).unwrap();
            if k == usize::MAX { e.status = Status::NoPower; continue; }
            let was = if more { e.prog } else { 0 };
            e.prog = if give[k] > 0 { give[k] * d / store[k].max(1) } else { give[k] * c / room[k].max(1) };
            e.energy -= e.prog;
            e.prog = e.prog * 60 + was;
            e.status = if e.prog != 0 { Status::Working } else { Status::Idle };
        }
        self.s.power = (0..n).map(|i| (need[i] * 60, (solar[i] + steam[i] + store[i]) * 60)).collect();
        (0..n).map(|i| { let can = solar[i] + steam[i] + store[i]; if need[i] == 0 { if can > 0 { 1000 } else { 0 } } else { (can * 1000 / need[i]).min(1000) } }).collect()
    }

    fn no_power(&mut self, id: u32) { let on = self.layout.net[id as usize] >= 0; self.s.world.get_mut(id).unwrap().status = if on { Status::LowPower } else { Status::NoPower }; }
    /// Things that only need to be switched on.
    fn steady(&mut self, id: u32, s: i64) {
        let q = &self.p.ents[self.s.world.get(id).unwrap().p as usize];
        if q.power == 0 && q.drain == 0 { self.s.world.get_mut(id).unwrap().status = Status::Working; return; }
        if s == 0 { self.no_power(id); return; }
        let lamp_off = { let e = self.s.world.get(id).unwrap(); self.p.ents[e.p as usize].kind == Kind::Lamp && !self.lit(e) };
        if s > 0 && self.p.ents[self.s.world.get(id).unwrap().p as usize].power == 0 { self.s.world.get_mut(id).unwrap().status = Status::Working; return; }
        self.s.world.get_mut(id).unwrap().status = if lamp_off { Status::Idle } else if s < 1000 { Status::LowPower } else { Status::Working };
    }
    /// A landing pad keeps the land around it on the map, without power.
    fn pad_view(&mut self, id: u32) {
        let e = self.s.world.get_mut(id).unwrap();
        e.prog += 1;
        if e.prog % 60 != 1 { return; }
        let (cx, cy) = ((e.x + 4) / 32, (e.y + 4) / 32);
        for y in -4..=4 { for x in -4..=4 { self.s.world.chart_one(cx + x, cy + y); } }
    }
    /// A radar looks at the areas around it about once a second, less often when it is short of power, and at one far off
    /// every half minute or so: those never seen first, round from the top left, then whichever was seen longest ago.
    fn radar(&mut self, id: u32, s: i64) {
        let e = self.s.world.get_mut(id).unwrap();
        e.prog += s; e.phase += s as i32;
        let (near, far) = (e.phase >= 50_000, e.prog >= 2_000_000);
        if near { e.phase = 0; }
        if far { e.prog = 0; }
        let (cx, cy) = (e.x / 32, e.y / 32);
        let w = &mut self.s.world;
        if near { for y in -3..=3 { for x in -3..=3 { w.chart_one(cx + x, cy + y); } } }
        if !far { return; }
        let on = |q: &(i32, i32)| World::ix((cx + q.0) * 32, (cy + q.1) * 32).is_some();
        let ring = |r: i32| (0..8 * r).map(move |i| { let k = i % (2 * r); match i / (2 * r) { 0 => (k - r, -r), 1 => (r, k - r), 2 => (r - k, r), _ => (-r, r - k) } });
        let dark = (4..=14).rev().flat_map(ring).filter(on).find(|q| !w.is_charted((cx + q.0) * 32, (cy + q.1) * 32));
        let next = dark.or_else(|| (4..=14).rev().flat_map(ring).filter(on).min_by_key(|q| w.last_seen((cx + q.0) * 32, (cy + q.1) * 32)));
        if let Some((x, y)) = next { w.chart_one(cx + x, cy + y); }
    }

    // ---- fluids ----

    fn pump(&mut self, id: u32) {
        let rate = self.p.ents[self.s.world.get(id).unwrap().p as usize].rate * 1000 / 60;
        let mut st = Status::Working;
        if let Some(s) = self.layout.seg_of.get(&(id, 0)) { let g = &mut self.layout.segs[s]; if g.long { st = Status::TooLong; } else if g.fluid == Some(self.p.water) { let k = rate.min(g.cap - g.amount).max(0); g.amount += k; let w = self.p.water; self.ran(w, k, true); } else { st = Status::WrongFluid; } }
        self.s.world.get_mut(id).unwrap().status = st;
    }

    fn boiler(&mut self, id: u32) {
        let (Some(a), Some(b)) = (self.layout.seg_of.get(&(id, 0)), self.layout.seg_of.get(&(id, 1))) else { return };
        let power = self.p.ents[self.s.world.get(id).unwrap().p as usize].power;
        let steam = power / STEAM_J; // ten units of steam from each unit of water
        let (sa, sb) = (&self.layout.segs[a], &self.layout.segs[b]);
        let status = if (sa.amount > 0 && sa.fluid != Some(self.p.water)) || (sb.amount > 0 && sb.fluid != Some(self.p.steam)) { Status::WrongFluid }
            else if sa.amount < steam / 10 { Status::NoWater }
            else if sb.amount + steam > sb.cap { Status::OutputFull }
            else if !self.burn(id, power) { Status::NoFuel }
            else { self.layout.segs[a].take(steam / 10); self.layout.segs[b].put(self.p.steam, steam, steam * STEAM_J); let (w, v) = (self.p.water, self.p.steam); self.ran(w, steam / 10, false); self.ran(v, steam, true); Status::Working };
        self.s.world.get_mut(id).unwrap().status = status;
    }

    /// Fill a machine's fluid box from the pipe it opens onto, up to `cap`. False if that pipe holds something else.
    fn draw_in(&mut self, id: u32, b: usize, f: Id, cap: i64, most: i64) -> bool {
        let Some(s) = self.layout.seg_of.get(&(id, b)) else { return true };
        let g = &mut self.layout.segs[s];
        if g.amount == 0 { return true; }
        if g.fluid != Some(f) { return false; }
        let e = self.s.world.get_mut(id).unwrap();
        let q = &mut e.fl[b];
        let k = g.amount.min(most).min(g.gives()).min(cap - q.1).max(0);
        *q = (f, q.1 + k);
        let hot = g.take(k); if self.p.ents[e.p as usize].kind == Kind::Mover { e.hot += hot; }
        true
    }
    /// Empty a machine's fluid box into the pipe it opens onto. `tap` is the opening, where that differs from the box.
    fn let_out(&mut self, id: u32, b: usize, tap: usize, most: i64) -> bool {
        let Some(s) = self.layout.seg_of.get(&(id, tap)) else { return true };
        let g = &mut self.layout.segs[s];
        let e = self.s.world.get_mut(id).unwrap();
        let q = &mut e.fl[b];
        if q.1 == 0 { return true; }
        if g.amount > 0 && g.fluid != Some(q.0) { return false; }
        let k = q.1.min(most).min(g.accepts()).min(g.cap - g.amount).max(0);
        let hot = (e.hot as i128 * k as i128 / q.1 as i128) as i64;
        g.put(q.0, k, hot); q.1 -= k; e.hot -= hot;
        true
    }

    fn mover(&mut self, id: u32, s: i64) {
        let q = &self.p.clone().ents[self.s.world.get(id).unwrap().p as usize];
        if s == 0 { self.no_power(id); return; }
        let most = q.rate * 1000 / 60 * s / 1000;
        let mut ok = true;
        let set = self.s.world.get(id).unwrap().setup.clone();
        if let Some(k) = self.pump_car(id, false, most, q.fluid * 1000, &|f| e_filter(&set, f)) { ok = k; }
        else if let Some(g) = self.layout.seg_of.get(&(id, 0)) { if let Some(f) = self.layout.segs[g].fluid {
            let have = self.s.world.get(id).unwrap().fl[0];
            if e_filter(&self.s.world.get(id).unwrap().setup, f) { ok = have.1 > 0; } else if have.1 == 0 || have.0 == f { ok &= self.draw_in(id, 0, f, q.fluid * 1000, most); } else { ok = false; }
        } }
        let before = self.s.world.get(id).unwrap().fl[0].1;
        ok &= match self.pump_car(id, true, most, 0, &|_| false) { Some(k) => k, None => self.let_out(id, 0, 1, most) };
        let e = self.s.world.get_mut(id).unwrap();
        e.active = e.fl[0].1 < before;
        e.status = if !ok { Status::WrongFluid } else if e.active { Status::Working } else if e.fl[0].1 > 0 { Status::OutputFull } else { Status::NoFluid };
    }

    /// How rich the well under a pumpjack is, in percent of ten units a second.
    pub fn well(&self, e: &Ent) -> i64 { World::ix(e.x + 1, e.y + 1).map_or(0, |i| (self.s.world.ore[i].n / 300) as i64) }
    fn pumpjack(&mut self, id: u32, s: i64) {
        let ok = self.let_out(id, 0, 0, 200_000);
        let e = self.s.world.get(id).unwrap();
        let q = &self.p.ents[e.p as usize];
        let (rate, i) = (q.rate, World::ix(e.x + 1, e.y + 1).unwrap());
        let fx = self.fx(id);
        let give = rate * self.s.world.ore[i].n as i64 / 30; // thousandths of a unit in each one-second cycle
        let full = e.fl[0].1 + give > 1_000_000.max(give);
        let e = self.s.world.get_mut(id).unwrap();
        e.active = !full && give > 0;
        if give == 0 { e.status = Status::NoResources; return; }
        if !ok { e.status = Status::WrongFluid; return; }
        if full { e.status = Status::OutputFull; return; }
        if s == 0 { self.no_power(id); return; }
        e.status = if s < 1000 { Status::LowPower } else { Status::Working };
        e.prog += s * (100 + fx.speed) / 100;
        if e.prog < 60_000 { return; }
        e.prog -= 60_000;
        let (item, free) = (self.p.crude, fx.productivity + self.s.research.drill_productivity_pct);
        let give = give * (100 + free) / 100;
        // `bonus` holds the part of a unit not yet counted as made.
        let e = self.s.world.get_mut(id).unwrap();
        e.fl[0] = (item, e.fl[0].1 + give);
        let whole = (e.bonus + give) / 1000; e.bonus = (e.bonus + give) % 1000;
        // Wells run down to a fifth of what they first gave, but never below a fifth of full yield.
        let now = self.s.world.ore[i].n;
        let first = *self.s.world.wells.entry((i as i32 % SIZE, i as i32 / SIZE)).or_insert(now);
        if now > (first / 5).max(6000) { self.s.world.ore[i].n -= 1; }
        self.made(item, whole as u32, true);
    }

    /// Ore tiles under a drill's reach.
    pub fn drill_area(&self, pid: Id, x: i32, y: i32) -> (i32, i32, i32) { let q = &self.p.ents[pid as usize]; let o = (q.area - q.w) / 2; (x - o, y - o, q.area) }
    pub fn drill_out(&self, pid: Id, x: i32, y: i32, dir: u8) -> (i32, i32) {
        let w = self.p.ents[pid as usize].w;
        if w == 2 { match dir { 0 => (x, y - 1), 1 => (x + 2, y), 2 => (x + 1, y + 2), _ => (x - 1, y + 1) } } else { let c = w / 2; match dir { 0 => (x + c, y - 1), 1 => (x + w, y + c), 2 => (x + c, y + w), _ => (x - 1, y + c) } }
    }
    fn drill(&mut self, id: u32, s: i64) {
        let (pid, x, y, dir, held) = { let e = self.s.world.get(id).unwrap(); (e.p, e.x, e.y, e.dir, e.held) };
        let (speed, power, burner, fx) = { let q = &self.p.ents[pid as usize]; (self.speed(id), q.power, q.burner, self.fx(id)) };
        if held.n > 0 {
            let (ox, oy) = self.drill_out(pid, x, y, dir);
            if self.put_down(ox, oy, held.some(1), dir, true) == 1 { self.s.world.get_mut(id).unwrap().held.n -= 1; if held.n > 1 { return; } }
            else { let e = self.s.world.get_mut(id).unwrap(); e.status = Status::OutputFull; e.active = false; return; }
        }
        let (ax, ay, a) = self.drill_area(pid, x, y);
        let start = self.s.world.get(id).unwrap().cursor as i32;
        let spot = (0..a * a).map(|k| (start + k) % (a * a)).find(|k| World::ix(ax + k % a, ay + k / a).map_or(false, |i| self.s.world.ore[i].n > 0 && self.p.drills(pid, self.s.world.ore[i].item)));
        let Some(k) = spot else { let e = self.s.world.get_mut(id).unwrap(); e.status = Status::NoResources; e.active = false; return };
        // Uranium: a unit of acid for each piece of ore, whatever productivity adds.
        let acid = self.s.world.ore[World::ix(ax + k % a, ay + k / a).unwrap()].item == self.p.uranium;
        if acid && !self.layout.seg_of.get(&(id, 0)).map_or(false, |s| { let g = &self.layout.segs[s]; g.fluid == Some(self.p.acid) && g.amount >= 1000 && !g.long }) {
            let long = self.layout.seg_of.get(&(id, 0)).map_or(false, |s| self.layout.segs[s].long);
            let e = self.s.world.get_mut(id).unwrap(); e.status = if long { Status::TooLong } else { Status::NoAcid }; e.active = false; return;
        }
        self.s.world.get_mut(id).unwrap().active = true;
        if burner { if !self.burn(id, power) { self.s.world.get_mut(id).unwrap().status = Status::NoFuel; return; } }
        else if s == 0 { self.no_power(id); return; }
        let e = self.s.world.get_mut(id).unwrap();
        e.status = if s < 1000 { Status::LowPower } else { Status::Working };
        e.prog += speed * s / 1000;
        let need = if acid { 120_000 } else { 60_000 };
        if e.prog >= need {
            e.prog -= need;
            e.cursor = ((k + 1) % (a * a)) as u32;
            let i = World::ix(ax + k % a, ay + k / a).unwrap();
            let item = self.s.world.ore[i].item;
            self.s.world.ore[i].n -= 1;
            if acid { let s = self.layout.seg_of.get(&(id, 0)).unwrap(); self.layout.segs[s].take(1000); self.used(self.p.acid, 1); }
            let free = self.bonus(id, fx.productivity + self.s.research.drill_productivity_pct);
            self.s.world.get_mut(id).unwrap().held = Stack::new(item, 1 + free);
            self.made(item, 1 + free, true);
        }
    }

    /// Count a finished craft towards the free ones productivity gives, and return how many are due now.
    fn bonus(&mut self, id: u32, pct: i64) -> u32 { if pct == 0 { return 0; } let e = self.s.world.get_mut(id).unwrap(); e.bonus += pct * 100; let k = e.bonus / 10_000; e.bonus %= 10_000; k as u32 }

    fn furnace(&mut self, id: u32, s: i64) {
        let p = self.p.clone();
        let e = self.s.world.get(id).unwrap();
        let q = &p.ents[e.p as usize];
        if !e.active {
            let Some(r) = e.slots[0].get().and_then(|i| self.smelts(i)) else { let e = self.s.world.get_mut(id).unwrap(); e.status = Status::NoIngredients; e.prog = 0; return };
            let rec = &p.recipes[r];
            let status = if e.slots[0].n < rec.solid[0].1 { Some(Status::NoIngredients) }
                else if e.out[0].n > 0 && (e.out[0].item != rec.item || e.out[0].n + rec.count > p.stack(rec.item)) { Some(Status::OutputFull) }
                else if q.burner && e.energy < q.power && e.fuel.n == 0 { Some(Status::NoFuel) } else { None };
            let (item, n) = rec.solid[0];
            if status.is_none() && !q.burner && s == 0 { self.no_power(id); return; }
            let e = self.s.world.get_mut(id).unwrap();
            if let Some(st) = status { e.status = st; e.prog = 0; return; }
            if e.recipe != Some(r as u16) { e.bonus = 0; }
            e.slots[0].n -= n; e.recipe = Some(r as u16); e.active = true;
            self.used(item, n);
        }
        if q.burner { if !self.burn(id, q.power) { self.s.world.get_mut(id).unwrap().status = Status::NoFuel; return; } }
        else if s == 0 { self.no_power(id); return; }
        self.craft_step(id, s);
    }
    /// Advance a craft in progress and hand over the products when it is done. Returns how many crafts were finished, free ones included.
    fn craft_step(&mut self, id: u32, s: i64) -> u32 {
        let p = self.p.clone();
        let step = self.speed(id) * s / 1000;
        let e = self.s.world.get_mut(id).unwrap();
        e.status = if s < 1000 { Status::LowPower } else { Status::Working };
        e.prog += step;
        let rec = &p.recipes[e.recipe.unwrap() as usize];
        if e.prog < rec.ticks * 1000 { return 0; }
        // What is left of the tick counts towards the next craft, if that can start.
        e.active = false; e.prog -= rec.ticks * 1000;
        let k = 1 + self.bonus(id, self.fx(id).productivity);
        // What a recipe only gives back is not multiplied: free products are counted on the gain alone.
        let yields = |item: Id, n: u32| { let used = rec.ingr.iter().find(|x| x.0 == item).map_or(0, |x| x.1); n + (k - 1) * n.saturating_sub(used) };
        self.pulse(id, crate::circuits::Op::Finished, None, k as i32);
        let e = self.s.world.get_mut(id).unwrap();
        if p.ents[e.p as usize].kind == Kind::Silo { for x in &rec.products { self.made(x.0, x.1 * k, true); } return k; }
        if !rec.chances.is_empty() {
            // Products that come out only now and then: each roll hangs on the machine and the moment, so a game replays the same.
            let (tick, seed) = (self.s.world.tick, self.s.world.seed);
            for (i, x) in rec.made.iter().enumerate() {
                let n: u32 = (0..k).map(|j| if hash(seed ^ tick, id as i32 * 8 + i as i32, j as i32) % 10_000 < rec.chances[i] { x.1 } else { 0 }).sum();
                if n > 0 { let e = self.s.world.get_mut(id).unwrap(); e.out[i] = Stack::new(x.0, e.out[i].n + n); self.made(x.0, n, true); }
            }
            return k;
        }
        for (i, x) in rec.made.iter().enumerate() { e.out[i] = Stack::new(x.0, e.out[i].n + yields(x.0, x.1)); }
        for (i, x) in rec.fluid_out.iter().enumerate() { let b = &mut e.fl[rec.fluid_in.len() + i]; *b = (x.1, b.1 + yields(x.1, x.2) as i64 * 1000); }
        // What a recipe only passes through is neither made nor used.
        for x in &rec.products { let n = yields(x.0, x.1).saturating_sub(rec.through(x.0)); if n > 0 { self.made(x.0, n, true); } }
        k
    }
    /// Why an inserter with an empty hand stands still, as far as its two ends tell.
    fn idle_text(&self, e: &Ent) -> String {
        let p = &self.p;
        let (d, r) = (e.dir as usize, p.ents[e.p as usize].range);
        let (from, to) = ((e.x - DX[d] * r, e.y - DY[d] * r), (e.x + DX[d] * r, e.y + DY[d] * r));
        let name = |o: &Ent| p.ents[o.p as usize].name.to_lowercase();
        let lies = self.s.world.ground.contains_key(&from);
        let Some(a) = self.s.world.at(from.0, from.1) else { return if lies { "Idle" } else { "Idle: nothing stands where it picks up" }.into() };
        let belt = is_belt(p.ents[a.p as usize].kind);
        let some = if p.ents[a.p as usize].kind == Kind::Boiler { a.fuel.n > 0 } else if belt { a.tracks.iter().any(|t| t.lanes.iter().any(|l| !l.is_empty())) } else if a.out.is_empty() { a.slots.iter().any(|s| s.n > 0) } else { a.out.iter().any(|s| s.n > 0) };
        if !some { return format!("Idle: the {} has nothing to take", name(a)); }
        if !e.setup.filters.is_empty() {
            let mut offer: Vec<Id> = a.tracks.iter().flat_map(|t| t.lanes.iter()).flat_map(|l| l.iter().map(|i| i.0)).collect();
            offer.extend(if a.out.is_empty() { &a.slots } else { &a.out }.iter().filter(|s| s.n > 0).map(|s| s.item));
            if !offer.iter().any(|i| e.setup.passes(*i)) { return "Idle: its filter lets through nothing that is on offer".into(); }
        }
        match self.s.world.at(to.0, to.1) { Some(b) if !is_belt(p.ents[b.p as usize].kind) => format!("Idle: the {} needs nothing that is on offer", name(b)), _ => "Idle".into() }
    }
    /// A machine that has waited minutes for its ingredients may have been given the wrong recipe: name it.
    pub fn starved(&self, e: &Ent) -> Option<String> {
        let q = &self.p.ents[e.p as usize];
        if q.kind != Kind::Assembler || !matches!(e.status, Status::NoIngredients | Status::NoFluid) || e.cursor == 0 { return None; }
        let m = self.s.world.tick.saturating_sub(e.cursor as u64) / 3600;
        if m < 3 { return None; }
        Some(format!("No {} started for {m} minutes", self.p.recipes[e.recipe? as usize].name.to_lowercase()))
    }
    /// Boilers that feed the engines of a power network: how many are out of fuel, and how many there are.
    fn cold_boilers(&self, net: i32) -> (usize, usize) {
        let kind = |id: u32| self.s.world.get(id).map(|e| (self.p.ents[e.p as usize].kind, e.status));
        let steam: std::collections::BTreeSet<usize> = self.layout.electric.iter().filter(|i| self.layout.net[**i as usize] == net && matches!(kind(**i), Some((Kind::Engine | Kind::Turbine, _)))).filter_map(|i| self.layout.seg_of.get(&(*i, 0))).collect();
        let all: Vec<Status> = self.layout.works.iter().filter_map(|i| kind(*i).filter(|k| k.0 == Kind::Boiler && self.layout.seg_of.get(&(*i, 1)).map_or(false, |s| steam.contains(&s))).map(|k| k.1)).collect();
        (all.iter().filter(|s| **s == Status::NoFuel).count(), all.len())
    }
    fn generates(&self, net: i32) -> bool { self.layout.electric.iter().any(|i| self.layout.net[*i as usize] == net && self.s.world.get(*i).map_or(false, |e| matches!(self.p.ents[e.p as usize].kind, Kind::Engine | Kind::Turbine | Kind::Solar | Kind::Accumulator))) }
    /// What a machine is doing, naming what it waits for or what is in its way.
    pub fn status_text(&self, e: &Ent) -> String {
        let p = &self.p;
        if p.ents[e.p as usize].kind == Kind::TrainStop { return self.stop_status(e.id); }
        if self.off(e.id) { return Status::Disabled.text().into(); }
        let net = self.layout.net.get(e.id as usize).copied().unwrap_or(-1);
        if e.status == Status::LowPower && net >= 0 {
            if let Some((need, can)) = self.s.power.get(net as usize) {
                let (cold, all) = self.cold_boilers(net);
                let why = match cold { 0 => String::new(), 1 if all == 1 => ". The boiler is out of fuel".into(), n if n == all => format!(". All {n} boilers are out of fuel"), n => format!(". {n} of {all} boilers {} out of fuel", if n == 1 { "is" } else { "are" }) };
                if *can == 0 { return if cold > 0 { format!("No power{why}") } else if self.generates(net) { "No power: its generators stand still".into() } else { "No power: its poles reach no generator".into() }; }
                if need > can { return format!("Low power: {}% of what is asked for{why}", can * 100 / need); }
            }
        }
        if p.ents[e.p as usize].kind == Kind::Silo && e.phase >= Self::PARTS && matches!(e.status, Status::Ready | Status::Working) {
            return if e.phase < 2 * Self::PARTS { "Rocket ready to launch. Also building the next one" } else { "Rocket ready to launch, and the next one is finished" }.into();
        }
        if p.ents[e.p as usize].kind == Kind::Pad { return if e.slots.iter().all(|s| s.n == 0) { "Nothing has landed yet" } else { "Holds what landed" }.into(); }
        let kind = p.ents[e.p as usize].kind;
        let open = |b: usize| !crate::layout::joined(&self.s.world, p, e, b);
        if kind == Kind::Mover && net >= 0 { match (open(0), open(1)) { (true, true) => return "Neither end is connected".into(), (true, _) => return "Its intake is not connected".into(), (_, true) => return "Its outlet is not connected".into(), _ => {} } }
        if kind == Kind::Tank { return if open(0) { "Not connected to anything" } else { "Connected" }.into(); }
        if kind == Kind::Inserter && e.status == Status::Idle && e.held.n == 0 { return self.idle_text(e); }
        if kind == Kind::Inserter && e.status == Status::OutputFull {
            let (d, r) = (e.dir as usize, p.ents[e.p as usize].range);
            return match self.s.world.at(e.x + DX[d] * r, e.y + DY[d] * r) {
                None => "Nothing stands where it drops, and an item lies there already".into(),
                Some(b) if is_belt(p.ents[b.p as usize].kind) => format!("Waiting for room on the {}", p.ents[b.p as usize].name.to_lowercase()),
                Some(b) => format!("Waiting: the {} takes no more {}", p.ents[b.p as usize].name.to_lowercase(), if e.held.n > 0 { p.items[e.held.item as usize].name.to_lowercase() } else { "of this".into() }),
            };
        }
        let t = e.status.text();
        let what: Vec<Id> = match (e.status, e.recipe) {
            (Status::NoScience, _) => self.s.research.current.map_or(vec![], |t| p.techs[t].packs.iter().copied().filter(|i| p.packs.iter().position(|x| x == i).map_or(false, |k| e.slots.get(k).map_or(true, |s| s.n == 0))).collect()),
            (st, Some(r)) if matches!(p.ents[e.p as usize].kind, Kind::Assembler | Kind::Silo | Kind::Furnace) => {
                let rec = &p.recipes[r as usize];
                match st {
                    Status::NoIngredients => rec.solid.iter().enumerate().filter(|(i, x)| e.slots[*i].n < x.1).map(|(_, x)| x.0).collect(),
                    Status::NoFluid => rec.fluid_in.iter().enumerate().filter(|(i, x)| e.fl[*i].1 < x.2 as i64 * 1000).map(|(_, x)| x.1).collect(),
                    Status::OutputFull => rec.made.iter().enumerate().filter(|(i, x)| e.out[*i].n > 0 && e.out[*i].n + x.1 > p.stack(x.0)).map(|(_, x)| x.0)
                        .chain(rec.fluid_out.iter().enumerate().filter(|(i, x)| e.fl[rec.fluid_in.len() + i].1 > x.2 as i64 * 1000).map(|(_, x)| x.1)).collect(),
                    _ => vec![],
                }
            }
            _ => vec![],
        };
        if what.is_empty() { return t.into(); }
        let names = what.iter().map(|i| p.items[*i as usize].name.to_lowercase()).collect::<Vec<_>>().join(", ");
        if let (Status::NoFluid | Status::OutputFull, Some(r), Kind::Assembler) = (e.status, e.recipe, kind) {
            let r = &p.recipes[r as usize];
            let ins = r.fluid_in.iter().map(|x| x.1).enumerate();
            let outs = r.fluid_out.iter().map(|x| x.1).enumerate().map(|(i, x)| (i + r.fluid_in.len(), x));
            let bare = if e.status == Status::NoFluid { ins.filter(|(b, i)| what.contains(i) && open(*b)).next() } else { outs.filter(|(b, i)| what.contains(i) && open(*b)).next() };
            if let Some((_, i)) = bare { return format!("{}: no pipe at the opening for {}", if e.status == Status::NoFluid { format!("Waiting for {names}") } else { format!("{t}: {names}") }, p.items[i as usize].name.to_lowercase()); }
        }
        match e.status { Status::OutputFull => format!("{t}: {names}"), Status::NoScience => format!("Missing {names}"), _ => format!("Waiting for {names}") }
    }
    /// Why a machine cannot start its recipe, or None if it can.
    fn stopped(&self, e: &Ent, rec: &Recipe) -> Option<Status> {
        if rec.made.iter().enumerate().any(|(i, x)| e.out[i].n > 0 && e.out[i].n + x.1 > self.p.stack(x.0)) { return Some(Status::OutputFull); }
        if rec.fluid_out.iter().enumerate().any(|(i, x)| e.fl[rec.fluid_in.len() + i].1 > x.2 as i64 * 1000) { return Some(Status::OutputFull); }
        if rec.solid.iter().enumerate().any(|(i, x)| e.slots[i].n < x.1) { return Some(if self.layout.net[e.id as usize] < 0 { Status::NoPower } else { Status::NoIngredients }); }
        if rec.fluid_in.iter().enumerate().any(|(i, x)| e.fl[i].1 < x.2 as i64 * 1000) { return Some(Status::NoFluid); }
        None
    }
    fn start(&mut self, id: u32, rec: &Recipe) {
        let e = self.s.world.get_mut(id).unwrap();
        for (i, x) in rec.solid.iter().enumerate() { e.slots[i].n -= x.1; }
        for (i, x) in rec.fluid_in.iter().enumerate() { e.fl[i].1 -= x.2 as i64 * 1000; }
        e.active = true;
        for x in &rec.ingr { self.used(x.0, x.1 - rec.through(x.0)); }
    }

    fn assembler(&mut self, id: u32, s: i64) {
        let p = self.p.clone();
        let Some(r) = self.s.world.get(id).unwrap().recipe else { let e = self.s.world.get_mut(id).unwrap(); e.status = Status::NoRecipe; e.active = false; return };
        let rec = &p.recipes[r as usize];
        let mut ok = true;
        // Fluids flow whether or not the machine has power.
        let swift = (self.speed(id) * 70 / (rec.ticks * 1000).max(1) + 2) * 1000;
        for (i, x) in rec.fluid_in.iter().enumerate() { ok &= self.draw_in(id, i, x.1, x.2 as i64 * swift, 100_000); }
        for i in 0..rec.fluid_out.len() { let b = rec.fluid_in.len() + i; ok &= self.let_out(id, b, b, 100_000); }
        let e = self.s.world.get(id).unwrap();
        if !e.active {
            if let Some(st) = self.stopped(e, rec) { let e = self.s.world.get_mut(id).unwrap(); e.status = if ok { st } else { Status::WrongFluid }; e.prog = 0; return; }
            if s == 0 { self.no_power(id); return; }
            self.start(id, rec);
            // When it last had what it needs, for `starved`.
            self.s.world.get_mut(id).unwrap().cursor = self.s.world.tick as u32;
        }
        if s == 0 { self.no_power(id); return; }
        self.craft_step(id, s);
    }

    /// Parts of a rocket a silo needs before it can be launched.
    pub const PARTS: i32 = 100;
    /// Ticks a rocket takes to rise out of sight, and to send its load back.
    pub const RISE: u32 = 934;
    pub const BACK: u32 = 1740;
    /// Ticks the next rocket takes to stand ready once there is one, and the time between two launches.
    pub const READY: u32 = 698;
    pub const TURN: u32 = Self::RISE + Self::READY;
    /// `phase` counts finished parts, a hundred for the rocket that stands ready and more for the next one; `cursor` counts down while a rocket leaves and the next one is made ready.
    fn silo(&mut self, id: u32, s: i64) {
        let p = self.p.clone();
        let e = self.s.world.get(id).unwrap();
        // With no rocket to follow it waits after the last has left.
        if e.cursor > Self::READY || (e.cursor > 0 && e.phase >= Self::PARTS) { self.s.world.get_mut(id).unwrap().cursor -= 1; }
        let e = self.s.world.get(id).unwrap();
        if e.setup.auto && e.phase >= Self::PARTS && e.cursor == 0 && self.no_launch(id).is_none() { self.launch(id); }
        let e = self.s.world.get_mut(id).unwrap();
        let Some(r) = e.recipe else { return };
        if e.phase >= 2 * Self::PARTS { e.status = Status::Ready; e.active = false; e.prog = 0; return; }
        let rec = &p.recipes[r as usize];
        let e = self.s.world.get(id).unwrap();
        let ready = e.phase >= Self::PARTS;
        if !e.active {
            if let Some(st) = self.stopped(e, &Recipe { made: vec![], ..rec.clone() }) { let e = self.s.world.get_mut(id).unwrap(); e.status = if ready { Status::Ready } else { st }; e.prog = 0; return; }
            if s == 0 { self.no_power(id); return; }
            self.start(id, rec);
        }
        if s == 0 { self.no_power(id); return; }
        let k = self.craft_step(id, s) as i32;
        let e = self.s.world.get_mut(id).unwrap();
        e.phase = (e.phase + k).min(2 * Self::PARTS);
        if !ready && e.phase >= Self::PARTS { if e.cursor == 0 { e.cursor = Self::READY; } self.tell("A rocket is ready to launch"); }
    }
    /// Bring what rockets earned to the landing pad when its time has come. Without a landing pad it waits for one.
    fn landings(&mut self) {
        let t = self.s.world.tick;
        if self.s.orbit.first().map_or(true, |x| x.0 > t) { return; }
        let p = self.p.clone();
        let Some(pad) = self.s.world.pad(&p) else { return };
        let Some(sp) = p.find_item("space-science-pack") else { return };
        let n = self.s.orbit.remove(0).1;
        self.made(sp, n, true);
        let left = n - self.insert(pad, sp, n, true);
        // What does not fit after all falls on the ground around it.
        let e = self.s.world.get(pad).unwrap();
        let (x, y, w, h) = (e.x, e.y, e.w, e.h);
        if left > 0 { self.spill((x, y, w, h), sp, left, true); }
    }
    /// Why a silo's rocket cannot go now, or None.
    pub fn no_launch(&self, id: u32) -> Option<&'static str> {
        let e = self.s.world.get(id).filter(|e| self.p.ents[e.p as usize].kind == Kind::Silo)?;
        if e.phase < Self::PARTS { return Some("The rocket is not finished"); }
        if e.cursor > 0 { return Some(if e.cursor > Self::READY { "The last rocket is still on its way up" } else { "The rocket is being made ready" }); }
        if e.slots.last().map_or(true, |s| s.n == 0) { return Some("The rocket needs a satellite to carry"); }
        if self.s.world.pad(&self.p).is_none() && self.p.ents.iter().any(|q| q.kind == Kind::Pad) { return Some("Build a cargo landing pad first, for what the rocket sends back"); }
        // Room for these packs and those already on their way.
        if e.slots.last().map_or(false, |s| self.p.items[s.item as usize].id == "satellite") { if let (Some(pad), Some(sp)) = (self.s.world.pad(&self.p).and_then(|k| self.s.world.get(k)), self.p.find_item("space-science-pack")) {
            let cap = self.p.stack(sp);
            let room: u32 = pad.slots.iter().map(|s| if s.n == 0 { cap } else if s.item == sp { cap.saturating_sub(s.n) } else { 0 }).sum();
            if room < 1000 + self.s.orbit.iter().map(|o| o.1).sum::<u32>() { return Some("The cargo landing pad has no room for what the rocket sends back"); }
        } }
        None
    }
    /// Send up a finished rocket with its satellite, which sends back a thousand space science packs.
    pub fn launch(&mut self, id: u32) -> bool {
        if self.s.world.get(id).map_or(true, |e| self.p.ents[e.p as usize].kind != Kind::Silo) { return false; }
        if let Some(why) = self.no_launch(id) { self.say(why); return false; }
        let e = self.s.world.get_mut(id).unwrap();
        e.phase -= Self::PARTS; e.cursor = Self::TURN; e.status = Status::Working;
        let load = std::mem::take(e.slots.last_mut().unwrap());
        // Only a satellite sends anything back. A fish does not.
        if self.p.items[load.item as usize].id == "satellite" { let t = self.s.world.tick + Self::BACK as u64; self.s.orbit.push((t, 1000)); }
        self.s.stats.rockets += 1;
        if self.p.items[load.item as usize].id == "satellite" { for t in 0..self.p.techs.len() { if self.p.techs[t].launched && !self.s.research.done[t] && self.p.techs[t].prereqs.iter().all(|q| self.s.research.done[*q]) { self.finish_tech(t); } } }
        let first = self.first("rocket".into());
        self.say(if first { "The rocket is away. You have finished the game, and can play on" } else { "The rocket is away" });
        true
    }

    /// Choose what a machine makes. What it held, and modules the new recipe has no use for, are returned.
    pub fn set_recipe(&mut self, id: u32, r: Option<usize>) -> Vec<Stack> {
        let p = self.p.clone();
        let now = self.s.world.tick as u32;
        let Some(e) = self.s.world.get_mut(id) else { return vec![] };
        if p.ents[e.p as usize].kind != Kind::Assembler || e.recipe.map(|x| x as usize) == r || r.map_or(false, |r| !p.makes(e.p, r)) { return vec![]; }
        let mut back: Vec<Stack> = e.slots.drain(..).chain(e.out.drain(..)).collect();
        if let (true, Some(o)) = (e.active, e.recipe) { back.extend(p.recipes[o as usize].solid.iter().map(|x| Stack::new(x.0, x.1))); }
        e.active = false; e.prog = 0; e.bonus = 0; e.cursor = now;
        // Fluids drain into the pipes first, so none is lost where there is room.
        let old = e.recipe.map(|o| &p.recipes[o as usize]);
        if let Some(o) = old { for b in o.fluid_in.len()..o.fluid_in.len() + o.fluid_out.len() { self.let_out(id, b, b, i64::MAX); } }
        let e = self.s.world.get_mut(id).unwrap();
        let rec = r.map(|r| &p.recipes[r]);
        e.recipe = r.map(|r| r as u16);
        e.slots = vec![Stack::default(); rec.map_or(0, |r| r.solid.len())];
        e.out = vec![Stack::default(); rec.map_or(0, |r| r.made.len()).max(1)];
        e.fl = rec.map_or(vec![], |r| r.fluid_in.iter().chain(&r.fluid_out).map(|f| (f.1, 0)).collect());
        if rec.map_or(false, |r| !r.productivity) { for m in e.mods.iter_mut() { if m.n > 0 && p.items[m.item as usize].module.map_or(false, |q| q.productivity > 0) { back.push(std::mem::take(m)); } } }
        self.s.world.version += 1;
        back.retain(|s| s.n > 0);
        back
    }

    fn lab(&mut self, id: u32, s: i64) {
        /// A whole pack, in parts that every usual length of a research unit divides.
        const PACK: i64 = 10_800_000;
        let p = self.p.clone();
        let fx = self.fx(id);
        // Research and modules each multiply the lab's own speed.
        let speed = p.ents[self.s.world.get(id).unwrap().p as usize].speed_pm * self.s.research.lab_speed_pct * (100 + fx.speed) / 10_000 * s / 1000;
        let Some(t) = self.s.research.current else { let e = self.s.world.get_mut(id).unwrap(); e.status = Status::NoResearch; e.active = false; return };
        let tech = &p.techs[t];
        let packs = &p.packs;
        let e = self.s.world.get_mut(id).unwrap();
        // `fl` keeps what is left of the opened pack of each kind, which lasts from one technology to the next; `prog` is how much
        // research the shortest of them is good for.
        if e.fl.len() != packs.len() { e.fl = packs.iter().map(|k| (*k, 0)).collect(); }
        let idx: Vec<usize> = tech.packs.iter().map(|k| packs.iter().position(|q| q == k).unwrap()).collect();
        if idx.iter().any(|i| e.fl[*i].1 == 0 && e.slots[*i].n == 0) { e.status = Status::NoScience; e.active = false; return; }
        e.active = true;
        if s == 0 { self.no_power(id); return; }
        for i in &idx { if e.fl[*i].1 == 0 { e.slots[*i].n -= 1; e.fl[*i].1 = PACK; self.s.stats.science_used[packs[*i] as usize] += 1; } }
        let unit = tech.unit_ticks * 1000;
        e.prog = idx.iter().map(|i| (e.fl[*i].1 * unit + PACK - 1) / PACK).min().unwrap_or(unit);
        e.status = if s < 1000 { Status::LowPower } else { Status::Working };
        let k = speed.min(e.prog);
        e.prog -= k;
        for i in &idx { let l = &mut e.fl[*i].1; *l = (*l - (k * PACK + unit - 1) / unit).max(0); }
        self.s.research.progress[t] += k * (100 + fx.productivity) / 100;
        if self.s.research.progress[t] >= self.cost(t) * tech.unit_ticks * 1000 { self.finish_tech(t); }
    }

    /// How many items an inserter carries at once.
    pub fn hand_size(&self, q: &EntP) -> u32 { (q.hand as i64 + if q.hand > 1 { self.s.research.bulk_hand } else { self.s.research.hand }).max(1) as u32 }

    /// `prog` counts the ticks a hand with room left has waited over a belt.
    fn inserter(&mut self, id: u32, s: i64) {
        const PATIENCE: i64 = 12;
        let p = self.p.clone();
        let (x, y, dir, held, phase, q) = { let e = self.s.world.get(id).unwrap(); (e.x, e.y, e.dir, e.held, e.phase, &p.ents[e.p as usize]) };
        let d = dir as usize;
        let full = q.cycle / 2 * 1000;
        let (tx, ty) = (x + DX[d] * q.range, y + DY[d] * q.range);
        let (fx, fy) = (x - DX[d] * q.range, y - DY[d] * q.range);
        let on = q.burner || self.layout.net[id as usize] >= 0;
        if !q.burner && s == 0 { self.s.world.get_mut(id).unwrap().active = on && (held.n > 0 || phase > 0); if held.n > 0 || phase > 0 || !on { self.no_power(id); return; } }
        let set = self.s.world.get(id).unwrap().setup.clone();
        let most = if set.hand > 0 { self.hand_size(q).min(set.hand as u32) } else { self.hand_size(q) };
        if held.n > 0 && held.n < most && phase == 0 && self.s.world.get(id).unwrap().prog < PATIENCE {
            let from_belt = self.s.world.at(fx, fy).map_or(false, |e| is_belt(p.ents[e.p as usize].kind));
            let got = self.pick_up(fx, fy, dir, &|_, i| i == held.item);
            let e = self.s.world.get_mut(id).unwrap();
            e.prog = if got.is_some() { 0 } else if from_belt { e.prog + 1 } else { PATIENCE };
            if let Some(s) = got { e.held.pour(s, 1); self.took(id, held.item, 1); }
            let e = self.s.world.get_mut(id).unwrap();
            if e.held.n < most { return; }
        }
        let held = self.s.world.get(id).unwrap().held;
        let moving = (held.n > 0 && phase < full) || (held.n == 0 && phase > 0);
        if moving {
            if q.burner && !self.burn(id, q.power) {
                // A burner inserter may light the fuel in its own hand.
                let e = self.s.world.get_mut(id).unwrap();
                if held.n > 0 && q.burns(&p.items[held.item as usize]) { e.fuel = held; e.held.n = 0; } else { e.status = Status::NoFuel; }
                return;
            }
            let e = self.s.world.get_mut(id).unwrap();
            e.active = true;
            e.status = if s < 1000 { Status::LowPower } else { Status::Working };
            e.phase = if held.n > 0 { (phase + s as i32).min(full) } else { (phase - s as i32).max(0) };
            // Arriving and handing over happen in the same tick.
            if e.phase != 0 && e.phase != full { return; }
        }
        if held.n > 0 {
            let k = self.put_down(tx, ty, held, dir, false);
            let e = self.s.world.get_mut(id).unwrap();
            e.held.n -= k;
            if k > 0 { e.status = Status::Working; } else { e.status = Status::OutputFull; e.active = false; }
            return;
        }
        if q.burner && self.s.world.get(id).unwrap().fuel.n == 0 {
            if let Some(f) = self.pick_up(fx, fy, dir, &|g, i| q.burns(&g.p.items[i as usize])) { self.s.world.get_mut(id).unwrap().fuel = f; return; }
            if self.s.world.get(id).unwrap().energy < q.power { self.s.world.get_mut(id).unwrap().status = Status::NoFuel; return; }
        }
        // What it would take is the same for every piece of one kind, and a belt mostly carries one or two kinds.
        let seen = std::cell::Cell::new((Id::MAX, false));
        let Some(mut hand) = self.pick_up(fx, fy, dir, &|g, i| { if seen.get().0 != i { seen.set((i, set.passes(i) && g.wants(tx, ty, i))); } seen.get().1 }) else { let e = self.s.world.get_mut(id).unwrap(); e.status = if on { Status::Idle } else { Status::NoPower }; e.active = false; return };
        // From anything but a belt or the ground the hand fills in one go.
        if self.s.world.at(fx, fy).map_or(self.docked(fx, fy).is_some(), |e| !is_belt(p.ents[e.p as usize].kind)) { while hand.n < most { let Some(s) = self.pick_up(fx, fy, dir, &|_, k| k == hand.item) else { break }; hand.pour(s, 1); } }
        let e = self.s.world.get_mut(id).unwrap();
        e.held = hand; e.status = Status::Working; e.active = true; e.prog = 0;
        self.took(id, hand.item, hand.n);
    }
}
