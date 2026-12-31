//! How far a game has got on the way to launching a rocket.
//!
//! The way is fixed by the rules at the start: every technology that must be known before rocket parts can be made, the
//! silo, the parts of one rocket, the satellite it carries and the landing pad. Each step weighs as much as the raw materials and machine time that go into it, and
//! the whole way is worth 10,000 points. Only steps on the way count: making or stockpiling things does not.
//!
//! After the first launch the count goes on by the same measure: each further rocket adds the work in its parts and
//! satellite, and the parts of the one being built count as they are made. So there is no best possible score.
use crate::proto::*;
use crate::sim::Game;
use serde::{Deserialize, Serialize};

pub const WHOLE: f64 = 10_000.0;
const PARTS: u64 = 100;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Score {
    /// Work in each technology on the way, and in the silo and one rocket part, in thousandths of a raw material.
    techs: Vec<(usize, i64)>, silo: i64, part: i64, #[serde(default)] satellite: i64, #[serde(default)] pad: i64,
    /// Points already there when play began, and points gained by the end of each minute of play.
    began: f64, pub by_minute: Vec<f64>,
}

impl Score {
    pub fn new(p: &Protos) -> Score {
        let price = |id: &str| p.find_item(id).map_or(0, |i| p.price[i as usize]);
        let part = p.recipes.iter().position(|r| r.id == "rocket-part");
        let mut todo: Vec<usize> = p.techs.iter().enumerate().filter(|(_, t)| part.map_or(false, |r| t.unlocks.contains(&r))).map(|(i, _)| i).collect();
        let mut on = vec![false; p.techs.len()];
        while let Some(t) = todo.pop() { if !std::mem::replace(&mut on[t], true) { todo.extend(&p.techs[t].prereqs); } }
        let techs = (0..on.len()).filter(|t| on[*t]).map(|t| (t, p.techs[t].count as i64 * p.techs[t].packs.iter().map(|k| p.price[*k as usize]).sum::<i64>())).collect();
        Score { techs, silo: price("rocket-silo"), part: price("rocket-part"), satellite: price("satellite"), pad: price("cargo-landing-pad"), began: 0.0, by_minute: vec![] }
    }
    fn points(&self, g: &Game) -> f64 {
        let r = &g.s.research;
        let whole = |t: usize| g.p.techs[t].count as i64 * g.p.techs[t].unit_ticks * 1000;
        let all = self.techs.iter().map(|x| x.1).sum::<i64>() + self.silo + self.satellite + self.pad + self.part * PARTS as i64;
        if all == 0 { return if g.s.stats.rockets > 0 { WHOLE } else { 0.0 }; }
        let parts = g.p.find_item("rocket-part").map_or(0, |i| g.s.stats.machine_made[i as usize]);
        if g.s.stats.rockets > 0 {
            let more = g.s.stats.rockets as u64 - 1;
            // Of the parts made, those of rockets already sent and of one more.
            let made = parts.saturating_sub(PARTS).min((more + 1) * PARTS).max(more * PARTS);
            return WHOLE + WHOLE * (made as i64 * self.part + more as i64 * self.satellite) as f64 / all as f64;
        }
        let mut work: i64 = self.techs.iter().map(|&(t, w)| if r.done[t] || whole(t) == 0 { if r.done[t] { w } else { 0 } } else { (w as i128 * r.progress[t].min(whole(t)) as i128 / whole(t) as i128) as i64 }).sum();
        if g.s.stats.built.contains_key("rocket-silo") { work += self.silo; }
        if g.s.stats.built.contains_key("cargo-landing-pad") { work += self.pad; }
        if g.p.find_item("satellite").map_or(false, |i| g.s.stats.machine_made[i as usize] + g.s.stats.hand_made[i as usize] > 0) { work += self.satellite; }
        work += self.part * parts.min(PARTS) as i64;
        WHOLE * work as f64 / all as f64
    }
    /// Play starts now: what is already done does not count.
    pub fn begin(&mut self, g: &Game) { self.began = self.points(g); self.by_minute.clear(); }
    pub fn now(&self, g: &Game) -> f64 { self.points(g) - self.began }
}
