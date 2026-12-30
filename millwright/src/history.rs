//! What the graphs show: how much of everything was made and used, and the power of each electric network, over several spans of time.
use crate::proto::*;
use crate::sim::Game;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

/// Ticks between two points of each graph, and the span's name. Every graph has `POINTS` points.
pub const SPANS: [(u64, &str); 6] = [(3, "5s"), (36, "1m"), (360, "10m"), (2160, "1h"), (21_600, "10h"), (108_000, "50h")];
pub const POINTS: usize = 100;
/// The longest gap between looks at the counters that still feeds the shortest graph.
const STEP: u64 = 3;

type Sums = BTreeMap<Id, i64>;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Series { rings: Vec<VecDeque<Vec<(Id, i64)>>>, part: Vec<Sums> }

impl Series {
    /// Add what happened since the last look, and close the graph points whose time has come.
    fn add(&mut self, tick: u64, now: &[(Id, i64)]) {
        if self.rings.is_empty() { self.rings = vec![VecDeque::new(); SPANS.len()]; self.part = vec![Sums::new(); SPANS.len()]; }
        for (k, (step, _)) in SPANS.iter().enumerate() {
            for (i, n) in now { *self.part[k].entry(*i).or_insert(0) += n; }
            if tick % step == 0 { let v = std::mem::take(&mut self.part[k]); self.rings[k].push_back(v.into_iter().collect()); if self.rings[k].len() > POINTS { self.rings[k].pop_front(); } }
        }
    }
    /// The points of one graph, oldest first, short if the game is young.
    pub fn points(&self, span: usize) -> impl Iterator<Item = &Vec<(Id, i64)>> { self.rings.get(span).into_iter().flatten() }
    pub fn len(&self, span: usize) -> usize { self.rings.get(span).map_or(0, |r| r.len()) }
    /// Totals over a span, largest first.
    pub fn totals(&self, span: usize) -> Vec<(Id, i64)> { let mut m = Sums::new(); for v in self.points(span) { for (i, n) in v { *m.entry(*i).or_insert(0) += n; } } let mut v: Vec<_> = m.into_iter().filter(|x| x.1 > 0).collect(); v.sort_by_key(|x| (-x.1, x.0)); v }
    /// Length of time the points of a span cover, in ticks.
    pub fn ticks(&self, span: usize) -> i64 { (self.len(span) as u64 * SPANS[span].0).max(1) as i64 }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct History {
    pub made: Series, pub used: Series, pub built: Series, pub removed: Series,
    /// Enemies, trees and rocks destroyed (creatures by number, then buildings), and what the player lost.
    #[serde(default)] pub killed: Series, #[serde(default)] pub lost: Series, #[serde(default)] tally: [Vec<u64>; 2],
    /// Joules drawn and supplied by kind of machine, for each network, named by its lowest-numbered pole.
    pub power: BTreeMap<u32, (Series, Series)>,
    pub hand_used: Vec<u64>, pub taken: Vec<u64>, pub placed: Vec<u64>,
    last: [Vec<u64>; 4],
}

impl Game {
    /// The name a pole's network goes by in the power history.
    pub fn net_name(&self, net: i32) -> Option<u32> { self.s.world.iter().find(|e| self.p.ents[e.p as usize].kind == Kind::Pole && self.layout.net.get(e.id as usize) == Some(&net)).map(|e| e.id) }

    pub fn history_tick(&mut self) {
        let tick = self.s.world.tick;
        if tick % STEP != 0 { return; }
        let st = &self.s.stats;
        let (n, m) = (self.p.items.len(), self.p.ents.len());
        let mut h = std::mem::take(&mut self.s.player.history);
        h.hand_used.resize(n, 0); h.taken.resize(m, 0); h.placed.resize(m, 0);
        let now = [(0..n).map(|i| st.machine_made[i] + st.hand_made[i]).collect::<Vec<u64>>(), (0..n).map(|i| st.machine_used[i] + st.science_used[i] + h.hand_used[i]).collect(), h.placed.clone(), h.taken.clone()];
        for (k, s) in [&mut h.made, &mut h.used, &mut h.built, &mut h.removed].into_iter().enumerate() {
            h.last[k].resize(now[k].len(), 0);
            // Counters start again from nothing when a prepared factory is handed over.
            let d: Vec<(Id, i64)> = (0..now[k].len()).filter(|i| now[k][*i] != h.last[k][*i]).map(|i| (i as Id, if now[k][i] < h.last[k][i] { now[k][i] } else { now[k][i] - h.last[k][i] } as i64)).collect();
            s.add(tick, &d);
        }
        h.last = now;
        let c = &self.s.combat;
        let of = |m: &BTreeMap<String, u64>, id: &str| m.get(id).copied().unwrap_or(0);
        let now = [self.p.combat.units.iter().map(|u| of(&c.kills, &u.id)).chain(self.p.ents.iter().map(|e| of(&c.kills, &e.id))).collect::<Vec<u64>>(), self.p.ents.iter().map(|e| of(&c.lost, &e.id)).collect()];
        for (k, s) in [&mut h.killed, &mut h.lost].into_iter().enumerate() {
            h.tally[k].resize(now[k].len(), 0);
            let d: Vec<(Id, i64)> = (0..now[k].len()).filter(|i| now[k][*i] > h.tally[k][*i]).map(|i| (i as Id, (now[k][i] - h.tally[k][i]) as i64)).collect();
            s.add(tick, &d);
        }
        h.tally = now;
        // Power, a network at a time.
        let nets = self.layout.nets;
        let mut names = vec![0u32; nets];
        let (mut draw, mut give) = (vec![Sums::new(); nets], vec![Sums::new(); nets]);
        let mut sun = vec![Sums::new(); nets];
        for e in self.s.world.iter() {
            let Some(net) = self.layout.net.get(e.id as usize).copied().filter(|n| *n >= 0) else { continue };
            let (net, q) = (net as usize, &self.p.ents[e.p as usize]);
            match q.kind {
                Kind::Pole => if names[net] == 0 { names[net] = e.id; },
                // Accumulators count as makers while they give and as users while they fill.
                Kind::Accumulator => if e.prog != 0 { *if e.prog > 0 { &mut give[net] } else { &mut draw[net] }.entry(e.p).or_insert(0) += e.prog.abs() / 60 * STEP as i64; },
                Kind::Solar => { *sun[net].entry(e.p).or_insert(0) += e.prog / 60 * STEP as i64; }
                Kind::Engine | Kind::Turbine => if e.prog > 0 { *give[net].entry(e.p).or_insert(0) += e.prog / 60 * STEP as i64; },
                _ if q.wired() && (q.power > 0 || q.drain > 0) => {
                    let (need, can) = self.s.power.get(net).copied().unwrap_or((0, 0));
                    let want = self.draw(e);
                    let got = if need > can { want as i128 * can as i128 / need.max(1) as i128 } else { want as i128 } as i64;
                    if got > 0 { *draw[net].entry(e.p).or_insert(0) += got * STEP as i64; }
                }
                _ => {}
            }
        }
        // Panels go first: they made whatever the rest did not, up to what the sun allows.
        for i in 0..nets { let most: i64 = sun[i].values().sum(); let gap = (draw[i].values().sum::<i64>() - give[i].values().sum::<i64>()).clamp(0, most); for (e, n) in &sun[i] { if gap > 0 { *give[i].entry(*e).or_insert(0) += n * gap / most; } } }
        h.power.retain(|k, _| names.contains(k));
        for i in 0..nets { let s = h.power.entry(names[i]).or_default(); s.0.add(tick, &draw[i].clone().into_iter().collect::<Vec<_>>()); s.1.add(tick, &give[i].clone().into_iter().collect::<Vec<_>>()); }
        self.s.player.history = h;
    }
}
