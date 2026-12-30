//! The window that says everything about a thing: what it is, how it is made, what it is for and what unlocks it. Alt and a click on anything opens it.
use crate::hud::about;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::windows::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Topic { Item(Id), Tech(usize), /** Something that stands in the world and is no item. */ Ent(Id), /** Goes to the main product. */ Recipe(usize) }

impl Ui {
    /// How tall the right side is, for scrolling it.
    pub fn pedia_scroll(&mut self, g: &Game, by: i32) {
        let Open::Pedia(t) = self.open else { return };
        let mut v = vec![];
        let tall = self.topic(g, t, 0, 0, &mut v);
        self.rows[0] = (self.rows[0] + by).clamp(0, ((tall - self.pedia_room() + 39) / 40).max(0));
    }
    fn pedia_room(&self) -> i32 { self.h - 112 - 44 }
    pub fn pedia(&self, g: &Game, t: Topic, v: &mut Vec<Elem>) {
        let p = &g.p;
        let (x, y, w, h) = (20, 12, self.w - 40, self.h - 112);
        panel(v, R::new(x, y, w, h), "Encyclopedia");
        v.push(close(x + w - 4, y));
        // Left: every thing there is, on the shelves of the crafting window.
        let list = (0..p.items.len()).map(|i| (i as Id, i)).collect();
        self.shelves(g, x + 12, y + 42, h - 42 - 74, v, list, &|i| p.items[i].name.clone(), &mut |i, _, r, v| v.push(Elem::Slot { r, item: Some(i), n: 0, act: Act::Pedia(Topic::Item(i)), dim: false, mark: t == Topic::Item(i) }));
        v.push(Elem::Line { x0: x + 440, y0: y + 35, x1: x + 440, y1: y + h - 1, c: rgb(0x3a444e) });
        v.push(Elem::Clip(Some(R::new(x + 441, y + 34, w - 442, h - 35))));
        let tall = self.topic(g, t, x + 456, y + 44 - self.rows[0] * 40, v);
        v.push(Elem::Clip(None));
        if tall > self.pedia_room() { label(v, x + w - 190, y + 10, 11, false, SOFT, "Wheel: more below or above"); }
    }
    /// A row of things to click, with a heading. Returns where the next line goes.
    fn row(&self, v: &mut Vec<Elem>, x: i32, y: i32, name: &str, list: Vec<(Option<Id>, u32, Topic)>) -> i32 {
        if list.is_empty() { return y; }
        label(v, x, y, 12, true, SOFT, name);
        let n = list.len() as i32;
        for (k, (item, n, t)) in list.into_iter().enumerate() { let k = k as i32; v.push(Elem::Slot { r: R::new(x + k % 17 * 42, y + 20 + k / 17 * 42, S, S), item, n, act: Act::Pedia(t), dim: false, mark: false }); }
        y + 20 + (n + 16) / 17 * 42 + 8
    }
    fn topic(&self, g: &Game, t: Topic, x: i32, y: i32, v: &mut Vec<Elem>) -> i32 {
        let p = &g.p;
        let y0 = y;
        let (name, icon) = match t { Topic::Item(i) => (p.items[i as usize].name.clone(), Some(i)), Topic::Tech(t) => (g.tech_name(t), art_of(p, t)), Topic::Ent(e) => (p.ents[e as usize].name.clone(), p.ents[e as usize].item), Topic::Recipe(r) => (p.recipes[r].name.clone(), Some(p.recipes[r].item)) };
        if let Some(i) = icon { v.push(Elem::Icon { r: R::new(x, y, 44, 44), item: i }); }
        let nx = x + if icon.is_some() { 56 } else { 0 };
        label(v, nx, y + 2, 18, true, TEXT, name);
        let say = |v: &mut Vec<Elem>, y: &mut i32, t: &str, c: C| for l in wrap(t, 105) { label(v, x, *y, 12, false, c, l); *y += 19; };
        let techs = |f: &dyn Fn(&Tech) -> bool| -> Vec<(Option<Id>, u32, Topic)> { (0..p.techs.len()).filter(|k| f(&p.techs[*k])).map(|k| (art_of(p, k), 0, Topic::Tech(k))).collect() };
        let mut y = y + 54;
        match t {
            Topic::Item(i) => {
                let it = &p.items[i as usize];
                label(v, nx, y0 + 28, 12, false, SOFT, if it.fluid { "A fluid: it goes through pipes and into tanks and barrels".into() } else { format!("{} to a slot.  In stock: {}", it.stack, g.stock()[i as usize]) });
                for (_, t, c) in about(g, i, Act::Pedia(t)) { say(v, &mut y, &t, c); }
                if let Some(e) = it.place { y = self.building(g, e, x, y, v); }
                y += 6;
                let made: Vec<usize> = (0..p.recipes.len()).filter(|r| p.recipes[*r].products.iter().any(|q| q.0 == i)).collect();
                if !made.is_empty() { label(v, x, y, 12, true, SOFT, if made.len() == 1 { "Made by" } else { "Made in any of these ways" }); y += 20; }
                for r in &made { y = self.formula_row(g, *r, x, y, v); }
                let used = (0..p.recipes.len()).filter(|r| p.recipes[*r].ingr.iter().any(|q| q.0 == i)).map(|r| (Some(p.recipes[r].item), 0, Topic::Recipe(r))).collect();
                y = self.row(v, x, y + 4, "Used to make", used);
                y = self.row(v, x, y, "Unlocked by", techs(&|t| t.unlocks.iter().any(|r| made.contains(r))));
                y = self.row(v, x, y, "Technologies that take it", techs(&|t| t.packs.contains(&i)));
            }
            Topic::Recipe(r) => { y = self.formula_row(g, r, x, y, v); }
            Topic::Tech(k) => {
                let t = &p.techs[k];
                label(v, nx, y0 + 28, 12, false, if g.s.research.done[k] { GOOD } else { SOFT }, if g.s.research.done[k] { "Researched" } else { "Not researched yet" });
                match t.trigger { Some((i, n)) => say(v, &mut y, &format!("Found by {} {} {}", if t.launched { "launching" } else { "making" }, n, p.items[i as usize].name.to_lowercase()), TEXT), None => say(v, &mut y, &format!("{} units of {} s each in one lab", g.cost(k), t.unit_ticks / 60), TEXT) }
                if t.grow.is_some() { say(v, &mut y, "Has no last level: each one costs more than the one before", SOFT); }
                for (b, n) in &t.bonus { say(v, &mut y, &bonus(b, *n), TEXT); }
                y += 6;
                y = self.row(v, x, y, "One unit takes one each of", t.packs.iter().map(|i| (Some(*i), 0, Topic::Item(*i))).collect());
                y = self.row(v, x, y, "Unlocks", t.unlocks.iter().map(|r| (Some(p.recipes[*r].item), 0, Topic::Recipe(*r))).collect());
                y = self.row(v, x, y, "Needs first", t.prereqs.iter().map(|q| (art_of(p, *q), 0, Topic::Tech(*q))).collect());
                y = self.row(v, x, y, "Leads to", techs(&|o| o.prereqs.contains(&k)));
                v.push(Elem::Button { r: R::new(x, y + 4, 230, 30), text: "Show in the technology tree".into(), act: Act::PediaTree(k), on: true });
                y += 40;
            }
            Topic::Ent(e) => { y = self.building(g, e, x, y, v); y = self.row(v, x, y + 6, "Gives when mined", p.ents[e as usize].drops.iter().map(|d| (Some(d.0), d.1, Topic::Item(d.0))).collect()); }
        }
        y - y0
    }
    /// Numbers of a building that the short description leaves out.
    fn building(&self, g: &Game, e: Id, x: i32, mut y: i32, v: &mut Vec<Elem>) -> i32 {
        let q = &g.p.ents[e as usize];
        let mut l = vec![];
        let hp = g.p.combat.hp[e as usize];
        if hp > 0 && !matches!(q.kind, Kind::Cliff) { l.push(format!("Health: {}", hp / 1000)); }
        if q.mine_ticks > 0 { l.push(format!("Takes {}.{} s to mine by hand", q.mine_ticks / 60, q.mine_ticks % 60 / 6)); }
        if q.modules > 0 { l.push(format!("Module slots: {}", q.modules)); }
        let smog = g.p.combat.smoke[e as usize] * 3600 / crate::combat::BEAT / (crate::combat::UNIT / 1000);
        if smog > 0 { l.push(format!("Pollution: {}.{} a minute", (smog + 50) / 1000, (smog + 50) % 1000 / 100)); }
        for t in l { label(v, x, y, 12, false, SOFT, t); y += 19; }
        y
    }
    /// A recipe as a row of pictures: what goes in, the time, what comes out, and the machines that can do it.
    fn formula_row(&self, g: &Game, r: usize, x: i32, y: i32, v: &mut Vec<Elem>) -> i32 {
        let p = &g.p;
        let q = &p.recipes[r];
        let mut cx = x;
        let slot = |v: &mut Vec<Elem>, cx: &mut i32, i: Id, n: u32| { v.push(Elem::Slot { r: R::new(*cx, y, S, S), item: Some(i), n, act: Act::Pedia(Topic::Item(i)), dim: false, mark: false }); *cx += 42; };
        for (i, n) in &q.ingr { slot(v, &mut cx, *i, *n); }
        label(v, cx + 6, y + 4, 12, true, TEXT, format!("{}.{} s", q.ticks / 60, q.ticks % 60 / 6));
        v.push(Elem::Line { x0: cx + 6, y0: y + 26, x1: cx + 46, y1: y + 26, c: SOFT }); v.push(Elem::Line { x0: cx + 38, y0: y + 21, x1: cx + 46, y1: y + 26, c: SOFT }); v.push(Elem::Line { x0: cx + 38, y0: y + 31, x1: cx + 46, y1: y + 26, c: SOFT });
        cx += 58;
        for (i, n) in &q.products { slot(v, &mut cx, *i, *n); }
        cx = cx.max(x + 300) + 12;
        if q.hand { label(v, cx, y + 12, 12, false, SOFT, "by hand,"); cx += 58; }
        for (e, b) in p.ents.iter().enumerate() { if b.item.is_some() && p.makes(e as Id, r) { slot(v, &mut cx, b.item.unwrap(), 0); } }
        y + if q.chances.is_empty() { 48 } else { let t = chances(p, q); label(v, x, y + 44, 12, false, SOFT, t); 68 }
    }
    pub fn pedia_press(&mut self, g: &Game, t: Topic) { let shelf = self.more.shelf; let t = match t { Topic::Recipe(r) => Topic::Item(g.p.recipes[r].item), t => t }; let s = std::mem::take(&mut self.search); self.show(Open::Pedia(t)); self.search = s; self.more.shelf = shelf; }
}
/// How often each product of a recipe comes out, in words.
pub fn chances(p: &Protos, q: &Recipe) -> String {
    q.made.iter().zip(&q.chances).filter(|m| *m.1 < 10_000).map(|(m, c)| format!("{} in {}% of runs", p.items[m.0 as usize].name.to_lowercase(), hundredths(*c))).collect::<Vec<_>>().join(", ")
}
pub fn hundredths(c: u32) -> String { if c % 100 == 0 { (c / 100).to_string() } else { format!("{}.{:02}", c / 100, c % 100).trim_end_matches('0').into() } }
type C = crate::gfx::C;
fn rgb(c: u32) -> C { crate::gfx::rgb(c) }
