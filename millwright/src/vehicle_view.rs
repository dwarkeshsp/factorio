//! Vehicles, better armor and equipment on the screen: how they are drawn, their windows, and what a click in those does.
use crate::combat_view::{ring, tenths, Pic};
use crate::equipment::*;
use crate::gfx::*;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::vehicles::*;
use crate::view::Sprites;
use crate::windows::watts;
use crate::world::*;

/// The parts of the vehicle and equipment windows that can be clicked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part { Trunk(usize), Fuel(usize), Ammo(usize), Cell(u8, u8), /** Open the grid of the vehicle, or go back to it. */ Grid, Back, /** Look for targets by itself: driven, or not. */ Auto(usize), Drive, Color(u8), /** Show its trunk, or its logistics. */ Page(bool), /** The red limit. */ Limit }

/// The colours a spidertron can be given.
pub const PAINT: [C; 8] = [rgb(0xe08a2a), rgb(0xd0453c), rgb(0x3f82c4), rgb(0x4fa64e), rgb(0xe0c23a), rgb(0x9a5fc0), rgb(0xe8ecef), rgb(0x3a3f45)];
const SHIELD: C = rgb(0xa06ae8);
const CHARGE: C = rgb(0x58b8f0);

fn label(v: &mut Vec<Elem>, x: i32, y: i32, c: C, t: impl Into<String>) { v.push(Elem::Label { x, y, size: 12, bold: false, text: t.into(), c }); }
/// Energy in words.
fn joules(j: i64) -> String { let k = j / 1000; if k >= 10_000 { format!("{} MJ", k / 1000) } else if k >= 1000 { format!("{}.{} MJ", k / 1000, k % 1000 / 100) } else { format!("{k} kJ") } }
/// A speed in 1/65536 tiles a tick, in km/h.
fn kmh(v: i64) -> i64 { v.abs() * 216 / 65536 }

impl Ui {
    // ---- windows ----

    pub fn vehicle(&self, g: &Game, id: u32, x: i32, y: i32, v: &mut Vec<Elem>) {
        let Some(c) = g.car(id) else { return };
        let p = &g.p;
        let make = g.make(c.item).unwrap();
        let rows = (c.trunk.len() as i32 + 9) / 10;
        let tall = make != Make::Car;
        let pages = |v: &mut Vec<Elem>, on: bool| for (k, (t, l)) in [("Trunk", false), ("Logistics", true)].into_iter().enumerate() { v.push(Elem::Tab { r: R::new(x + 234 + k as i32 * 82, y + 4, 80, 24), text: t.into(), act: Act::Car(Part::Page(l)), on: on == l }); };
        if tall && self.more.car_page == Some(id) { self.own_logistics(g, id | CAR, x, y, v); pages(v, true); return; }
        let ty = y + if make == Make::Spider { 206 } else if tall { 150 } else { 118 };
        let low = ty + rows * (S + 1);
        panel(v, R::new(x, y, 432, low - y + if make == Make::Spider { 12 } else { 46 }), &g.car_name(c));
        if tall { pages(v, false); }
        let (now, most) = g.car_health(c);
        let slot = |v: &mut Vec<Elem>, x: i32, y: i32, s: Stack, hint: Option<Id>, part: Part, mark: bool| v.push(Elem::Slot { r: R::new(x, y, S, S), item: s.get().or(hint), n: s.n, act: Act::Car(part), dim: s.n == 0, mark });
        let mut xx = x + 11;
        if !c.fuel.is_empty() {
            label(v, xx, y + 40, SOFT, "Fuel");
            for (i, s) in c.fuel.iter().enumerate() { slot(v, xx, y + 58, *s, None, Part::Fuel(i), false); xx += S + 1; }
            v.push(Elem::Bar { r: R::new(x + 12, y + 101, c.fuel.len() as i32 * (S + 1) - 3, 5), k: if c.energy > 0 { (c.energy * 100 / c.burning.max(1)).max(1) as i32 } else { 0 }, c: rgb(0xe08a2a) });
            xx += 16;
        }
        label(v, xx, y + 40, SOFT, match make { Make::Car => "Magazines", Make::Tank => "Ammunition", Make::Spider => "Rockets" });
        for (i, k) in c.guns.iter().enumerate() {
            slot(v, xx, y + 58, k.ammo, k.open.get(), Part::Ammo(i), make == Make::Tank && i == c.gun);
            if let Some(a) = k.open.get().and_then(|i| p.combat.ammo_of[i as usize]) { v.push(Elem::Bar { r: R::new(xx + 1, y + 101, S - 3, 5), k: (k.open.n * 100 / a.shots.max(1)) as i32, c: rgb(0xe0b036) }); }
            xx += S + 1;
        }
        let hx = x + 262;
        label(v, hx, y + 40, TEXT, format!("Health {} of {}", (now + 999) / 1000, most / 1000));
        v.push(Elem::Bar { r: R::new(hx, y + 60, 156, 7), k: (now * 100 / most.max(1)) as i32, c: if now * 2 > most { rgb(0x4fc25a) } else { rgb(0xe0b036) } });
        let (s, sm) = c.grid.shield(p);
        if sm > 0 { v.push(Elem::Bar { r: R::new(hx, y + 72, 156, 7), k: (s * 100 / sm) as i32, c: SHIELD }); }
        label(v, hx, y + 84, SOFT, if make == Make::Spider { "Walks over nearly anything".into() } else if c.energy <= 0 && c.fuel.iter().all(|s| s.n == 0) { "No fuel".into() } else { format!("{} km/h", kmh(c.speed)) });
        if tall {
            let here = g.s.garage.pilot == Some(id);
            v.push(Elem::Button { r: R::new(x + 11, y + 116, 130, 26), text: "Equipment".into(), act: Act::Car(Part::Grid), on: true });
            if g.s.garage.riding != Some(id) { v.push(Elem::Button { r: R::new(x + 149, y + 116, 150, 26), text: if here { "Stop driving" } else { "Drive from here" }.into(), act: Act::Car(Part::Drive), on: true }); }
        }
        if make == Make::Spider {
            label(v, x + 11, y + 154, SOFT, "Shoots by itself:");
            for (i, t) in ["With a driver", "Without a driver"].iter().enumerate() { v.push(Elem::Tab { r: R::new(x + 118 + i as i32 * 132, y + 149, 128, 24), text: t.to_string(), act: Act::Car(Part::Auto(i)), on: c.auto[i] }); }
            let on = self.field == Some(Field::Name);
            v.push(Elem::Field { r: R::new(x + 11, y + 177, 200, 24), text: if on { self.search.clone() } else { c.name.clone() }, hint: "Give it a name", field: Field::Name, on, all: on && self.all });
            for (i, q) in PAINT.iter().enumerate() { let r = R::new(x + 222 + i as i32 * 25, y + 178, 22, 22); v.push(Elem::Area { r, act: Act::Car(Part::Color(i as u8)) }); if c.color == i as u8 { v.push(Elem::Box { r: R::new(r.x - 2, r.y - 2, 26, 26), c: TEXT }); } v.push(Elem::Box { r, c: *q }); }
        }
        for (i, s) in c.trunk.iter().enumerate() {
            let r = R::new(x + 11 + (i as i32 % 10) * (S + 1), ty + (i as i32 / 10) * (S + 1), S, S);
            let kept = c.kept.get(&(i as u16)).copied();
            slot(v, r.x, r.y, *s, kept, Part::Trunk(i), false);
            if kept.is_some() { v.push(Elem::Box { r: R::new(r.x + 1, r.y + 1, S - 2, 3), c: rgb(0x3f82c4) }); }
            if i >= c.open() { v.push(Elem::Box { r: R::new(r.x + 1, r.y + 1, S - 2, S - 2), c: [200, 50, 40, 90] }); }
        }
        // A spidertron keeps its trunk in order by itself, so there is nothing to close.
        if make == Make::Spider { return; }
        v.push(Elem::Glyph { r: R::new(x + 11, low + 5, 34, 34), g: Glyph::Decon, act: Act::Car(Part::Limit), on: self.limiting, tip: "Limit the slots machines and robots may fill" });
        label(v, x + 54, low + 14, SOFT, if self.limiting { "Click the first slot to close to machines.  Here again: no limit".into() } else if c.open() < c.trunk.len() { format!("Machines fill only the first {} slots.  Right-click: no limit", c.open()) } else { "Machines may fill every slot".to_string() });
    }

    /// The equipment grid of an armor or a vehicle.
    pub fn grid(&self, g: &Game, of: GridOf, x: i32, y: i32, v: &mut Vec<Elem>) {
        let Some(k) = g.grid_of(of) else { return };
        let p = &g.p;
        let title = match of { GridOf::Suit => p.items[g.s.player.armor.item as usize].name.clone(), GridOf::Item(i) => p.items[i as usize].name.clone(), GridOf::Car(id) => g.car(id).map_or(String::new(), |c| g.car_name(c)) };
        let (gx, gy) = (x + (432 - k.w as i32 * S) / 2, y + 44);
        let below = gy + k.h as i32 * S + 10;
        panel(v, R::new(x, y, 432, below - y + 84), &format!("{title}: equipment"));
        for b in 0..k.h { for a in 0..k.w { v.push(Elem::Box { r: R::new(gx + a as i32 * S, gy + b as i32 * S, S, S), c: rgb(0x14181c) }); v.push(Elem::Box { r: R::new(gx + a as i32 * S + 1, gy + b as i32 * S + 1, S - 2, S - 2), c: rgb(0x343d46) }); v.push(Elem::Area { r: R::new(gx + a as i32 * S, gy + b as i32 * S, S, S), act: Act::Car(Part::Cell(a, b)) }); } }
        for o in &k.gear {
            let q = p.items[o.id as usize].equip.as_ref().unwrap();
            let r = R::new(gx + o.x as i32 * S, gy + o.y as i32 * S, q.w as i32 * S, q.h as i32 * S);
            v.push(Elem::Piece { r, item: o.id, act: Act::Car(Part::Cell(o.x, o.y)), n: 0 });
            // What is stored in it, and what is left of a shield, as thin bars.
            let bar = |v: &mut Vec<Elem>, up: i32, k: i64, c: C| v.push(Elem::Bar { r: R::new(r.x + 4, r.y + r.h - 8 - up, r.w - 8, 3), k: k as i32, c });
            if q.shield > 0 { bar(v, 0, o.shield / (q.shield * 10), SHIELD); } else if q.store_kj > 0 { bar(v, 0, o.energy / (q.store_kj * 10).max(1), CHARGE); }
        }
        // Where the piece in the hand would go.
        if let Some(q) = g.s.player.hand.get().and_then(|i| p.items[i as usize].equip.as_ref()) {
            let (a, b) = ((self.mouse.0 - gx).div_euclid(S), (self.mouse.1 - gy).div_euclid(S));
            if a >= 0 && b >= 0 && a < k.w as i32 && b < k.h as i32 && q.w <= k.w as _ && q.h <= k.h as _ {
                let (a, b) = ((a - (q.w as i32 - 1) / 2).clamp(0, k.w as i32 - q.w as i32), (b - (q.h as i32 - 1) / 2).clamp(0, k.h as i32 - q.h as i32));
                let ok = k.fits(p, g.s.player.hand.item, a, b);
                v.push(Elem::Box { r: R::new(gx + a * S, gy + b * S, q.w as i32 * S, q.h as i32 * S), c: if ok { [88, 240, 138, 90] } else { [240, 80, 60, 90] } });
            }
        }
        if k.gear.is_empty() { label(v, x + 14, below, SOFT, "Take equipment from your inventory and click where it goes"); }
        else {
            label(v, x + 14, below, TEXT, format!("Power made {}, asked for {}", watts((k.flow.0 + 500) / 1000 * 1000), watts((k.flow.1 + 500) / 1000 * 1000)));
            let (e, m) = k.charge(p); let (s, sm) = k.shield(p);
            label(v, x + 14, below + 20, SOFT, if m > 0 { format!("Batteries {} of {}", joules(e), joules(m)) } else { "No batteries".into() });
            if sm > 0 { label(v, x + 220, below + 20, SOFT, format!("Shields {} of {}", s / 1000, sm / 1000)); }
        }
        label(v, x + 14, below + 40, SOFT, "Shift+click: back to the inventory.  Ctrl+click: all of a kind");
        if let GridOf::Car(_) = of { v.push(Elem::Button { r: R::new(x + 14, below + 58, 100, 22), text: "Back".into(), act: Act::Car(Part::Back), on: true }); }
    }

    // ---- clicks ----

    /// The vehicle a click on a vehicle's part is meant for: the one whose window is open, or else the one that is driven.
    fn car_meant(&self, g: &Game) -> Option<u32> { match self.open { Open::Car(id) | Open::Grid(GridOf::Car(id)) => Some(id), _ => g.driven() } }

    pub fn car_press(&mut self, g: &mut Game, part: Part, b: Mouse) {
        let right = b == Mouse::Right;
        let away = self.shift || self.ctrl;
        match (part, self.open) {
            (Part::Cell(a, c), Open::Grid(of)) => { if b != Mouse::Middle { self.open = Open::Grid(g.grid_click(of, a as i32, c as i32, away, self.ctrl)); } return; }
            (Part::Back, Open::Grid(GridOf::Car(id))) => { self.show(Open::Car(id)); return; }
            _ => {}
        }
        let Some(id) = self.car_meant(g) else { return };
        match part {
            Part::Grid => { self.show(Open::Grid(GridOf::Car(id))); return; }
            Part::Drive => { g.s.trains.pilot = None; g.s.garage.pilot = if g.s.garage.pilot == Some(id) { None } else { Some(id) }; if g.s.garage.pilot.is_some() { self.show(Open::None); g.say("Driving from afar.  Enter or Esc: back to yourself"); } return; }
            Part::Auto(i) => { if let Some(c) = g.car_mut(id) { c.auto[i] ^= true; } return; }
            Part::Page(on) => { self.show(Open::Car(id)); self.more.car_page = on.then_some(id); return; }
            Part::Color(k) => { if let Some(c) = g.car_mut(id) { c.color = k; } return; }
            _ => {}
        }
        if !g.car_in_reach(id) { g.say("Too far away to reach"); return; }
        if part == Part::Limit { if self.limiting || right { if let Some(c) = g.car_mut(id) { c.limit = None; } self.limiting = false; } else { self.limiting = true; } return; }
        if let (true, Part::Trunk(i)) = (self.limiting, part) { if let Some(c) = g.car_mut(id) { c.limit = Some(i as u16); } self.limiting = false; return; }
        let p = g.p.clone();
        let h = g.s.player.hand;
        if b == Mouse::Middle {
            // Keep a slot for one item: what is held, what lies there, or something chosen from the list.
            if let Part::Trunk(i) = part {
                let c = g.car_mut(id).unwrap();
                if c.kept.remove(&(i as u16)).is_none() { match h.get().or(c.trunk[i].get()) { Some(k) => { c.kept.insert(i as u16, p.base_of(k)); } None => { self.pick = Some(Pick::Trunk(i)); self.search.clear(); } } }
            }
            return;
        }
        g.s.player.tool = crate::plans::Tool::None;
        let make = g.make(g.car(id).unwrap().item).unwrap();
        let ok = |g: &Game, i: Id| match part { Part::Fuel(_) => p.items[i as usize].fuel_j > 0 && p.items[i as usize].fuel_kind.is_empty(), Part::Ammo(k) => g.gun_takes(make, k, i), Part::Trunk(k) => g.car(id).unwrap().kept.get(&(k as u16)).map_or(true, |q| *q == p.base_of(i)), _ => false };

        let read = |g: &Game| -> Stack { let c = g.car(id).unwrap(); match part { Part::Trunk(i) => c.trunk[i], Part::Fuel(i) => c.fuel[i], Part::Ammo(i) => c.guns[i].ammo, _ => Stack::default() } };

        let write = |g: &mut Game, s: Stack| { let c = g.car_mut(id).unwrap(); match part { Part::Trunk(i) => c.trunk[i] = s, Part::Fuel(i) => c.fuel[i] = s, Part::Ammo(i) => c.guns[i].ammo = s, _ => {} } };
        // The magazine in use goes with the rest of its stack.
        if let Part::Ammo(k) = part { let m = &g.car(id).unwrap().guns[k]; if away || h.n == 0 || ok(g, h.item) && m.ammo.get().or(m.open.get()) != Some(h.item) { g.unchamber_car(id, k); } }
        let here = read(g);
        let some = |n: u32| if right { (n + 1) / 2 } else { n };
        if self.ctrl && matches!(part, Part::Trunk(_)) {
            // All of a kind, or everything on an empty slot.
            for i in 0..g.car(id).unwrap().trunk.len() { let s = g.car(id).unwrap().trunk[i]; if s.n > 0 && (here.n == 0 || s.item == here.item) { let k = g.s.player.stow(&p, s.some(some(s.n))); g.car_mut(id).unwrap().trunk[i].n -= k; if k < some(s.n) { g.say("Inventory is full"); break; } } }
            return;
        }
        if here.n > 0 && away { let k = g.s.player.stow(&p, here.some(some(here.n))); write(g, here.some(here.n - k)); if k == 0 { g.say("Inventory is full"); } return; }
        if h.n == 0 { if here.n > 0 { let k = some(here.n); write(g, here.some(here.n - k)); g.s.player.hand = here.some(k); } return; }
        if !ok(g, h.item) { let n = &p.items[h.item as usize].name; g.say(match part { Part::Trunk(_) => "That slot is kept for something else".into(), Part::Fuel(_) => format!("{n} does not burn as fuel here"), _ => format!("{n} does not fit that gun") }); return; }
        if here.n > 0 && here.item != h.item { if !right { write(g, h); g.s.player.hand = here; } return; }
        let k = (if right { 1 } else { h.n }).min(p.stack(h.item).saturating_sub(here.n));
        let mut all = here; all.pour(h, k); write(g, all);
        g.s.player.hand.n -= k;
    }
    /// Shift or ctrl and a click on something in the inventory while one of these windows is open; a right click on an armor opens its grid.
    pub fn inventory_press(&mut self, g: &mut Game, i: usize, right: bool) -> bool {
        let p = g.p.clone();
        let s = g.s.player.inv.get(i).copied().unwrap_or_default();
        let away = self.shift || self.ctrl;
        if right && !away && s.n > 0 && g.s.player.hand.n == 0 && p.items[s.item as usize].grid.is_some() { self.show(Open::Grid(GridOf::Item(s.item))); return true; }
        if !away { return false; }
        // Shift on an empty slot is about its filter: the right button copies it, the left pastes it.
        if s.n == 0 && self.shift && !self.ctrl && g.s.player.hand.n == 0 {
            if right { if let Some(k) = g.s.player.notes.only.get(&i) { self.more.sieve = Some(*k); g.say("Filter copied"); } }
            else if let Some(k) = self.more.sieve { g.s.player.notes.only.insert(i, k); g.s.player.sort(); }
            return true;
        }
        match self.open {
            Open::Grid(of) => {
                if s.n == 0 { return true; }
                let n = if self.ctrl { g.s.player.count(s.item) } else { 1 };
                if of == GridOf::Item(s.item) { return true; }
                if let GridOf::Car(id) = of { if !g.car_in_reach(id) { g.say("Too far away to reach"); return true; } }
                // Taken out first: fitting an armor out moves things about in the inventory.
                let n = if p.items[s.item as usize].equip.is_some() { g.s.player.take(s.item, n) } else { n };
                let (to, k) = g.grid_fill(of, s.item, n);
                if p.items[s.item as usize].equip.is_some() && k < n { g.s.player.add(&p, s.item, n - k); }
                self.open = Open::Grid(to);
                true
            }
            Open::Car(id) => {
                if !g.car_in_reach(id) { g.say("Too far away to reach"); return true; }
                let list: Vec<(Id, u32)> = if s.n == 0 { if !self.ctrl { return true; } g.s.player.inv.iter().filter(|s| s.n > 0).map(|s| (s.item, s.n)).collect() } else { vec![(s.item, if self.ctrl { g.s.player.count(s.item) } else { s.n })] };
                let mut full = false;
                for (i, n) in list { let n = if right { (n + 1) / 2 } else { n }; let had = g.s.player.draw(i, n); let k = g.load_car(id, had, true); g.s.player.stow(&p, had.some(had.n - k)); full |= k < n; }
                if full { g.say("There is no more room in it"); }
                true
            }
            _ => false,
        }
    }
    /// A click in the world that has to do with a vehicle or a remote. True if that was all there was to it.
    pub fn vehicle_click(&mut self, g: &mut Game, right: bool) -> bool {
        use crate::plans::Tool;
        let (ax, ay) = g.s.player.aim;
        match g.s.player.tool {
            Tool::Zap => { if right { g.discharge(); } return true; }
            Tool::Spider => { if right { g.send_spiders(ax, ay, self.shift); } else if self.select.is_none() { self.select = Some(((ax.div_euclid(T), ay.div_euclid(T)), false)); } return true; }
            Tool::None | Tool::Ghost(_) => {}
            _ => return false,
        }
        // As a ghost: with Shift, from afar, or with none at hand.
        if !right && g.car_held().is_some() && (self.shift || self.afar() || g.s.player.hand.n == 0) { g.plan_car(self.shift as u8 + (self.shift && self.ctrl) as u8); return true; }
        if g.s.player.tool != Tool::None { return false; }
        let held = g.s.player.hand.get();
        if !right && held.map_or(false, |i| g.make(i).is_some()) { let had = g.s.player.hand.item; g.place_car(); if g.s.player.hand.n == 0 { g.s.player.hand.item = had; } return true; }
        let Some(id) = g.car_under(ax, ay) else {
            // On a ghost: the copied settings, or away with it.
            let Some(k) = g.car_ghost_at(ax, ay, None).filter(|_| held.is_none()) else { return false };
            if right && !self.shift { return g.unplan_car(); }
            if right && self.shift { g.s.garage.copied = Some(g.s.garage.ghosts[&k].clone()); g.say("Settings copied"); return true; }
            if self.shift { g.paste_car_ghost(k); return true; }
            return false;
        };
        // Shift with the right button copies its settings, with the left one gives it those.
        if self.shift && !self.ctrl && held.is_none() { if right { g.copy_car(id); } else if g.s.garage.copied.is_some() { if g.car_in_reach(id) || self.afar() { g.paste_car(id); } else { g.say("Too far away to reach"); } } return true; }
        if right && !self.ctrl { return false; }
        if held.is_some() && (held == g.p.combat.repair_item || g.ghost().is_some() || held.map_or(false, |i| g.p.combat.capsule_of[i as usize].is_some())) && !self.ctrl { return false; }
        if self.shift { return false; }
        if self.ctrl {
            if !g.car_in_reach(id) { g.say("Too far away to reach"); return true; }
            self.hand_over(g, id, right);
            return true;
        }
        if g.car_in_reach(id) || g.make(g.car(id).unwrap().item) != Some(Make::Car) { self.show(Open::Car(id)); } else { g.say("Too far away to open: walk closer"); }
        true
    }
    /// Ctrl+click on a vehicle: put in what is held, or take out what it carries.
    fn hand_over(&mut self, g: &mut Game, id: u32, half: bool) {
        let p = g.p.clone();
        let into = g.car_name(g.car(id).unwrap()).to_lowercase();
        let h = g.s.player.hand;
        let some = |n: u32| if half { (n + 1) / 2 } else { n };
        if h.n > 0 {
            let k = g.load_car(id, h.some(some(h.n)), true);
            g.s.player.hand.n -= k;
            let n = p.items[h.item as usize].name.to_lowercase();
            g.say(if k > 0 { format!("Put {k} {n} in the {into}") } else { format!("No room for {n} in the {into}") });
            return;
        }
        let mut got = 0;
        for i in 0..g.car(id).unwrap().trunk.len() { let s = g.car(id).unwrap().trunk[i]; if s.n > 0 { let k = g.s.player.stow(&p, s.some(some(s.n))); g.car_mut(id).unwrap().trunk[i].n -= k; got += k; } }
        g.say(if got > 0 { format!("Took {got} things from the {into}") } else { format!("Nothing taken from the {into}") });
    }
    /// The same two remotes, and opening a tank or spidertron from afar, on the map. True if the click was used.
    pub fn map_click(&mut self, g: &mut Game, right: bool) -> bool {
        use crate::plans::Tool;
        let t = crate::view::map_tile(g, self, self.mouse);
        let (x, y) = (t.0 * T + T / 2, t.1 * T + T / 2);
        let r = (8 * T / self.map_zoom).max(2 * T);
        if right || g.s.player.tool != Tool::None { return false; }
        let near = g.s.garage.cars.iter().filter(|c| g.make(c.item) != Some(Make::Car) && (c.x - x).abs() < r && (c.y - y).abs() < r).min_by_key(|c| (c.x - x).abs() + (c.y - y).abs()).map(|c| c.id);
        // A tank does not see for itself: something else must.
        if let Some(c) = near.and_then(|id| g.car(id)) { if !g.s.world.in_sight(c.x.div_euclid(T), c.y.div_euclid(T)) { g.say("Nothing here can see this place: it takes a radar"); return true; } }
        if let Some(id) = near { self.show(Open::Car(id)); return true; }
        false
    }
    pub fn vehicle_shortcut(&mut self, g: &mut Game, k: Glyph) {
        use crate::plans::Tool;
        let tool = |ui: &mut Ui, g: &mut Game, t: Tool| { if g.s.player.tool == t { g.s.player.tool = Tool::None; } else { if ui.open != Open::Map { ui.show(Open::None); } g.put_hand_away(); ui.select = None; if g.s.player.hand.n == 0 { g.s.player.tool = t; } } };
        match k {
            Glyph::Legs => { let on = match g.driven() { Some(id) => { let c = g.car_mut(id).unwrap(); c.legs_off ^= true; !c.legs_off } None => { g.s.garage.legs_off ^= true; !g.s.garage.legs_off } }; g.say(if on { "Exoskeletons on" } else { "Exoskeletons off" }); }
            Glyph::Port => { g.s.garage.port_off ^= true; g.say(if g.s.garage.port_off { "Personal roboport off" } else { "Personal roboport on" }); }
            Glyph::Spider => if g.has_spiders() { tool(self, g, Tool::Spider); } else { g.say("Spidertrons have to be researched first") },
            Glyph::Zap => if g.has_zap() { tool(self, g, Tool::Zap); } else { g.say("Discharge defense has to be researched first") },
            _ => {}
        }
    }
    /// A remote in the quickbar: how many spidertrons it has, in the colour of the first.
    pub fn remote_link(&self, g: &Game, v: &mut Vec<Elem>, r: R, n: u32, act: Act) {
        let list = g.remote(n);
        v.push(Elem::Glyph { r, g: Glyph::Spider, act, on: g.s.player.tool == crate::plans::Tool::Spider && list == g.s.garage.picked, tip: "Spidertron remote: remembers these spidertrons.  Middle click: clear" });
        if let Some(c) = list.first().and_then(|i| g.car(*i)) { v.push(Elem::Box { r: R::new(r.x + 3, r.y + r.h - 6, r.w - 6, 3), c: PAINT[c.color as usize % 8] }); }
        label(v, r.x + r.w - 10 - 7 * (list.len() > 9) as i32, r.y + 2, TEXT, list.len().to_string());
    }
    /// The shortcut buttons that come with research: the drawing, whether it is on, and its name.
    pub fn vehicle_buttons(&self, g: &Game) -> Vec<(Glyph, bool, &'static str)> {
        use crate::plans::Tool;
        let t = g.s.player.tool;
        let mut v = vec![];
        if g.has_gear("legs") { v.push((Glyph::Legs, !g.driven().and_then(|i| g.car(i)).map_or(g.s.garage.legs_off, |c| c.legs_off), "Exoskeletons on or off  Alt+E")); }
        if g.has_gear("roboport") { v.push((Glyph::Port, !g.s.garage.port_off, "Personal roboport on or off  Alt+F")); }
        if g.has_spiders() { v.push((Glyph::Spider, t == Tool::Spider, "Spidertron remote  Alt+A")); }
        if g.has_zap() { v.push((Glyph::Zap, t == Tool::Zap, "Discharge defense remote  Alt+Y")); }
        v
    }
    /// Close the windows of vehicles and armors that are gone.
    pub fn vehicle_tidy(&mut self, g: &Game) {
        let gone = |id: u32| g.car(id).map_or(true, |c| !g.car_in_reach(id) && g.make(c.item) == Some(Make::Car));
        match self.open { Open::Car(id) if gone(id) => self.show(Open::None), Open::Grid(of) if g.grid_of(of).is_none() || matches!(of, GridOf::Car(id) if gone(id)) => self.show(Open::None), _ => {} }
    }
}

impl Game {
    fn known(&self, id: &str) -> bool { self.p.find_item(id).and_then(|i| self.p.recipe_for(i)).map_or(false, |r| self.s.research.enabled[r]) }
    pub fn has_spiders(&self) -> bool { self.known("spidertron") || self.s.garage.cars.iter().any(|c| self.make(c.item) == Some(Make::Spider)) }
    pub fn has_zap(&self) -> bool { self.known("discharge-defense-equipment") || self.has_gear("discharge") }
    /// Is such a piece worn, or in the vehicle that is driven?
    pub fn has_gear(&self, kind: &str) -> bool { self.s.garage.suit.has(&self.p, kind) || self.driven().and_then(|i| self.car(i)).map_or(false, |c| c.grid.has(&self.p, kind)) }
}

// ---- in the world ----

const TILES: f32 = 4.0;
fn rig(sp: &mut Sprites, key: String, side: f32, z: i32) -> Option<Pic> { sp.rig(key, side, z) }
fn eighth(h: i32, n: i32) -> i32 { ((h + 32768 / n) & 65535) * n / 65536 }

/// Cars and tanks, to be drawn among everything else that stands on the ground: how far down they stand, the picture, and where it goes.
pub fn rollers(sp: &mut Sprites, g: &Game, ui: &Ui) -> Vec<(i32, Pic, i32, i32)> {
    let z = ui.scale();
    let mut v = vec![];
    for c in &g.s.garage.cars {
        let (sx, sy) = ui.to_screen(g, c.x, c.y);
        if sx < -3 * z || sy < -3 * z || sx > ui.w + 3 * z || sy > ui.h + 3 * z || !g.s.world.is_charted(c.x / T, c.y / T) { continue; }
        match g.make(c.item) {
            Some(Make::Car) => if let Some(s) = rig(sp, format!("car/{}", eighth(c.heading, 32)), TILES, z) { v.push((c.y, s, sx, sy)); },
            Some(Make::Tank) => {
                if let Some(s) = rig(sp, format!("tank-hull/{}", eighth(c.heading, 32)), TILES, z) { v.push((c.y, s, sx, sy)); }
                if let Some(s) = rig(sp, format!("tank-turret/{}", eighth(c.turret, 32)), TILES, z) { v.push((c.y + 1, s, sx, sy)); }
            }
            _ => {}
        }
    }
    v
}
/// The character's picture for what is worn.
pub fn suit(g: &Game) -> &'static str { match g.s.player.armor.get().map(|i| g.p.items[i as usize].id.as_str()) { Some("modular-armor") => "suit1", Some("power-armor" | "power-armor-mk2") => "suit2", _ => "person" } }

/// Where a foot is at the moment, and how high.
fn foot(f: &Foot, t: u64) -> (f32, f32, f32) { let k = ((t - f.at.min(t)) as f32 / STEP as f32).min(1.0); let k = if f.from == f.to { 1.0 } else { k }; let e = k * k * (3.0 - 2.0 * k); (f.from.0 as f32 + (f.to.0 - f.from.0) as f32 * e, f.from.1 as f32 + (f.to.1 - f.from.1) as f32 * e, (k * std::f32::consts::PI).sin().max(0.0) * 0.9) }

/// Spidertrons stand over everything: legs, body and their shadows.
pub fn spiders(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let z = ui.scale(); let u = z as f32; let t = g.s.world.tick;
    const RISE: f32 = 0.72;
    for c in g.s.garage.cars.iter().filter(|c| g.make(c.item) == Some(Make::Spider)) {
        let (sx, sy) = ui.to_screen(g, c.x, c.y);
        if sx < -6 * z || sy < -6 * z || sx > ui.w + 6 * z || sy > ui.h + 6 * z || !g.s.world.is_charted(c.x / T, c.y / T) { continue; }
        let (fx, fy) = (sx as f32, sy as f32);
        // It sways a little as it goes.
        let high = 1.55 + if c.speed > 1500 { 0.05 * (t as f32 / 5.0).sin() } else { 0.0 };
        let point = |x: f32, y: f32, h: f32| (fx + x * u, fy + (y - h * RISE) * u);
        let shade = |x: f32, y: f32, h: f32| (fx + (x + 0.90 * h) * u, fy + (y + 0.29 * h) * u);
        let legs: Vec<[(f32, f32, f32); 3]> = c.feet.iter().enumerate().map(|(i, f)| {
            let a = way(c.heading + (2 * i as i32 + 1) * 4096); let a = (a.0 as f32 / 65536.0, a.1 as f32 / 65536.0);
            let k = foot(f, t); let k = ((k.0 - c.x as f32) / T as f32, (k.1 - c.y as f32) / T as f32, k.2);
            let hip = (a.0 * 0.95, a.1 * 0.95, high + 0.40);
            // The knee stands up and out between the two.
            let knee = ((hip.0 + k.0) * 0.5 + a.0 * 0.25, (hip.1 + k.1) * 0.5 + a.1 * 0.25, high + 1.25 + k.2 * 0.5);
            [hip, knee, k]
        }).collect();
        for l in &legs { for i in 0..2 { let (a, b) = (shade(l[i].0, l[i].1, l[i].2), shade(l[i + 1].0, l[i + 1].1, l[i + 1].2)); cv.line(a.0, a.1, b.0, b.1, 0.14 * u, [0, 0, 0, 60]); } }
        let s = shade(0.0, 0.0, high); crate::combat_view::disc(cv, s.0, s.1, 1.05 * u, [0, 0, 0, 70]);
        let leg = |cv: &mut Canvas, sp: &mut Sprites, l: &[(f32, f32, f32); 3]| {
            let q = l.map(|k| point(k.0, k.1, k.2));
            if let Some(s) = rig(sp, "spider-foot".into(), 1.0, z) { cv.blit(&s.0, q[2].0 as i32, q[2].1 as i32); }
            for (i, w) in [(1, 0.13), (0, 0.19)] {
                let (a, b) = (q[i], q[i + 1]);
                cv.line(a.0, a.1, b.0, b.1, (w + 0.06) * u, rgb(0x17181a)); cv.line(a.0, a.1, b.0, b.1, w * u, rgb(0x55595e)); cv.line(a.0 - 0.025 * u, a.1 - 0.03 * u, b.0 - 0.025 * u, b.1 - 0.03 * u, w * 0.35 * u, rgb(0x9aa0a6));
            }
            crate::combat_view::disc(cv, q[1].0, q[1].1, 0.15 * u, rgb(0x17181a)); crate::combat_view::disc(cv, q[1].0, q[1].1, 0.10 * u, PAINT[c.color as usize % 8]);
        };
        let mut order: Vec<usize> = (0..legs.len()).collect();
        order.sort_by(|a, b| legs[*a][2].1.partial_cmp(&legs[*b][2].1).unwrap());
        for i in order.iter().filter(|i| legs[**i][0].1 < 0.0) { leg(cv, sp, &legs[*i]); }
        let b = point(0.0, 0.0, high);
        if let Some(s) = rig(sp, format!("spider-body/{}", eighth(c.heading, 16)), TILES, z) { if c.color == 0 { cv.blit(&s.0, b.0 as i32, b.1 as i32); } else { cv.blit_a(&s.0, b.0 as i32, b.1 as i32, 255, Some(PAINT[c.color as usize % 8])); } }
        for i in order.iter().filter(|i| legs[**i][0].1 >= 0.0) { leg(cv, sp, &legs[*i]); }
    }
}
/// Headlights and the like.
pub fn lights(g: &Game, ui: &Ui, v: &mut Vec<(f32, f32, f32, f32)>) {
    let u = ui.scale() as f32;
    for c in &g.s.garage.cars {
        let (sx, sy) = ui.to_screen(g, c.x, c.y);
        let used = g.driven() == Some(c.id) || g.s.garage.riding == Some(c.id);
        if g.make(c.item) == Some(Make::Spider) { v.push((sx as f32, sy as f32, 7.0 * u, 0.7)); }
        else if used { let w = way(c.heading); for (d, r, k) in [(0.0, 5.0, 0.45), (5.0, 5.0, 0.8), (10.0, 6.5, 0.7)] { v.push((sx as f32 + w.0 as f32 / 65536.0 * d * u, sy as f32 + w.1 as f32 / 65536.0 * d * u, r * u, k)); } }
    }
}
/// Night vision lifts the dark for whoever wears it or sits in a vehicle that has it.
pub fn dark(g: &Game, k: u32) -> u32 { if g.s.garage.aid.night || g.driven().and_then(|i| g.car(i)).map_or(false, |c| c.aid.night) { k / 5 } else { k } }

/// Over everything in the world: health of vehicles, where they are bound, what is about to be set down.
pub fn over(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let z = ui.scale(); let u = z as f32;
    let at = |x: i32, y: i32| { let s = ui.to_screen(g, x, y); (s.0 as f32, s.1 as f32) };
    let bar = |cv: &mut Canvas, x: i32, y: i32, w: i32, k: i64, c: C| { cv.rect(x - w / 2 - 1, y - 1, w + 2, 6, rgb(0x14110f)); cv.rect(x - w / 2, y, (w as i64 * k / 100) as i32, 4, c); };
    for c in &g.s.garage.cars {
        let q = at(c.x, c.y);
        if q.0 < -100.0 || q.1 < -100.0 || q.0 > ui.w as f32 + 100.0 || q.1 > ui.h as f32 + 100.0 { continue; }
        let (now, most) = g.car_health(c);
        let y = q.1 as i32 + z * 5 / 4;
        if now < most && z >= 12 { let k = now * 100 / most; bar(cv, q.0 as i32, y, z * 3 / 2, k.max(1), if k > 60 { rgb(0x4fc25a) } else if k > 30 { rgb(0xe0b036) } else { rgb(0xe0483c) }); }
        let (s, sm) = c.grid.shield(&g.p);
        if s < sm && z >= 12 { bar(cv, q.0 as i32, y + 7, z * 3 / 2, s * 100 / sm, SHIELD); }
        // Why it stands still.
        if g.make(c.item) != Some(Make::Spider) && g.driven() == Some(c.id) && c.energy <= 0 && c.fuel.iter().all(|s| s.n == 0) { let t = "Out of fuel"; let w = cv.text_width(t, 12, true); cv.text_o(q.0 as i32 - w / 2, q.1 as i32 - z * 3 / 2, t, 12, rgb(0xffb45a)); }
    }
    // How far the player's own robots work, while something is being planned.
    use crate::plans::Tool;
    if !matches!(g.s.player.tool, Tool::None | Tool::Artillery | Tool::Spider | Tool::Zap) { for ((x, y), side) in g.squad_areas() { let q = at(x, y); let n = (side as f32 * u) as i32; cv.frame(q.0 as i32 - n / 2, q.1 as i32 - n / 2, n, n, 2, [120, 230, 140, 170]); } }
    for id in &g.s.garage.marked { if let Some(c) = g.car(*id) { let q = at(c.x, c.y - if g.make(c.item) == Some(Make::Spider) { 9 * T / 8 } else { 0 }); let k = 0.7 * u; for (cc, w) in [(rgb(0x14100f), 0.5), (rgb(0xf0453a), 0.26)] { cv.line(q.0 - k, q.1 - k, q.0 + k, q.1 + k, w * k, cc); cv.line(q.0 + k, q.1 - k, q.0 - k, q.1 + k, w * k, cc); } } }
    let picked = &g.s.garage.picked;
    let remote = g.s.player.tool == crate::plans::Tool::Spider;
    for c in g.s.garage.cars.iter().filter(|c| picked.contains(&c.id)) {
        if remote { let q = at(c.x, c.y); ring(cv, q.0, q.1 - 1.4 * u, 1.5 * u, 2.0, rgb(0x58f08a)); }
        if remote || g.driven() == Some(c.id) { let mut from = at(c.x, c.y); for k in &c.goals { let Some((x, y)) = g.goal_spot(k) else { continue }; let to = at(x, y); cv.line(from.0, from.1, to.0, to.1, 2.0, a(PAINT[c.color as usize % 8], 170)); ring(cv, to.0, to.1, 0.4 * u, 2.0, PAINT[c.color as usize % 8]); from = to; } }
    }
    if let Some((id, k)) = g.s.garage.mining { let (x, y) = (ui.w / 2 - 30, ui.h / 2 + z / 2 + 4); cv.rect(x - 1, y - 1, 62, 8, rgb(0x14110f)); cv.rect(x, y, (k * 60 / g.car_mining(id).max(1)).min(60) as i32, 6, rgb(0xffe27a)); }
    if !g.s.player.aim_world || g.s.player.down.is_some() { return; }
    let (ax, ay) = g.s.player.aim;
    if let Some(make) = g.car_held().and_then(|i| g.make(i)) {
        // In place of a ghost of its kind it takes the ghost's place and heading.
        let plan = ui.shift || ui.afar() || g.s.player.hand.n == 0;
        let ((x, y), dir, _) = if plan { ((ax, ay), g.car_dir(), None) } else { g.car_berth() };
        let (sx, sy) = ui.to_screen(g, x, y);
        let why = if plan { None } else { g.car_problem() };
        let tint = if why.is_some() { rgb(0xff3a2a) } else if plan { rgb(0x6fb7ff) } else { rgb(0x58f08a) };
        let n = eighth(dir, 32);
        let keys = match make { Make::Car => vec![format!("car/{n}")], Make::Tank => vec![format!("tank-hull/{n}"), format!("tank-turret/{n}")], Make::Spider => vec!["spider-body/0".into()] };
        for k in keys { if let Some(s) = rig(sp, k, TILES, z) { cv.blit_a(&s.0, sx, sy, 190, Some(tint)); } }
        if let Some(t) = why { let w = cv.text_width(t, 12, true); let y = (sy - 2 * z - 20).max(6); cv.rect(sx - w / 2 - 5, y - 2, w + 10, 20, [18, 22, 26, 215]); cv.text(sx - w / 2, y, t, 12, true, rgb(0xff9a8c)); }
    } else if let Some(id) = g.car_under(ax, ay) {
        // Corners around the vehicle under the pointer, turned with it.
        let c = g.car(id).unwrap(); let (w, l) = g.make(c.item).unwrap().half(); let d = way(c.heading);
        let q = |a: i64, b: i64| at(c.x + ((d.0 * a * l - d.1 * b * w) / 65536) as i32, c.y + ((d.1 * a * l + d.0 * b * w) / 65536) as i32 - if g.make(c.item) == Some(Make::Spider) { 3 * T / 2 } else { 0 });
        let col = if g.car_in_reach(id) { rgb(0xffe27a) } else { rgb(0xff7a6a) };
        let p = [q(1, 1), q(1, -1), q(-1, -1), q(-1, 1)];
        for i in 0..4 { for j in [(i + 1) % 4, (i + 3) % 4] { let (a, b) = (p[i], p[j]); cv.line(a.0, a.1, a.0 + (b.0 - a.0) * 0.25, a.1 + (b.1 - a.1) * 0.25, 2.0, col); } }
    }
}
fn rigs(make: &str, h: i32) -> Vec<String> { let n = eighth(h, 32); match make { "car" => vec![format!("car/{n}")], "tank" => vec![format!("tank-hull/{n}"), format!("tank-turret/{n}")], _ => vec![format!("spider-body/{}", eighth(h, 16))] } }
/// Vehicles that are part of a plan, with the plan's corner at a point of the screen.
pub fn planned(cv: &mut Canvas, sp: &mut Sprites, p: &Protos, list: &[crate::motorpool::CarPlan], x0: i32, y0: i32, z: i32, look: &dyn Fn(usize) -> (u32, Option<C>)) {
    for (i, c) in list.iter().enumerate() {
        let (x, y) = (x0 + (c.x as i64 * z as i64 / T as i64) as i32, y0 + (c.y as i64 * z as i64 / T as i64) as i32);
        if x < -3 * z || y < -3 * z || x > cv.w + 3 * z || y > cv.h + 3 * z { continue; }
        let (alpha, tint) = look(i);
        let make = p.items[c.item as usize].vehicle.as_ref().map_or("", |v| v.kind.as_str());
        // The body of a spidertron hangs above the ground.
        let y = if make == "spider" { y - z * 9 / 8 } else { y };
        for k in rigs(make, c.heading) { if let Some(s) = rig(sp, k, TILES, z) { cv.blit_a(&s.0, x, y, alpha, tint); } }
    }
}
/// Frames around the vehicles a planning tool would act on. Returns how many there are.
pub fn chosen(cv: &mut Canvas, g: &Game, ui: &Ui, t: crate::plans::Tool, other: bool, from: (i32, i32), to: (i32, i32), c: C) -> usize {
    let (cars, ghosts) = g.chosen_cars(t, other, from, to);
    let z = ui.scale();
    for (x, y) in cars.iter().filter_map(|i| g.car(*i)).map(|c| c.at()).chain(ghosts.iter().map(|i| { let c = &g.s.garage.ghosts[i]; (c.x, c.y) })) { let q = ui.to_screen(g, x, y); cv.frame(q.0 - z, q.1 - z, 2 * z, 2 * z, 2, c); }
    cars.len() + ghosts.len()
}
/// Vehicles on the map and the small map.
pub fn dots(g: &Game) -> Vec<((i32, i32), C, i32)> { g.s.garage.cars.iter().filter(|c| g.s.garage.riding != Some(c.id)).map(|c| ((c.x / T, c.y / T), match g.make(c.item) { Some(Make::Spider) => PAINT[c.color as usize % 8], Some(Make::Tank) => rgb(0xc8a878), _ => rgb(0xf0d060) }, 5)).collect() }
/// The ways spidertrons were sent, on the map; `at` turns a place into a point on the screen.
pub fn map(cv: &mut Canvas, g: &Game, ui: &Ui) {
    let at = |x: i32, y: i32| { let q = ui.to_screen(g, x, y); (q.0 as f32, q.1 as f32) };
    for c in &g.s.garage.cars {
        let mut from = at(c.x, c.y);
        for k in &c.goals { let Some((x, y)) = g.goal_spot(k) else { continue }; let to = at(x, y); cv.line(from.0, from.1, to.0, to.1, 2.0, PAINT[c.color as usize % 8]); from = to; }
        let q = at(c.x, c.y);
        if g.s.garage.picked.contains(&c.id) && g.s.player.tool == crate::plans::Tool::Spider { ring(cv, q.0, q.1, 9.0, 2.0, rgb(0x58f08a)); }
        cv.text_o(q.0 as i32 + 7, q.1 as i32 - 8, &g.car_name(c), 11, TEXT);
    }
}

// ---- words ----

/// Lines for the hover panel.
pub fn describe(g: &Game, x: i32, y: i32) -> Option<(String, Vec<(Option<Id>, String, C)>)> {
    let Some(id) = g.car_under(x, y) else {
        let k = g.car_ghost_at(x, y, None)?;
        let c = &g.s.garage.ghosts[&k];
        let mut v = vec![(None, "Planned: set one down here, or let robots do it".to_string(), SOFT)];
        for (i, _, _) in &c.trim.gear { let n = &g.p.items[*i as usize].name; match v.iter_mut().find(|l: &&mut (Option<Id>, String, C)| l.0 == Some(*i)) { Some(_) => {} None => v.push((Some(*i), n.clone(), TEXT)) } }
        if let Some(t) = g.robots_say(c.x * 2 / T, c.y * 2 / T, Some(c.item), &[crate::robots::Task::Build(k | CAR)]) { v.push((None, t, TEXT)); }
        return Some((format!("Ghost: {}", g.p.items[c.item as usize].name), v));
    };
    let c = g.car(id)?;
    let make = g.make(c.item)?;
    let (now, most) = g.car_health(c);
    let mut v = vec![(None, format!("Health {} of {}", (now + 999) / 1000, most / 1000), TEXT)];
    if g.s.garage.marked.contains(&id) { v.push((None, "Marked for removal".into(), BAD)); if let Some(t) = g.robots_say(c.x * 2 / T, c.y * 2 / T, None, &[crate::robots::Task::Remove(id | CAR)]) { v.push((None, t, TEXT)); } }
    let miss = g.gear_wanted(id);
    if !miss.is_empty() { v.push((None, format!("Waits for {}", g.modules_text(&miss.iter().map(|k| k.0).collect::<Vec<_>>())), BAD)); }
    let (s, sm) = c.grid.shield(&g.p);
    if sm > 0 { v.push((None, format!("Shields {} of {}", s / 1000, sm / 1000), TEXT)); }
    if g.s.garage.riding != Some(id) { let near = g.car_gap(c, g.s.player.x, g.s.player.y) <= 3 * T; v.push((None, if near { "Enter: get in" } else { "Walk closer to get in with Enter" }.into(), SOFT)); }
    if make != Make::Spider { match c.fuel.iter().find(|s| s.n > 0) { Some(s) => v.push((Some(s.item), format!("{} as fuel", c.fuel.iter().map(|s| s.n).sum::<u32>()), TEXT)), None => v.push((None, "No fuel".into(), if c.energy > 0 { SOFT } else { BAD })) } }
    for k in &c.guns { if k.ammo.n > 0 { v.push((Some(k.ammo.item), format!("{} loaded", k.ammo.n), TEXT)); } }
    let mut held: Vec<(Id, u32)> = vec![];
    for s in c.trunk.iter().filter(|s| s.n > 0) { match held.iter_mut().find(|h| h.0 == s.item) { Some(h) => h.1 += s.n, None => held.push((s.item, s.n)) } }
    for (i, n) in held.iter().take(8) { v.push((Some(*i), format!("{n} {}", g.p.items[*i as usize].name.to_lowercase()), TEXT)); }
    Some((g.car_name(c), v))
}
/// What an armor, a piece of equipment or a vehicle is good for, for its tooltip.
pub fn about(g: &Game, item: Id) -> Vec<String> {
    let p = &g.p;
    let it = &p.items[item as usize];
    let mut v = vec![];
    if it.inventory > 0 { v.push(format!("{} more inventory slots", it.inventory)); }
    if let Some((w, h)) = it.grid { v.push(format!("Equipment grid {w} by {h}{}", if it.vehicle.is_none() { ".  Right-click to open it" } else { "" })); }
    if let Some(k) = g.s.garage.kept.get(&item) {
        if !k.name.is_empty() { v.push(format!("Named {}", k.name)); }
        let mut n: Vec<(Id, u32)> = vec![];
        for o in &k.grid.gear { match n.iter_mut().find(|x| x.0 == o.id) { Some(x) => x.1 += 1, None => n.push((o.id, 1)) } }
        for (i, k) in n { v.push(format!("With {k} {}", p.items[i as usize].name.to_lowercase())); }
    }
    if let Some(q) = &it.equip {
        v.push(format!("Takes {} by {} cells of an equipment grid", q.w, q.h));
        match q.kind.as_str() {
            "solar" => v.push(format!("Makes {} in full sun", watts(q.makes_w))), "reactor" => v.push(format!("Makes {}, without fuel", watts(q.makes_w))),
            "battery" => v.push(format!("Stores {}", joules(q.store_kj * 1000))),
            "shield" => { v.push(format!("Takes {} points of damage before you are hurt", q.shield)); v.push(format!("Comes back at {} points a second, {} each", tenths(q.use_w * 1000 / q.point_j.max(1)), joules(q.point_j))); }
            "legs" => v.push(format!("{}% faster on foot, for {}", q.walk_pct, watts(q.use_w))),
            "belt" => v.push(format!("Belts no longer move you, for {}", watts(q.use_w))), "night" => v.push(format!("See in the dark, for {}", watts(q.use_w))),
            "laser" => { v.push(format!("Shoots the nearest enemy within {} tiles by itself", q.range)); v.push(format!("{} laser damage, {} shots a second, {} kJ each", q.damage * (100 + g.s.combat.laser_pct) / 100, tenths(q.per_minute * 1000 / 60), q.shot_kj)); }
            "discharge" => { v.push(format!("{} electric damage to all enemies within {} tiles, throws them back and stuns them", q.damage * (100 + g.bonus_of("discharge_damage_pct")) / 100, q.range)); v.push("Set off with its remote on the shortcut bar".into()); }
            "roboport" => v.push(format!("Up to {} construction robots work from your inventory, within {} by {} tiles", q.robots, q.area, q.area)),
            _ => {}
        }
    }
    if let Some(q) = &it.vehicle { if let Some(make) = g.make(item) {
        v.push(format!("Health {}, trunk of {} slots", q.health, q.slots));
        v.push(match make { Make::Car => "Enter gets you in and out, W A S D drive it, Space shoots", Make::Tank => "Enter gets you in and out, W A S D drive it, Space shoots, Tab changes guns", Make::Spider => "Walks over water's edge, cliffs and buildings.  Enter gets you in and out" }.into());
        if make != Make::Spider { v.push("Burns any fuel; better fuel makes it faster".into()); }
    } }
    v
}

// ---- beside the quickbar ----

/// While driving, the vehicle's ammunition and fuel stand where the character's guns do. False if nobody drives.
pub fn rack(g: &Game, x: i32, y: i32, v: &mut Vec<Elem>) -> bool {
    let Some(c) = g.driven().and_then(|i| g.car(i)) else { return false };
    const S: i32 = 40;
    let make = g.make(c.item).unwrap();
    v.push(Elem::Icon { r: R::new(x + 2, y + 2, S - 4, S - 4), item: c.item });
    label(v, x + S + 6, y + 2, TEXT, format!("{} km/h", kmh(c.speed)));
    if let Some((n, _)) = g.car_gun(make, c.gun) { let t = match gun_name(n) { "vehicle machine gun" => "Machine gun", "tank cannon" => "Cannon", "rocket launcher" => "Rockets", _ => "Flamethrower" }; label(v, x + S + 6, y + 20, SOFT, t); }
    let mut i = 0;
    for (k, m) in c.guns.iter().enumerate() {
        let r = R::new(x + i * (S + 2), y + S + 2, S, S); i += 1;
        v.push(Elem::Slot { r, item: m.ammo.get().or(m.open.get()), n: m.ammo.n, act: Act::Car(Part::Ammo(k)), dim: m.ammo.n == 0, mark: k == c.gun && make == Make::Tank });
        if let Some(a) = m.open.get().and_then(|i| g.p.combat.ammo_of[i as usize]) { v.push(Elem::Bar { r: R::new(r.x + 3, r.y + S - 5, S - 6, 3), k: (m.open.n * 100 / a.shots.max(1)) as i32, c: rgb(0xe0b036) }); }
    }
    if let (Some(s), true) = (c.fuel.iter().enumerate().max_by_key(|s| s.1.n), i < 4) {
        let r = R::new(x + 3 * (S + 2) + 4, y + S + 2, S, S);
        v.push(Elem::Slot { r, item: s.1.get(), n: s.1.n, act: Act::Car(Part::Fuel(s.0)), dim: false, mark: false });
        v.push(Elem::Bar { r: R::new(r.x + 3, r.y + S - 5, S - 6, 3), k: (c.energy * 100 / c.burning.max(1)) as i32, c: rgb(0xe08a2a) });
    }
    true
}
/// Bars of health, shields and batteries over the quickbar, from `y` upwards: the vehicle's first while one is driven, then the character's.
pub fn bars(g: &Game, x: i32, y: i32, v: &mut Vec<Elem>) {
    let mut y = y;
    let mut push = |k: i64, c: C| { v.push(Elem::Bar { r: R::new(x, y, 420, 7), k: k as i32, c }); y -= 11; };
    let green = |k: i64| if k > 50 { rgb(0x4fc25a) } else if k > 25 { rgb(0xe0b036) } else { rgb(0xe0483c) };
    let mut grid = |k: &Grid| { let (e, m) = k.charge(&g.p); if m > 0 { push(e * 100 / m, CHARGE); } let (s, m) = k.shield(&g.p); if m > 0 { push(s * 100 / m, SHIELD); } };
    let (now, most) = g.player_health();
    let car = g.driven().and_then(|i| g.car(i));
    if let Some(c) = car { grid(&c.grid); } else { grid(&g.s.garage.suit); }
    if let Some(c) = car { let (n, m) = g.car_health(c); if n < m { push(n * 100 / m, green(n * 100 / m)); } }
    if now < most { push(now * 100 / most, green(now * 100 / most)); }
}
