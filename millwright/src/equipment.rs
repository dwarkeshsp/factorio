//! Armor and vehicles with a grid for equipment: what is in the grid, its power, and what each piece does for whoever carries it.
//!
//! Items are counted by kind everywhere else, so one armor with things in it is a kind of its own: a few spare kinds that look
//! and are named like the armor stand ready after the real ones (`Item::like`), and `Garage::kept` tells what is in each.
use crate::combat::*;
use crate::proto::*;
use crate::sim::{Game, State};
use crate::weapons::Foe;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// Stand-ins of each kind of armor and vehicle to begin with. More are made whenever fewer than `LOW` are free, so there is no limit.
const SPARE: usize = 16;
const LOW: usize = 8;

/// A piece of equipment in a grid, by its top left cell. `energy` in joules, `shield` in thousandths of a point, `wait` until it can fire again.
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Gear { pub id: Id, pub x: u8, pub y: u8, #[serde(default)] pub energy: i64, #[serde(default)] pub shield: i64, #[serde(default)] pub wait: i64 }
#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Grid { pub w: u8, pub h: u8, pub gear: Vec<Gear>, /** Watts made and asked for in the last tick. */ #[serde(default)] pub flow: (i64, i64) }
/// What an armor or vehicle keeps while it is an item.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Kept { pub grid: Grid, #[serde(default)] pub name: String, #[serde(default)] pub color: u8, /** What it asks robots for. */ #[serde(default)] pub logi: Option<crate::personal::Logi>,
    /// Slots of the trunk kept for one item, the red limit, and whether a spidertron looks for its own targets, if not as usual.
    #[serde(default)] pub only: std::collections::BTreeMap<u16, Id>, #[serde(default)] pub limit: Option<u16>, #[serde(default)] pub auto: Option<[bool; 2]> }
/// Whose grid: the one of the armor that is worn, of an armor or vehicle carried as an item, or of a vehicle standing about.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum GridOf { Suit, Item(Id), Car(u32) }
/// What a grid does for its wearer at the moment.
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Aid { /** Percent more speed. */ pub legs: i64, pub still: bool, pub night: bool }

fn equip(p: &Protos, i: Id) -> &EquipP { p.items[i as usize].equip.as_ref().expect("equipment") }

impl Protos {
    /// The kind of thing an item is, whatever is in it.
    pub fn base_of(&self, i: Id) -> Id { self.items[i as usize].like.unwrap_or(i) }
    /// Stand-ins for single armors and vehicles with things in them, after all the real items.
    pub fn add_loaded(&mut self) {
        for i in 0..self.raw_items {
            if self.items[i].grid.is_some() { self.add_spares(i as Id); }
        }
    }
    /// Another set of stand-ins for one kind.
    pub fn add_spares(&mut self, base: Id) {
        let i = base as usize;
        let had = self.items[self.raw_items..].iter().filter(|t| t.like == Some(base)).count();
        for k in had + 1..=had + SPARE {
            let t = &self.items[i];
            let q = Item { id: format!("{}#{k}", t.id), name: t.name.clone(), icon: t.icon.clone(), tab: t.tab.clone(), fuel_kind: String::new(), burnt: None, equip: None, vehicle: t.vehicle.clone(), like: Some(i as Id), stack: 1, module: None, robot: None, ..*t };
            self.items.push(q);
            self.price.push(self.price[i]); self.order.push(self.order[i]);
            let c = &mut self.combat;
            c.ammo_of.push(None); c.gun_of.push(None); c.armor_of.push(c.armor_of[i]); c.fuel_of.push(0); c.capsule_of.push(None);
        }
    }
}

impl Grid {
    pub fn new(p: &Protos, item: Id) -> Grid { let (w, h) = p.items[item as usize].grid.unwrap_or((0, 0)); Grid { w: w as u8, h: h as u8, gear: vec![], flow: (0, 0) } }
    pub fn at(&self, p: &Protos, x: i32, y: i32) -> Option<usize> { self.gear.iter().position(|g| { let q = equip(p, g.id); x >= g.x as i32 && y >= g.y as i32 && x < g.x as i32 + q.w as i32 && y < g.y as i32 + q.h as i32 }) }
    /// Is there room for a piece with its top left corner here?
    pub fn fits(&self, p: &Protos, item: Id, x: i32, y: i32) -> bool {
        let q = equip(p, item);
        let (w, h) = (q.w as i32, q.h as i32);
        x >= 0 && y >= 0 && x + w <= self.w as i32 && y + h <= self.h as i32 && !(y..y + h).any(|b| (x..x + w).any(|a| self.at(p, a, b).is_some()))
    }
    /// The first free place for a piece, row by row.
    pub fn spot(&self, p: &Protos, item: Id) -> Option<(i32, i32)> { (0..self.h as i32).flat_map(|y| (0..self.w as i32).map(move |x| (x, y))).find(|c| self.fits(p, item, c.0, c.1)) }
    pub fn put(&mut self, item: Id, x: i32, y: i32) { self.gear.push(Gear { id: item, x: x as u8, y: y as u8, ..Default::default() }); self.gear.sort_by_key(|g| (g.y, g.x)); }
    pub fn has(&self, p: &Protos, kind: &str) -> bool { self.gear.iter().any(|g| equip(p, g.id).kind == kind) }
    pub fn of<'a>(&'a self, p: &'a Protos, kind: &'a str) -> impl Iterator<Item = (&'a Gear, &'a EquipP)> { self.gear.iter().map(move |g| (g, equip(p, g.id))).filter(move |x| x.1.kind == kind) }
    /// Shield points left and at most, in thousandths.
    pub fn shield(&self, p: &Protos) -> (i64, i64) { self.of(p, "shield").fold((0, 0), |a, (g, q)| (a.0 + g.shield, a.1 + q.shield * 1000)) }
    /// Joules in the batteries, and how many they hold.
    pub fn charge(&self, p: &Protos) -> (i64, i64) { self.of(p, "battery").fold((0, 0), |a, (g, q)| (a.0 + g.energy, a.1 + q.store_kj * 1000)) }
    /// Shields take harm between them in equal parts. Returns what they could not take.
    pub fn soak(&mut self, p: &Protos, mut d: i64) -> i64 {
        loop {
            let n = self.gear.iter().filter(|g| g.shield > 0 && equip(p, g.id).kind == "shield").count() as i64;
            if n == 0 || d <= 0 { return d.max(0); }
            let part = (d + n - 1) / n;
            for g in self.gear.iter_mut().filter(|g| g.shield > 0) { let k = part.min(g.shield).min(d); g.shield -= k; d -= k; }
        }
    }
    /// One tick of making, storing and using power. Shields are served first, then what fires and what charges robots, then the rest.
    pub fn power(&mut self, p: &Protos, sun: i64, moving: bool, dark: bool, legs_on: bool) -> Aid {
        if self.gear.is_empty() { return Aid::default(); }
        let made: i64 = self.gear.iter().map(|g| { let q = equip(p, g.id); match q.kind.as_str() { "solar" => q.makes_w / 60 * sun / 1000, "reactor" => q.makes_w / 60, _ => 0 } }).sum();
        // Points come back first, out of what the shield has stored.
        for g in self.gear.iter_mut() { let q = equip(p, g.id); if q.kind == "shield" && g.shield < q.shield * 1000 { let k = (q.use_w / 60 * 1000 / q.point_j.max(1)).min(q.shield * 1000 - g.shield).min(g.energy * 1000 / q.point_j.max(1)); g.shield += k; g.energy -= k * q.point_j / 1000; } }
        // What each piece uses up at once.
        let mut aid = Aid::default();
        for g in self.gear.iter_mut() {
            let q = equip(p, g.id);
            let j = q.use_w / 60;
            match q.kind.as_str() {
                "legs" if moving && legs_on => { let k = g.energy.min(j); g.energy -= k; aid.legs += q.walk_pct * k / j.max(1); }
                "belt" => { if g.energy >= j { g.energy -= j; aid.still = true; } }
                "night" if dark => { if g.energy >= j { g.energy -= j; aid.night = true; } }
                _ => {}
            }
        }
        let stored = self.charge(p).0;
        let mut left = made + stored;
        let mut asked = 0;
        let wants = |g: &Gear| { let q = equip(p, g.id); if q.use_w == 0 { 0 } else { (q.store_kj * 1000 - g.energy).clamp(0, q.use_w / 60 + 1) } };
        for tier in [&["shield", "belt", "night"][..], &["laser", "discharge", "roboport", "legs"]] {
            let mine = |g: &Gear| tier.contains(&equip(p, g.id).kind.as_str());
            let want: i64 = self.gear.iter().filter(|g| mine(g)).map(wants).sum();
            asked += want;
            let give = want.min(left);
            if give > 0 { let mut gone = 0; for g in self.gear.iter_mut().filter(|g| mine(g)) { let k = (wants(g) as i128 * give as i128 / want as i128) as i64; g.energy += k; gone += k; } left -= gone; }
        }
        // The rest goes into the batteries, as evenly as they fill.
        let n = self.of(p, "battery").count() as i64;
        if n > 0 { let mut left = left; let mut k = n; let mut order: Vec<usize> = (0..self.gear.len()).filter(|i| equip(p, self.gear[*i].id).kind == "battery").collect(); order.sort_by_key(|i| equip(p, self.gear[*i].id).store_kj); for i in order { let most = equip(p, self.gear[i].id).store_kj * 1000; let e = (left / k).min(most); self.gear[i].energy = e; left -= e; k -= 1; } }
        self.flow = (made * 60, asked * 60);
        aid
    }
}

impl Game {
    // ---- armors and vehicles as items ----

    /// The item that stands for an armor or vehicle with these things in it: the plain one if there is nothing to remember.
    pub fn keep(&mut self, item: Id, k: Kept) -> Id {
        let base = self.p.base_of(item);
        if k.grid.gear.is_empty() && k.name.is_empty() && k.color == 0 && k.logi.is_none() && k.only.is_empty() && k.limit.is_none() && k.auto.is_none() { return base; }
        let p = self.p.clone();
        let free = |g: &Game| (p.raw_items as Id..g.p.items.len() as Id).find(|i| g.p.items[*i as usize].like == Some(base) && !g.s.garage.kept.contains_key(i));
        let i = free(self).unwrap_or_else(|| { self.more_spares(base); free(self).expect("just made") });
        self.s.garage.kept.insert(i, k);
        i
    }
    /// What was in such an item, which is about to be worn or set down.
    pub fn unkeep(&mut self, item: Id) -> Kept { self.s.garage.kept.remove(&item).unwrap_or_else(|| Kept { grid: Grid::new(&self.p, item), ..Default::default() }) }
    fn more_spares(&mut self, base: Id) {
        std::rc::Rc::make_mut(&mut self.p).add_spares(base);
        self.s.garage.more.push(base);
        crate::sim::widen(&self.p, &mut self.s);
    }
    /// See to it that there are always some stand-ins left of each kind in use.
    pub fn stock_spares(&mut self) {
        if self.s.garage.kept.len() < SPARE - LOW { return; }
        let short = |g: &Game| -> Vec<Id> {
            let mut m: std::collections::BTreeMap<Id, usize> = Default::default();
            for i in g.s.garage.kept.keys() { *m.entry(g.p.base_of(*i)).or_insert(0) += 1; }
            m.into_iter().filter(|(b, n)| SPARE * (g.p.items[*b as usize].grid.is_some() as usize + g.s.garage.more.iter().filter(|x| *x == b).count()) - n < LOW).map(|x| x.0).collect()
        };
        if short(self).is_empty() { return; }
        self.sweep_kept();
        for b in short(self) { self.more_spares(b); }
    }
    /// Forget the contents of things that are gone.
    fn sweep_kept(&mut self) {
        let raw = self.p.raw_items as Id;
        let mut seen = std::collections::BTreeSet::new();
        each_item(&mut self.s, &mut |i| if *i >= raw { seen.insert(*i); });
        self.s.garage.kept.retain(|i, _| seen.contains(i));
    }

    // ---- the armor that is worn ----

    /// Put an armor on. Whatever was worn must be off already.
    pub fn put_on(&mut self, item: Id) {
        let k = self.unkeep(item);
        let base = self.p.base_of(item);
        self.s.player.armor = Stack::new(base, 1);
        self.s.garage.suit = k.grid;
        let n = self.s.player.inv.len() + self.p.items[base as usize].inventory;
        self.s.player.inv.resize(n, Stack::default());
    }
    /// Would what is carried still fit without the slots the armor gives, with `more` items to go in?
    pub fn can_undress(&self, more: usize) -> bool { let pl = &self.s.player; pl.armor.n == 0 || pl.inv.iter().filter(|s| s.n == 0).count() >= self.p.items[pl.armor.item as usize].inventory + more }
    /// Take the armor off and return it as an item.
    pub fn undress(&mut self) -> Stack {
        let a = self.s.player.armor;
        if a.n == 0 { return a; }
        let slots = self.p.items[a.item as usize].inventory;
        self.s.player.kept = None;
        self.s.player.sort();
        let n = self.s.player.inv.len().saturating_sub(slots);
        self.s.player.inv.truncate(n);
        self.s.player.armor = Stack::default();
        let grid = std::mem::take(&mut self.s.garage.suit);
        Stack::new(self.keep(a.item, Kept { grid, ..Default::default() }), 1)
    }

    // ---- filling a grid ----

    pub fn grid_of(&self, of: GridOf) -> Option<Grid> {
        match of {
            GridOf::Suit => (self.s.player.armor.n > 0 && self.s.garage.suit.w > 0).then(|| self.s.garage.suit.clone()),
            GridOf::Item(i) => { if self.s.player.count(i) == 0 { return None; } let g = self.s.garage.kept.get(&i).map_or_else(|| Grid::new(&self.p, i), |k| k.grid.clone()); (g.w > 0).then_some(g) }
            GridOf::Car(id) => self.car(id).map(|c| c.grid.clone()).filter(|g| g.w > 0),
        }
    }
    /// Store a changed grid. An armor in the inventory may become another item by it, so whose grid it is now comes back.
    fn set_grid(&mut self, of: GridOf, grid: Grid) -> GridOf {
        match of {
            GridOf::Suit => { self.s.garage.suit = grid; of }
            GridOf::Car(id) => { if let Some(c) = self.car_mut(id) { c.grid = grid; } of }
            GridOf::Item(i) => {
                self.s.player.take(i, 1);
                let mut k = self.unkeep(i);
                k.grid = grid;
                let i = self.keep(i, k);
                let p = self.p.clone();
                self.s.player.add(&p, i, 1);
                GridOf::Item(i)
            }
        }
    }
    /// A click on a cell of a grid: set down the piece in hand, or take one out, into the hand or straight to the inventory.
    pub fn grid_click(&mut self, of: GridOf, x: i32, y: i32, away: bool, all: bool) -> GridOf {
        let p = self.p.clone();
        let Some(mut g) = self.grid_of(of) else { return of };
        if let GridOf::Car(id) = of { if !self.car_in_reach(id) { self.say("Too far away to reach"); return of; } }
        let h = self.s.player.hand;
        if h.n > 0 && !away {
            let Some(q) = p.items[h.item as usize].equip.as_ref() else { self.say("Only equipment goes in there"); return of };
            // The pointer is on the middle of the piece.
            let (gx, gy) = (x - (q.w as i32 - 1) / 2, y - (q.h as i32 - 1) / 2);
            let (gx, gy) = (gx.clamp(0, (g.w as i32 - q.w as i32).max(0)), gy.clamp(0, (g.h as i32 - q.h as i32).max(0)));
            if g.fits(&p, h.item, gx, gy) { g.put(h.item, gx, gy); self.s.player.hand.n -= 1; return self.set_grid(of, g); }
            // On top of one other piece: change places with it, if only one is held.
            let mut there: Vec<usize> = (gy..gy + q.h as i32).flat_map(|b| (gx..gx + q.w as i32).map(move |a| (a, b))).filter_map(|c| g.at(&p, c.0, c.1)).collect();
            there.sort(); there.dedup();
            if there.len() == 1 && h.n == 1 { let old = g.gear.remove(there[0]); if g.fits(&p, h.item, gx, gy) { g.put(h.item, gx, gy); self.s.player.hand = Stack::new(old.id, 1); return self.set_grid(of, g); } }
            self.say(format!("No room for the {} there", p.items[h.item as usize].name.to_lowercase()));
            return of;
        }
        let Some(k) = g.at(&p, x, y) else { return of };
        let id = g.gear[k].id;
        if away {
            let mut k = 0;
            while k < g.gear.len() { if (all && g.gear[k].id == id) || (!all && Some(k) == g.at(&p, x, y)) { if self.s.player.add(&p, id, 1) == 0 { self.say("Inventory is full"); break; } g.gear.remove(k); if !all { break; } } else { k += 1; } }
        } else { g.gear.remove(k); self.s.player.hand = Stack::new(id, 1); }
        self.set_grid(of, g)
    }
    /// Put as many of a piece as fit into a grid, wherever there is room. Returns whose grid it is now and how many went in.
    pub fn grid_fill(&mut self, of: GridOf, item: Id, n: u32) -> (GridOf, u32) {
        let p = self.p.clone();
        let Some(mut g) = self.grid_of(of) else { return (of, 0) };
        if p.items[item as usize].equip.is_none() { self.say("Only equipment goes in there"); return (of, 0); }
        let mut k = 0;
        while k < n { let Some((x, y)) = g.spot(&p, item) else { break }; g.put(item, x, y); k += 1; }
        if k == 0 { self.say(format!("No room for the {}", p.items[item as usize].name.to_lowercase())); return (of, 0); }
        (self.set_grid(of, g), k)
    }

    // ---- at work ----

    /// The worn armor's tick. Vehicles do the same with theirs.
    pub fn suit_tick(&mut self) {
        if self.s.player.armor.n == 0 || self.s.player.down.is_some() { self.s.garage.aid = Aid::default(); return; }
        let (sun, moving) = (daylight(self.s.world.tick), self.s.player.walking);
        let mut g = std::mem::take(&mut self.s.garage.suit);
        self.s.garage.aid = g.power(&self.p, sun, moving, sun < 700, !self.s.garage.legs_off);
        let (x, y) = (self.s.player.x, self.s.player.y);
        self.grid_lasers(&mut g, x, y);
        self.s.garage.suit = g;
    }
    /// Personal lasers shoot at whatever is nearest, each in its own time.
    pub fn grid_lasers(&mut self, g: &mut Grid, x: i32, y: i32) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let (rate, more) = (self.s.combat.laser_rate_pct, self.s.combat.laser_pct);
        for (k, o) in g.gear.iter_mut().enumerate() {
            let q = equip(&p, o.id);
            if o.wait > 0 { o.wait -= if q.kind == "laser" { q.per_minute * (100 + rate) } else { q.per_minute * 100 }; continue; }
            if q.kind != "laser" || o.energy < q.shot_kj * 1000 || (t + k as u64) % 5 != 0 { continue; }
            let Some((_, foe)) = self.nearest_foe(x, y, q.range * T, &|_, _| true) else { return };
            let Some((ax, ay)) = self.foe_at(foe) else { return };
            o.energy -= q.shot_kj * 1000;
            o.wait += 360_000;
            self.s.combat.show(x, y, t, Show::Beam { x: ax, y: ay });
            self.hurt_foe(foe, Harm::Laser, q.damage * 1000 * (100 + more) / 100);
        }
    }
    /// Joules one discharge takes, in thousands.
    const ZAP_KJ: i64 = 2000;
    /// The discharge remote: every charged discharge defense that is carried hurts, stuns and throws back all enemies around.
    pub fn discharge(&mut self) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let of = match self.s.garage.riding { Some(id) if self.car(id).map_or(false, |c| c.grid.has(&p, "discharge")) => GridOf::Car(id), _ => GridOf::Suit };
        let Some(mut g) = self.grid_of(of).filter(|g| g.has(&p, "discharge")) else { self.say("You wear no discharge defense"); return };
        let (x, y) = (self.s.player.x, self.s.player.y);
        let (mut n, mut range, mut harm) = (0, 0, 0);
        for o in g.gear.iter_mut() { let q = equip(&p, o.id); if q.kind == "discharge" && o.wait <= 0 && o.energy >= Self::ZAP_KJ * 1000 { o.energy -= Self::ZAP_KJ * 1000; o.wait = 360_000; n += 1; range = range.max(q.range * T); harm += q.damage * 1000; } }
        self.set_grid(of, g);
        if n == 0 { self.say("The discharge defense is still charging"); return; }
        let harm = harm * (100 + self.bonus_of("discharge_damage_pct")) / 100;
        let near = |ax: i32, ay: i32| isqrt(((ax - x) as i64).pow(2) + ((ay - y) as i64).pow(2));
        let hit: Vec<(u32, i32, i32)> = self.s.combat.units.iter().filter(|u| u.health > 0 && near(u.x, u.y) <= range as i64).map(|u| (u.id, u.x, u.y)).collect();
        for (u, ux, uy) in hit {
            self.s.combat.show(x, y, t, Show::Beam { x: ux, y: uy });
            self.hurt_foe(Foe::Unit(u), Harm::Electric, harm);
            // Thrown back up to four tiles, as far as the way is open, and dazed for a while.
            let d = near(ux, uy).max(1);
            let mut to = (ux, uy);
            for k in 1..=8 { let q = (ux + ((ux - x) as i64 * (k * T / 2) as i64 / d) as i32, uy + ((uy - y) as i64 * (k * T / 2) as i64 / d) as i32); if self.solid(q.0, q.1) { break; } to = q; }
            if let Ok(i) = self.s.combat.units.binary_search_by_key(&u, |u| u.id) { let u = &mut self.s.combat.units[i]; (u.x, u.y) = to; u.stunned = t + 180; u.path.clear(); }
        }
        let ents: Vec<u32> = self.s.combat.nests.iter().chain(&self.s.combat.worms).copied().filter(|i| self.s.world.get(*i).map_or(false, |e| crate::creatures::gap(x, y, (e.x, e.y, e.w, e.h)) <= range)).collect();
        for e in ents { self.hurt_foe(Foe::Ent(e), Harm::Electric, harm); }
        self.s.combat.show(x, y, t, Show::Burst { r: range / 2 });
    }
}

/// Every place in a saved game that names an item somebody could have put there.
pub fn each_item(s: &mut State, f: &mut dyn FnMut(&mut Id)) {
    let mut st = |v: &mut Stack| if v.n > 0 { f(&mut v.item) };
    for e in s.world.ents.iter_mut().flatten() {
        for v in e.slots.iter_mut().chain(&mut e.out).chain(&mut e.mods).chain([&mut e.fuel, &mut e.held]) { st(v); }
        for t in &mut e.tracks { for l in &mut t.lanes { for x in l.iter_mut() { let mut v = Stack::new(x.0, 1); st(&mut v); x.0 = v.item; } } }
    }
    let pl = &mut s.player;
    for v in pl.inv.iter_mut().chain([&mut pl.hand]).chain([&mut pl.f.armor]).chain(&mut pl.f.guns).chain(&mut pl.f.ammo).chain(&mut pl.logi.trash) { st(v); }
    for c in &mut s.combat.corpses { for v in &mut c.items { st(v); } }
    for r in s.robots.list.iter_mut().chain(&mut s.garage.squad) { for v in &mut r.load { st(v); } }
    for c in &mut s.garage.cars { for v in c.trunk.iter_mut().chain(&mut c.logi.trash) { st(v); } }
    for t in &mut s.trains.list { for c in &mut t.cars { for v in &mut c.slots { st(v); } } }
    for i in s.world.ground.values_mut() { f(i); }
}
/// A save made before the rules grew: the stand-ins come after the real items, so they have moved up.
pub fn move_kept(s: &mut State, raw: usize, by: i64) {
    each_item(s, &mut |i| if *i as usize >= raw { *i = (*i as i64 + by) as Id; });
    s.garage.kept = std::mem::take(&mut s.garage.kept).into_iter().map(|(i, k)| ((i as i64 + by) as Id, k)).collect();
}
