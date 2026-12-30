//! Searching the map: tags, train stops, what machines make, and patches of ore.
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Side of the squares that patches are put together from, in tiles.
const CELL: i32 = 16;
/// Lines on screen.
pub const LINES: usize = 14;

/// Something found, and where it is in world units.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Found { pub text: String, pub icon: Option<Id>, pub at: (i32, i32) }

impl Game {
    /// Everything on the known map whose name has these words in it, the nearest first within each kind of thing.
    pub fn find_on_map(&self, words: &str) -> Vec<Found> {
        let words: Vec<String> = words.to_lowercase().split_whitespace().map(|w| w.to_string()).collect();
        if words.is_empty() { return vec![]; }
        let hit = |t: &str| { let t = t.to_lowercase(); words.iter().all(|w| t.contains(w.as_str())) };
        let p = &self.p;
        let me = (self.s.player.x, self.s.player.y);
        let far = |q: (i32, i32)| ((q.0 - me.0) as i64).pow(2) + ((q.1 - me.1) as i64).pow(2);
        let mut out: Vec<(u8, i64, Found)> = vec![];
        for t in self.s.player.notes.tags.values() { if hit(&t.text) || t.icon.map_or(false, |i| hit(&p.items[i as usize].name)) { out.push((0, far((t.x, t.y)), Found { text: if t.text.is_empty() { "Tag".into() } else { t.text.clone() }, icon: t.icon, at: (t.x, t.y) })); } }
        for (id, h) in self.stops() { if hit(&h.name) { if let Some(e) = self.s.world.get(id) { let at = (e.cx2() * T / 2, e.cy2() * T / 2); out.push((1, far(at), Found { text: h.name.clone(), icon: p.ents[e.p as usize].item, at })); } } }
        let mut makers: BTreeMap<u16, (u32, i64, (i32, i32))> = BTreeMap::new();
        for e in self.s.world.ents.iter().flatten() {
            let (Some(r), Kind::Assembler) = (e.recipe, p.ents[e.p as usize].kind) else { continue };
            let q = &p.recipes[r as usize];
            if !hit(&q.name) && !hit(&p.items[q.item as usize].name) { continue; }
            let at = (e.cx2() * T / 2, e.cy2() * T / 2); let d = far(at);
            let m = makers.entry(r).or_insert((0, i64::MAX, at)); m.0 += 1; if d < m.1 { m.1 = d; m.2 = at; }
        }
        for (r, (n, d, at)) in makers { let q = &p.recipes[r as usize]; out.push((2, d, Found { text: format!("{} made here by {n}", q.name), icon: Some(q.item), at })); }
        // Ore: squares that touch belong to one patch.
        let ores: BTreeSet<Id> = p.items.iter().enumerate().take(p.raw_items).filter(|i| hit(&i.1.name)).map(|i| i.0 as Id).collect();
        if !ores.is_empty() {
            let mut cells: BTreeMap<(Id, i32, i32), (i64, i64, i64, i64)> = BTreeMap::new();
            for (i, o) in self.s.world.ore.iter().enumerate() {
                if o.n == 0 || !ores.contains(&o.item) { continue; }
                let (x, y) = (i as i32 % SIZE, i as i32 / SIZE);
                if !self.s.world.is_charted(x, y) { continue; }
                let c = cells.entry((o.item, x / CELL, y / CELL)).or_default(); c.0 += o.n as i64; c.1 += 1; c.2 += x as i64; c.3 += y as i64;
            }
            while let Some((k, _)) = cells.iter().next() {
                let first = *k; let mut todo = vec![first]; let mut sum = (0, 0, 0, 0);
                while let Some(k) = todo.pop() { if let Some(c) = cells.remove(&k) { sum = (sum.0 + c.0, sum.1 + c.1, sum.2 + c.2, sum.3 + c.3); for dy in -1..=1 { for dx in -1..=1 { todo.push((k.0, k.1 + dx, k.2 + dy)); } } } }
                let at = ((sum.2 / sum.1) as i32 * T + T / 2, (sum.3 / sum.1) as i32 * T + T / 2);
                let name = &p.items[first.0 as usize].name;
                out.push((3, far(at), Found { text: if first.0 == p.crude { format!("{name}, {} wells", sum.1) } else { format!("{name}, {}", crate::hud::short(sum.0 as u64)) }, icon: Some(first.0), at }));
            }
        }
        out.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
        out.into_iter().map(|x| x.2).collect()
    }
}

impl Ui {
    /// The box over the map, with what was found below it.
    pub fn finder(&self, v: &mut Vec<Elem>) {
        let Some(list) = &self.more.finding else { return };
        if !self.afar() || self.open != Open::None { return; }
        let (x, y, w) = (12, 34, 330);
        let n = list.len().min(LINES) as i32;
        v.push(Elem::Area { r: R::new(x - 4, y - 4, w + 8, 34 + n.max(1) * 27), act: Act::Title });
        v.push(Elem::Box { r: R::new(x - 4, y - 4, w + 8, 34 + n.max(1) * 27), c: [28, 34, 40, 240] });
        v.push(Elem::Field { r: R::new(x, y, w, 26), text: self.search.clone(), hint: "Tags, stops, products, ores", field: Field::Search, on: self.field == Some(Field::Search), all: self.all });
        let say = |v: &mut Vec<Elem>, y: i32, t: String| v.push(Elem::Label { x: x + 6, y, size: 12, bold: false, text: t, c: SOFT });
        if n == 0 { say(v, y + 32, if self.search.trim().is_empty() { "Type what to look for.  Esc: done".into() } else { "Nothing of that name on the known map".into() }); }
        for (k, f) in list.iter().take(LINES).enumerate() {
            let r = R::new(x, y + 30 + k as i32 * 27, w, 25);
            let t: String = if f.text.chars().count() > 40 { f.text.chars().take(39).chain(['.']).collect() } else { f.text.clone() };
            v.push(Elem::Tab { r, text: t, act: Act::Find(k), on: false });
            if let Some(i) = f.icon { v.push(Elem::Icon { r: R::new(x + 3, r.y + 2, 21, 21), item: i }); }
        }
    }
}
