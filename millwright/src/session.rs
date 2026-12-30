//! One seat at the game: input goes in, time passes, a frame comes out. People and models both use exactly this.
use crate::gfx::Canvas;
use crate::proto::Protos;
use crate::scenario::{self, Shift};
use crate::score::Score;
use crate::sim::{Game, State};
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
    pub start: u64 }

fn which(b: &str) -> Mouse { match b { "right" => Mouse::Right, "middle" => Mouse::Middle, _ => Mouse::Left } }

impl Session {
    pub fn new(rules: &str, seed: u64) -> Result<Session, String> {
        let p = Protos::parse(rules)?;
        let score = Score::new(&p);
        Ok(Session { g: Game::new(p, seed), ui: Ui::new(W, H), cv: Canvas::new(W, H), sp: Sprites::default(), rules: rules.to_string(), shifts: vec![], score, start: 0 })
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
    pub fn tick(&mut self) { self.ui.aim(&mut self.g); self.g.tick(); self.ui.keep_ghost(&mut self.g); self.ui.tidy(&self.g); scenario::step(self); if self.now() % 3600 == 0 { let k = self.score.now(&self.g); self.score.by_minute.push(k); } }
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
        if p.name == "base" { let now = Protos::base(); if now.raw_items > p.raw_items && p.items[..p.raw_items].iter().zip(&now.items).all(|(a, b)| a.id == b.id) && p.ents.iter().zip(&now.ents).all(|(a, b)| a.id == b.id) && p.recipes.iter().zip(&now.recipes).all(|(a, b)| a.id == b.id) && p.techs.iter().zip(&now.techs).all(|(a, b)| a.id == b.id) { crate::equipment::move_kept(&mut s.state, p.raw_items, now.raw_items as i64 - p.raw_items as i64); p = now; rules = include_str!("../data/base.json").to_string(); } }
        Ok(Session { g: Game::from_state(p, s.state), ui: s.ui, cv: Canvas::new(W, H), sp: Sprites::default(), rules, shifts: s.shifts, score: s.score, start: s.start })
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
