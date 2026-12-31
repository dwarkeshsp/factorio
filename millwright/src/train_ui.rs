//! The windows of trains: a locomotive with its schedule, wagons, stops, and the list of all trains.
use crate::circuits::{Cmp, Cond, Op, Sig, Value, VIRTUAL};
use crate::dispatch::*;
use crate::gfx::*;
use crate::proto::*;
use crate::rails::*;
use crate::sim::Game;
use crate::trains::*;
use crate::ui::*;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// Which conditions a term is among: those of an order, or with None those that set an interrupt off.
type Where = Option<usize>;
/// The list that lies over the window, and what the choice is for.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Menu { NewOrder, Order(usize), Station(Where, usize), Waits(Where), Signal(Where, usize, bool), Sieve(usize), NameIcon, Interrupts, Groups, Color, /** The answer to a blueprint's question. */ Answer(usize), /** One of the pictures on a blueprint or another sheet. */ Picture(usize) }
/// Text boxes of these windows.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Box_ { Number(Where, usize), StopName, StopLimit, StopPriority }
/// Everything in these windows that can be clicked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rail {
    Auto(bool), Paint(Option<u8>), Side(bool), Drive,
    Go(usize), Drop(usize), Shift(usize, bool), DropExtra(usize), Open(Menu), Shut,
    DropWait(Where, usize), Or(Where, usize), Cmp(Where, usize), Swap(Where, usize),
    Edit(usize), Forget(usize), Raise(usize, bool), Inside, Done, LeaveGroup,
    Name(usize), Typed, Wait(usize), Sign(Sig), Signs,
    Slot(usize), Fuel(usize), Limit, Flush, Guns,
    Map, Train(u32), LimitOn, StopPaint(Option<u8>),
    /// The color of the stop it goes to, a color mixed from three parts, and a condition moved up or down.
    LikeStop, Mix(usize), Move(Where, usize, bool),
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RailUi {
    /// The interrupt being edited in place of the schedule.
    pub editing: Option<String>,
    pub menu: Option<Menu>,
    /// How far the schedule and the list over it are scrolled, in rows.
    pub roll: i32, pub menu_roll: i32,
    /// The map is shown in place of the inventory. Where its middle lies away from the train, in sub-tile units, how big a tile is on it, and where a drag on it was last.
    pub map: bool, pub pan: (i32, i32), pub zoom: i32, pub drag: Option<(i32, i32)>,
    /// Signals rather than items are on offer.
    pub signs: bool,
}
const ROW: i32 = 28;
/// How tall the window of a locomotive is.
pub const HEIGHT: i32 = 566;
/// Rows of the list over the window that are seen at once.
const SEEN: i32 = 13;
/// Conditions, as the game lists them. The last three are for interrupts only, and the first two for stations only.
const WAITS: [(&str, u8); 18] = [("Time passed", 1), ("Inactivity", 1), ("Full cargo inventory", 3), ("Empty cargo inventory", 3), ("Has cargo", 3), ("Item count", 3), ("Fluid count", 3), ("Fuel full", 3), ("Fuel count, any locomotive", 3), ("Fuel count, all locomotives", 3), ("Passenger present", 3), ("Passenger not present", 3), ("Station is full", 3), ("Station is not full", 3), ("Circuit condition", 3), ("At station", 2), ("Not at station", 2), ("Destination full or no path", 2)];
fn fresh(k: usize) -> What {
    let c = Cond::default();
    match k { 0 => What::Time(30), 1 => What::Idle(5), 2 => What::Full, 3 => What::Empty, 4 => What::Cargo, 5 => What::Items(c), 6 => What::Fluid(c), 7 => What::FullFuel, 8 => What::AnyFuel(c), 9 => What::AllFuel(c), 10 => What::Rider, 11 => What::NoRider, 12 => What::StopFull(String::new()), 13 => What::StopFree(String::new()), 14 => What::Circuit(c), 15 => What::At(String::new()), 16 => What::NotAt(String::new()), _ => What::Stuck }
}
fn kind_of(w: &What) -> usize { match w { What::Time(_) => 0, What::Idle(_) => 1, What::Full => 2, What::Empty => 3, What::Cargo => 4, What::Items(_) => 5, What::Fluid(_) => 6, What::FullFuel => 7, What::AnyFuel(_) => 8, What::AllFuel(_) => 9, What::Rider => 10, What::NoRider => 11, What::StopFull(_) => 12, What::StopFree(_) => 13, What::Circuit(_) => 14, What::At(_) => 15, What::NotAt(_) => 16, What::Stuck => 17 } }
fn cond(w: &mut What) -> Option<&mut Cond> { match w { What::Items(c) | What::Fluid(c) | What::AnyFuel(c) | What::AllFuel(c) | What::Circuit(c) => Some(c), _ => None } }
fn station(w: &mut What) -> Option<&mut String> { match w { What::StopFull(n) | What::StopFree(n) | What::At(n) | What::NotAt(n) => Some(n), _ => None } }
fn terms<'a>(at: Where, orders: &'a mut Vec<Order>, when: &'a mut Vec<Term>) -> Option<&'a mut Vec<Term>> { match at { None => Some(when), Some(k) => orders.get_mut(k).map(|o| &mut o.waits) } }

/// A piece of a name: words, or the picture that something like `[item=iron-ore]` stands for.
pub enum Bit { Text(String), Sign(Sig) }
pub fn bits(p: &Protos, s: &str) -> Vec<Bit> {
    let (mut out, mut rest) = (vec![], s);
    let mut say = String::new();
    while !rest.is_empty() {
        if rest.starts_with('[') { let from = if rest.starts_with("[virtual-signal=]") { 17 } else if rest.starts_with("[virtual-signal=signal-]") { 24 } else { 0 }; if let Some(end) = rest[from..].find(']').map(|k| k + from) { if let Some((k, v)) = rest[1..end].split_once('=') {
            let sig = match k { "item" | "fluid" => p.find_item(v).map(Sig::Item), "entity" => p.ents.iter().find(|e| e.id == v).and_then(|e| e.item).map(Sig::Item).or_else(|| VIRTUAL.iter().position(|x| x.0 == v).map(|i| Sig::Virt(i as u8))), "virtual-signal" => VIRTUAL.iter().position(|x| x.0 == v).map(|i| Sig::Virt(i as u8)).or_else(|| crate::strings::known(p, "virtual", v)), _ => None };
            if let Some(x) = sig { if !say.is_empty() { out.push(Bit::Text(std::mem::take(&mut say))); } out.push(Bit::Sign(x)); rest = &rest[end + 1..]; continue; }
        } } }
        let c = rest.chars().next().unwrap(); say.push(c); rest = &rest[c.len_utf8()..];
    }
    if !say.is_empty() { out.push(Bit::Text(say)); }
    out
}
pub fn token(p: &Protos, s: Sig) -> String { match s { Sig::Item(i) => format!("[{}={}]", if p.fluid(i) { "fluid" } else { "item" }, p.items[i as usize].id), Sig::Virt(v) => format!("[virtual-signal={}]", VIRTUAL[v as usize].0) } }
/// The few letters that stand for a signal without a picture.
pub fn short_sign(v: u8) -> &'static str { match VIRTUAL[v as usize].0 { "everything" => "all", "anything" => "any", "item-parameter" => "item", "fuel-parameter" => "fuel", "fluid-parameter" => "fluid", "signal-parameter" => "sign", s => s } }

impl Ui {
    fn rail(&self) -> &RailUi { &self.more.rail }
    fn train_shown<'a>(&self, g: &'a Game) -> Option<&'a Train> { if let Open::Coach(c) = self.open { g.car_at(c).map(|x| x.0) } else { None } }
    /// The orders on show and, for an interrupt, what sets it off. For a train that is what it waits for at its temporary stop.
    fn orders(&self, g: &Game) -> (Vec<Order>, Vec<Term>) {
        match &self.rail().editing { Some(n) => g.s.trains.interrupts.get(n).map(|i| (i.orders.clone(), i.when.clone())).unwrap_or_default(), None => self.train_shown(g).map(|t| (t.plan.orders.clone(), t.extra.first().map_or(vec![], |o| o.waits.clone()))).unwrap_or_default() }
    }
    fn change(&self, g: &mut Game, f: impl Fn(&mut Vec<Order>, &mut Vec<Term>)) {
        if let Some(n) = &self.rail().editing { if let Some(i) = g.s.trains.interrupts.get_mut(n) { f(&mut i.orders, &mut i.when); } }
        else if let Some(t) = self.train_shown(g).map(|t| t.id) { g.edit_plan(t, |p| f(&mut p.orders, &mut vec![])); if let Some(o) = g.train_mut(t).and_then(|t| t.extra.first_mut()) { f(&mut vec![], &mut o.waits); } }
    }
    fn change_term(&self, g: &mut Game, at: Where, k: usize, f: impl Fn(&mut Term)) { self.change(g, |o, w| if let Some(t) = terms(at, o, w).and_then(|v| v.get_mut(k)) { f(t); }); }
    fn term_shown(&self, g: &Game, at: Where, k: usize) -> Option<Term> { let (mut o, mut w) = self.orders(g); terms(at, &mut o, &mut w)?.get(k).cloned() }

    // ---- what is on the screen ----

    /// The window of a car, `x` and `y` being the corner of its right half.
    pub fn car_window(&self, g: &Game, id: u32, x: i32, y: i32, v: &mut Vec<Elem>) {
        let Some((t, k)) = g.car_at(id) else { return };
        let (p, c) = (&g.p, &t.cars[k]);
        let kind = car_kind(p, c.item).unwrap();
        let lx = x + 11;
        let label = |v: &mut Vec<Elem>, x: i32, y: i32, t: &str| v.push(Elem::Label { x, y, size: 12, bold: false, text: t.into(), c: SOFT });
        let slot = |v: &mut Vec<Elem>, x: i32, y: i32, s: &Stack, hint: Option<Id>, act: Rail| v.push(Elem::Slot { r: R::new(x, y, S, S), item: s.get().or(hint), n: s.n, act: Act::Rail(act), dim: s.n == 0, mark: false });
        let h = if kind == CarKind::Loco { HEIGHT } else { 440 };
        panel(v, R::new(x, y, 432, h), &p.items[c.item as usize].name);
        let mut yy = y + 42;
        let good = !matches!(t.doing, Doing::NoPath | Doing::NoFuel | Doing::Full);
        v.push(Elem::Box { r: R::new(lx, yy + 4, 9, 9), c: if !t.auto { rgb(0xd9a52f) } else if good { GOOD } else { BAD } });
        v.push(Elem::Rich { r: R::new(lx + 16, yy, 392, 18), size: 13, bold: true, text: g.train_status(t), c: TEXT });
        yy += 26;
        for (k, (n, on)) in [("Automatic", true), ("Manual", false)].into_iter().enumerate() { v.push(Elem::Tab { r: R::new(lx + k as i32 * 96, yy, 94, 26), text: n.into(), act: Act::Rail(Rail::Auto(on)), on: t.auto == on }); }
        if kind == CarKind::Loco && g.s.trains.rider != Some(id) { let on = g.s.trains.pilot == Some(id); v.push(Elem::Tab { r: R::new(x + 206, yy, 86, 26), text: if on { "Stop driving" } else { "Drive" }.into(), act: Act::Rail(Rail::Drive), on }); }
        if kind == CarKind::Loco { v.push(Elem::Tab { r: R::new(x + 296, yy, 124, 26), text: if self.rail().map { "Show inventory" } else { "Show map" }.into(), act: Act::Rail(Rail::Side(!self.rail().map)), on: self.rail().map }); }
        yy += 34;
        self.paints(v, lx, yy, c.color, |k| Act::Rail(Rail::Paint(k)));
        if kind == CarKind::Loco { v.push(Elem::Tab { r: R::new(x + 346, yy - 3, 74, 24), text: "As stop".into(), act: Act::Rail(Rail::LikeStop), on: !c.painted }); }
        yy += 26;
        match kind {
            CarKind::Loco => {
                label(v, lx, yy + 12, "Fuel");
                for (i, s) in c.fuel.iter().enumerate() { slot(v, lx + 44 + i as i32 * (S + 2), yy, s, None, Rail::Fuel(i)); }
                v.push(Elem::Bar { r: R::new(lx + 184, yy + 14, 224, 12), k: if c.energy_max > 0 { (c.energy * 100 / c.energy_max) as i32 } else { 0 }, c: rgb(0xf2a03d) });
                yy += 50;
                self.schedule(g, t, x, yy, y + h, v);
            }
            CarKind::Cargo => {
                let open = c.limit.map_or(c.slots.len(), |k| k as usize);
                for (i, s) in c.slots.iter().enumerate() {
                    let r = R::new(lx + (i as i32 % 10) * (S + 1), yy + (i as i32 / 10) * (S + 1), S, S);
                    v.push(Elem::Slot { r, item: s.get().or(c.sieve[i]), n: s.n, act: Act::Rail(Rail::Slot(i)), dim: s.n == 0, mark: c.sieve[i].is_some() });
                    if i >= open { v.push(Elem::Box { r: R::new(r.x + 1, r.y + 1, S - 2, S - 2), c: [200, 50, 40, 90] }); }
                }
                yy += 4 * (S + 1) + 6;
                v.push(Elem::Glyph { r: R::new(lx, yy, 34, 34), g: Glyph::Decon, act: Act::Rail(Rail::Limit), on: self.limiting, tip: "Limit the slots machines may fill" });
                label(v, lx + 43, yy + 9, &if self.limiting { "Click the first slot to close to machines.  Here again: no limit".to_string() } else if open < c.slots.len() { format!("Machines fill only the first {open} slots.  Right-click: no limit") } else { "Machines may fill every slot".to_string() });
                label(v, lx, yy + 44, "Middle-click a slot to keep it for one item");
            }
            CarKind::Fluid => {
                let cap = p.items[c.item as usize].vehicle.as_ref().unwrap().fluid;
                let some = c.fl.1 > 0;
                v.push(Elem::Slot { r: R::new(lx, yy, S, S), item: some.then_some(c.fl.0), n: 0, act: Act::Panel, dim: false, mark: false });
                v.push(Elem::Label { x: lx + S + 12, y: yy, size: 13, bold: true, text: if some { p.items[c.fl.0 as usize].name.clone() } else { "Empty".into() }, c: TEXT });
                label(v, lx + S + 12, yy + 20, &format!("{} of {cap}", c.fl.1 / 1000));
                yy += 52;
                v.push(Elem::Bar { r: R::new(lx, yy, 410, 14), k: (c.fl.1 / 10 / cap.max(1)) as i32, c: rgb(0x6fc7ff) });
                v.push(Elem::Button { r: R::new(lx, yy + 26, 100, 28), text: "Flush".into(), act: Act::Rail(Rail::Flush), on: some });
                label(v, lx + 112, yy + 33, "The fluid is lost");
                label(v, lx, yy + 70, "Pumps beside a standing train fill and empty it");
            }
            CarKind::Gun => {
                label(v, lx, yy + 12, "Shells"); slot(v, lx + 52, yy, &c.slots[0], None, Rail::Slot(0));
                v.push(Elem::Tab { r: R::new(lx, yy + 52, 250, 26), text: if c.held { "Finds targets by itself: off" } else { "Finds targets by itself: on" }.into(), act: Act::Rail(Rail::Guns), on: !c.held });
                label(v, lx, yy + 88, "It fires only while the train stands");
            }
        }
    }
    /// Swatches of paint: none, then twelve colors.
    fn paints(&self, v: &mut Vec<Elem>, x: i32, y: i32, now: Option<[u8; 3]>, act: impl Fn(Option<u8>) -> Act) {
        v.push(Elem::Label { x, y: y + 1, size: 12, bold: false, text: "Color".into(), c: SOFT });
        for k in 0..PAINTS.len() {
            let r = R::new(x + 44 + k as i32 * 22, y, 19, 19);
            let c = PAINTS[k];
            let on = now == Some(c) || (now.is_none() && k == 0);
            v.push(Elem::Area { r, act: act(if k == 0 { None } else { Some(k as u8) }) });
            v.push(Elem::Box { r, c: if on { TEXT } else { rgb(0x14181b) } });
            v.push(Elem::Box { r: R::new(r.x + 2, r.y + 2, 15, 15), c: [c[0], c[1], c[2], 255] });
        }
        // Any other color, mixed from red, green and blue.
        let own = now.filter(|c| !PAINTS.contains(c));
        let r = R::new(x + 44 + PAINTS.len() as i32 * 22, y, 19, 19);
        v.push(Elem::Area { r, act: Act::Rail(Rail::Open(Menu::Color)) });
        v.push(Elem::Box { r, c: if own.is_some() { TEXT } else { rgb(0x14181b) } });
        if let Some(c) = own { v.push(Elem::Box { r: R::new(r.x + 2, r.y + 2, 15, 15), c: [c[0], c[1], c[2], 255] }); } else { for (k, c) in [0xd04040, 0x40b050, 0x4060d0].into_iter().enumerate() { v.push(Elem::Box { r: R::new(r.x + 2 + k as i32 * 5, r.y + 2, 5, 15), c: rgb(c) }); } }
    }
    /// The schedule, or an interrupt in its place.
    fn schedule(&self, g: &Game, t: &Train, x: i32, top: i32, bottom: i32, v: &mut Vec<Elem>) {
        let ui = self.rail();
        let lx = x + 11;
        let act = Act::Rail;
        let tab = |v: &mut Vec<Elem>, r: R, t: &str, a: Rail, on: bool| v.push(Elem::Tab { r, text: t.into(), act: act(a), on });
        let mut top = top;
        match &ui.editing {
            Some(n) => {
                v.push(Elem::Rich { r: R::new(lx, top + 4, 300, 18), size: 13, bold: true, text: format!("Interrupt: {n}"), c: TEXT });
                v.push(Elem::Button { r: R::new(x + 340, top, 80, 26), text: "Done".into(), act: act(Rail::Done), on: true });
            }
            None => {
                let name = t.group.clone().map_or("Not in a group".into(), |n| format!("Group: {n} ({})", g.train_groups().get(&n).copied().unwrap_or(1)));
                v.push(Elem::Rich { r: R::new(lx, top + 4, 250, 18), size: 13, bold: true, text: name, c: TEXT });
                if t.group.is_some() { tab(v, R::new(x + 262, top, 60, 26), "Leave", Rail::LeaveGroup, false); }
                tab(v, R::new(x + 326, top, 94, 26), "Set group", Rail::Open(Menu::Groups), false);
            }
        }
        top += 32;
        let clip = R::new(x + 4, top, 424, bottom - top - 6);
        v.push(Elem::Box { r: clip, c: rgb(0x20272d) });
        v.push(Elem::Clip(Some(clip)));
        let mut y = top + 4 - ui.roll * ROW;
        let (orders, when) = self.orders(g);
        if ui.editing.is_some() {
            v.push(Elem::Label { x: lx, y: y + 5, size: 12, bold: true, text: "Cuts in when".into(), c: ACCENT }); y += ROW;
            self.waits(g, &when, None, x, &mut y, None, v);
            v.push(Elem::Label { x: lx, y: y + 5, size: 12, bold: true, text: "Then goes to".into(), c: ACCENT }); y += ROW;
        } else {
            for (k, o) in t.extra.iter().enumerate() {
                v.push(Elem::Box { r: R::new(x + 6, y, 420, ROW - 2), c: if k == 0 && t.auto { rgb(0x2f6f68) } else { rgb(0x4a4030) } });
                v.push(Elem::Rich { r: R::new(lx + 28, y + 5, 330, 18), size: 12, bold: true, text: match &o.to { Place::Named(n) => format!("{n}  (for now)"), Place::Spot(_) => "A spot on the track  (for now)".into() }, c: TEXT });
                tab(v, R::new(x + 400, y + 2, 22, 22), "x", Rail::DropExtra(k), false); y += ROW;
                // What it waits for there can be changed while it is the next one.
                if k == 0 { self.waits(g, &o.waits, None, x, &mut y, (t.auto && t.doing == Doing::Stop).then_some(t), v); }
            }
        }
        for (k, o) in orders.iter().enumerate() {
            let now = ui.editing.is_none() && t.at == k && t.extra.is_empty();
            v.push(Elem::Box { r: R::new(x + 6, y, 420, ROW - 2), c: if now { rgb(0x2f6f68) } else { rgb(0x39434c) } });
            if ui.editing.is_none() { tab(v, R::new(x + 9, y + 2, 26, 22), "▶", Rail::Go(k), now && t.auto); }
            let name = match &o.to { Place::Named(n) => n.clone(), Place::Spot(_) => "A spot on the track".into() };
            let lost = matches!(&o.to, Place::Named(n) if !g.stops().any(|s| s.1.name == *n) && !n.contains("-parameter]"));
            v.push(Elem::Area { r: R::new(x + 38, y + 1, 300, ROW - 4), act: act(Rail::Open(Menu::Order(k))) });
            v.push(Elem::Rich { r: R::new(x + 42, y + 5, 296, 18), size: 13, bold: true, text: if lost { format!("{name}  (no such stop)") } else { name }, c: if lost { BAD } else { TEXT } });
            if k > 0 { tab(v, R::new(x + 350, y + 2, 22, 22), "↑", Rail::Shift(k, true), false); }
            if k + 1 < orders.len() { tab(v, R::new(x + 375, y + 2, 22, 22), "↓", Rail::Shift(k, false), false); }
            tab(v, R::new(x + 400, y + 2, 22, 22), "x", Rail::Drop(k), false);
            y += ROW;
            let at_it = now && t.auto && t.doing == Doing::Stop;
            self.waits(g, &o.waits, Some(k), x, &mut y, at_it.then_some(t), v);
        }
        v.push(Elem::Button { r: R::new(lx, y + 1, 150, 24), text: "+ Add station".into(), act: act(Rail::Open(Menu::NewOrder)), on: true }); y += ROW + 4;
        if let Some(n) = &ui.editing {
            let on = g.s.trains.interrupts.get(n).map_or(false, |i| i.inside);
            tab(v, R::new(lx, y, 300, 24), if on { "May cut into other interrupts: yes" } else { "May cut into other interrupts: no" }, Rail::Inside, on);
        } else {
            for (k, n) in t.plan.interrupts.iter().enumerate() {
                v.push(Elem::Box { r: R::new(x + 6, y, 420, ROW - 2), c: rgb(0x4a3f52) });
                v.push(Elem::Area { r: R::new(x + 8, y + 1, 330, ROW - 4), act: act(Rail::Edit(k)) });
                v.push(Elem::Rich { r: R::new(x + 14, y + 5, 320, 18), size: 12, bold: true, text: format!("Interrupt: {n}  (click to edit)"), c: TEXT });
                if k > 0 { tab(v, R::new(x + 350, y + 2, 22, 22), "↑", Rail::Raise(k, true), false); }
                if k + 1 < t.plan.interrupts.len() { tab(v, R::new(x + 375, y + 2, 22, 22), "↓", Rail::Raise(k, false), false); }
                tab(v, R::new(x + 400, y + 2, 22, 22), "x", Rail::Forget(k), false); y += ROW;
            }
            v.push(Elem::Button { r: R::new(lx, y + 1, 150, 24), text: "+ Add interrupt".into(), act: act(Rail::Open(Menu::Interrupts)), on: true });
        }
        v.push(Elem::Clip(None));
    }
    /// Rows for the conditions of one order, or those that set off an interrupt. With a train that is waiting on them, those that hold are green.
    fn waits(&self, g: &Game, list: &[Term], at: Where, x: i32, y: &mut i32, live: Option<&Train>, v: &mut Vec<Elem>) {
        let act = Act::Rail;
        for (k, t) in list.iter().enumerate() {
            let yy = *y;
            let inner = if k > 0 && !t.or { 14 } else { 0 };
            if k > 0 { v.push(Elem::Tab { r: R::new(x + 18 + inner, yy + 2, 36, 22), text: if t.or { "or" } else { "and" }.into(), act: act(Rail::Or(at, k)), on: t.or }); }
            let lx = x + 60 + inner;
            let wide = if list.len() > 1 { 300 } else { 336 };
            if k > 0 { v.push(Elem::Tab { r: R::new(x + 362, yy + 2, 18, 22), text: "↑".into(), act: act(Rail::Move(at, k, true)), on: false }); }
            if k + 1 < list.len() { v.push(Elem::Tab { r: R::new(x + 381, yy + 2, 18, 22), text: "↓".into(), act: act(Rail::Move(at, k, false)), on: false }); }
            v.push(Elem::Box { r: R::new(lx, yy, wide - inner, ROW - 2), c: if live.map_or(false, |x| g.term(x, &t.what, None, false)) { rgb(0x2c5a43) } else { rgb(0x2b333b) } });
            let word = |v: &mut Vec<Elem>, t: &str| v.push(Elem::Label { x: lx + 6, y: yy + 5, size: 12, bold: false, text: t.into(), c: TEXT });
            let field = |v: &mut Vec<Elem>, r: R, n: String| { let f = Field::Rail(Box_::Number(at, k)); let on = self.field == Some(f); v.push(Elem::Field { r, text: if on { self.search.clone() } else { n }, hint: "0", field: f, on, all: self.all }); };
            match &t.what {
                What::Time(s) | What::Idle(s) => { word(v, if matches!(t.what, What::Time(_)) { "Time passed" } else { "Inactivity" }); field(v, R::new(lx + 160, yy + 2, 60, 22), s.to_string()); v.push(Elem::Label { x: lx + 226, y: yy + 5, size: 12, bold: false, text: "seconds".into(), c: SOFT }); }
                What::Items(c) | What::Fluid(c) | What::AnyFuel(c) | What::AllFuel(c) | What::Circuit(c) => {
                    word(v, match t.what { What::Items(_) => "Items", What::Fluid(_) => "Fluid", What::AnyFuel(_) => "Fuel, any loco", What::AllFuel(_) => "Fuel, all locos", _ => "Circuit" });
                    self.sign(v, R::new(lx + 110, yy, 26, 26), c.left, Rail::Open(Menu::Signal(at, k, false)));
                    v.push(Elem::Tab { r: R::new(lx + 140, yy + 2, 30, 22), text: c.cmp.sign().into(), act: act(Rail::Cmp(at, k)), on: false });
                    match c.right { Value::Num(n) => field(v, R::new(lx + 174, yy + 2, 80, 22), n.to_string()), Value::Sig(s) => self.sign(v, R::new(lx + 174, yy, 26, 26), Some(s), Rail::Open(Menu::Signal(at, k, true))) }
                    if matches!(t.what, What::Circuit(_)) { v.push(Elem::Tab { r: R::new(lx + 256, yy + 2, 28, 22), text: if matches!(c.right, Value::Num(_)) { "sig" } else { "123" }.into(), act: act(Rail::Swap(at, k)), on: false }); }
                }
                What::StopFull(n) | What::StopFree(n) | What::At(n) | What::NotAt(n) => {
                    word(v, WAITS[kind_of(&t.what)].0);
                    v.push(Elem::Tab { r: R::new(lx + 130, yy + 2, 168 - inner, 22), text: if n.is_empty() { "choose a station".into() } else { String::new() }, act: act(Rail::Open(Menu::Station(at, k))), on: false });
                    if !n.is_empty() { v.push(Elem::Rich { r: R::new(lx + 136, yy + 5, 158 - inner, 18), size: 12, bold: true, text: n.clone(), c: TEXT }); }
                }
                w => word(v, WAITS[kind_of(w)].0),
            }
            v.push(Elem::Tab { r: R::new(x + 400, yy + 2, 22, 22), text: "x".into(), act: act(Rail::DropWait(at, k)), on: false });
            *y += ROW;
        }
        v.push(Elem::Tab { r: R::new(x + 60, *y + 1, 170, 22), text: "+ Add condition".into(), act: act(Rail::Open(Menu::Waits(at))), on: false });
        if list.is_empty() && (at.is_some() || self.rail().editing.is_none()) { v.push(Elem::Label { x: x + 238, y: *y + 4, size: 12, bold: false, text: "None: it passes through".into(), c: SOFT }); }
        *y += ROW;
    }
    /// A slot for an item, a fluid or a signal.
    fn sign(&self, v: &mut Vec<Elem>, r: R, s: Option<Sig>, a: Rail) { v.push(Elem::Circuit(crate::circuit_view::Bit::Sign { r, sig: s, n: None, act: Act::Rail(a), mark: false })); }

    /// What the list over the window offers, by name.
    fn choices(&self, g: &Game) -> Vec<(String, String)> {
        let words = self.search.to_lowercase();
        let all: Vec<(String, String)> = match self.rail().menu {
            Some(Menu::NewOrder | Menu::Order(_) | Menu::Station(..)) => g.stop_names().into_iter().map(|(n, k)| (n, if k == 1 { "1 stop".into() } else { format!("{k} stops") })).collect(),
            Some(Menu::Groups) => g.train_groups().into_iter().map(|(n, k)| (n, if k == 1 { "1 train".into() } else { format!("{k} trains") })).collect(),
            Some(Menu::Interrupts) => { let has = self.train_shown(g).map(|t| t.plan.interrupts.clone()).unwrap_or_default(); g.s.trains.interrupts.keys().filter(|n| !has.contains(n)).map(|n| (n.clone(), String::new())).collect() }
            _ => vec![],
        };
        all.into_iter().filter(|n| n.0.to_lowercase().contains(&words)).collect()
    }
    fn wait_kinds(&self) -> Vec<usize> { let at = if self.rail().menu == Some(Menu::Waits(None)) && self.rail().editing.is_some() { 2 } else { 1 }; (0..WAITS.len()).filter(|k| WAITS[*k].1 & at != 0).collect() }
    pub fn rail_menu(&self, g: &Game, v: &mut Vec<Elem>) {
        let Some(m) = self.rail().menu else { return };
        let act = Act::Rail;
        v.push(Elem::Area { r: R::new(0, 0, self.w, self.h), act: Act::Panel });
        if m == Menu::Color {
            let c = self.color_shown(g);
            let b = self.mix_box(0);
            v.push(Elem::Panel { r: R::new(b.x - 80, b.y - 56, 400, 190), title: "Mix a color".into() });
            for (k, (n, on)) in [("Red", [c[0], 0, 0, 255]), ("Green", [0, c[1], 0, 255]), ("Blue", [0, 0, c[2], 255])].into_iter().enumerate() {
                let r = self.mix_box(k);
                v.push(Elem::Label { x: r.x - 66, y: r.y + 2, size: 12, bold: true, text: n.into(), c: TEXT });
                v.push(Elem::Area { r, act: act(Rail::Mix(k)) });
                v.push(Elem::Bar { r, k: c[k] as i32 * 100 / 255, c: on });
                v.push(Elem::Label { x: r.x + r.w + 8, y: r.y + 2, size: 12, bold: false, text: c[k].to_string(), c: SOFT });
            }
            let r = self.mix_box(3);
            v.push(Elem::Label { x: r.x - 66, y: r.y, size: 12, bold: false, text: "Click a bar to set how much".into(), c: SOFT });
            v.push(Elem::Box { r: R::new(r.x + 160, r.y - 4, 96, 24), c: [c[0], c[1], c[2], 255] });
            v.push(close(b.x + 316, b.y - 56));
            return;
        }
        if let Menu::Signal(..) | Menu::Sieve(_) | Menu::NameIcon | Menu::Answer(_) | Menu::Picture(_) = m {
            // A recipe that is asked for is one its machines can make.
            let makes = if let Menu::Answer(k) = m { self.more.asking.as_ref().and_then(|a| if let crate::plans::Asked::Item(i) = a.print.params.get(k)?.what { a.print.makeable(&g.p, i) } else { None }) } else { None };
            let (x, y) = ((self.w - 432) / 2, 90);
            v.push(Elem::Panel { r: R::new(x, y, 432, 480), title: match m { Menu::Sieve(_) => "What to keep this slot for", _ if makes.is_some() => "Choose a recipe", _ => "Choose a signal" }.into() });
            let signs = makes.is_none() && !matches!(m, Menu::Sieve(_)) && !matches!(self.wanted(g), Some((false, _)));
            if signs { for (k, (n, on)) in [("Items and fluids", false), ("Signals", true)].into_iter().enumerate() { v.push(Elem::Tab { r: R::new(x + 11 + k as i32 * 142, y + 40, 140, 26), text: n.into(), act: if self.rail().signs == on { Act::Panel } else { act(Rail::Signs) }, on: self.rail().signs == on }); } }
            if signs && self.rail().signs {
                let wild = self.rail().editing.is_some();
                for (n, k) in (0..VIRTUAL.len()).filter(|k| wild || !VIRTUAL[*k].0.ends_with("-parameter")).enumerate() { self.sign(v, R::new(x + 11 + (n as i32 % 14) * 29, y + 76 + (n as i32 / 14) * 29, 28, 28), Some(Sig::Virt(k as u8)), Rail::Sign(Sig::Virt(k as u8))); }
            } else {
                let only = self.wanted(g).map(|w| w.1);
                let list: Vec<(Id, usize)> = (0..g.p.raw_items as Id).filter(|i| { let it = &g.p.items[*i as usize]; if let Some(l) = &makes { return l.contains(i); } match only { Some(5) => !it.fluid, Some(6) => it.fluid, Some(8 | 9) => it.fuel_j > 0 && it.fuel_kind != "nuclear", _ => !matches!(m, Menu::Sieve(_)) || !it.fluid } }).map(|i| (i, i as usize)).collect();
                self.shelves(g, x + 11, y + 74, 328, v, list, &|i| g.p.items[i].name.clone(), &mut |i, _, r, v| v.push(Elem::Slot { r, item: Some(i), n: 0, act: act(Rail::Sign(Sig::Item(i))), dim: false, mark: false }));
                // The four signs that stand for whatever there is.
                if self.rail().editing.is_some() { if let Some(k) = match only { Some(5) => Some(0), Some(6) => Some(2), Some(8 | 9) => Some(1), _ => None } { let s = Sig::virt(WILD[k]); self.sign(v, R::new(x + 232, y + 108, 24, 24), Some(s), Rail::Sign(s)); v.push(Elem::Label { x: x + 262, y: y + 111, size: 12, bold: false, text: "Whichever there is".into(), c: SOFT }); } }
            }
            v.push(close(x + 428, y));
            return;
        }
        let (w, h) = (360, 96 + SEEN * ROW);
        let (x, y) = ((self.w - w) / 2, 70);
        let waits = matches!(m, Menu::Waits(_));
        v.push(Elem::Panel { r: R::new(x, y, w, h), title: match m { Menu::Waits(_) => "Choose a condition", Menu::Interrupts => "Choose or name an interrupt", Menu::Groups => "Choose or name a group", _ => "Choose a station" }.into() });
        v.push(close(x + w - 4, y));
        let rows = |n: usize| { let from = self.rail().menu_roll.clamp(0, (n as i32 - SEEN).max(0)) as usize; from..n.min(from + SEEN as usize) };
        if waits {
            let k = self.wait_kinds();
            for (i, n) in rows(k.len()).enumerate() { v.push(Elem::Tab { r: R::new(x + 11, y + 42 + i as i32 * ROW, w - 22, ROW - 2), text: WAITS[k[n]].0.into(), act: act(Rail::Wait(k[n])), on: false }); }
            if k.len() > SEEN as usize { v.push(Elem::Label { x: x + 11, y: y + h - 28, size: 11, bold: false, text: "Scroll for more".into(), c: SOFT }); }
            return;
        }
        v.push(Elem::Field { r: R::new(x + 11, y + 42, w - 22, 24), text: self.search.clone(), hint: if matches!(m, Menu::Interrupts | Menu::Groups) { "Type a name" } else { "Search" }, field: Field::Search, on: self.field == Some(Field::Search), all: self.all });
        let list = self.choices(g);
        let mut yy = y + 72;
        for n in rows(list.len()) {
            let r = R::new(x + 11, yy, w - 22, ROW - 2);
            v.push(Elem::Tab { r, text: String::new(), act: act(Rail::Name(n)), on: false });
            v.push(Elem::Rich { r: R::new(r.x + 8, yy + 5, w - 110, 18), size: 12, bold: true, text: list[n].0.clone(), c: TEXT });
            v.push(Elem::Label { x: r.x + w - 90, y: yy + 5, size: 11, bold: false, text: list[n].1.clone(), c: SOFT });
            yy += ROW;
        }
        let typed = self.search.trim();
        if !typed.is_empty() && !list.iter().any(|n| n.0 == typed) && yy < y + h - 20 { v.push(Elem::Button { r: R::new(x + 11, yy, w - 22, ROW - 2), text: format!("{} \"{typed}\"", if matches!(m, Menu::Interrupts | Menu::Groups) { "New:" } else { "Use the name" }), act: act(Rail::Typed), on: true }); }
        else if list.is_empty() { v.push(Elem::Label { x: x + 14, y: yy + 4, size: 12, bold: false, text: match m { Menu::Interrupts => "Type a name for the first interrupt", Menu::Groups => "Type a name for the first group", _ => "There is no train stop beside any track yet" }.into(), c: SOFT }); }
        else if list.len() > SEEN as usize { v.push(Elem::Label { x: x + 11, y: y + h - 18, size: 11, bold: false, text: "Scroll for more".into(), c: SOFT }); }
    }
    fn color_shown(&self, g: &Game) -> [u8; 3] { match self.open { Open::Coach(id) => g.coach(id).and_then(|c| c.color), Open::Entity(id) => g.halt(id).and_then(|h| h.color), _ => None }.unwrap_or(PAINT) }
    fn mix_box(&self, k: usize) -> R { R::new((self.w - 400) / 2 + 80, 200 + 34 * k as i32, 256, 20) }
    /// For the signal being chosen: whether it may be any signal, and the kind of condition.
    fn wanted(&self, g: &Game) -> Option<(bool, usize)> { if let Some(Menu::Signal(at, k, _)) = self.rail().menu { let n = kind_of(&self.term_shown(g, at, k)?.what); Some((n == 14, n)) } else { None } }

    /// The settings of a stop, below the facts in its window. Returns where the next thing goes.
    pub fn stop_window(&self, g: &Game, e: &Ent, x: i32, y: i32, v: &mut Vec<Elem>) -> i32 {
        let Some(h) = &e.setup.stop else { return y };
        let lx = x + 14;
        let mut y = y;
        let label = |v: &mut Vec<Elem>, x: i32, y: i32, t: &str| v.push(Elem::Label { x, y, size: 12, bold: false, text: t.into(), c: SOFT });
        let field = |v: &mut Vec<Elem>, r: R, b: Box_, now: String, hint: &'static str| { let f = Field::Rail(b); let on = self.field == Some(f); v.push(Elem::Field { r, text: if on { self.search.clone() } else { now }, hint, field: f, on, all: self.all }); };
        label(v, lx, y + 5, "Name");
        field(v, R::new(lx + 60, y, 306, 26), Box_::StopName, h.name.clone(), "Name");
        v.push(Elem::Tab { r: R::new(lx + 370, y, 36, 26), text: "+ ◆".into(), act: Act::Rail(Rail::Open(Menu::NameIcon)), on: false });
        y += 30;
        label(v, lx + 60, y, "Enter: this stop.  Ctrl+Enter: every stop of that name"); y += 22;
        self.paints(v, lx, y, h.color, |k| Act::Rail(Rail::StopPaint(k))); y += 28;
        let told = |op: Op| e.setup.circuit.as_ref().map_or(false, |c| c.has(op)) && g.wired(e.id);
        v.push(Elem::Tab { r: R::new(lx, y, 150, 26), text: if h.limit.is_some() { "Train limit: on" } else { "Train limit: off" }.into(), act: Act::Rail(Rail::LimitOn), on: h.limit.is_some() });
        if told(Op::SetLimit) { label(v, lx + 160, y + 5, &format!("{} by the wires", g.stop_limit(e.id).unwrap_or(0))); } else if h.limit.is_some() { field(v, R::new(lx + 156, y, 60, 26), Box_::StopLimit, h.limit.unwrap().to_string(), "0"); }
        label(v, lx + 236, y + 5, "Priority");
        if told(Op::SetPriority) { label(v, lx + 296, y + 5, &format!("{} by the wires", g.stop_priority(e.id))); } else { field(v, R::new(lx + 296, y, 60, 26), Box_::StopPriority, h.priority.to_string(), "50"); }
        y += 34;
        let list: Vec<&Train> = g.s.trains.list.iter().filter(|t| t.stop == Some(e.id) || t.plan.orders.iter().any(|o| o.to == Place::Named(h.name.clone()))).collect();
        label(v, lx, y, &match list.len() { 0 => "No train's schedule has this name".into(), 1 => "1 train comes to stops of this name".to_string(), n => format!("{n} trains come to stops of this name") });
        y += 20;
        for t in list.iter().take(5) { self.train_row(g, t, R::new(lx, y, 406, ROW - 2), v); y += ROW; }
        y + 6
    }
    fn train_row(&self, g: &Game, t: &Train, r: R, v: &mut Vec<Elem>) {
        v.push(Elem::Tab { r, text: String::new(), act: Act::Rail(Rail::Train(t.id)), on: false });
        for (k, c) in t.cars.iter().take(6).enumerate() { v.push(Elem::Icon { r: R::new(r.x + 4 + k as i32 * 21, r.y + 3, 20, 20), item: c.item }); }
        let x = 10 + t.cars.len().min(6) as i32 * 21;
        v.push(Elem::Rich { r: R::new(r.x + x, r.y + 5, r.w - x - 4, 18), size: 12, bold: false, text: format!("{}{}", if t.cars.len() > 6 { format!("+{}  ", t.cars.len() - 6) } else { String::new() }, g.train_status(t)), c: if t.auto && matches!(t.doing, Doing::NoPath | Doing::NoFuel | Doing::Full) { BAD } else { TEXT } });
    }
    /// All trains there are.
    pub fn trains_window(&self, g: &Game, v: &mut Vec<Elem>) {
        let n = g.s.trains.list.len();
        let h = 520;
        let (x, y) = self.place(620, h);
        panel(v, R::new(x, y, 620, h), &if n == 1 { "Trains: 1".to_string() } else { format!("Trains: {n}") });
        v.push(close(x + 616, y));
        if n == 0 { v.push(Elem::Label { x: x + 14, y: y + 44, size: 12, bold: false, text: "No trains yet.  Lay rails and place a locomotive on them".into(), c: SOFT }); }
        let mut list: Vec<&Train> = g.s.trains.list.iter().collect();
        list.sort_by_key(|t| (t.group.is_none(), t.group.clone(), t.id));
        let seen = (h - 50) / ROW;
        let from = self.rail().roll.clamp(0, (n as i32 - seen).max(0)) as usize;
        for (i, t) in list.iter().skip(from).take(seen as usize).enumerate() {
            let yy = y + 42 + i as i32 * ROW;
            self.train_row(g, t, R::new(x + 11, yy, 440, ROW - 2), v);
            v.push(Elem::Rich { r: R::new(x + 460, yy + 5, 150, 18), size: 12, bold: false, text: t.group.clone().unwrap_or_else(|| "no group".into()), c: SOFT });
        }
    }

    // ---- input ----

    pub fn open_menu(&mut self, m: Menu) {
        let ui = &mut self.more.rail;
        ui.menu = Some(m); ui.menu_roll = 0; ui.signs = false;
        self.search.clear(); self.all = false;
        // Names can be typed at once.
        self.field = if matches!(m, Menu::NewOrder | Menu::Order(_) | Menu::Station(..) | Menu::Interrupts | Menu::Groups) { Some(Field::Search) } else { None };
    }
    pub fn shut_menu(&mut self) { self.more.rail.menu = None; self.search.clear(); self.field = None; self.all = false; }
    pub fn rail_scroll(&mut self, g: &Game, by: i32) {
        let over_map = self.more.rail.map && self.train_shown(g).is_some() && self.under_map();
        let n = match self.more.rail.menu { Some(Menu::Waits(_)) => self.wait_kinds().len(), _ => self.choices(g).len() } as i32;
        let (orders, when) = self.orders(g);
        let rows = match self.open { Open::Trains => g.s.trains.list.len() as i32 - 10, _ => orders.iter().map(|o| 2 + o.waits.len() as i32).sum::<i32>() + when.len() as i32 + self.train_shown(g).map_or(0, |t| t.plan.interrupts.len() + t.extra.len()) as i32 - 6 };
        let ui = &mut self.more.rail;
        if ui.menu.is_some() { ui.menu_roll = (ui.menu_roll + by).clamp(0, (n - SEEN).max(0)); }
        else if over_map { ui.zoom = (ui.zoom_now() - by).clamp(1, 10); }
        else { ui.roll = (ui.roll + by).clamp(0, rows.max(0)); }
    }
    /// Where the map lies in a locomotive's window.
    pub fn map_box(&self) -> R { let (x, y) = self.place(868, HEIGHT); R::new(x + 8, y + 38, 416, HEIGHT - 70) }
    fn under_map(&self) -> bool { self.map_box().has(self.mouse) }
    /// The point of the world at a point of that map.
    pub fn rail_map_at(&self, g: &Game, m: (i32, i32)) -> Option<(i32, i32)> {
        let c = self.rail_map_middle(g)?; let (r, z) = (self.map_box(), self.rail().zoom_now());
        Some((c.0 + (m.0 - r.x - r.w / 2) * T / z, c.1 + (m.1 - r.y - r.h / 2) * T / z))
    }
    pub fn rail_map_middle(&self, g: &Game) -> Option<(i32, i32)> { let Open::Coach(id) = self.open else { return None }; let s = g.yard.spots.values().flatten().find(|s| s.id == id)?; Some((s.x - self.rail().pan.0, s.y - self.rail().pan.1)) }
    pub fn map_panel(&self, x: i32, y: i32, v: &mut Vec<Elem>) {
        panel(v, R::new(x, y, 432, HEIGHT), "Map");
        let r = self.map_box();
        v.push(Elem::RailMap { r });
        v.push(Elem::Area { r, act: Act::Rail(Rail::Map) });
        v.push(Elem::Label { x: x + 11, y: y + HEIGHT - 24, size: 11, bold: false, text: "Ctrl+click track or a stop: go there now.  Shift+click a stop: add it".into(), c: SOFT });
    }
    /// Is a name being typed that Enter takes as it is?
    pub fn naming(&self) -> bool { self.field == Some(Field::Search) && matches!(self.more.rail.menu, Some(Menu::Interrupts | Menu::Groups | Menu::NewOrder | Menu::Station(..))) && !self.search.trim().is_empty() }
    /// A click on the map opens the stop or train there.
    pub fn map_pick(&mut self, g: &Game) -> bool {
        if g.s.player.tool != crate::plans::Tool::None { return false; }
        let (x, y) = self.to_world(g, self.mouse);
        let k = (8 * T / self.map_zoom).max(T);
        let near = |a: i32, b: i32| (a - x).abs().max((b - y).abs());
        let stop = g.stops().filter_map(|(id, _)| { let e = g.s.world.get(id)?; Some((near(e.x * T + T, e.y * T + T), id)) }).min().filter(|d| d.0 < k);
        let car = g.yard.spots.values().flatten().map(|s| (near(s.x, s.y), s.id)).min().filter(|d| d.0 < k + T);
        match (stop, car) { (Some(s), c) if c.map_or(true, |c| s.0 <= c.0) => self.show(Open::Entity(s.1)), (_, Some(c)) => { let id = g.car_at(c.1).and_then(|(t, _)| t.cars.iter().find(|c| car_kind(&g.p, c.item) == Some(CarKind::Loco)).map(|c| c.id)).unwrap_or(c.1); self.show(Open::Coach(id)); } _ => return false }
        true
    }
    /// A click with Ctrl or Shift on a map: send the train there, or add the stop to its schedule.
    pub fn map_order(&mut self, g: &mut Game, train: u32, at: (i32, i32)) {
        let reach = |zoom: i32| (12 / zoom.max(1)).max(2);
        let k = reach(if self.more.chart { self.map_zoom } else { self.more.rail.zoom_now() });
        let stop = g.stops().filter_map(|(id, h)| { let e = g.s.world.get(id)?; let d = (e.x * T + T - at.0).abs().max((e.y * T + T - at.1).abs()); (d < k * T).then(|| (d, id, h.name.clone())) }).min();
        if self.shift && !self.ctrl {
            let Some((_, _, n)) = stop else { g.say("Shift+click a train stop to add it to the schedule"); return };
            g.edit_plan(train, |p| p.orders.push(Order { to: Place::Named(n.clone()), waits: vec![Term { or: false, what: What::Time(30) }] }));
            g.say(format!("Added {n} to the schedule"));
            return;
        }
        if let Some((_, _, n)) = stop { g.send_to(train, Place::Named(n)); return; }
        let q = ((at.0 as i64) << 8, (at.1 as i64) << 8);
        let (tx, ty) = (at.0.div_euclid(T), at.1.div_euclid(T));
        let ids = crate::train_view::within(g, tx - k, ty - k, tx + k, ty + k);
        let near_by = ids.iter().filter_map(|i| { let e = g.s.world.get(*i)?; let (d, along) = near(e.dir, e.x, e.y, q); Some((d, *i, along * 2 > g.net.len(*i))) }).min();
        match near_by { Some((_, i, far)) => { let e = g.s.world.get(i).unwrap(); let j = end_of(e.dir, e.x, e.y, far); g.send_to_spot(train, j); } None => g.say("There is no track there") }
    }

    fn put_term(&mut self, g: &mut Game, at: Where, what: What) {
        self.change(g, |o, w| if let Some(v) = terms(at, o, w) { v.push(Term { or: false, what: what.clone() }); });
        let (mut o, mut w) = self.orders(g);
        let k = terms(at, &mut o, &mut w).map_or(0, |v| v.len()).saturating_sub(1);
        self.shut_menu();
        match kind_of(&what) { 5 | 6 | 8 | 9 | 14 => self.open_menu(Menu::Signal(at, k, false)), 12 | 13 | 15 | 16 => self.open_menu(Menu::Station(at, k)), _ => {} }
    }
    fn chosen(&mut self, g: &mut Game, n: String) {
        let id = self.train_shown(g).map(|t| t.id);
        let first = |waits| Order { to: Place::Named(n.clone()), waits };
        match self.more.rail.menu {
            Some(Menu::NewOrder) => self.change(g, |o, _| o.push(first(vec![Term { or: false, what: What::Time(30) }]))),
            Some(Menu::Order(k)) => self.change(g, |o, _| if let Some(o) = o.get_mut(k) { o.to = Place::Named(n.clone()); }),
            Some(Menu::Station(at, k)) => self.change_term(g, at, k, |t| if let Some(s) = station(&mut t.what) { *s = n.clone(); }),
            Some(Menu::Groups) => if let Some(id) = id { g.join_group(id, Some(n)); },
            Some(Menu::Interrupts) => if let Some(id) = id {
                let new = !g.s.trains.interrupts.contains_key(&n);
                if new { g.s.trains.interrupts.insert(n.clone(), Interrupt::default()); }
                g.edit_plan(id, |p| if !p.interrupts.contains(&n) { p.interrupts.push(n.clone()); });
                if new { self.more.rail.editing = Some(n); self.more.rail.roll = 0; }
            },
            _ => {}
        }
        self.shut_menu();
    }

    pub fn rail_press(&mut self, g: &mut Game, a: Rail, b: Mouse) {
        let right = b == Mouse::Right;
        let car = if let Open::Coach(c) = self.open { Some(c) } else { None };
        let stop = if let Open::Entity(e) = self.open { Some(e) } else { None };
        let train = self.train_shown(g).map(|t| t.id);
        if b == Mouse::Middle && !matches!(a, Rail::Slot(_)) { return; }
        match a {
            Rail::Open(m) => if let (Menu::Signal(at, k, false), true) = (m, right) { self.change_term(g, at, k, |t| if let Some(c) = cond(&mut t.what) { c.left = None; }); } else { self.open_menu(m); },
            Rail::Shut => self.shut_menu(),
            Rail::Signs => self.more.rail.signs ^= true,
            Rail::Name(n) => if let Some(x) = self.choices(g).get(n).map(|x| x.0.clone()) { self.chosen(g, x); },
            Rail::Typed => { let n = self.search.trim().to_string(); if !n.is_empty() { self.chosen(g, n); } }
            Rail::Wait(k) => if let Some(Menu::Waits(at)) = self.more.rail.menu { self.put_term(g, at, fresh(k)); },
            Rail::Sign(s) => {
                match self.more.rail.menu {
                    Some(Menu::Signal(at, k, on_right)) => self.change_term(g, at, k, |t| if let Some(c) = cond(&mut t.what) { if on_right { c.right = Value::Sig(s); } else { c.left = Some(s); } }),
                    Some(Menu::Sieve(i)) => if let (Sig::Item(x), Some(c)) = (s, car.and_then(|c| g.coach_mut(c))) { if let Some(f) = c.sieve.get_mut(i) { *f = Some(x); } },
                    Some(Menu::Answer(k)) => self.answer_with(g, k, s),
                    Some(Menu::Picture(k)) => self.choose_picture(g, k, s),
                    Some(Menu::NameIcon) => if let Some(id) = stop { if let Some(n) = g.halt(id).map(|h| h.name.clone()) { let t = token(&g.p, s); g.rename_stop(id, &format!("{n}{t}"), false); } },
                    _ => {}
                }
                self.shut_menu();
            }
            Rail::DropWait(at, k) => self.change(g, |o, w| if let Some(v) = terms(at, o, w) { if k < v.len() { v.remove(k); if let Some(t) = v.first_mut() { t.or = false; } } }),
            Rail::Or(at, k) => self.change_term(g, at, k, |t| t.or = !t.or),
            Rail::Move(at, k, up) => self.change(g, |o, w| if let Some(v) = terms(at, o, w) { let j = if up { k.wrapping_sub(1) } else { k + 1 }; if k < v.len() && j < v.len() { v.swap(k, j); let (a, b) = (v[k].or, v[j].or); (v[k].or, v[j].or) = (b, a); } }),
            Rail::Mix(k) => {
                let mut c = self.color_shown(g);
                c[k] = (self.mouse.0 - self.mix_box(k).x).clamp(0, 255) as u8;
                if let Some(id) = stop { g.adjust(id, |s| if let Some(h) = &mut s.stop { h.color = Some(c); }); } else if let Some(q) = car.and_then(|q| g.coach_mut(q)) { q.color = Some(c); q.painted = true; }
            }
            Rail::Cmp(at, k) => self.change_term(g, at, k, |t| if let Some(c) = cond(&mut t.what) { let i = Cmp::ALL.iter().position(|x| *x == c.cmp).unwrap(); c.cmp = Cmp::ALL[(i + if right { 5 } else { 1 }) % 6]; }),
            Rail::Swap(at, k) => {
                let num = matches!(self.term_shown(g, at, k), Some(Term { what: What::Circuit(Cond { right: Value::Num(_), .. }), .. }));
                if num { self.open_menu(Menu::Signal(at, k, true)); } else { self.change_term(g, at, k, |t| if let Some(c) = cond(&mut t.what) { c.right = Value::Num(0); }); }
            }
            Rail::Drop(k) => self.change(g, |o, _| if k < o.len() { o.remove(k); }),
            Rail::Shift(k, up) => {
                self.change(g, |o, _| { let j = if up { k.wrapping_sub(1) } else { k + 1 }; if k < o.len() && j < o.len() { o.swap(k, j); } });
            }
            Rail::Done => { self.more.rail.editing = None; self.more.rail.roll = 0; }
            Rail::Inside => if let Some(i) = self.more.rail.editing.as_ref().and_then(|n| g.s.trains.interrupts.get_mut(n)) { i.inside = !i.inside; },
            Rail::Map => if self.ctrl || self.shift { if let (Some(t), Some(at)) = (train, self.rail_map_at(g, self.mouse)) { self.map_order(g, t, at); } } else { self.more.rail.drag = Some(self.mouse); },
            Rail::Train(id) => if let Some(t) = g.train(id) { let c = t.cars.iter().find(|c| car_kind(&g.p, c.item) == Some(CarKind::Loco)).unwrap_or(&t.cars[0]).id; self.show(Open::Coach(c)); self.more.rail.map = true; },
            // For a stop.
            Rail::LimitOn => if let Some(id) = stop { g.adjust(id, |s| if let Some(h) = &mut s.stop { h.limit = if h.limit.is_some() { None } else { Some(1) }; }); },
            Rail::StopPaint(k) => if let Some(id) = stop { g.adjust(id, |s| if let Some(h) = &mut s.stop { h.color = k.map(|k| PAINTS[k as usize]); }); },
            _ => { let (Some(c), Some(t)) = (car, train) else { return }; self.coach_press(g, a, b, c, t); }
        }
    }
    fn coach_press(&mut self, g: &mut Game, a: Rail, b: Mouse, car: u32, train: u32) {
        let right = b == Mouse::Right;
        match a {
            Rail::Auto(on) => if g.train(train).map_or(false, |t| t.auto != on) { g.set_auto(train, on); },
            Rail::Paint(k) => if let Some(c) = g.coach_mut(car) { c.color = k.map(|k| PAINTS[k as usize]); c.painted = true; },
            Rail::LikeStop => if let Some(c) = g.coach_mut(car) { c.painted ^= true; },
            Rail::Side(on) => self.more.rail.map = on,
            Rail::Drive => if g.s.trains.pilot == Some(car) { g.s.trains.pilot = None; } else { g.s.garage.pilot = None; g.s.trains.pilot = Some(car); self.show(Open::None); self.more.far = None; self.more.chart = false; g.say("Driving from afar.  Enter or Esc: back to yourself"); },
            Rail::Go(k) => g.go_to_order(train, k),
            Rail::DropExtra(k) => { if let Some(t) = g.train_mut(train) { if k < t.extra.len() { t.extra.remove(k); if t.extra.is_empty() { t.cut_in = false; } } } if k == 0 { g.send_again(train); } }
            Rail::LeaveGroup => g.join_group(train, None),
            Rail::Edit(k) => { self.more.rail.editing = g.train(train).and_then(|t| t.plan.interrupts.get(k).cloned()); self.more.rail.roll = 0; }
            Rail::Forget(k) => g.edit_plan(train, |p| if k < p.interrupts.len() { p.interrupts.remove(k); }),
            Rail::Raise(k, up) => g.edit_plan(train, |p| { let j = if up { k.wrapping_sub(1) } else { k + 1 }; if k < p.interrupts.len() && j < p.interrupts.len() { p.interrupts.swap(k, j); } }),
            Rail::Limit => if self.limiting || right { if let Some(c) = g.coach_mut(car) { c.limit = None; } self.limiting = false; } else { self.limiting = true; },
            Rail::Flush => if let Some(c) = g.coach_mut(car) { c.fl = (0, 0); },
            Rail::Guns => if let Some(c) = g.coach_mut(car) { c.held = !c.held; },
            Rail::Slot(i) if self.limiting => { if let Some(c) = g.coach_mut(car) { c.limit = Some(i as u16); } self.limiting = false; }
            Rail::Slot(i) if b == Mouse::Middle => {
                let held = g.s.player.hand.get().filter(|i| !g.p.fluid(*i));
                let Some(c) = g.coach_mut(car) else { return };
                let here = c.slots.get(i).and_then(|s| s.get());
                let Some(f) = c.sieve.get_mut(i) else { return };
                if f.is_some() { *f = None; } else if let Some(x) = held.or(here) { *f = Some(x); } else { self.open_menu(Menu::Sieve(i)); }
            }
            Rail::Slot(i) => self.car_slot(g, car, i, false, right),
            Rail::Fuel(i) => self.car_slot(g, car, i, true, right),
            _ => {}
        }
    }
    /// A click on one of a car's slots.
    fn car_slot(&mut self, g: &mut Game, id: u32, i: usize, fuel: bool, right: bool) {
        if !g.car_near(id) { g.say("Too far away to reach"); return; }
        let p = g.p.clone();
        let Some(c) = g.coach(id) else { return };
        let gun = car_kind(&p, c.item) == Some(CarKind::Gun);
        let here = (if fuel { &c.fuel } else { &c.slots }).get(i).copied().unwrap_or_default();
        let kept = c.sieve.get(i).copied().flatten();
        let (hand, nf, ns) = (g.s.player.hand, c.fuel.len(), c.slots.len());
        g.s.player.tool = crate::plans::Tool::None;

        let some = |n: u32| if right { (n + 1) / 2 } else { n };
        if self.ctrl || (self.shift && here.n > 0) {
            let n = if fuel { nf } else { ns };
            for k in 0..n {
                if !self.ctrl && k != i { continue; }
                let s = if fuel { g.coach(id).unwrap().fuel[k] } else { g.coach(id).unwrap().slots[k] };
                if s.n == 0 || (here.n > 0 && s.item != here.item) { continue; }
                let m = g.s.player.add(&p, s.item, some(s.n));
                let c = g.coach_mut(id).unwrap(); (if fuel { &mut c.fuel[k] } else { &mut c.slots[k] }).n -= m;
            }
            g.touch_train(id);
            return;
        }
        let set = |g: &mut Game, s: Stack| { let c = g.coach_mut(id).unwrap(); if let Some(q) = (if fuel { &mut c.fuel } else { &mut c.slots }).get_mut(i) { *q = s; } };
        if hand.n == 0 {
            if here.n > 0 { let k = some(here.n); set(g, Stack { n: here.n - k, ..here }); g.s.player.hand = Stack::new(here.item, k); g.touch_train(id); }
            return;
        }
        let it = &p.items[hand.item as usize];
        let fits = if fuel { it.fuel_j > 0 && it.fuel_kind != "nuclear" } else if gun { p.combat.shell_item == Some(hand.item) } else { kept.map_or(true, |f| f == hand.item) };
        if !fits { g.say(match kept { Some(f) if !fuel => format!("That slot is kept for {}", p.items[f as usize].name.to_lowercase()), _ => format!("{} does not go in there", it.name) }); return; }
        let cap = if gun { crate::trains::SHELLS } else { p.stack(hand.item) };
        if here.n == 0 || here.item == hand.item { let k = (if right { 1 } else { hand.n }).min(cap.saturating_sub(here.n)); set(g, Stack::new(hand.item, here.n + k)); g.s.player.hand.n -= k; } else if !right { set(g, hand); g.s.player.hand = here; }
        g.touch_train(id);
    }
    /// Shift+click or Ctrl+click in the inventory beside a car's window.
    pub fn give_car(&mut self, g: &mut Game, id: u32, s: Stack, right: bool) {
        if !g.car_near(id) { g.say("Too far away to reach"); return; }
        let list: Vec<(Id, u32)> = if s.n == 0 { g.s.player.inv.iter().filter(|s| s.n > 0).map(|s| (s.item, s.n)).collect() } else { vec![(s.item, if self.ctrl { g.s.player.count(s.item) } else { s.n })] };
        for (i, n) in list {
            let k = g.load_coach(id, i, if right { (n + 1) / 2 } else { n }, true);
            g.s.player.take(i, k);
            if k == 0 && s.n > 0 { g.say(format!("There is no room for {} there", g.p.items[i as usize].name.to_lowercase())); }
        }
    }
    /// Ctrl+click on a car in the world: hand over what is held, or take what it holds.
    pub fn quick_car(&mut self, g: &mut Game, id: u32, half: bool) {
        if !g.car_near(id) { g.say("Too far away to reach"); return; }
        let p = g.p.clone();
        let some = |n: u32| if half { (n + 1) / 2 } else { n };
        let name = p.items[g.coach(id).unwrap().item as usize].name.to_lowercase();
        let h = g.s.player.hand;
        if h.n > 0 {
            let k = g.load_coach(id, h.item, some(h.n), true);
            g.s.player.hand.n -= k;
            g.refill_hand(h.item);
            g.s.player.spent = (g.s.player.hand.n == 0).then_some((g.s.player.aim, g.s.world.tick));
            let item = p.items[h.item as usize].name.to_lowercase();
            g.say(if k > 0 { format!("Put {k} {item} in the {name}, {} left", g.s.player.hand.n + g.s.player.count(h.item)) } else { format!("The {name} has no room for {item}") });
            return;
        }
        let list: Vec<(usize, Stack)> = g.coach(id).unwrap().slots.iter().copied().enumerate().filter(|s| s.1.n > 0).collect();
        let mut got = std::collections::BTreeMap::new();
        for (k, s) in list { let m = g.s.player.add(&p, s.item, some(s.n)); g.coach_mut(id).unwrap().slots[k].n -= m; if m > 0 { *got.entry(s.item).or_insert(0) += m; } }
        g.touch_train(id);
        g.say(if got.is_empty() { format!("Nothing to take from the {name}") } else { format!("Took {}", got.iter().map(|(i, n)| format!("{n} {}", p.items[*i as usize].name.to_lowercase())).collect::<Vec<_>>().join(", ")) });
    }

    /// A text box is clicked: it starts with what is there.
    pub fn rail_focus(&mut self, g: &Game, b: Box_) {
        if self.field == Some(Field::Rail(b)) { return; }
        let halt = if let Open::Entity(id) = self.open { g.halt(id) } else { None };
        self.search = match b {
            Box_::Number(at, k) => match self.term_shown(g, at, k).map(|t| t.what) { Some(What::Time(s) | What::Idle(s)) => s.to_string(), Some(What::Items(c) | What::Fluid(c) | What::AnyFuel(c) | What::AllFuel(c) | What::Circuit(c)) => if let Value::Num(n) = c.right { n.to_string() } else { String::new() }, _ => String::new() },
            Box_::StopName => halt.map_or(String::new(), |h| h.name.clone()), Box_::StopLimit => halt.and_then(|h| h.limit).unwrap_or(0).to_string(), Box_::StopPriority => halt.map_or(50, |h| h.priority).to_string(),
        };
        self.field = Some(Field::Rail(b)); self.all = !self.search.is_empty();
    }
    /// Only digits, and a minus in front, go into boxes for numbers.
    pub fn digits_only(&self, c: &str) -> bool { matches!(self.field, Some(Field::Rail(Box_::Number(..) | Box_::StopLimit | Box_::StopPriority))) && !(c.bytes().all(|b| b.is_ascii_digit()) || (c == "-" && (self.search.is_empty() || self.all))) }
    /// What was typed takes effect: on leaving the box.
    pub fn rail_typed(&mut self, g: &mut Game, b: Box_, all: bool) {
        let n = self.search.trim().parse::<i64>().unwrap_or(0).clamp(i32::MIN as i64, i32::MAX as i64) as i32;
        let stop = if let Open::Entity(id) = self.open { id } else { 0 };
        match b {
            Box_::Number(at, k) => self.change_term(g, at, k, |t| match &mut t.what { What::Time(s) | What::Idle(s) => *s = n.max(0) as u32, w => if let Some(c) = cond(w) { c.right = Value::Num(n); } }),
            Box_::StopName => { let t = self.search.trim().to_string(); if t.is_empty() { g.say("A stop needs a name"); } else { g.rename_stop(stop, &t, all); } }
            Box_::StopLimit => g.adjust(stop, |s| if let Some(h) = &mut s.stop { h.limit = Some(n.max(0) as u32); }),
            Box_::StopPriority => g.adjust(stop, |s| if let Some(h) = &mut s.stop { h.priority = n.clamp(0, 255) as u8; }),
        }
        self.search.clear();
    }
}
impl RailUi { pub fn zoom_now(&self) -> i32 { if self.zoom == 0 { 2 } else { self.zoom } } }

impl Game {
    /// What the panel on the right says about a car.
    pub fn car_lines(&self, id: u32) -> (String, Vec<(Option<Id>, String, C)>) {
        let Some((t, k)) = self.car_at(id) else { return (String::new(), vec![]) };
        let (c, p) = (&t.cars[k], &self.p);
        let v = p.items[c.item as usize].vehicle.as_ref().unwrap();
        let mut l = vec![(None, self.train_status(t), if t.auto && matches!(t.doing, Doing::NoPath | Doing::NoFuel | Doing::Full) { BAD } else { TEXT })];
        if t.cars.len() > 1 { l.push((None, format!("{} of {} in its train", k + 1, t.cars.len()), SOFT)); }
        if let Some(n) = &t.group { l.push((None, format!("Group {n}"), SOFT)); }
        if c.hurt > 0 { l.push((None, format!("Health {} of {}", v.health - c.hurt / 1000, v.health), BAD)); }
        match car_kind(p, c.item).unwrap() {
            CarKind::Loco => { let mut any = false; for s in c.fuel.iter().filter(|s| s.n > 0) { any = true; l.push((Some(s.item), format!("{} as fuel", s.n), TEXT)); } if !any && c.energy == 0 { l.push((None, "No fuel".into(), BAD)); } }
            CarKind::Fluid => l.push(if c.fl.1 > 0 { (Some(c.fl.0), format!("{} of {} {}", c.fl.1 / 1000, v.fluid, p.items[c.fl.0 as usize].name.to_lowercase()), TEXT) } else { (None, "Empty".into(), SOFT) }),
            _ => { let mut m = std::collections::BTreeMap::new(); for s in c.slots.iter().filter(|s| s.n > 0) { *m.entry(s.item).or_insert(0) += s.n; } if m.is_empty() { l.push((None, "Empty".into(), SOFT)); } for (i, n) in m.iter().take(8) { l.push((Some(*i), format!("{n} {}", p.items[*i as usize].name.to_lowercase()), TEXT)); } }
        }
        l.push((None, "Enter: get in.  J: couple.  K: uncouple.  R: turn round".into(), SOFT));
        (p.items[c.item as usize].name.clone(), l)
    }
    /// And about a stop or a signal.
    pub fn rail_lines(&self, e: &Ent) -> Vec<(Option<Id>, String, C)> {
        let mut l = vec![];
        match self.p.ents[e.p as usize].kind {
            Kind::TrainStop => if let Some(h) = &e.setup.stop {
                l.push((None, bits(&self.p, &h.name).iter().map(|b| match b { Bit::Text(t) => t.clone(), Bit::Sign(s) => format!("[{}]", s.name(&self.p)) }).collect::<String>(), TEXT));
                if !self.net.stop_at.contains_key(&e.id) { l.push((None, "Not beside a track that runs past it on its left".into(), BAD)); }
                if self.off(e.id) { l.push((None, "Switched off by the circuit network".into(), BAD)); }
                let n = self.bound_for(e.id);
                if let Some(k) = self.stop_limit(e.id) { l.push((None, format!("{n} of at most {k} trains"), SOFT)); } else if n > 0 { l.push((None, if n == 1 { "1 train here or on its way".into() } else { format!("{n} trains here or on their way") }, SOFT)); }
            },
            Kind::Signal | Kind::ChainSignal => l.push(match self.light(e.id) { Light::Green => (None, "Green: the block ahead is free".into(), GOOD), Light::Yellow => (None, "Yellow: a train is about to pass".into(), rgb(0xffd75a)), Light::Red => (None, if self.told_to(e.id) { "Red: closed by the circuit network" } else { "Red: the block ahead is taken" }.into(), BAD), Light::Blue => (None, "Blue: some of the ways ahead are free".into(), rgb(0x7cc4ff)), Light::Broken => (None, if self.net.signs.contains_key(&e.id) { "Divides nothing: the track before and after it is one block" } else { "Not beside a track" }.into(), BAD) }),
            _ => {}
        }
        l
    }
}
