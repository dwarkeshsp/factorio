//! The windows of the blueprint library: its shelves, a blueprint's setup, the planners, strings, and the questions a blueprint asks when it is placed.
use crate::gfx::*;
use crate::plans::*;
use crate::player::Link;
use crate::proto::*;
use crate::sheets::*;
use crate::sim::Game;
use crate::ui::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lib {
    /// Look into a book, or at the top shelf; put what is in the hand down here; the book itself: take, copy, throw away, upgrade, string.
    Into(Option<usize>), Here, Take(usize), /** The planner of the shortcut bar; true: the one that upgrades. */ TakeOwn(bool), Copy(usize), Throw(usize), UpgradeAll(usize), String(usize),
    /** The player's own sheets, or those of this game. */ Shelf(bool), NewBook, NewDecon, NewUpgrade, Import, Read,
    /// The blueprint being set up.
    DraftString, DraftCopy, Tiles, Cars, Modules, Part(usize), Snap, Fixed, Cell(u8, i32), Params, Setup, Param(usize), Of(usize), Order(usize),
    /// Planners: which list says all but these, how floors are treated, and keeping one in the library.
    Except, TilesExcept, Sort(usize), TileMode(u8), Keep,
    /// The answers for a blueprint that asks.
    Answer(usize), Build,
    /// Icons of the sheet that is open.
    Icon(usize),
}
/// Rows of the list of parameters on screen.
const PARAMS: usize = 7;
/// Questions on screen at a time when a blueprint is placed.
const ASKED: usize = 9;
/// A blueprint waiting for its answers, and where it is to go.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Asking { pub print: Print, pub at: (i32, i32), pub force: u8, pub said: Vec<Asked> }

fn label(v: &mut Vec<Elem>, x: i32, y: i32, bold: bool, c: C, t: impl Into<String>) { v.push(Elem::Label { x, y, size: 12, bold, text: t.into(), c }); }
fn button(v: &mut Vec<Elem>, x: i32, y: i32, w: i32, t: &str, act: Act) { v.push(Elem::Button { r: R::new(x, y, w, 28), text: t.into(), act, on: true }); }
fn tab(v: &mut Vec<Elem>, x: i32, y: i32, w: i32, t: &str, act: Act, on: bool) { v.push(Elem::Tab { r: R::new(x, y, w, 26), text: t.into(), act, on }); }
fn short(t: &str, n: usize) -> String { if t.chars().count() > n { t.chars().take(n - 1).collect::<String>() + "." } else { t.into() } }

/// Work out a formula: whole numbers, + - * / ^ and brackets, and names.
pub fn formula(t: &str, names: &BTreeMap<String, i64>) -> Option<i64> {
    let c: Vec<char> = t.chars().filter(|c| !c.is_whitespace()).collect();
    fn sum(c: &[char], i: &mut usize, n: &BTreeMap<String, i64>, d: u32) -> Option<i64> { let mut v = product(c, i, n, d)?; while let Some(o) = c.get(*i).copied().filter(|o| "+-".contains(*o)) { *i += 1; let w = product(c, i, n, d)?; v = if o == '+' { v.checked_add(w)? } else { v.checked_sub(w)? }; } Some(v) }
    fn product(c: &[char], i: &mut usize, n: &BTreeMap<String, i64>, d: u32) -> Option<i64> { let mut v = power(c, i, n, d)?; while let Some(o) = c.get(*i).copied().filter(|o| "*/".contains(*o)) { *i += 1; let w = power(c, i, n, d)?; v = if o == '*' { v.checked_mul(w)? } else { v.checked_div(w)? }; } Some(v) }
    fn power(c: &[char], i: &mut usize, n: &BTreeMap<String, i64>, d: u32) -> Option<i64> { let v = one(c, i, n, d)?; if c.get(*i) == Some(&'^') { *i += 1; let w = power(c, i, n, d)?; return v.checked_pow(u32::try_from(w).ok()?); } Some(v) }
    fn one(c: &[char], i: &mut usize, n: &BTreeMap<String, i64>, d: u32) -> Option<i64> {
        if d > 20 { return None; }
        match c.get(*i)? {
            '(' => { *i += 1; let v = sum(c, i, n, d + 1)?; if c.get(*i) != Some(&')') { return None; } *i += 1; Some(v) }
            '-' => { *i += 1; Some(-one(c, i, n, d + 1)?) }
            _ => { let s = *i; while c.get(*i).map_or(false, |k| k.is_alphanumeric() || *k == '_') { *i += 1; } let w: String = c[s..*i].iter().collect(); if w.is_empty() { None } else { w.parse().ok().or_else(|| { let (n, k) = w.split_at(w.len() - w.chars().last()?.len_utf8()); n.parse::<i64>().ok()?.checked_mul(match k { "k" | "K" => 1000, "m" | "M" => 1_000_000, "g" | "G" => 1_000_000_000, _ => return None }) }).or_else(|| n.get(&w.to_lowercase()).copied()) } }
        }
    }
    let mut i = 0;
    let v = sum(&c, &mut i, names, 0)?;
    (i == c.len()).then_some(v)
}
/// Fill in the answers that follow from others.
fn follow(p: &Protos, a: &mut Asking) {
    let mut names: BTreeMap<String, i64> = BTreeMap::new();
    for k in 0..a.print.params.len() {
        let q = a.print.params[k].clone();
        if let (Asked::Item(_), Some((of, n))) = (q.what, q.of) { if of < k { a.said[k] = match a.said[of] { Asked::Item(i) => p.recipe_for(i).and_then(|r| p.recipes[r].ingr.get(n)).map_or(Asked::Nothing, |j| Asked::Item(j.0)), _ => Asked::Nothing }; } }
        if !q.formula.is_empty() { if let Some(v) = formula(&q.formula, &names) { a.said[k] = Asked::Count(v.clamp(i32::MIN as i64, u32::MAX as i64)); } }
        match a.said[k] { Asked::Item(i) => { names.insert(format!("p{k}_s"), p.stack(i) as i64); } Asked::Count(n) => if !q.var.is_empty() { names.insert(q.var.to_lowercase(), n); } _ => {} }
    }
}

/// One of the four pictures on a sheet.
fn picture(r: R, l: &[crate::circuits::Sig], k: usize, act: Act) -> Elem { Elem::Circuit(crate::circuit_view::Bit::Sign { r, sig: l.get(k).copied(), n: None, act, mark: false }) }

impl Ui {
    /// The shelves: sheets at the top, or in the book that is open.
    pub fn library(&self, g: &Game, v: &mut Vec<Elem>) {
        let l = &g.s.player.plans;
        let (x, y) = self.place(620, 500);
        let book = self.more.folder.filter(|b| l.shelf.contains_key(b));
        panel(v, R::new(x, y, 620, 500), &match book { Some(b) => format!("Blueprint book: {}", short(&l.shelf[&b].title(), 40)), None => "Blueprint library".into() });
        v.push(close(x + 616, y));
        let mut bx = x + 14;
        for (w, t, act) in [(124, "New blueprint", Act::Do(Glyph::Print)), (90, "New book", Act::Lib(Lib::NewBook)), (124, "Removal planner", Act::Lib(Lib::NewDecon)), (124, "Upgrade planner", Act::Lib(Lib::NewUpgrade)), (110, "Import string", Act::Lib(Lib::Import))] { button(v, bx, y + 42, w, t, act); bx += w + 5; }
        let mut top = y + 78;
        if let Some(b) = book {
            let s = &l.shelf[&b];
            button(v, x + 14, top, 60, "Back", Act::Lib(Lib::Into(s.within)));
            let on = self.field == Some(Field::Title(b));
            v.push(Elem::Field { r: R::new(x + 80, top + 1, 130, 26), text: if on { self.search.clone() } else { s.name().into() }, hint: "Name", field: Field::Title(b), on, all: self.all });
            for k in 0..4 { v.push(picture(R::new(x + 216 + k * 30, top, 28, 28), s.icons(), k as usize, Act::Lib(Lib::Icon(k as usize)))); }
            let mut bx = x + 342;
            for (w, t, act) in [(50, "Take", Lib::Take(b)), (50, "Copy", Lib::Copy(b)), (54, "String", Lib::String(b)), (64, "Upgrade", Lib::UpgradeAll(b))] { button(v, bx, top, w, t, Act::Lib(act)); bx += w + 4; }
            top += 34;
        }
        if book.is_none() {
            for (k, (t, game)) in [("My blueprints: in every game", false), ("Game blueprints: only here", true)].into_iter().enumerate() {
                let n = l.shelf.iter().filter(|s| s.1.within.is_none() && (*s.0 < OWN) == game).count();
                tab(v, x + 14 + k as i32 * 296, top, 292, &format!("{t} ({n})"), Act::Lib(Lib::Shelf(game)), l.game_tab == game);
            }
            top += 34;
        }
        let held = if let Tool::Print(i) = g.s.player.tool { Some(i) } else { None };
        label(v, x + 14, top, false, SOFT, if held.is_some() { "Click a book or an empty place to put what is in your hand there.  Right-click: open." } else { "Click: take in hand.  Right-click: open.  With one in your hand, click a book to put it in." });
        top += 22;
        let list = l.sheets_in(book);
        let active = book.and_then(|b| if let What::Book(o) = l.shelf[&b].what { o } else { None });
        let from = (self.rows[0].max(0) as usize * 7).min(list.len());
        let rows = ((y + 500 - top - 34) / 88).max(1);
        for k in 0..(rows * 7) as usize {
            let (cx, cy) = (x + 14 + k as i32 % 7 * 85, top + k as i32 / 7 * 88);
            match list.get(from + k) {
                Some(i) => { let s = &l.shelf[i]; v.push(Elem::Paper { r: R::new(cx + 8, cy, 64, 64), icons: s.icons().clone(), act: Act::Take(*i), name: s.told(), mark: held == Some(*i) || active == Some(*i), what: s.kind() }); label(v, cx, cy + 66, false, TEXT, short(&s.title(), 12)); }
                None => v.push(Elem::Slot { r: R::new(cx + 8, cy, 64, 64), item: None, n: 0, act: Act::Lib(Lib::Here), dim: true, mark: false }),
            }
        }
        if list.is_empty() && book.is_none() { for (k, t) in ["No blueprints yet.  Press New blueprint, then drag over buildings to save their layout.", "Placing one lays out ghosts, which you fill in by building over them, or robots do."].iter().enumerate() { label(v, x + 100, y + 440 + k as i32 * 18, false, SOFT, *t); } }
        if let Some(b) = book { self.about_field(R::new(x + 214, y + 465, if list.len() as i32 > rows * 7 { 200 } else { 392 }, 26), if self.field == Some(Field::About) { &self.more.about } else { &l.shelf[&b].notes }, v); button(v, x + 14, y + 464, 190, if self.more.sure == Some(b) { "Yes, with all in it" } else { "Throw the book away" }, Act::Lib(Lib::Throw(b))); }
        if list.len() as i32 > rows * 7 { label(v, x + 420, y + 470, false, SOFT, format!("{} to {} of {}.  Wheel: more", from + 1, (from + rows as usize * 7).min(list.len()), list.len())); }
    }

    /// A blueprint's setup window.
    pub fn drafting(&self, g: &Game, v: &mut Vec<Elem>) {
        let Some(d) = &self.draft else { return };
        let (x, y) = self.place(720, 500);
        panel(v, R::new(x, y, 720, 500), if self.draft_of.is_some() { "Blueprint" } else { "New blueprint" });
        v.push(close(x + 716, y));
        label(v, x + 14, y + 46, true, SOFT, "Name");
        v.push(Elem::Field { r: R::new(x + 64, y + 42, 236, 26), text: d.name.clone(), hint: "Click to name it", field: Field::Name, on: self.field == Some(Field::Name), all: self.all });
        label(v, x + 14, y + 86, true, SOFT, "Icons");
        for k in 0..4 { let r = R::new(x + 64 + k * 42, y + 76, S, S); v.push(picture(r, &d.icons, k as usize, Act::DraftIcon(k as usize))); }
        let by = y + 462;
        if self.more.params { self.params(g, d, x, y, v); }
        else {
            label(v, x + 14, y + 126, true, SOFT, format!("{} things, {} by {} tiles", d.parts.len() + if self.more.no_cars { 0 } else { d.cars.len() + d.coaches.len() } + if self.more.no_tiles { 0 } else { d.tiles.len() }, d.w, d.h));
            let things = self.totals(g, d);
            for (k, (item, n, _)) in things.iter().take(28).enumerate() { v.push(Elem::Slot { r: R::new(x + 14 + k as i32 % 7 * 42, y + 146 + k as i32 / 7 * 42, S, S), item: Some(*item), n: *n, act: Act::Lib(Lib::Part(k)), dim: false, mark: false }); }
            label(v, x + 14, y + 314, false, SOFT, "Right-click one: leave all of them out");
            if !d.tiles.is_empty() { tab(v, x + 14, y + 336, 94, &format!("Floors: {}", if self.more.no_tiles { "no" } else { "yes" }), Act::Lib(Lib::Tiles), !self.more.no_tiles); }
            if d.parts.iter().any(|g| !g.mods.is_empty()) { tab(v, x + 111, y + 336, 94, &format!("Modules: {}", if self.more.no_mods { "no" } else { "yes" }), Act::Lib(Lib::Modules), !self.more.no_mods); }
            if !d.cars.is_empty() || !d.coaches.is_empty() { tab(v, x + 208, y + 336, 94, &format!("Vehicles: {}", if self.more.no_cars { "no" } else { "yes" }), Act::Lib(Lib::Cars), !self.more.no_cars); }
            tab(v, x + 14, y + 366, 142, &format!("Snap to grid: {}", if d.grid.is_some() { "on" } else { "off" }), Act::Lib(Lib::Snap), d.grid.is_some());
            if let Some(q) = d.grid {
                tab(v, x + 160, y + 366, 142, if q.fixed { "Grid: of the world" } else { "Grid: of the first" }, Act::Lib(Lib::Fixed), q.fixed);
                for (k, (t, n)) in [("Width", q.w), ("Height", q.h)].into_iter().enumerate() {
                    let cx = x + 14 + k as i32 * 146;
                    label(v, cx, y + 402, false, SOFT, t);
                    v.push(Elem::Button { r: R::new(cx + 46, y + 398, 26, 24), text: "-".into(), act: Act::Lib(Lib::Cell(k as u8, -1)), on: true });
                    label(v, cx + 80, y + 402, true, TEXT, n.to_string());
                    v.push(Elem::Button { r: R::new(cx + 112, y + 398, 26, 24), text: "+".into(), act: Act::Lib(Lib::Cell(k as u8, 1)), on: true });
                }
                label(v, x + 14, y + 430, false, SOFT, if q.fixed { format!("Shift+arrows: shift the things ({}, {}).  Ctrl: the grid ({}, {})", q.ox, q.oy, q.dx, q.dy) } else { format!("Shift+arrows: shift the things in the grid ({}, {})", q.ox, q.oy) });
            }
        }
        let mut shown = d.clone(); if self.more.no_cars { shown.cars.clear(); shown.coaches.clear(); } if self.more.no_tiles { shown.tiles.clear(); } if self.more.no_mods { for g in &mut shown.parts { g.mods.clear(); } }
        v.push(Elem::Plan { r: R::new(x + 320, y + 42, 386, 348), print: shown });
        self.about_field(R::new(x + 320, y + 398, 386, 26), &self.more.about, v);
        let mut bx = x + 14;
        for (w, t, act) in [(80, if self.draft_of.is_some() { "Delete" } else { "Discard" }, Act::DropDraft), (140, "Upgrade its things", Act::UpgradeDraft), (70, "String", Act::Lib(Lib::DraftString)), (100, if self.more.params { "Setup" } else { "Parameters" }, Act::Lib(if self.more.params { Lib::Setup } else { Lib::Params }))] { button(v, bx, by, w, t, act); bx += w + 6; }
        if self.draft_of.is_some() { button(v, bx, by, 60, "Copy", Act::Lib(Lib::DraftCopy)); }
        button(v, x + 556, by, 150, if self.draft_of.is_some() { "Save" } else { "Create blueprint" }, Act::SaveDraft);
    }
    fn about_field(&self, r: R, t: &str, v: &mut Vec<Elem>) { v.push(Elem::Field { r, text: t.into(), hint: "Description", field: Field::About, on: self.field == Some(Field::About), all: self.all && self.field == Some(Field::About) }); }
    /// Everything a print takes, and what kind of thing each is: a building, a module or a floor.
    fn totals(&self, g: &Game, d: &Print) -> Vec<(Id, u32, u8)> {
        let mut t: Vec<(Id, u32, u8)> = d.count().iter().filter_map(|(e, n)| g.p.ents[*e as usize].item.map(|i| (i, *n, 0))).collect();
        if !self.more.no_mods { t.extend(d.modules().iter().map(|(i, n)| (*i, *n, 1))); }
        if !self.more.no_tiles { t.extend(d.floors().iter().map(|(i, n)| (*i, *n, 2))); }
        if !self.more.no_cars { t.extend(crate::motorpool::count_cars(&d.cars).into_iter().chain(d.count_coaches()).map(|(i, n)| (i, n, 3))); }
        t
    }
    /// What the blueprint is to ask for each time it is placed.
    fn params(&self, g: &Game, d: &Print, x: i32, y: i32, v: &mut Vec<Elem>) {
        label(v, x + 14, y + 126, true, SOFT, "Asked for when placed");
        let found = d.asks(&g.p);
        let all: Vec<Asked> = found.keys().copied().collect();
        if all.is_empty() { label(v, x + 14, y + 150, false, SOFT, "Nothing: it has no recipes, filters,"); label(v, x + 14, y + 167, false, SOFT, "signals or numbers that could be asked"); }
        // Those asked for first, in their order, then the others.
        let from = self.param_row(g);
        if all.len() > PARAMS { label(v, x + 214, y + 126, false, SOFT, format!("{} to {} of {}", from + 1, (from + PARAMS).min(all.len()), all.len())); }
        let rest: Vec<Asked> = all.iter().copied().filter(|a| !d.params.iter().any(|q| q.what == *a)).collect();
        for (k, a) in d.params.iter().map(|q| q.what).chain(rest).enumerate().skip(from).take(PARAMS) {
            let yy = y + 148 + (k - from) as i32 * 44;
            let q = d.params.get(k);
            v.push(Elem::Tab { r: R::new(x + 14, yy + 6, 34, 26), text: if q.is_some() { format!("{k}") } else { "-".into() }, act: Act::Lib(Lib::Param(k)), on: q.is_some() });
            match a { Asked::Item(i) => v.push(Elem::Slot { r: R::new(x + 54, yy, S - 2, S - 2), item: Some(i), n: 0, act: Act::Panel, dim: false, mark: false }), Asked::Count(n) => label(v, x + 54, yy + 10, true, TEXT, n.to_string()), Asked::Nothing => {}
                Asked::Virt(s) => v.push(Elem::Circuit(crate::circuit_view::Bit::Sign { r: R::new(x + 54, yy, S - 2, S - 2), sig: Some(crate::circuits::Sig::Virt(s)), n: None, act: Act::Panel, mark: false })) }
            let at = found.get(&a).map_or("no longer there".to_string(), |(at, n)| if *n > 1 { format!("in {at}, {n} places") } else { format!("in {at}") });
            v.push(Elem::Label { x: x + 98, y: yy + if q.is_some() { 32 } else { 12 }, size: if q.is_some() { 10 } else { 12 }, bold: false, text: short(&at, 40), c: SOFT });
            let Some(q) = q else { continue };
            let field = |v: &mut Vec<Elem>, x: i32, w: i32, f: Field, t: &str, hint: &'static str| { let on = self.field == Some(f); v.push(Elem::Field { r: R::new(x, yy + 6, w, 26), text: if on { self.search.clone() } else { t.into() }, hint, field: f, on, all: self.all }); };
            field(v, x + 98, 84, Field::ParamName(k), &q.name, "Name");
            match a {
                Asked::Virt(_) | Asked::Nothing => {}
                Asked::Item(_) => { let t = q.of.map_or("Ask".into(), |(o, n)| format!("Part {} of {o}", n + 1)); if k > 0 { v.push(Elem::Tab { r: R::new(x + 186, yy + 6, 90, 26), text: t, act: Act::Lib(Lib::Of(k)), on: q.of.is_some() }); } }
                Asked::Count(_) => { field(v, x + 186, 34, Field::ParamVar(k), &q.var, "x"); field(v, x + 224, 62, Field::ParamRule(k), &q.formula, "rule"); }
            }
            if k > 0 { v.push(Elem::Button { r: R::new(x + 290, yy + 6, 24, 26), text: "^".into(), act: Act::Lib(Lib::Order(k)), on: true }); }
        }
    }
    /// The questions of a blueprint that is being placed.
    pub fn answers(&self, g: &Game, v: &mut Vec<Elem>) {
        let Some(a) = &self.more.asking else { return };
        let (all, from) = (a.said.len(), self.answer_row());
        let h = 130 + all.min(ASKED) as i32 * 46;
        let (x, y) = self.place(400, h);
        panel(v, R::new(x, y, 400, h), "Set the parameters");
        v.push(close(x + 396, y));
        if all > ASKED { label(v, x + 14, y + h - 38, false, SOFT, format!("{} to {} of {all}.  Scroll for more", from + 1, (from + ASKED).min(all))); }
        for (k, (q, s)) in a.print.params.iter().zip(&a.said).enumerate().skip(from).take(ASKED) {
            let yy = y + 44 + (k - from) as i32 * 46;
            let fixed = q.of.is_some() || !q.formula.is_empty();
            label(v, x + 14, yy + 12, true, TEXT, if q.name.is_empty() { format!("Parameter {k}") } else { short(&q.name, 20) });
            match s {
                Asked::Virt(s) => { v.push(Elem::Circuit(crate::circuit_view::Bit::Sign { r: R::new(x + 180, yy, S, S), sig: Some(crate::circuits::Sig::Virt(*s)), n: None, act: Act::Lib(Lib::Answer(k)), mark: false })); label(v, x + 228, yy + 12, false, SOFT, crate::circuits::VIRTUAL[*s as usize].1); }
                Asked::Item(i) => { v.push(Elem::Slot { r: R::new(x + 180, yy, S, S), item: Some(*i), n: 0, act: Act::Lib(Lib::Answer(k)), dim: fixed, mark: false }); label(v, x + 228, yy + 12, false, SOFT, short(&g.p.items[*i as usize].name, 24)); }
                Asked::Nothing => { v.push(Elem::Slot { r: R::new(x + 180, yy, S, S), item: None, n: 0, act: Act::Lib(Lib::Answer(k)), dim: true, mark: false }); label(v, x + 228, yy + 12, false, SOFT, "Nothing"); }
                Asked::Count(n) => { let on = self.field == Some(Field::Answer(k)); v.push(Elem::Field { r: R::new(x + 180, yy + 6, 90, 26), text: if on { self.search.clone() } else { n.to_string() }, hint: "0", field: Field::Answer(k), on, all: self.all }); }
            }
            if fixed { label(v, x + 300, yy + 26, false, SOFT, "follows"); }
        }
        button(v, x + 236, y + h - 44, 150, "Build", Act::Lib(Lib::Build));
    }

    /// The window of a deconstruction or upgrade planner: that of the shortcut bar, or one of the library's.
    pub fn planner(&self, g: &Game, up: bool, v: &mut Vec<Elem>) {
        let l = &g.s.player.plans;
        let sheet = self.more.planner.and_then(|i| l.shelf.get(&i).map(|s| (i, s))).filter(|s| s.1.kind() == if up { 2 } else { 1 });
        let hh = if up { 497 } else { 566 } + if sheet.is_some() { 32 } else { 0 };
        let (x, y) = self.place(460, hh);
        panel(v, R::new(x, y, 460, hh), if up { "Upgrade planner" } else { "Deconstruction planner" });
        v.push(close(x + 456, y));
        let mut top = y + 40;
        if let Some((i, s)) = sheet {
            let on = self.field == Some(Field::Title(i));
            v.push(Elem::Field { r: R::new(x + 14, top, 200, 26), text: if on { self.search.clone() } else { s.name().into() }, hint: "Click to name it", field: Field::Title(i), on, all: self.all });
            for k in 0..4 { v.push(picture(R::new(x + 222 + k * 30, top - 1, 28, 28), s.icons(), k as usize, Act::Lib(Lib::Icon(k as usize)))); }
        } else { label(v, x + 14, top + 4, false, SOFT, "The shortcut bar's planner.  Keep one of your own:"); button(v, x + 372, top - 2, 74, "Keep", Act::Lib(Lib::Keep)); }
        top += 36;
        if let Some((_, s)) = sheet { self.about_field(R::new(x + 14, y + hh - 76, 432, 26), if self.field == Some(Field::About) { &self.more.about } else { &s.notes }, v); }
        let slot = |v: &mut Vec<Elem>, r: R, i: Option<Id>, act: Act| v.push(Elem::Slot { r, item: i, n: 0, act, dim: false, mark: false });
        if up {
            let rules = sheet.map_or(&l.upgrade_rules, |s| if let What::Upgrade(d) = &s.1.what { d } else { &l.upgrade_rules });
            for (k, t) in ["Left: what to change, buildings or modules. Right: what it becomes.", "Right-click clears. With nothing set, everything goes up one step.", "A module at the right alone fills free slots. Click it to limit it."].iter().enumerate() { label(v, x + 14, top + k as i32 * 17, false, SOFT, *t); }
            for k in 0..24 {
                let (cx, cy) = (x + 14 + k as i32 % 4 * 110, top + 57 + k as i32 / 4 * 46); let q = rules.get(k);
                slot(v, R::new(cx, cy, S, S), q.and_then(|q| q.from), Act::Rule(k, false));
                for (a, b, c, d) in [(43, 20, 53, 20), (49, 16, 53, 20), (49, 24, 53, 20)] { v.push(Elem::Line { x0: cx + a, y0: cy + b, x1: cx + c, y1: cy + d, c: SOFT }); }
                v.push(Elem::Slot { r: R::new(cx + 57, cy, S, S), item: q.and_then(|q| q.to), n: q.map_or(0, |q| q.most as u32), act: Act::Rule(k, true), dim: false, mark: false });
                // The machine that a pair of modules is for.
                if let Some(i) = q.and_then(|q| q.only).and_then(|e| g.p.ents[e as usize].item) { v.push(Elem::Icon { r: R::new(cx + 38, cy + 22, 22, 22), item: i }); }
            }
        } else {
            let d = sheet.map_or(&l.decon_rules, |s| if let What::Decon(d) = &s.1.what { d } else { &l.decon_rules });
            tab(v, x + 14, top, 142, "Only these", Act::Lib(Lib::Except), !d.except); tab(v, x + 160, top, 142, "All but these", Act::Lib(Lib::Except), d.except);
            tab(v, x + 306, top, 140, "Trees and rocks", Act::Wild, d.wild);
            for k in 0..30 { slot(v, R::new(x + 14 + k as i32 % 10 * 42, top + 32 + k as i32 / 10 * 42, S, S), d.only.get(k).and_then(|e| g.p.ents[*e as usize].item).or(k.checked_sub(d.only.len()).and_then(|k| d.cars.get(k).copied())), Act::Filter(k)); }
            top += 160;
            let mut bx = x + 14;
            for (k, s) in SORTS.iter().enumerate() { let w = [54, 54, 54, 44, 74, 62, 90][k]; tab(v, bx, top, w - 2, s.0, Act::Lib(Lib::Sort(k)), d.sorts >> k & 1 == 1); bx += w; }
            top += 34;
            label(v, x + 14, top + 4, true, SOFT, "Floors");
            for (k, t) in ["If alone", "Always", "Never", "Only"].iter().enumerate() { tab(v, x + 70 + k as i32 * 76, top, 74, t, Act::Lib(Lib::TileMode(k as u8)), d.mode == k as u8); }
            tab(v, x + 376, top, 70, if d.tiles_except { "All but" } else { "These" }, Act::Lib(Lib::TilesExcept), d.tiles_except);
            for k in 0..30 { slot(v, R::new(x + 14 + k as i32 % 10 * 42, top + 32 + k as i32 / 10 * 42, S, S), d.tiles.get(k).copied(), Act::Filter(100 + k)); }
            label(v, x + 14, top + 164, false, SOFT, "With nothing set, everything is taken. Right-click clears a slot.");
        }
        if let Some((i, _)) = sheet { button(v, x + 14, y + hh - 40, 90, if self.more.sure == Some(i) { "Really?" } else { "Delete" }, Act::Lib(Lib::Throw(i))); button(v, x + 110, y + hh - 40, 70, "Copy", Act::Lib(Lib::Copy(i))); button(v, x + 186, y + hh - 40, 80, "String", Act::Lib(Lib::String(i))); }
        button(v, x + 300, y + hh - 40, 146, "Take in hand", match sheet { Some((i, _)) => Act::Lib(Lib::Take(i)), None => Act::Lib(Lib::TakeOwn(up)) });
    }

    /// A string to copy, or a place to put one in.
    pub fn strings(&self, v: &mut Vec<Elem>) {
        let (x, y) = self.place(620, 300);
        panel(v, R::new(x, y, 620, 300), "Blueprint string");
        v.push(close(x + 616, y));
        label(v, x + 14, y + 42, false, SOFT, "A blueprint, book or planner as text. Ctrl+A, Ctrl+C: copy. Ctrl+V: paste.");
        let on = self.field == Some(Field::Text);
        v.push(Elem::Area { r: R::new(x + 14, y + 64, 592, 180), act: Act::Focus(Field::Text) });
        v.push(Elem::Box { r: R::new(x + 14, y + 64, 592, 180), c: if on { ACCENT } else { rgb(0x12161a) } }); v.push(Elem::Box { r: R::new(x + 15, y + 65, 590, 178), c: rgb(0x15191d) });
        let t = &self.more.text;
        let rows: Vec<&str> = t.as_bytes().chunks(72).filter_map(|c| std::str::from_utf8(c).ok()).collect();
        for (k, r) in rows.iter().rev().take(10).rev().enumerate() { label(v, x + 22, y + 70 + k as i32 * 17, false, if self.all { ACCENT } else { TEXT }, *r); }
        if t.is_empty() { label(v, x + 22, y + 70, false, SOFT, "Click here and type or paste a string"); }
        if rows.len() > 10 { label(v, x + 14, y + 262, false, SOFT, format!("{} letters; the last of them are shown", t.len())); }
        v.push(Elem::Button { r: R::new(x + 456, y + 256, 150, 30), text: "Read it in".into(), act: Act::Lib(Lib::Read), on: !t.is_empty() });
    }

    // ---- clicks ----

    /// A sheet on the shelf.
    pub fn sheet_click(&mut self, g: &mut Game, i: usize, right: bool) {
        let Some(s) = g.s.player.plans.shelf.get(&i) else { return };
        let kind = s.kind();
        if right { self.open_sheet(g, i); return; }
        if let (Tool::Print(h), 3) = (g.s.player.tool, kind) { if h != i { if let Some(n) = g.s.player.plans.move_to(h, Some(i)) { g.moved_sheet(h, n); g.burn_papers(); g.s.player.tool = Tool::None; g.say("Put in the book"); } return; } }
        self.take(g, Link::Tool(Tool::Print(i)), false); self.show(Open::None);
    }
    /// Open whatever kind of sheet it is.
    pub fn open_sheet(&mut self, g: &mut Game, i: usize) {
        let Some(s) = g.s.player.plans.shelf.get(&i).cloned() else { return };
        match s.what {
            What::Print(p) => { self.show(Open::Draft); self.draft = Some(p); self.draft_of = Some(i); self.more.about = s.notes; }
            What::Decon(_) => { self.show(Open::Planner(false)); self.more.planner = Some(i); }
            What::Upgrade(_) => { self.show(Open::Planner(true)); self.more.planner = Some(i); }
            What::Book(_) => { self.show(Open::Library); self.more.folder = Some(i); }
        }
    }
    /// The sheet whose window is open, other than a blueprint's.
    pub fn opened(&self) -> Option<usize> { match self.open { Open::Library => self.more.folder, Open::Planner(_) => self.more.planner, _ => None } }
    /// Place a print, or ask first what it is to be set to.
    pub fn stamp(&mut self, g: &mut Game, pr: Print, at: (i32, i32), force: u8) {
        if pr.params.is_empty() { g.place_print(&pr, at.0, at.1, force, "Planned"); return; }
        let said = pr.params.iter().map(|q| q.what).collect();
        let mut a = Asking { print: pr, at, force, said }; follow(&g.p, &mut a);
        self.show(Open::Answers); self.rows = [0; 3]; self.more.asking = Some(a);
    }
    /// Forget a sheet wherever it is pinned or held.
    pub fn unpin(&mut self, g: &mut Game, gone: &[usize]) {
        if let Tool::Print(i) = g.s.player.tool { if gone.contains(&i) { g.s.player.tool = Tool::None; } }
        for q in g.s.player.quick.iter_mut() { if let Some(Link::Tool(Tool::Print(k))) = q { if gone.contains(k) { *q = None; } } }
        if self.more.folder.map_or(false, |f| gone.contains(&f)) { self.more.folder = None; }
        if self.more.planner.map_or(false, |f| gone.contains(&f)) { self.more.planner = None; }
    }
    pub fn lib_press(&mut self, g: &mut Game, a: Lib, right: bool) {
        let sure = self.more.sure.take();
        match a {
            Lib::Shelf(game) => { g.s.player.plans.game_tab = game; self.more.folder = None; self.rows = [0; 3]; }
            Lib::Into(b) => { self.more.folder = b; self.rows = [0; 3]; }
            Lib::Here => if let Tool::Print(h) = g.s.player.tool { if let Some(n) = g.s.player.plans.move_to(h, self.more.folder) { g.moved_sheet(h, n); g.burn_papers(); g.s.player.tool = Tool::None; } },
            Lib::TakeOwn(up) => { self.show(Open::None); self.hold(g, if up { Tool::Upgrade } else { Tool::Decon }); }
            Lib::Take(i) => { self.take(g, Link::Tool(Tool::Print(i)), false); self.show(Open::None); }
            Lib::Copy(i) => { let to = g.s.player.plans.shelf.get(&i).and_then(|s| s.within); if g.s.player.plans.copy(i, to).is_some() { g.say("Copied: the copy lies beside it in the library"); } }
            Lib::Throw(i) => if sure == Some(i) { let up = g.s.player.plans.shelf.get(&i).and_then(|s| s.within); let gone = g.s.player.plans.throw(i); self.unpin(g, &gone); g.burn_papers(); self.show(Open::Library); self.more.folder = up; } else { self.more.sure = Some(i); },
            Lib::UpgradeAll(i) => { g.upgrade_sheet(i); g.say("Upgraded by the upgrade planner"); }
            Lib::String(i) => if let Some(t) = g.export(i) { self.show(Open::Strings); self.more.text = t; self.field = Some(Field::Text); self.all = true; },
            Lib::DraftString => if let Some(d) = self.trimmed(&g.p) { let t = g.export_print(&d); let (d, of) = (self.draft.take(), self.draft_of); self.show(Open::Strings); self.draft = d; self.draft_of = of; self.more.text = t; self.field = Some(Field::Text); self.all = true; },
            Lib::NewBook => { let b = g.s.player.plans.file(Sheet::new(What::Book(None), self.more.folder)); self.more.folder = Some(b); self.rows = [0; 3]; }
            Lib::NewDecon | Lib::NewUpgrade => { let i = g.s.player.plans.file(Sheet::new(if a == Lib::NewDecon { What::Decon(Decon::default()) } else { What::Upgrade(vec![]) }, self.more.folder)); self.open_sheet(g, i); }
            Lib::Keep => { let up = self.open == Open::Planner(true); let l = &g.s.player.plans; let w = if up { What::Upgrade(l.upgrade_rules.clone()) } else { What::Decon(l.decon_rules.clone()) }; self.more.planner = Some(g.s.player.plans.file(Sheet::new(w, None))); }
            Lib::Import => { self.show(Open::Strings); self.more.text.clear(); self.field = Some(Field::Text); }
            Lib::Read => match g.read_in(&self.more.text.clone(), self.more.folder) { Ok((i, lost)) => { let t = g.s.player.plans.shelf[&i].title(); g.say(if lost.is_empty() { format!("Read in: {t}") } else { format!("Read in: {t}. Not known here and left out: {}", crate::strings::lost_text(&lost)) }); let f = self.more.folder; self.show(Open::Library); self.more.folder = f; } Err(e) => g.say(e) },
            Lib::Icon(k) => if let Some(i) = self.opened() { if right { if let Some(s) = g.s.player.plans.shelf.get_mut(&i) { if k < s.icons().len() { s.icons_mut().remove(k); } } } else { self.open_menu(crate::train_ui::Menu::Picture(k)); } },
            Lib::Except => { let d = g.decon_of(self.more.planner); d.except = !d.except; }
            Lib::Sort(k) => g.decon_of(self.more.planner).sorts ^= 1 << k,
            Lib::TilesExcept => { let d = g.decon_of(self.more.planner); d.tiles_except = !d.tiles_except; }
            Lib::TileMode(m) => g.decon_of(self.more.planner).mode = m,
            Lib::Answer(k) => if self.more.asking.as_ref().map_or(false, |a| a.print.params[k].of.is_none()) { self.open_menu(crate::train_ui::Menu::Answer(k)); },
            Lib::Build => if let Some(a) = self.more.asking.take() { let d = a.print.answered(&g.p, &a.said); self.show(Open::None); g.place_print(&d, a.at.0, a.at.1, a.force, "Planned"); },
            _ => self.draft_press(g, a, right),
        }
    }
    fn draft_press(&mut self, g: &mut Game, a: Lib, right: bool) {
        let things = self.draft.as_ref().map_or(vec![], |d| self.totals(g, d));
        let Some(d) = &mut self.draft else { return };
        match a {
            Lib::DraftCopy => { let within = self.draft_of.and_then(|i| g.s.player.plans.shelf.get(&i)).and_then(|s| s.within); g.s.player.plans.file(Sheet::new(What::Print(d.clone()), within)); g.say("Copied: the copy lies beside it in the library"); }
            Lib::Tiles => self.more.no_tiles = !self.more.no_tiles,
            Lib::Cars => self.more.no_cars = !self.more.no_cars,
            Lib::Modules => self.more.no_mods = !self.more.no_mods,
            Lib::Part(k) => if let (true, Some((i, _, what))) = (right, things.get(k).copied()) { match what { 0 => { let e = g.p.items[i as usize].place; d.parts.retain(|x| Some(x.p) != e); } 1 => for x in &mut d.parts { x.mods.retain(|m| *m != i); }, 3 => { d.cars.retain(|c| c.item != i); d.coaches.retain(|c| c.set.item != i); } _ => d.tiles.retain(|t| t.2 != i) } d.square(&g.p); },
            Lib::Snap => d.grid = if d.grid.is_some() { None } else { Some(Grid { w: d.w.max(1), h: d.h.max(1), ..Default::default() }) },
            Lib::Fixed => if let Some(q) = &mut d.grid { q.fixed = !q.fixed; },
            Lib::Cell(k, by) => if let Some(q) = &mut d.grid { let n = if k == 0 { &mut q.w } else { &mut q.h }; *n = (*n + if self.shift { 5 * by } else { by }).clamp(1, 1000); },
            Lib::Params => self.more.params = true, Lib::Setup => self.more.params = false,
            Lib::Param(k) => { if k < d.params.len() { crate::params::renumber(&mut d.params, &|i| if i == k { None } else { Some(i - (i > k) as usize) }); } else { let rest: Vec<Asked> = d.askable(&g.p).into_iter().filter(|a| !d.params.iter().any(|q| q.what == *a)).collect(); if let Some(w) = rest.get(k - d.params.len()) { d.params.push(Param { what: *w, name: String::new(), of: None, var: String::new(), formula: String::new() }); } } }
            Lib::Order(k) => if k > 0 && k < d.params.len() { crate::params::renumber(&mut d.params, &|i| Some(if i == k { k - 1 } else if i + 1 == k { k } else { i })); },
            Lib::Of(k) => {
                // Each click goes on to the next ingredient of each earlier item, and back to asking; the right button goes the other way.
                let most = g.p.recipes.iter().map(|r| r.ingr.len()).max().unwrap_or(0);
                let all: Vec<(usize, usize)> = (0..k).filter(|o| matches!(d.params[*o].what, Asked::Item(_))).flat_map(|o| (0..most).map(move |n| (o, n))).collect();
                if let Some(q) = d.params.get_mut(k) { let at = q.of.and_then(|o| all.iter().position(|a| *a == o)); q.of = match (at, right) { (None, false) => all.first(), (None, true) => all.last(), (Some(i), false) => all.get(i + 1), (Some(i), true) => i.checked_sub(1).and_then(|i| all.get(i)) }.copied(); }
            }
            _ => {}
        }
    }
    /// The draft without what was left out.
    pub fn trimmed(&self, p: &Protos) -> Option<Print> { let mut d = self.draft.clone()?; if self.more.no_cars { d.cars.clear(); d.coaches.clear(); } if self.more.no_tiles { d.tiles.clear(); } if self.more.no_mods { for g in &mut d.parts { g.mods.clear(); } } d.square(p); Some(d) }
    /// The text of a box that keeps its text elsewhere, when it is clicked.
    pub fn text_of(&self, g: &Game, f: Field) -> Option<String> {
        let q = |k: usize| self.draft.as_ref().and_then(|d| d.params.get(k));
        match f { Field::Title(i) => g.s.player.plans.shelf.get(&i).map(|s| s.name().to_string()), Field::ParamName(k) => q(k).map(|q| q.name.clone()), Field::ParamVar(k) => q(k).map(|q| q.var.clone()), Field::ParamRule(k) => q(k).map(|q| q.formula.clone()),
            Field::Answer(k) => self.more.asking.as_ref().and_then(|a| match a.said.get(k) { Some(Asked::Count(n)) => Some(n.to_string()), _ => None }), _ => None }
    }
    /// What was typed goes where it belongs.
    pub fn typed(&mut self, g: &mut Game) {
        let t = self.search.clone();
        match self.field {
            Some(Field::Amount | Field::Most) => self.typed_amount(g),
            Some(Field::Text) => self.tag_typed(g),
            Some(Field::File) => self.more.file = t, Some(Field::Seed) => self.seed_typed(), Some(Field::Exchange) => self.exchange_typed(),
            Some(Field::Search) => { self.more.shelf = 0; if self.more.finding.is_some() { self.more.finding = Some(g.find_on_map(&t)); } }
            Some(Field::About) => if let Some(s) = self.opened().and_then(|i| g.s.player.plans.shelf.get_mut(&i)) { s.notes = self.more.about.trim().into(); },
            Some(Field::Title(i)) => if let Some(s) = g.s.player.plans.shelf.get_mut(&i) { *s.name_mut() = t; },
            Some(Field::Answer(k)) => if let Some(a) = &mut self.more.asking { if t.trim().is_empty() { a.said[k] = Asked::Count(0); } else if let Some(n) = crate::circuit_view::sum(&t, 1) { a.said[k] = Asked::Count(n.clamp(i32::MIN as i64, u32::MAX as i64)); } follow(&g.p, a); },
            Some(Field::ParamName(k)) => if let Some(q) = self.draft.as_mut().and_then(|d| d.params.get_mut(k)) { q.name = t; },
            Some(Field::ParamVar(k)) => if let Some(q) = self.draft.as_mut().and_then(|d| d.params.get_mut(k)) { q.var = t; },
            Some(Field::ParamRule(k)) => if let Some(q) = self.draft.as_mut().and_then(|d| d.params.get_mut(k)) { q.formula = t; },
            _ => {}
        }
    }
    /// The first question in sight.
    fn answer_row(&self) -> usize { self.more.asking.as_ref().map_or(0, |a| (self.rows[0].max(0) as usize).min(a.said.len().saturating_sub(ASKED))) }
    pub fn answer_scroll(&mut self, by: i32) { self.rows[0] = self.answer_row() as i32 + by; self.rows[0] = self.answer_row() as i32; }
    /// The first parameter in sight.
    fn param_row(&self, g: &Game) -> usize { self.draft.as_ref().map_or(0, |d| (self.rows[0].max(0) as usize).min(d.askable(&g.p).len().max(d.params.len()).saturating_sub(PARAMS))) }
    pub fn param_scroll(&mut self, g: &Game, by: i32) { self.rows[0] = self.param_row(g) as i32 + by; self.rows[0] = self.param_row(g) as i32; }
    pub fn answer_with(&mut self, g: &Game, k: usize, s: crate::circuits::Sig) { if let Some(a) = &mut self.more.asking { a.said[k] = match s { crate::circuits::Sig::Item(i) => Asked::Item(i), crate::circuits::Sig::Virt(v) => Asked::Virt(v) }; follow(&g.p, a); } }
    /// Something was chosen in the item window for one of the library's windows.
    /// A picture was chosen for the sheet that is open, or for the blueprint being made.
    pub fn choose_picture(&mut self, g: &mut Game, k: usize, s: crate::circuits::Sig) {
        let open = self.opened();
        let l = match (self.draft.as_mut().filter(|_| self.open == Open::Draft), open.and_then(|s| g.s.player.plans.shelf.get_mut(&s))) { (Some(d), _) => &mut d.icons, (None, Some(s)) => s.icons_mut(), _ => return };
        if k < l.len() { l[k] = s; } else { l.push(s); }
    }
    /// Arrow keys in the setup window move the things in their grid, or the grid in the world.
    pub fn nudge(&mut self, dx: i32, dy: i32) { if let Some(q) = self.draft.as_mut().and_then(|d| d.grid.as_mut()) { if self.ctrl { q.dx = (q.dx + dx).rem_euclid(q.w); q.dy = (q.dy + dy).rem_euclid(q.h); } else { q.ox += dx; q.oy += dy; } } }
}
