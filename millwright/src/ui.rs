//! What the player can open and click. A `Scene` lists everything on the screen above the world;
//! the same list is drawn and used to work out what a click hit, so the two cannot disagree.
use crate::gfx::*;

use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};

pub const ZOOMS: [i32; 8] = [6, 8, 12, 16, 24, 32, 48, 64];

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Open { None, Character, Entity(u32), Tech, Map, Stats, Help }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SlotRef { Slot(usize), Out(usize), Fuel, Mod(usize) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Panel, Close, Inv(usize), Ent(SlotRef), Recipe(usize), Pick(usize), ClearRecipe, Tech(usize), StartResearch(usize), Quick(usize), Job(usize), OpenTech, MapArea, Launch, Rack, Alarm, Gun(usize), Ammo(usize) }
pub enum Elem {
    Panel { r: R, title: String },
    Label { x: i32, y: i32, size: u8, bold: bool, text: String, c: C },
    Slot { r: R, item: Option<Id>, n: u32, act: Act, dim: bool, mark: bool },
    Bar { r: R, k: i32, c: C },
    Button { r: R, text: String, act: Act, on: bool },
    TechCard { r: R, t: usize, sel: bool },
    Line { x0: i32, y0: i32, x1: i32, y1: i32, c: C },
    Area { r: R, act: Act },
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct R { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
impl R { pub fn new(x: i32, y: i32, w: i32, h: i32) -> R { R { x, y, w, h } } pub fn has(&self, p: (i32, i32)) -> bool { p.0 >= self.x && p.1 >= self.y && p.0 < self.x + self.w && p.1 < self.y + self.h } }

#[derive(Clone, Serialize, Deserialize)]
pub struct Ui {
    pub w: i32, pub h: i32, pub open: Open, pub mouse: (i32, i32), pub shift: bool, pub ctrl: bool, pub zoom: usize, pub alt: bool, pub tech: usize,
    pub map_zoom: i32, pub map_pan: (i32, i32), pub panning: Option<(i32, i32)>,
}

pub const TEXT: C = rgb(0xe8ecef);
pub const SOFT: C = rgb(0x9fb0b8);
pub const GOOD: C = rgb(0x6fd08c);
pub const BAD: C = rgb(0xf0786a);
pub const ACCENT: C = rgb(0x3bb8a6);
const S: i32 = 40;

/// Tabs of the crafting window, in order.
pub const TABS: [(&str, &str); 5] = [("logistics", "Logistics"), ("production", "Production"), ("intermediate", "Intermediate products"), ("combat", "Combat"), ("fluid", "Fluids")];
pub fn openable(k: Kind) -> bool { matches!(k, Kind::Chest | Kind::Furnace | Kind::Assembler | Kind::Lab | Kind::Boiler | Kind::Drill | Kind::Inserter | Kind::Engine | Kind::Tank | Kind::Pumpjack | Kind::Solar | Kind::Accumulator | Kind::Beacon | Kind::Silo | Kind::Mover | Kind::Radar | Kind::Turret) }

impl Ui {
    pub fn new(w: i32, h: i32) -> Ui { Ui { w, h, open: Open::None, mouse: (w / 2, h / 2), shift: false, ctrl: false, zoom: 5, alt: true, tech: 0, map_zoom: 3, map_pan: (0, 0), panning: None } }
    pub fn scale(&self) -> i32 { ZOOMS[self.zoom] }
    pub fn to_world(&self, g: &Game, m: (i32, i32)) -> (i32, i32) { let z = self.scale(); (g.s.player.x + (m.0 - self.w / 2) * T / z, g.s.player.y + (m.1 - self.h / 2) * T / z) }
    pub fn to_screen(&self, g: &Game, x: i32, y: i32) -> (i32, i32) { let z = self.scale(); (self.w / 2 + ((x - g.s.player.x) * z).div_euclid(T), self.h / 2 + ((y - g.s.player.y) * z).div_euclid(T)) }

    // ---- what is on the screen ----

    pub fn scene(&self, g: &Game) -> Vec<Elem> {
        let mut v = vec![];
        let (w, h) = (self.w, self.h);
        // Quickbar.
        let qx = w / 2 - 5 * (S + 2);
        v.push(Elem::Area { r: R::new(qx - 6, h - S - 14, 10 * (S + 2) + 12, S + 14), act: Act::Panel });
        for i in 0..10 {
            let item = g.s.player.quick[i];
            let n = item.map_or(0, |k| g.s.player.count(k) + if g.s.player.hand.get() == Some(k) { g.s.player.hand.n } else { 0 });
            v.push(Elem::Slot { r: R::new(qx + i as i32 * (S + 2), h - S - 8, S, S), item, n, act: Act::Quick(i), dim: n == 0, mark: item.is_some() && item == g.s.player.hand.get() });
            v.push(Elem::Label { x: qx + i as i32 * (S + 2) + 3, y: h - S - 8, size: 10, bold: true, text: ((i + 1) % 10).to_string(), c: SOFT });
        }
        // Crafting queue, one square for each run of the same recipe.
        let jobs = &g.s.player.jobs;
        let (mut i, mut col) = (0, 0);
        while i < jobs.len() && col < 9 {
            let mut k = i;
            while k + 1 < jobs.len() && jobs[k + 1].recipe == jobs[i].recipe { k += 1; }
            let rec = &g.p.recipes[jobs[i].recipe as usize];
            let r = R::new(10 + col * (S + 2), h - S - 8, S, S);
            v.push(Elem::Slot { r, item: Some(rec.item), n: (k - i + 1) as u32 * rec.count, act: Act::Job(k), dim: false, mark: false });
            if i == 0 { v.push(Elem::Bar { r: R::new(r.x, r.y - 6, S, 5), k: (jobs[0].prog * 100 / g.job_ticks(&jobs[0]).max(1)) as i32, c: ACCENT }); }
            i = k + 1; col += 1;
        }
        // Research box under the small map.
        let bx = R::new(w - 214, 216, 206, 46);
        v.push(Elem::Area { r: R::new(w - 214, 6, 206, 206), act: Act::Panel });
        v.push(Elem::Area { r: bx, act: Act::OpenTech });
        match g.s.research.current {
            Some(t) => { let tech = &g.p.techs[t]; let k = g.s.research.progress[t] * 100 / (tech.count as i64 * tech.unit_ticks * 1000);
                v.push(Elem::Label { x: bx.x + 8, y: bx.y + 5, size: 12, bold: true, text: tech.name.clone(), c: TEXT }); v.push(Elem::Label { x: bx.x + 172, y: bx.y + 5, size: 12, bold: false, text: format!("{k}%"), c: TEXT });
                v.push(Elem::Bar { r: R::new(bx.x + 8, bx.y + 28, 190, 9), k: k as i32, c: ACCENT }); }
            None => { v.push(Elem::Label { x: bx.x + 8, y: bx.y + 5, size: 12, bold: true, text: "No research selected".into(), c: SOFT }); v.push(Elem::Label { x: bx.x + 8, y: bx.y + 24, size: 11, bold: false, text: "Press T for technologies".into(), c: SOFT }); }
        }
        crate::combat_view::scene(g, self, &mut v);
        match self.open {
            Open::None => {}
            Open::Character => { let (ax, ay) = (w / 2 - 432, 96); self.inventory(g, ax, ay, &mut v, "Character"); self.crafting(g, ax + 436, ay, &mut v); v.push(close(ax + 864, ay)); }
            Open::Entity(id) => { let (ax, ay) = (w / 2 - 432, 96); if g.s.world.get(id).is_some() { self.inventory(g, ax, ay, &mut v, "Inventory"); self.entity(g, id, ax + 436, ay, &mut v); v.push(close(ax + 864, ay)); } }
            Open::Tech => self.techs(g, &mut v),
            Open::Map => { v.push(Elem::Area { r: R::new(0, 0, w, h), act: Act::MapArea }); v.push(Elem::Label { x: 14, y: 10, size: 14, bold: true, text: "Map. Drag to move, scroll to zoom, M or E to close".into(), c: TEXT }); }
            Open::Stats => self.stats(g, &mut v),
            Open::Help => self.help(&mut v),
        }
        v
    }

    fn inventory(&self, g: &Game, x: i32, y: i32, v: &mut Vec<Elem>, title: &str) {
        let inv = &g.s.player.inv;
        let rows = (inv.len() as i32 + 9) / 10;
        v.push(Elem::Panel { r: R::new(x, y, 432, 54 + rows * (S + 1)), title: title.into() });
        for (i, s) in inv.iter().enumerate() { v.push(Elem::Slot { r: R::new(x + 11 + (i as i32 % 10) * (S + 1), y + 40 + (i as i32 / 10) * (S + 1), S, S), item: s.get(), n: s.n, act: Act::Inv(i), dim: false, mark: false }); }
    }

    fn recipes(&self, g: &Game, x: i32, mut y: i32, v: &mut Vec<Elem>, act: fn(usize) -> Act, counts: bool, fits: &dyn Fn(usize) -> bool) -> i32 {
        for (tab, name) in TABS {
            let list: Vec<usize> = (0..g.p.recipes.len()).filter(|r| g.s.research.enabled[*r] && g.p.items[g.p.recipes[*r].item as usize].tab == tab && fits(*r)).collect();
            if list.is_empty() { continue; }
            v.push(Elem::Label { x, y, size: 12, bold: true, text: name.to_string(), c: SOFT });
            y += 20;
            for (j, r) in list.iter().enumerate() {
                let n = if counts { g.craftable(*r, 100) } else { 0 };
                v.push(Elem::Slot { r: R::new(x + (j as i32 % 10) * (S + 1), y + (j as i32 / 10) * (S + 1), S, S), item: Some(g.p.recipes[*r].item), n: n * g.p.recipes[*r].count, act: act(*r), dim: counts && n == 0, mark: false });
            }
            y += (list.len() as i32 + 9) / 10 * (S + 1) + 8;
        }
        y
    }
    fn crafting(&self, g: &Game, x: i32, y: i32, v: &mut Vec<Elem>) {
        let at = v.len();
        let end = self.recipes(g, x + 11, y + 38, v, Act::Recipe, true, &|r| g.p.recipes[r].hand).max(y + 352);
        v.insert(at, Elem::Panel { r: R::new(x, y, 432, end - y + 30), title: "Crafting".into() });
        v.push(Elem::Label { x: x + 11, y: end + 6, size: 11, bold: false, text: "Click: craft 1.  Right-click: 5.  Shift+click: all.".into(), c: SOFT });
    }

    fn entity(&self, g: &Game, id: u32, x: i32, y: i32, v: &mut Vec<Elem>) {
        let p = &g.p;
        let e = g.s.world.get(id).unwrap();
        let q = &p.ents[e.p as usize];
        let rows = if q.kind == Kind::Chest { (e.slots.len() as i32 + 9) / 10 } else { 0 };
        let picking = q.kind == Kind::Assembler && e.recipe.is_none();
        v.push(Elem::Panel { r: R::new(x, y, 432, if picking { 560 } else { (300 + if q.modules > 0 { 60 } else { 0 }).max(54 + rows * (S + 1)) }), title: q.name.clone() });
        let (lx, mut ly) = (x + 14, y + 42);
        let slot = |v: &mut Vec<Elem>, x: i32, y: i32, s: &Stack, hint: Option<Id>, r: SlotRef| v.push(Elem::Slot { r: R::new(x, y, S, S), item: s.get().or(hint), n: s.n, act: Act::Ent(r), dim: s.n == 0, mark: false });
        let label = |v: &mut Vec<Elem>, x: i32, y: i32, t: &str| v.push(Elem::Label { x, y, size: 12, bold: false, text: t.into(), c: SOFT });
        if q.kind == Kind::Chest { for (i, s) in e.slots.iter().enumerate() { slot(v, x + 11 + (i as i32 % 10) * (S + 1), y + 40 + (i as i32 / 10) * (S + 1), s, None, SlotRef::Slot(i)); } return; }
        if picking { label(v, lx, ly - 4, "Choose what this machine makes"); self.recipes(g, x + 11, y + 60, v, Act::Pick, false, &|r| p.makes(e.p, r)); return; }
        v.push(Elem::Label { x: lx, y: ly, size: 13, bold: true, text: e.status.text().into(), c: if e.status.bad() { BAD } else if e.status == Status::Working { GOOD } else { SOFT } });
        ly += 28;
        match q.kind {
            Kind::Furnace | Kind::Assembler | Kind::Silo => {
                let rec = e.recipe.map(|r| &p.recipes[r as usize]);
                let fixed = q.kind != Kind::Furnace;
                if let (true, Some(r)) = (fixed, rec) { label(v, lx + 150, ly - 28, &r.name); }
                label(v, lx, ly, "In");
                // Things in slots first, then fluids as slots that show what is in the machine.
                let mut x = lx;
                for (i, s) in e.slots.iter().enumerate() { let hint = if fixed { rec.and_then(|r| r.solid.get(i).map(|k| k.0)).or(p.find_item("satellite")) } else { None }; slot(v, x, ly + 18, s, hint, SlotRef::Slot(i)); x += S + 3; }
                let fluid = |v: &mut Vec<Elem>, x: i32, b: usize| { let (f, n) = e.fl[b]; v.push(Elem::Slot { r: R::new(x, ly + 18, S, S), item: Some(f), n: (n / 1000) as u32, act: Act::Panel, dim: n < 1000, mark: false }); };
                let ins = rec.map_or(0, |r| r.fluid_in.len());
                if q.kind == Kind::Assembler { for b in 0..ins { fluid(v, x, b); x += S + 3; } }
                let need = rec.map_or(1, |r| r.ticks * 1000).max(1);
                v.push(Elem::Bar { r: R::new(lx + 190, ly + 32, 70, 12), k: if e.active { (e.prog * 100 / need) as i32 } else { 0 }, c: ACCENT });
                label(v, lx + 274, ly, "Out");
                let mut x = lx + 274;
                for (i, s) in e.out.iter().enumerate() { let hint = if q.kind == Kind::Assembler { rec.and_then(|r| r.made.get(i).map(|k| k.0)) } else { None }; if s.n == 0 && hint.is_none() && q.kind != Kind::Furnace { continue; } slot(v, x, ly + 18, s, hint, SlotRef::Out(i)); x += S + 3; }
                if q.kind == Kind::Assembler { for b in ins..e.fl.len() { fluid(v, x, b); x += S + 3; } }
                ly += 70;
                if q.kind == Kind::Assembler { v.push(Elem::Button { r: R::new(lx, ly + 2, 150, 26), text: "Change recipe".into(), act: Act::ClearRecipe, on: true }); ly += 38; }
                if q.kind == Kind::Silo { label(v, lx, ly, &format!("Rocket parts: {} of {}", e.phase, Game::PARTS)); v.push(Elem::Bar { r: R::new(lx, ly + 22, 250, 12), k: e.phase * 100 / Game::PARTS, c: ACCENT }); v.push(Elem::Button { r: R::new(lx + 270, ly + 12, 120, 28), text: "Launch".into(), act: Act::Launch, on: e.phase >= Game::PARTS }); ly += 48; }
            }
            Kind::Turret => { label(v, lx, ly, "Ammunition"); slot(v, lx, ly + 18, &e.slots[0], None, SlotRef::Slot(0)); ly += 70; }
            Kind::Lab => { label(v, lx, ly, "Science packs"); for (i, k) in p.packs.iter().enumerate() { slot(v, lx + i as i32 * (S + 3), ly + 18, &e.slots[i], Some(*k), SlotRef::Slot(i)); } ly += 70; }
            _ => {}
        }
        if q.modules > 0 { label(v, lx, ly, "Modules"); for i in 0..e.mods.len() { slot(v, lx + 70 + i as i32 * (S + 3), ly - 10, &e.mods[i], None, SlotRef::Mod(i)); } ly += 44; }
        if q.burner { label(v, lx, ly, "Fuel"); slot(v, lx, ly + 18, &e.fuel, None, SlotRef::Fuel); let k = if e.energy_max > 0 { (e.energy * 100 / e.energy_max) as i32 } else { 0 }; v.push(Elem::Bar { r: R::new(lx + 56, ly + 34, 110, 10), k, c: rgb(0xf2a03d) }); ly += 66; }
        for t in self.facts(g, e) { label(v, lx, ly, &t); ly += 18; }
    }

    /// Lines of numbers about an entity, for its window and the hover panel.
    pub fn facts(&self, g: &Game, e: &Ent) -> Vec<String> {
        let q = &g.p.ents[e.p as usize];
        let mut f = vec![];
        let kw = |w: i64| if w >= 1_000_000 { format!("{}.{:02} MW", w / 1_000_000, w % 1_000_000 / 10_000) } else { format!("{}.{} kW", w / 1000, w % 1000 / 100) };
        let net = g.layout.net.get(e.id as usize).copied().unwrap_or(-1);
        match q.kind {
            Kind::Drill => {
                let (ax, ay, a) = g.drill_area(e.p, e.x, e.y);
                let mut sum: Vec<(Id, u64)> = vec![];
                for y in ay..ay + a { for x in ax..ax + a { if let Some(i) = World::ix(x, y) { let o = g.s.world.ore[i]; if o.n > 0 { match sum.iter_mut().find(|s| s.0 == o.item) { Some(s) => s.1 += o.n as u64, None => sum.push((o.item, o.n as u64)) } } } } }
                for (i, n) in sum { f.push(format!("{}: {} left", g.p.items[i as usize].name, n)); }
                f.push(format!("Mines {}.{:02} a second", q.speed_pm / 1000, q.speed_pm % 1000 / 10));
            }
            Kind::Engine => f.push(format!("Output {} of {}", kw(e.prog), kw(q.power * 60))),
            Kind::Pole if net >= 0 => { let (need, can) = g.s.power.get(net as usize).copied().unwrap_or((0, 0)); f.push(format!("Demand {}", kw(need))); f.push(format!("Supply {}", kw(can))); }
            Kind::Pipe | Kind::PipeGround | Kind::Pump | Kind::Boiler | Kind::Tank => for b in 0..e.fl.len() { if let Some(s) = g.layout.seg_of.get(&(e.id, b)) {
                let s = &g.layout.segs[*s];
                // A tank tells its own share, everything else the whole network it is part of.
                let k = if q.kind == Kind::Tank { q.fluid * 1000 } else { s.cap };
                f.push(match s.fluid { Some(i) if s.amount > 0 => format!("{} {} of {}", g.p.items[i as usize].name, s.amount * k / s.cap / 1000, k / 1000), _ => "Empty".into() });
            } },
            Kind::Pumpjack => f.push(format!("Yield {}%: {}.{} a second", g.well(e), g.well(e) * q.rate / 100, g.well(e) * q.rate / 10 % 10)),
            Kind::Solar => f.push(format!("Output {} of {}", kw(e.prog), kw(q.power * 60))),
            Kind::Accumulator => { f.push(format!("Holds {}.{} of {} MJ", e.energy / 1_000_000, e.energy % 1_000_000 / 100_000, q.store / 1_000_000)); if e.prog != 0 { f.push(format!("{} {}", if e.prog > 0 { "Giving" } else { "Charging" }, kw(e.prog.abs()))); } }
            Kind::Assembler => if let Some(r) = e.recipe { let r = &g.p.recipes[r as usize]; for (i, x) in r.fluid_in.iter().map(|x| x.1).chain(r.fluid_out.iter().map(|x| x.1)).enumerate() { f.push(format!("{}: {}", g.p.items[x as usize].name, e.fl[i].1 / 1000)); } },
            _ => {}
        }
        let fx = g.fx(e.id);
        for (n, t) in [(fx.speed, "speed"), (fx.power, "energy"), (fx.productivity, "productivity")] { if n != 0 { f.push(format!("{}{}% {}", if n > 0 { "+" } else { "" }, n, t)); } }
        if q.kind == Kind::Beacon { f.push(format!("Uses {}", kw(q.drain * 60))); }
        if q.power > 0 && !matches!(q.kind, Kind::Engine | Kind::Solar | Kind::Accumulator) { f.push(format!("Uses {}{}", kw(q.power * (100 + fx.power) / 100 * 60), if q.burner { " of fuel" } else { "" })); }
        crate::combat_view::facts(g, e, &mut f);
        f
    }

    fn techs(&self, g: &Game, v: &mut Vec<Elem>) {
        let p = &g.p;
        let (x, y, w, h) = (30, 30, self.w - 60, self.h - 100);
        v.push(Elem::Panel { r: R::new(x, y, w, h), title: "Technologies".into() });
        v.push(close(x + w - 4, y));
        let mut depth = vec![0usize; p.techs.len()];
        for _ in 0..p.techs.len() { for (i, t) in p.techs.iter().enumerate() { depth[i] = t.prereqs.iter().map(|q| depth[*q] + 1).max().unwrap_or(0); } }
        let mut row = vec![0i32; p.techs.len() + 1];
        let mut at = vec![R::new(0, 0, 0, 0); p.techs.len()];
        for i in 0..p.techs.len() { let d = depth[i]; at[i] = R::new(x + 330 + d as i32 * 176, y + 46 + row[d] * 84, 158, 72); row[d] += 1; }
        for (i, t) in p.techs.iter().enumerate() { for q in &t.prereqs { let (a, b) = (at[*q], at[i]); v.push(Elem::Line { x0: a.x + a.w, y0: a.y + a.h / 2, x1: b.x, y1: b.y + b.h / 2, c: if i == self.tech { ACCENT } else { rgb(0x55616a) } }); } }
        for i in 0..p.techs.len() { v.push(Elem::TechCard { r: at[i], t: i, sel: i == self.tech }); }
        let t = &p.techs[self.tech];
        let (lx, mut ly) = (x + 16, y + 48);
        let label = |v: &mut Vec<Elem>, ly: &mut i32, s: String, size: u8, bold: bool, c: C| { v.push(Elem::Label { x: lx, y: *ly, size, bold, text: s, c }); *ly += size as i32 + 9; };
        label(v, &mut ly, t.name.clone(), 16, true, TEXT);
        let done = g.s.research.done[self.tech];
        if done { label(v, &mut ly, "Researched".into(), 13, true, GOOD); }
        match t.trigger {
            Some((i, n)) => { label(v, &mut ly, "Found by making things, not in a lab:".into(), 12, false, SOFT); let have = (g.s.stats.machine_made[i as usize] + g.s.stats.hand_made[i as usize]).min(n as u64); label(v, &mut ly, format!("Make {} {} ({} so far)", n, p.items[i as usize].name.to_lowercase(), have), 12, true, TEXT); }
            None => {
                label(v, &mut ly, format!("Cost: {} units, {} s each in one lab", t.count, t.unit_ticks / 60), 12, false, SOFT);
                for (k, i) in t.packs.iter().enumerate() { v.push(Elem::Slot { r: R::new(lx + k as i32 * 44, ly, S, S), item: Some(*i), n: t.count, act: Act::Panel, dim: false, mark: false }); }
                ly += 52;
                let k = g.s.research.progress[self.tech] * 100 / (t.count as i64 * t.unit_ticks * 1000);
                if !done { label(v, &mut ly, format!("Progress {k}%"), 12, false, SOFT); }
            }
        }
        if !t.unlocks.is_empty() { label(v, &mut ly, "Unlocks".into(), 12, true, SOFT); for (k, i) in t.unlocks.iter().enumerate() { v.push(Elem::Slot { r: R::new(lx + k as i32 % 7 * 44, ly + k as i32 / 7 * 44, S, S), item: Some(p.recipes[*i].item), n: 0, act: Act::Panel, dim: false, mark: false }); } ly += 54; }
        for (k, n) in &t.bonus { label(v, &mut ly, match k.as_str() { "mining_speed_pct" => format!("Character mines {n}% faster"), "inventory_slots" => format!("{n} more inventory slots"), "lab_speed_pct" => format!("Labs work {n}% faster"), "hand" => format!("Inserters carry {n} more"), "bulk_hand" => format!("Bulk inserters carry {n} more"), "drill_productivity_pct" => format!("{n}% more from every drill and pumpjack"),
            "bullet_damage_pct" => format!("Bullets do {n}% more damage"), "turret_damage_pct" => format!("Gun turrets do {n}% more damage"), "shooting_speed_pct" => format!("Guns fire {n}% faster"), _ => format!("{k} +{n}") }, 12, true, TEXT); }
        if !done && t.trigger.is_none() {
            let miss: Vec<&str> = t.prereqs.iter().filter(|q| !g.s.research.done[**q]).map(|q| p.techs[*q].name.as_str()).collect();
            if miss.is_empty() { let cur = g.s.research.current == Some(self.tech); v.push(Elem::Button { r: R::new(lx, ly + 4, 180, 32), text: if cur { "Being researched".into() } else { "Start research".into() }, act: Act::StartResearch(self.tech), on: !cur }); }
            else { label(v, &mut ly, "Needs first:".into(), 12, true, BAD); for m in miss { label(v, &mut ly, m.into(), 12, false, TEXT); } }
        }
    }

    fn stats(&self, g: &Game, v: &mut Vec<Elem>) {
        let (x, y) = (self.w / 2 - 330, 60);
        v.push(Elem::Panel { r: R::new(x, y, 660, 560), title: "Production".into() });
        v.push(close(x + 656, y));
        for (dx, t) in [(60, "Item"), (290, "Last full minute"), (440, "Made in total"), (560, "By machines")] { v.push(Elem::Label { x: x + dx, y: y + 40, size: 12, bold: true, text: t.into(), c: SOFT }); }
        let st = &g.s.stats;
        let zero = vec![0u64; g.p.items.len()];
        let k = st.made_by_minute.len();
        let (a, b) = (if k >= 1 { &st.made_by_minute[k - 1] } else { &zero }, if k >= 2 { &st.made_by_minute[k - 2] } else { &zero });
        let mut rows: Vec<usize> = (0..g.p.items.len()).filter(|i| st.machine_made[*i] + st.hand_made[*i] > 0).collect();
        rows.sort_by_key(|i| std::cmp::Reverse((a[*i] - b[*i], st.machine_made[*i] + st.hand_made[*i])));
        for (j, i) in rows.iter().take(12).enumerate() {
            let yy = y + 62 + j as i32 * 41;
            v.push(Elem::Slot { r: R::new(x + 12, yy, 38, 38), item: Some(*i as Id), n: 0, act: Act::Panel, dim: false, mark: false });
            for (dx, t) in [(60, g.p.items[*i].name.clone()), (290, (a[*i] - b[*i]).to_string()), (440, (st.machine_made[*i] + st.hand_made[*i]).to_string()), (560, st.machine_made[*i].to_string())] { v.push(Elem::Label { x: x + dx, y: yy + 10, size: 13, bold: false, text: t, c: TEXT }); }
        }
    }

    fn help(&self, v: &mut Vec<Elem>) {
        let (x, y) = (self.w / 2 - 370, 50);
        v.push(Elem::Panel { r: R::new(x, y, 740, 600), title: "Controls".into() });
        v.push(close(x + 736, y));
        let rows = [("W A S D", "Walk"), ("E", "Open or close your inventory and crafting"), ("Left click", "Open a building; build what is in your hand; hold and drag to build a row"), ("Right click (hold)", "Mine ore, trees, rocks and buildings"),
            ("Q", "Put away what is in your hand; over a building with an empty hand, take one like it"), ("R, Shift+R", "Turn what is in your hand, or the building under the pointer"), ("Ctrl+left click a building", "Empty hand: take what it made. Item in hand: put it in"),
            ("Ctrl+right click a building", "The same with half"), ("Shift+left click a slot", "Move the stack to the other side"), ("Ctrl+left click a slot", "Move all of that item to the other side"), ("Right click a slot", "Take half; with an item in hand, put one down"),
            ("Shift+right, Shift+left click", "Copy a machine's recipe, then paste it on another"), ("1 to 0", "Take the item in that quickbar slot. Click a slot holding an item to set it"), ("F", "Pick up items on the ground and on belts near you"), ("Space, Shift+Space", "Shoot the enemy nearest the pointer; shoot only what is under it"), ("C", "Change to the next gun. Shift+click a gun or magazine to load it"), ("T", "Technologies"), ("M", "Map"),
            ("P", "Production"), ("Alt", "Show or hide what machines make"), ("Mouse wheel", "Zoom"), ("Esc", "Close a window; with none open, this list")];
        for (i, (k, t)) in rows.iter().enumerate() { let yy = y + 42 + i as i32 * 25; v.push(Elem::Label { x: x + 16, y: yy, size: 12, bold: true, text: k.to_string(), c: TEXT }); v.push(Elem::Label { x: x + 230, y: yy, size: 12, bold: false, text: t.to_string(), c: SOFT }); }
    }

    pub fn hit(&self, sc: &[Elem], m: (i32, i32)) -> Option<Act> {
        sc.iter().rev().find_map(|e| match e {
            Elem::Slot { r, act, .. } | Elem::Button { r, act, .. } | Elem::Area { r, act } if r.has(m) => Some(*act),
            Elem::TechCard { r, t, .. } if r.has(m) => Some(Act::Tech(*t)), Elem::Panel { r, .. } if r.has(m) => Some(Act::Panel), _ => None,
        })
    }

    // ---- input ----

    /// Point the character's aim at what is under the mouse. Called before every tick, since the view moves with the character.
    pub fn aim(&self, g: &mut Game) {
        let over = self.hit(&self.scene(g), self.mouse).is_some();
        let a = self.to_world(g, self.mouse);
        // A fast drag is filled in tile by tile so that rows have no gaps.
        if g.s.player.left && !over && g.s.player.aim_world {
            let o = g.s.player.aim;
            let n = ((a.0 - o.0).abs().max((a.1 - o.1).abs()) / (T / 2)).min(200);
            for i in 1..n { g.s.player.aim = (o.0 + (a.0 - o.0) * i / n, o.1 + (a.1 - o.1) * i / n); if g.ghost().is_some() { g.drag_build(); } }
        }
        g.s.player.aim = a;
        g.s.player.aim_world = !over;
    }

    pub fn mouse_move(&mut self, g: &mut Game, x: i32, y: i32) {
        self.mouse = (x.clamp(0, self.w - 1), y.clamp(0, self.h - 1));
        if let Some(f) = self.panning { self.map_pan.0 += (self.mouse.0 - f.0) * T / self.map_zoom; self.map_pan.1 += (self.mouse.1 - f.1) * T / self.map_zoom; self.panning = Some(self.mouse); }
        self.aim(g);
    }
    pub fn scroll(&mut self, up: bool) {
        if self.open == Open::Map { self.map_zoom = if up { (self.map_zoom + 1).min(10) } else { (self.map_zoom - 1).max(1) }; }
        else if up { self.zoom = (self.zoom + 1).min(ZOOMS.len() - 1); } else { self.zoom = self.zoom.saturating_sub(1); }
    }
    pub fn mouse_up(&mut self, g: &mut Game, right: bool) { self.panning = None; if right { g.s.player.right = false; } else { g.s.player.left = false; g.s.player.last_built = None; } }

    pub fn mouse_down(&mut self, g: &mut Game, right: bool) {
        self.aim(g);
        if let Some(act) = self.hit(&self.scene(g), self.mouse) { self.press(g, act, right); return; }
        let (ax, ay) = g.s.player.aim;
        let id = g.entity_under(ax, ay);
        let reach = id != 0 && g.in_reach(id);
        let kind = g.s.world.get(id).map(|e| g.p.ents[e.p as usize].kind);
        if id != 0 && self.ctrl && kind.map_or(false, openable) { if reach { self.quick_transfer(g, id, right); } else { g.say("Too far away to reach"); } return; }
        if id != 0 && self.shift && kind == Some(Kind::Assembler) {
            if right { g.s.player.copied = g.s.world.get(id).unwrap().recipe; if g.s.player.copied.is_some() { g.say("Recipe copied"); } }
            else if let Some(r) = g.s.player.copied { if reach { set_recipe(g, id, r as usize); g.say("Recipe pasted"); } }
            return;
        }
        if right { g.s.player.right = true; return; }
        if g.use_hand() { return; }
        let building = g.ghost().is_some();
        if building && (id == 0 || g.ghost_problem().is_none() || !kind.map_or(false, openable)) { g.s.player.left = true; g.s.player.last_built = None; g.build(false); return; }
        if id != 0 && kind.map_or(false, openable) { if reach { self.open = Open::Entity(id); } else { g.say("Too far away to open: walk closer"); } }
    }

    pub fn press(&mut self, g: &mut Game, act: Act, right: bool) {
        let p = g.p.clone();
        match act {
            Act::Panel | Act::Rack | Act::Alarm => {}
            Act::Gun(i) | Act::Ammo(i) => g.rack_click(i, matches!(act, Act::Gun(_)), self.shift || self.ctrl),
            Act::Close => self.open = Open::None,
            Act::MapArea => self.panning = Some(self.mouse),
            Act::OpenTech => self.open = if self.open == Open::Tech { Open::None } else { Open::Tech },
            Act::Tech(t) => self.tech = t,
            Act::StartResearch(t) => if g.can_research(t) { g.s.research.current = Some(t); },
            Act::Recipe(r) => { let n = if self.shift { 1000 } else if right { 5 } else { 1 }; g.craft(r, n); }
            Act::Job(i) => { if self.shift { while !g.s.player.jobs.is_empty() { let k = g.s.player.jobs.len() - 1; g.cancel_job(k); } } else { for k in 0..if right { 5 } else { 1 } { if i >= k { g.cancel_job(i - k); } } } }
            Act::Quick(i) => {
                let pl = &mut g.s.player;
                if right { pl.quick[i] = None; }
                else if pl.hand.n > 0 && pl.quick[i] != Some(pl.hand.item) { pl.quick[i] = Some(pl.hand.item); }
                else if let Some(k) = pl.quick[i] { g.grab(k); }
            }
            Act::Pick(r) => if let Open::Entity(id) = self.open { set_recipe(g, id, r); },
            Act::Launch => if let Open::Entity(id) = self.open { if !g.launch(id) { g.say("The rocket is not finished"); } },
            Act::ClearRecipe => if let Open::Entity(id) = self.open { clear_recipe(g, id); },
            Act::Inv(i) => {
                let s = g.s.player.inv.get(i).copied().unwrap_or_default();
                if s.n > 0 && (self.shift || self.ctrl) {
                    if let Open::Entity(id) = self.open {
                        let n = if self.ctrl { g.s.player.count(s.item) } else { s.n };
                        let n = if right { (n + 1) / 2 } else { n };
                        let k = g.insert(id, s.item, n, true);
                        g.s.player.take(s.item, k);
                        if k == 0 { g.say(format!("{} does not go in there, or it is full", p.items[s.item as usize].name)); }
                    } else { let k = g.equip(s.item, s.n); g.s.player.take(s.item, k); }
                    return;
                }
                let h = g.s.player.hand;
                if h.n > 0 { if right { if g.s.player.add(&p, h.item, 1) == 1 { g.s.player.hand.n -= 1; } } else { g.put_hand_away(); if s.n > 0 && s.item != h.item && g.s.player.hand.n == 0 { let k = g.s.player.take(s.item, s.n); g.s.player.hand = Stack::new(s.item, k); } } }
                else if s.n > 0 { let k = if right { (s.n + 1) / 2 } else { s.n }; let k = g.s.player.take(s.item, k); g.s.player.hand = Stack::new(s.item, k); }
            }
            Act::Ent(r) => if let Open::Entity(id) = self.open { self.entity_slot(g, id, r, right); },
        }
    }

    fn entity_slot(&mut self, g: &mut Game, id: u32, r: SlotRef, right: bool) {
        let p = g.p.clone();
        if !g.in_reach(id) { g.say("Too far away to reach"); return; }
        if let SlotRef::Mod(i) = r {
            let here = g.s.world.get(id).map_or(Stack::default(), |e| e.mods[i]);
            let h = g.s.player.hand;
            if here.n > 0 && (h.n == 0 || self.shift || self.ctrl) { if self.shift || self.ctrl { if g.s.player.add(&p, here.item, 1) == 0 { return; } } else { g.s.player.hand = here; } g.s.world.get_mut(id).unwrap().mods[i] = Stack::default(); g.s.world.version += 1; }
            else if h.n > 0 && here.n == 0 { let k = g.insert(id, h.item, 1, true); g.s.player.hand.n -= k; if k == 0 { g.say(format!("{} does not go in there", p.items[h.item as usize].name)); } }
            return;
        }
        let Some(e) = g.s.world.get_mut(id) else { return };
        let s = match r { SlotRef::Slot(i) => &mut e.slots[i], SlotRef::Out(i) => &mut e.out[i], SlotRef::Fuel => &mut e.fuel, SlotRef::Mod(_) => return };
        let here = *s;
        if here.n > 0 && (self.shift || self.ctrl) {
            let item = here.item;
            if self.ctrl { for t in e.slots.iter_mut().chain(e.out.iter_mut()) { if t.n > 0 && t.item == item { let k = g.s.player.add(&p, item, t.n); t.n -= k; } } }
            else { let k = g.s.player.add(&p, item, here.n); s.n -= k; }
            return;
        }
        let h = g.s.player.hand;
        if h.n == 0 { if here.n > 0 { let k = if right { (here.n + 1) / 2 } else { here.n }; s.n -= k; g.s.player.hand = Stack::new(here.item, k); } return; }
        if matches!(r, SlotRef::Out(_)) { if here.n > 0 && here.item == h.item { let k = here.n.min(p.stack(h.item).saturating_sub(h.n)); s.n -= k; g.s.player.hand.n += k; } return; }
        let k = if right { 1 } else { h.n };
        let chest = p.ents[e.p as usize].kind == Kind::Chest;
        let done = if chest { if here.n == 0 || here.item == h.item { let k = k.min(p.stack(h.item) - here.n.min(p.stack(h.item))); *s = Stack::new(h.item, here.n + k); k } else { if !right { *s = h; g.s.player.hand = here; } return; } } else { g.insert(id, h.item, k, true) };
        g.s.player.hand.n -= done;
        if done == 0 { g.say(format!("{} does not go in there, or it is full", p.items[h.item as usize].name)); }
    }

    /// Ctrl+click on a building: hand over what is held, or take what is ready.
    fn quick_transfer(&mut self, g: &mut Game, id: u32, half: bool) {
        let p = g.p.clone();
        let h = g.s.player.hand;
        if h.n > 0 {
            let n = if half { (h.n + 1) / 2 } else { h.n };
            let k = g.insert(id, h.item, n, true);
            g.s.player.hand.n -= k;
            g.say(if k > 0 { format!("Put in {} {}", k, p.items[h.item as usize].name.to_lowercase()) } else { format!("{} does not go in there, or it is full", p.items[h.item as usize].name) });
            return;
        }
        let e = g.s.world.get_mut(id).unwrap();
        let mut got = vec![];
        for s in if e.out.is_empty() { e.slots.iter_mut() } else { e.out.iter_mut() } { if s.n > 0 { let n = if half { (s.n + 1) / 2 } else { s.n }; let k = g.s.player.add(&p, s.item, n); s.n -= k; if k > 0 { got.push(format!("{} {}", k, p.items[s.item as usize].name.to_lowercase())); } } }
        g.say(if got.is_empty() { "Nothing to take".to_string() } else { format!("Took {}", got.join(", ")) });
    }

    pub fn key_up(&mut self, g: &mut Game, k: &str) { match k { "w" => g.s.player.keys[0] = false, "d" => g.s.player.keys[1] = false, "s" => g.s.player.keys[2] = false, "a" => g.s.player.keys[3] = false, "shift" => self.shift = false, "space" => g.s.player.trigger = None, "ctrl" => self.ctrl = false, _ => {} } }
    pub fn key_down(&mut self, g: &mut Game, k: &str) {
        self.aim(g);
        let toggle = |o: Open, me: Open| if o == me { Open::None } else { me };
        match k {
            "w" => g.s.player.keys[0] = true, "d" => g.s.player.keys[1] = true, "s" => g.s.player.keys[2] = true, "a" => g.s.player.keys[3] = true,
            "shift" => self.shift = true, "ctrl" => self.ctrl = true, "alt" => self.alt = !self.alt,
            "e" => self.open = if self.open == Open::None { Open::Character } else { Open::None },
            "escape" => self.open = if self.open == Open::None { Open::Help } else { Open::None },
            "t" => self.open = toggle(self.open, Open::Tech), "p" => self.open = toggle(self.open, Open::Stats),
            "m" => { self.open = toggle(self.open, Open::Map); self.map_pan = (0, 0); }
            "space" => g.s.player.trigger = Some(self.shift),
            "c" => g.next_gun(),
            "f" => g.pick_ground(),
            "q" => {
                if g.s.player.hand.n > 0 { g.put_hand_away(); return; }
                if !g.s.player.aim_world { return; }
                let (x, y) = g.s.player.aim;
                if let Some(e) = g.s.world.get(g.entity_under(x, y)) { let d = e.dir; if let Some(i) = g.p.ents[e.p as usize].item { g.grab(i); if g.s.player.hand.n > 0 { g.s.player.hand_dir = d; } else { g.say(format!("You have no {}", g.p.items[i as usize].name.to_lowercase())); } } }
            }
            "r" => {
                if g.ghost().is_some() { let b = if self.shift { 3 } else { 1 }; g.s.player.hand_dir = (g.s.player.hand_dir + b) % 4; g.s.player.last_built = None; }
                else if g.s.player.aim_world { let (x, y) = g.s.player.aim; let id = g.entity_under(x, y); if id != 0 && g.in_reach(id) { g.rotate_entity(id, self.shift); } }
            }
            d if d.len() == 1 && d.as_bytes()[0].is_ascii_digit() => { let i = (d.as_bytes()[0] - b'0') as usize; let i = (i + 9) % 10; if let Some(k) = g.s.player.quick[i] { if g.s.player.hand.get() == Some(k) { g.put_hand_away(); } else { g.grab(k); if g.s.player.hand.n == 0 { g.say(format!("You have no {}", g.p.items[k as usize].name.to_lowercase())); } } } }
            _ => {}
        }
        // Closing windows when their entity is gone is handled on the next tick.
        self.aim(g);
    }

    pub fn tidy(&mut self, g: &Game) { if let Open::Entity(id) = self.open { if g.s.world.get(id).is_none() || !g.in_reach(id) { self.open = Open::None; } } }
}

fn close(right: i32, top: i32) -> Elem { Elem::Button { r: R::new(right - 30, top + 6, 24, 24), text: "x".into(), act: Act::Close, on: true } }

/// Choose what an assembler makes, handing back what it held.
pub fn set_recipe(g: &mut Game, id: u32, r: usize) { change_recipe(g, id, Some(r)); }
pub fn clear_recipe(g: &mut Game, id: u32) { change_recipe(g, id, None); }
fn change_recipe(g: &mut Game, id: u32, r: Option<usize>) { g.refresh(); let p = g.p.clone(); for s in g.set_recipe(id, r) { g.s.player.add(&p, s.item, s.n); } g.refresh(); }
