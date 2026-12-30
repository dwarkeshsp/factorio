//! The windows that are not about one machine: quickbars and shortcuts, technologies, graphs, blueprints, planners, item selection and help.
use crate::circuits::Hue;
use crate::gfx::*;
use crate::combat::{BEASTS, POND, SOIL};
use crate::history::{Series, POINTS, SPANS};
use crate::plans::*;
use crate::player::Link;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;

const LINES: [u32; 10] = [0xf2b84b, 0x5cb8e6, 0xe8705a, 0x7fcf6b, 0xc58be8, 0xf08fb8, 0x4fd0bd, 0xd9d56a, 0x9fb0ff, 0xc99a6b];
/// Rows of a graph window's list on screen at once.
pub const ROWS: i32 = 8;
const DIVIDE: C = rgb(0x3a444e);
pub fn label(v: &mut Vec<Elem>, x: i32, y: i32, size: u8, bold: bool, c: C, t: impl Into<String>) { v.push(Elem::Label { x, y, size, bold, text: t.into(), c }); }

/// Text broken into lines of about `n` letters.
pub fn wrap(t: &str, n: usize) -> Vec<String> { let mut out = vec![String::new()]; for w in t.split(' ') { if !out.last().unwrap().is_empty() && out.last().unwrap().len() + 1 + w.len() > n { out.push(String::new()); } let l = out.last_mut().unwrap(); if !l.is_empty() { l.push(' '); } *l += w; } out }
/// A name short enough for `n` letters, keeping the number at its end that tells it from its kin.
fn trim(t: &str, n: usize) -> String { if t.len() <= n { return t.into(); } let tail = if t.ends_with(|c: char| c.is_ascii_digit()) { &t[t.len() - 2..] } else { "" }; format!("{}.{tail}", t[..n - 1 - tail.len()].trim_end()) }
/// Power in words, rounded: what machines draw is kept in whole joules a tick, a hair under the round figure.
pub fn joules(j: i64) -> String { if j >= 999_950_000 { let k = (j + 5_000_000) / 10_000_000; return format!("{} GJ", format!("{}.{:02}", k / 100, k % 100).trim_end_matches('0').trim_end_matches('.')); } watts(j).replace('W', "J") }
pub fn watts(w: i64) -> String {
    let (n, unit) = if w >= 999_950 { let k = (w + 5000) / 10_000; (format!("{}.{:02}", k / 100, k % 100), "MW") } else { let k = (w + 50) / 100; (format!("{}.{}", k / 10, k % 10), "kW") };
    format!("{} {unit}", n.trim_end_matches('0').trim_end_matches('.'))
}
/// A recipe's picture. One that makes several things shows them all; one of several ways to make a thing has what it starts from in the corner.
pub fn recipe_art(p: &Protos, r: usize, px: i32) -> Sprite {
    let rec = &p.recipes[r];
    let shared = p.recipes.iter().filter(|q| q.item == rec.item).count() > 1;
    let from = rec.ingr.iter().map(|i| i.0).find(|i| *i != p.water).filter(|_| shared);
    let parts: Vec<(Id, i32, i32, i32)> = if rec.products.len() > 2 { let k = px * 58 / 100; let (a, b) = (px - k, (px - k) / 2); vec![(rec.products[2].0, b, 0, k), (rec.products[0].0, 0, a, k), (rec.products[1].0, a, a, k)] }
        else if let Some(i) = from { let (k, s) = (px * 84 / 100, px / 2); vec![(rec.item, px - k, px - k, k), (i, 0, 0, s)] }
        else { return crate::art::icon(p, rec.item, px) };
    let mut out = Sprite { w: px, h: px, ox: 0, oy: 0, px: vec![[0; 4]; (px * px) as usize] };
    for (i, x, y, k) in parts {
        let s = crate::art::icon(p, i, k);
        for b in 0..s.h { for a in 0..s.w {
            let (tx, ty, c) = (x + s.ox + a, y + s.oy + b, s.px[(b * s.w + a) as usize]);
            if tx < 0 || ty < 0 || tx >= px || ty >= px || c[3] == 0 { continue; }
            let d = &mut out.px[(ty * px + tx) as usize];
            let (n, o) = (c[3] as u32, d[3] as u32 * (255 - c[3] as u32) / 255);
            for j in 0..3 { d[j] = ((c[j] as u32 * n + d[j] as u32 * o) / (n + o)) as u8; }
            d[3] = (n + o) as u8;
        } }
    }
    out
}
/// A rate a minute, given in thousandths.
pub fn rate(m: i64) -> String { if m >= 10_000_000 { format!("{}.{}k/m", m / 1_000_000, m % 1_000_000 / 100_000) } else if m >= 100_000 { format!("{}/m", (m + 500) / 1000) } else { format!("{}.{}/m", m / 1000, m % 1000 / 100) } }

/// Where every technology's card stands: a column for each step from the start, ordered to keep lines short.
fn tree(p: &Protos) -> Vec<(i32, i32)> {
    let n = p.techs.len();
    let mut depth = vec![0usize; n];
    for _ in 0..n { let mut same = true; for (i, t) in p.techs.iter().enumerate() { let d = t.prereqs.iter().map(|q| depth[*q] + 1).max().unwrap_or(0); if d != depth[i] { depth[i] = d; same = false; } } if same { break; } }
    let mut row = vec![0i32; n];
    for d in 0..=depth.iter().copied().max().unwrap_or(0) {
        let mut col: Vec<usize> = (0..n).filter(|i| depth[*i] == d).collect();
        let pull = |i: usize, row: &Vec<i32>| { let q = &p.techs[i].prereqs; if q.is_empty() { i as i32 * 100 } else { q.iter().map(|k| row[*k] * 100).sum::<i32>() / q.len() as i32 } };
        col.sort_by_key(|i| (pull(*i, &row), *i));
        // Each card wants to sit level with what it needs, one below the other at least.
        let mut next = 0;
        for i in col { let want = if d == 0 { 0 } else { pull(i, &row) / 100 - 1 }; row[i] = want.max(next); next = row[i] + 1; }
    }
    (0..n).map(|i| (depth[i] as i32, row[i])).collect()
}
pub fn bonus(k: &str, n: i64) -> String { match k { "mining_speed_pct" => format!("Character mines {n}% faster"), "inventory_slots" => format!("{n} more inventory slots"), "lab_speed_pct" => format!("Labs work {n}% faster"), "hand" => format!("Inserters carry {n} more"), "bulk_hand" => format!("Bulk inserters carry {n} more"), "drill_productivity_pct" => format!("{n}% more from every drill and pumpjack"),
    "robot_speed_pct" => format!("Robots fly {n}% faster"), "robot_cargo" => format!("Robots carry {n} more"), "leave_plans" => "Destroyed buildings leave plans to rebuild them".into(),
    "bullet_damage_pct" => format!("Bullets do {n}% more damage"), "turret_damage_pct" => format!("Gun turrets do {n}% more damage"), "shooting_speed_pct" => format!("Guns fire {n}% faster"), "laser_damage_pct" => format!("Lasers do {n}% more damage"), "destroyer_damage_pct" => format!("Destroyers do {n}% more damage"), "discharge_damage_pct" => format!("Discharge defense does {n}% more damage"), "laser_speed_pct" => format!("Laser turrets fire {n}% faster"), "fire_damage_pct" => format!("Fire does {n}% more damage"), "grenade_damage_pct" => format!("Grenades do {n}% more damage"), k => format!("{}: +{n}", k.replace("_pct", " (%)").replace('_', " ")) } }

/// Each point averaged with its neighbours, so that single items leaving a machine read as a rate.
fn smooth(v: Vec<i64>) -> Vec<i64> { (0..v.len()).map(|i| { let s = &v[i.saturating_sub(4)..(i + 5).min(v.len())]; s.iter().sum::<i64>() / s.len() as i64 }).collect() }

/// The size of the whole tree, and the part of it on screen, in pixels.
pub fn tech_size(p: &Protos) -> (i32, i32) { let t = tree(p); (t.iter().map(|k| k.0).max().unwrap_or(0) * 190 + 200, t.iter().map(|k| k.1).max().unwrap_or(0) * 84 + 90) }

/// Why a science pack cannot be made yet, or None if it can.
fn lock_on(g: &Game, i: Id) -> Option<String> {
    let p = &g.p;
    let rs: Vec<usize> = (0..p.recipes.len()).filter(|r| p.recipes[*r].item == i).collect();
    if rs.is_empty() { return Some("Comes from launching a satellite".into()); }
    if rs.iter().any(|r| g.s.research.enabled[*r]) { return None; }
    p.techs.iter().find(|t| t.unlocks.iter().any(|r| rs.contains(r))).map(|t| format!("Not yet: research {}", t.name))
}

impl Ui {
    /// The two lists of the open graph window.
    fn graphs<'a>(&self, g: &'a Game) -> [Option<&'a Series>; 3] {
        let h = &g.s.player.history;
        let two = match self.open {
            Open::Stats => match self.stat_tab { 0 | 1 => [Some(&h.made), Some(&h.used)], 2 => [Some(&h.built), Some(&h.removed)], 3 => [Some(&h.smoked), Some(&h.soaked)], _ => [Some(&h.killed), Some(&h.lost)] },
            Open::Power(id) => { let n = g.net_name(g.layout.net.get(id as usize).copied().unwrap_or(-1)); let s = n.and_then(|n| h.power.get(&n)); return [s.map(|s| &s.0), s.map(|s| &s.1), n.and_then(|n| h.held.get(&n))]; }
            _ => [None, None],
        };
        [two[0], two[1], None]
    }
    /// Totals of one side in the open graph window: items and fluids have a page each.
    fn sums(&self, g: &Game, s: &Series) -> Vec<(Id, i64)> { let mut v = s.totals(self.span); if self.open == Open::Stats && self.stat_tab < 2 { v.retain(|q| g.p.fluid(q.0) == (self.stat_tab == 1)); } v }
    /// Scroll the list on one side of a graph window by rows of two.
    pub fn move_list(&mut self, g: &Game, side: usize, by: i32) { let n = self.graphs(g)[side].map_or(0, |s| self.sums(g, s).len() as i32); let per = self.columns(g).2; self.rows[side] = (self.rows[side] + by).clamp(0, ((n + per - 1) / per - ROWS).max(0)); }
    /// How wide each graph is, how far apart they are, and how many things lie side by side below: three graphs share the room of two.
    fn columns(&self, g: &Game) -> (i32, i32, i32) { if self.graphs(g)[2].is_some() { (284, 294, 1) } else { (420, 442, 2) } }
    /// The side of a graph window the pointer is on.
    pub fn list_side(&self, g: &Game) -> usize { let c = self.columns(g); ((self.mouse.0 - self.place(890, 590).0 - 14 + (c.1 - c.0) / 2) / c.1).clamp(0, if c.2 == 1 { 2 } else { 1 }) as usize }
    /// A press on a list's scroll bar brings that part of the list up.
    pub fn jump_list(&mut self, g: &Game, side: usize) { let y = self.place(890, 590).1 + 284; let n = self.graphs(g)[side].map_or(0, |s| self.sums(g, s).len() as i32); let per = self.columns(g).2; let to = (self.mouse.1 - y) * ((n + per - 1) / per) / (ROWS * 34) - ROWS / 2; self.rows[side] = 0; self.move_list(g, side, to); }
    fn tech_view(&self) -> (i32, i32) { (self.w - 40 - 319 - 16, self.h - 112 - 35 - 56) }
    /// Move the tree, keeping some of it in view.
    pub fn move_tree(&mut self, p: &Protos, dx: i32, dy: i32) { let (a, v) = (tech_size(p), self.tech_view()); self.tech_pan = ((self.tech_pan.0 + dx).clamp((v.0 - a.0).min(0), 0), (self.tech_pan.1 + dy).clamp((v.1 - a.1).min(0), 0)); }
    /// Bring the chosen technology's card into view.
    pub fn show_tech(&mut self, p: &Protos) { let (c, q) = tree(p)[self.tech]; let v = self.tech_view(); self.tech_pan = (0, 0); self.move_tree(p, v.0 / 2 - c * 190 - 90, v.1 / 2 - q * 84 - 40); }
    /// Drag a scroll bar's handle.
    pub fn move_bar(&mut self, p: &Protos, down: bool, by: (i32, i32)) { let (a, v) = (tech_size(p), self.tech_view()); if down { self.move_tree(p, 0, -by.1 * a.1 / v.1.max(1)); } else { self.move_tree(p, -by.0 * a.0 / v.0.max(1), 0); } }
    /// Bottom of the screen: crafting queue, two quickbars, and the shortcut bar.
    pub fn bottom(&self, g: &Game, v: &mut Vec<Elem>) {
        let pl = &g.s.player;
        let (w, h) = (self.w, self.h);
        let rows = self.quickbars();
        let (qx, qt) = (w / 2 - 5 * (S + 2), h - rows as i32 * (S + 2) - 6);
        v.push(Elem::Area { r: R::new(qx - 28, qt - 6, 10 * (S + 2) + 34, rows as i32 * (S + 2) + 12), act: Act::Panel });
        for b in 0..rows {
            let y = qt + b as i32 * (S + 2);
            v.push(Elem::Tab { r: R::new(qx - 24, y, 20, S), text: (self.shown_bar(b) + 1).to_string(), act: Act::Bar(b), on: b == 0 });
            for i in 0..10 {
                let r = R::new(qx + i as i32 * (S + 2), y, S, S);
                let act = Act::Quick(b * 10 + i);
                self.link(g, v, r, pl.quick[self.shown_bar(b) * 10 + i], act);
                if b == 0 { label(v, r.x + 3, r.y, 10, true, SOFT, ((i + 1) % 10).to_string()); }
            }
        }
        // Crafting queue, one square for each run of the same recipe.
        let jobs = &pl.jobs;
        let (mut i, mut n) = (0, 0);
        while i < jobs.len() && n < 18 {
            let mut k = i;
            while k + 1 < jobs.len() && jobs[k + 1].recipe == jobs[i].recipe { k += 1; }
            let rec = &g.p.recipes[jobs[i].recipe as usize];
            let r = R::new(10 + n % 9 * (S + 2), h - S - 8 - n / 9 * (S + 8), S, S);
            v.push(Elem::Slot { r, item: Some(rec.item), n: (k - i + 1) as u32 * rec.count, act: Act::Job(k), dim: false, mark: false });
            if i == 0 { v.push(Elem::Bar { r: R::new(r.x, r.y - 6, S, 5), k: (jobs[0].prog * 100 / g.job_ticks(&jobs[0]).max(1)) as i32, c: ACCENT }); }
            i = k + 1; n += 1;
        }
        // Shortcut bar.
        let (sx, qy) = (qx + 10 * (S + 2) + 14, h - 2 * (S + 2) - 6);
        v.push(Elem::Area { r: R::new(sx - 4, qy - 6, 5 * (S + 2) + 6, 2 * (S + 2) + 12), act: Act::Panel });
        let t = pl.tool;
        // Clear of the line about the tool in hand.
        let lift = if t == Tool::None { 0 } else { 30 };
        let l = &pl.plans;
        for (k, (gl, on, tip)) in [(Glyph::Undo, !l.undo.is_empty(), "Undo  Ctrl+Z"), (Glyph::Redo, !l.redo.is_empty(), "Redo  Ctrl+Y"), (Glyph::Copy, t == Tool::Copy, "Copy an area  Ctrl+C"), (Glyph::Cut, t == Tool::Cut, "Cut an area  Ctrl+X"), (Glyph::Paste, t == Tool::Paste, "Paste  Ctrl+V"),
            (Glyph::Info, self.alt, "Show what machines make  Alt"), (Glyph::Print, t == Tool::NewPrint, "New blueprint  Alt+B"), (Glyph::Decon, t == Tool::Decon, "Mark for removal  Alt+D  (right-click: settings)"), (Glyph::Upgrade, t == Tool::Upgrade, "Mark for upgrade  Alt+U  (right-click: settings)"), (Glyph::Library, self.open == Open::Library, "Blueprint library  B"), (Glyph::Artillery, t == Tool::Artillery, "Artillery remote  Alt+T"),
            (Glyph::RedWire, t == Tool::Wire(Hue::Red), "Red wire  Alt+R"), (Glyph::GreenWire, t == Tool::Wire(Hue::Green), "Green wire  Alt+G"), (Glyph::CopperWire, t == Tool::Wire(Hue::Copper), "Copper wire  Alt+C")].into_iter().enumerate() {
            // The remote shows once there is artillery, and wires once there are circuits, above the rest.
            if gl == Glyph::Artillery && !g.has_artillery() || k > 10 && !g.has_circuits() { continue; }
            let row = if k < 10 { k as i32 / 5 } else { -1 };
            v.push(Elem::Glyph { r: R::new(sx + k as i32 % 5 * (S + 2), qy + row * (S + 2) - if row < 0 { 6 + lift } else { 0 }, S, S), g: gl, act: Act::Do(gl), on, tip });
        }
        for (k, (gl, on, tip)) in self.vehicle_buttons(g).into_iter().enumerate() { let k = k as i32 + 1; v.push(Elem::Glyph { r: R::new(sx + k % 5 * (S + 2), qy - (S + 2) - 6 - lift - k / 5 * (S + 2), S, S), g: gl, act: Act::Do(gl), on, tip }); }
        // What the buttons do with the tool in hand.
        let paged = matches!(t, Tool::Print(i) if pl.plans.shelf.get(&i).map_or(false, |s| s.kind() == 3));
        let hint = match g.tool() {
            Tool::None => "",
            Tool::Copy => "Copy: drag over buildings.  Shift: make it a blueprint.  Q: stop", Tool::Cut => "Cut: drag over buildings to copy them and mark them for removal.  Q: stop",
            Tool::Paste => "Paste: click to plan it.  R: turn.  H, V: flip.  Shift: build around obstacles.  Shift+wheel: older copies.  Q: stop",
            Tool::NewPrint => "New blueprint: drag over buildings.  Q: stop", Tool::Print(_) if !paged => "Blueprint: click to plan it here.  R: turn.  H, V: flip.  Shift: build around obstacles.  Q: stop",
            Tool::Print(_) => "Book: click to plan its blueprint here.  Shift+wheel: turn the pages.  R: turn.  H, V: flip.  Q: stop",
            Tool::Downgrade => "",
            Tool::Decon => "Mark for removal: drag over things.  Shift or right button: take marks off.  Q: stop", Tool::Upgrade => "Mark for upgrade: drag over things.  Right button: the way back.  Shift: take marks off.  Q: stop",
            Tool::Wire(_) => "Wire: click one thing, then the next.  The same again takes the wire off.  Q: stop",
            Tool::Artillery => "Artillery remote: click a spot, here or on the map (M), for one shell.  Q or right button: stop",
            Tool::Spider => "Spidertron remote: drag over spidertrons, right-click where to go.  Shift: add a stop.  Q: stop",
            Tool::Zap => "Discharge defense remote: right-click to set it off.  Q: stop",
            Tool::Ghost(_) => "You have none, so this places a ghost to fill in later.  R: turn.  Q: stop",
        };
        let up = if g.has_artillery() || g.has_circuits() { 46 } else { 0 };
        if !hint.is_empty() { v.push(Elem::Box { r: R::new(qx - 28, qy.min(qt) - 34 - up, 676, 24), c: [20, 24, 28, 215] }); label(v, qx - 20, qy.min(qt) - 31 - up, 12, false, TEXT, hint); }
        if let Some(b) = self.bar_menu {
            let r = R::new(qx - 28, qt - 10 * 30 - 20, 10 * 28 + 44, 10 * 30 + 12);
            v.push(Elem::Area { r, act: Act::Panel });
            v.push(Elem::Box { r, c: rgb(0x262c33) });
            for k in 0..10 {
                let y = r.y + 6 + k as i32 * 30;
                v.push(Elem::Tab { r: R::new(r.x + 6, y, 26, 28), text: (k + 1).to_string(), act: Act::SetBar(b, k), on: (0..rows).any(|b| self.shown_bar(b) == k) });
                for i in 0..10 { self.link(g, v, R::new(r.x + 36 + i as i32 * 28, y, 27, 27), pl.quick[k * 10 + i], Act::SetBar(b, k)); }
            }
        }
    }
    fn link(&self, g: &Game, v: &mut Vec<Elem>, r: R, l: Option<Link>, act: Act) {
        let pl = &g.s.player;
        match l {
            Some(Link::Tool(Tool::Print(i))) => { let s = pl.plans.shelf.get(&i); v.push(Elem::Paper { r, icons: s.map_or(vec![], |d| d.icons().clone()), act, name: s.map_or(String::new(), |d| d.title()), mark: pl.tool == Tool::Print(i), what: s.map_or(0, |d| d.kind()) }) }
            Some(Link::Tool(t)) => { let (g, tip) = match t { Tool::Copy => (Glyph::Copy, "Copy"), Tool::Cut => (Glyph::Cut, "Cut"), Tool::NewPrint => (Glyph::Print, "New blueprint"), Tool::Upgrade => (Glyph::Upgrade, "Mark for upgrade"), Tool::Wire(Hue::Red) => (Glyph::RedWire, "Red wire"), Tool::Wire(Hue::Green) => (Glyph::GreenWire, "Green wire"), Tool::Wire(Hue::Copper) => (Glyph::CopperWire, "Copper wire"), _ => (Glyph::Decon, "Mark for removal") }; v.push(Elem::Glyph { r, g, act, on: pl.tool == t, tip }); }
            l => { let item = match l { Some(Link::Item(i)) => Some(i), _ => None }; let n = item.map_or(0, |k| pl.count(k) + if pl.hand.get() == Some(k) { pl.hand.n } else { 0 }); v.push(Elem::Slot { r, item, n, act, dim: n == 0, mark: item.is_some() && item == pl.hand.get() }); }
        }
    }

    /// Top right: small map, buttons for the big windows, and the research under way.
    pub fn corner(&self, g: &Game, v: &mut Vec<Elem>) {
        let x = self.w - 214;
        if !self.more.chart && self.option(0) { v.push(Elem::Area { r: R::new(x, 6, 206, 206), act: Act::Small }); }
        for (k, (gl, tip)) in [(Glyph::Tech, "Technologies  T"), (Glyph::Stats, "Production  P"), (Glyph::Map, "Map  M or Tab"), (Glyph::Library, "Blueprint library  B"), (Glyph::Alerts, "Which alerts to show"), (Glyph::Help, "All controls  Esc")].into_iter().enumerate() { v.push(Elem::Glyph { r: R::new(x + k as i32 * 34 + 1, 215, 33, 30), g: gl, act: Act::Do(gl), on: false, tip }); }
        let b = R::new(x, 248, 206, 46);
        v.push(Elem::Area { r: b, act: Act::OpenTech });
        match g.s.research.current {
            Some(t) => {
                let k = g.s.research.progress[t] * 100 / (g.cost(t) * g.p.techs[t].unit_ticks * 1000).max(1);
                let mut name = g.tech_name(t); if name.len() > 24 { name.truncate(22); name += "..."; }
                label(v, b.x + 8, b.y + 5, 12, true, TEXT, name); label(v, b.x + 172, b.y + 22, 12, false, TEXT, format!("{k}%")); v.push(Elem::Bar { r: R::new(b.x + 8, b.y + 28, 156, 9), k: k as i32, c: ACCENT });
            }
            None => { label(v, b.x + 8, b.y + 5, 12, true, SOFT, "No research selected"); label(v, b.x + 8, b.y + 24, 11, false, SOFT, "Press T for technologies"); }
        }
        self.pins(g, v); self.layer_switches(v);
        // For someone who has read nothing.
        if g.s.world.tick < 36_000 && self.option(2) && self.open == Open::None && !self.afar() { label(v, 12, 8, 13, true, rgb(0xffe9b0), "Esc: menu and list of all controls"); }
    }

    pub fn techs(&self, g: &Game, v: &mut Vec<Elem>) {
        let p = &g.p;
        let l = &g.s.player.plans;
        let (x, y, w, h) = (20, 12, self.w - 40, self.h - 112);
        panel(v, R::new(x, y, w, h), "Technologies");
        // Left: the queue, then the chosen technology.
        let lx = x + 14;
        label(v, lx, y + 40, 12, true, SOFT, format!("Research queue ({} of 7)", l.queue.len()));
        for k in 0..7 { let r = R::new(lx + k as i32 * 42, y + 60, S, S); match l.queue.get(k) { Some(t) => v.push(Elem::Slot { r, item: art_of(p, *t), n: (g.s.research.progress[*t] * 100 / (p.techs[*t].count as i64 * p.techs[*t].unit_ticks * 1000).max(1)) as u32, act: Act::Unqueue(*t), dim: false, mark: k == 0 }), None => v.push(Elem::Slot { r, item: None, n: 0, act: Act::Panel, dim: true, mark: false }) } }
        v.push(Elem::Line { x0: x + 1, y0: y + 110, x1: x + 316, y1: y + 110, c: DIVIDE });
        let t = &p.techs[self.tech];
        let mut ly = y + 118;
        let mut put = |v: &mut Vec<Elem>, size: u8, bold: bool, c: C, t: String| { for s in wrap(&t, if size > 14 { 27 } else { 42 }) { label(v, lx, ly, size, bold, c, s); ly += size as i32 + 7; } ly };
        put(v, 16, true, TEXT, g.tech_name(self.tech));
        let done = g.s.research.done[self.tech];
        if done { put(v, 13, true, GOOD, "Researched".into()); }
        match t.trigger {
            Some((i, n)) => { put(v, 12, false, SOFT, "Found by making things, not in a lab:".into()); let have = (g.s.stats.machine_made[i as usize] + g.s.stats.hand_made[i as usize]).min(n as u64); ly = put(v, 12, true, TEXT, if done { format!("Make {} {}", n, p.items[i as usize].name.to_lowercase()) } else { format!("Make {} {} ({} so far)", n, p.items[i as usize].name.to_lowercase(), have) }); }
            None => {
                ly = put(v, 12, false, SOFT, format!("{} units, {} s each in one lab", g.cost(self.tech), t.unit_ticks / 60));
                // Every science pack by name; one that cannot be made yet says what unlocks it.
                for i in &t.packs {
                    let lock = (!done).then(|| lock_on(g, *i)).flatten();
                    v.push(Elem::Slot { r: R::new(lx, ly, 26, 26), item: Some(*i), n: 0, act: Act::Panel, dim: false, mark: false });
                    label(v, lx + 34, ly + if lock.is_some() { -2 } else { 5 }, 12, true, TEXT, format!("{} {}", g.cost(self.tech), p.items[*i as usize].name.to_lowercase()));
                    if let Some(l) = lock { label(v, lx + 34, ly + 13, 11, false, BAD, trim(&l, 42)); }
                    ly += 30;
                }
                ly += 8;
                let k = g.s.research.progress[self.tech] * 100 / (g.cost(self.tech) * t.unit_ticks * 1000).max(1);
                if !done { v.push(Elem::Bar { r: R::new(lx, ly, 200, 9), k: k as i32, c: ACCENT }); label(v, lx + 210, ly - 4, 12, false, SOFT, format!("{k}%")); ly += 20; }
            }
        }
        if !t.unlocks.is_empty() { label(v, lx, ly, 12, true, SOFT, "Unlocks"); ly += 19; for (k, i) in t.unlocks.iter().enumerate() { v.push(Elem::Slot { r: R::new(lx + k as i32 % 7 * 42, ly + k as i32 / 7 * 42, S, S), item: Some(p.recipes[*i].item), n: 0, act: Act::Look(*i), dim: false, mark: false }); } ly += (t.unlocks.len() as i32 + 6) / 7 * 42 + 6; }
        for (k, n) in &t.bonus { label(v, lx, ly, 12, true, TEXT, bonus(k, *n)); ly += 20; }
        if !done && t.trigger.is_none() {
            let miss: Vec<&str> = t.prereqs.iter().filter(|q| !g.s.research.done[**q] && !l.queue.contains(q)).map(|q| p.techs[*q].name.as_str()).collect();
            let wait: Vec<usize> = g.needed(self.tech);
            let made = wait.iter().copied().find(|t| p.techs[*t].trigger.is_some());
            if l.queue.contains(&self.tech) { label(v, lx, ly + 4, 12, true, GOOD, if l.queue[0] == self.tech { "Being researched" } else { "Waiting in the queue" }); label(v, lx, ly + 22, 11, false, SOFT, "Right-click it in the queue to take it out"); }
            else {
                let (n, first) = (wait.len(), l.queue.is_empty());
                let room = 7usize.saturating_sub(l.queue.len());
                let text = if made.is_some() { "Start research".to_string() } else if n > room && room > 0 { format!("Queue the first {room} of {n} to it") } else if n > 1 { format!("Queue it and {} before it", n - 1) } else if first { "Start research".into() } else { "Add to queue".into() };
                v.push(Elem::Button { r: R::new(lx, ly + 4, 230, 32), text, act: Act::StartResearch(self.tech), on: made.is_none() && room > 0 });
                ly += 42;
                if made.is_none() && n > room { label(v, lx, ly, 11, false, BAD, if room == 0 { "The queue is full" } else { "The queue has no room for all of them" }); ly += 18; }
                if !miss.is_empty() {
                    label(v, lx, ly, 12, true, BAD, "Needs first:");
                    // Set as running text: with many of them a list would not fit.
                    let mut lines = vec![String::new()];
                    for (k, m) in miss.iter().enumerate() {
                        let m = if k + 1 < miss.len() { format!("{m},") } else { m.to_string() };
                        let l = lines.last_mut().unwrap();
                        if l.is_empty() { *l = m; } else if l.len() + m.len() < 40 { l.push(' '); l.push_str(&m); } else { lines.push(m); }
                    }
                    for (k, t) in lines.into_iter().enumerate() { label(v, lx, ly + 19 + k as i32 * 18, 12, false, TEXT, t); }
                }
            }
        }
        // Right: the tree, or what a search finds.
        let r = R::new(x + 318, y + 34, w - 319, h - 35);
        v.push(Elem::Box { r, c: rgb(0x1d2228) });
        v.push(Elem::Area { r, act: Act::TechArea });
        v.push(Elem::Clip(Some(r)));
        let words = self.search.to_lowercase();
        if !words.is_empty() {
            let hit = p.techs.iter().enumerate().filter(|(_, t)| t.name.to_lowercase().contains(&words) || t.unlocks.iter().any(|i| p.recipes[*i].name.to_lowercase().contains(&words)));
            for (k, (i, _)) in hit.take(35).enumerate() { v.push(Elem::TechCard { r: R::new(r.x + 14 + k as i32 % 5 * 178, r.y + 44 + k as i32 / 5 * 84, 158, 72), t: i, sel: i == self.tech }); }
        } else {
            let at: Vec<R> = tree(p).iter().map(|(c, q)| R::new(r.x + 14 + c * 190 + self.tech_pan.0, r.y + 44 + q * 84 + self.tech_pan.1, 158, 72)).collect();
            let (tw, th) = tech_size(p);
            for (i, t) in p.techs.iter().enumerate() { for q in &t.prereqs {
                let (a, b) = (at[*q], at[i]); let hot = i == self.tech || *q == self.tech;
                let c = if hot { ACCENT } else { rgb(0x4a555e) };
                let (y0, y1, mx) = (a.y + a.h / 2, b.y + b.h / 2, b.x - 16);
                if b.x < r.x || a.x > r.x + r.w { continue; }
                for (p0, p1) in [((a.x + a.w, y0), (mx, y0)), ((mx, y0), (mx, y1)), ((mx, y1), (b.x, y1))] { v.push(Elem::Line { x0: p0.0, y0: p0.1, x1: p1.0, y1: p1.1, c }); }
            } }
            for i in 0..p.techs.len() { let b = at[i]; if b.x < r.x + r.w && b.x + b.w > r.x && b.y < r.y + r.h && b.y + b.h > r.y { v.push(Elem::TechCard { r: b, t: i, sel: i == self.tech }); } }
            // Scroll bars, for a tree larger than the window.
            for (down, len, all, pan) in [(false, r.w - 16, tw, self.tech_pan.0), (true, r.h - 56, th, self.tech_pan.1)] {
                let track = if down { R::new(r.x + r.w - 13, r.y + 40, 11, len) } else { R::new(r.x + 2, r.y + r.h - 13, len, 11) };
                let view = if down { r.h - 56 } else { r.w - 16 };
                if all <= view { continue; }
                let (n, o) = (len * view / all, len * -pan / all);
                v.push(Elem::Box { r: track, c: rgb(0x15191d) });
                v.push(Elem::Box { r: if down { R::new(track.x + 1, track.y + o, 9, n) } else { R::new(track.x + o, track.y + 1, n, 9) }, c: rgb(0x6f7f8a) });
                v.push(Elem::Area { r: track, act: Act::TechBar(down) });
            }
        }
        v.push(Elem::Clip(None));
        v.push(Elem::Box { r: R::new(r.x, r.y, r.w, 38), c: rgb(0x1d2228) });
        v.push(Elem::Area { r: R::new(r.x, r.y, r.w, 38), act: Act::Panel });
        v.push(Elem::Field { r: R::new(r.x + 10, r.y + 8, 220, 24), text: self.search.clone(), hint: "Search (Ctrl+F)", field: Field::Search, on: self.field == Some(Field::Search), all: self.all });
        
        label(v, r.x + 246, r.y + 12, 11, false, SOFT, "Drag, wheel (Shift: sideways) or arrow keys move the tree.  Shift+click: add to the queue, with Ctrl: put first");
        v.push(close(x + w - 4, y));
    }

    fn spans(&self, v: &mut Vec<Elem>, x: i32, y: i32) { for (k, (_, name)) in SPANS.iter().enumerate() { v.push(Elem::Tab { r: R::new(x + k as i32 * 47, y, 46, 24), text: name.to_string(), act: Act::Span(k), on: k == self.span }); } }

    /// One side of a graph window: the graph, then a row for each line in it.
    fn side(&self, g: &Game, v: &mut Vec<Elem>, x: i32, y: i32, title: &str, s: Option<&Series>, name: &dyn Fn(Id) -> (Option<Id>, String, u32), show: &dyn Fn(i64) -> String, scale: i64) {
        let (wide, apart, per) = self.columns(g);
        label(v, x, y, 13, true, TEXT, title);
        let all = s.map_or(vec![], |s| self.sums(g, s));
        let ticks = s.map_or(1, |s| s.ticks(self.span));
        let on = |i: &Id| self.only.is_empty() || self.only.contains(i);
        let color = |k: usize| rgb(LINES[k % LINES.len()]);
        let shown: Vec<(usize, Id)> = all.iter().enumerate().filter(|(_, t)| on(&t.0)).map(|(k, t)| (k, t.0)).take(10).collect();
        let step = s.map_or(1, |s| s.step(self.span)) as i64;
        let lines: Vec<(C, Vec<i64>)> = shown.iter().map(|(k, i)| (color(*k), smooth(s.unwrap().points(self.span).map(|p| p.iter().find(|q| q.0 == *i).map_or(0, |q| q.1) * scale / step).collect()))).collect();
        let top = lines.iter().flat_map(|l| l.1.iter().copied()).max().unwrap_or(0);
        v.push(Elem::Graph { r: R::new(x, y + 24, wide, 170), lines, top, unit: show(top) });
        let most = all.first().map_or(1, |t| t.1).max(1);
        let side = ((x - self.place(890, 590).0 - 14) / apart) as usize;
        let total = (all.len() as i32 + per - 1) / per;
        let cell = if per == 1 { wide - 12 } else { 202 };
        let from = self.rows[side].clamp(0, (total - ROWS).max(0));
        for (k, (i, n)) in all.iter().enumerate().skip((from * per) as usize).take((ROWS * per) as usize) {
            let (cx, cy) = (x + (k as i32 % per) * 208, y + 204 + (k as i32 / per - from) * 34);
            let r = R::new(cx, cy, cell, 32);
            let (icon, text, count) = name(*i);
            v.push(Elem::Slot { r: R::new(cx, cy, 32, 32), item: icon, n: count, act: Act::Only(*i), dim: !on(i), mark: self.only.contains(i) });
            v.push(Elem::Bar { r: R::new(cx + 38, cy + 23, cell - 104, 5), k: (n * 100 / most) as i32, c: if on(i) { color(k) } else { rgb(0x555f68) } });
            label(v, cx + 38, cy + 1, 11, false, TEXT, trim(&text, if per == 1 { 38 } else { 27 }));
            label(v, cx + cell - 60, cy + 16, 11, true, TEXT, show(n * scale / ticks));
            v.push(Elem::Area { r, act: Act::Only(*i) });
        }
        if all.is_empty() { label(v, x, y + 206, 12, false, SOFT, "Nothing in this time"); }
        if total > ROWS {
            let track = R::new(x + wide - 5, y + 204, 10, ROWS * 34 - 2);
            v.push(Elem::Box { r: track, c: rgb(0x15191d) });
            v.push(Elem::Box { r: R::new(track.x + 1, track.y + track.h * from / total, 8, track.h * ROWS / total), c: rgb(0x6f7f8a) });
            v.push(Elem::Area { r: track, act: Act::ListBar(side) });
            label(v, x, y + 477, 11, false, SOFT, format!("{} to {} of {}.  Wheel: more", from * per + 1, ((from + ROWS) * per).min(all.len() as i32), all.len()));
        }
    }

    pub fn stats(&self, g: &Game, v: &mut Vec<Elem>) {
        let (x, y) = self.place(890, 590);
        panel(v, R::new(x, y, 890, 590), "Production");
        for (k, t) in ["Items", "Fluids", "Buildings", "Pollution", "Kills"].iter().enumerate() { v.push(Elem::Tab { r: R::new(x + 14 + k as i32 * 86, y + 42, 84, 26), text: t.to_string(), act: Act::Tab(k), on: k == self.stat_tab }); }
        self.spans(v, x + 456, y + 43);
        if !self.only.is_empty() { v.push(Elem::Button { r: R::new(x + 776, y + 562, 100, 24), text: "Show all".into(), act: Act::AllLines, on: true }); }
        let h = &g.s.player.history;
        let p = &g.p;
        // Counts a tick, shown as thousandths a minute.
        let thing = |i: Id| match i { SOIL => (None, "Ground".into(), 0), POND => (None, "Water".into(), 0), i if i >= BEASTS => (None, p.combat.units[(i - BEASTS) as usize].name.clone(), 0), i => (p.ents[i as usize].item, p.ents[i as usize].name.clone(), 0) };
        let (names, scale) = match self.stat_tab { 0 | 1 => (["Production", "Consumption"], 3_600_000), 2 => (["Built", "Removed"], 3_600_000), 3 => (["Pollution made", "Pollution taken up"], 3_600_000), _ => (["Killed", "Lost"], 3_600_000) };
        let item = |i: Id| (Some(i), p.items[i as usize].name.clone(), 0);
        let name: &dyn Fn(Id) -> (Option<Id>, String, u32) = if self.stat_tab < 2 { &item } else { &thing };
        // Pollution is kept in thousandths.
        let show: &dyn Fn(i64) -> String = if self.stat_tab == 3 { &|n| rate(n / 1000) } else { &rate };
        let _ = h; let l = self.graphs(g);
        for (k, t) in names.iter().enumerate() { self.side(g, v, x + 14 + k as i32 * 442, y + 80, t, l[k], name, show, scale); }
        if self.stat_tab == 4 {
            let c = &g.s.combat; let all = c.evo.iter().map(|v| *v as i128).sum::<i128>().max(1); let pct = |k: usize| c.evo[k] as i128 * 100 / all;
            label(v, x + 456, y + 570, 11, false, SOFT, format!("Evolution of enemies 0.{:03}: time {}%, pollution {}%, nests destroyed {}%", c.evolution(), pct(0), pct(1), pct(2)));
        }
        label(v, x + 14, y + 570, 11, false, SOFT, format!("The graphs cover up to {} points each. Click an item to see only its line.", POINTS));
        v.push(close(x + 886, y));
    }

    pub fn power(&self, g: &Game, id: u32, v: &mut Vec<Elem>) {
        let (x, y) = self.place(890, 590);
        panel(v, R::new(x, y, 890, 590), "Electric network");
        v.push(close(x + 886, y));
        let net = g.layout.net.get(id as usize).copied().unwrap_or(-1);
        let (need, can) = if net >= 0 { g.s.power.get(net as usize).copied().unwrap_or((0, 0)) } else { (0, 0) };
        let got = need.min(can); let made = g.made_now(net);
        let sat = if need > 0 { got * 100 / need } else { 100 };
        let mut bars = vec![("Satisfaction", got, need, if sat >= 100 { GOOD } else if sat > 50 { rgb(0xd9a52f) } else { BAD }), ("Production", made, can, ACCENT)];
        let (mut held, mut room) = (0, 0);
        for e in g.s.world.iter() { let q = &g.p.ents[e.p as usize]; if q.kind == Kind::Accumulator && net >= 0 && g.layout.net.get(e.id as usize) == Some(&net) { held += e.energy; room += q.store; } }
        if room > 0 { bars.push(("Accumulator charge", held, room, rgb(0x6fc7ff))); }
        for (k, (name, n, of, c)) in bars.into_iter().enumerate() {
            let bx = x + 14 + k as i32 * 146;
            label(v, bx, y + 38, 12, true, SOFT, name);
            v.push(Elem::Bar { r: R::new(bx, y + 57, 136, 8), k: if of > 0 { (n * 100 / of) as i32 } else { 0 }, c });
            let t = if k == 2 { format!("{} of {}", joules(n), joules(of)) } else { format!("{} of {}", watts(n), watts(of)) };
            label(v, bx, y + 66, 10, false, TEXT, t);
        }
        self.spans(v, x + 456, y + 43);
        let s = g.net_name(net).and_then(|n| g.s.player.history.power.get(&n));
        let mut many = std::collections::BTreeMap::new();
        for i in &g.layout.electric { if net >= 0 && g.layout.net.get(*i as usize) == Some(&net) { if let Some(e) = g.s.world.get(*i) { *many.entry(e.p).or_insert(0u32) += 1; } } }
        let name = |i: Id| (g.p.ents[i as usize].item, g.p.ents[i as usize].name.clone(), many.get(&i).copied().unwrap_or(0));
        let c = self.columns(g);
        if let Some(s) = self.graphs(g)[2] { self.side(g, v, x + 14 + 2 * c.1, y + 84, "Accumulator charge", Some(s), &name, &joules, crate::history::STEP as i64); }
        // Joules a tick, shown as watts.
        self.side(g, v, x + 14, y + 84, "Consumption", s.map(|s| &s.0), &name, &watts, 60); self.side(g, v, x + 14 + c.1, y + 84, "Production", s.map(|s| &s.1), &name, &watts, 60);
    }

    /// The first half of a pair of the upgrade planner that is open.
    fn pair(&self, g: &Game, k: usize) -> Option<Id> { let l = &g.s.player.plans; match self.more.planner.and_then(|i| l.shelf.get(&i)).map(|s| &s.what) { Some(crate::sheets::What::Upgrade(d)) => d, _ => &l.upgrade_rules }.get(k).map(|r| r.0) }
    /// The item selection window, over whatever is open.
    pub fn picker(&self, g: &Game, v: &mut Vec<Elem>) {
        let p = &g.p;
        let (x, y) = ((self.w - 432) / 2, 130);
        let title = match self.pick { Some(Pick::To(_)) => "What it becomes", Some(Pick::From(_)) => "What to change", Some(Pick::Only(_)) => "What to mark", Some(Pick::Set(_)) => "What to filter", Some(Pick::Ask) => "What to ask for", Some(Pick::Trunk(_)) => "What to keep the slot for", _ => "Choose an item" };
        v.push(Elem::Area { r: R::new(0, 0, self.w, self.h), act: Act::Panel });
        v.push(Elem::Panel { r: R::new(x, y, 432, 440), title: title.into() });
        let list: Vec<(Id, usize)> = (0..p.items.len() as Id).filter(|i| { let e = p.items[*i as usize].place; p.items[*i as usize].like.is_none() && match self.pick {
            Some(Pick::Only(k)) if k >= 100 => p.items[*i as usize].floor > 0 || p.items[*i as usize].fills, Some(Pick::Only(_)) => e.is_some(), Some(Pick::From(_)) => e.is_some() || p.items[*i as usize].module.is_some(),
            Some(Pick::To(k)) => match self.pair(g, k) { Some(r) => *i != r && match (e, p.items[r as usize].place) { (Some(e), Some(r)) => family(p, r, e), _ => p.items[r as usize].module.is_some() && p.items[*i as usize].module.is_some() }, None => false }, Some(Pick::Set(_) | Pick::Ask) => !p.fluid(*i), _ => true } }).map(|i| (i, i as usize)).collect();
        self.shelves(g, x + 11, y + 40, 330, v, list, &|i| p.items[i].name.clone(), &mut |i, _, r, v| v.push(Elem::Slot { r, item: Some(i), n: 0, act: Act::Choose(i), dim: false, mark: false }));
        v.push(close(x + 428, y));
    }

    /// Shown once, soon after the first rocket.
    pub fn victory(&self, g: &Game, v: &mut Vec<Elem>) {
        let (w, h) = (560, 372);
        let (x, y) = self.place(w, h);
        panel(v, R::new(x, y, w, h), "Victory");
        v.push(close(x + w - 4, y));
        let (s, sum) = (&g.s.stats, |v: &[u64]| crate::hud::short(v.iter().sum()));
        if let Some(i) = g.p.find_item("rocket-silo") { v.push(Elem::Icon { r: R::new(x + 24, y + 54, 96, 96), item: i }); }
        label(v, x + 144, y + 58, 20, true, GOOD, "You have finished the game");
        label(v, x + 144, y + 92, 13, false, TEXT, "Your factory has launched a rocket into space.");
        let m = self.won / 3600;
        label(v, x + 144, y + 120, 14, true, TEXT, format!("Time played: {} h {:02} min", m / 60, m % 60));
        v.push(Elem::Line { x0: x + 20, y0: y + 166, x1: x + w - 20, y1: y + 166, c: DIVIDE });
        let done = g.s.research.done.iter().filter(|d| **d).count();
        let rows = [("Made by machines", sum(&s.machine_made)), ("Made by hand", sum(&s.hand_made)), ("Buildings built", crate::hud::short(s.built.values().map(|n| *n as u64).sum())), ("Science packs used", sum(&s.science_used)), ("Technologies researched", format!("{done} of {}", g.p.techs.len()))];
        for (k, (t, n)) in rows.into_iter().enumerate() { let yy = y + 180 + k as i32 * 24; label(v, x + 24, yy, 13, false, SOFT, t); label(v, x + 260, yy, 13, true, TEXT, n); }
        v.push(Elem::Button { r: R::new(x + 24, y + h - 50, 200, 34), text: "Keep playing".into(), act: Act::Close, on: true });
        v.push(Elem::Button { r: R::new(x + 240, y + h - 50, 200, 34), text: "Production graphs".into(), act: Act::Do(Glyph::Stats), on: true });
    }

    pub fn help(&self, v: &mut Vec<Elem>) {
        let (x, y) = (self.w / 2 - 620, 8);
        panel(v, R::new(x, y, 1240, 606), "Controls");
        v.push(close(x + 1236, y));
        let left: [(&str, &str); 29] = [("W A S D", "Walk, or drive"), ("Enter", "Get into the train, car or tank next to you, or out"), ("Left click", "Open a building, or build what is in your hand; hold and drag for a row"), ("Right click (hold)", "Mine ore, trees, rocks and buildings"), ("E", "Inventory and crafting; closes any window"), ("Q", "Empty your hand, or take one like what is under the pointer"),
            ("R, Shift+R", "Turn what is in your hand or under the pointer"), ("H, V", "Flip it sideways, or top to bottom"), ("F (hold)", "Pick up things on the ground and belts near you"), ("Z", "Drop one from your hand: on the ground, a belt, into a machine"), ("Mouse wheel", "Zoom"),
            ("", ""), ("Click a slot", "Take the stack, or put it down.  Right-click: half, or put one"), ("Shift+click a slot", "Move the stack to the other side.  Right-click: half"), ("Ctrl+click a slot", "Move all of that item; on an empty slot, everything"), ("Ctrl+click a building", "Put in what you hold, or take what it made.  Right-click: half"),
            ("Ctrl+drag", "The same for every building you pass over"), ("", ""), ("1 to 0", "Take the item on the top quickbar"), ("Shift+1 to 0", "Choose which of ten quickbars is on top"), ("X", "Swap the two quickbars"), ("Click empty slot", "Set it to what you hold, or choose an item"), ("Middle click", "Clear a quickbar slot"), ("Alt", "Show or hide what machines make"), ("Right-click armor", "In the inventory or worn: its equipment grid"), ("Ctrl+F", "Search in a window"), ("Esc", "Close a window, or open this list"), ("A, D on a train", "Choose the way at a fork"), ("G, V", "Couple a train to the one next to it, or uncouple where you point")];
        let right: [(&str, &str); 30] = [("T", "Technologies.  Shift+click one: queue it.  Ctrl+Shift+click: put it first"), ("P", "Production graphs"), ("M", "Map"), ("O", "All trains"), ("Space", "Shoot the enemy nearest the pointer.  With Shift: only what is under it"), ("Tab or C", "Next gun.  Shift+click a gun or magazine to load it"), ("B", "Blueprint library"), ("Click a pole", "Power of its network"), ("", ""),
            ("Shift+right click", "Copy a building's settings"), ("Shift+left click", "Paste them on another; on a pole, take its wires off"), ("Shift+left click", "With a building in hand: place a ghost of it"), ("Ctrl+Shift+click", "The same, marking what is in the way for removal"), ("", ""),
            ("Ctrl+C, Ctrl+X", "Copy or cut: drag over an area"), ("Ctrl+V", "Paste as ghosts.  Shift: build around obstacles"), ("Shift+wheel", "While pasting: earlier copies"), ("Alt+B", "New blueprint from an area"), ("Alt+D, Alt+U", "Mark an area for removal, for upgrade.  Shift+drag: unmark"), ("Alt+R, G, C", "Red, green, copper wire: click one thing, then the next"), ("Ctrl+Z, Ctrl+Y", "Undo, redo"), ("", ""),
            ("Alt+A", "Spidertron remote: drag over them, then right-click a place"), ("Alt+T, Alt+Y", "Artillery remote: click a target.  Discharge remote: right-click"), ("Alt+E, Alt+F", "Exoskeletons, personal roboport on or off"),
            ("- and =", "With floor or landfill in hand: size of the patch"), ("", ""), ("Ghosts", "Plans: robots build them, or build on them yourself."), ("Red crosses", "Marked for removal: robots take them away, or mine them yourself."), ("Yellow arrows", "Marked for upgrade: robots do it, or build the better one on top.")];
        for (cx, kw, rows) in [(x + 16, 150, &left[..]), (x + 660, 140, &right[..])] { let mut yy = y + 42; for (k, t) in rows { if k.is_empty() { yy += 10; continue; } label(v, cx, yy, 12, true, TEXT, *k); label(v, cx + kw, yy, 12, false, SOFT, *t); yy += 20; } }
    }
}
/// The item whose picture stands for a technology.
pub fn art_of(p: &Protos, t: usize) -> Option<Id> {
    let id = p.techs[t].id.as_str();
    const SIGNS: [(&str, &str); 14] = [("construction-robotics", "construction-robot"), ("logistic-robotics", "logistic-robot"), ("worker-robots", "logistic-robot"), ("steel-axe", "steel-plate"), ("toolbelt", "wooden-chest"),
        ("physical-projectile", "piercing-rounds-magazine"), ("weapon-shooting", "submachine-gun"), ("stronger-explosives", "grenade"), ("refined-flammables", "flamethrower-turret"), ("laser-", "laser-turret"),
        ("inserter-capacity", "bulk-inserter"), ("mining-productivity", "electric-mining-drill"), ("lab-research", "lab"), ("modules", "speed-module")];
    if let Some(i) = SIGNS.iter().find(|s| id.starts_with(s.0)).and_then(|s| p.find_item(s.1)) { return Some(i); }
    let made = || p.techs[t].unlocks.iter().map(|r| p.recipes[*r].item);
    let own = |i: &Id| p.items[*i as usize].id == p.techs[t].id;
    made().find(own).or(made().find(|i| p.items[*i as usize].place.is_some())).or(made().next()).or(p.techs[t].packs.last().copied())
}
