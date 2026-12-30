//! Plans can be opened like the buildings they stand for. While one is open a stand-in for the building exists, so that every
//! window works on it as on the real thing; what is set there is kept in the plan. Also here: turning things so that it can be undone,
//! what a recipe takes in all, and what the map shows.
use crate::layout::is_belt;
use crate::plans::*;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::world::*;
use std::collections::BTreeMap;

/// The number of the stand-in.
pub const STANDIN: u32 = (1 << 31) - 8;

impl Ui {
    /// Open the plan at this tile. Says whether there was one that has something to set.
    pub fn open_ghost(&mut self, g: &mut Game, t: (i32, i32)) -> bool {
        let Some((k, o)) = g.s.player.plans.ghost_at(t.0, t.1).map(|(k, o)| (k, o.clone())) else { return false };
        let q = &g.p.ents[o.p as usize];
        if !(openable(q.kind) || can_set(q.kind)) || is_belt(q.kind) && q.kind != Kind::Splitter { return false; }
        let mid = ((2 * o.x + q.w) * T / 2, (2 * o.y + q.h) * T / 2);
        if !self.afar() && g.dist_to(mid.0, mid.1) > g.p.character.reach * T { g.say("Too far away to open: walk closer"); return true; }
        g.stand_in(&o);
        self.more.ghost = Some(k);
        self.show(Open::Entity(STANDIN));
        true
    }
    /// Is a plan open rather than a building?
    pub fn on_ghost(&self) -> bool { self.open == Open::Entity(STANDIN) }
    /// What was set on the open plan is kept, and the window closes once the plan is built or gone.
    pub fn keep_ghost(&mut self, g: &mut Game) {
        if self.more.ghost.is_none() { return; }
        if !self.on_ghost() { self.more.ghost = None; g.s.world.standin = None; g.s.player.plans.wants.remove(&STANDIN); return; }
        let set = g.s.world.get(STANDIN).map(|e| (e.p, g.settings(e)));
        let o = self.more.ghost.and_then(|k| g.s.player.plans.ghosts.get_mut(&k));
        match (o, set) { (Some(o), Some((p, s))) if o.p == p => o.set = s, _ => { self.show(Open::None); self.more.ghost = None; g.s.world.standin = None; } }
    }
    /// A click on a slot of an open plan: only modules can be asked for, by the one in the hand or, with an empty hand, taken off again.
    pub fn ghost_slot(&mut self, g: &mut Game, r: SlotRef) {
        let Some(k) = self.more.ghost else { return };
        let SlotRef::Mod(i) = r else { g.say("This is only planned: nothing can be put in it yet"); return };
        let held = g.s.player.hand.get();
        let Some(o) = g.s.player.plans.ghosts.get_mut(&k) else { return };
        match held { Some(m) if g.p.items[m as usize].module.is_some() => if i < o.mods.len() { o.mods[i] = m; } else { o.mods.push(m); }, None if i < o.mods.len() => { o.mods.remove(i); } _ => return }
        let (o, k) = (o.clone(), self.more.ghost); g.stand_in(&o); self.more.ghost = k;
    }
    /// Which layers the map shows, as switches beside it.
    pub fn layer_switches(&self, v: &mut Vec<Elem>) {
        if !self.more.chart || matches!(self.open, Open::Tech | Open::Pedia(_) | Open::Help) { return; }
        for (k, t) in LAYERS.iter().enumerate() { v.push(Elem::Tab { r: R::new(self.w - 212 + k as i32 % 2 * 103, 8 + k as i32 / 2 * 28, 100, 25), text: t.to_string(), act: Act::Layer(k), on: self.layer(k) }); }
    }
    pub fn layer(&self, k: usize) -> bool { (self.more.layers_off ^ QUIET) >> k & 1 == 0 }
}
/// Layers a new game starts without: the first four.
pub const QUIET: u32 = 15;
/// The layers of the map, in the order of their switches.
pub const LAYERS: [&str; 7] = ["Pollution", "Robot areas", "Turret ranges", "Power", "Recipes", "Tags", "Alerts"];
pub const POLLUTION: usize = 0; pub const ROBOTS: usize = 1; pub const TURRETS: usize = 2; pub const POWER: usize = 3; pub const RECIPES: usize = 4; pub const TAGS: usize = 5; pub const TROUBLE: usize = 6;

impl Game {
    fn stand_in(&mut self, o: &Ghost) {
        let mut e = self.s.world.blank(&self.p, STANDIN, o.p, o.x, o.y, o.dir);
        e.setup = o.set.setup.clone(); e.flip = o.flip; e.entrance = o.entrance;
        self.s.world.standin = Some(Box::new(e));
        if o.mods.is_empty() { self.s.player.plans.wants.remove(&STANDIN); } else { self.s.player.plans.wants.insert(STANDIN, (o.p, o.x, o.y, o.mods.clone())); }
        if let Some(r) = o.set.recipe { self.set_recipe(STANDIN, Some(r as usize)); }
    }
    /// Do something that may turn a building, and remember it so that it can be undone.
    pub fn turning(&mut self, id: u32, f: impl FnOnce(&mut Game)) {
        let look = |g: &Game| g.s.world.get(id).map(|e| (e.x, e.y, (e.dir, e.flip, e.entrance)));
        let was = look(self);
        f(self);
        if let (Some(a), Some(b)) = (was, look(self)) { if a.2 != b.2 { self.did("Turned", vec![Step::Turn { x: a.0, y: a.1, from: a.2, to: b.2 }]); } }
    }
    pub fn turn_to(&mut self, x: i32, y: i32, to: (u8, bool, bool)) {
        let id = self.s.world.id_at(x, y);
        for _ in 0..4 { if self.s.world.get(id).map_or(true, |e| (e.dir, e.entrance) == (to.0, to.2)) { break; } self.rotate_entity(id, false); }
        if let Some(e) = self.s.world.get_mut(id) { if e.dir == to.0 && e.flip != to.1 { e.flip = to.1; self.s.world.version += 1; } }
    }
    /// What an unfinished craft gives back: things made on the way stay made.
    pub fn refund(&self, j: &crate::player::Job) -> Vec<(Id, u32)> {
        let mut have: BTreeMap<Id, i64> = BTreeMap::new();
        for (i, n) in &j.used { *have.entry(*i).or_insert(0) += *n as i64; }
        let mut left = j.prog;
        for (r, n) in &j.steps {
            let q = &self.p.recipes[*r as usize];
            let k = (left / q.ticks.max(1)).min(*n as i64);
            left -= q.ticks * *n as i64;
            for (i, m) in &q.ingr { *have.entry(*i).or_insert(0) -= *m as i64 * k; }
            for (i, m) in &q.products { *have.entry(*i).or_insert(0) += *m as i64 * k; }
            if left <= 0 { break; }
        }
        have.into_iter().filter(|q| q.1 > 0).map(|(i, n)| (i, n as u32)).collect()
    }
}
/// What one run of a recipe takes in all, down to what can't be made by hand, in thousandths, and the time by hand in ticks, in thousandths.
pub fn raw(p: &Protos, r: usize) -> (Vec<(Id, i64)>, i64) {
    fn add(p: &Protos, r: usize, runs: i64, out: &mut BTreeMap<Id, i64>, deep: u8) -> i64 {
        let q = &p.recipes[r];
        let mut t = q.ticks * runs;
        for (i, n) in &q.ingr {
            let need = *n as i64 * runs;
            match p.recipe_for(*i).filter(|k| deep < 12 && p.recipes[*k].hand && !p.fluid(*i)) { Some(k) => t += add(p, k, need / p.recipes[k].count.max(1) as i64, out, deep + 1), None => *out.entry(*i).or_insert(0) += need }
        }
        t
    }
    let mut m = BTreeMap::new();
    let t = add(p, r, 1000, &mut m, 0);
    (m.into_iter().collect(), t)
}
