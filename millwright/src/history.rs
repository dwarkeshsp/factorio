//! What the graphs show: how much of everything was made and used, and the power of each electric network, over several spans of time.
use crate::combat::{BEASTS, UNIT};
use crate::proto::*;
use crate::sim::Game;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

/// Ticks between two points of each graph, and the span's name. Every graph has `POINTS` points.
pub const SPANS: [(u64, &str); 9] = [(3, "5s"), (36, "1m"), (360, "10m"), (2160, "1h"), (21_600, "10h"), (108_000, "50h"), (540_000, "250h"), (2_160_000, "1000h"), (0, "all")];
pub const POINTS: usize = 100;
/// The longest gap between looks at the counters that still feeds the shortest graph.
pub const STEP: u64 = 3;

type Sums = BTreeMap<Id, i64>;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Series { rings: Vec<VecDeque<Vec<(Id, i64)>>>, part: Vec<Sums>,
    /// Ticks between the points of the graph over the whole game, which grows as the game does.
    #[serde(default)] step: u64 }

impl Series {
    /// Add what happened since the last look, and close the graph points whose time has come.
    pub fn look(&mut self, tick: u64, now: &[(Id, i64)]) {
        self.rings.resize(SPANS.len(), VecDeque::new()); self.part.resize(SPANS.len(), Sums::new());
        if self.step == 0 { self.step = STEP; }
        for (k, (step, _)) in SPANS.iter().enumerate() {
            for (i, n) in now { *self.part[k].entry(*i).or_insert(0) += n; }
            let whole = *step == 0;
            if tick % if whole { self.step } else { *step } != 0 { continue; }
            let v = std::mem::take(&mut self.part[k]); self.rings[k].push_back(v.into_iter().collect());
            if self.rings[k].len() <= POINTS { continue; }
            if !whole { self.rings[k].pop_front(); continue; }
            // Full: two points become one, and from now on they come half as often. The odd one goes on filling.
            let mut old: Vec<Vec<(Id, i64)>> = std::mem::take(&mut self.rings[k]).into();
            self.step *= 2;
            if tick % self.step != 0 { self.part[k] = old.pop().unwrap().into_iter().collect(); }
            self.rings[k] = old.chunks(2).map(|c| { let mut m = Sums::new(); for (i, n) in c.iter().flatten() { *m.entry(*i).or_insert(0) += n; } m.into_iter().collect() }).collect();
        }
    }
    /// Ticks between two points of a graph.
    pub fn step(&self, span: usize) -> u64 { match SPANS[span].0 { 0 => self.step.max(1), n => n } }
    /// The points of one graph, oldest first, short if the game is young.
    pub fn points(&self, span: usize) -> impl Iterator<Item = &Vec<(Id, i64)>> { self.rings.get(span).into_iter().flatten() }
    pub fn len(&self, span: usize) -> usize { self.rings.get(span).map_or(0, |r| r.len()) }
    /// Totals over a span, largest first.
    pub fn totals(&self, span: usize) -> Vec<(Id, i64)> { let mut m = Sums::new(); for v in self.points(span) { for (i, n) in v { *m.entry(*i).or_insert(0) += n; } } let mut v: Vec<_> = m.into_iter().filter(|x| x.1 > 0).collect(); v.sort_by_key(|x| (-x.1, x.0)); v }
    /// Length of time the points of a span cover, in ticks.
    pub fn ticks(&self, span: usize) -> i64 { (self.len(span) as u64 * self.step(span)).max(1) as i64 }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct History {
    pub made: Series, pub used: Series, pub built: Series, pub removed: Series,
    /// Pollution made and taken up, in thousandths, and creatures killed and buildings lost, by kind: see `SOIL` and `BEASTS`.
    #[serde(default)] pub smoked: Series, #[serde(default)] pub soaked: Series, #[serde(default)] pub killed: Series, #[serde(default)] pub lost: Series,
    #[serde(default)] before: [BTreeMap<Id, i64>; 4],
    /// Whether `before` has been filled: an older save knows only the totals, which didn't happen just now.
    #[serde(default)] begun: bool,
    /// Joules drawn and supplied by kind of machine, for each network, named by its lowest-numbered pole.
    pub power: BTreeMap<u32, (Series, Series)>,
    /// Joules held by accumulators, added up over the looks.
    #[serde(default)] pub held: BTreeMap<u32, Series>,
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
            s.look(tick, &d);
        }
        h.last = now;
        // The same for what is counted by kind.
        let c = &self.s.combat;
        let kind = |k: &String| self.p.combat.units.iter().position(|u| u.id == *k).map(|i| BEASTS + i as Id).or_else(|| self.p.ents.iter().position(|e| e.id == *k).map(|i| i as Id));
        let by = |m: &BTreeMap<String, u64>| m.iter().filter_map(|(k, n)| kind(k).map(|i| (i, *n as i64))).collect::<Vec<_>>();
        let milli = |m: &BTreeMap<Id, i64>| m.iter().map(|(i, n)| (*i, n / (UNIT / 1000))).collect::<Vec<_>>();
        let mut dead = by(&c.kills); dead.extend(by(&c.felled));
        let begun = std::mem::replace(&mut h.begun, true) || tick <= STEP;
        for (k, (s, now)) in [(&mut h.smoked, milli(&c.smoked)), (&mut h.soaked, milli(&c.soaked)), (&mut h.killed, dead), (&mut h.lost, by(&c.lost))].into_iter().enumerate() {
            let old = &mut h.before[k];
            if !begun && old.is_empty() { *old = now.iter().copied().collect(); }
            let d: Vec<(Id, i64)> = now.iter().map(|(i, n)| { let o = old.get(i).copied().unwrap_or(0); (*i, if *n < o { *n } else { n - o }) }).filter(|x| x.1 != 0).collect();
            *old = now.into_iter().collect();
            s.look(tick, &d);
        }
        // Power, a network at a time.
        let nets = self.layout.nets;
        let mut names = vec![0u32; nets];
        let (mut draw, mut give) = (vec![Sums::new(); nets], vec![Sums::new(); nets]);
        let mut sun = vec![Sums::new(); nets]; let mut held = sun.clone();
        for e in self.s.world.iter() {
            let Some(net) = self.layout.net.get(e.id as usize).copied().filter(|n| *n >= 0) else { continue };
            let (net, q) = (net as usize, &self.p.ents[e.p as usize]);
            match q.kind {
                Kind::Pole => if names[net] == 0 { names[net] = e.id; },
                // Accumulators count as makers while they give and as users while they fill.
                Kind::Accumulator => { *held[net].entry(e.p).or_insert(0) += e.energy; if e.prog != 0 { *if e.prog > 0 { &mut give[net] } else { &mut draw[net] }.entry(e.p).or_insert(0) += e.prog.abs() / 60 * STEP as i64; } },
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
        for i in 0..nets { let s = h.power.entry(names[i]).or_default(); s.0.look(tick, &draw[i].clone().into_iter().collect::<Vec<_>>()); s.1.look(tick, &give[i].clone().into_iter().collect::<Vec<_>>()); }
        h.held.retain(|k, _| names.contains(k));
        for i in 0..nets { if !held[i].is_empty() || h.held.contains_key(&names[i]) { h.held.entry(names[i]).or_default().look(tick, &held[i].clone().into_iter().collect::<Vec<_>>()); } }
        self.s.player.history = h;
    }
    /// Watts a steam engine or turbine could make with the steam it has.
    pub fn could_make(&self, e: &crate::world::Ent) -> i64 {
        let q = &self.p.ents[e.p as usize];
        let Some(s) = self.layout.seg_of.get(&(e.id, 0)).map(|s| &self.layout.segs[s]).filter(|s| s.fluid == Some(self.p.steam) && !s.long) else { return 0 };
        let top = if q.kind == Kind::Turbine { crate::heat::HOT_J } else { crate::heat::STEAM_J };
        // Steam it has just used counts too: the pipe is refilled by the next tick.
        (s.amount.min(q.power / top) * s.warmth().min(top) * 60).max(e.prog)
    }
    /// Watts a network really makes now: what is drawn, as far as there is power, and what goes into accumulators.
    pub fn made_now(&self, net: i32) -> i64 {
        let (need, can) = usize::try_from(net).ok().and_then(|n| self.s.power.get(n)).copied().unwrap_or((0, 0));
        need.min(can) + self.layout.electric.iter().filter(|i| self.layout.net.get(**i as usize) == Some(&net)).filter_map(|i| self.s.world.get(*i)).filter(|e| self.p.ents[e.p as usize].kind == Kind::Accumulator && e.prog < 0).map(|e| -e.prog).sum::<i64>()
    }
}
