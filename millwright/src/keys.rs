//! Keys that open and go through windows, pins at the edge of the screen, tags on the map, and the slots of the inventory kept for one thing.
use crate::gfx::*;
use crate::pedia::Topic;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::view::Sprites;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Something kept in sight at the edge of the screen: a building, or a place.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Pin { pub x: i32, pub y: i32, pub p: Option<Id> }
/// A name on the map.
#[derive(Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Tag { pub x: i32, pub y: i32, pub text: String, pub icon: Option<Id> }
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Notes {
    pub pins: Vec<Pin>, pub tags: BTreeMap<u32, Tag>, next: u32,
    /// Slots of the inventory that only take one kind of thing.
    pub only: BTreeMap<usize, Id>,
}
const PINS: usize = 8;

/// Put stacks into the slots of an inventory: those kept for one thing first, the others in order.
pub fn settle(inv: &mut [Stack], only: &BTreeMap<usize, Id>) {
    let mut left: Vec<Stack> = inv.iter().copied().filter(|s| s.n > 0).collect();
    for s in inv.iter_mut() { *s = Stack::default(); }
    for (i, k) in only { if *i < inv.len() { if let Some(j) = left.iter().position(|s| s.item == *k) { inv[*i] = left.remove(j); } } }
    let mut left = left.into_iter();
    for (i, s) in inv.iter_mut().enumerate() { if !only.contains_key(&i) { if let Some(x) = left.next() { *s = x; } } }
    // Only when a slot was given a filter while the inventory was full.
    for s in inv.iter_mut() { if s.n == 0 { if let Some(x) = left.next() { *s = x; } } }
}

impl Ui {
    /// Remember a window that opens, for the way back.
    pub fn remember(&mut self, o: Open) {
        if matches!(o, Open::None | Open::Map | Open::Menu | Open::Files(_) | Open::Settings | Open::Keys | Open::World | Open::Tag(_) | Open::Draft | Open::Answers | Open::Victory) { return; }
        let m = &mut self.more;
        if m.trail.last() != Some(&o) { m.trail.push(o); if m.trail.len() > 30 { m.trail.remove(0); } }
    }
    /// The window that was open before, or the one gone back from.
    pub fn go_back(&mut self, g: &Game, forward: bool) {
        let ok = |ui: &Ui, o: Open| match o { Open::Entity(id) | Open::Power(id) => g.s.world.get(id).is_some() && ui.touch(g, id), _ => true };
        if forward {
            while let Some(o) = self.more.ahead.pop() { if ok(self, o) { let a = std::mem::take(&mut self.more.ahead); self.show(o); self.more.ahead = a; return; } }
            return;
        }
        if self.open != Open::None { if let Some(o) = self.more.trail.pop() { self.more.ahead.push(o); } }
        while let Some(o) = self.more.trail.pop() { if ok(self, o) { let a = std::mem::take(&mut self.more.ahead); self.show(o); self.more.ahead = a; return; } }
        if self.open != Open::None { let a = std::mem::take(&mut self.more.ahead); self.show(Open::None); self.more.ahead = a; }
    }
    /// A page of the character window, or closing it when it is there already.
    pub fn page(&mut self, k: u8) { if self.open == Open::Character && self.more.page == k { self.show(Open::None); } else { self.show(Open::Character); self.more.page = k; } }
    /// Keys pressed with Alt held. Those that take a tool in the hand go with the shortcut bar.
    pub fn alt_key(&mut self, g: &mut Game, k: &str) {
        match k {
            "b" => self.shortcut(g, Glyph::Print, false), "d" => self.shortcut(g, Glyph::Decon, false), "u" => self.shortcut(g, Glyph::Upgrade, false), "t" => self.shortcut(g, Glyph::Artillery, false), "r" => self.shortcut(g, Glyph::RedWire, false), "g" => self.shortcut(g, Glyph::GreenWire, false), "c" => self.shortcut(g, Glyph::CopperWire, false), "e" => self.shortcut(g, Glyph::Legs, false), "f" => self.shortcut(g, Glyph::Port, false), "a" => self.shortcut(g, Glyph::Spider, false), "y" => self.shortcut(g, Glyph::Zap, false),
            "l" => if g.has_logistics() { let l = &mut g.s.player.logi; l.on = !l.on; let t = if l.on { "Personal logistics: on" } else { "Personal logistics: off" }; g.say(t); } else { g.say("Logistic robotics has to be researched first") },
            "left" => self.go_back(g, false), "right" => self.go_back(g, true),
            _ => {}
        }
    }
    /// Keys that do nothing else. Says whether this was one.
    pub fn window_key(&mut self, g: &mut Game, k: &str) -> bool {
        match k {
            "f9" => if self.shift { self.zoom = ZOOMS.len() - 1; } else { self.zoom = 5; },
            "f1" => self.page(1), "f2" => self.page(2), "f3" => self.page(0),
            "l" => { let o = if self.open == Open::Nets { Open::None } else { Open::Nets }; self.show(o); }
            // E says yes to a window that asks something.
            "e" if self.open == Open::Draft && self.pick.is_none() => self.press(g, Act::SaveDraft, Mouse::Left),
            "e" if self.open == Open::Files(true) => self.save_named(g),
            "e" if self.open == Open::Answers && self.pick.is_none() => self.press(g, Act::Lib(crate::library::Lib::Build), Mouse::Left),
            _ => return false,
        }
        true
    }
    /// A click with Alt held: left looks a thing up, right pins it. Says whether there was anything to do.
    pub fn alt_click(&mut self, g: &mut Game, act: Option<Act>, b: Mouse) -> bool {
        self.alt_used = true;
        if b == Mouse::Left {
            let topic = if act.map_or(true, |a| a == Act::MapArea) { self.what_is_there(g) } else {
                self.scene(g).iter().rev().find_map(|e| match e { Elem::Slot { r, item: Some(i), .. } | Elem::Icon { r, item: i } if r.has(self.mouse) => Some(Topic::Item(*i)), Elem::TechCard { r, t, .. } if r.has(self.mouse) => Some(Topic::Tech(*t)), _ => None })
            };
            let Some(t) = topic else { return false };
            self.show(Open::Pedia(t));
            if let Topic::Item(i) = t { self.shelf_of(g, i); }
            return true;
        }
        if b != Mouse::Right || act.map_or(false, |a| a != Act::MapArea) { return false; }
        let (x, y) = g.s.player.aim;
        let e = g.s.world.get(g.entity_under(x, y)).filter(|e| !g.p.ents[e.p as usize].kind.wild());
        let pin = match e { Some(e) => Pin { x: e.cx2() * T / 2, y: e.cy2() * T / 2, p: Some(e.p) }, None => Pin { x: x.div_euclid(T) * T + T / 2, y: y.div_euclid(T) * T + T / 2, p: None } };
        let l = &mut g.s.player.notes.pins;
        if let Some(k) = l.iter().position(|q| *q == pin) { l.remove(k); } else { if l.len() == PINS { l.remove(0); } l.push(pin); }
        true
    }
    fn what_is_there(&self, g: &Game) -> Option<Topic> {
        let (x, y) = g.s.player.aim;
        let of = |p: Id| Some(g.p.ents[p as usize].item.map_or(Topic::Ent(p), Topic::Item));
        if let Some(e) = g.s.world.get(g.entity_under(x, y)) { return of(e.p); }
        let t = (x.div_euclid(T), y.div_euclid(T));
        if let Some((_, o)) = g.s.player.plans.ghost_at(t.0, t.1) { return of(o.p); }
        let o = g.s.world.ore[World::ix(t.0, t.1)?];
        if o.n > 0 { return Some(Topic::Item(o.item)); }
        g.ghost().and_then(|q| of(q.0))
    }
    /// The pins, beside the small map.
    pub fn pins(&self, g: &Game, v: &mut Vec<Elem>) {
        if self.more.alerts || matches!(self.open, Open::Tech | Open::Pedia(_) | Open::Help) { return; }
        for (k, q) in g.s.player.notes.pins.iter().enumerate() {
            let r = R::new(self.w - 214 - 176, 6 + k as i32 * 38, 170, 34);
            v.push(Elem::Area { r, act: Act::Pin(k) });
            v.push(Elem::Box { r, c: [38, 44, 51, 235] });
            let t = (q.x.div_euclid(T), q.y.div_euclid(T));
            let e = g.s.world.at(t.0, t.1).filter(|e| Some(e.p) == q.p);
            let (name, state, c) = match (q.p, e) {
                (Some(p), Some(e)) => (g.p.ents[p as usize].name.clone(), g.status_text(e).to_string(), if e.status.bad() { BAD } else { SOFT }),
                (Some(p), None) => (g.p.ents[p as usize].name.clone(), "is gone".into(), BAD),
                _ => { let d = g.s.player.tile(); ("Pinned place".into(), format!("{} {}, {} {}", (t.0 - d.0).abs(), if t.0 < d.0 { "west" } else { "east" }, (t.1 - d.1).abs(), if t.1 < d.1 { "north" } else { "south" }), SOFT) }
            };
            if let Some(i) = q.p.and_then(|p| g.p.ents[p as usize].item) { v.push(Elem::Icon { r: R::new(r.x + 4, r.y + 4, 26, 26), item: i }); }
            let cut = |s: String, n: usize| if s.chars().count() > n { s.chars().take(n - 2).collect::<String>() + ".." } else { s };
            v.push(Elem::Label { x: r.x + 36, y: r.y + 3, size: 11, bold: true, text: cut(name, 21), c: TEXT });
            v.push(Elem::Label { x: r.x + 36, y: r.y + 18, size: 10, bold: false, text: cut(state, 25), c });
        }
    }
    pub fn pin_click(&mut self, g: &mut Game, k: usize, right: bool) {
        if right { if k < g.s.player.notes.pins.len() { g.s.player.notes.pins.remove(k); } } else if let Some(q) = g.s.player.notes.pins.get(k).cloned() { self.look_at(g, q.x, q.y); }
    }

    // ---- tags on the map ----

    /// A window closes: the text of a tag is not for the next one.
    pub fn leave_tag(&mut self) { if matches!(self.open, Open::Tag(_)) { self.more.text.clear(); } }

    /// The tag under the pointer.
    fn tag_here(&self, g: &Game) -> Option<u32> { g.s.player.notes.tags.iter().rev().find(|(_, t)| { let q = self.to_screen(g, t.x, t.y); (q.0 - self.mouse.0).abs() <= 13 && (q.1 - self.mouse.1).abs() <= 13 }).map(|t| *t.0) }
    /// A click on the map with nothing in the hand: the right button makes a tag, the left opens or drags one. Says whether it was used.
    pub fn tag_click(&mut self, g: &mut Game, right: bool) -> bool {
        if let Some(i) = self.tag_here(g) { if right { self.open_tag(g, i); } else { self.more.dragged = Some((i, self.mouse)); } self.more.new_tag = None; return true; }
        if !right { return false; }
        let (x, y) = g.s.player.aim;
        let n = &mut g.s.player.notes;
        n.next += 1; let i = n.next;
        n.tags.insert(i, Tag { x, y, ..Default::default() });
        self.open_tag(g, i); self.more.new_tag = Some(i);
        // It would not be seen with its layer off.
        if !self.layer(crate::standin::TAGS) { self.more.layers_off ^= 1 << crate::standin::TAGS; }
        true
    }
    fn open_tag(&mut self, g: &Game, i: u32) { self.show(Open::Tag(i)); self.more.text = g.s.player.notes.tags.get(&i).map_or(String::new(), |t| t.text.clone()); self.field = Some(Field::Text); }
    /// The button comes up after a press on a tag: a short one opens it.
    pub fn tag_drop(&mut self, g: &mut Game) {
        let Some((i, m)) = self.more.dragged.take() else { return };
        if (m.0 - self.mouse.0).abs().max((m.1 - self.mouse.1).abs()) <= 4 { self.open_tag(g, i); }
        else { let q = self.to_world(g, self.mouse); if let Some(t) = g.s.player.notes.tags.get_mut(&i) { (t.x, t.y) = q; } }
    }
    pub fn tag_window(&self, g: &Game, i: u32, v: &mut Vec<Elem>) {
        let Some(t) = g.s.player.notes.tags.get(&i) else { return };
        let (x, y) = self.place(360, 150);
        v.push(Elem::Area { r: R::new(x, y, 360, 150), act: Act::Panel });
        v.push(Elem::Panel { r: R::new(x, y, 360, 150), title: "Tag on the map".into() });
        v.push(Elem::Slot { r: R::new(x + 14, y + 46, S, S), item: t.icon, n: 0, act: Act::TagIcon, dim: false, mark: false });
        v.push(Elem::Field { r: R::new(x + 64, y + 52, 280, 28), text: self.more.text.clone(), hint: "Name of the place", field: Field::Text, on: self.field == Some(Field::Text), all: self.all });
        v.push(Elem::Button { r: R::new(x + 14, y + 104, 150, 30), text: "Remove".into(), act: Act::TagGone, on: true });
        v.push(Elem::Button { r: R::new(x + 194, y + 104, 150, 30), text: "Confirm  Enter".into(), act: Act::TagDone, on: true });
    }
    /// The window of a tag closes. A new one that is given up, or one with neither a name nor a picture, goes from the map.
    pub fn tag_done(&mut self, g: &mut Game, keep: bool) {
        let Open::Tag(i) = self.open else { return };
        let new = self.more.new_tag.take() == Some(i);
        let tags = &mut g.s.player.notes.tags;
        if (new && !keep) || tags.get(&i).map_or(false, |t| t.text.trim().is_empty() && t.icon.is_none()) { tags.remove(&i); }
        self.show(Open::None);
    }
    /// The text of the open tag was changed.
    pub fn tag_typed(&mut self, g: &mut Game) { if let Open::Tag(i) = self.open { if self.more.text.chars().count() > 40 { self.more.text = self.more.text.chars().take(40).collect(); } if let Some(t) = g.s.player.notes.tags.get_mut(&i) { t.text = self.more.text.clone(); } } }

    // ---- the inventory and the small map ----

    /// The middle button on a slot of the inventory keeps it for one kind of thing, or no longer.
    pub fn keep_slot(&mut self, g: &mut Game, i: usize) {
        let pl = &mut g.s.player;
        if pl.notes.only.remove(&i).is_some() { pl.sort(); return; }
        match pl.hand.get().or(pl.inv.get(i).and_then(|s| s.get())) { Some(k) => { pl.notes.only.insert(i, k); pl.sort(); } None => { self.pick = Some(Pick::Slot(i)); self.search.clear(); } }
    }
    /// Tiles from the character for pixels from the middle of the small map, and the other way.
    pub fn small_tiles(&self, d: i32) -> i32 { match self.more.small { -1 => d * 2, k => d.div_euclid(1 << k) } }
    pub fn small_pixels(&self, d: i32) -> i32 { match self.more.small { -1 => d.div_euclid(2), k => d << k } }
}

/// The tags, over the map and under every window.
pub fn draw(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    if !ui.more.chart { return; }
    // What machines make, once they are big enough to show it.
    if ui.layer(crate::standin::RECIPES) && ui.map_zoom >= 5 { let z = ui.map_zoom; for e in g.s.world.iter() { if let Some(r) = e.recipe { let (x, y) = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2); if x > -20 && y > -20 && x < ui.w + 20 && y < ui.h + 20 { let k = z * 2; let s = sp.icon(&g.p, g.p.recipes[r as usize].item, k); cv.blit(&s, x - k / 2, y - k / 2); } } } }
    if !ui.layer(crate::standin::TAGS) { return; }
    for (i, t) in &g.s.player.notes.tags {
        let (x, y) = match ui.more.dragged { Some((k, _)) if k == *i => ui.mouse, _ => ui.to_screen(g, t.x, t.y) };
        if x < -200 || y < -20 || x > ui.w + 20 || y > ui.h + 20 { continue; }
        cv.rect(x - 12, y - 12, 24, 24, rgb(0x14181c)); cv.frame(x - 12, y - 12, 24, 24, 1, rgb(0xffd75a));
        if let Some(k) = t.icon { let s = sp.icon(&g.p, k, 20); cv.blit(&s, x - 10, y - 10); } else { cv.rect(x - 3, y - 3, 6, 6, rgb(0xffd75a)); }
        if !t.text.is_empty() { cv.text_o(x + 17, y - 8, &t.text, 13, TEXT); }
    }
}

/// Layers of the map that are drawn over the land: the reach of poles with their wires, and of turrets.
pub fn layers(cv: &mut Canvas, g: &Game, ui: &Ui) {
    let z = ui.map_zoom;
    let on = |x: i32, y: i32, r: i32| x > -r && y > -r && x < ui.w + r && y < ui.h + r;
    let (power, guns) = (ui.layer(crate::standin::POWER), ui.layer(crate::standin::TURRETS));
    let r = &g.p.combat;
    for e in g.s.world.iter() {
        let q = &g.p.ents[e.p as usize];
        if q.kind == Kind::Pole && power {
            let (x, y) = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2);
            if !on(x, y, 40 * z) { continue; }
            let k = q.supply * z; cv.rect(x - k / 2, y - k / 2, k, k, [110, 170, 235, 26]);
            for w in &e.wires { if *w > e.id { if let Some(o) = g.s.world.get(*w) { let b = ui.to_screen(g, o.cx2() * T / 2, o.cy2() * T / 2); cv.line(x as f32, y as f32, b.0 as f32, b.1 as f32, 1.2, [232, 150, 70, 210]); } } }
        }
        let far = match q.kind { Kind::Turret => r.turret.range, Kind::Laser => r.laser.range, Kind::Flame => r.flame.range, _ => continue };
        if !guns { continue; }
        let (x, y) = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2);
        if on(x, y, far * z) { crate::combat_view::ring(cv, x as f32, y as f32, (far * z) as f32, 1.0, [255, 110, 90, 120]); }
    }
}
