//! Plans laid over the world: ghosts of things to build, marks on things to remove or upgrade, copies, blueprints, and undo.
//! Nothing here moves items. Placing the real thing on a ghost, or mining a marked thing, is what carries a plan out.
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a player has set on an entity, as copied from one to another and kept in ghosts and blueprints.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Settings { pub recipe: Option<u16>, #[serde(default, skip_serializing_if = "Setup::plain")] pub setup: Setup }

/// Something planned: where it goes, or in a blueprint where it stands from the top left corner.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Ghost { pub p: Id, pub x: i32, pub y: i32, pub dir: u8, pub entrance: bool, pub set: Settings, /** Modules it is to hold. */ #[serde(default, skip_serializing_if = "Vec::is_empty")] pub mods: Vec<Id>, #[serde(default, skip_serializing_if = "no")] pub flip: bool, /** Its red and green wires, and copper ones to power switches. */ #[serde(default, skip_serializing_if = "Vec::is_empty")] pub ties: Vec<crate::circuits::Tie> }

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct Print { pub name: String, pub icons: Vec<Id>, pub parts: Vec<Ghost>, pub w: i32, pub h: i32 }

#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum Step { Add(Ghost), Del(Ghost), Upgrade { x: i32, y: i32, to: Id }, Cancel { x: i32, y: i32, to: Id }, Set { x: i32, y: i32, from: Settings, to: Settings },
    /// A floor tile laid, swapped or taken up; and water filled in, which stays.
    Floor { x: i32, y: i32, from: Option<Id>, to: Option<Id> }, Fill,
    /// A wire tied on or taken off.
    Wire { a: crate::wires::End, b: crate::wires::End, hue: crate::circuits::Hue, on: bool } }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Deed { pub name: String, pub steps: Vec<Step> }

/// What the pointer carries when it is not an item.
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, Debug)]
pub enum Tool { #[default] None, Copy, Cut, Paste, NewPrint, Print(usize), Decon, Upgrade, Ghost(Id), Wire(crate::circuits::Hue), /** The remote for the artillery. */ Artillery }
impl Tool { pub fn selects(&self) -> bool { matches!(self, Tool::Copy | Tool::Cut | Tool::NewPrint | Tool::Decon | Tool::Upgrade) } }

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Plans {
    pub ghosts: BTreeMap<u32, Ghost>, tiles: BTreeMap<u32, u32>, next: u32,
    /// Planned tracks by tile: they may lie across each other.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")] rails: BTreeMap<u32, Vec<u32>>,
    /// Marked entities, with what and where they were so that a reused number is not mistaken for them.
    pub decon: BTreeMap<u32, (Id, i32, i32)>, pub upgrade: BTreeMap<u32, (Id, i32, i32, Id)>,
    /// Modules that machines built from a plan still wait for, with what and where the machines are.
    #[serde(default)] pub wants: BTreeMap<u32, (Id, i32, i32, Vec<Id>)>,
    pub clips: Vec<Print>, pub clip: usize, pub prints: Vec<Print>,
    pub undo: Vec<Deed>, pub redo: Vec<Deed>,
    /// Planner settings: which kinds the deconstruction planner takes (all if empty), whether only trees and rocks, and upgrade pairs.
    pub decon_only: Vec<Id>, pub wild_only: bool, pub rules: Vec<(Id, Option<Id>)>,
    /// Technologies waiting, the one being researched first.
    pub queue: Vec<usize>,
    seen: u64,
}

/// How a part of a plan fits the spot it is meant for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fit { Free, Same, Swap, Turn, Wild, Blocked }

/// Does it matter which way this faces?
pub fn turns(k: Kind) -> bool { !matches!(k, Kind::Chest | Kind::Pole | Kind::Pipe | Kind::Furnace | Kind::Lab | Kind::Solar | Kind::Accumulator | Kind::Lamp | Kind::Beacon | Kind::Silo | Kind::Pad | Kind::Wall | Kind::Turret | Kind::Laser | Kind::Mine | Kind::Artillery | Kind::Radar | Kind::Roboport | Kind::Reactor | Kind::HeatPipe | Kind::Switch | Kind::Speaker | Kind::Panel | Kind::Tree | Kind::Rock) }
/// The same for a planned thing: an ordinary assembling machine has a front only when its recipe needs pipes.
fn faces(p: &Protos, g: &Ghost) -> bool { let k = p.ents[g.p as usize].kind; turns(k) && !(k == Kind::Assembler && crate::player::layout_free(p, g.p) && !g.set.recipe.map_or(false, |r| p.recipes[r as usize].has_fluid())) }
fn tile(x: i32, y: i32) -> u32 { (y * SIZE + x) as u32 }
/// The tiles a planned thing takes up.
pub fn cover(p: &Protos, g: &Ghost) -> Vec<(i32, i32)> { if p.ents[g.p as usize].kind == Kind::Rail { return crate::rails::shape(g.dir).tiles.iter().map(|t| (g.x + t.0, g.y + t.1)).collect(); } let (w, h) = World::dims(p, g.p, g.dir); (g.y..g.y + h).flat_map(|y| (g.x..g.x + w).map(move |x| (x, y))).collect() }

impl Plans {
    pub fn ghost_at(&self, x: i32, y: i32) -> Option<(u32, &Ghost)> { World::ix(x, y)?; let id = *self.tiles.get(&tile(x, y)).or_else(|| self.rails.get(&tile(x, y)).and_then(|v| v.first()))?; self.ghosts.get(&id).map(|g| (id, g)) }
    /// Everything planned on a tile: one building, or any number of tracks.
    pub fn ghosts_at(&self, x: i32, y: i32) -> Vec<u32> { if World::ix(x, y).is_none() { return vec![]; } self.tiles.get(&tile(x, y)).into_iter().chain(self.rails.get(&tile(x, y)).into_iter().flatten()).copied().collect() }
    /// The plan for this very thing at this very place.
    pub fn planned(&self, p: &Protos, g: &Ghost) -> Option<u32> { let (x, y) = cover(p, g)[0]; self.ghosts_at(x, y).into_iter().find(|i| { let o = &self.ghosts[i]; (o.p, o.x, o.y) == (g.p, g.x, g.y) && (o.dir == g.dir || p.ents[g.p as usize].kind != Kind::Rail) }) }
    fn add(&mut self, p: &Protos, g: Ghost) {
        let on = cover(p, &g);
        let track = p.ents[g.p as usize].kind == Kind::Rail;
        self.clear(p, &g);
        self.next += 1;
        for (x, y) in on { if World::ix(x, y).is_some() { if track { self.rails.entry(tile(x, y)).or_default().push(self.next); } else { self.tiles.insert(tile(x, y), self.next); } } }
        self.ghosts.insert(self.next, g);
    }
    pub fn drop_ghost(&mut self, id: u32) -> Option<Ghost> { let g = self.ghosts.remove(&id)?; self.tiles.retain(|_, v| *v != id); self.rails.retain(|_, v| { v.retain(|i| *i != id); !v.is_empty() }); Some(g) }
    /// Drop the plans that cannot stand together with this one. Tracks may cross tracks, and gates stand on them.
    fn clear(&mut self, p: &Protos, g: &Ghost) -> Vec<Ghost> {
        let mut out = vec![];
        let kind = |g: &Ghost| p.ents[g.p as usize].kind;
        for (x, y) in cover(p, g) { for id in self.ghosts_at(x, y) {
            let Some(o) = self.ghosts.get(&id) else { continue };
            let both = match (kind(g), kind(o)) { (Kind::Rail, Kind::Rail) => (g.x, g.y, g.dir) != (o.x, o.y, o.dir), (Kind::Rail, Kind::Gate) | (Kind::Gate, Kind::Rail) => true, _ => false };
            if !both { out.extend(self.drop_ghost(id)); }
        } }
        out
    }
}

impl Print {
    /// Quarter turn clockwise.
    pub fn turn(&mut self, p: &Protos, back: bool) {
        for _ in 0..if back { 3 } else { 1 } {
            for g in &mut self.parts { let (_, h) = World::dims(p, g.p, g.dir); (g.x, g.y) = (self.h - g.y - h, g.x); if let Some(d) = crate::rails::moved(p, g, 0) { g.dir = d; } else if faces(p, g) { g.dir = (g.dir + 1) % 4; } }
            let h = self.h; crate::wires::turn_ties(&mut self.parts, |x, y| (h - 1 - y, x));
            (self.w, self.h) = (self.h, self.w);
        }
    }
    pub fn flip(&mut self, p: &Protos, vertical: bool) {
        for g in &mut self.parts {
            let (w, h) = World::dims(p, g.p, g.dir);
            if vertical { g.y = self.h - g.y - h; } else { g.x = self.w - g.x - w; }
            if let Some(d) = crate::rails::moved(p, g, 1 + vertical as u8) { g.dir = d; } else if faces(p, g) { (g.dir, g.flip) = crate::layout::mirrored(p, g.p, g.dir, g.flip, vertical); }
            for k in &mut g.set.setup.prio { *k = -*k; }
        }
        let (w, h) = (self.w, self.h); if !vertical { crate::wires::swap_sides(p, &mut self.parts); }
        crate::wires::turn_ties(&mut self.parts, |x, y| if vertical { (x, h - 1 - y) } else { (w - 1 - x, y) });
    }
    /// Modules by kind.
    pub fn modules(&self) -> Vec<(Id, u32)> { let mut m: BTreeMap<Id, u32> = BTreeMap::new(); for i in self.parts.iter().flat_map(|g| &g.mods) { *m.entry(*i).or_insert(0) += 1; } m.into_iter().collect() }
    /// Parts by kind, most numerous first.
    pub fn count(&self) -> Vec<(Id, u32)> { let mut m: BTreeMap<Id, u32> = BTreeMap::new(); for g in &self.parts { *m.entry(g.p).or_insert(0) += 1; } let mut v: Vec<_> = m.into_iter().collect(); v.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0)); v }
}

/// Things of one family can be swapped for each other: belts with belts, inserters with inserters.
pub fn family(p: &Protos, a: Id, b: Id) -> bool { let (a, b) = (&p.ents[a as usize], &p.ents[b as usize]); a.item.is_some() && b.item.is_some() && a.kind == b.kind && a.crafts.first() == b.crafts.first() && matches!(a.kind, Kind::Belt | Kind::Underground | Kind::Splitter | Kind::Inserter | Kind::Chest | Kind::Furnace | Kind::Assembler) && (a.w, a.h) == (b.w, b.h) && a.burner == b.burner | matches!(a.kind, Kind::Inserter | Kind::Furnace) }
/// The next better version of a thing, as a blank upgrade planner sees it.
pub fn better(p: &Protos, e: Id) -> Option<Id> {
    let id = p.ents[e as usize].id.as_str();
    let up = match id {
        "transport-belt" => "fast-transport-belt", "fast-transport-belt" => "express-transport-belt", "underground-belt" => "fast-underground-belt", "fast-underground-belt" => "express-underground-belt",
        "splitter" => "fast-splitter", "fast-splitter" => "express-splitter", "burner-inserter" => "inserter", "inserter" => "fast-inserter", "fast-inserter" => "bulk-inserter",
        "assembling-machine-1" => "assembling-machine-2", "assembling-machine-2" => "assembling-machine-3", "stone-furnace" => "steel-furnace", _ => return None,
    };
    p.ents.iter().position(|x| x.id == up).map(|i| i as Id)
}

/// Things with settings of their own besides a recipe.
pub fn can_set(k: Kind) -> bool { k != Kind::Pole && crate::circuits::wirable(k) }
pub fn wild(k: Kind) -> bool { k.wild() }

impl Game {
    pub fn settings(&self, e: &Ent) -> Settings { Settings { recipe: if self.p.ents[e.p as usize].kind == Kind::Assembler { e.recipe } else { None }, setup: e.setup.clone() } }
    pub fn as_ghost(&self, e: &Ent) -> Ghost { Ghost { p: e.p, x: e.x, y: e.y, dir: e.dir, entrance: e.entrance, set: self.settings(e), mods: e.mods.iter().filter(|m| m.n > 0).map(|m| m.item).chain(self.lacks(e.id)).collect(), flip: e.flip, ties: self.ties(e) } }
    /// Modules a machine still needs to be as it was planned.
    pub fn lacks(&self, id: u32) -> Vec<Id> {
        let (Some(w), Some(e)) = (self.s.player.plans.wants.get(&id), self.s.world.get(id)) else { return vec![] };
        if (e.p, e.x, e.y) != (w.0, w.1, w.2) { return vec![]; }
        let mut need = w.3.clone();
        for m in e.mods.iter().filter(|m| m.n > 0) { if let Some(k) = need.iter().position(|i| *i == m.item) { need.remove(k); } }
        need.retain(|i| self.module_fits(id, *i));
        need.truncate(e.mods.iter().filter(|m| m.n == 0).count());
        need
    }
    /// Such a list in words: "2 x speed module 3".
    pub fn modules_text(&self, l: &[Id]) -> String { let mut m: BTreeMap<Id, u32> = BTreeMap::new(); for i in l { *m.entry(*i).or_insert(0) += 1; } m.iter().map(|(i, n)| format!("{n} x {}", self.p.items[*i as usize].name.to_lowercase())).collect::<Vec<_>>().join(", ") }
    /// Plan for a machine to hold these modules. With `fill`, those carried go in at once.
    pub fn ask_modules(&mut self, id: u32, mods: Vec<Id>, fill: bool) {
        let Some(e) = self.s.world.get(id) else { return };
        let (k, name) = ((e.p, e.x, e.y, mods), self.p.ents[e.p as usize].name.clone());
        self.s.player.plans.wants.insert(id, k);
        if fill { for i in self.lacks(id) { if self.s.player.take(i, 1) == 1 && self.insert(id, i, 1, true) == 0 { let p = self.p.clone(); self.s.player.add(&p, i, 1); } } }
        let left = self.lacks(id);
        if left.is_empty() { self.s.player.plans.wants.remove(&id); } else { self.say(format!("{name} needs {}", self.modules_text(&left))); }
    }
    /// Give an entity settings copied elsewhere, as far as they fit it.
    pub fn apply(&mut self, id: u32, s: &Settings) {
        let Some(e) = self.s.world.get(id) else { return };
        if self.p.ents[e.p as usize].kind == Kind::Assembler { if let Some(r) = s.recipe { if self.s.research.enabled[r as usize] && self.p.makes(e.p, r as usize) { crate::ui::set_recipe(self, id, r as usize); } } if let Some(e) = self.s.world.get_mut(id) { e.setup = s.setup.clone(); } }
        else if can_set(self.p.ents[e.p as usize].kind) { let mut n = s.setup.clone(); self.adopt_groups(&mut n); self.s.world.get_mut(id).unwrap().setup = n; }
        self.circuits_changed(id);
    }
    /// Change what is set on an entity from its window.
    pub fn adjust(&mut self, id: u32, f: impl FnOnce(&mut Setup)) {
        let Some(e) = self.s.world.get(id) else { return };
        let (x, y, from) = (e.x, e.y, self.settings(e));
        f(&mut self.s.world.get_mut(id).unwrap().setup);
        let to = self.settings(self.s.world.get(id).unwrap());
        // Changes to one thing, one after the other, are undone together.
        if let Some(Step::Set { x: a, y: b, to: t, .. }) = self.s.player.plans.undo.last_mut().filter(|d| d.name == "Changed settings" && d.steps.len() == 1).and_then(|d| d.steps.last_mut()) { if (*a, *b) == (x, y) && *t == from { *t = to; self.s.player.plans.redo.clear(); return; } }
        if from != to { self.did("Changed settings", vec![Step::Set { x, y, from, to }]); }
    }
    /// Copy one entity's settings onto another by hand.
    pub fn paste_settings(&mut self, id: u32, of: Id, s: &Settings) {
        let Some(e) = self.s.world.get(id) else { return };
        let (q, o) = (&self.p.ents[e.p as usize], &self.p.ents[of as usize]);
        // A machine's settings on a chest that asks: what the machine uses in half a minute.
        let asks = if let (Some(r), true) = (s.recipe, o.kind == Kind::Assembler && q.role.map_or(false, |r| r.asks())) { Some(self.half_minute(of, r as usize)) } else { None };
        if q.kind != o.kind && asks.is_none() { self.paste_condition(id, o.kind, s); return; }
        let (x, y, from) = (e.x, e.y, self.settings(e));
        if let Some(v) = asks { let s = &mut self.s.world.get_mut(id).unwrap().setup; s.asks = v; s.caps.clear(); } else { self.apply(id, s); }
        let to = self.settings(self.s.world.get(id).unwrap());
        if from != to { self.did("Pasted settings", vec![Step::Set { x, y, from, to }]); }
    }

    /// Drop marks whose entity is gone or has changed. Cheap: only looks when something was built or removed.
    pub fn tidy_plans(&mut self) {
        if self.s.player.plans.seen == self.s.world.version { return; }
        let (w, l) = (&self.s.world, &mut self.s.player.plans);
        l.seen = w.version;
        l.decon.retain(|id, m| w.get(*id).map_or(false, |e| (e.p, e.x, e.y) == *m));
        l.upgrade.retain(|id, m| w.get(*id).map_or(false, |e| (e.p, e.x, e.y) == (m.0, m.1, m.2)));
        l.wants.retain(|id, m| w.get(*id).map_or(false, |e| (e.p, e.x, e.y) == (m.0, m.1, m.2) && e.mods.iter().any(|s| s.n == 0)));
    }

    /// How a planned thing fits where it is meant to go. Other ghosts never stand in the way.
    pub fn fit(&self, g: &Ghost) -> Fit {
        let p = &self.p;
        if p.ents[g.p as usize].kind == Kind::Rail { return self.fit_rail(g); }
        let (w, h) = World::dims(p, g.p, g.dir);
        if let Some(o) = self.s.world.at(g.x, g.y) {
            if (o.x, o.y, o.w, o.h) == (g.x, g.y, w, h) && !self.s.player.plans.decon.contains_key(&o.id) {
                if o.p == g.p && (o.dir, o.flip) == (g.dir, g.flip) { return Fit::Same; }
                if (o.p == g.p || family(p, o.p, g.p)) && p.ents[o.p as usize].kind != Kind::Underground { return if (o.dir, o.flip) == (g.dir, g.flip) { Fit::Swap } else { Fit::Turn }; }
            }
        }
        let mut worst = Fit::Free;
        for y in g.y..g.y + h { for x in g.x..g.x + w {
            if World::ix(x, y).is_none() || !self.s.world.is_charted(x, y) { return Fit::Blocked; }
            if !self.s.world.rails_on(x, y).is_empty() && !(p.ents[g.p as usize].kind == Kind::Gate && self.s.world.level_crossing(x, y, g.dir)) { return Fit::Blocked; }
            match self.s.world.at(x, y) { Some(o) if wild(p.ents[o.p as usize].kind) => worst = Fit::Wild, Some(_) => return Fit::Blocked, None => {} }
        } }
        // The shore and water rules, asked as if the trees were gone.
        if worst == Fit::Free { if self.s.world.blocked(p, g.p, g.x, g.y, g.dir).is_some() { return Fit::Blocked; } }
        else { for y in g.y..g.y + h { for x in g.x..g.x + w { if self.s.world.is_water(x, y) { return Fit::Blocked; } } } }
        worst
    }

    /// Plan for a thing to be here. Returns whether anything changed.
    fn want(&mut self, g: &Ghost) -> bool {
        let p = self.p.clone();
        if let Some(o) = self.stands(g) { if (o.p, o.x, o.y) == (g.p, g.x, g.y) { let id = o.id; let a = self.s.player.plans.decon.remove(&id).is_some(); if a { self.s.world.version += 1; } return a; } }
        if self.s.player.plans.planned(&p, g).map_or(false, |i| self.s.player.plans.ghosts[&i] == *g) { return false; }
        self.s.player.plans.add(&p, g.clone());
        true
    }
    /// Plan for a thing to be gone.
    fn unwant(&mut self, g: &Ghost) -> bool {
        if let Some(id) = self.s.player.plans.planned(&self.p, g) { self.s.player.plans.drop_ghost(id); return true; }
        if let Some(o) = self.stands(g) { if o.p == g.p && (o.x, o.y) == (g.x, g.y) { let id = o.id; return self.mark(id); } }
        false
    }
    /// What stands where a planned thing goes. For a track, the same track.
    pub fn stands(&self, g: &Ghost) -> Option<&Ent> { if self.p.ents[g.p as usize].kind == Kind::Rail { self.s.world.rail_at(g.dir, g.x, g.y).and_then(|i| self.s.world.get(i)) } else { self.s.world.at(g.x, g.y) } }
    fn mark(&mut self, id: u32) -> bool {
        let Some(e) = self.s.world.get(id) else { return false };
        let k = (e.p, e.x, e.y);
        self.s.player.plans.upgrade.remove(&id);
        self.s.player.plans.decon.insert(id, k).is_none()
    }

    // ---- placing plans ----

    pub fn place_ghost(&mut self, g: Ghost, force: u8) -> bool { let one = Print { w: 0, h: 0, parts: vec![g.moved(-g.x, -g.y)], ..Default::default() }; self.place_print(&one, g.x, g.y, force, "Planned") }

    /// Lay a print down with its corner at a tile. `force` 0 wants every part to fit; 1 clears trees and rocks and skips parts that do not fit; 2 clears everything in the way.
    pub fn place_print(&mut self, pr: &Print, tx: i32, ty: i32, force: u8, verb: &str) -> bool {
        let p = self.p.clone();
        let parts: Vec<Ghost> = pr.parts.iter().map(|g| g.moved(tx, ty)).collect();
        let fits: Vec<Fit> = parts.iter().map(|g| self.fit(g)).collect();
        if force == 0 && fits.iter().any(|f| matches!(f, Fit::Wild | Fit::Turn | Fit::Blocked)) { self.say("Something is in the way. Hold Shift to build around it"); return false; }
        let mut steps = vec![];
        for (g, f) in parts.into_iter().zip(fits) {
            let on = cover(&p, &g);
            match f {
                Fit::Same => { let o = self.stands(&g).unwrap(); let (id, from) = (o.id, self.settings(o)); if g.set != Settings::default() && from != g.set { self.apply(id, &g.set); steps.push(Step::Set { x: g.x, y: g.y, from, to: g.set.clone() }); } steps.extend(self.tie_up(id, &g.ties)); if !g.mods.is_empty() { let near = self.in_reach(id); self.ask_modules(id, g.mods, near); } }
                Fit::Turn | Fit::Blocked if force < 2 => {}
                Fit::Swap | Fit::Turn => {
                    let o = self.s.world.at(g.x, g.y).unwrap(); let (id, op, od) = (o.id, o.p, (o.dir, o.flip));
                    if od != (g.dir, g.flip) { let mut e = self.as_ghost(self.s.world.get(id).unwrap()); steps.push(Step::Del(e.clone())); { let o = self.s.world.get_mut(id).unwrap(); o.dir = g.dir; o.flip = g.flip; } self.s.world.version += 1; self.s.world.rail_version += 1; e.dir = g.dir; e.flip = g.flip; steps.push(Step::Add(e)); }
                    if op != g.p { self.plan_upgrade(id, g.p); steps.push(Step::Upgrade { x: g.x, y: g.y, to: g.p }); }
                    if g.set != Settings::default() { self.apply(id, &g.set); }
                    steps.extend(self.tie_up(id, &g.ties));
                    if !g.mods.is_empty() { self.ask_modules(id, g.mods, false); }
                }
                _ => {
                    let kind = p.ents[g.p as usize].kind;
                    if f == Fit::Blocked && on.iter().any(|(x, y)| !self.s.world.is_charted(*x, *y) || (self.s.world.is_water(*x, *y) && kind != Kind::Pump)) { continue; }
                    if f == Fit::Blocked && kind == Kind::Rail && (g.x.rem_euclid(2), g.y.rem_euclid(2)) != crate::rails::shape(g.dir).odd { continue; }
                    for (x, y) in on {
                        let id = self.s.world.id_at(x, y);
                        let under = if matches!(kind, Kind::Rail | Kind::Gate) { vec![] } else { self.s.world.rails_on(x, y).to_vec() };
                        for id in under.into_iter().chain((id != 0).then_some(id)) { if self.mark(id) { let e = self.s.world.get(id).unwrap(); if !wild(p.ents[e.p as usize].kind) { steps.push(Step::Del(self.as_ghost(e))); } } }
                    }
                    for o in self.s.player.plans.clear(&p, &g) { steps.push(Step::Del(o)); }
                    self.s.player.plans.add(&p, g.clone());
                    steps.push(Step::Add(g));
                }
            }
        }
        if steps.is_empty() { return false; }
        let n = steps.len();
        self.did(&format!("{verb} {}", if pr.w == 0 { p.ents[pr.parts[0].p as usize].name.to_lowercase() } else { format!("{n} thing{}", if n == 1 { "" } else { "s" }) }), steps);
        true
    }
    fn plan_upgrade(&mut self, id: u32, to: Id) -> bool { let Some(e) = self.s.world.get(id) else { return false }; let m = (e.p, e.x, e.y, to); self.s.player.plans.upgrade.insert(id, m) != Some(m) }

    /// After something real is built: it takes over the settings of a ghost of its kind, and any ghosts under it are gone.
    pub fn fill_ghosts(&mut self, id: u32, by_hand: bool) {
        let Some(e) = self.s.world.get(id) else { return };
        let (ep, x, y) = (e.p, e.x, e.y);
        let (p, me) = (self.p.clone(), self.as_ghost(e));
        for g in self.s.player.plans.clear(&p, &me) { if (g.x, g.y) == (x, y) && self.p.ents[g.p as usize].kind == self.p.ents[ep as usize].kind {
            // A plain assembling machine goes down facing north; its pipes belong where the plan has them.
            if by_hand && self.p.ents[ep as usize].kind == Kind::Assembler && faces(&self.p, &g) { let e = self.s.world.get_mut(id).unwrap(); (e.dir, e.flip) = (g.dir, g.flip); self.s.world.version += 1; }
            self.apply(id, &g.set); self.tie_up(id, &g.ties); if !g.mods.is_empty() { self.ask_modules(id, g.mods, by_hand); } if g.p == ep && g.dir == self.s.world.get(id).unwrap().dir { self.s.world.get_mut(id).unwrap().entrance = g.entrance; self.s.world.version += 1; } } }
    }

    /// Leave a plan where something of ours was destroyed.
    pub fn leave_ghost(&mut self, g: Ghost) { let p = self.p.clone(); self.s.player.plans.add(&p, g); }

    // ---- picking an area ----

    /// Entities and ghosts touching a rectangle of tiles (corners included), in a fixed order.
    pub fn in_area(&self, a: (i32, i32), b: (i32, i32)) -> (Vec<u32>, Vec<u32>) {
        let (x0, x1, y0, y1) = (a.0.min(b.0).max(0), a.0.max(b.0).min(SIZE - 1), a.1.min(b.1).max(0), a.1.max(b.1).min(SIZE - 1));
        let (mut ids, mut gs) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
        for y in y0..=y1 { for x in x0..=x1 { if !self.s.world.is_charted(x, y) { continue; } let i = self.s.world.id_at(x, y); if i != 0 { ids.insert(i); } ids.extend(self.s.world.rails_on(x, y)); gs.extend(self.s.player.plans.ghosts_at(x, y)); } }
        (ids.into_iter().collect(), gs.into_iter().collect())
    }
    /// What a planning tool would act on in an area. `other` is the shift or right-button version of the tool.
    pub fn chosen(&self, t: Tool, other: bool, a: (i32, i32), b: (i32, i32)) -> (Vec<u32>, Vec<u32>) {
        let (ids, gs) = self.in_area(a, b);
        let l = &self.s.player.plans;
        let kind = |i: &u32| { let e = self.s.world.get(*i).unwrap(); (e.p, self.p.ents[e.p as usize].kind) };
        match t {
            Tool::Decon if other => (ids.into_iter().filter(|i| l.decon.contains_key(i)).collect(), vec![]),
            Tool::Decon => {
                let ok = |e: Id| if l.wild_only { wild(self.p.ents[e as usize].kind) } else { l.decon_only.is_empty() || l.decon_only.contains(&e) };
                (ids.into_iter().filter(|i| ok(kind(i).0) && !l.decon.contains_key(i)).collect(), gs.into_iter().filter(|i| ok(l.ghosts[i].p)).collect())
            }
            Tool::Upgrade if other => (ids.into_iter().filter(|i| l.upgrade.contains_key(i)).collect(), vec![]),
            Tool::Upgrade => (ids.into_iter().filter(|i| self.upgrade_for(kind(i).0).is_some() && !l.decon.contains_key(i)).collect(), gs.into_iter().filter(|i| self.upgrade_for(l.ghosts[i].p).is_some()).collect()),
            _ => (ids.into_iter().filter(|i| !wild(kind(i).1) && !l.decon.contains_key(i)).collect(), gs),
        }
    }
    /// What the upgrade planner turns a thing into: its own rules if it has any, else the next better version that is unlocked.
    pub fn upgrade_for(&self, e: Id) -> Option<Id> {
        let rules = &self.s.player.plans.rules;
        if rules.iter().any(|r| r.1.is_some()) { return rules.iter().find(|r| r.0 == e).and_then(|r| r.1).filter(|t| *t != e); }
        better(&self.p, e)
    }
    /// Finish a drag with a planning tool.
    pub fn use_tool(&mut self, t: Tool, other: bool, a: (i32, i32), b: (i32, i32)) -> Option<Print> {
        let (ids, gs) = self.chosen(t, other, a, b);
        if ids.is_empty() && gs.is_empty() { return None; }
        let mut steps = vec![];
        let mut out = None;
        if matches!(t, Tool::Copy | Tool::Cut | Tool::NewPrint) { out = Some(self.make_print(&ids, &gs, t == Tool::Cut)); }
        match t {
            Tool::Decon if other => for i in ids { let g = self.as_ghost(self.s.world.get(i).unwrap()); let w = wild(self.p.ents[g.p as usize].kind); self.s.player.plans.decon.remove(&i); if !w { steps.push(Step::Add(g)); } },
            Tool::Decon | Tool::Cut => {
                for i in ids { let g = self.as_ghost(self.s.world.get(i).unwrap()); let w = wild(self.p.ents[g.p as usize].kind); if self.mark(i) && !w { steps.push(Step::Del(g)); } }
                for i in gs { if let Some(g) = self.s.player.plans.drop_ghost(i) { steps.push(Step::Del(g)); } }
            }
            Tool::Upgrade if other => for i in ids { if let Some(m) = self.s.player.plans.upgrade.remove(&i) { steps.push(Step::Cancel { x: m.1, y: m.2, to: m.3 }); } },
            Tool::Upgrade => {
                for i in ids { let e = self.s.world.get(i).unwrap(); let (x, y, ep) = (e.x, e.y, e.p); if let Some(to) = self.upgrade_for(ep) { if self.plan_upgrade(i, to) { steps.push(Step::Upgrade { x, y, to }); } } }
                for i in gs { let to = self.upgrade_for(self.s.player.plans.ghosts[&i].p); if let (Some(to), Some(g)) = (to, self.s.player.plans.ghosts.get_mut(&i)) { let old = g.clone(); g.p = to; let new = g.clone(); steps.push(Step::Del(old)); steps.push(Step::Add(new)); } }
            }
            _ => {}
        }
        let n = steps.len();
        let what = match (t, other) { (Tool::Decon, true) | (Tool::Upgrade, true) => "Cancelled orders on", (Tool::Upgrade, _) => "Upgrade of", (Tool::Cut, _) => "Cut", _ => "Removal of" };
        if n > 0 { self.did(&format!("{what} {n} thing{}", if n == 1 { "" } else { "s" }), steps); }
        self.s.world.version += 1;
        out
    }
    fn make_print(&self, ids: &[u32], gs: &[u32], moving: bool) -> Print {
        let mut parts: Vec<Ghost> = ids.iter().map(|i| self.as_ghost(self.s.world.get(*i).unwrap())).chain(gs.iter().map(|i| self.s.player.plans.ghosts[i].clone())).collect();
        let (x0, y0) = (parts.iter().map(|g| g.x).min().unwrap(), parts.iter().map(|g| g.y).min().unwrap());
        self.trim_ties(&mut parts, moving);
        for g in &mut parts { *g = g.moved(-x0, -y0); }
        parts.sort_by_key(|g| (g.y, g.x));
        let size = |f: fn((i32, i32)) -> i32, at: fn(&Ghost) -> i32| parts.iter().map(|g| at(g) + f(World::dims(&self.p, g.p, g.dir))).max().unwrap();
        let (w, h) = (size(|d| d.0, |g| g.x), size(|d| d.1, |g| g.y));
        let mut pr = Print { name: String::new(), icons: vec![], parts, w, h };
        // The biggest kinds of machine make the clearest picture.
        let mut c = pr.count(); c.sort_by_key(|x| { let q = &self.p.ents[x.0 as usize]; (std::cmp::Reverse(q.w * q.h), std::cmp::Reverse(x.1), x.0) });
        pr.icons = c.iter().take(4).filter_map(|x| self.p.ents[x.0 as usize].item).collect();
        pr
    }
    pub fn keep_clip(&mut self, pr: Print) { let l = &mut self.s.player.plans; l.clips.insert(0, pr); l.clips.truncate(20); l.clip = 0; }
    /// The print the pointer carries, if it carries one.
    pub fn held_print(&self) -> Option<&Print> { let l = &self.s.player.plans; match self.s.player.tool { Tool::Paste => l.clips.get(l.clip), Tool::Print(i) => l.prints.get(i), _ => None } }
    pub fn held_print_mut(&mut self) -> Option<&mut Print> { let l = &mut self.s.player.plans; match self.s.player.tool { Tool::Paste => l.clips.get_mut(l.clip), Tool::Print(i) => l.prints.get_mut(i), _ => None } }
    /// Where a held print's corner goes for the current aim.
    pub fn print_corner(&self, pr: &Print) -> (i32, i32) { let a = self.s.player.aim; let f = |a: i32, n: i32| if n % 2 == 1 { a.div_euclid(T) - n / 2 } else { (a + T / 2).div_euclid(T) - n / 2 }; crate::rails::on_grid(&self.p, pr, a, (f(a.0, pr.w), f(a.1, pr.h))) }

    // ---- undo ----

    pub fn did(&mut self, name: &str, steps: Vec<Step>) {
        let l = &mut self.s.player.plans;
        l.redo.clear();
        // Everything built or mined in one press of the button is one deed.
        if let (true, Some(d)) = (self.s.player.same_press, l.undo.last_mut()) { if d.name == name { d.steps.extend(steps); return; } }
        l.undo.push(Deed { name: name.into(), steps });
        if l.undo.len() > 100 { l.undo.remove(0); }
        self.s.player.same_press = self.s.player.left || self.s.player.right;
    }
    fn step(&mut self, s: &Step, forward: bool) {
        let mark = |g: &mut Game, x: i32, y: i32, to: Id, on: bool| { let id = g.s.world.id_at(x, y); if on { if g.s.world.get(id).map_or(false, |e| e.p != to) { g.plan_upgrade(id, to); } } else { g.s.player.plans.upgrade.remove(&id); } };
        match s {
            Step::Add(g) => { if forward { self.want(g); } else { self.unwant(g); } }
            Step::Del(g) => { if forward { self.unwant(g); } else { self.want(g); } }
            Step::Upgrade { x, y, to } => mark(self, *x, *y, *to, forward),
            Step::Cancel { x, y, to } => mark(self, *x, *y, *to, !forward),
            Step::Floor { x, y, from, to } => { let (was, now) = if forward { (*from, *to) } else { (*to, *from) }; self.refloor(*x, *y, was, now); }
            Step::Fill => {}
            Step::Wire { a, b, hue, on } => self.set_wire(*a, *b, *hue, *on == forward),
            Step::Set { x, y, from, to } => { let id = self.s.world.id_at(*x, *y); if id != 0 { let s = if forward { to } else { from }; self.apply(id, s); } }
        }
    }
    /// Swap one floor tile for another by hand, if it is still what it was.
    fn refloor(&mut self, x: i32, y: i32, was: Option<Id>, now: Option<Id>) {
        if self.s.world.floor.get(&(x, y)).copied() != was || self.s.world.is_water(x, y) { return; }
        let p = self.p.clone();
        if let Some(i) = now {
            if self.s.player.take(i, 1) == 0 {
                if self.s.player.hand.n > 0 && self.s.player.hand.item == i { self.s.player.hand.n -= 1; } else { self.say(format!("You have no {}", p.items[i as usize].name.to_lowercase())); return; }
            }
        }
        if let Some(i) = was { if self.s.player.add(&p, i, 1) == 0 { if let Some(k) = now { self.s.player.add(&p, k, 1); } self.say("Inventory is full"); return; } }
        match now { Some(i) => { self.s.world.floor.insert((x, y), i); } None => { self.s.world.floor.remove(&(x, y)); } }
    }
    /// Floors are changed by hand, so all of a deed's tiles have to be within reach.
    fn floors_far(&self, d: &Deed) -> bool { d.steps.iter().any(|s| match s { Step::Floor { x, y, .. } => self.dist_to(x * T + T / 2, y * T + T / 2) > (self.p.character.reach + 3) * T, _ => false }) }
    pub fn undo(&mut self) {
        let Some(d) = self.s.player.plans.undo.pop() else { self.say("Nothing to undo"); return };
        if d.steps.iter().all(|s| matches!(s, Step::Fill)) { self.say("Cannot undo landfill: hold the right button with landfill in hand to dig it out"); return; }
        if self.floors_far(&d) { self.say(format!("Too far away to undo: {}", d.name.to_lowercase())); self.s.player.plans.undo.push(d); return; }
        for s in d.steps.iter().rev() { self.step(s, false); }
        // What was built stays until it is taken away, and what was taken away is only planned again.
        let there = |s: &Step| match s { Step::Add(g) => self.stands(g).map_or(false, |e| self.s.player.plans.decon.contains_key(&e.id)), _ => false };
        let gone = |s: &Step| matches!(s, Step::Del(g) if self.s.player.plans.planned(&self.p, g).is_some());
        let next = if d.steps.iter().any(there) { ". Marked in red to be mined" } else if d.steps.iter().any(gone) { ". Planned again, to be built" } else { "" };
        self.say(format!("Undone: {}{next}", d.name.to_lowercase()));
        self.s.player.plans.redo.push(d); self.s.world.version += 1;
    }
    pub fn redo(&mut self) {
        let Some(d) = self.s.player.plans.redo.pop() else { self.say("Nothing to redo"); return };
        if self.floors_far(&d) { self.say(format!("Too far away to redo: {}", d.name.to_lowercase())); self.s.player.plans.redo.push(d); return; }
        self.say(format!("Redone: {}", d.name.to_lowercase()));
        for s in &d.steps { self.step(s, true); }
        self.s.player.plans.undo.push(d); self.s.world.version += 1;
    }

    /// Keep the research queue moving: finished technologies leave it and the first one left is worked on.
    pub fn queue_tick(&mut self) {
        let mut q = std::mem::take(&mut self.s.player.plans.queue);
        q.retain(|t| !self.s.research.done[*t]);
        self.research_told(&mut q);
        if let Some(c) = self.s.research.current { if !q.contains(&c) && !self.s.research.done[c] { q.insert(0, c); } }
        if self.s.research.current != q.first().copied() { self.s.research.current = q.first().copied(); }
        self.s.player.plans.queue = q;
    }
    /// Could this technology be queued now: everything it needs is done or already waiting?
    pub fn can_queue(&self, t: usize) -> bool { let q = &self.s.player.plans.queue; let x = &self.p.techs[t]; !self.s.research.done[t] && x.trigger.is_none() && !q.contains(&t) && q.len() < 7 && x.prereqs.iter().all(|k| self.s.research.done[*k] || q.contains(k)) }
    /// A technology and everything still to be done before it that is not queued yet, in an order that works.
    pub fn needed(&self, t: usize) -> Vec<usize> {
        fn add(g: &Game, t: usize, out: &mut Vec<usize>) { if g.s.research.done[t] || g.s.player.plans.queue.contains(&t) || out.contains(&t) { return; } for q in &g.p.techs[t].prereqs { add(g, *q, out); } out.push(t); }
        let mut out = vec![]; add(self, t, &mut out); out
    }
    pub fn dequeue(&mut self, t: usize) {
        // Whatever waited on it leaves the queue too.
        let mut out = vec![t];
        let l = &mut self.s.player.plans.queue;
        while let Some(t) = out.pop() { if self.s.research.current == Some(t) { self.s.research.current = None; } l.retain(|k| *k != t); out.extend(l.iter().copied().filter(|k| self.p.techs[*k].prereqs.contains(&t))); }
    }
}
