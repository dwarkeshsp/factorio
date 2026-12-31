//! What the player and chests ask the logistic robots for: requests in groups, the player's trash slots, and the windows for both.
//! The player goes by the number 0 where a chest goes by its own: nothing that stands has that number. Vehicles have the bit `CAR` set.
use crate::gfx::*;
use crate::hud::short;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::vehicles::{Make, CAR};
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The player, among those who ask.
pub const ME: u32 = 0;
/// Slots for what robots are to take away.
pub const TRASH: usize = 30;

/// One request: robots bring the item while there are fewer than `min`, and what is over `max` is to be taken away.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub struct Ask { pub item: Id, pub min: u32, #[serde(default)] pub max: Option<u32> }
/// Requests that are switched on and off together. All groups of one name hold the same, wherever they are.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Section { pub name: String, pub on: bool, pub asks: Vec<Ask>, /** All its numbers are multiplied by this, in thousandths. */ #[serde(default = "once")] pub times: i32 }
impl Section { pub fn new() -> Section { Section { name: String::new(), on: true, asks: vec![], times: 1000 } } }
/// The multiplier of a group nobody has changed.
pub fn once() -> i32 { 1000 }
/// A multiplier as it is shown and typed.
pub fn times_text(n: i32) -> String { let t = format!("{}{}.{:03}", if n < 0 { "-" } else { "" }, n.abs() / 1000, n.abs() % 1000); t.trim_end_matches('0').trim_end_matches('.').into() }

/// The logistics of the player, or of a tank or spidertron.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Logi { pub on: bool, /** Whatever is not asked for goes to the trash too. */ pub rid: bool, pub sections: Vec<Section>, pub trash: Vec<Stack> }
impl Default for Logi { fn default() -> Logi { Logi { on: true, rid: false, sections: vec![Section::new()], trash: vec![Stack::default(); TRASH] } } }

/// Several lists of requests as one: for each item the least and the most wanted.
fn together<'a>(l: impl Iterator<Item = &'a Section>) -> Vec<Ask> {
    let mut m: BTreeMap<Id, (i64, Option<i64>)> = BTreeMap::new();
    for s in l.filter(|s| s.on) { for a in &s.asks {
        let by = |n: u32| n as i64 * s.times as i64 / 1000;
        let (min, max) = (by(a.min), a.max.map(by));
        m.entry(a.item).and_modify(|k| { k.0 += min; k.1 = match (k.1, max) { (Some(x), Some(y)) => Some(x + y), _ => None }; }).or_insert((min, max));
    } }
    // A group that counts below zero takes from what the others ask for.
    let n = |n: i64| n.clamp(0, u32::MAX as i64) as u32;
    m.into_iter().map(|(item, (min, max))| Ask { item, min: n(min), max: max.map(|k| n(k.max(min))) }).collect()
}
impl Setup {
    /// The requests set on a chest, groups and all, group by group. The first has no name.
    pub fn sections(&self) -> Vec<Section> {
        let first = Section { times: 1000, name: String::new(), on: true, asks: self.asks.iter().map(|a| Ask { item: a.0, min: a.1, max: self.caps.iter().find(|c| c.0 == a.0).map(|c| c.1) }).collect() };
        [first].into_iter().chain(self.groups.iter().cloned()).collect()
    }
    pub fn set_sections(&mut self, mut l: Vec<Section>) {
        if l.is_empty() { l.push(Section::new()); }
        let first = l.remove(0);
        self.asks = first.asks.iter().map(|a| (a.item, a.min)).collect();
        self.caps = first.asks.iter().filter_map(|a| a.max.map(|m| (a.item, m))).collect();
        self.groups = l;
    }
    /// What a chest asks for in all.
    pub fn wanted(&self) -> Vec<Ask> {
        if let Some(t) = self.told.as_ref().filter(|t| !t.asks.is_empty()) {
            let wires = Section { asks: t.asks.iter().map(|a| Ask { item: a.0, min: a.1, max: None }).collect(), ..Section::new() };
            return together(self.sections().iter().chain([&wires]));
        }
        if self.groups.is_empty() && self.caps.is_empty() { let mut v: Vec<Ask> = vec![]; for (i, n) in &self.asks { match v.iter_mut().find(|a| a.item == *i) { Some(a) => a.min += n, None => v.push(Ask { item: *i, min: *n, max: None }) } } return v; }
        together(self.sections().iter())
    }
    pub fn asks_any(&self) -> bool { !self.asks.is_empty() || self.told.as_ref().map_or(false, |t| !t.asks.is_empty()) || self.groups.iter().any(|s| s.on && !s.asks.is_empty()) }
}
impl Logi {
    pub fn wanted(&self) -> Vec<Ask> { together(self.sections.iter()) }
}

impl Game {
    /// May the player ask robots for things yet?
    pub fn has_logistics(&self) -> bool { self.p.techs.iter().position(|t| t.id == "logistic-robotics").map_or(false, |t| self.s.research.done[t]) }
    /// The logistics of the player or of a vehicle.
    pub fn logi(&self, who: u32) -> Option<&Logi> { if who == ME { Some(&self.s.player.logi) } else { self.car(who ^ CAR).map(|c| &c.logi) } }
    pub fn logi_mut(&mut self, who: u32) -> Option<&mut Logi> { if who == ME { Some(&mut self.s.player.logi) } else { self.car_mut(who ^ CAR).map(|c| &mut c.logi) } }
    /// Tanks and spidertrons ask for things too, once the logistic system is known.
    pub fn cars_ask(&self) -> bool { self.p.techs.iter().position(|t| t.id == "logistic-system").map_or(false, |t| self.s.research.done[t]) }
    /// Everybody on the move whom logistic robots serve.
    pub fn rovers(&self) -> Vec<u32> {
        let cars = self.cars_ask();
        self.has_logistics().then_some(ME).into_iter().chain(self.s.garage.cars.iter().filter(|c| cars && self.make(c.item) != Some(Make::Car)).map(|c| c.id | CAR)).collect()
    }
    /// How many of an item they have already.
    pub fn rover_has(&self, who: u32, i: Id) -> u32 { if who == ME { self.carried(i) } else { self.car(who ^ CAR).map_or(0, |c| c.count(i) + c.guns.iter().map(|g| &g.ammo).chain(&c.fuel).filter(|s| s.n > 0 && s.item == i).map(|s| s.n).sum::<u32>()) } }
    pub fn rover_room(&self, who: u32, i: Id) -> u32 { if who == ME { self.space_for(i) } else { self.car(who ^ CAR).map_or(0, |c| c.space(&self.p, i)) } }
    pub fn rover_add(&mut self, who: u32, s: Stack) -> u32 { let p = self.p.clone(); if who == ME { self.s.player.stow(&p, s) } else { self.car_mut(who ^ CAR).map_or(0, |c| { let n = c.open(); c.stow_in(&p, s, n) }) } }
    /// How many of an item the player has at hand: carried, worn, or loaded.
    pub fn carried(&self, i: Id) -> u32 { let pl = &self.s.player; pl.inv.iter().chain([&pl.hand, &pl.armor]).chain(&pl.guns).chain(&pl.ammo).filter(|s| s.n > 0 && s.item == i).map(|s| s.n).sum() }
    /// How many more of an item fit in the inventory.
    pub fn space_for(&self, i: Id) -> u32 { let cap = self.p.stack(i); let free = self.s.player.inv.iter().filter(|s| s.n == 0).count().saturating_sub((self.s.player.hand.n > 0 && self.s.player.kept.is_some()) as usize) as u32; free * cap + self.s.player.inv.iter().filter(|s| s.n > 0 && s.item == i).map(|s| cap.saturating_sub(s.n)).sum::<u32>() }
    /// Move something to the trash slots. Returns how much went.
    pub fn to_trash(&mut self, more: Stack) -> u32 { self.trash_of(ME, more) }
    fn trash_of(&mut self, who: u32, more: Stack) -> u32 {
        let Stack { item: i, n, .. } = more;
        let cap = self.p.stack(i);
        let mut left = n;
        let Some(l) = self.logi_mut(who) else { return 0 };
        for pass in 0..2 { for s in &mut l.trash { if left > 0 && ((pass == 0 && s.n > 0 && s.item == i && s.n < cap) || (pass == 1 && s.n == 0)) { let k = left.min(cap - s.n); s.pour(more, k); left -= k; } } }
        n - left
    }
    /// What the player has too much of goes to the trash slots, for robots to take away.
    pub fn trash_tick(&mut self) {
        if self.s.world.tick % 10 != 5 { return; }
        for who in self.rovers() { if who != ME { self.trash_car(who); } }
        if !self.s.player.logi.on || !self.has_logistics() { return; }
        let l = &self.s.player.logi;
        if !l.rid && !l.sections.iter().any(|s| s.on && s.asks.iter().any(|a| a.max.is_some())) { return; }
        let want = l.wanted();
        let mut sum: BTreeMap<Id, u32> = BTreeMap::new();
        for s in &self.s.player.inv { if s.n > 0 { *sum.entry(s.item).or_insert(0) += s.n; } }
        for (i, n) in sum {
            let most = match want.iter().find(|a| a.item == i) { Some(a) => match a.max { Some(m) => m, None => continue }, None if self.s.player.logi.rid => 0, None => continue };
            let over = (n + self.s.player.hand.get().filter(|h| *h == i).map_or(0, |_| self.s.player.hand.n)).saturating_sub(most).min(n);
            if over > 0 { let got = self.s.player.draw(i, over); let k = self.to_trash(got); if k < got.n { let p = self.p.clone(); self.s.player.stow(&p, got.some(got.n - k)); } }
        }
    }

    /// The same for a tank or a spidertron: only its trunk is looked through.
    fn trash_car(&mut self, who: u32) {
        let c = self.car(who ^ CAR).unwrap();
        if !c.logi.on || (!c.logi.rid && !c.logi.sections.iter().any(|s| s.on && s.asks.iter().any(|a| a.max.is_some()))) { return; }
        let want = c.logi.wanted();
        let mut sum: BTreeMap<Id, u32> = BTreeMap::new();
        for s in &c.trunk { if s.n > 0 { *sum.entry(s.item).or_insert(0) += s.n; } }
        let rid = c.logi.rid;
        for (i, n) in sum {
            let most = match want.iter().find(|a| a.item == i) { Some(a) => match a.max { Some(m) => m, None => continue }, None if rid => 0, None => continue };
            let over = self.rover_has(who, i).saturating_sub(most).min(n);
            if over > 0 { let got = self.car_mut(who ^ CAR).unwrap().draw(i, over); let k = self.trash_of(who, got); if k < got.n { self.rover_add(who, got.some(got.n - k)); } }
        }
    }

    // ---- groups ----

    /// The requests of a chest or of the player, group by group.
    pub fn sections(&self, who: u32) -> Vec<Section> { if let Some(l) = self.logi(who).filter(|_| who == ME || who & CAR != 0) { l.sections.clone() } else { self.s.world.get(who).map_or(vec![], |e| e.setup.sections()) } }
    /// Change them. Groups of the same name elsewhere follow.
    pub fn edit_sections(&mut self, who: u32, f: impl FnOnce(&mut Vec<Section>)) {
        let was = self.sections(who);
        let mut now = was.clone();
        f(&mut now);
        let changed: Vec<Section> = now.iter().filter(|s| !s.name.is_empty() && !was.contains(s)).cloned().collect();
        if who == ME || who & CAR != 0 { if let Some(l) = self.logi_mut(who) { l.sections = now; } } else { self.adjust(who, |s| s.set_sections(now)); }
        for c in changed { self.sync(&c); }
    }
    pub fn sync(&mut self, c: &Section) {
        self.constants_follow(&c.name, &c.asks);
        for s in self.s.garage.cars.iter_mut().flat_map(|c| &mut c.logi.sections).chain(&mut self.s.player.logi.sections) { if s.name == c.name { s.asks = c.asks.clone(); } }
        let ids: Vec<u32> = self.s.world.iter().filter(|e| e.setup.groups.iter().any(|s| s.name == c.name)).map(|e| e.id).collect();
        for id in ids { for s in &mut self.s.world.get_mut(id).unwrap().setup.groups { if s.name == c.name { s.asks = c.asks.clone(); } } }
    }
    /// Every named group in use, with what it holds.
    pub fn groups(&self) -> BTreeMap<String, Vec<Ask>> {
        let all = self.s.player.logi.sections.iter().chain(self.s.garage.cars.iter().flat_map(|c| &c.logi.sections)).chain(self.s.world.iter().flat_map(|e| &e.setup.groups));
        let mut m = BTreeMap::new();
        for s in all { if !s.name.is_empty() { m.entry(s.name.clone()).or_insert_with(|| s.asks.clone()); } }
        for (n, l) in self.constant_groups() { m.entry(n).or_insert(l); }
        m
    }
    /// Settings that arrive with a blueprint use the groups of this game where the names are known here.
    pub fn adopt_groups(&self, s: &mut Setup) { self.adopt_constants(s); if s.groups.is_empty() { return; } let known = self.groups(); for g in &mut s.groups { if let Some(a) = known.get(&g.name) { g.asks = a.clone(); } } }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Own { /** A page of the character window. */ Page(u8), /** A trash slot. */ Trash(usize), Logistics, RidAll, /** Groups: switch, remove, add, list the known names, and take one of them. */ Switch(usize), Drop(usize), Add, Names(usize), Known(usize), /** No upper limit. */ NoMax }

fn label(v: &mut Vec<Elem>, x: i32, y: i32, t: impl Into<String>) { v.push(Elem::Label { x, y, size: 12, bold: false, text: t.into(), c: SOFT }); }

impl Ui {
    /// Who the open window's requests belong to.
    pub fn asker(&self) -> Option<u32> { match self.open { Open::Entity(id) => Some(id), Open::Character if self.more.page == 1 => Some(ME), Open::Car(id) if self.more.car_page == Some(id) => Some(id | CAR), _ => None } }
    fn owned(&self, g: &Game, who: u32, i: Id) -> u32 { if who == ME || who & CAR != 0 { g.rover_has(who, i) } else { g.s.world.get(who).map_or(0, |e| e.slots.iter().filter(|s| s.n > 0 && s.item == i).map(|s| s.n).sum()) } }

    /// The right half of the character window: crafting, logistics, or what the character can do.
    pub fn person(&self, g: &Game, x: i32, y: i32, full: bool, v: &mut Vec<Elem>) {
        match self.more.page { 1 => self.own_logistics(g, ME, x, y, v), 2 => self.abilities(g, x, y, v), _ => self.crafting(g, x, y, full, v) }
        for (k, (page, t)) in [(1u8, "Logistics"), (2, "Info"), (0, "Crafting")].into_iter().enumerate() { v.push(Elem::Tab { r: R::new(x + 152 + k as i32 * 82, y + 4, 80, 24), text: t.into(), act: Act::Own(Own::Page(page)), on: self.more.page == page }); }
    }
    pub fn own_logistics(&self, g: &Game, who: u32, x: i32, y: i32, v: &mut Vec<Elem>) {
        let Some(l) = g.logi(who) else { return };
        let me = who == ME;
        panel(v, R::new(x, y, 432, 440), &if me { "Logistics".into() } else { g.car(who ^ CAR).map_or(String::new(), |c| g.car_name(c)) });
        if !me && !g.cars_ask() { for (k, t) in ["Once Logistic system is researched, robots bring what you ask for", "here while it stands in a roboport's orange area."].iter().enumerate() { label(v, x + 14, y + 46 + k as i32 * 18, *t); } return; }
        if me && !g.has_logistics() { for (k, t) in ["Once Logistic robotics is researched, robots bring you what you ask", "for here while you are in a roboport's orange area."].iter().enumerate() { label(v, x + 14, y + 46 + k as i32 * 18, *t); } return; }
        v.push(Elem::Tab { r: R::new(x + 11, y + 40, 202, 26), text: format!("{}: {}", if me { "Personal logistics" } else { "Logistics" }, if l.on { "on" } else { "off" }), act: Act::Own(Own::Logistics), on: l.on });
        v.push(Elem::Tab { r: R::new(x + 218, y + 40, 202, 26), text: format!("Trash the rest: {}", if l.rid { "on" } else { "off" }), act: Act::Own(Own::RidAll), on: l.rid });
        let clip = R::new(x + 1, y + 72, 430, 218);
        v.push(Elem::Clip(Some(clip)));
        self.groups_list(g, who, x, clip.y - self.rows[0] * 41, v);
        v.push(Elem::Clip(None));
        let net = g.rover_net(who);
        label(v, x + 14, y + 294, if net.is_none() { "Trash.  No roboport's orange area here: robots won't come" } else { "Trash: robots take this away" });
        for (i, s) in l.trash.iter().enumerate() { v.push(Elem::Slot { r: R::new(x + 11 + i as i32 % 10 * (S + 1), y + 312 + i as i32 / 10 * (S + 1), S, S), item: s.get(), n: s.n, act: Act::Own(Own::Trash(i)), dim: false, mark: false }); }
        self.names(g, x, y + 100, v);
    }
    /// How tall the list of the asker's groups is.
    pub fn groups_tall(&self, g: &Game, who: u32) -> i32 { let mut v = vec![]; self.groups_list(g, who, 0, 0, &mut v) }
    /// Scroll it.
    pub fn move_groups(&mut self, g: &Game, by: i32) { let Some(who) = self.asker() else { return }; let most = ((self.groups_tall(g, who) - 218 + 40) / 41).max(0); self.rows[0] = (self.rows[0] + by).clamp(0, most); }

    /// All groups of requests, one below the other, with the line that changes the chosen request, and a button for one more. Returns how tall it is.
    pub fn groups_list(&self, g: &Game, who: u32, x: i32, y: i32, v: &mut Vec<Elem>) -> i32 {
        let mut ly = y;
        let list = g.sections(who);
        for (k, s) in list.iter().enumerate() {
            // A chest's first group is its own: it has no name and is always on.
            if who == ME || who & CAR != 0 || k > 0 {
                let on = self.field == Some(Field::Group(k));
                v.push(Elem::Field { r: R::new(x + 11, ly, 142, 24), text: if on { self.search.clone() } else { s.name.clone() }, hint: "Name this group", field: Field::Group(k), on, all: self.all });
                let on = self.field == Some(Field::Times(k));
                label(v, x + 157, ly + 4, "×"); v.push(Elem::Field { r: R::new(x + 167, ly, 40, 24), text: if on { self.search.clone() } else { times_text(s.times) }, hint: "1", field: Field::Times(k), on, all: self.all });
                v.push(Elem::Button { r: R::new(x + 211, ly, 64, 24), text: "Groups".into(), act: Act::Own(Own::Names(k)), on: true });
                v.push(Elem::Tab { r: R::new(x + 279, ly, 64, 24), text: if s.on { "On" } else { "Off" }.into(), act: Act::Own(Own::Switch(k)), on: s.on });
                v.push(Elem::Button { r: R::new(x + 347, ly, 73, 24), text: "Remove".into(), act: Act::Own(Own::Drop(k)), on: true });
                ly += 28;
            }
            // One empty slot is always there for the next request.
            let n = ((s.asks.len() as i32 + 1 + 9) / 10 * 10).min(40);
            for i in 0..n { let a = s.asks.get(i as usize); v.push(Elem::Slot { r: R::new(x + 11 + i % 10 * (S + 1), ly + i / 10 * (S + 1), S, S), item: a.map(|a| a.item), n: a.map_or(0, |a| a.min), act: Act::Ask(k, i as usize), dim: !s.on, mark: a.is_some() && self.asking == Some(i as usize) && self.more.section == k }); }
            ly += n / 10 * (S + 1) + 6;
            if self.more.section == k { if let Some(a) = self.asking.and_then(|i| s.asks.get(i)) { ly = self.one_ask(g, who, a, x, ly, v); } }
        }
        if let Some(t) = g.s.world.get(who).and_then(|e| e.setup.told.as_ref()).filter(|t| !t.asks.is_empty()) {
            label(v, x + 12, ly, "Asked for by the wires as well"); ly += 20;
            for (i, a) in t.asks.iter().take(20).enumerate() { let i = i as i32; v.push(Elem::Slot { r: R::new(x + 11 + i % 10 * (S + 1), ly + i / 10 * (S + 1), S, S), item: Some(a.0), n: a.1, act: Act::Panel, dim: false, mark: false }); }
            ly += (t.asks.len().min(20) as i32 + 9) / 10 * (S + 1) + 6;
        } else if list.iter().all(|s| s.asks.is_empty()) { label(v, x + 12, ly, "Click a slot to choose what robots bring here"); ly += 20; }
        else if self.asking.is_none() { label(v, x + 12, ly, "Click a request to change it.  Right-click: take it off"); ly += 20; }
        v.push(Elem::Button { r: R::new(x + 11, ly, 120, 24), text: "Add a group".into(), act: Act::Own(Own::Add), on: true });
        ly + 30 - y
    }
    /// The line for one request: how many at least, and how many at most.
    fn one_ask(&self, g: &Game, who: u32, a: &Ask, x: i32, y: i32, v: &mut Vec<Elem>) -> i32 {
        let on = |f: Field| self.field == Some(f);
        label(v, x + 12, y, format!("{}: has {}", g.p.items[a.item as usize].name, short(self.owned(g, who, a.item) as u64)));
        let ly = y + 20;
        label(v, x + 12, ly + 5, "At least");
        v.push(Elem::Button { r: R::new(x + 66, ly, 26, 26), text: "-".into(), act: Act::AskMore(-1), on: true });
        v.push(Elem::Field { r: R::new(x + 95, ly, 62, 26), text: if on(Field::Amount) { self.search.clone() } else { a.min.to_string() }, hint: "0", field: Field::Amount, on: on(Field::Amount), all: self.all });
        v.push(Elem::Button { r: R::new(x + 160, ly, 26, 26), text: "+".into(), act: Act::AskMore(1), on: true });
        label(v, x + 200, ly + 5, "At most");
        v.push(Elem::Field { r: R::new(x + 254, ly, 72, 26), text: if on(Field::Most) { self.search.clone() } else { a.max.map_or(String::new(), |m| m.to_string()) }, hint: "any", field: Field::Most, on: on(Field::Most), all: self.all });
        v.push(Elem::Button { r: R::new(x + 332, ly, 88, 26), text: "No limit".into(), act: Act::Own(Own::NoMax), on: a.max.is_some() });
        ly + 34
    }
    /// The names of all groups, when asked for.
    pub fn names(&self, g: &Game, x: i32, y: i32, v: &mut Vec<Elem>) {
        if self.more.names.is_none() { return; }
        let l = g.groups();
        let n = l.len().min(10).max(1) as i32;
        let r = R::new(x + 211, y, 210, n * 26 + 8);
        v.push(Elem::Area { r, act: Act::Panel }); v.push(Elem::Box { r, c: rgb(0x12161a) }); v.push(Elem::Box { r: R::new(r.x + 1, r.y + 1, r.w - 2, r.h - 2), c: rgb(0x262c33) });
        if l.is_empty() { label(v, r.x + 8, r.y + 8, "No group has a name yet"); }
        for (k, t) in l.keys().take(10).enumerate() { v.push(Elem::Tab { r: R::new(r.x + 4, r.y + 4 + k as i32 * 26, r.w - 8, 24), text: t.clone(), act: Act::Own(Own::Known(k)), on: false }); }
    }

    /// What the character can do, and how far.
    fn abilities(&self, g: &Game, x: i32, y: i32, v: &mut Vec<Elem>) {
        panel(v, R::new(x, y, 432, 440), "Character");
        let (p, pl, c) = (&*g.p, &g.s.player, &g.p.character);
        let tenth = |n: i64| format!("{}.{}", n / 10, n % 10);
        let (now, most) = g.player_health();
        let mut rows = vec![("Health".to_string(), format!("{} of {}", now / 1000, most / 1000)), ("Walks".into(), format!("{} tiles a second", tenth(c.walk as i64 * 600 / T as i64))), ("Reaches".into(), format!("{} tiles, and ore {} tiles", c.reach, tenth(c.resource_reach_x10 as i64))),
            ("Mining speed".into(), format!("{}%", pl.mining_pct)), ("Crafting speed".into(), "100%".into()), ("Inventory".into(), format!("{} slots", pl.inv.len())), ("Robots carry".into(), format!("{}, flying {}% faster", g.robot_cargo(), g.s.robots.speed_pct)),
            ("Inserters carry".into(), format!("{}, bulk inserters {}", 1 + g.s.research.hand, 1 + g.s.research.bulk_hand)), ("Drills give".into(), format!("{}% more", g.s.research.drill_productivity_pct)), ("Labs work".into(), format!("{}% faster", g.s.research.lab_speed_pct - 100))];
        if let Some(a) = pl.armor.get() { rows.push(("Armor".into(), p.items[a as usize].name.clone())); }
        for (k, (a, b)) in rows.into_iter().enumerate() { let yy = y + 46 + k as i32 * 22; label(v, x + 14, yy, a); v.push(Elem::Label { x: x + 140, y: yy, size: 12, bold: true, text: b, c: TEXT }); }
        if let Some(a) = pl.armor.get().and_then(|i| p.combat.armor_of[i as usize]) {
            let mut yy = y + 46 + 11 * 22 + 8;
            for (k, n) in ["Physical", "Explosion", "Acid", "Fire", "Laser", "Impact", "Electric", "Poison"].iter().enumerate() { let (flat, pct) = a.0[k]; if flat + pct == 0 { continue; } let cx = x + 14 + (k as i32 % 2) * 200; label(v, cx, yy + k as i32 / 2 * 20, format!("{n}: {} less, then {pct}% less", flat / 1000)); }
            yy += 80; let _ = yy;
        }
    }

    // ---- clicks ----

    pub fn own_press(&mut self, g: &mut Game, o: Own, right: bool) {
        let who = self.asker();
        match o {
            Own::Page(k) => { self.more.page = k; self.asking = None; self.field = None; self.rows = [0; 3]; self.more.names = None; self.search.clear(); }
            Own::Logistics => if let Some(l) = who.and_then(|w| g.logi_mut(w)) { l.on = !l.on; },
            Own::RidAll => if let Some(l) = who.and_then(|w| g.logi_mut(w)) { l.rid = !l.rid; },
            Own::Trash(i) => if let Some(w) = who { self.trash_click(g, w, i, right) },
            Own::NoMax => if let (Some(w), Some(k)) = (who, self.asking) { let n = self.more.section; g.edit_sections(w, |l| if let Some(a) = l.get_mut(n).and_then(|s| s.asks.get_mut(k)) { a.max = None; }); self.field = None; },
            Own::Switch(k) => if let Some(w) = who { g.edit_sections(w, |l| if let Some(s) = l.get_mut(k) { s.on = !s.on; }); },
            Own::Drop(k) => if let Some(w) = who { g.edit_sections(w, |l| { if k < l.len() { l.remove(k); } if l.is_empty() { l.push(Section::new()); } }); self.asking = None; self.more.section = 0; },
            Own::Add => if let Some(w) = who { if g.sections(w).len() >= 20 { g.say("There is room for 20 groups"); return; } g.edit_sections(w, |l| l.push(Section::new())); self.move_groups(g, 99); },
            Own::Names(k) => self.more.names = if self.more.names == Some(k) { None } else { Some(k) },
            Own::Known(i) => if let (Some(w), Some(k), Some((name, asks))) = (who, self.more.names.take(), g.groups().into_iter().nth(i)) { g.edit_sections(w, |l| if let Some(s) = l.get_mut(k) { s.name = name; s.asks = asks; }); self.asking = None; },
        }
    }
    /// Shift or Ctrl on a stack of the inventory while the page with the trash slots is open: it goes there. False if this is about something else.
    pub fn trash_in(&mut self, g: &mut Game, i: usize, right: bool) -> bool {
        let Some(who) = self.asker().filter(|w| *w == ME || *w & CAR != 0) else { return false };
        let s = g.s.player.inv.get(i).copied().unwrap_or_default();
        if !(self.shift || self.ctrl) || s.n == 0 || g.p.paper(s.item).is_some() || g.logi(who).map_or(true, |l| l.trash.is_empty()) { return false; }
        if who != ME && !g.car_in_reach(who ^ CAR) { g.say("Too far away to reach"); return true; }
        let n = if self.ctrl { g.s.player.count(s.item) } else { s.n };
        let mut had = g.s.player.draw(s.item, if right { (n + 1) / 2 } else { n });
        let (p, all) = (g.p.clone(), had.n);
        let cap = p.stack(s.item);
        let l = &mut g.logi_mut(who).unwrap().trash;
        for empty in [false, true] { for t in l.iter_mut().filter(|t| if empty { t.n == 0 } else { t.n > 0 && t.item == s.item && t.n < cap }) { let k = had.n.min(cap - t.n); if k > 0 { t.pour(had, k); had.n -= k; } } }
        if had.n > 0 { g.s.player.stow(&p, had); }
        if had.n == all { g.say("The trash slots are full"); }
        true
    }
    fn trash_click(&mut self, g: &mut Game, who: u32, i: usize, right: bool) {
        let p = g.p.clone();
        if who != ME && !g.car_in_reach(who ^ CAR) { g.say("Too far away to reach"); return; }
        let h = g.s.player.hand;
        let Some(mut t) = g.logi(who).map(|l| l.trash.clone()) else { return };
        let Some(s) = t.get(i).copied() else { return };
        let half = |n: u32| if right { (n + 1) / 2 } else { n };
        if self.shift || self.ctrl {
            for (j, t) in t.iter_mut().enumerate() { if s.n > 0 && t.n > 0 && (j == i || (self.ctrl && t.item == s.item)) { t.n -= g.s.player.stow(&p, t.some(half(t.n))); } }
        } else if h.n == 0 {
            if s.n > 0 { let k = half(s.n); t[i].n -= k; g.s.player.hand = s.some(k); g.s.player.tool = crate::plans::Tool::None; }
        } else if s.n == 0 || s.item == h.item { let k = (if right { 1 } else { h.n }).min(p.stack(h.item).saturating_sub(s.n)); t[i].pour(h, k); g.s.player.hand.n -= k; }
        else if !right { t[i] = h; g.s.player.hand = s; }
        g.logi_mut(who).unwrap().trash = t;
    }

    /// Clicks on a request.
    pub fn ask_click(&mut self, g: &mut Game, k: usize, i: usize, right: bool) {
        let Some(who) = self.asker() else { return };
        self.more.section = k;
        let now = g.sections(who).get(k).and_then(|s| s.asks.get(i).copied());
        match now {
            Some(_) if right => { g.edit_sections(who, |l| { l[k].asks.remove(i); }); self.asking = None; }
            Some(a) => { self.asking = Some(i); self.field = Some(Field::Amount); self.search = a.min.to_string(); self.all = true; }
            None if right => {}
            None => { let held = g.s.player.hand.get(); self.pick = Some(Pick::Ask); self.search.clear(); if let Some(i) = held { self.ask_for(g, i); } }
        }
    }
    /// Add an item to the group in question, or go to it if it is there.
    pub fn ask_for(&mut self, g: &mut Game, i: Id) {
        self.pick = None;
        let Some(who) = self.asker() else { return };
        let (k, n) = (self.more.section, g.p.stack(i));
        if g.sections(who).get(k).map_or(false, |s| s.asks.len() >= 39 && !s.asks.iter().any(|a| a.item == i)) { g.say("This group is full, with 39 requests: add another group"); return; }
        g.edit_sections(who, |l| if let Some(s) = l.get_mut(k) { if !s.asks.iter().any(|a| a.item == i) && s.asks.len() < 39 { s.asks.push(Ask { item: i, min: n, max: None }); } });
        if let Some(j) = g.sections(who).get(k).and_then(|s| s.asks.iter().position(|a| a.item == i)) { self.ask_click(g, k, j, false); }
    }
    /// The number being typed goes into force as it is typed.
    pub fn typed_amount(&mut self, g: &mut Game) {
        let (Some(who), Some(i)) = (self.asker(), self.asking) else { return };
        let (k, most) = (self.more.section, self.field == Some(Field::Most));
        let n = crate::circuit_view::sum(&self.search, 1).map(|n| n.clamp(0, 999_999) as u32);
        g.edit_sections(who, |l| if let Some(a) = l.get_mut(k).and_then(|s| s.asks.get_mut(i)) { if most { a.max = n; } else { a.min = n.unwrap_or(0); } });
    }
    pub fn ask_more(&mut self, g: &mut Game, by: i32) {
        let (Some(who), Some(i)) = (self.asker(), self.asking) else { return };
        let k = self.more.section;
        let Some(a) = g.sections(who).get(k).and_then(|s| s.asks.get(i).copied()) else { return };
        // By stacks, or one at a time with Shift.
        let step = if self.shift { 1 } else { (g.p.stack(a.item) as i32 / 2).max(1) };
        let to = if self.shift { a.min as i32 + by } else { (a.min as i32 + if by > 0 { step } else { -1 }).div_euclid(step) * step }.max(0) as u32;
        g.edit_sections(who, |l| l[k].asks[i].min = to);
        self.search = to.to_string();
    }
    /// The text box is left: a name that was typed takes effect, and a name already in use brings its requests along.
    pub fn leave_field(&mut self, g: &mut Game) {
        if let (Some(Field::Berth), Open::Entity(id)) = (self.field, self.open) { let n = self.search.trim().to_string(); g.name_berths(id, n); self.search.clear(); }
        if self.field == Some(Field::Exchange) && self.open == Open::World { if let Err(e) = crate::terms::exchanged(&self.search) { g.say(e); } self.search.clear(); }
        if let Some(Field::Circuit(crate::circuit_view::Text::Group(k))) = self.field { self.name_group(g, k); }
        if let (Some(Field::Group(k)), Some(who)) = (self.field, self.asker()) {
            let name = self.search.trim().to_string();
            let known = g.groups().get(&name).cloned();
            g.edit_sections(who, |l| if let Some(s) = l.get_mut(k) { if s.name != name { s.name = name; if let Some(a) = known { s.asks = a; } } });
            self.search.clear();
        }
        if let (Some(Field::Times(k)), Some(who)) = (self.field, self.asker()) {
            let n = crate::circuit_view::sum(&self.search, 1000).map_or(1000, |n| n.clamp(-1_000_000_000, 1_000_000_000) as i32);
            g.edit_sections(who, |l| if let Some(s) = l.get_mut(k) { s.times = n; });
            self.search.clear();
        }
        let was = self.field.take(); self.all = false;
        if let Some(Field::Rail(b)) = was { self.rail_typed(g, b, false); }
    }
}
