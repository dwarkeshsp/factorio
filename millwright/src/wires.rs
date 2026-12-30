//! Stringing red, green and copper wires by hand, and keeping them through copies, undo, upgrades and the loss of a pole.
use crate::circuits::*;
use crate::plans::*;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;

/// One end of a wire being strung: whatever covers this tile, standing or planned, and its terminal.
pub type End = (i32, i32, u8);

impl World {
    fn cable(&mut self, a: (u32, u8), b: (u32, u8), hue: Hue, on: bool) {
        for ((i, t), (o, s)) in [(a, b), (b, a)] {
            if let Some(e) = self.get_mut(i) { let c = Cable { hue, from: t, to: o, into: s }; match (e.cables.binary_search(&c), on) { (Err(k), true) => e.cables.insert(k, c), (Ok(k), false) => { e.cables.remove(k); } _ => {} } }
        }
        self.version += 1;
    }
    /// Is there a wire between these two?
    fn joined(&self, a: (u32, u8), b: (u32, u8), hue: Hue) -> bool { self.get(a.0).map_or(false, |e| e.cables.contains(&Cable { hue, from: a.1, to: b.0, into: b.1 })) }
}

impl Ghost {
    /// The same plan somewhere else, wires and all.
    pub fn moved(&self, dx: i32, dy: i32) -> Ghost { let mut g = self.clone(); g.x += dx; g.y += dy; for t in &mut g.ties { if !t.fixed { t.x += dx; t.y += dy; } } g }
}
/// Turn or mirror the wires of a print along with its parts. `f` says where a tile goes.
pub fn turn_ties(parts: &mut [Ghost], f: impl Fn(i32, i32) -> (i32, i32)) { for g in parts { for t in &mut g.ties { if !t.fixed { (t.x, t.y) = f(t.x, t.y); } } } }
/// Left and right of a power switch change places in a mirror.
pub fn swap_sides(p: &Protos, parts: &mut [Ghost]) {
    let is = |g: &Ghost| p.ents[g.p as usize].kind == Kind::Switch;
    let at: Vec<(i32, i32, i32, i32)> = parts.iter().filter(|g| is(g)).map(|g| { let (w, h) = World::dims(p, g.p, g.dir); (g.x, g.y, w, h) }).collect();
    for g in parts { let own = is(g); for t in g.ties.iter_mut().filter(|t| t.hue == Hue::Copper) { if own { t.from ^= 1; } if at.iter().any(|s| t.x >= s.0 && t.y >= s.1 && t.x < s.0 + s.2 && t.y < s.1 + s.3) { t.into ^= 1; } } }
}

impl Game {
    /// The wires of something that stands, as a plan keeps them.
    pub fn ties(&self, e: &Ent) -> Vec<Tie> { e.cables.iter().filter_map(|c| { let o = self.s.world.get(c.to)?; Some(Tie { hue: c.hue, from: c.from, into: c.into, x: o.x, y: o.y, fixed: false }) }).collect() }
    /// Keep in a print only wires within it, or, when its things are being moved, also those to what stays.
    pub fn trim_ties(&self, parts: &mut [Ghost], keep: bool) {
        let at: Vec<(i32, i32, i32, i32)> = parts.iter().map(|g| { let (w, h) = World::dims(&self.p, g.p, g.dir); (g.x, g.y, w, h) }).collect();
        for g in parts { for t in &mut g.ties { if !at.iter().any(|s| t.x >= s.0 && t.y >= s.1 && t.x < s.0 + s.2 && t.y < s.1 + s.3) { t.fixed = true; } } if !keep { g.ties.retain(|t| !t.fixed); } }
    }
    /// String the wires a plan had to whatever stands where they went, as far as they reach. Returns what was added, for undoing it.
    pub fn tie_up(&mut self, id: u32, ties: &[Tie]) -> Vec<Step> {
        let mut done = vec![];
        for t in ties {
            let Some(e) = self.s.world.get(id) else { break };
            let a = (e.x, e.y, t.from);
            let Some(o) = self.s.world.at(t.x, t.y) else { continue };
            let (o, b) = (o.id, (o.x, o.y, t.into));
            if (o == id && t.from == t.into) || !self.reaches((id, t.from), (o, t.into), t.hue) || self.s.world.joined((id, t.from), (o, t.into), t.hue) { continue; }
            self.s.world.cable((id, t.from), (o, t.into), t.hue, true);
            self.wire_settings(id); self.wire_settings(o);
            done.push(Step::Wire { a, b, hue: t.hue, on: true });
        }
        done
    }
    /// A building gets its circuit settings when it is first wired.
    fn wire_settings(&mut self, id: u32) {
        let p = self.p.clone();
        let Some(e) = self.s.world.get_mut(id) else { return };
        if p.ents[e.p as usize].kind != Kind::Pole && e.setup.circuit.is_none() { e.setup.circuit = Some(Box::new(Circuit::fresh(&p, e.p))); }
    }
    fn spans(&self, a: (Id, i32, i32), b: (Id, i32, i32), hue: Hue) -> bool {
        let (Some(ra), Some(rb)) = (wire_reach(&self.p, a.0, hue), wire_reach(&self.p, b.0, hue)) else { return false };
        let r = ra.min(rb) as i64;
        (((a.1 - b.1) as i64).pow(2) + ((a.2 - b.2) as i64).pow(2)) * 100 <= 4 * r * r
    }
    fn reaches(&self, a: (u32, u8), b: (u32, u8), hue: Hue) -> bool { let (Some(x), Some(y)) = (self.s.world.get(a.0), self.s.world.get(b.0)) else { return false }; self.spans((x.p, x.cx2(), x.cy2()), (y.p, y.cx2(), y.cy2()), hue) }

    /// What a wire end is tied to: its kind, middle in half tiles, and its id if it stands or its number if it is only planned.
    pub fn end_at(&self, e: End) -> Option<(Id, i32, i32, Result<u32, u32>)> {
        if let Some(o) = self.s.world.at(e.0, e.1).filter(|o| !self.p.ents[o.p as usize].kind.wild()) { return Some((o.p, o.cx2(), o.cy2(), Ok(o.id))); }
        let (n, g) = self.s.player.plans.ghost_at(e.0, e.1)?;
        let (w, h) = World::dims(&self.p, g.p, g.dir);
        Some((g.p, g.x * 2 + w, g.y * 2 + h, Err(n)))
    }
    /// The end of a wire that a click at the aim would choose.
    pub fn end_here(&self, hue: Hue) -> Option<End> {
        let (ax, ay) = self.s.player.aim;
        let at = (ax.div_euclid(T), ay.div_euclid(T));
        let (e, _, _, who) = self.end_at((at.0, at.1, 0))?;
        wire_reach(&self.p, e, hue)?;
        let (hx, hy) = (ax * 2 / T, ay * 2 / T);
        Some(match who {
            Ok(id) => { let o = self.s.world.get(id).unwrap(); (o.x, o.y, terminal(&self.p, o, hue, hx, hy)) }
            Err(n) => { let g = &self.s.player.plans.ghosts[&n]; let (w, h) = World::dims(&self.p, g.p, g.dir); let o = Ent { p: g.p, x: g.x, y: g.y, w, h, dir: g.dir, ..Ent::default() }; (g.x, g.y, terminal(&self.p, &o, hue, hx, hy)) }
        })
    }
    /// Would a wire from the last clicked end reach this one?
    pub fn wire_fits(&self, a: End, b: End, hue: Hue) -> bool { match (self.end_at(a), self.end_at(b)) { (Some(x), Some(y)) => self.spans((x.0, x.1, x.2), (y.0, y.1, y.2), hue), _ => false } }

    /// A click with a wire in hand: the first chooses where it starts, every further one ties it on, or unties it if it was there, and goes on from there.
    pub fn wire_click(&mut self, hue: Hue) {
        let Some(b) = self.end_here(hue) else {
            let some = { let a = self.s.player.aim; self.end_at((a.0.div_euclid(T), a.1.div_euclid(T), 0)) };
            if let Some(s) = some { let n = self.p.ents[s.0 as usize].name.to_lowercase(); self.say(format!("A {} wire cannot be tied to the {n}", match hue { Hue::Red => "red", Hue::Green => "green", Hue::Copper => "copper" })); }
            return;
        };
        if self.far(b) { self.say("Too far away to reach"); return; }
        let Some(a) = self.s.circuits.anchor.filter(|a| self.end_at(*a).is_some()) else { self.s.circuits.anchor = Some(b); return };
        if a == b { return; }
        if (a.0, a.1) == (b.0, b.1) && hue == Hue::Copper { self.say("Both ends are on the same power switch"); return; }
        if !self.wire_fits(a, b, hue) { self.say("The wire does not reach that far"); return; }
        self.s.circuits.anchor = Some(b);
        let on = !self.is_tied(a, b, hue);
        self.set_wire(a, b, hue, on);
        self.did(if on { "Wired" } else { "Took off a wire" }, vec![Step::Wire { a, b, hue, on }]);
    }
    fn far(&self, e: End) -> bool { self.end_at(e).map_or(true, |x| self.dist_to(x.1 * T / 2, x.2 * T / 2) > (self.p.character.reach + 2) * T) }
    fn is_tied(&self, a: End, b: End, hue: Hue) -> bool {
        let (Some(x), Some(y)) = (self.end_at(a), self.end_at(b)) else { return false };
        let tied = |n: u32, t: u8, to: End| self.s.player.plans.ghosts[&n].ties.iter().any(|k| (k.hue, k.from, k.into) == (hue, t, to.2) && self.end_at((k.x, k.y, 0)).map(|q| q.3) == self.end_at(to).map(|q| q.3));
        match (x.3, y.3) {
            (Ok(i), Ok(j)) => if self.plain_copper(x.0, y.0, hue) { self.s.world.get(i).unwrap().wires.contains(&j) } else { self.s.world.joined((i, a.2), (j, b.2), hue) },
            (Err(n), _) => tied(n, a.2, b), (_, Err(n)) => tied(n, b.2, a),
        }
    }
    /// Copper between two poles is kept with the poles.
    fn plain_copper(&self, a: Id, b: Id, hue: Hue) -> bool { hue == Hue::Copper && self.p.ents[a as usize].kind == Kind::Pole && self.p.ents[b as usize].kind == Kind::Pole }
    /// Tie a wire on or take it off.
    pub fn set_wire(&mut self, a: End, b: End, hue: Hue, on: bool) {
        let (Some(x), Some(y)) = (self.end_at(a), self.end_at(b)) else { return };
        match (x.3, y.3) {
            (Ok(i), Ok(j)) if self.plain_copper(x.0, y.0, hue) => {
                for (i, j) in [(i, j), (j, i)] { let w = &mut self.s.world.get_mut(i).unwrap().wires; w.retain(|k| *k != j); if on { w.push(j); } }
                self.s.world.version += 1;
            }
            (Ok(i), Ok(j)) => { self.s.world.cable((i, a.2), (j, b.2), hue, on); if on && hue != Hue::Copper { self.wire_settings(i); self.wire_settings(j); } }
            _ => for (n, from, to) in [(x.3, a, b), (y.3, b, a)] { if let Err(n) = n { let there = self.end_at(to).map(|q| q.3); let same: Vec<bool> = self.s.player.plans.ghosts[&n].ties.iter().map(|k| (k.hue, k.from, k.into) == (hue, from.2, to.2) && self.end_at((k.x, k.y, 0)).map(|q| q.3) == there).collect(); let g = self.s.player.plans.ghosts.get_mut(&n).unwrap(); let mut s = same.iter(); g.ties.retain(|_| !s.next().unwrap()); if on { g.ties.push(Tie { hue, from: from.2, into: to.2, x: to.0, y: to.1, fixed: false }); } } }
        }
    }
    /// Shift and a click on a pole: the copper wires go first, and with a second click the red and green ones.
    pub fn strip(&mut self, id: u32) {
        let Some(e) = self.s.world.get(id) else { return };
        let (me, wires, cables) = ((e.x, e.y), e.wires.clone(), e.cables.clone());
        let copper = !wires.is_empty() || cables.iter().any(|c| c.hue == Hue::Copper);
        let mut steps = vec![];
        let place = |g: &Game, i: u32| g.s.world.get(i).map(|o| (o.x, o.y));
        if copper { for o in wires { if let Some(q) = place(self, o) { steps.push(Step::Wire { a: (me.0, me.1, 0), b: (q.0, q.1, 0), hue: Hue::Copper, on: false }); } } }
        for c in cables.iter().filter(|c| (c.hue == Hue::Copper) == copper) { if let Some(q) = place(self, c.to) { steps.push(Step::Wire { a: (me.0, me.1, c.from), b: (q.0, q.1, c.into), hue: c.hue, on: false }); } }
        if steps.is_empty() { return; }
        for s in &steps { if let Step::Wire { a, b, hue, on } = s { self.set_wire(*a, *b, *hue, *on); } }
        self.did("Took off wires", steps);
        self.say(if copper { "Copper wires removed" } else { "Red and green wires removed" });
    }
    /// Before a pole is taken away: join what it joined, one to the next, where the wires reach.
    pub fn bridge(&mut self, id: u32) {
        let Some(e) = self.s.world.get(id) else { return };
        if self.p.ents[e.p as usize].kind != Kind::Pole { return; }
        let e = e.clone();
        for hue in [Hue::Red, Hue::Green, Hue::Copper] {
            let ends: Vec<(u32, u8)> = e.cables.iter().filter(|c| c.hue == hue).map(|c| (c.to, c.into)).chain(e.wires.iter().filter(|_| hue == Hue::Copper).map(|w| (*w, 0))).collect();
            // Those already joined some other way, as the wires will be once this pole is gone, need no wire.
            let mut group: Vec<usize> = (0..ends.len()).collect();
            let reach: Vec<Vec<(u32, u8)>> = ends.iter().map(|s| self.reached(*s, hue, id)).collect();
            for i in 0..ends.len() { for j in 0..i { if reach[i].contains(&ends[j]) && group[i] != group[j] { let (a, b) = (group[i], group[j]); for g in &mut group { if *g == a { *g = b; } } } } }
            let mut pairs: Vec<(i64, usize, usize)> = vec![];
            for i in 0..ends.len() { for j in 0..i { let (Some(a), Some(b)) = (self.s.world.get(ends[i].0), self.s.world.get(ends[j].0)) else { continue }; if self.reaches(ends[i], ends[j], hue) { pairs.push((((a.cx2() - b.cx2()) as i64).pow(2) + ((a.cy2() - b.cy2()) as i64).pow(2), j, i)); } } }
            pairs.sort();
            for (_, i, j) in pairs {
                if group[i] == group[j] { continue; }
                let (a, b) = (group[i], group[j]); for g in &mut group { if *g == a { *g = b; } }
                let at = |g: &Game, s: (u32, u8)| { let o = g.s.world.get(s.0).unwrap(); (o.x, o.y, s.1) };
                let (a, b) = (at(self, ends[i]), at(self, ends[j]));
                self.set_wire(a, b, hue, true);
            }
        }
    }
    /// All ends that wires of one color join to this one without passing through `not`.
    fn reached(&self, from: (u32, u8), hue: Hue, not: u32) -> Vec<(u32, u8)> {
        let mut seen = std::collections::BTreeSet::from([from]);
        let mut todo = vec![from];
        while let Some((i, t)) = todo.pop() {
            let Some(e) = self.s.world.get(i) else { continue };
            let next = e.cables.iter().filter(|c| c.hue == hue && c.from == t).map(|c| (c.to, c.into)).chain(e.wires.iter().filter(|_| hue == Hue::Copper).map(|w| (*w, 0)));
            for n in next { if n.0 != not && seen.insert(n) { todo.push(n); } }
        }
        seen.into_iter().collect()
    }
}
