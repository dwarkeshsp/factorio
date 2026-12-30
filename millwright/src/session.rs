//! One seat at the game: input goes in, time passes, a frame comes out. People and models both use exactly this.
use crate::gfx::Canvas;
use crate::menu::{Glimpse, Host, Order, Slot, SLOTS};
use crate::proto::Protos;
use crate::scenario::{self, Shift};
use crate::score::Score;
use crate::sim::{Game, State};
use crate::terms::Terms;
use crate::ui::{Mouse, Ui};
use crate::view::{draw, Sprites};
use serde::{Deserialize, Serialize};

pub const W: i32 = 1280;
pub const H: i32 = 720;

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Event {
    /// Move the pointer, taking `ticks` to get there in a straight line.
    Move { x: i32, y: i32, #[serde(default)] ticks: u32 },
    Down { button: String }, Up { button: String },
    KeyDown { key: String }, KeyUp { key: String },
    Scroll { up: bool },
    Wait { ticks: u32 },
}

#[derive(Serialize, Deserialize)]
struct Save { rules: String, state: State, ui: Ui, #[serde(default)] shifts: Vec<Shift>, #[serde(default)] score: Score, #[serde(default)] start: u64 }

pub struct Session { pub g: Game, pub ui: Ui, pub cv: Canvas, sp: Sprites, pub rules: String, pub shifts: Vec<Shift>, pub score: Score,
    /// The world's tick when play began: more than nothing when the player took over somebody's game.
    pub start: u64,
    /// What the menu may do, and the games saved with it.
    pub host: Host, pub slots: Vec<Slot> }

/// Ticks between automatic saves.
const AUTO: u64 = 36_000;
/// The rules with other settings for the world.
pub fn with_terms(rules: &str, t: &Terms) -> String {
    let Ok(mut v) = serde_json::from_str::<serde_json::Value>(rules) else { return rules.into() };
    let to = serde_json::to_value(t).unwrap_or_default();
    if v.get("world").map_or(to.as_object().map_or(true, |o| o.is_empty()), |w| *w == to) { return rules.into(); }
    v["world"] = to; v.to_string()
}
fn which(b: &str) -> Mouse { match b { "right" => Mouse::Right, "middle" => Mouse::Middle, _ => Mouse::Left } }

impl Session {
    pub fn new(rules: &str, seed: u64) -> Result<Session, String> {
        let p = Protos::parse(rules)?;
        let score = Score::new(&p);
        Ok(Session { g: Game::new(p, seed), ui: Ui::new(W, H), cv: Canvas::new(W, H), sp: Sprites::default(), rules: rules.to_string(), shifts: vec![], score, start: 0, host: Host::default(), slots: vec![] })
    }
    /// A new game with a plan: a prepared world, shifts to come, or both.
    pub fn planned(rules: &str, seed: u64, plan: &str) -> Result<Session, String> { let mut s = Session::new(rules, seed)?; scenario::begin(&mut s, plan)?; s.score.begin(&s.g); Ok(s) }
    /// Somebody's saved game, taken over: play and score begin now, and the plan says what is still to come.
    pub fn taken_over(save: &str, plan: &str) -> Result<Session, String> {
        let mut s = Session::load(save)?;
        s.ui = Ui::new(W, H);
        s.start = s.g.s.world.tick;
        s.score = Score::new(&s.g.p);
        scenario::take_over(&mut s, plan)?;
        s.score.begin(&s.g);
        Ok(s)
    }
    /// Ticks of play so far.
    pub fn now(&self) -> u64 { self.g.s.world.tick - self.start }
    pub fn tick(&mut self) {
        // With the menu open the whole game stands still, where the host wants that.
        if self.host.pause && self.ui.in_menu() { return; }
        if self.host.saves && self.now() > 0 && self.now() % AUTO == 0 { let k = self.now() / AUTO % 3 + 1; self.keep(&format!("Autosave {k}"), true); }
        self.ui.aim(&mut self.g); self.g.tick(); self.ui.keep_ghost(&mut self.g); self.ui.tidy(&self.g); scenario::step(self); if self.now() % 3600 == 0 { let k = self.score.now(&self.g); self.score.by_minute.push(k); }
    }
    pub fn run(&mut self, ticks: u32) { for _ in 0..ticks { self.tick(); } }
    pub fn event(&mut self, e: &Event) {
        let now = self.now();
        let (g, ui) = (&mut self.g, &mut self.ui);
        g.refresh();
        if !matches!(e, Event::Wait { .. }) { for x in self.shifts.iter_mut().filter(|x| x.done.is_some() && x.seen.is_none()) { x.seen = Some(now); } }
        match e {
            Event::Move { x, y, ticks } => {
                let from = ui.mouse;
                for k in 1..=*ticks as i32 { let n = *ticks as i32; self.ui.mouse_move(&mut self.g, from.0 + (x - from.0) * k / n, from.1 + (y - from.1) * k / n); self.tick(); }
                self.ui.mouse_move(&mut self.g, *x, *y);
            }
            Event::Down { button } => ui.mouse_down(g, which(button)), Event::Up { button } => ui.mouse_up(g, which(button)),
            Event::KeyDown { key } => ui.key_down(g, key), Event::KeyUp { key } => ui.key_up(g, key),
            Event::Scroll { up } => { ui.scroll(g, *up); ui.aim(g); }
            Event::Wait { ticks } => self.run(*ticks),
        }
        self.ui.keep_ghost(&mut self.g);
        self.g.hold_paper();
        if let Some(o) = self.ui.more.order.take() { self.obey(o); }
    }
    /// Let the menu do more than play: save and load, begin new worlds, stop the clock.
    pub fn allow(&mut self, h: Host) { self.host = h; self.show_slots(); }
    fn show_slots(&mut self) { self.ui.more.host = self.host; self.ui.more.files = self.slots.iter().map(|s| (s.name.clone(), s.tick)).collect(); }
    /// Go on with another game in the same seat.
    fn go_on(&mut self, mut n: Session) { n.host = self.host; n.slots = std::mem::take(&mut self.slots); let (open, m, mouse) = (n.ui.open, &self.ui.more, self.ui.mouse); n.ui.mouse = mouse; if self.ui.in_menu() && matches!(open, crate::ui::Open::Files(_) | crate::ui::Open::Menu) { n.ui.show(crate::ui::Open::None); } (n.ui.more.file, n.ui.more.options, n.ui.more.bound) = (m.file.clone(), m.options, m.bound.clone()); n.ui.set_quickbars(self.ui.quickbars()); n.bring(self.g.s.player.plans.own()); *self = n; self.show_slots(); }
    /// The player's own blueprints come along; what the quickbar pointed at may no longer be there.
    pub fn bring(&mut self, own: std::collections::BTreeMap<usize, crate::sheets::Sheet>) {
        use crate::{plans::Tool, player::Link};
        let pl = &mut self.g.s.player;
        pl.plans.bring(own);
        let gone = |t: &Tool| matches!(t, Tool::Print(i) if !pl.plans.shelf.contains_key(i));
        for q in pl.quick.iter_mut() { if matches!(q, Some(Link::Tool(t)) if gone(t)) { *q = None; } }
        if gone(&pl.tool) { pl.tool = Tool::None; }
    }
    /// Save under a name, over an older save of that name.
    pub fn keep(&mut self, name: &str, auto: bool) -> bool {
        let at = self.slots.iter().position(|s| s.name == name);
        if at.is_none() && !auto && self.slots.iter().filter(|s| !s.name.starts_with("Autosave")).count() >= SLOTS { return false; }
        let text = miniz_oxide::deflate::compress_to_vec(self.save().as_bytes(), 4);
        if let Some(i) = at { self.slots.remove(i); }
        self.slots.insert(0, Slot { name: name.into(), tick: self.now(), text });
        self.show_slots();
        true
    }
    fn obey(&mut self, o: Order) {
        let h = self.host;
        match o {
            Order::Save(name) if h.saves => if self.keep(&name, false) { self.ui.show(crate::ui::Open::None); self.g.say(format!("Saved as {name}")); } else { self.g.say(format!("{SLOTS} games are saved already: overwrite or delete one")); },
            Order::Load(k) if h.saves => { let Some(s) = self.slots.get(k) else { return }; let name = s.name.clone(); match miniz_oxide::inflate::decompress_to_vec(&s.text).map_err(|e| e.to_string()).and_then(|b| String::from_utf8(b).map_err(|e| e.to_string())).and_then(|t| Session::load(&t)) { Ok(n) => { self.go_on(n); self.g.say(format!("{name} loaded")); } Err(_) => self.g.say("This save cannot be read") } }
            Order::Tell(k) if h.saves => { let Some(s) = self.slots.get(k) else { return }; if let Ok((seed, t)) = map_of(&s.text) { let u = &mut self.ui; u.more.map_text = crate::terms::exchange(seed, &t); u.search = u.more.map_text.clone(); u.field = Some(crate::ui::Field::Exchange); u.all = true; self.g.say(format!("The map of {}: Ctrl+C copies its text", s.name)); } }
            Order::Drop(k) if h.saves => { if k < self.slots.len() { self.slots.remove(k); } self.show_slots(); }
            Order::Look if h.worlds => if let Some(m) = &self.ui.more.making { if let Ok(p) = Protos::parse(&with_terms(&self.rules, &m.terms)) { let q = Glimpse::of(&p, m.seed); self.ui.more.glimpse = Some(q); } },
            Order::New if h.worlds => if let Some(m) = self.ui.more.making.take() { match Session::new(&with_terms(&self.rules, &m.terms), m.seed as u64) { Ok(n) => self.go_on(n), Err(e) => self.g.say(e) } },
            _ => {}
        }
    }
    pub fn frame(&mut self) -> &[u8] { self.g.refresh(); self.ui.aim(&mut self.g); draw(&mut self.cv, &mut self.sp, &self.g, &self.ui); scenario::notices(&mut self.cv, &self.shifts, self.g.s.world.tick - self.start); &self.cv.px }
    pub fn save(&mut self) -> String {
        // Fluid amounts live in the layout between rebuilds; fold them back in first.
        self.g.s.world.version += 1; self.g.refresh();
        serde_json::to_string(&Save { rules: self.rules.clone(), state: self.g.s.clone(), ui: self.ui.clone(), shifts: self.shifts.clone(), score: self.score.clone(), start: self.start }).unwrap()
    }
    pub fn load(text: &str) -> Result<Session, String> {
        let mut s: Save = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let (mut p, mut rules) = (Protos::parse(&s.rules)?, s.rules);
        // A normal game saved before the rules grew goes on under the rules of today: what was there has kept its place in the lists.
        if p.name == "base" { let now = Protos::base(); if now.raw_items > p.raw_items && p.items[..p.raw_items].iter().zip(&now.items).all(|(a, b)| a.id == b.id) && p.ents.iter().zip(&now.ents).all(|(a, b)| a.id == b.id) && p.recipes.iter().zip(&now.recipes).all(|(a, b)| a.id == b.id) && p.techs.iter().zip(&now.techs).all(|(a, b)| a.id == b.id) { crate::equipment::move_kept(&mut s.state, p.raw_items, now.raw_items as i64 - p.raw_items as i64); rules = with_terms(include_str!("../data/base.json"), &p.terms); p = if now.terms == p.terms { now } else { Protos::parse(&rules)? }; } }
        Ok(Session { g: Game::from_state(p, s.state), ui: s.ui, cv: Canvas::new(W, H), sp: Sprites::default(), rules, shifts: s.shifts, score: s.score, start: s.start, host: Host::default(), slots: vec![] })
    }
    /// What a harness records and a player never sees.
    pub fn report(&self) -> serde_json::Value {
        let (g, st) = (&self.g, &self.g.s.stats);
        let named = |v: &Vec<u64>| v.iter().enumerate().filter(|x| *x.1 > 0).map(|(i, n)| (g.p.items[i].id.clone(), *n)).collect::<std::collections::BTreeMap<_, _>>();
        serde_json::json!({ "tick": self.now(), "minutes": self.now() as f64 / 3600.0, "machine_value": st.value as f64 / 1000.0, "machine_value_by_minute": st.value_by_minute.iter().map(|v| *v as f64 / 1000.0).collect::<Vec<_>>(),
            "machine_made": named(&st.machine_made), "hand_made": named(&st.hand_made), "hand_mined": named(&st.hand_mined), "science_used": named(&st.science_used), "built": st.built, "firsts": st.firsts.iter().map(|(k, t)| (k, t.saturating_sub(self.start))).collect::<std::collections::BTreeMap<_, _>>(),
            "technologies": g.p.techs.iter().enumerate().filter(|(i, _)| g.s.research.done[*i]).map(|(_, t)| t.id.clone()).collect::<Vec<_>>(), "power": g.s.power,
            "research": g.p.techs.iter().enumerate().filter(|(i, _)| g.s.research.progress[*i] > 0).map(|(i, t)| (t.id.clone(), g.s.research.progress[i] as f64 / (g.cost(i) * t.unit_ticks * 1000) as f64)).collect::<std::collections::BTreeMap<_, _>>(),
            "shifts": self.shifts, "score": self.score.now(g), "score_by_minute": self.score.by_minute, "rockets": st.rockets, "combat": g.combat_report() })
    }
}
/// The number and the settings of the map of a save.
fn map_of(packed: &[u8]) -> Result<(u32, Terms), String> {
    #[derive(serde::Deserialize)] struct S { rules: String, state: G } #[derive(serde::Deserialize)] struct G { world: W } #[derive(serde::Deserialize)] struct W { seed: u64 }
    let t = miniz_oxide::inflate::decompress_to_vec(packed).map_err(|e| e.to_string())?;
    let s: S = serde_json::from_slice(&t).map_err(|e| e.to_string())?;
    let r: serde_json::Value = serde_json::from_str(&s.rules).map_err(|e| e.to_string())?;
    Ok((s.state.world.seed as u32, r.get("world").map_or(Ok(Terms::default()), |w| serde_json::from_value(w.clone()).map_err(|e| e.to_string()))?))
}
