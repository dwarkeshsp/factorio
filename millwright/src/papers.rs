//! Blueprints, books and planners as things: they lie in the inventory, in chests and on belts like anything else.
//! Each has an item of its own out of a small supply at the end of the list of items, and the sheet that goes with it has a fixed number,
//! so whatever moves items about need not know of them.
use crate::gfx::*;
use crate::plans::*;
use crate::proto::*;
use crate::sheets::*;
use crate::sim::Game;
use crate::ui::*;
use crate::world::*;

/// Sheets with this number or a higher one lie about as things: the first ones are the things themselves, those further on are in books.
pub const CARRIED: usize = 1 << 22;
pub const INSIDE: usize = CARRIED + (1 << 16);
/// How many of each kind there can be at a time.
pub const EACH: usize = 40;
const NAMES: [(&str, &str); 4] = [("blueprint", "Blueprint"), ("deconstruction-planner", "Deconstruction planner"), ("upgrade-planner", "Upgrade planner"), ("blueprint-book", "Blueprint book")];

/// Which library a sheet belongs to: that of the game, the player's own, or none because it is a thing.
pub fn region(id: usize) -> u8 { if id >= CARRIED { 2 } else if id >= OWN { 1 } else { 0 } }
/// Is the sheet a thing of its own, not one in a book?
pub fn loose(id: usize) -> bool { (CARRIED..INSIDE).contains(&id) }

impl Protos {
    /// The supply of sheets, after everything else.
    pub fn add_papers(&mut self) {
        self.papers = self.items.len();
        for (id, name) in NAMES { let first = self.items.len() as Id; for k in 0..EACH {
            self.items.push(Item { id: format!("{id}#{k}"), name: name.into(), stack: 1, icon: String::new(), color: [42, 95, 145], fuel_j: 0, place: None, fluid: false, tab: String::new(), module: None, floor: 0, fills: false, robot: None, fuel_kind: String::new(), burnt: None, equip: None, vehicle: None, grid: None, inventory: 0, like: Some(first) });
            self.price.push(0); self.order.push(u16::MAX as _);
            let c = &mut self.combat;
            c.ammo_of.push(None); c.gun_of.push(None); c.armor_of.push(None); c.fuel_of.push(0); c.capsule_of.push(None);
        } }
    }
    /// The number of the sheet that an item is.
    pub fn paper(&self, i: Id) -> Option<usize> { (i as usize).checked_sub(self.papers).filter(|k| *k < 4 * EACH).map(|k| CARRIED + k) }
    pub fn paper_kind(&self, i: Id) -> Option<usize> { self.paper(i).map(|k| (k - CARRIED) / EACH) }
}

impl Game {
    /// Make a thing of a copy of a sheet.
    pub fn as_thing(&mut self, id: usize) -> Option<Stack> {
        let kind = self.s.player.plans.shelf.get(&id)?.kind() as usize;
        self.forget_papers();
        let first = kind * EACH;
        let Some(k) = (first..first + EACH).find(|k| !self.s.player.plans.shelf.contains_key(&(CARRIED + k))) else { self.say("There are too many of these lying about already"); return None };
        self.s.player.plans.copy_as(id, None, CARRIED + k)?;
        Some(Stack::new((self.p.papers + k) as Id, 1))
    }
    /// Sheets whose thing is gone are gone too, and so are things without a sheet.
    pub fn forget_papers(&mut self) {
        let (p, l) = (self.p.clone(), &self.s.player.plans.shelf);
        if l.range(CARRIED..).next().is_none() { return; }
        let mut seen = std::collections::BTreeSet::new();
        crate::equipment::each_item(&mut self.s, &mut |i| if let Some(k) = p.paper(*i) { seen.insert(k); });
        let gone: Vec<usize> = self.s.player.plans.shelf.range(CARRIED..INSIDE).map(|s| *s.0).filter(|k| !seen.contains(k)).collect();
        for k in gone { self.s.player.plans.throw(k); }
    }
    /// A sheet was thrown away: the thing goes with it, wherever it is kept.
    pub fn burn_papers(&mut self) {
        let p = self.p.clone();
        let pl = &mut self.s.player;
        let l = &pl.plans.shelf;
        let dead = |s: &Stack| s.n > 0 && p.paper(s.item).map_or(false, |k| !l.contains_key(&k));
        for s in pl.inv.iter_mut().chain([&mut pl.hand]).chain(self.s.world.ents.iter_mut().flatten().flat_map(|e| e.slots.iter_mut())) { if dead(s) { *s = Stack::default(); } }
        pl.sort();
    }
    /// The sheet in the hand is what the pointer works with.
    pub fn hold_paper(&mut self) {
        let pl = &mut self.s.player;
        match pl.hand.get().and_then(|i| self.p.paper(i)) {
            Some(k) if pl.plans.shelf.contains_key(&k) => pl.tool = Tool::Print(k),
            Some(_) => pl.hand = Stack::default(),
            None => if matches!(pl.tool, Tool::Print(k) if loose(k)) { pl.tool = Tool::None; },
        }
    }
    /// The sheet that is in the hand, out of the library or as a thing.
    pub fn sheet_in_hand(&self) -> Option<usize> { if let Tool::Print(i) = self.s.player.tool { Some(i) } else { None } }
}
impl Ui {
    /// A click on a slot that has to do with sheets: `here` is what lies in it. Says what lies there afterwards, or nothing if the click is about something else.
    pub fn paper_click(&mut self, g: &mut Game, here: Stack, right: bool) -> Option<Stack> {
        if self.shift || self.ctrl { return None; }
        let lies = if here.n > 0 { g.p.paper(here.item) } else { None };
        match (g.sheet_in_hand(), lies) {
            // A sheet on a book goes into it.
            (Some(h), Some(b)) if !right && h != b && g.s.player.plans.shelf.get(&b).map_or(false, |s| s.kind() == 3) => {
                if loose(h) { if g.s.player.plans.move_to(h, Some(b)).is_some() { g.s.player.hand = Stack::default(); } } else { g.s.player.plans.copy(h, Some(b)); }
                g.s.player.tool = Tool::None; g.say("Put in the book");
                Some(here)
            }
            // One of a library leaves a copy.
            (Some(h), _) if !loose(h) && here.n == 0 && g.s.player.hand.n == 0 => { let s = g.as_thing(h)?; g.s.player.tool = Tool::None; Some(s) }
            (_, Some(k)) if right && g.s.player.hand.n == 0 => { self.open_sheet(g, k); Some(here) }
            _ => None,
        }
    }
    /// Slots with sheets in them show what is on the sheet.
    pub fn show_papers(&self, g: &Game, v: &mut Vec<Elem>) {
        let mut k = 0;
        while k < v.len() {
            if let Elem::Slot { r, item, act, .. } = &mut v[k] { if let Some(s) = item.and_then(|i| g.p.paper(i)).and_then(|n| g.s.player.plans.shelf.get(&n)) {
                let e = Elem::Paper { r: R::new(r.x + 3, r.y + 3, r.w - 6, r.h - 6), icons: s.icons().clone(), act: *act, name: s.title(), mark: false, what: s.kind() };
                *item = None; v.insert(k + 1, e); k += 1;
            } }
            k += 1;
        }
    }
}
/// The plain picture of a sheet, for belts, the ground and the hand.
pub fn picture(kind: usize, px: i32) -> Sprite {
    let mut s = Sprite { w: px, h: px, ox: 0, oy: 0, px: vec![[0; 4]; (px * px) as usize] };
    let c = [[42u8, 95, 145], [138, 58, 52], [47, 122, 69], [90, 74, 134]][kind % 4];
    let m = px / 8;
    for y in m..px - m { for x in m..px - m {
        let edge = x == m || y == m || x == px - m - 1 || y == px - m - 1;
        let line = (x - m) % (px / 4).max(2) == 0 || (y - m) % (px / 4).max(2) == 0;
        let k = if edge { 45 } else if line { 135 } else { 100 };
        s.px[(y * px + x) as usize] = [(c[0] as u32 * k / 100).min(255) as u8, (c[1] as u32 * k / 100).min(255) as u8, (c[2] as u32 * k / 100).min(255) as u8, 255];
    } }
    s
}
