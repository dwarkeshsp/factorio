//! Plans laid over the world: ghosts of things to build, marks on things to remove or upgrade, copies, blueprints, and undo.
//! Nothing here moves items. Placing the real thing on a ghost, or mining a marked thing, is what carries a plan out.
use crate::motorpool::*;
use crate::circuits::Sig;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};
use crate::sheets::*;
use std::collections::{BTreeMap, BTreeSet};

/// What a player has set on an entity, as copied from one to another and kept in ghosts and blueprints.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Settings { pub recipe: Option<u16>, #[serde(default, skip_serializing_if = "Setup::plain")] pub setup: Setup }

/// Something planned: where it goes, or in a blueprint where it stands from the top left corner.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Ghost { pub p: Id, pub x: i32, pub y: i32, pub dir: u8, pub entrance: bool, pub set: Settings, /** Modules it is to hold. */ #[serde(default, skip_serializing_if = "Vec::is_empty")] pub mods: Vec<Id>, #[serde(default, skip_serializing_if = "no")] pub flip: bool, /** Its red and green wires, and copper ones to power switches. */ #[serde(default, skip_serializing_if = "Vec::is_empty")] pub ties: Vec<crate::circuits::Tie>, /** A pole whose copper wires are all among those: it strings none by itself. */ #[serde(default, skip_serializing_if = "no")] pub strung: bool }

/// The pictures on a sheet, which older saves kept as numbers of items.
pub fn pictures<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Sig>, D::Error> {
    #[derive(Deserialize)] #[serde(untagged)] enum One { Item(Id), Sig(Sig) }
    Ok(Vec::<One>::deserialize(d)?.into_iter().map(|o| match o { One::Item(i) => Sig::Item(i), One::Sig(s) => s }).collect())
}
#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Print { pub name: String, #[serde(default, deserialize_with = "pictures")] pub icons: Vec<Sig>, pub parts: Vec<Ghost>, pub w: i32, pub h: i32,
    /// Floors and landfill, by the item they are laid from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub tiles: Vec<(i32, i32, Id)>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub grid: Option<Grid>,
    /// What is asked for each time it is placed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub params: Vec<Param>,
    /// Locomotives and wagons.
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub coaches: Vec<crate::train_plans::CoachPlan>,
    /// The interrupts that their schedules name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")] pub interrupts: BTreeMap<String, crate::dispatch::Interrupt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub cars: Vec<CarPlan> }
/// The grid a print snaps to: its cells, where the print lies in one, and, if the grid is fixed to the world, how far that is shifted.
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Grid { pub w: i32, pub h: i32, pub ox: i32, pub oy: i32, pub fixed: bool, pub dx: i32, pub dy: i32 }
/// What a blueprint may ask for: an item, a number or another signal that its buildings are set to.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Debug)]
pub enum Asked { Item(Id), Count(i64), /** A signal that is no item. */ Virt(u8), /** No answer: what was set is taken away. */ Nothing }
/// One such question. An item can follow from another: the nth ingredient of what was answered there. A number can have a name, for the formulas of later ones, or follow from a formula itself.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Param { pub what: Asked, pub name: String, #[serde(default)] pub of: Option<(usize, usize)>, #[serde(default)] pub var: String, #[serde(default)] pub formula: String }

/// What is planned for the floor of a tile: nothing, something to be laid, or that it be taken up.
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, Debug)]
pub enum Wish { #[default] None, Lay(Id), Lift }

#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum Step { Add(Ghost), Del(Ghost), Upgrade { x: i32, y: i32, to: Id, /** What stood there before. */ #[serde(default)] from: Option<Id> }, Cancel { x: i32, y: i32, to: Id }, Set { x: i32, y: i32, from: Settings, to: Settings },
    /// Other modules for a machine.
    Mods { x: i32, y: i32, from: Vec<Id>, to: Vec<Id> },
    /// A floor tile laid, swapped or taken up; and water filled in, which stays.
    Floor { x: i32, y: i32, from: Option<Id>, to: Option<Id> }, Fill,
    /// A building turned: direction, flipped, and whether it is the way in.
    Turn { x: i32, y: i32, from: (u8, bool, bool), to: (u8, bool, bool) },
    /// A wire tied on or taken off.
    Wire { a: crate::wires::End, b: crate::wires::End, hue: crate::circuits::Hue, on: bool },
    /// A locomotive or wagon planned, or with `add` false marked to be taken away.
    Coach { id: u32, plan: crate::train_plans::CoachPlan, add: bool },
    /// Something about a vehicle.
    Car(CarStep),
    /// A change of what is planned for a floor tile.
    Wish { x: i32, y: i32, from: Wish, to: Wish } }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Deed { pub name: String, pub steps: Vec<Step> }

/// What the pointer carries when it is not an item.
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, Debug)]
pub enum Tool { #[default] None, Copy, Cut, Paste, NewPrint, /** A sheet of the library, by its number: a blueprint, a planner or a book. */ Print(usize), Decon, Upgrade, Ghost(Id), Wire(crate::circuits::Hue), /** The upgrade planner backwards. */ Downgrade, /** The remote for the artillery. */ Artillery, /** The remote for spidertrons. */ Spider, /** The one for discharge defenses. */ Zap }
impl Tool { pub fn selects(&self) -> bool { matches!(self, Tool::Copy | Tool::Cut | Tool::NewPrint | Tool::Decon | Tool::Upgrade) } }

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Plans {
    pub ghosts: BTreeMap<u32, Ghost>, tiles: BTreeMap<u32, u32>, next: u32,
    /// Planned tracks by tile: they may lie across each other.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")] rails: BTreeMap<u32, Vec<u32>>,
    /// Marked entities, with what and where they were so that a reused number is not mistaken for them.
    pub decon: BTreeMap<u32, (Id, i32, i32)>, pub upgrade: BTreeMap<u32, (Id, i32, i32, Id)>,
    /// Modules that machines built from a plan still wait for, with what and where the machines are.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")] pub orders: BTreeMap<u32, crate::orders::Order>,
    #[serde(default)] pub wants: BTreeMap<u32, (Id, i32, i32, Vec<Id>)>,
    pub clips: Vec<Print>, pub clip: usize,
    /// While the deconstruction planner is dragged: 1 for its filters the other way round, 2 for floors along with things.
    #[serde(skip)] pub twist: u8,
    /// The library, and what it was before it had books.
    #[serde(default)] pub shelf: BTreeMap<usize, Sheet>, #[serde(default, skip_serializing_if = "Vec::is_empty")] prints: Vec<Print>,
    /// The library is open at the sheets of this game instead of the player's own.
    #[serde(default)] pub game_tab: bool,
    /// Floors to be laid and taken up, and things on the ground to be picked up, by tile.
    #[serde(default)] pub floors: BTreeMap<u32, Id>, #[serde(default)] pub lifts: BTreeSet<u32>, #[serde(default)] pub litter: BTreeSet<u32>,
    /// Machines whose modules are to be exchanged for those they wait for.
    #[serde(default)] pub swaps: BTreeSet<u32>,
    /// Fish to be caught, by the middle tile of their round, and since when they hold still.
    #[serde(default)] pub fish: BTreeMap<u32, u64>,
    pub undo: Vec<Deed>, pub redo: Vec<Deed>,
    /// The planners of the shortcut bar.
    #[serde(default)] pub decon_rules: Decon, #[serde(default)] pub upgrade_rules: Pairs,
    /// Technologies waiting, the one being researched first.
    pub queue: Vec<usize>,
    seen: u64,
}

/// How a part of a plan fits the spot it is meant for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fit { Free, Same, Swap, Turn, Wild, Blocked, /** Once landfill has been laid. */ Fill }

/// Does it matter which way this faces?
pub fn turns(k: Kind) -> bool { !matches!(k, Kind::Chest | Kind::Pole | Kind::Pipe | Kind::Furnace | Kind::Lab | Kind::Solar | Kind::Accumulator | Kind::Lamp | Kind::Beacon | Kind::Silo | Kind::Pad | Kind::Wall | Kind::Turret | Kind::Laser | Kind::Mine | Kind::Artillery | Kind::Radar | Kind::Roboport | Kind::Reactor | Kind::HeatPipe | Kind::Switch | Kind::Speaker | Kind::Panel | Kind::Tree | Kind::Rock) }
/// The same for a planned thing: an ordinary assembling machine has a front only when its recipe needs pipes.
fn faces(p: &Protos, g: &Ghost) -> bool { let k = p.ents[g.p as usize].kind; turns(k) && !(k == Kind::Assembler && crate::player::layout_free(p, g.p) && !g.set.recipe.map_or(false, |r| p.recipes[r as usize].has_fluid())) }
pub fn tile(x: i32, y: i32) -> u32 { (y * SIZE + x) as u32 }
pub fn untile(t: u32) -> (i32, i32) { (t as i32 % SIZE, t as i32 / SIZE) }
/// The tiles a planned thing takes up.
pub fn cover(p: &Protos, g: &Ghost) -> Vec<(i32, i32)> { if p.ents[g.p as usize].kind == Kind::Rail { return crate::rails::shape(g.dir).tiles.iter().map(|t| (g.x + t.0, g.y + t.1)).collect(); } let (w, h) = World::dims(p, g.p, g.dir); (g.y..g.y + h).flat_map(|y| (g.x..g.x + w).map(move |x| (x, y))).collect() }

impl Plans {
    /// Blueprints of a game from before the library had books.
    pub fn unpack(&mut self) { for (i, p) in std::mem::take(&mut self.prints).into_iter().enumerate() { let mut s = Sheet::new(What::Print(p), None); s.at = i as u32; self.shelf.insert(i, s); } }
    pub fn wish(&self, x: i32, y: i32) -> Wish { if World::ix(x, y).is_none() { return Wish::None; } let t = tile(x, y); match self.floors.get(&t) { Some(i) => Wish::Lay(*i), None if self.lifts.contains(&t) => Wish::Lift, None => Wish::None } }
    pub fn set_wish(&mut self, x: i32, y: i32, w: Wish) { if World::ix(x, y).is_none() { return; } let t = tile(x, y); self.floors.remove(&t); self.lifts.remove(&t); match w { Wish::Lay(i) => { self.floors.insert(t, i); } Wish::Lift => { self.lifts.insert(t); } Wish::None => {} } }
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
    /// The plans that cannot stand together with this one. Tracks may cross tracks, and gates stand on them.
    fn clash(&self, p: &Protos, g: &Ghost) -> BTreeSet<u32> {
        let kind = |g: &Ghost| p.ents[g.p as usize].kind;
        cover(p, g).into_iter().flat_map(|(x, y)| self.ghosts_at(x, y)).filter(|id| self.ghosts.get(id).map_or(false, |o| !match (kind(g), kind(o)) { (Kind::Rail, Kind::Rail) => (g.x, g.y, g.dir) != (o.x, o.y, o.dir), (Kind::Rail, Kind::Gate) | (Kind::Gate, Kind::Rail) => true, _ => false })).collect()
    }
    fn clear(&mut self, p: &Protos, g: &Ghost) -> Vec<Ghost> { self.clash(p, g).into_iter().filter_map(|id| self.drop_ghost(id)).collect() }
    /// Whether the place is taken by a plan that this one is no other version of.
    pub fn taken(&self, p: &Protos, g: &Ghost) -> bool {
        let belt = |e: Id| crate::layout::is_belt(p.ents[e as usize].kind);
        self.clash(p, g).into_iter().any(|id| { let o = &self.ghosts[&id]; !(belt(o.p) && belt(g.p) || (o.p == g.p || family(p, o.p, g.p)) && (o.x, o.y) == (g.x, g.y) && World::dims(p, o.p, o.dir) == World::dims(p, g.p, g.dir)) })
    }
}

impl Print {
    /// Move everything so that the top left corner is at nought, and measure it. Returns where that corner was. A vehicle counts for three by three tiles.
    pub fn square(&mut self, p: &Protos) -> (i32, i32) {
        let xs = |f: &dyn Fn(i32, i32) -> i32, m: bool| { let v = self.parts.iter().map(|g| f(g.x, g.y)).chain(self.tiles.iter().map(|t| f(t.0, t.1))).chain(self.cars.iter().map(|c| { let t = c.tile(); f(t.0 - 1, t.1 - 1) })); if m { v.min() } else { v.max() }.unwrap_or(0) };
        let (mut x0, mut y0) = (xs(&|x, _| x, true), xs(&|_, y| y, true));
        let mut span = self.coaches_span();
        if let Some(s) = &mut span {
            if self.parts.is_empty() && self.tiles.is_empty() && self.cars.is_empty() { (x0, y0) = (s.0, s.1); }
            (x0, y0) = (x0.min(s.0), y0.min(s.1));
            // Without track of its own it has to fit on any, which lies on every other tile.
            let n = if self.parts.iter().any(|g| p.ents[g.p as usize].kind == Kind::Rail) { 1 } else { 2 };
            (x0, y0) = (x0.div_euclid(n) * n, y0.div_euclid(n) * n);
            let up = |a: i32| (a + n - 1).div_euclid(n) * n;
            *s = (0, 0, up(s.2 - x0), up(s.3 - y0));
        }
        // Trains are counted from one.
        let mut crews: Vec<u32> = vec![];
        for c in &mut self.coaches { *c = c.moved(-x0 * T, -y0 * T); let k = crews.iter().position(|n| *n == c.train).unwrap_or_else(|| { crews.push(c.train); crews.len() - 1 }); c.train = k as u32 + 1; }
        for g in &mut self.parts { *g = g.moved(-x0, -y0); }
        for t in &mut self.tiles { t.0 -= x0; t.1 -= y0; }
        for c in &mut self.cars { *c = c.moved(-x0, -y0); }
        self.parts.sort_by_key(|g| (g.y, g.x)); self.tiles.sort_by_key(|t| (t.1, t.0));
        self.w = self.parts.iter().map(|g| g.x + World::dims(p, g.p, g.dir).0).chain(self.tiles.iter().map(|t| t.0 + 1)).chain(self.cars.iter().map(|c| c.tile().0 + 2)).max().unwrap_or(0);
        self.h = self.parts.iter().map(|g| g.y + World::dims(p, g.p, g.dir).1).chain(self.tiles.iter().map(|t| t.1 + 1)).chain(self.cars.iter().map(|c| c.tile().1 + 2)).max().unwrap_or(0);
        if let Some(s) = span { self.w = self.w.max(s.2); self.h = self.h.max(s.3); }
        (x0, y0)
    }
    /// The size of one copy when several are laid side by side.
    pub fn cell(&self) -> (i32, i32) { self.grid.map_or((self.w.max(1), self.h.max(1)), |g| (g.w.max(1), g.h.max(1))) }
    /// Floors by kind, most numerous first.
    pub fn floors(&self) -> Vec<(Id, u32)> { let mut m: BTreeMap<Id, u32> = BTreeMap::new(); for t in &self.tiles { *m.entry(t.2).or_insert(0) += 1; } let mut v: Vec<_> = m.into_iter().collect(); v.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0)); v }
    /// Quarter turn clockwise.
    pub fn turn(&mut self, p: &Protos, back: bool) {
        for _ in 0..if back { 3 } else { 1 } {
            for g in &mut self.parts { let n = &mut g.set.setup.nudge; *n = (-n.1, n.0); let (_, h) = World::dims(p, g.p, g.dir); (g.x, g.y) = (self.h - g.y - h, g.x); if let Some(d) = crate::rails::moved(p, g, 0) { g.dir = d; } else if faces(p, g) { g.dir = (g.dir + 1) % 4; } }
            self.turn_coaches();
            let h = self.h; crate::wires::turn_ties(&mut self.parts, |x, y| (h - 1 - y, x));
            for t in &mut self.tiles { (t.0, t.1) = (self.h - t.1 - 1, t.0); }
            turn_cars(&mut self.cars, self.h);
            if let Some(g) = &mut self.grid { (g.ox, g.oy) = (g.h - g.oy - self.h, g.ox); (g.w, g.h) = (g.h, g.w); (g.dx, g.dy) = (g.dy, g.dx); }
            (self.w, self.h) = (self.h, self.w);
        }
    }
    pub fn flip(&mut self, p: &Protos, vertical: bool) {
        self.flip_coaches(vertical);
        for g in &mut self.parts {
            let (w, h) = World::dims(p, g.p, g.dir);
            if vertical { g.y = self.h - g.y - h; } else { g.x = self.w - g.x - w; }
            if let Some(d) = crate::rails::moved(p, g, 1 + vertical as u8) { g.dir = d; } else if faces(p, g) { (g.dir, g.flip) = crate::layout::mirrored(p, g.p, g.dir, g.flip, vertical); }
            for k in &mut g.set.setup.prio { *k = -*k; }
            let n = &mut g.set.setup.nudge; if vertical { n.1 = -n.1; } else { n.0 = -n.0; }
        }
        let (w, h) = (self.w, self.h); flip_cars(&mut self.cars, w, h, vertical); if !vertical { crate::wires::swap_sides(p, &mut self.parts); }
        crate::wires::turn_ties(&mut self.parts, |x, y| if vertical { (x, h - 1 - y) } else { (w - 1 - x, y) });
        for t in &mut self.tiles { if vertical { t.1 = self.h - t.1 - 1; } else { t.0 = self.w - t.0 - 1; } }
        if let Some(g) = &mut self.grid { if vertical { g.oy = g.h - g.oy - self.h; } else { g.ox = g.w - g.ox - self.w; } }
    }
    /// Modules by kind.
    pub fn modules(&self) -> Vec<(Id, u32)> { let mut m: BTreeMap<Id, u32> = BTreeMap::new(); for i in self.parts.iter().flat_map(|g| &g.mods) { *m.entry(*i).or_insert(0) += 1; } m.into_iter().collect() }
    /// Parts by kind, most numerous first.
    pub fn count(&self) -> Vec<(Id, u32)> { let mut m: BTreeMap<Id, u32> = BTreeMap::new(); for g in &self.parts { *m.entry(g.p).or_insert(0) += 1; } let mut v: Vec<_> = m.into_iter().collect(); v.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0)); v }
}

/// Things of one family can be swapped for each other: belts with belts, inserters with inserters.
pub fn family(p: &Protos, a: Id, b: Id) -> bool {
    let (a, b) = (&p.ents[a as usize], &p.ents[b as usize]);
    // Belts change places with undergrounds, signals with chain signals, engines with turbines.
    let group = |k: Kind| match k { Kind::Belt | Kind::Underground => 1, Kind::Signal | Kind::ChainSignal => 2, Kind::Engine | Kind::Turbine => 3, Kind::Splitter => 4, Kind::Inserter => 5, Kind::Chest => 6, Kind::Furnace => 7, Kind::Assembler => 8, Kind::Pole => 9, _ => 0 };
    a.item.is_some() && b.item.is_some() && group(a.kind) != 0 && group(a.kind) == group(b.kind) && a.crafts.first() == b.crafts.first() && (a.w, a.h) == (b.w, b.h) && (a.kind != Kind::Pole || a.w == 1)
}
/// The next better version of a thing, as a blank upgrade planner sees it.
pub fn better(p: &Protos, e: Id) -> Option<Id> {
    let id = p.ents[e as usize].id.as_str();
    let up = match id {
        "transport-belt" => "fast-transport-belt", "fast-transport-belt" => "express-transport-belt", "underground-belt" => "fast-underground-belt", "fast-underground-belt" => "express-underground-belt",
        "splitter" => "fast-splitter", "fast-splitter" => "express-splitter", "inserter" => "fast-inserter", "fast-inserter" => "bulk-inserter",
        "assembling-machine-1" => "assembling-machine-2", "assembling-machine-2" => "assembling-machine-3", "stone-furnace" => "steel-furnace", _ => return None,
    };
    p.ents.iter().position(|x| x.id == up).map(|i| i as Id)
}

/// Things with settings of their own besides a recipe.
pub fn can_set(k: Kind) -> bool { k != Kind::Pole && crate::circuits::wirable(k) }
pub fn wild(k: Kind) -> bool { k.wild() }

impl Game {
    /// Can it be cleared away for a plan: trees and rocks, and cliffs once there are explosives for them.
    pub fn clears(&self, k: Kind) -> bool { matches!(k, Kind::Tree | Kind::Rock) || k == Kind::Cliff && self.blaster().is_some() }
    /// What blows up cliffs, once that is known.
    pub fn blaster(&self) -> Option<Id> { let i = self.p.items.iter().position(|i| i.id == "cliff-explosives")?; self.p.recipes.iter().enumerate().any(|(r, q)| q.item as usize == i && self.s.research.enabled[r]).then_some(i as Id) }
    pub fn settings(&self, e: &Ent) -> Settings { Settings { recipe: if self.p.ents[e.p as usize].kind == Kind::Assembler { e.recipe } else { None }, setup: e.setup.by_hand() } }
    pub fn as_ghost(&self, e: &Ent) -> Ghost { Ghost { p: e.p, x: e.x, y: e.y, dir: e.dir, entrance: e.entrance, set: self.settings(e), mods: e.mods.iter().filter(|m| m.n > 0).map(|m| m.item).chain(self.lacks(e.id)).collect(), flip: e.flip, ties: self.ties(e), strung: self.p.ents[e.p as usize].kind == Kind::Pole } }
    /// The modules a machine is to have in the end.
    pub fn modules_of(&self, e: &Ent) -> Vec<Id> {
        let w = self.s.player.plans.wants.get(&e.id).filter(|w| (w.0, w.1, w.2) == (e.p, e.x, e.y) && self.s.player.plans.swaps.contains(&e.id));
        w.map_or_else(|| e.mods.iter().filter(|m| m.n > 0).map(|m| m.item).chain(self.lacks(e.id)).collect(), |w| w.3.clone())
    }
    /// The same as it is ordered to become: copies and blueprints follow what was marked for upgrade.
    pub fn as_wanted(&self, e: &Ent) -> Ghost {
        let mut g = self.as_ghost(e);
        if let Some(u) = self.s.player.plans.upgrade.get(&e.id).filter(|u| (u.0, u.1, u.2) == (e.p, e.x, e.y)) { g.p = u.3; }
        g.mods = self.modules_of(e);
        g
    }
    /// Have a machine hold just these modules: at once if it is in reach, else by the robots.
    fn set_modules(&mut self, id: u32, list: Vec<Id>) {
        let near = self.in_reach(id);
        self.s.player.plans.swaps.insert(id);
        self.ask_modules(id, list.clone(), near);
        // With fewer than there are now, the others come out.
        let mut need = list;
        let Some(e) = self.s.world.get(id) else { return };
        let mut over: Vec<usize> = (0..e.mods.len()).filter(|k| { let m = e.mods[*k]; m.n > 0 && match need.iter().position(|i| *i == m.item) { Some(k) => { need.remove(k); false } None => true } }).collect();
        let keep = self.lacks(id).len().min(over.len());
        for k in over.split_off(keep) {
            let m = self.s.world.get(id).unwrap().mods[k];
            if near { let p = self.p.clone(); if self.s.player.add(&p, m.item, 1) == 1 { self.s.world.get_mut(id).unwrap().mods[k] = Stack::default(); } } else { self.fetch(id, m.item); }
        }
        self.s.world.version += 1;
    }
    /// Modules a machine still needs to be as it was planned.
    pub fn lacks(&self, id: u32) -> Vec<Id> {
        let (Some(w), Some(e)) = (self.s.player.plans.wants.get(&id), self.s.world.get(id)) else { return vec![] };
        if (e.p, e.x, e.y) != (w.0, w.1, w.2) { return vec![]; }
        let mut need = w.3.clone();
        for m in e.mods.iter().filter(|m| m.n > 0) { if let Some(k) = need.iter().position(|i| *i == m.item) { need.remove(k); } }
        need.retain(|i| self.module_fits(id, *i));
        need.truncate(e.mods.iter().filter(|m| m.n == 0).count() + self.unwanted(id).len());
        need
    }
    /// The slots of a machine whose modules are to go, when it is to have others.
    fn unwanted(&self, id: u32) -> Vec<usize> {
        let l = &self.s.player.plans;
        let (true, Some(w), Some(e)) = (l.swaps.contains(&id), l.wants.get(&id), self.s.world.get(id)) else { return vec![] };
        let mut need = w.3.clone();
        (0..e.mods.len()).filter(|i| { let m = e.mods[*i]; if m.n == 0 { return false; } match need.iter().position(|k| *k == m.item) { Some(k) => { need.remove(k); false } None => true } }).collect()
    }
    /// Put in one module a machine waits for. Returns what it took the place of, or None if there is no place.
    pub fn put_module(&mut self, id: u32, item: Id) -> Option<Option<Id>> {
        if !self.lacks(id).contains(&item) { return None; }
        let out = self.unwanted(id).first().copied();
        let e = self.s.world.get_mut(id)?;
        let k = e.mods.iter().position(|m| m.n == 0).or(out)?;
        let old = e.mods[k].get(); e.mods[k] = Stack::new(item, 1);
        self.s.world.version += 1;
        Some(old)
    }
    /// Such a list in words: "2 x speed module 3".
    pub fn modules_text(&self, l: &[Id]) -> String { let mut m: BTreeMap<Id, u32> = BTreeMap::new(); for i in l { *m.entry(*i).or_insert(0) += 1; } m.iter().map(|(i, n)| format!("{n} x {}", self.p.items[*i as usize].name.to_lowercase())).collect::<Vec<_>>().join(", ") }
    /// Plan for a machine to hold these modules. With `fill`, those carried go in at once.
    pub fn ask_modules(&mut self, id: u32, mods: Vec<Id>, fill: bool) {
        let Some(e) = self.s.world.get(id) else { return };
        let (k, name) = ((e.p, e.x, e.y, mods), self.p.ents[e.p as usize].name.clone());
        self.s.player.plans.wants.insert(id, k);
        if fill { for i in self.lacks(id) { if self.s.player.take(i, 1) == 1 { let p = self.p.clone(); match self.put_module(id, i) { Some(Some(old)) => { self.s.player.add(&p, old, 1); } Some(None) => {} None => { self.s.player.add(&p, i, 1); } } } } }
        let left = self.lacks(id);
        if left.is_empty() { self.s.player.plans.wants.remove(&id); self.s.player.plans.swaps.remove(&id); } else { self.say(format!("{name} needs {}", self.modules_text(&left))); }
    }
    /// Give an entity settings copied elsewhere, as far as they fit it.
    pub fn apply(&mut self, id: u32, s: &Settings) {
        let Some(e) = self.s.world.get(id) else { return };
        if self.p.ents[e.p as usize].kind == Kind::Assembler { if let Some(r) = s.recipe { if self.s.research.enabled[r as usize] && self.p.makes(e.p, r as usize) { crate::ui::set_recipe(self, id, r as usize); } } else if e.recipe.is_some() { crate::ui::clear_recipe(self, id); } if let Some(e) = self.s.world.get_mut(id) { e.setup = s.setup.clone(); } }
        else if can_set(self.p.ents[e.p as usize].kind) { let mut n = s.setup.clone(); n.nudge = self.s.world.get(id).unwrap().setup.nudge; self.adopt_groups(&mut n); self.s.world.get_mut(id).unwrap().setup = n; }
        self.circuits_changed(id);
    }
    /// Change what is set on an entity from its window.
    pub fn adjust(&mut self, id: u32, f: impl FnOnce(&mut Setup)) {
        if id == crate::standin::STANDIN { if let Some(e) = self.s.world.get_mut(id) { f(&mut e.setup); } return; }
        let Some(e) = self.s.world.get(id) else { return };
        let (x, y, from) = (e.x, e.y, self.settings(e));
        f(&mut self.s.world.get_mut(id).unwrap().setup);
        let to = self.settings(self.s.world.get(id).unwrap());
        // Changes to one thing, one after the other, are undone together.
        if let Some(Step::Set { x: a, y: b, to: t, .. }) = self.s.player.plans.undo.last_mut().filter(|d| d.name == "Changed settings" && d.steps.len() == 1).and_then(|d| d.steps.last_mut()) { if (*a, *b) == (x, y) && *t == from { *t = to; self.s.player.plans.redo.clear(); return; } }
        if from != to { self.did("Changed settings", vec![Step::Set { x, y, from, to }]); }
    }
    /// Copy one entity's settings onto another by hand.
    /// False if the one has nothing that the other can take.
    pub fn paste_settings(&mut self, id: u32, of: Id, s: &Settings) -> bool {
        let Some(e) = self.s.world.get(id) else { return false };
        let (q, o) = (&self.p.ents[e.p as usize], &self.p.ents[of as usize]);
        // A machine's settings on a chest that asks: what the machine uses in half a minute.
        let asks = if let (Some(r), true) = (s.recipe, o.kind == Kind::Assembler && q.role.map_or(false, |r| r.asks())) { Some(self.half_minute(of, r as usize)) } else { None };
        // What to aim at goes from any turret to any other.
        if q.kind != o.kind && crate::aims::chooses(q.kind) && crate::aims::chooses(o.kind) { let (v, only) = (s.setup.targets.clone(), s.setup.only_targets); self.adjust(id, |s| { s.targets = v; s.only_targets = only; }); return true; }
        if q.kind != o.kind && asks.is_none() { return self.paste_condition(id, o.kind, s); }
        let (x, y, from) = (e.x, e.y, self.settings(e));
        if let Some(v) = asks { let s = &mut self.s.world.get_mut(id).unwrap().setup; s.asks = v; s.caps.clear(); } else { self.apply(id, s); }
        let to = self.settings(self.s.world.get(id).unwrap());
        if from != to { self.did("Pasted settings", vec![Step::Set { x, y, from, to }]); }
        true
    }

    /// Drop marks whose entity is gone or has changed. Cheap: only looks when something was built or removed.
    pub fn tidy_plans(&mut self) {
        if self.s.player.plans.seen == self.s.world.version { return; }
        let (w, l) = (&self.s.world, &mut self.s.player.plans);
        l.seen = w.version;
        l.decon.retain(|id, m| w.get(*id).map_or(false, |e| (e.p, e.x, e.y) == *m));
        l.upgrade.retain(|id, m| w.get(*id).map_or(false, |e| (e.p, e.x, e.y) == (m.0, m.1, m.2)));
        l.wants.retain(|id, m| w.get(*id).map_or(false, |e| (e.p, e.x, e.y) == (m.0, m.1, m.2) && (l.swaps.contains(id) || e.mods.iter().any(|s| s.n == 0))));
        l.orders.retain(|id, o| w.get(*id).map_or(false, |e| (e.p, e.x, e.y) == o.at) && !(o.put.is_empty() && o.out.is_empty()));
        let wants = &l.wants; l.swaps.retain(|id| wants.contains_key(id));
        l.litter.retain(|t| w.ground.contains_key(&untile(*t)));
        let f = &self.s.terrain.fish;
        l.fish.retain(|t, _| { let q = untile(*t); f.as_ref().map_or(false, |f| f.binary_search_by_key(&(q.1, q.0), |h| (h.1, h.0)).is_ok()) });
    }

    /// How a planned thing fits among what stands where it is meant to go.
    pub fn fit(&self, g: &Ghost) -> Fit {
        let p = &self.p;
        if p.ents[g.p as usize].kind == Kind::Rail { return self.fit_rail(g); }
        let (w, h) = World::dims(p, g.p, g.dir);
        if let Some(o) = self.s.world.at(g.x, g.y) {
            if (o.x, o.y, o.w, o.h) == (g.x, g.y, w, h) && !self.s.player.plans.decon.contains_key(&o.id) {
                if o.p == g.p && (o.dir, o.flip) == (g.dir, g.flip) { return Fit::Same; }
                if (o.p == g.p || p.ents[o.p as usize].kind == p.ents[g.p as usize].kind && family(p, o.p, g.p)) && p.ents[o.p as usize].kind != Kind::Underground { return if (o.dir, o.flip) == (g.dir, g.flip) { Fit::Swap } else { Fit::Turn }; }
            }
        }
        // What is marked for removal does not count, and trees and rocks can go.
        let gone = |id: u32| self.s.player.plans.decon.contains_key(&id);
        let wild = |id: u32| self.s.world.get(id).map_or(false, |o| self.clears(p.ents[o.p as usize].kind));
        if p.ents[g.p as usize].kind != Kind::Pump && (g.y..g.y + h).any(|y| (g.x..g.x + w).any(|x| World::ix(x, y).is_some() && self.s.world.is_water(x, y))) {
            let clear = (g.y..g.y + h).all(|y| (g.x..g.x + w).all(|x| World::ix(x, y).is_some() && self.s.world.is_charted(x, y) && self.s.world.at(x, y).map_or(true, |o| gone(o.id) || wild(o.id))));
            return if clear && self.landfill().is_some() { Fit::Fill } else { Fit::Blocked };
        }
        if (g.y..g.y + h).any(|y| (g.x..g.x + w).any(|x| World::ix(x, y).is_none() || !self.s.world.is_charted(x, y))) { return Fit::Blocked; }
        if self.s.world.blocked_but(p, g.p, g.x, g.y, g.dir, &gone).is_none() { return Fit::Free; }
        if self.s.world.blocked_but(p, g.p, g.x, g.y, g.dir, &|i| gone(i) || wild(i)).is_none() { Fit::Wild } else { Fit::Blocked }
    }
    /// The same, with the plans made before: one of another kind keeps its place, unless `force` is 2.
    pub fn fit_plan(&self, g: &Ghost, force: u8) -> Fit { match self.fit(g) { Fit::Same => Fit::Same, _ if force < 2 && self.s.player.plans.taken(&self.p, g) => Fit::Blocked, f => f } }

    /// What water is filled in with, once that is known.
    pub fn landfill(&self) -> Option<Id> { (0..self.p.items.len()).find(|i| self.p.items[*i].fills).filter(|i| self.p.recipes.iter().enumerate().any(|(r, q)| q.item as usize == *i && self.s.research.enabled[r])).map(|i| i as Id) }
    /// How a planned floor fits a tile.
    pub fn fit_floor(&self, i: Id, x: i32, y: i32) -> Fit {
        if World::ix(x, y).is_none() || !self.s.world.is_charted(x, y) { return Fit::Blocked; }
        let water = self.s.world.is_water(x, y);
        if self.p.items[i as usize].fills { return if water { Fit::Free } else { Fit::Same }; }
        if water { return Fit::Blocked; }
        match self.s.world.floor.get(&(x, y)) { Some(o) if *o == i => Fit::Same, Some(_) => Fit::Swap, None => Fit::Free }
    }
    /// Take away what is planned for a tile.
    pub fn unplan(&mut self, x: i32, y: i32) {
        if let Some((k, _)) = self.s.player.plans.ghost_at(x, y) { if let Some(g) = self.s.player.plans.drop_ghost(k) { self.did("Removed plans", vec![Step::Del(g)]); } return; }
        if let Wish::Lay(i) = self.s.player.plans.wish(x, y) { self.s.player.plans.set_wish(x, y, Wish::None); self.did("Removed plans", vec![Step::Wish { x, y, from: Wish::Lay(i), to: Wish::None }]); }
    }
    /// Mark one thing for removal.
    pub fn mark_one(&mut self, id: u32) {
        let Some(e) = self.s.world.get(id) else { return };
        let (g, w) = (self.as_ghost(e), wild(self.p.ents[e.p as usize].kind));
        if self.mark(id) { let n = self.p.ents[g.p as usize].name.to_lowercase(); if !w { self.did(&format!("Marked {n}"), vec![Step::Del(g)]); } }
    }
    /// Plan the floor of a tile, noting the change.
    fn plan_floor(&mut self, x: i32, y: i32, to: Wish, steps: &mut Vec<Step>) {
        let from = self.s.player.plans.wish(x, y);
        let to = match to { Wish::Lay(i) if self.fit_floor(i, x, y) == Fit::Same => Wish::None, Wish::Lift if !self.s.world.floor.contains_key(&(x, y)) && !self.s.terrain.filled.contains(&(x, y)) => Wish::None, t => t };
        if from == to { return; }
        self.s.player.plans.set_wish(x, y, to);
        steps.push(Step::Wish { x, y, from, to });
    }
    /// Lay ghosts of a floor under the brush.
    pub fn plan_brush(&mut self) {
        let Some(i) = self.paver() else { return };
        let (x, y, n) = self.brush();
        let mut steps = vec![];
        for ty in y..y + n { for tx in x..x + n { if !matches!(self.fit_floor(i, tx, ty), Fit::Blocked | Fit::Same) { self.plan_floor(tx, ty, Wish::Lay(i), &mut steps); } } }
        if !steps.is_empty() { let n = self.p.items[i as usize].name.to_lowercase(); self.did(&format!("Planned {n}"), steps); }
        else if !self.s.player.same_press { if let Some(why) = self.paving_problem() { self.say(why); } }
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
    pub(crate) fn mark(&mut self, id: u32) -> bool {
        let Some(e) = self.s.world.get(id) else { return false };
        let q = self.p.ents[e.p as usize].kind;
        if wild(q) && !self.clears(q) { return false; }
        let k = (e.p, e.x, e.y);
        self.s.player.plans.upgrade.remove(&id);
        let new = self.s.player.plans.decon.insert(id, k).is_none();
        if new && crate::layout::is_belt(q) { self.s.world.version += 1; }
        new
    }

    // ---- placing plans ----

    pub fn place_ghost(&mut self, g: Ghost, force: u8) -> bool { let one = Print { w: 0, h: 0, parts: vec![g.moved(-g.x, -g.y)], ..Default::default() }; self.place_print(&one, g.x, g.y, force, "Planned") }

    /// Lay a print down with its corner at a tile. `force` 0 wants every part to fit; 1 clears trees and rocks and skips parts that do not fit; 2 clears everything in the way.
    pub fn place_print(&mut self, pr: &Print, tx: i32, ty: i32, force: u8, verb: &str) -> bool {
        let p = self.p.clone();
        let parts: Vec<Ghost> = pr.parts.iter().map(|g| g.moved(tx, ty)).collect();
        let fits: Vec<Fit> = parts.iter().map(|g| self.fit_plan(g, force)).collect();
        let floors: Vec<(i32, i32, Id, Fit)> = pr.tiles.iter().map(|t| (t.0 + tx, t.1 + ty, t.2, self.fit_floor(t.2, t.0 + tx, t.1 + ty))).collect();
        if force == 0 && floors.iter().any(|t| t.3 == Fit::Blocked) { self.say("Some of the floor cannot go there. Hold Shift to lay the rest"); return false; }
        if force == 0 && parts.iter().any(|g| self.fit(g) != Fit::Same && self.s.player.plans.taken(&p, g)) { self.say("Another plan is in the way. Hold Shift to build around it, or Ctrl+Shift to replace it"); return false; }
        if force == 0 && fits.iter().any(|f| matches!(f, Fit::Wild | Fit::Turn | Fit::Blocked | Fit::Fill)) { self.say("Something is in the way. Hold Shift to build around it"); return false; }
        let cars: Vec<CarPlan> = pr.cars.iter().map(|c| c.moved(tx, ty)).collect();
        if force == 0 && cars.iter().any(|c| matches!(self.fit_car(c), Fit::Wild | Fit::Blocked)) { self.say("A vehicle cannot stand there. Hold Shift to build around it"); return false; }
        let mut steps = vec![];
        let ducks = if force == 2 { self.ducks(&parts, &fits) } else { vec![] };
        for (x, y, i, f) in floors { if f != Fit::Blocked { self.plan_floor(x, y, Wish::Lay(i), &mut steps); } }
        let mine: std::collections::BTreeSet<(i32, i32)> = parts.iter().map(|g| (g.x, g.y)).collect();
        for (mut g, f) in parts.into_iter().zip(fits) {
            let on = cover(&p, &g);
            match f {
                Fit::Same => { let o = self.stands(&g).unwrap(); let (id, from) = (o.id, self.settings(o)); if (pr.w > 0 || g.set != Settings::default()) && from != g.set { g.set.setup.nudge = from.setup.nudge; if from == g.set { continue; } self.apply(id, &g.set); steps.push(Step::Set { x: g.x, y: g.y, from, to: g.set.clone() }); } steps.extend(self.tie_up(id, &g.ties)); if !g.mods.is_empty() { let near = self.in_reach(id); self.ask_modules(id, g.mods, near); } }
                Fit::Turn | Fit::Blocked if force < 2 => {}
                Fit::Swap | Fit::Turn => {
                    let o = self.s.world.at(g.x, g.y).unwrap(); let (id, op, od) = (o.id, o.p, (o.dir, o.flip));
                    if od != (g.dir, g.flip) { let mut e = self.as_ghost(self.s.world.get(id).unwrap()); steps.push(Step::Del(e.clone())); { let o = self.s.world.get_mut(id).unwrap(); o.dir = g.dir; o.flip = g.flip; } self.s.world.version += 1; self.s.world.rail_version += 1; e.dir = g.dir; e.flip = g.flip; steps.push(Step::Add(e)); }
                    if op != g.p { self.plan_upgrade(id, g.p); steps.push(Step::Upgrade { x: g.x, y: g.y, to: g.p, from: Some(op) }); }
                    if pr.w > 0 || g.set != Settings::default() { self.apply(id, &g.set); }
                    steps.extend(self.tie_up(id, &g.ties));
                    if !g.mods.is_empty() { self.ask_modules(id, g.mods, false); }
                }
                _ => {
                    let kind = p.ents[g.p as usize].kind;
                    if f == Fit::Blocked && on.iter().any(|(x, y)| !self.s.world.is_charted(*x, *y) || (self.s.world.is_water(*x, *y) && kind != Kind::Pump)) { continue; }
                    if f == Fit::Blocked && kind == Kind::Rail && (g.x.rem_euclid(2), g.y.rem_euclid(2)) != crate::rails::shape(g.dir).odd { continue; }
                    if let (Fit::Fill, Some(i)) = (f, self.landfill()) { for (x, y) in &on { if self.s.world.is_water(*x, *y) { self.plan_floor(*x, *y, Wish::Lay(i), &mut steps); } } }
                    for (x, y) in on {
                        let id = self.s.world.id_at(x, y);
                        let under = if matches!(kind, Kind::Rail | Kind::Gate) { vec![] } else { self.s.world.rails_on(x, y).to_vec() };
                        for id in under.into_iter().chain((id != 0).then_some(id)) { if self.mark(id) { let e = self.s.world.get(id).unwrap(); if !wild(p.ents[e.p as usize].kind) { steps.push(Step::Del(self.as_ghost(e))); } } }
                    }
                    for o in self.s.player.plans.clear(&p, &g) { steps.push(Step::Del(o)); }
                    if kind == Kind::Pole { self.string_plan(&mut g, &mine); }
                    self.s.player.plans.add(&p, g.clone());
                    if kind == Kind::Pole { self.tie_back(&g); }
                    steps.push(Step::Add(g));
                }
            }
        }
        // Belts that were cut go on below ground.
        for g in ducks {
            if let Some(o) = self.stands(&g).map(|o| o.id) { if self.mark(o) { steps.push(Step::Del(self.as_ghost(self.s.world.get(o).unwrap()))); } }
            for o in self.s.player.plans.clear(&p, &g) { steps.push(Step::Del(o)); }
            self.s.player.plans.add(&p, g.clone()); steps.push(Step::Add(g));
        }
        self.place_coaches(pr, tx, ty, force, &mut steps);
        self.place_car_plans(cars, force, &mut steps);
        if steps.is_empty() { return false; }
        let n = steps.len();
        self.did(&format!("{verb} {}", if pr.w == 0 && !pr.parts.is_empty() { p.ents[pr.parts[0].p as usize].name.to_lowercase() } else { format!("{n} thing{}", if n == 1 { "" } else { "s" }) }), steps);
        true
    }
    /// Straight belts that a print forced down would cut: the undergrounds that lead them below it, where one pair reaches far enough.
    fn ducks(&self, parts: &[Ghost], fits: &[Fit]) -> Vec<Ghost> {
        let p = &self.p;
        let over: BTreeSet<(i32, i32)> = parts.iter().flat_map(|g| cover(p, g)).collect();
        let belt = |x: i32, y: i32| self.s.world.at(x, y).filter(|o| p.ents[o.p as usize].kind == Kind::Belt && !self.s.player.plans.decon.contains_key(&o.id)).map(|o| (o.p, o.dir));
        let mut out: Vec<Ghost> = vec![];
        for (g, _) in parts.iter().zip(fits).filter(|k| *k.1 == Fit::Blocked && !crate::layout::is_belt(p.ents[k.0.p as usize].kind)) { for (x, y) in cover(p, g) {
            let Some((b, dir)) = belt(x, y) else { continue };
            let Some(under) = p.ents.iter().position(|e| e.id == p.ents[b as usize].id.replace("transport-belt", "underground-belt")) else { continue };
            let d = (DX[dir as usize], DY[dir as usize]);
            // The first tile each way that stays free, with another free one behind it.
            let end = |s: i32| (1..=p.ents[under].range).map(|k| (x + d.0 * k * s, y + d.1 * k * s)).find(|q| !over.contains(q) && !over.contains(&(q.0 + d.0 * s, q.1 + d.1 * s)));
            let (Some(i), Some(o)) = (end(-1), end(1)) else { continue };
            let far = (o.0 - i.0).abs() + (o.1 - i.1).abs();
            if far > p.ents[under].range || !(0..=far).all(|k| belt(i.0 + d.0 * k, i.1 + d.1 * k) == Some((b, dir))) { continue; }
            for (q, entrance) in [(i, true), (o, false)] { if !out.iter().any(|g| (g.x, g.y) == q) { out.push(Ghost { p: under as Id, x: q.0, y: q.1, dir, entrance, set: Settings::default(), mods: vec![], flip: false, ties: vec![], strung: false }); } }
        } }
        out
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
            self.apply(id, &g.set); if g.set.setup.nudge != (0, 0) { self.s.world.get_mut(id).unwrap().setup.nudge = g.set.setup.nudge; } self.tie_up(id, &g.ties); if !g.mods.is_empty() { self.ask_modules(id, g.mods, by_hand); } if g.p == ep && g.dir == self.s.world.get(id).unwrap().dir { self.s.world.get_mut(id).unwrap().entrance = g.entrance; self.s.world.version += 1; } } }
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
                let r = self.decon_rules();
                let ok = |e: Id| r.takes(&self.p, e) && { let k = self.p.ents[e as usize].kind; !wild(k) || self.clears(k) };
                (ids.into_iter().filter(|i| ok(kind(i).0) && !l.decon.contains_key(i)).collect(), gs.into_iter().filter(|i| ok(l.ghosts[i].p) || r.takes_sort(5)).collect())
            }
            Tool::Upgrade | Tool::Downgrade if other => (ids.into_iter().filter(|i| l.upgrade.contains_key(i)).collect(), vec![]),
            Tool::Upgrade | Tool::Downgrade => {
                let up = |e: Id| if t == Tool::Upgrade { self.upgrade_for(e) } else { self.downgrade_for(e) };
                (ids.into_iter().filter(|i| (up(kind(i).0).is_some() || t == Tool::Upgrade && self.better_modules(*i).is_some()) && !l.decon.contains_key(i)).collect(), gs.into_iter().filter(|i| up(l.ghosts[i].p).is_some() || t == Tool::Upgrade && self.fitted(&l.ghosts[i]) != l.ghosts[i].mods).collect())
            }
            _ => (ids.into_iter().filter(|i| !wild(kind(i).1) && !l.decon.contains_key(i)).collect(), gs),
        }
    }
    /// The fish in an area that the deconstruction planner takes, or with `other` those it lets go.
    pub fn fish_in(&self, other: bool, a: (i32, i32), b: (i32, i32)) -> Vec<u32> {
        let (x0, x1, y0, y1) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
        if !other && !self.decon_rules().takes_sort(3) { return vec![]; }
        let f = self.fish();
        let (i, j) = (f.partition_point(|h| h.1 < y0 - 2), f.partition_point(|h| h.1 <= y1 + 2));
        f[i..j].iter().filter(|h| { let q = self.swims(**h); let (x, y) = (q.0.div_euclid(T), q.1.div_euclid(T)); (x0..=x1).contains(&x) && (y0..=y1).contains(&y) && self.s.world.is_charted(x, y) && self.s.player.plans.fish.contains_key(&tile(h.0, h.1)) == other }).map(|h| tile(h.0, h.1)).collect()
    }
    /// What the upgrade planner turns a thing into: its own rules if it has any, else the next better version that is unlocked.
    pub fn upgrade_for(&self, e: Id) -> Option<Id> {
        let rules = self.upgrade_rules();
        if rules.iter().any(|r| r.to.is_some()) { let i = self.p.ents[e as usize].item?; return rules.iter().find(|r| r.from == Some(i)).and_then(|r| r.to).and_then(|t| self.p.items[t as usize].place).filter(|t| *t != e && family(&self.p, e, *t)); }
        better(&self.p, e)
    }
    /// The way back: what turns into this, by the same rules.
    pub fn downgrade_for(&self, e: Id) -> Option<Id> {
        let rules = self.upgrade_rules();
        if rules.iter().any(|r| r.to.is_some()) { let i = self.p.ents[e as usize].item?; return rules.iter().find(|r| r.to == Some(i)).and_then(|r| self.p.items[r.from? as usize].place).filter(|t| *t != e && family(&self.p, e, *t)); }
        (0..self.p.ents.len() as Id).find(|o| better(&self.p, *o) == Some(e))
    }
    /// The modules of a planned machine as the upgrade planner would have them.
    pub fn fitted(&self, g: &Ghost) -> Vec<Id> {
        let q = &self.p.ents[g.p as usize];
        self.by_rules(g.p, &g.mods, q.modules as usize, &|m| self.p.items[m as usize].module.map_or(false, |m| m.productivity == 0 || q.kind != Kind::Beacon && (q.kind != Kind::Assembler || g.set.recipe.map_or(true, |r| self.p.recipes[r as usize].productivity))))
    }
    /// What the upgrade planner makes of the modules in a machine with so many slots. Without rules, they stay as they are.
    fn by_rules(&self, e: Id, now: &[Id], slots: usize, fits: &dyn Fn(Id) -> bool) -> Vec<Id> {
        let mut out = now.to_vec();
        let rules: Vec<(Option<Id>, Id, usize)> = self.upgrade_rules().iter().filter(|r| r.modules(&self.p) && r.only.map_or(true, |o| o == e)).filter_map(|r| r.to.map(|t| (r.from, t, if r.most == 0 { usize::MAX } else { r.most as usize }))).filter(|r| self.p.items[r.1 as usize].module.is_some() && fits(r.1)).collect();
        let many = |l: &[Id], i: Id| l.iter().filter(|k| **k == i).count();
        for k in 0..out.len() { if let Some(r) = rules.iter().find(|r| r.0 == Some(out[k])) { if r.1 != out[k] && many(&out, r.1) < r.2 { out[k] = r.1; } } }
        for r in rules.iter().filter(|r| r.0.is_none()) { while out.len() < slots && many(&out, r.1) < r.2 { out.push(r.1); } }
        out
    }
    /// The modules a machine would have after an upgrade, if any of them changes.
    fn better_modules(&self, id: u32) -> Option<Vec<Id>> {
        let e = self.s.world.get(id)?;
        if e.mods.is_empty() { return None; }
        let now: Vec<Id> = self.s.player.plans.wants.get(&id).map_or_else(|| e.mods.iter().filter(|m| m.n > 0).map(|m| m.item).collect(), |w| w.3.clone());
        let to = self.by_rules(e.p, &now, e.mods.len(), &|m| self.module_fits(id, m));
        (to != now).then_some(to)
    }
    /// The tiles a planning tool would act on: floors and planned floors, and with the deconstruction planner things on the ground.
    pub fn chosen_tiles(&self, t: Tool, other: bool, a: (i32, i32), b: (i32, i32), things: bool) -> (Vec<(i32, i32)>, Vec<(i32, i32)>) {
        let (x0, x1, y0, y1) = (a.0.min(b.0).max(0), a.0.max(b.0).min(SIZE - 1), a.1.min(b.1).max(0), a.1.max(b.1).min(SIZE - 1));
        let l = &self.s.player.plans;
        let r = self.decon_rules();
        if (l.floors.is_empty() && l.lifts.is_empty() && self.s.world.floor.is_empty() && self.s.world.ground.is_empty() && self.s.terrain.filled.is_empty()) || matches!(t, Tool::Upgrade | Tool::Downgrade) { return (vec![], vec![]); }
        // Floors come along only when there is nothing else in the area, unless the planner says otherwise. A new blueprint notes them in any case.
        let floors = match t { Tool::Decon => match r.mode { 0 => !things && !(y0..=y1).any(|y| (x0..=x1).any(|x| matches!(l.wish(x, y), Wish::Lay(_)))), 1 | 3 => true, _ => false }, Tool::NewPrint => true, _ => !things };
        let (mut out, mut lying) = (vec![], vec![]);
        for y in y0..=y1 { for x in x0..=x1 {
            if !self.s.world.is_charted(x, y) { continue; }
            let (w, mut f) = (l.wish(x, y), self.s.world.floor.get(&(x, y)).copied());
            // Landfill is taken up only by a planner that names it.
            if f.is_none() && t == Tool::Decon && !r.tiles_except && self.s.terrain.filled.contains(&(x, y)) { f = r.tiles.iter().copied().find(|i| self.p.items[*i as usize].fills); }
            let hit = match t {
                Tool::Decon if other => w == Wish::Lift,
                Tool::Decon => match w { Wish::Lay(_) => r.takes_sort(6), Wish::Lift => false, Wish::None => floors && f.map_or(false, |i| r.takes_tile(i)) },
                _ => floors && w != Wish::Lift && (f.is_some() || matches!(w, Wish::Lay(_))),
            };
            if hit { out.push((x, y)); }
            if t == Tool::Decon && self.s.world.ground.contains_key(&(x, y)) && if other { l.litter.contains(&tile(x, y)) } else { r.takes_sort(4) && !l.litter.contains(&tile(x, y)) } { lying.push((x, y)); }
        } }
        (out, lying)
    }
    /// Finish a drag with a planning tool.
    pub fn use_tool(&mut self, t: Tool, other: bool, a: (i32, i32), b: (i32, i32)) -> Option<Print> {
        let (ids, gs) = self.chosen(t, other, a, b);
        let (floors, lying) = self.chosen_tiles(t, other, a, b, !ids.is_empty() || !gs.is_empty());
        let fish = if t == Tool::Decon { self.fish_in(other, a, b) } else { vec![] };
        let coaches = self.chosen_coaches(t, other, a, b);
        let (cars, cgs) = self.chosen_cars(t, other, a, b);
        if ids.is_empty() && gs.is_empty() && floors.is_empty() && lying.is_empty() && fish.is_empty() && cars.is_empty() && cgs.is_empty() && coaches.0.is_empty() && coaches.1.is_empty() { return None; }
        let now = self.s.world.tick;
        for k in &fish { if other { self.s.player.plans.fish.remove(k); } else { self.s.player.plans.fish.insert(*k, now); } }
        let mut steps = vec![];
        let mut out = None;
        if matches!(t, Tool::Copy | Tool::Cut | Tool::NewPrint) { let mut pr = self.make_print(&ids, &gs, &floors, t == Tool::Cut, self.plans_of(&cars, &cgs), self.coaches_for(&coaches)); if pr.icons.is_empty() { pr.icons = count_cars(&pr.cars).iter().chain(&pr.count_coaches()).take(4).map(|c| Sig::Item(c.0)).collect(); } out = Some(pr); }
        if matches!(t, Tool::Decon | Tool::Cut) { self.mark_cars(&cars, &cgs, other, &mut steps); }
        if matches!(t, Tool::Decon | Tool::Cut) {
            self.mark_coaches(&coaches, other, &mut steps);
            for (x, y) in &floors { let f = self.s.world.floor.contains_key(&(*x, *y)); let lay = matches!(self.s.player.plans.wish(*x, *y), Wish::Lay(_)); self.plan_floor(*x, *y, if other || (!f && lay) { Wish::None } else { Wish::Lift }, &mut steps); }
            for (x, y) in &lying { let k = tile(*x, *y); if other { self.s.player.plans.litter.remove(&k); } else { self.s.player.plans.litter.insert(k); } }
        }
        match t {
            Tool::Decon if other => for i in ids { let g = self.as_ghost(self.s.world.get(i).unwrap()); let w = wild(self.p.ents[g.p as usize].kind); if self.s.player.plans.decon.remove(&i).is_some() { self.s.world.version += 1; } if !w { steps.push(Step::Add(g)); } },
            Tool::Decon | Tool::Cut => {
                for i in ids { let g = self.as_ghost(self.s.world.get(i).unwrap()); let w = wild(self.p.ents[g.p as usize].kind); if self.mark(i) && !w { steps.push(Step::Del(g)); } }
                for i in gs { if let Some(g) = self.s.player.plans.drop_ghost(i) { steps.push(Step::Del(g)); } }
            }
            Tool::Upgrade | Tool::Downgrade if other => for i in ids { if let Some(m) = self.s.player.plans.upgrade.remove(&i) { steps.push(Step::Cancel { x: m.1, y: m.2, to: m.3 }); } },
            Tool::Upgrade | Tool::Downgrade => {
                let up = |g: &Game, e: Id| if t == Tool::Upgrade { g.upgrade_for(e) } else { g.downgrade_for(e) };
                if t == Tool::Upgrade {
                    for i in &ids { if let Some(to) = self.better_modules(*i) { let e = self.s.world.get(*i).unwrap(); let (x, y, from) = (e.x, e.y, self.modules_of(e)); self.set_modules(*i, to.clone()); steps.push(Step::Mods { x, y, from, to }); } }
                    for i in &gs { let old = self.s.player.plans.ghosts[i].clone(); let mods = self.fitted(&old); if mods != old.mods { let new = Ghost { mods, ..old.clone() }; self.s.player.plans.ghosts.insert(*i, new.clone()); steps.push(Step::Del(old)); steps.push(Step::Add(new)); } }
                }
                for i in ids { let e = self.s.world.get(i).unwrap(); let (x, y, ep) = (e.x, e.y, e.p); if let Some(to) = up(self, ep) { if self.plan_upgrade(i, to) { steps.push(Step::Upgrade { x, y, to, from: Some(ep) }); } } }
                for i in gs { let to = up(self, self.s.player.plans.ghosts[&i].p); if let (Some(to), Some(g)) = (to, self.s.player.plans.ghosts.get_mut(&i)) { let old = g.clone(); g.p = to; let new = g.clone(); steps.push(Step::Del(old)); steps.push(Step::Add(new)); } }
            }
            _ => {}
        }
        let n = steps.len();
        let what = match (t, other) { (Tool::Decon, true) | (Tool::Upgrade, true) => "Cancelled orders on", (Tool::Upgrade, _) => "Upgrade of", (Tool::Downgrade, _) => "Downgrade of", (Tool::Cut, _) => "Cut", _ => "Removal of" };
        if n > 0 { self.did(&format!("{what} {n} thing{}", if n == 1 { "" } else { "s" }), steps); }
        self.s.world.version += 1;
        out
    }
    fn make_print(&self, ids: &[u32], gs: &[u32], floors: &[(i32, i32)], moving: bool, cars: Vec<CarPlan>, coaches: Vec<crate::train_plans::CoachPlan>) -> Print {
        let mut parts: Vec<Ghost> = ids.iter().map(|i| self.as_wanted(self.s.world.get(*i).unwrap())).chain(gs.iter().map(|i| self.s.player.plans.ghosts[i].clone())).collect();
        self.trim_ties(&mut parts, moving);
        let tiles = floors.iter().filter_map(|(x, y)| Some((*x, *y, match self.s.player.plans.wish(*x, *y) { Wish::Lay(i) => i, _ => *self.s.world.floor.get(&(*x, *y))? }))).collect();
        let mut pr = Print { tiles, cars, coaches, ..Default::default() };
        pr.parts = std::mem::take(&mut parts);
        pr.square(&self.p);
        self.picture(&mut pr);
        pr
    }
    /// Choose the pictures a blueprint is known by.
    pub fn picture(&self, pr: &mut Print) {
        // The biggest kinds of machine make the clearest picture.
        let mut c = pr.count(); c.sort_by_key(|x| { let q = &self.p.ents[x.0 as usize]; (std::cmp::Reverse(q.w * q.h), std::cmp::Reverse(x.1), x.0) });
        pr.icons = c.iter().take(4).filter_map(|x| self.p.ents[x.0 as usize].item).map(Sig::Item).collect();
        if pr.icons.is_empty() { pr.icons = pr.count_coaches().iter().take(4).map(|c| Sig::Item(c.0)).collect(); }
        if pr.icons.is_empty() { pr.icons = pr.floors().iter().take(4).map(|t| Sig::Item(t.0)).collect(); }
    }
    pub fn keep_clip(&mut self, pr: Print) { let l = &mut self.s.player.plans; l.clips.insert(0, pr); l.clips.truncate(20); l.clip = 0; }
    /// The print the pointer carries, if it carries one.
    pub fn held_print(&self) -> Option<&Print> { let l = &self.s.player.plans; match self.s.player.tool { Tool::Paste => l.clips.get(l.clip), Tool::Print(_) => self.held_sheet().and_then(|s| if let What::Print(p) = &s.1.what { Some(p) } else { None }), _ => None } }
    pub fn held_print_mut(&mut self) -> Option<&mut Print> { let l = &mut self.s.player.plans; match self.s.player.tool { Tool::Paste => l.clips.get_mut(l.clip), Tool::Print(i) => { let id = l.meant(i)?; l.shelf.get_mut(&id).and_then(|s| if let What::Print(p) = &mut s.what { Some(p) } else { None }) } _ => None } }
    /// Where a held print's corner goes for the current aim.
    pub fn print_corner(&self, pr: &Print) -> (i32, i32) {
        let a = self.s.player.aim;
        if let Some(g) = pr.grid.filter(|g| g.fixed) { let k = |a: i32, n: i32, d: i32| (a.div_euclid(T) - d).div_euclid(n.max(1)) * n.max(1) + d; return (k(a.0, g.w, g.dx) + g.ox, k(a.1, g.h, g.dy) + g.oy); }
        let (w, h) = if pr.grid.is_some() { pr.cell() } else { (pr.w, pr.h) };
        let o = pr.grid.map_or((0, 0), |g| (g.ox, g.oy));
        let f = |a: i32, n: i32| if n % 2 == 1 { a.div_euclid(T) - n / 2 } else { (a + T / 2).div_euclid(T) - n / 2 }; crate::rails::on_grid(&self.p, pr, a, (f(a.0, w) + o.0, f(a.1, h) + o.1))
    }
    /// The same while the button is held: whole copies side by side from the first.
    pub fn next_corner(&self, pr: &Print, from: (i32, i32)) -> (i32, i32) {
        if pr.grid.map_or(false, |g| g.fixed) { return self.print_corner(pr); }
        let (c, (w, h)) = (self.print_corner(pr), pr.cell());
        let k = |c: i32, f: i32, n: i32| f + (c - f + n / 2).div_euclid(n) * n;
        (k(c.0, from.0, w), k(c.1, from.1, h))
    }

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
            Step::Upgrade { x, y, to, from } => {
                let id = self.s.world.id_at(*x, *y);
                let (now, want) = (self.s.world.get(id).map(|e| e.p), if forward { Some(*to) } else { *from });
                self.s.player.plans.upgrade.remove(&id);
                // What has been swapped already is ordered back.
                if let (Some(a), Some(b)) = (now, want) { if a != b && family(&self.p, a, b) { self.plan_upgrade(id, b); } }
            }
            Step::Cancel { x, y, to } => mark(self, *x, *y, *to, !forward),
            // Like buildings, floors are planned again or marked to be taken up.
            Step::Floor { x, y, from, to } => { let now = if forward { *to } else { *from }; self.plan_floor(*x, *y, now.map_or(Wish::Lift, Wish::Lay), &mut vec![]); }
            Step::Wish { x, y, from, to } => { let now = if forward { *to } else { *from }; self.plan_floor(*x, *y, now, &mut vec![]); }
            Step::Fill => {}
            Step::Mods { x, y, from, to } => { let id = self.s.world.id_at(*x, *y); if self.s.world.get(id).map_or(false, |e| !e.mods.is_empty()) { self.set_modules(id, if forward { to } else { from }.clone()); } }
            Step::Coach { id, plan, add } => self.step_coach(*id, plan, *add == forward),
            Step::Car(s) => self.car_step(s, forward),
            Step::Wire { a, b, hue, on } => self.set_wire(*a, *b, *hue, *on == forward),
            Step::Turn { x, y, from, to } => self.turn_to(*x, *y, if forward { *to } else { *from }),
            Step::Set { x, y, from, to } => { let id = self.s.world.id_at(*x, *y); if id != 0 { let s = if forward { to } else { from }; self.apply(id, s); } }
        }
    }
    pub fn undo(&mut self) {
        let Some(d) = self.s.player.plans.undo.pop() else { self.say("Nothing to undo"); return };
        if d.steps.iter().all(|s| matches!(s, Step::Fill)) { self.say("Cannot undo landfill: hold the right button with landfill in hand to dig it out"); return; }
        for s in d.steps.iter().rev() { self.step(s, false); }
        // What was built stays until it is taken away, and what was taken away is only planned again.
        let there = |s: &Step| match s { Step::Add(g) => self.stands(g).map_or(false, |e| self.s.player.plans.decon.contains_key(&e.id)), Step::Floor { x, y, .. } => self.s.player.plans.wish(*x, *y) == Wish::Lift, _ => false };
        let gone = |s: &Step| match s { Step::Del(g) => self.s.player.plans.planned(&self.p, g).is_some(), Step::Floor { x, y, .. } => matches!(self.s.player.plans.wish(*x, *y), Wish::Lay(_)), _ => false };
        let back = |s: &Step| match s { Step::Upgrade { x, y, .. } => self.s.player.plans.upgrade.contains_key(&self.s.world.id_at(*x, *y)), _ => false };
        let next = if d.steps.iter().any(there) { ". Marked in red to be mined" } else if d.steps.iter().any(gone) { ". Planned again, to be built" } else if d.steps.iter().any(back) { ". Marked to be changed back" } else { "" };
        self.say(format!("Undone: {}{next}", d.name.to_lowercase()));
        self.s.player.plans.redo.push(d); self.s.world.version += 1;
    }
    pub fn redo(&mut self) {
        let Some(d) = self.s.player.plans.redo.pop() else { self.say("Nothing to redo"); return };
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
    pub fn can_queue(&self, t: usize) -> bool { let q = &self.s.player.plans.queue; let x = &self.p.techs[t]; !self.s.research.done[t] && x.trigger.is_none() && (!q.contains(&t) || x.grow.is_some()) && q.len() < 7 && x.prereqs.iter().all(|k| self.s.research.done[*k] || q.contains(k)) }
    /// A technology and everything still to be done before it that is not queued yet, in an order that works.
    pub fn needed(&self, t: usize) -> Vec<usize> {
        fn add(g: &Game, t: usize, out: &mut Vec<usize>) { if g.s.research.done[t] || g.s.player.plans.queue.contains(&t) || out.contains(&t) { return; } for q in &g.p.techs[t].prereqs { add(g, *q, out); } out.push(t); }
        let mut out = vec![]; add(self, t, &mut out);
        // The level after the ones that wait already.
        if out.is_empty() && self.p.techs[t].grow.is_some() { out.push(t); }
        out
    }
    pub fn dequeue(&mut self, t: usize) {
        // Of an endless technology waiting more than once, the last level goes.
        if self.s.player.plans.queue.iter().filter(|k| **k == t).count() > 1 { let k = self.s.player.plans.queue.iter().rposition(|k| *k == t).unwrap(); self.s.player.plans.queue.remove(k); return; }
        // Whatever waited on it leaves the queue too.
        let mut out = vec![t];
        let l = &mut self.s.player.plans.queue;
        while let Some(t) = out.pop() { if self.s.research.current == Some(t) { self.s.research.current = None; } l.retain(|k| *k != t); out.extend(l.iter().copied().filter(|k| self.p.techs[*k].prereqs.contains(&t))); }
    }
}
