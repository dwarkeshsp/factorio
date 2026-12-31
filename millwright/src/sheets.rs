//! The blueprint library: blueprints, books and planners, the pointer's use of them, and the strings they are passed around as.
//! The strings are those of the real game, as far as it and this game have the same things: a zero, then base64 of deflated JSON.
use crate::circuits::{Hue, Sig};
use crate::plans::*;
use crate::proto::*;
use crate::papers::*;
use crate::sim::Game;
use crate::strings::{self, lose, Lost};
use crate::world::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// Things without an item of their own that a deconstruction planner can be set to, with their names in strings.
pub const SORTS: [(&str, &str); 7] = [("Trees", "tree"), ("Rocks", "big-rock"), ("Cliffs", "cliff"), ("Fish", "fish"), ("Dropped", "item-on-ground"), ("Ghosts", "entity-ghost"), ("Floor ghosts", "tile-ghost")];
/// What a deconstruction planner takes. Tiles: 0 if nothing else is in the area, 1 always, 2 never, 3 nothing but tiles.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Decon { pub only: Vec<Id>, /** Vehicles among the filters, by item. */ #[serde(default)] pub cars: Vec<Id>, /** Filters that are not buildings, from `SORTS`, a bit each. */ pub sorts: u8, pub except: bool, pub wild: bool, pub tiles: Vec<Id>, pub tiles_except: bool, pub mode: u8 }
impl Decon {
    fn set(&self) -> bool { !self.only.is_empty() || !self.cars.is_empty() || self.sorts != 0 }
    pub fn takes(&self, p: &Protos, e: Id) -> bool {
        let k = p.ents[e as usize].kind;
        if self.wild { return self.mode != 3 && matches!(k, Kind::Tree | Kind::Rock) != self.except; }
        let sort = match k { Kind::Tree => 0, Kind::Rock => 1, Kind::Cliff => 2, _ => 7 };
        self.mode != 3 && (!self.set() || (self.only.contains(&e) || self.sorts >> sort & 1 == 1) != self.except)
    }
    pub fn takes_car(&self, i: Id) -> bool { self.mode != 3 && if self.wild { self.except } else { !self.set() || self.cars.contains(&i) != self.except } }
    /// The same for things that are not buildings.
    pub fn takes_sort(&self, k: usize) -> bool { self.mode != 3 && if self.wild { self.except } else { !self.set() || (self.sorts >> k & 1 == 1) != self.except } }
    pub fn takes_tile(&self, i: Id) -> bool { self.mode != 2 && !self.wild && (self.tiles.is_empty() || self.tiles.contains(&i) != self.tiles_except) }
}
/// An upgrade planner's pairs, as items: buildings or modules. A pair without its second half is not finished.
pub type Pairs = Vec<Rule>;
/// One of them. With a module on the right and nothing on the left, free slots are filled. For modules it can be limited to one kind of machine, and to so many in each (0: as many as fit).
#[derive(Clone, Copy, PartialEq, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Rule { pub from: Option<Id>, pub to: Option<Id>, pub only: Option<Id>, pub most: u8 }
impl From<(Id, Option<Id>)> for Rule { fn from(r: (Id, Option<Id>)) -> Rule { Rule { from: Some(r.0), to: r.1, ..Default::default() } } }
impl Rule {
    /// Is it about modules?
    pub fn modules(&self, p: &Protos) -> bool { self.from.or(self.to).map_or(false, |i| p.items[i as usize].module.is_some()) }
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub enum What { Print(Print), Decon(Decon), Upgrade(Pairs), /** A book, with the sheet it stands for in the hand. */ Book(Option<usize>) }
/// One thing in the library: at the top, or in a book.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Sheet { name: String, #[serde(default, deserialize_with = "pictures")] icons: Vec<Sig>, #[serde(default)] pub notes: String, pub within: Option<usize>, pub at: u32, pub what: What }
impl Sheet {
    /// Its name, and below it its description.
    pub fn told(&self) -> String { if self.notes.is_empty() { self.title() } else { format!("{}\n{}", self.title(), self.notes) } }
    pub fn new(what: What, within: Option<usize>) -> Sheet { Sheet { name: String::new(), icons: vec![], notes: String::new(), within, at: 0, what } }
    pub fn name(&self) -> &str { match &self.what { What::Print(p) => &p.name, _ => &self.name } }
    pub fn name_mut(&mut self) -> &mut String { match &mut self.what { What::Print(p) => &mut p.name, _ => &mut self.name } }
    pub fn icons(&self) -> &Vec<Sig> { match &self.what { What::Print(p) => &p.icons, _ => &self.icons } }
    pub fn icons_mut(&mut self) -> &mut Vec<Sig> { match &mut self.what { What::Print(p) => &mut p.icons, _ => &mut self.icons } }
    pub fn kind(&self) -> u8 { match self.what { What::Print(_) => 0, What::Decon(_) => 1, What::Upgrade(_) => 2, What::Book(_) => 3 } }
    pub fn title(&self) -> String { if self.name().trim().is_empty() { ["Blueprint", "Deconstruction planner", "Upgrade planner", "Blueprint book"][self.kind() as usize].into() } else { self.name().into() } }
}

/// Sheets with this number or a higher one are the player's own and belong to all games; the others stay with the game.
pub const OWN: usize = 1 << 20;

impl Plans {
    /// Put a sheet at the end of its book, or of the library. Returns its number.
    pub fn file(&mut self, s: Sheet) -> usize { let to = self.goes(s.within); let id = self.free(to); self.file_as(s, id) }
    fn file_as(&mut self, mut s: Sheet, id: usize) -> usize {
        s.at = self.last_in(s.within, region(id));
        if let Some(What::Book(open)) = s.within.and_then(|b| self.shelf.get_mut(&b)).map(|b| &mut b.what) { if open.is_none() { *open = Some(id); } }
        self.shelf.insert(id, s);
        id
    }
    /// The library of what is put in this book, or at the top of the open tab.
    fn goes(&self, within: Option<usize>) -> u8 { within.map_or(!self.game_tab as u8, region) }
    fn free(&self, to: u8) -> usize { let (from, end) = [(0, OWN), (OWN, CARRIED), (INSIDE, usize::MAX)][to as usize]; self.shelf.range(from..end).last().map_or(from, |k| k.0 + 1) }
    fn last_in(&self, within: Option<usize>, to: u8) -> u32 { self.shelf.iter().filter(|o| o.1.within == within && region(*o.0) == to).map(|o| o.1.at + 1).max().unwrap_or(0) }
    /// The player's own sheets, which go along into every game.
    pub fn own(&self) -> BTreeMap<usize, Sheet> { self.shelf.range(OWN..CARRIED).map(|(k, s)| (*k, s.clone())).collect() }
    /// Bring them into this game, in place of those it was saved with.
    pub fn bring(&mut self, own: BTreeMap<usize, Sheet>) { self.shelf.retain(|k, _| region(*k) != 1); self.shelf.extend(own.into_iter().filter(|s| region(s.0) == 1)); }
    /// What lies in a book, or at the top of the open tab, in its order.
    pub fn sheets_in(&self, within: Option<usize>) -> Vec<usize> { let mut v: Vec<(u32, usize)> = self.shelf.iter().filter(|s| s.1.within == within && (within.is_some() || region(*s.0) == !self.game_tab as u8)).map(|s| (s.1.at, *s.0)).collect(); v.sort(); v.into_iter().map(|x| x.1).collect() }
    /// Follow books to the sheet that is meant.
    pub fn meant(&self, id: usize) -> Option<usize> { let mut id = id; for _ in 0..12 { match &self.shelf.get(&id)?.what { What::Book(open) => id = (*open)?, _ => return Some(id) } } None }
    /// Throw a sheet away, a book with all that is in it.
    pub fn throw(&mut self, id: usize) -> Vec<usize> {
        let mut gone = vec![];
        let mut todo = vec![id];
        let from = self.shelf.get(&id).and_then(|s| s.within);
        while let Some(i) = todo.pop() { if self.shelf.remove(&i).is_some() { gone.push(i); todo.extend(self.shelf.iter().filter(|s| s.1.within == Some(i)).map(|s| *s.0)); } }
        self.settle(from);
        gone
    }
    /// A book whose chosen sheet has gone stands for its first.
    fn settle(&mut self, b: Option<usize>) { let Some(b) = b else { return }; let l = self.sheets_in(Some(b)); if let Some(What::Book(open)) = self.shelf.get_mut(&b).map(|s| &mut s.what) { if open.map_or(true, |o| !l.contains(&o)) { *open = l.first().copied(); } } }
    /// Move a sheet into a book, or to the top of the open tab. A book cannot go into itself. From one library to the other it gets a new number, which comes back.
    pub fn move_to(&mut self, id: usize, to: Option<usize>) -> Option<usize> {
        if (region(id) != self.goes(to) || loose(id)) && self.shelf.contains_key(&id) {
            let mut up = to; while let Some(b) = up { if b == id { return None; } up = self.shelf.get(&b).and_then(|s| s.within); }
            let new = self.copy(id, to)?; self.throw(id); return Some(new); }
        self.shift(id, to).then_some(id)
    }
    fn shift(&mut self, id: usize, to: Option<usize>) -> bool {
        let mut up = to;
        while let Some(b) = up { if b == id { return false; } up = self.shelf.get(&b).and_then(|s| s.within); }
        let at = self.last_in(to, region(id));
        let Some(s) = self.shelf.get_mut(&id) else { return false };
        let from = std::mem::replace(&mut s.within, to); s.at = at;
        self.settle(from); self.settle(to);
        true
    }
    /// Copy a sheet, a book with all that is in it, to the same place.
    pub fn copy(&mut self, id: usize, to: Option<usize>) -> Option<usize> { let n = self.free(self.goes(to)); self.copy_as(id, to, n) }
    pub fn copy_as(&mut self, id: usize, to: Option<usize>, new: usize) -> Option<usize> {
        let mut s = self.shelf.get(&id)?.clone();
        let (inside, open) = (self.sheets_in(Some(id)), if let What::Book(o) = s.what { o } else { None });
        if let What::Book(o) = &mut s.what { *o = None; }
        s.within = to;
        self.file_as(s, new);
        for i in inside { let c = self.copy(i, Some(new)); if open == Some(i) { if let Some(What::Book(o)) = self.shelf.get_mut(&new).map(|s| &mut s.what) { *o = c; } } }
        Some(new)
    }
    /// The sheets of a book in order, those of the books in it among them.
    fn leaves(&self, book: usize, deep: u8, out: &mut Vec<usize>) { if deep < 12 { for i in self.sheets_in(Some(book)) { if matches!(self.shelf[&i].what, What::Book(_)) { self.leaves(i, deep + 1, out); } else { out.push(i); } } } }
    /// Turn to the next or the last sheet of the book in hand, on through the books in it.
    pub fn leaf(&mut self, id: usize, on: bool) -> bool {
        if !matches!(self.shelf.get(&id).map(|s| &s.what), Some(What::Book(_))) { return false; }
        let mut l = vec![]; self.leaves(id, 0, &mut l);
        if l.is_empty() { return false; }
        let mut to = match self.meant(id).and_then(|o| l.iter().position(|x| *x == o)) { Some(k) => l[(k + if on { 1 } else { l.len() - 1 }) % l.len()], None => l[0] };
        while to != id { let Some(up) = self.shelf.get(&to).and_then(|s| s.within) else { break }; if let Some(What::Book(open)) = self.shelf.get_mut(&up).map(|s| &mut s.what) { *open = Some(to); } to = up; }
        true
    }
}

impl Game {
    /// A sheet went to the other library under a new number: the quickbar follows it.
    pub fn moved_sheet(&mut self, old: usize, new: usize) { let pl = &mut self.s.player; for q in pl.quick.iter_mut() { if let Some(crate::player::Link::Tool(Tool::Print(i))) = q { if *i == old { *i = new; } else if !pl.plans.shelf.contains_key(i) { *q = None; } } } }
    /// The sheet the pointer carries, with books followed to the one that is meant.
    pub fn held_sheet(&self) -> Option<(usize, &Sheet)> { let Tool::Print(i) = self.s.player.tool else { return None }; let l = &self.s.player.plans; let id = l.meant(i)?; l.shelf.get(&id).map(|s| (id, s)) }
    /// What the pointer does: a planner out of the library works as the tool it is.
    pub fn tool(&self) -> Tool { match self.held_sheet().map(|s| s.1.kind()) { Some(1) => Tool::Decon, Some(2) => Tool::Upgrade, _ => self.s.player.tool } }
    pub fn decon_rules(&self) -> Decon {
        let mut d = match self.held_sheet().map(|s| &s.1.what) { Some(What::Decon(d)) => d.clone(), _ => self.s.player.plans.decon_rules.clone() };
        let t = self.s.player.plans.twist;
        if t & 1 != 0 { if d.wild || d.set() { d.except ^= true; } if !d.tiles.is_empty() { d.tiles_except ^= true; } }
        if t & 2 != 0 && d.mode == 0 { d.mode = 1; }
        d
    }
    pub fn upgrade_rules(&self) -> &Pairs { match self.held_sheet().map(|s| &s.1.what) { Some(What::Upgrade(d)) => d, _ => &self.s.player.plans.upgrade_rules } }
    /// A planner's rules, to be changed: those of a sheet, or of the tool on the shortcut bar.
    pub fn decon_of(&mut self, id: Option<usize>) -> &mut Decon { let l = &mut self.s.player.plans; match id.and_then(|i| l.shelf.get_mut(&i)).map(|s| &mut s.what) { Some(What::Decon(d)) => d, _ => &mut l.decon_rules } }
    pub fn pairs_of(&mut self, id: Option<usize>) -> &mut Pairs { let l = &mut self.s.player.plans; match id.and_then(|i| l.shelf.get_mut(&i)).map(|s| &mut s.what) { Some(What::Upgrade(d)) => d, _ => &mut l.upgrade_rules } }
    /// Upgrade everything in a print by the planner at hand.
    pub fn upgrade_print(&self, d: &mut Print) {
        for x in &mut d.parts { if let Some(to) = self.upgrade_for(x.p) { x.p = to; } x.mods = self.fitted(x); }
        for s in &mut d.icons { let Sig::Item(i) = s else { continue }; if let Some(to) = self.p.items[*i as usize].place.and_then(|e| self.upgrade_for(e)).and_then(|e| self.p.ents[e as usize].item) { *i = to; } }
    }
    /// The same for a sheet of the library, a book with all that is in it.
    pub fn upgrade_sheet(&mut self, id: usize) {
        for i in self.s.player.plans.sheets_in(Some(id)) { self.upgrade_sheet(i); }
        if let Some(What::Print(p)) = self.s.player.plans.shelf.get(&id).map(|s| s.what.clone()) { let mut p = p; self.upgrade_print(&mut p); self.s.player.plans.shelf.get_mut(&id).unwrap().what = What::Print(p); }
    }

    // ---- strings ----

    pub fn export(&self, id: usize) -> Option<String> { self.s.player.plans.shelf.get(&id).map(|_| pack(&self.sheet_json(id))) }
    pub fn export_print(&self, p: &Print) -> String { pack(&json!({ "blueprint": self.print_json(p) })) }
    fn sheet_json(&self, id: usize) -> Value {
        let l = &self.s.player.plans;
        let s = &l.shelf[&id];
        let item = |i: Id| self.p.items[i as usize].id.clone();
        let ent = |e: Id| self.p.ents[e as usize].id.clone();
        let head = |item: &str, mut v: Value| { v["item"] = json!(item); v["label"] = json!(s.name()); if !s.notes.is_empty() { v["description"] = json!(s.notes); } v["icons"] = self.icons_json(s.icons()); v["version"] = json!(VERSION); v };
        let list = |v: &Vec<String>| v.iter().enumerate().map(|(k, n)| json!({ "name": n, "index": k + 1 })).collect::<Vec<_>>();
        match &s.what {
            What::Print(p) => { let mut v = self.print_json(p); if !s.notes.is_empty() { v["description"] = json!(s.notes); } json!({ "blueprint": v }) }
            What::Decon(d) => json!({ "deconstruction_planner": head("deconstruction-planner", json!({ "settings": { "entity_filters": list(&d.only.iter().map(|e| ent(*e)).chain(d.cars.iter().map(|i| item(*i))).chain((0..SORTS.len()).filter(|k| d.sorts >> k & 1 == 1).map(|k| SORTS[k].1.to_string())).collect()), "entity_filter_mode": d.except as u8, "trees_and_rocks_only": d.wild, "tile_filters": list(&d.tiles.iter().map(|i| item(*i)).collect()), "tile_filter_mode": d.tiles_except as u8, "tile_selection_mode": d.mode } })) }),
            What::Upgrade(l) => json!({ "upgrade_planner": head("upgrade-planner", json!({ "settings": { "mappers": l.iter().enumerate().map(|(k, r)| { let one = |i: Id| json!({ "type": if self.p.items[i as usize].module.is_some() { "item" } else { "entity" }, "name": item(i) }); let mut v = json!({ "index": k }); if let Some(a) = r.from { v["from"] = one(a); } if let Some(b) = r.to { v["to"] = one(b); } if let Some(e) = r.only { v["from"]["type"] = json!("item"); v["from"]["module_filter"] = json!({ "name": ent(e) }); } if r.most > 0 { v["to"]["module_limit"] = json!(r.most); } v }).collect::<Vec<_>>() } })) }),
            What::Book(open) => { let ids = l.sheets_in(Some(id)); let v: Vec<Value> = ids.iter().enumerate().map(|(k, i)| { let mut v = self.sheet_json(*i); v["index"] = json!(k); v }).collect(); json!({ "blueprint_book": head("blueprint-book", json!({ "blueprints": v, "active_index": open.and_then(|o| ids.iter().position(|i| *i == o)).unwrap_or(0) })) }) }
        }
    }
    fn icons_json(&self, l: &[Sig]) -> Value { Value::Array(l.iter().enumerate().map(|(k, i)| json!({ "signal": strings::sig_out(&self.p, *i), "index": k + 1 })).collect()) }
    fn print_json(&self, d: &Print) -> Value {
        let p = &*self.p;
        // Track lies on every other tile, and a print in a cell of its grid stands where it does there.
        let odd = |n: i32| n.rem_euclid(2);
        let (sx, sy) = match &d.grid { Some(g) => (g.ox, g.oy), None => d.parts.iter().find(|g| p.ents[g.p as usize].kind == Kind::Rail).map_or((0, 0), |g| { let o = crate::rails::shape(g.dir).odd; (odd(o.0 - g.x), odd(o.1 - g.y)) }) };
        let half = |n: i32| if n % 2 == 0 { json!(n / 2) } else { json!(n as f64 / 2.0) };
        let mut ents: Vec<Value> = d.parts.iter().enumerate().map(|(k, g)| {
            let g = &g.moved(sx, sy);
            let q = &p.ents[g.p as usize];
            let (w, h) = World::dims(p, g.p, g.dir);
            let mut v = json!({ "entity_number": k + 1, "name": q.id, "position": { "x": half(2 * g.x + w), "y": half(2 * g.y + h) } });
            // An inserter of the real game faces what it takes from, a signal the trains it is for, and an offshore pump the water.
            let mut dir = match q.kind { Kind::Inserter | Kind::Pump => (g.dir + 2) % 4 * 4, Kind::Signal | Kind::ChainSignal => (g.dir + 8) % 16, _ => g.dir * 4 };
            if q.kind == Kind::Rail { let r = strings::rail_out(g.dir, g.x, g.y); v["name"] = json!(r.0); dir = r.1; v["position"] = json!({ "x": r.2, "y": r.3 }); }
            if matches!(q.kind, Kind::Signal | Kind::ChainSignal) { let o = strings::signal_shift(g.dir, false); v["position"] = json!({ "x": half(2 * (g.x + o.0) + 1), "y": half(2 * (g.y + o.1) + 1) }); }
            // It stands where its outlet is, with the rest of it out on the water.
            if q.kind == Kind::Pump { let o = pump_outlet(g.x, g.y, g.dir); v["position"] = json!({ "x": half(2 * o.0 + 1), "y": half(2 * o.1 + 1) }); }
            let n = g.set.setup.nudge;
            if n != (0, 0) { v["position"] = json!({ "x": g.x as f64 + 0.5 + n.0 as f64 / T as f64, "y": g.y as f64 + 0.5 + n.1 as f64 / T as f64 }); }
            if dir > 0 { v["direction"] = json!(dir); }
            if q.kind == Kind::Underground { v["type"] = json!(if g.entrance { "input" } else { "output" }); }
            if g.flip { v["mirror"] = json!(true); }
            if let Some(r) = g.set.recipe { v["recipe"] = json!(p.recipes[r as usize].id); v["recipe_quality"] = json!("normal"); }
            let s = &g.set.setup;
            if !s.plain() {
                strings::settings_out(p, g.p, s, &mut v);
                // What those fields cannot say goes along in our own words.
                let mut back = strings::settings_in(p, g.p, &v, &mut Lost::new()); back.nudge = s.nudge;
                if back != *s { v["millwright"] = self.names_in(json!(s)); }
            }
            if !g.mods.is_empty() { let mut at: Vec<(Id, Vec<usize>)> = vec![]; for (n, m) in g.mods.iter().enumerate() { match at.iter_mut().find(|a| a.0 == *m) { Some(a) => a.1.push(n), None => at.push((*m, vec![n])) } } v["items"] = json!(at.iter().map(|(i, l)| json!({ "id": { "name": p.items[*i as usize].id }, "items": { "in_inventory": l.iter().map(|n| json!({ "inventory": strings::module_inventory(q.kind), "stack": n })).collect::<Vec<_>>() } })).collect::<Vec<_>>()); }
            v
        }).collect();
        for c in &d.cars { ents.push(self.car_json(&c.moved(sx, sy), ents.len() + 1)); }
        // Trains the way the real game notes them: a turn is one, and north is nought. Their schedules stand apart.
        let first = ents.len() + 1;
        let mut known = self.s.trains.interrupts.clone(); known.extend(d.interrupts.clone());
        let mut plans: Vec<(u32, &crate::train_plans::CarSet, Vec<usize>)> = vec![];
        for (k, c) in d.coaches.iter().enumerate() {
            ents.push(strings::coach_out(p, &c.moved(sx * T, sy * T), first + k));
            if c.set.plan != Default::default() || c.set.group.is_some() { match plans.iter_mut().find(|x| x.0 == c.train && (&x.1.plan, &x.1.group) == (&c.set.plan, &c.set.group)) { Some(x) => x.2.push(first + k), None => plans.push((c.train, &c.set, vec![first + k])) } }
        }
        let mut v = json!({ "item": "blueprint", "label": d.name, "icons": self.icons_json(&d.icons), "entities": ents, "version": VERSION });
        if !d.coaches.is_empty() {
            let join = strings::couplings(&d.coaches, true);
            v["stock_connections"] = json!(join.iter().enumerate().map(|(k, j)| { let mut v = json!({ "stock": first + k }); for (n, o) in ["front", "back"].iter().zip(j) { if let Some(o) = o { v[*n] = json!(first + o); } } v }).collect::<Vec<_>>());
            if !plans.is_empty() { v["schedules"] = json!(plans.iter().map(|x| json!({ "locomotives": x.2, "schedule": strings::schedule_out(p, &x.1.plan, &x.1.group, &known) })).collect::<Vec<_>>()); }
            let (mut back, _) = self.coaches_from(&v, &mut Lost::new());
            for (k, (b, c)) in back.iter_mut().zip(&d.coaches).enumerate() { b.train = c.train; if *b != c.moved(sx * T, sy * T) { v["entities"][first - 1 + k]["millwright"] = self.names_in(json!(c)); } }
        }
        let wires = wires_out(p, &d.parts); if !wires.is_empty() { v["wires"] = json!(wires); }
        if d.parts.iter().any(|g| g.strung) && !wires.iter().any(|w| w[1] >= 5) { v["millwright-strung"] = json!(true); }
        if !d.tiles.is_empty() { v["tiles"] = json!(d.tiles.iter().map(|(x, y, i)| json!({ "position": { "x": x + sx, "y": y + sy }, "name": floor_name(&p.items[*i as usize].id) })).collect::<Vec<_>>()); }
        if let Some(g) = &d.grid { v["snap-to-grid"] = json!({ "x": g.w, "y": g.h }); if g.fixed { v["absolute-snapping"] = json!(true); if (g.dx, g.dy) != (0, 0) { v["position-relative-to-grid"] = json!({ "x": g.dx, "y": g.dy }); } } }
        if !d.params.is_empty() { v["millwright-parameters"] = json!(d.params.iter().map(|q| { let mut v = json!(q); if let Asked::Item(i) = q.what { v["what"] = json!({ "Item": p.items[i as usize].id }); } v }).collect::<Vec<_>>()); }
        v
    }
    /// The trains of a blueprint, each car with the schedule of its train, and the interrupts that those name.
    fn coaches_from(&self, b: &Value, lost: &mut Lost) -> (Vec<crate::train_plans::CoachPlan>, BTreeMap<String, crate::dispatch::Interrupt>) {
        let p = &*self.p;
        let (mut l, mut at, mut inter) = (vec![], vec![], BTreeMap::new());
        for e in b["entities"].as_array().into_iter().flatten() {
            let Some(i) = e["name"].as_str().and_then(|n| p.find_item(n)).filter(|i| crate::trains::car_kind(p, *i).is_some()) else { continue };
            let mut c: crate::train_plans::CoachPlan = if e["millwright"].is_null() { strings::coach_in(p, i, e, lost) } else { self.setup_ids(&e["millwright"]) };
            let place = |v: &Value| (v.as_f64().unwrap_or(0.0).clamp(-100_000.0, 100_000.0) * T as f64).round() as i32;
            (c.x, c.y, c.way, c.set.item) = (place(&e["position"]["x"]), place(&e["position"]["y"]), ((e["orientation"].as_f64().unwrap_or(0.0).clamp(0.0, 1.0) * 64.0).round() as i32 + 48) % 64, i);
            l.push(c); at.push((e["entity_number"].as_u64(), e["millwright"].is_null()));
        }
        for s in b["schedules"].as_array().into_iter().flatten() {
            let (plan, group) = strings::schedule_in(p, &s["schedule"], &mut inter, lost);
            for n in s["locomotives"].as_array().into_iter().flatten() { if let Some(k) = at.iter().position(|a| a.0.is_some() && a.0 == n.as_u64() && a.1) { (l[k].set.plan, l[k].set.group) = (plan.clone(), group.clone()); } }
        }
        // Cars that hang together make a train; without a word on that, those that stand as if they did.
        let mut pairs: Vec<(usize, usize)> = vec![];
        let find = |n: &Value| n.as_u64().and_then(|n| at.iter().position(|a| a.0 == Some(n)));
        if let Some(s) = b["stock_connections"].as_array() { for s in s { for o in ["front", "back"] { if let (Some(a), Some(b)) = (find(&s["stock"]), find(&s[o])) { pairs.push((a, b)); } } } }
        else { for (k, j) in strings::couplings(&l, false).iter().enumerate() { pairs.extend(j.iter().flatten().map(|o| (k, *o))); } }
        let mut crew: Vec<u32> = (1..=l.len() as u32).collect();
        for (a, b) in pairs { let (x, y) = (crew[a].min(crew[b]), crew[a].max(crew[b])); for c in &mut crew { if *c == y { *c = x; } } }
        if at.iter().any(|a| a.1) { for (c, n) in l.iter_mut().zip(crew) { c.train = n; } }
        (l, inter)
    }
    /// Settings with items by name, since their numbers may change.
    fn names_in(&self, mut v: Value) -> Value {
        fn walk(g: &Game, v: &mut Value, key: &str) {
            let name = |g: &Game, n: &Value| n.as_u64().and_then(|i| g.p.items.get(i as usize)).map_or(n.clone(), |i| json!(i.id));
            match v {
                Value::Object(m) => for (k, x) in m.iter_mut() { if k == "item" { *x = name(g, x); } else { walk(g, x, k); } },
                Value::Array(l) => for x in l { if key == "filters" { *x = name(g, x); } else if key == "targets" { if let Ok(q) = serde_json::from_value::<crate::aims::Prey>(x.clone()) { *x = json!(q.id(&g.p)); } } else if matches!(key, "asks" | "caps") && x.is_array() { x[0] = name(g, &x[0].clone()); } else { walk(g, x, ""); } },
                _ => {}
            }
        }
        walk(self, &mut v, ""); v
    }
    fn setup_ids<S: serde::de::DeserializeOwned + Default>(&self, v: &Value) -> S {
        fn walk(g: &Game, v: &mut Value, key: &str) {
            let num = |g: &Game, n: &Value| n.as_str().and_then(|i| g.p.find_item(i)).map_or(n.clone(), |i| json!(i));
            match v {
                Value::Object(m) => for (k, x) in m.iter_mut() { if k == "item" { *x = num(g, x); } else { walk(g, x, k); } },
                Value::Array(l) => for x in l { if key == "filters" { *x = num(g, x); } else if key == "targets" { if let Some(q) = x.as_str().and_then(|n| crate::aims::Prey::find(&g.p, n)) { *x = json!(q); } } else if matches!(key, "asks" | "caps") && x.is_array() { x[0] = num(g, &x[0].clone()); } else { walk(g, x, ""); } },
                _ => {}
            }
        }
        let mut v = v.clone(); walk(self, &mut v, ""); serde_json::from_value(v).unwrap_or_default()
    }
    /// Read a string into the library. Returns the number of the new sheet, or what is wrong.
    pub fn import(&mut self, text: &str, within: Option<usize>) -> Result<usize, String> { self.read_in(text, within).map(|r| r.0) }
    /// The same with a word on everything in the string that has no place in this game.
    pub fn read_in(&mut self, text: &str, within: Option<usize>) -> Result<(usize, Lost), String> {
        let v = unpack(text)?;
        let mut lost = Lost::new();
        match self.sheet_from(&v, within, 0, &mut lost) { Some(i) => Ok((i, lost)), None if lost.is_empty() => Err("The string holds nothing this game knows".into()), None => Err(format!("The string holds nothing this game knows, only {}", strings::lost_text(&lost))) }
    }
    fn sheet_from(&mut self, v: &Value, within: Option<usize>, depth: u32, lost: &mut Lost) -> Option<usize> {
        if depth > 8 { return None; }
        let p = self.p.clone();
        let item = |n: &Value| n.as_str().and_then(|n| p.find_item(n));
        let ent = |n: &Value| n.as_str().and_then(|n| p.ents.iter().position(|e| e.id == n)).map(|e| e as Id);
        let text = |v: &Value| v.as_str().unwrap_or("").chars().take(200).collect::<String>();
        let finish = |mut s: Sheet, v: &Value, lost: &mut Lost| { *s.name_mut() = text(&v["label"]); s.notes = v["description"].as_str().unwrap_or("").chars().take(500).collect(); *s.icons_mut() = v["icons"].as_array().map_or(vec![], |l| l.iter().filter_map(|i| strings::sig_in(&p, &i["signal"], lost)).take(4).collect()); s };
        if let Some(b) = v.get("blueprint") { let d = self.print_from(b, lost)?; let mut s = finish(Sheet::new(What::Print(d), within), b, lost); if s.icons().is_empty() { if let What::Print(d) = &mut s.what { self.picture(d); } } return Some(self.s.player.plans.file(s)); }
        if let Some(b) = v.get("deconstruction_planner") {
            let q = &b["settings"];
            let names = |v: &Value| v.as_array().map_or(vec![], |l| l.iter().map(|x| x["name"].clone()).collect::<Vec<_>>());
            let sorts = names(&q["entity_filters"]).iter().filter_map(|n| SORTS.iter().position(|s| Some(s.1) == n.as_str())).fold(0, |m, k| m | 1 << k);
            let d = Decon { cars: names(&q["entity_filters"]).iter().filter_map(|n| item(n)).filter(|i| p.items[*i as usize].vehicle.is_some() || crate::trains::car_kind(&p, *i).is_some()).collect(), sorts, only: names(&q["entity_filters"]).iter().filter_map(|n| ent(n)).filter(|e| p.ents[*e as usize].item.is_some()).collect(), except: q["entity_filter_mode"].as_u64() == Some(1), wild: q["trees_and_rocks_only"].as_bool() == Some(true), tiles: names(&q["tile_filters"]).iter().filter_map(|n| tile_item(&p, n.as_str()?)).collect(), tiles_except: q["tile_filter_mode"].as_u64() == Some(1), mode: q["tile_selection_mode"].as_u64().unwrap_or(0).min(3) as u8 };
            return Some(self.s.player.plans.file(finish(Sheet::new(What::Decon(d), within), b, lost)));
        }
        if let Some(b) = v.get("upgrade_planner") {
            let l: Pairs = b["settings"]["mappers"].as_array().map_or(vec![], |l| l.iter().map(|m| { let f = &m["from"]["module_filter"]; Rule { from: item(&m["from"]["name"]), to: item(&m["to"]["name"]), only: ent(if f.is_string() { f } else { &f["name"] }), most: m["to"]["module_limit"].as_u64().unwrap_or(0).min(9) as u8 } }).filter(|r| r.from.is_some() || r.to.is_some() && r.modules(&p)).take(24).collect());
            return Some(self.s.player.plans.file(finish(Sheet::new(What::Upgrade(l), within), b, lost)));
        }
        if let Some(b) = v.get("blueprint_book") {
            let id = self.s.player.plans.file(finish(Sheet::new(What::Book(None), within), b, lost));
            let ids: Vec<Option<usize>> = b["blueprints"].as_array().map_or(vec![], |l| l.iter().map(|x| self.sheet_from(x, Some(id), depth + 1, lost)).collect());
            let k = b["active_index"].as_u64().unwrap_or(0) as usize;
            if let (Some(Some(o)), Some(What::Book(open))) = (ids.get(k), self.s.player.plans.shelf.get_mut(&id).map(|s| &mut s.what)) { *open = Some(*o); }
            return Some(id);
        }
        None
    }
    fn print_from(&self, b: &Value, lost: &mut Lost) -> Option<Print> {
        let p = &*self.p;
        // Directions came in eighths before version 2, and in sixteenths since.
        let old = b["version"].as_u64().map_or(false, |v| v >> 48 < 2);
        let step = if old { 2 } else { 4 };
        let mut parts: Vec<Ghost> = vec![];
        let (coaches, interrupts) = self.coaches_from(b, lost);
        let (mut number, mut beside): (Vec<Option<u64>>, Vec<usize>) = (vec![], vec![]);
        let mut cars = vec![];
        for e in b["entities"].as_array().into_iter().flatten() {
            let Some(name) = e["name"].as_str() else { continue };
            strings::quality(e, lost);
            if let Some(c) = self.car_from(e) {
                for f in ["request_filters", "trunk_inventory", "ammo_inventory"].iter().flat_map(|k| { let v = &e[*k]; v["sections"].as_array().into_iter().flatten().chain([v]).flat_map(|s| s["filters"].as_array().into_iter().flatten()) }).map(|f| &f["name"]).chain(e["grid"].as_array().into_iter().flatten().map(|k| &k["equipment"]["name"])) { if let Some(n) = f.as_str().filter(|n| p.find_item(n).is_none()) { lose(lost, n); } }
                cars.push(c); continue;
            }
            if p.find_item(name).map_or(false, |i| crate::trains::car_kind(p, i).is_some()) { continue; }
            let way = e["direction"].as_u64().unwrap_or(0).min(15) as u8;
            let near = |v: &Value| v.as_f64().unwrap_or(0.0).clamp(-100_000.0, 100_000.0);
            // Track of version 1 was bent otherwise.
            let rail = if old { None } else { strings::rail_in(name, way, near(&e["position"]["x"]).round() as i32, near(&e["position"]["y"]).round() as i32) };
            let of = if rail.is_some() { "rail" } else { name };
            let Some(id) = p.ents.iter().position(|q| q.id == of && q.item.is_some()).map(|i| i as Id) else { lose(lost, if old && name.ends_with("rail") { "track of version 1" } else { name }); continue };
            let q = &p.ents[id as usize];
            let d = way / step % 4;
            let dir = match q.kind { Kind::Inserter | Kind::Pump => (d + 2) % 4, Kind::Signal | Kind::ChainSignal => (way * (4 / step) + 8) % 16, Kind::Rail => rail.map_or(d, |r| r.0), _ => d };
            // Our own strings once had numbers for these.
            let dir = e["millwright-lie"].as_u64().map_or(dir, |k| (k as u8).min(if q.kind == Kind::Rail { crate::rails::shapes().len() as u8 - 1 } else { 15 }));
            let (w, h) = World::dims(p, id, dir);
            let place = |v: &Value, n: i32| ((near(v) * 2.0).round() as i32 - n).div_euclid(2);
            let recipe = e["recipe"].as_str().and_then(|n| { let r = p.recipes.iter().position(|r| r.id == n).filter(|r| p.makes(id, *r)); if r.is_none() { lose(lost, format!("the recipe {n}")); } r }).map(|r| r as u16);
            let mods = strings::modules_in(p, id, &e["items"], lost);
            let mut setup: Setup = if e["millwright"].is_null() { strings::settings_in(p, id, e, lost) } else { self.setup_ids(&e["millwright"]) };
            if !e["connections"].is_null() || !e["neighbours"].is_null() { lose(lost, "wires of version 1"); }
            number.push(e["entity_number"].as_u64());
            // Mines lie anywhere: the tile, and where in it.
            let loose = |v: &Value| { let v = (near(v) * T as f64).floor() as i32; (v.div_euclid(T), (v.rem_euclid(T) - T / 2) as i16) };
            let at = if let Some(r) = rail { (r.1, r.2) } else if q.kind == Kind::Pump { let o = pump_outlet(0, 0, dir); (place(&e["position"]["x"], 1) - o.0, place(&e["position"]["y"], 1) - o.1) } else if matches!(q.kind, Kind::Signal | Kind::ChainSignal) && e["millwright-lie"].is_null() { let o = strings::signal_shift(dir, false); if dir % 2 == 1 { beside.push(parts.len()); } (place(&e["position"]["x"], 1) - o.0, place(&e["position"]["y"], 1) - o.1) } else if q.kind == Kind::Mine { let (a, b) = (loose(&e["position"]["x"]), loose(&e["position"]["y"])); setup.nudge = (a.1, b.1); (a.0, b.0) } else { (place(&e["position"]["x"], w), place(&e["position"]["y"], h)) };
            parts.push(Ghost { p: id, x: at.0, y: at.1, dir, entrance: e["type"].as_str() != Some("output"), set: Settings { recipe, setup }, mods, flip: e["mirror"].as_bool() == Some(true), ties: vec![], strung: false });
        }
        let ends: std::collections::BTreeSet<(i32, i32, u8)> = parts.iter().filter(|g| !beside.is_empty() && p.ents[g.p as usize].kind == Kind::Rail).flat_map(|g| [false, true].map(|k| crate::rails::end_of(g.dir, g.x, g.y, k))).collect();
        for k in beside {
            let g = &mut parts[k];
            let good = |x: i32, y: i32| crate::rails::signal_joints(x, y, g.dir).iter().any(|j| ends.contains(j) || ends.contains(&(j.0, j.1, (j.2 + 8) % 16)));
            let (a, b) = (strings::signal_shift(g.dir, false), strings::signal_shift(g.dir, true));
            let (x, y) = (g.x + a.0 - b.0, g.y + a.1 - b.1);
            if !good(g.x, g.y) && good(x, y) { (g.x, g.y) = (x, y); }
        }
        let strung = wires_in(p, &mut parts, &number, &b["wires"]) || b["millwright-strung"] == json!(true);
        for g in &mut parts { g.strung = strung && p.ents[g.p as usize].kind == Kind::Pole; }
        let tiles: Vec<(i32, i32, Id)> = b["tiles"].as_array().into_iter().flatten().filter_map(|t| Some((t["position"]["x"].as_f64()? as i32, t["position"]["y"].as_f64()? as i32, { let n = t["name"].as_str()?; let i = tile_item(p, n); if i.is_none() { lose(lost, n); } i? }))).collect();
        if parts.is_empty() && tiles.is_empty() && cars.is_empty() && coaches.is_empty() { return None; }
        let mut d = Print { parts, tiles, cars, coaches, interrupts, ..Default::default() };
        let corner = d.square(p);
        let g = &b["snap-to-grid"];
        if let (Some(w), Some(h)) = (g["x"].as_i64(), g["y"].as_i64()) { let o = &b["position-relative-to-grid"]; let f = &b["millwright-offset"]; let f = if f.is_null() { corner } else { (f[0].as_i64().unwrap_or(0) as i32, f[1].as_i64().unwrap_or(0) as i32) }; d.grid = Some(Grid { w: w.clamp(1, 1000) as i32, h: h.clamp(1, 1000) as i32, fixed: b["absolute-snapping"].as_bool() == Some(true), dx: o["x"].as_i64().unwrap_or(0) as i32, dy: o["y"].as_i64().unwrap_or(0) as i32, ox: f.0, oy: f.1 }); }
        for q in b["millwright-parameters"].as_array().into_iter().flatten() { let mut q = q.clone(); if let Some(i) = q["what"]["Item"].as_str().and_then(|n| p.find_item(n)) { q["what"] = json!({ "Item": i }); } if let Ok(q) = serde_json::from_value::<Param>(q) { if !matches!(q.what, Asked::Virt(v) if v as usize >= crate::circuits::VIRTUAL.len()) { d.params.push(q); } } }
        Some(d)
    }
}

/// The number the real game gives a wire's end: red and green in, red and green out, then copper left and right.
fn connector(t: &crate::circuits::Tie, k: u8) -> u64 { match t.hue { Hue::Red => 1 + 2 * k as u64, Hue::Green => 2 + 2 * k as u64, Hue::Copper => 5 + k as u64 } }
/// The wires within a print as the real game lists them: a part and its connector, twice.
fn wires_out(p: &Protos, parts: &[Ghost]) -> Vec<[u64; 4]> {
    let mut at = std::collections::BTreeMap::new();
    for (k, g) in parts.iter().enumerate() { if p.ents[g.p as usize].kind != Kind::Rail { for t in cover(p, g) { at.insert(t, k as u64 + 1); } } }
    let mut out = std::collections::BTreeSet::new();
    for (k, g) in parts.iter().enumerate() { for t in &g.ties { if let Some(o) = at.get(&(t.x, t.y)).filter(|_| !t.fixed) { let (a, b) = ((k as u64 + 1, connector(t, t.from)), (*o, connector(t, t.into))); let (a, b) = (a.min(b), a.max(b)); out.insert([a.0, a.1, b.0, b.1]); } } }
    out.into_iter().collect()
}
/// Read them back. Returns whether there were any between poles.
fn wires_in(p: &Protos, parts: &mut [Ghost], number: &[Option<u64>], v: &Value) -> bool {
    let mut copper = false;
    let find: std::collections::BTreeMap<u64, usize> = number.iter().enumerate().filter_map(|(k, n)| Some(((*n)?, k))).collect();
    for w in v.as_array().into_iter().flatten() {
        let n: Vec<u64> = w.as_array().into_iter().flatten().filter_map(|n| n.as_u64()).collect();
        let [a, i, b, j] = n[..] else { continue };
        let (Some(&a), Some(&b)) = (find.get(&a), find.get(&b)) else { continue };
        let end = |n: u64| match n { 1 => Some((Hue::Red, 0)), 2 => Some((Hue::Green, 0)), 3 => Some((Hue::Red, 1)), 4 => Some((Hue::Green, 1)), 5 => Some((Hue::Copper, 0)), 6 => Some((Hue::Copper, 1)), _ => None };
        let (Some((h, from)), Some((k, into))) = (end(i), end(j)) else { continue };
        if h != k || (a, from) == (b, into) { continue; }
        let pole = |k: usize| p.ents[parts[k].p as usize].kind == Kind::Pole;
        copper |= h == Hue::Copper && pole(a) && pole(b);
        for (a, b, from, into) in [(a, b, from, into), (b, a, into, from)] { let (x, y) = (parts[b].x, parts[b].y); parts[a].ties.push(crate::circuits::Tie { hue: h, from, into, x, y, fixed: false }); }
    }
    for g in parts.iter_mut() { g.ties.sort_by_key(|t| (t.hue, t.from, t.into, t.y, t.x)); g.ties.dedup(); }
    copper
}

/// Version 2.0.76 in the way the real game packs it.
const VERSION: u64 = 2 << 48 | 76 << 16;
/// The real game names some floors by how they lie.
fn floor_name(n: &str) -> &str { match n { "stone-brick" => "stone-path", "hazard-concrete" => "hazard-concrete-left", "refined-hazard-concrete" => "refined-hazard-concrete-left", n => n } }
fn tile_item(p: &Protos, n: &str) -> Option<Id> { p.find_item(match n { "stone-path" => "stone-brick", "hazard-concrete-left" | "hazard-concrete-right" => "hazard-concrete", "refined-hazard-concrete-left" | "refined-hazard-concrete-right" => "refined-hazard-concrete", n => n }).filter(|i| { let k = &p.items[*i as usize]; k.floor > 0 || k.fills }) }

const CODE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
pub fn pack(v: &Value) -> String {
    let z = miniz_oxide::deflate::compress_to_vec_zlib(v.to_string().as_bytes(), 9);
    let mut s = String::from("0");
    for c in z.chunks(3) { let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; for k in 0..4 { s.push(if k <= c.len() { CODE[(n >> (18 - 6 * k) & 63) as usize] as char } else { '=' }); } }
    s
}
pub fn unpack(t: &str) -> Result<Value, String> {
    let t = t.trim();
    let bad = || "This is not a blueprint string".to_string();
    let rest = t.strip_prefix('0').ok_or_else(bad)?;
    let (mut out, mut acc, mut bits) = (vec![], 0u32, 0);
    for b in rest.bytes() { if b == b'=' || b.is_ascii_whitespace() { continue; } let k = CODE.iter().position(|c| *c == b).ok_or_else(bad)? as u32; acc = acc << 6 | k; bits += 6; if bits >= 8 { bits -= 8; out.push((acc >> bits & 255) as u8); acc &= (1 << bits) - 1; } }
    // A string may unfold to a great deal more than it is long: 64 MB is as much as the biggest books need.
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&out, 1 << 26).map_err(|_| bad())?;
    serde_json::from_slice(&raw).map_err(|_| bad())
}
