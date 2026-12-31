//! The game menu (Esc): saving, loading, settings, and the window that makes a new world.
//! What it asks for is done by the seat (`session.rs`), because it changes the whole game. Whoever runs the game decides which of it is allowed.
use crate::gfx::*;
use crate::proto::*;
use crate::sim::Game;
use crate::terms::{self, Terms, PRESETS, SETTINGS};
use crate::ui::*;
use crate::windows::*;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// What the player may do besides playing. All of it is off unless the host turns it on.
#[derive(Clone, Copy, PartialEq, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Host { /** Save and load. */ pub saves: bool, /** Begin a new world. */ pub worlds: bool, /** Time stands still while the menu is open. */ pub pause: bool }
/// A saved game in the list. `text` is packed.
#[derive(Clone, Serialize, Deserialize)]
pub struct Slot { pub name: String, /** Ticks played. */ pub tick: u64, #[serde(skip)] pub text: Vec<u8> }
pub const SLOTS: usize = 100;
/// Rows of the list of saves on screen.
const SEEN: usize = 11;
/// What the seat is to do next.
#[derive(Clone, PartialEq, Debug)]
pub enum Order { Save(String), Load(usize), Drop(usize), /** The map of a save as text. */ Tell(usize), New, Look }

/// A world being made.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Making { pub seed: u32, pub terms: Terms, pub page: usize, /** The whole map in the picture instead of the middle. */ pub whole: bool }
/// The picture of a world not yet begun: what every four tiles by four are mostly covered with, run by run.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Glimpse { pub seed: u32, pub terms: Terms, pub runs: Vec<(u8, u32)> }
const FOUR: i32 = SIZE / 4;
const SIGNS: [(&str, C); 11] = [("Land", rgb(0x77804d)), ("Water", rgb(0x1f5573)), ("Trees", rgb(0x46683a)), ("Cliffs", rgb(0xb09c74)), ("Iron", rgb(0xa3b2bc)), ("Copper", rgb(0xd97a45)), ("Coal", rgb(0x15171a)), ("Stone", rgb(0xd8c48c)), ("Oil", rgb(0xd63fd0)), ("Uranium", rgb(0x7ddc3c)), ("Enemies", rgb(0xe0321f))];
impl Glimpse {
    pub fn of(p: &Protos, seed: u32) -> Glimpse {
        let w = World::generate(p, seed as u64);
        let ore: Vec<Option<Id>> = terms::ORES.iter().map(|o| p.find_item(o)).collect();
        let mut runs: Vec<(u8, u32)> = vec![];
        for y in 0..FOUR { for x in 0..FOUR {
            let (mut n, mut best) = ([0u32; 11], 0);
            for k in 0..16 {
                let (tx, ty) = (x * 4 + k % 4, y * 4 + k / 4); let i = World::ix(tx, ty).unwrap();
                if w.water[i] { n[1] += 1; }
                if w.ore[i].n > 0 { if let Some(k) = ore.iter().position(|o| *o == Some(w.ore[i].item)) { n[4 + k] += 1; } }
                if let Some(e) = w.at(tx, ty) { match p.ents[e.p as usize].kind { Kind::Tree => n[2] += 1, Kind::Cliff => n[3] += 1, Kind::Nest | Kind::Worm => n[10] += 1, _ => {} } }
            }
            // Oil and enemies are small but matter most; four trees make a wood.
            if n[10] > 0 { best = 10; } else if n[8] > 0 { best = 8; } else if let Some(k) = [4, 5, 6, 7, 9].into_iter().find(|k| n[*k] >= 4) { best = k; } else if n[1] >= 8 { best = 1; } else if n[3] >= 4 { best = 3; } else if n[2] >= 3 { best = 2; }
            match runs.last_mut() { Some(r) if r.0 == best as u8 => r.1 += 1, _ => runs.push((best as u8, 1)) }
        } }
        Glimpse { seed, terms: p.terms.clone(), runs }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Menu { Go(Open), New, Dice, Preset(usize), Page(usize), Whole(bool), Term(usize, usize), Switch(usize), Start, Save, File(usize), Drop(usize), Tell(usize), /** A control to be put on another key, and all of them back on theirs. */ Key(usize), Usual, Rows(usize), Opt(usize) }
/// Rows of the pages of the new-game window: a name, the setting that turns the row on and off, and its sliders.
type Row = (&'static str, Option<&'static str>, &'static [&'static str]);
const PAGES: [(&str, &[Row]); 4] = [
    ("Resources", &[("Iron ore", Some("iron-ore.frequency"), &["iron-ore.frequency", "iron-ore.size", "iron-ore.richness"]), ("Copper ore", Some("copper-ore.frequency"), &["copper-ore.frequency", "copper-ore.size", "copper-ore.richness"]), ("Coal", Some("coal.frequency"), &["coal.frequency", "coal.size", "coal.richness"]),
        ("Stone", Some("stone.frequency"), &["stone.frequency", "stone.size", "stone.richness"]), ("Crude oil", Some("crude-oil.frequency"), &["crude-oil.frequency", "crude-oil.size", "crude-oil.richness"]), ("Uranium ore", Some("uranium-ore.frequency"), &["uranium-ore.frequency", "uranium-ore.size", "uranium-ore.richness"])]),
    ("Terrain", &[("", None, &["map.type"]), ("Water", Some("water.coverage"), &["water.scale", "water.coverage"]), ("Trees", Some("trees.coverage"), &["trees.scale", "trees.coverage"]), ("Cliffs", Some("cliffs.frequency"), &["cliffs.frequency", "cliffs.continuity"]), ("Moisture", None, &["moisture.scale", "moisture.bias"]), ("Sand", None, &["sand.scale", "sand.bias"]), ("", None, &["map.height", "map.width"])]),
    ("Enemies", &[("", Some("enemies.none"), &[]), ("", Some("enemies.peaceful"), &[]), ("Enemy bases", Some("bases.frequency"), &["bases.frequency", "bases.size", "start.size"]), ("", Some("expansion"), &[]), ("", None, &["expansion.distance", "expansion.least", "expansion.most"]), ("", None, &["expansion.soonest", "expansion.latest"]), ("", Some("evolution"), &[]), ("", None, &["evolution.time", "evolution.nests", "evolution.pollution"])]),
    ("Advanced", &[("", Some("pollution"), &[]), ("", None, &["pollution.absorbed", "pollution.attacks", "pollution.spread"]), ("", None, &["pollution.damage", "pollution.tree"]), ("", None, &["research.price"])]),
];
/// How a setting reads.
fn told(k: usize, v: u32) -> String {
    match SETTINGS[k].kind {
        terms::Kind::Percent => if v == 0 { "off".into() } else { format!("{v}%") }, terms::Kind::Tilt => if v == 100 { "0".into() } else { format!("{:+}%", v as i32 - 100) },
        terms::Kind::Switch => if v > 0 { "on" } else { "off" }.into(), terms::Kind::Choice(n) => n[v as usize].into(),
        terms::Kind::Number(u) => if v == 0 && u == "tiles" { "no limit".into() } else { format!("{v} {u}").trim_end().into() },
    }
}
/// The step of a setting's row nearest to its value.
fn step(k: usize, v: u32) -> usize { let l = SETTINGS[k].list; (0..l.len()).min_by_key(|i| l[*i].abs_diff(v)).unwrap() }
/// Lines of at most `n` letters.
fn lines(t: &str, n: usize) -> Vec<String> { let mut v = vec![String::new()]; for w in t.split(' ') { if v.last().unwrap().len() + w.len() >= n { v.push(String::new()); } let l = v.last_mut().unwrap(); if !l.is_empty() { l.push(' '); } l.push_str(w); } v }

/// Preferences, kept in a bit each; those that are usually on are kept as turned off.
/// The option that makes cars and tanks go to the side of the screen whose key is pressed.
pub const HEADING: usize = 3;
pub const OPTIONS: [(&str, bool); 4] = [("Show the small map", true), ("Take a ghost with Q when you have none of a thing", true), ("Show the hint in the corner at the start", true), ("Vehicle driving mode", false)];

impl Ui {
    pub fn option(&self, k: usize) -> bool { (self.more.options >> k & 1 == 1) != OPTIONS[k].1 }
    /// Whether the menu or a window that belongs to it is open: the game may stand still then.
    pub fn in_menu(&self) -> bool { matches!(self.open, Open::Menu | Open::Files(_) | Open::World | Open::Settings | Open::Keys | Open::Help) }
    pub fn menu(&self, g: &Game, v: &mut Vec<Elem>) {
        let h = &self.more.host;
        let list: Vec<(&str, Menu)> = [("Go on playing", Menu::Go(Open::None), true), ("Save the game", Menu::Go(Open::Files(true)), h.saves), ("Load a game", Menu::Go(Open::Files(false)), h.saves), ("New game", Menu::New, h.worlds), ("Settings", Menu::Go(Open::Settings), true), ("All controls", Menu::Go(Open::Help), true)].into_iter().filter(|b| b.2).map(|b| (b.0, b.1)).collect();
        let n = list.len() as i32;
        let (w, hh) = (320, 96 + n * 44);
        let (x, y) = self.place(w, hh);
        panel(v, R::new(x, y, w, hh), "Menu");
        v.push(close(x + w - 4, y));
        for (k, (t, m)) in list.into_iter().enumerate() { v.push(Elem::Button { r: R::new(x + 20, y + 48 + k as i32 * 44, w - 40, 36), text: t.into(), act: Act::Menu(m), on: true }); }
        let m = g.s.world.tick / 3600;
        label(v, x + 20, y + hh - 40, 12, false, SOFT, format!("Time played: {} h {:02} min.  Map number: {}", m / 60, m % 60, g.s.world.seed));
        if !h.pause { label(v, x + 20, y + hh - 22, 12, false, SOFT, "The game goes on while this is open."); }
    }
    pub fn files(&self, saving: bool, v: &mut Vec<Elem>) {
        let (w, h) = (700, 520);
        let (x, y) = self.place(w, h);
        panel(v, R::new(x, y, w, h), if saving { "Save the game" } else { "Load a game" });
        v.push(close(x + w - 4, y));
        let mut top = y + 46;
        if saving {
            v.push(Elem::Field { r: R::new(x + 16, top, 430, 32), text: if self.field == Some(Field::File) { self.search.clone() } else { self.more.file.clone() }, hint: "Name of the save", field: Field::File, on: self.field == Some(Field::File), all: self.all && self.field == Some(Field::File) });
            v.push(Elem::Button { r: R::new(x + 456, top, 148, 32), text: "Save".into(), act: Act::Menu(Menu::Save), on: self.can_save() });
            top += 44;
        }
        if self.more.files.is_empty() { label(v, x + 16, top + 6, 13, false, SOFT, "Nothing is saved yet."); }
        let from = self.more.file_row.min(self.more.files.len().saturating_sub(SEEN));
        for (k, (name, t)) in self.more.files.iter().enumerate().skip(from).take(SEEN) {
            let yy = top + (k - from) as i32 * 34; let m = t / 3600;
            v.push(Elem::Clip(Some(R::new(x + 16, yy, 306, 30)))); label(v, x + 16, yy + 6, 13, true, TEXT, if name.chars().count() > 38 { name.chars().take(36).collect::<String>() + "..." } else { name.clone() }); v.push(Elem::Clip(None)); label(v, x + 330, yy + 6, 12, false, SOFT, format!("{} h {:02} min", m / 60, m % 60));
            if !saving { v.push(Elem::Button { r: R::new(x + 604, yy, 80, 28), text: "Map text".into(), act: Act::Menu(Menu::Tell(k)), on: true }); }
            v.push(Elem::Button { r: R::new(x + 426, yy, 86, 28), text: if saving { "Overwrite" } else { "Load" }.into(), act: Act::Menu(Menu::File(k)), on: true });
            v.push(Elem::Button { r: R::new(x + 518, yy, 86, 28), text: if self.more.sure == Some(k) { "Really?" } else { "Delete" }.into(), act: Act::Menu(Menu::Drop(k)), on: true });
        }
        v.push(Elem::Button { r: R::new(x + 16, y + h - 42, 120, 30), text: "Back".into(), act: Act::Menu(Menu::Go(Open::Menu)), on: true });
        if self.more.files.len() > SEEN { label(v, x + w - 176, y + h - 35, 12, false, SOFT, format!("{} to {} of {}: wheel", from + 1, from + SEEN, self.more.files.len())); }
        if saving { label(v, x + 152, y + h - 35, 12, false, SOFT, format!("{} of {SLOTS} kept", self.more.files.len())); }
        else if !self.more.map_text.is_empty() {
            let on = self.field == Some(Field::Exchange);
            v.push(Elem::Field { r: R::new(x + 152, y + h - 42, 340, 30), text: self.more.map_text.clone(), hint: "", field: Field::Exchange, on, all: self.all && on });
        }
    }
    /// What the button of the window that saves does, if it can be pressed.
    pub fn save_named(&mut self, g: &mut Game) { if self.can_save() { self.more.order = Some(Order::Save(self.file_name())); } else { g.say(format!("{SLOTS} games are saved already: overwrite or delete one")); } }
    fn can_save(&self) -> bool { self.more.files.len() < SLOTS || self.more.files.iter().any(|f| f.0 == self.file_name()) }
    fn file_name(&self) -> String { let t = self.more.file.trim(); if t.is_empty() { "My game".into() } else { t.into() } }
    pub fn settings(&self, v: &mut Vec<Elem>) {
        let (w, h) = (580, 300);
        let (x, y) = self.place(w, h);
        panel(v, R::new(x, y, w, h), "Settings");
        v.push(close(x + w - 4, y));
        label(v, x + 16, y + 50, 13, false, TEXT, "Quickbars on screen");
        for n in 1..=4 { v.push(Elem::Tab { r: R::new(x + 390 + n as i32 * 40 - 40, y + 44, 34, 28), text: n.to_string(), act: Act::Menu(Menu::Rows(n)), on: self.quickbars() == n }); }
        for (k, o) in OPTIONS.iter().enumerate() {
            let yy = y + 84 + k as i32 * 34;
            label(v, x + 16, yy + 6, 13, false, TEXT, o.0);
            v.push(Elem::Tab { r: R::new(x + 390, yy, 154, 28), text: match (k == HEADING, self.option(k)) { (true, true) => "Heading", (true, false) => "Steering", (_, true) => "Yes", _ => "No" }.into(), act: Act::Menu(Menu::Opt(k)), on: self.option(k) });
        }
        v.push(Elem::Button { r: R::new(x + 390, y + 84 + OPTIONS.len() as i32 * 34, 154, 30), text: "Change the keys".into(), act: Act::Menu(Menu::Go(Open::Keys)), on: true });
        label(v, x + 16, y + 90 + OPTIONS.len() as i32 * 34, 13, false, TEXT, "Keys of the controls");
        v.push(Elem::Button { r: R::new(x + 16, y + h - 42, 120, 30), text: "Back".into(), act: Act::Menu(Menu::Go(Open::Menu)), on: true });
    }
    /// The window that makes a new world.
    pub fn making(&self, g: &Game, v: &mut Vec<Elem>) {
        let Some(m) = &self.more.making else { return };
        let (x, y) = (self.w / 2 - 620, 8);
        panel(v, R::new(x, y, 1240, 606), "New game");
        v.push(close(x + 1236, y));
        // Ready-made worlds.
        label(v, x + 14, y + 44, 13, true, TEXT, "Ready-made worlds");
        let which = m.terms.which();
        for (k, q) in PRESETS.iter().enumerate() { v.push(Elem::Tab { r: R::new(x + 14, y + 66 + k as i32 * 31, 190, 28), text: q.0.into(), act: Act::Menu(Menu::Preset(k)), on: which == Some(k) }); }
        let says = which.map_or("Your own settings.", |k| PRESETS[k].1);
        for (k, l) in lines(says, 28).into_iter().enumerate() { label(v, x + 14, y + 352 + k as i32 * 17, 12, false, SOFT, l); }
        label(v, x + 14, y + 424, 13, true, TEXT, "Map number");
        let on = self.field == Some(Field::Seed);
        v.push(Elem::Field { r: R::new(x + 14, y + 444, 190, 28), text: if on { self.search.clone() } else { m.seed.to_string() }, hint: "0", field: Field::Seed, on, all: self.all && on });
        v.push(Elem::Button { r: R::new(x + 14, y + 476, 190, 26), text: "Another number".into(), act: Act::Menu(Menu::Dice), on: true });
        label(v, x + 14, y + 510, 13, true, TEXT, "Map exchange string");
        let on = self.field == Some(Field::Exchange);
        v.push(Elem::Field { r: R::new(x + 14, y + 530, 190, 28), text: if on { self.search.clone() } else { terms::exchange(m.seed, &m.terms) }, hint: "Paste it: Ctrl+V", field: Field::Exchange, on, all: self.all && on });
        v.push(Elem::Button { r: R::new(x + 14, y + 566, 190, 30), text: "Back".into(), act: Act::Menu(Menu::Go(Open::Menu)), on: true });
        // The settings, a page at a time.
        let cx = x + 222;
        for (k, p) in PAGES.iter().enumerate() { v.push(Elem::Tab { r: R::new(cx + k as i32 * 130, y + 44, 126, 30), text: p.0.into(), act: Act::Menu(Menu::Page(k)), on: m.page == k }); }
        let mut yy = y + 92;
        for (name, switch, sliders) in PAGES[m.page].1 {
            let mut sx = cx;
            if let Some(s) = switch {
                let k = terms::place(s).unwrap(); let on = m.terms.0[k] > 0;
                v.push(Elem::Tab { r: R::new(cx, yy + 14, 44, 26), text: if on { "Yes" } else { "No" }.into(), act: Act::Menu(Menu::Switch(k)), on });
                label(v, cx + 52, yy + 18, 13, true, TEXT, if name.is_empty() { SETTINGS[k].name } else { name });
            } else if !name.is_empty() { label(v, cx + 52, yy + 18, 13, true, TEXT, *name); }
            // The first column holds the switch and the name, where there is one.
            if switch.is_some() || !name.is_empty() { sx += 156; }
            let wide = if name.is_empty() { 212 } else { 164 };
            for s in *sliders { self.slider(v, &m.terms, terms::place(s).unwrap(), sx, yy, wide - if name.is_empty() { 62 } else { 50 }); sx += wide; }
            yy += if sliders.is_empty() { 42 } else { 62 };
        }
        // The picture.
        let px = x + 1240 - 14 - 340;
        v.push(Elem::Glimpse { r: R::new(px, y + 44, 340, 340) });
        for (k, t) in ["Near the start", "Whole map"].iter().enumerate() { v.push(Elem::Tab { r: R::new(px + k as i32 * 172, y + 392, 168, 28), text: (*t).into(), act: Act::Menu(Menu::Whole(k == 1)), on: m.whole == (k == 1) }); }
        for (k, (t, c)) in SIGNS.iter().enumerate().skip(1) { let k = k as i32 - 1; let (lx, ly) = (px + k % 4 * 86, y + 430 + k / 4 * 22); v.push(Elem::Box { r: R::new(lx, ly + 2, 12, 12), c: *c }); label(v, lx + 18, ly, 12, false, SOFT, *t); }
        label(v, px, y + 508, 12, false, SOFT, "The cross is where you begin.  North is up.");
        if self.more.host.saves { label(v, px, y + 530, 12, false, SOFT, "The game you are in is lost unless you save it first."); }
        v.push(Elem::Button { r: R::new(px, y + 552, 340, 40), text: "Start".into(), act: Act::Menu(Menu::Start), on: true });
        let _ = g;
    }
    fn slider(&self, v: &mut Vec<Elem>, t: &Terms, k: usize, x: i32, y: i32, w: i32) {
        let (q, at) = (&SETTINGS[k], t.0[k]);
        let n = q.list.len() as i32;
        label(v, x, y, 12, false, SOFT, q.name);
        if let terms::Kind::Choice(names) = q.kind { for (i, t) in names.iter().enumerate() { v.push(Elem::Tab { r: R::new(x + i as i32 * 90, y + 18, 86, 26), text: (*t).into(), act: Act::Menu(Menu::Term(k, i)), on: at == q.list[i] }); } return; }
        let off = at == 0 && q.kind == terms::Kind::Percent;
        let (now, usual, c) = (step(k, at) as i32, step(k, q.usual) as i32, w / n);
        for i in 0..n {
            let r = R::new(x + i * c, y + 20, c - 2, 18);
            v.push(Elem::Box { r, c: if r.has(self.mouse) { rgb(0x6d7f8c) } else if !off && i <= now { if at == q.usual { rgb(0x4d8f86) } else { ACCENT } } else { rgb(0x3d4650) } });
            // The usual place is marked.
            if i == usual { v.push(Elem::Box { r: R::new(r.x + r.w / 2 - 1, r.y + r.h + 1, 3, 3), c: SOFT }); }
            v.push(Elem::Area { r: R::new(x + i * c, y + 18, c, 22), act: Act::Menu(Menu::Term(k, i as usize)) });
        }
        label(v, x + n * c + 4, y + 22, 11, at != q.usual, if at == q.usual { SOFT } else { TEXT }, told(k, at));
    }
    /// Turning the wheel over a slider moves it by a step.
    pub fn slide(&mut self, g: &Game, up: bool) -> bool {
        let Some(Act::Menu(Menu::Term(k, _))) = self.under(g) else { return false };
        let Some(m) = &mut self.more.making else { return false };
        let i = (step(k, m.terms.0[k]) as i32 + if up { 1 } else { -1 }).clamp(0, SETTINGS[k].list.len() as i32 - 1);
        self.term(k, i as usize);
        true
    }
    fn term(&mut self, k: usize, i: usize) { if let Some(m) = &mut self.more.making { m.terms.0[k] = SETTINGS[k].list[i]; self.more.order = Some(Order::Look); } }
    pub fn seed_typed(&mut self) { let n = self.search.parse::<u64>().unwrap_or(0).min(u32::MAX as u64) as u32; if let Some(m) = &mut self.more.making { if m.seed != n { m.seed = n; self.more.order = Some(Order::Look); } } }
    /// A pasted string sets the map number and every setting, once it is whole.
    pub fn exchange_typed(&mut self) {
        if self.open != Open::World { self.search = self.more.map_text.clone(); return; }
        if let (Ok((seed, terms)), Some(m)) = (terms::exchanged(&self.search), &mut self.more.making) { if (m.seed, &m.terms) != (seed, &terms) { (m.seed, m.terms) = (seed, terms); self.more.order = Some(Order::Look); } }
    }
    pub fn exchange_text(&self) -> String { if self.open == Open::World { self.more.making.as_ref().map_or(String::new(), |m| terms::exchange(m.seed, &m.terms)) } else { self.more.map_text.clone() } }
    pub fn file_scroll(&mut self, by: i32) { let most = self.more.files.len().saturating_sub(SEEN) as i32; self.more.file_row = (self.more.file_row as i32 + by).clamp(0, most) as usize; }
    pub fn menu_press(&mut self, g: &mut Game, m: Menu) {
        if !matches!(m, Menu::Drop(_)) { self.more.sure = None; }
        match m {
            Menu::Go(o) => self.show(o),
            Menu::New => { self.more.making = Some(Making { seed: g.s.world.seed as u32, terms: g.p.terms.clone(), page: 0, whole: false }); self.show(Open::World); self.more.order = Some(Order::Look); }
            Menu::Term(k, i) => self.term(k, i),
            Menu::Start => self.more.order = Some(Order::New),
            Menu::Save => self.more.order = Some(Order::Save(self.file_name())),
            Menu::File(k) => self.more.order = Some(if self.open == Open::Files(true) { Order::Save(self.more.files[k].0.clone()) } else { Order::Load(k) }),
            Menu::Drop(k) => if self.more.sure == Some(k) { self.more.sure = None; self.more.order = Some(Order::Drop(k)); } else { self.more.sure = Some(k); },
            Menu::Usual => self.more.bound = Default::default(),
            Menu::Tell(k) => self.more.order = Some(Order::Tell(k)),
            Menu::Rows(n) => self.set_quickbars(n),
            Menu::Opt(k) => self.more.options ^= 1 << k,
            _ => if let Some(q) = &mut self.more.making {
                let was = (q.seed, q.terms.clone());
                match m {
                    Menu::Dice => q.seed = 1 + hash(q.seed as u64 ^ 0xD1CE, g.s.world.tick as i32, 7) % 999_999, Menu::Preset(k) => q.terms = Terms::preset(k), Menu::Page(k) => q.page = k, Menu::Whole(w) => q.whole = w,
                    Menu::Switch(k) => q.terms.0[k] = if q.terms.0[k] > 0 { 0 } else { SETTINGS[k].usual.max(1) }, _ => {}
                }
                if was != (q.seed, q.terms.clone()) { self.more.order = Some(Order::Look); }
            },
        }
    }
}
/// The picture of the world being made.
pub fn glimpse(cv: &mut Canvas, ui: &Ui, r: &R) {
    cv.rect(r.x, r.y, r.w, r.h, rgb(0x0c0e10));
    let (Some(q), Some(m)) = (&ui.more.glimpse, &ui.more.making) else { return };
    let mut cells = Vec::with_capacity((FOUR * FOUR) as usize);
    for (k, n) in &q.runs { cells.extend(std::iter::repeat(*k).take(*n as usize)); }
    // Oil wells are single, so each is drawn larger.
    let oil: Vec<usize> = (0..cells.len()).filter(|i| cells[*i] == 8).collect();
    for i in oil { for (dx, dy) in [(1, 0), (0, 1), (1, 1), (-1, 0), (0, -1)] { let j = i as i32 + dx + dy * FOUR; if j >= 0 && (j as usize) < cells.len() { cells[j as usize] = 8; } } }
    // Near the start two pixels stand for four tiles, on the whole map two cells for three pixels.
    for j in 0..r.h { for i in 0..r.w {
        let (cx, cy) = if m.whole { (i * FOUR / r.w, j * FOUR / r.h) } else { (FOUR / 2 + (i - r.w / 2).div_euclid(2), FOUR / 2 + (j - r.h / 2).div_euclid(2)) };
        if let Some(k) = cells.get((cy * FOUR + cx) as usize) { cv.dot(r.x + i, r.y + j, SIGNS[*k as usize].1); }
    } }
    let (cx, cy) = (r.x + r.w / 2, r.y + r.h / 2);
    for (n, c) in [(3, rgb(0x101417)), (1, rgb(0xffffff))] { cv.rect(cx - 7 - n / 2, cy - n / 2, 15 + n - 1, n, c); cv.rect(cx - n / 2, cy - 7 - n / 2, n, 15 + n - 1, c); }
}
