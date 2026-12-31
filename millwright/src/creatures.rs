//! How creatures move, find their way, choose what to attack and bite or spit at it; and worms.
use crate::combat::*;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Mode { /** By its nest. */ Rest, /** Going back to it. */ Home, /** Walking to where a group gathers, and waiting there. */ Join, March, /** After one target on its own. */ Hunt, /** Slipping away. */ Gone }
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Target { None, Player, Ent(u32), /** Robots that fight, and those that build. */ Helper(u32), Robot(u32), /** A vehicle nobody sits in. */ Car(u32), /** A locomotive or wagon that ran into them. */ Coach(u32) }
#[derive(Clone, Serialize, Deserialize)]
pub struct Unit {
    pub id: u32, pub kind: u8, pub x: i32, pub y: i32, pub health: i64, pub face: u8, pub nest: u32, pub group: u32, pub mode: Mode, pub target: Target,
    /// Its own way to where it is going, while not following the group's.
    pub path: Vec<(i16, i16)>, pub step: u32, pub cool: i32, pub stuck: u16, pub walking: bool,
    /// Ticks before it looks for a way again after finding none.
    pub patience: u16,
    /// Ticks before it checks again whether the way straight ahead is open, and whether it was.
    /// On fire until this tick, and how hot in percent.
    #[serde(default)] pub burning: (u64, i64),
    /// Slowed to so many percent, and stunned, until a tick.
    #[serde(default)] pub slowed: (u64, u8), #[serde(default)] pub stunned: u64,
    #[serde(default)] pub look: u8, #[serde(default)] pub straight: bool,
}

/// Working space for finding ways, kept between searches so that each one touches only what it visits.
#[derive(Default)]
pub struct Search { cost: Vec<u32>, from: Vec<u8>, stamp: Vec<u32>, now: u32 }

const STEPS: [(i32, i32); 8] = [(0, -1), (1, 0), (0, 1), (-1, 0), (1, -1), (1, 1), (-1, 1), (-1, -1)];
/// Which of 16 ways (dx, dy) points: 0 is east, going clockwise on the screen.
pub fn way16(dx: i32, dy: i32) -> u8 {
    let (a, b) = (dx.abs() as i64 * 1000, dy.abs() as i64);
    let k = [199, 668, 1497, 5027].iter().filter(|t| b * 1_000_000 > a * **t).count() as i32;
    (match (dx >= 0, dy >= 0) { (true, true) => k, (false, true) => 8 - k, (false, false) => 8 + k, (true, false) => (16 - k) % 16 }) as u8
}
/// The same in 8, with 0 for north.
pub fn way8(dx: i32, dy: i32) -> u8 { ((way16(dx, dy) + 1) / 2 + 2) % 8 }
/// Distance from a point to a box given in tiles.
pub fn gap(x: i32, y: i32, r: (i32, i32, i32, i32)) -> i32 {
    let dx = (x - x.clamp(r.0 * T, (r.0 + r.2) * T)) as i64; let dy = (y - y.clamp(r.1 * T, (r.1 + r.3) * T)) as i64;
    isqrt(dx * dx + dy * dy) as i32
}

impl Game {
    /// What walking over a tile costs a creature beyond the distance; None if it never can.
    fn toll(&self, x: i32, y: i32) -> Option<u32> {
        if x < 1 || y < 1 || x >= SIZE - 1 || y >= SIZE - 1 || self.s.world.is_water(x, y) { return None; }
        if !self.yard.bulk.is_empty() && self.yard.bulk.contains_key(&(x, y)) { return Some(250); }
        let Some(e) = self.s.world.at(x, y) else { return Some(0) };
        match self.p.ents[e.p as usize].kind {
            Kind::Nest | Kind::Worm | Kind::Cliff => None,
            Kind::Belt | Kind::Underground | Kind::Splitter | Kind::HeatPipe | Kind::Mine => Some(0), Kind::Gate if !self.blocks(e) => Some(0),
            // Going around is better than chewing through, up to about this many tenths of a tile.
            Kind::Tree | Kind::Rock => Some(400), _ => Some(250),
        }
    }
    /// The cheapest way from a tile to beside a box, or None. Ties are broken the same way every time.
    pub fn route(&mut self, from: (i32, i32), to: (i32, i32, i32, i32), limit: usize) -> Option<Vec<(i16, i16)>> {
        let mut s = std::mem::take(&mut self.search);
        let n = (SIZE * SIZE) as usize;
        if s.cost.len() != n { s = Search { cost: vec![0; n], from: vec![0; n], stamp: vec![0; n], now: 0 }; }
        s.now += 1;
        let r = self.route_in(&mut s, from, to, limit);
        self.search = s;
        r
    }
    fn route_in(&self, s: &mut Search, from: (i32, i32), to: (i32, i32, i32, i32), limit: usize) -> Option<Vec<(i16, i16)>> {
        let away = |x: i32, y: i32| ((x - x.clamp(to.0, to.0 + to.2 - 1)).abs(), (y - y.clamp(to.1, to.1 + to.3 - 1)).abs());
        let guess = |x: i32, y: i32| { let (a, b) = away(x, y); (a.max(b) * 10 + a.min(b) * 4) as u32 };
        let start = World::ix(from.0, from.1)?;
        s.stamp[start] = s.now; s.cost[start] = 0; s.from[start] = 8;
        let mut open = BinaryHeap::from([Reverse((guess(from.0, from.1), start as u32))]);
        let mut seen = 0;
        while let Some(Reverse((f, i))) = open.pop() {
            let (x, y) = (i as i32 % SIZE, i as i32 / SIZE);
            let c = s.cost[i as usize];
            if f > c + guess(x, y) { continue; }
            let (a, b) = away(x, y);
            if a.max(b) <= 1 {
                let mut path = vec![(x as i16, y as i16)];
                let (mut x, mut y) = (x, y);
                loop { let d = s.from[(y * SIZE + x) as usize]; if d == 8 { break; } x -= STEPS[d as usize].0; y -= STEPS[d as usize].1; path.push((x as i16, y as i16)); }
                path.reverse();
                return Some(path);
            }
            seen += 1;
            if seen > limit { return None; }
            for (d, (dx, dy)) in STEPS.iter().enumerate() {
                let (nx, ny) = (x + dx, y + dy);
                let Some(toll) = self.toll(nx, ny) else { continue };
                // No squeezing diagonally past a corner.
                if d >= 4 && (self.toll(x + dx, y) != Some(0) || self.toll(x, y + dy) != Some(0)) { continue; }
                let k = c + toll + if d < 4 { 10 } else { 14 };
                let j = (ny * SIZE + nx) as usize;
                if s.stamp[j] != s.now || k < s.cost[j] { s.stamp[j] = s.now; s.cost[j] = k; s.from[j] = d as u8; open.push(Reverse((k + guess(nx, ny), j as u32))); }
            }
        }
        None
    }

    /// Everything of the player's that fights or draws creatures: turrets first, then mines not yet buried. They leave radars alone.
    fn military(&self) -> Vec<(u32, (i32, i32, i32, i32))> { self.guns.1.iter().chain(self.arms.mines.iter().filter(|i| self.s.world.get(**i).map_or(false, |e| !self.armed(e)))).filter_map(|i| self.s.world.get(*i)).map(|e| (e.id, (e.x, e.y, e.w, e.h))).collect() }

    pub fn creatures_tick(&mut self) {
        if self.s.combat.units.is_empty() { return; }
        let p = self.p.clone();
        let t = self.s.world.tick;
        let military = self.military();
        let mut units = std::mem::take(&mut self.s.combat.units);
        let (px, py) = (self.s.player.x, self.s.player.y);
        let alive = self.s.player.down.is_none();
        let riding = self.s.garage.riding.is_some() || self.riding();
        let sight = p.combat.groups.vision * T;
        for u in units.iter_mut() {
            let q = &p.combat.units[u.kind as usize];
            if u.health < q.health && t % 6 == 0 { u.health = (u.health + q.regen / 10).min(q.health); }
            if u.cool > 0 { u.cool -= 1; }
            if u.patience > 0 { u.patience -= 1; }
            u.walking = false;
            // Belts carry them along.
            if let Some(e) = self.s.world.at(u.x.div_euclid(T), u.y.div_euclid(T)) { let q = &p.ents[e.p as usize]; if q.kind == Kind::Belt { let (nx, ny) = (u.x + DX[e.dir as usize] * q.speed, u.y + DY[e.dir as usize] * q.speed); if !self.solid(nx, ny) { u.x = nx; u.y = ny; } } }
            if t < u.stunned { continue; }
            let speed = if t < u.slowed.0 { (q.speed * u.slowed.1 as i32 / 100).max(1) } else { q.speed };
            let from_player = { let (dx, dy) = ((u.x - px) as i64, (u.y - py) as i64); (isqrt(dx * dx + dy * dy) as i32 - if riding { T } else { 0 }).max(0) };
            // Look about for the player and anything that shoots.
            if !p.combat.peace && (t + u.id as u64) % 16 == 0 && u.patience == 0 && matches!(u.mode, Mode::Rest | Mode::Home | Mode::March | Mode::Hunt) {
                let armed = |k: Target| match k { Target::Player | Target::Helper(_) | Target::Robot(_) | Target::Car(_) | Target::Coach(_) => true, Target::Ent(i) => military.iter().any(|m| m.0 == i), Target::None => false };
                if !(u.mode == Mode::Hunt && armed(u.target)) {
                    let mut best = if alive && from_player < sight { Some((from_player, Target::Player)) } else { None };
                    for (id, r) in &military { let d = gap(u.x, u.y, *r); if d < sight && best.map_or(true, |b| d < b.0) { best = Some((d, Target::Ent(*id))); } }
                    for c in self.s.garage.cars.iter().filter(|c| self.s.garage.riding != Some(c.id)) { let d = self.car_gap(c, u.x, u.y); if d < sight && best.map_or(true, |b| d < b.0) { best = Some((d, Target::Car(c.id))); } }
                    for h in &self.s.combat.helpers { let d = crate::ordnance::dist((u.x, u.y), (h.x, h.y)) as i32; if d < sight && best.map_or(true, |b| d < b.0) { best = Some((d, Target::Helper(h.id))); } }
                    // Robots at work draw nobody, but those already fighting go for them too.
                    if u.mode == Mode::Hunt { for r in self.s.robots.list.iter().chain(&self.s.garage.squad).filter(|r| p.items[r.item as usize].robot.map_or(false, |q| q.builds)) { let d = crate::ordnance::dist((u.x, u.y), (r.x / 256, r.y / 256)) as i32; if d < 12 * T && best.map_or(true, |b| d < b.0) { best = Some((d, Target::Robot(r.id))); } } }
                    if let Some(b) = best { u.target = b.1; u.mode = Mode::Hunt; u.path.clear(); u.step = 0; }
                }
            }
            match u.mode {
                Mode::Rest => {
                    // One with no nest of its own goes to the nearest, or slips away unseen if there is no getting there.
                    if u.nest == 0 {
                        if (t + u.id as u64) % 300 != 0 { continue; }
                        let near = self.s.combat.nests.iter().filter_map(|i| self.s.world.get(*i)).map(|e| (gap(u.x, u.y, (e.x, e.y, e.w, e.h)), e.id)).min();
                        match near { Some((_, id)) => { u.nest = id; u.mode = Mode::Home; u.path.clear(); u.step = 0; u.patience = 0; } None => {} }
                        continue;
                    }
                    // Shuffle about a little, so a nest looks alive.
                    if from_player < 60 * T && hash(self.s.world.seed ^ 3, (t / 90) as i32, u.id as i32) % 6 == 0 {
                        let k = hash(self.s.world.seed ^ 4, (t / 90) as i32, u.id as i32) % 8; let (dx, dy) = STEPS[k as usize];
                        let home = self.s.world.get(u.nest).map_or(true, |n| gap(u.x + dx * T, u.y + dy * T, (n.x, n.y, n.w, n.h)) < 9 * T);
                        if home { self.walk(u, u.x + dx * T, u.y + dy * T, speed / 3); }
                    }
                }
                Mode::Home => {
                    let Some(n) = self.s.world.get(u.nest).filter(|n| p.combat.nest_of[n.p as usize].is_some()) else { u.mode = Mode::Rest; u.nest = 0; continue };
                    let r = (n.x, n.y, n.w, n.h);
                    if gap(u.x, u.y, r) < 5 * T { u.mode = Mode::Rest; u.path.clear(); continue; }
                    // A long way home is worked out in full; it is rare, and most never get to go home.
                    if u.path.is_empty() && u.patience == 0 && !u.straight { if let Some(w) = self.route((u.x.div_euclid(T), u.y.div_euclid(T)), r, 60_000) { u.path = w; u.step = 0; } }
                    if !self.approach(u, r, speed) && u.path.is_empty() { if from_player > 40 * T || !alive { u.mode = Mode::Gone; } else { u.patience = 600; } }
                }
                Mode::Join => {
                    let Some(g) = self.s.combat.groups.iter().find(|g| g.id == u.group) else { u.group = 0; u.mode = Mode::Home; continue };
                    let r = (g.x, g.y, 1, 1);
                    if gap(u.x, u.y, r) > 3 * T && !self.approach(u, r, speed) {
                        // Too far around for a quick look: work it out in full, once, or stay at home.
                        match self.route((u.x.div_euclid(T), u.y.div_euclid(T)), r, 60_000) { Some(w) => { u.path = w; u.step = 0; } None => { u.group = 0; u.mode = Mode::Home; } }
                    }
                }
                Mode::March => {
                    let Some(gi) = self.s.combat.groups.iter().position(|g| g.id == u.group) else { u.mode = Mode::Rest; continue };
                    let g = &self.s.combat.groups[gi];
                    let Some(&(wx, wy)) = g.path.get(u.step as usize) else {
                        if g.settle { continue; }
                        // Arrived: on to the nearest thing that smokes.
                        u.target = self.nearest_ours(u.x, u.y).map_or(Target::None, Target::Ent);
                        if u.target == Target::None { u.mode = Mode::Rest; u.nest = 0; u.group = 0; } else { u.mode = Mode::Hunt; u.path.clear(); u.step = 0; }
                        continue;
                    };
                    // The way has closed since it was found, by a new nest say: give up and go home.
                    // Shuffling to and fro before it never counts as stuck, so one far behind its time gives up too.
                    let late = !g.settle && self.s.world.tick > g.leave + self.p.combat.groups.late * 2 + 4 * g.path.len() as u64 * T as u64 / speed.max(1) as u64;
                    if u.stuck > 600 || late { u.stuck = 0; u.group = 0; u.mode = Mode::Home; u.path.clear(); u.step = 0; continue; }
                    let ahead = u.step > g.rear + 14;
                    let (gx, gy) = (wx as i32 * T + T / 2, wy as i32 * T + T / 2);
                    if (u.x - gx).abs().max((u.y - gy).abs()) < T * 3 / 4 { u.step += 1; }
                    self.press_on(u, wx as i32, wy as i32, if ahead { speed * 6 / 10 } else { speed });
                }
                Mode::Gone => {}
                Mode::Hunt => {
                    let (r, far) = match u.target {
                        Target::Player if alive => ((px, py), from_player), Target::Ent(id) => match self.s.world.get(id) { Some(e) if self.is_ours(e) => ((0, 0), gap(u.x, u.y, (e.x, e.y, e.w, e.h))), _ => { self.lose(u); continue; } },
                        Target::Car(id) => match self.car(id) { Some(c) => (c.at(), self.car_gap(c, u.x, u.y)), None => { self.lose(u); continue; } },
                        Target::Coach(id) => match self.spot_of(id) { Some(s) => ((s.x, s.y), self.coach_dist(s, u.x, u.y)), None => { self.lose(u); continue; } },
                        k @ (Target::Helper(_) | Target::Robot(_)) => match self.flier(k) { Some(a) => (a, crate::ordnance::dist(a, (u.x, u.y)) as i32), None => { self.lose(u); continue; } },
                        _ => { self.lose(u); continue; }
                    };
                    let reach = q.range_x100 * T / 100 + 51;
                    if u.group == 0 && u.nest != 0 && far > 2 * sight { self.lose(u); continue; }
                    if far <= reach { self.strike(u, u.target); if !matches!(u.target, Target::Ent(_)) { u.face = way8(r.0 - u.x, r.1 - u.y); } continue; }
                    let b = match u.target { Target::Ent(id) => { let e = self.s.world.get(id).unwrap(); (e.x, e.y, e.w, e.h) } _ => (r.0.div_euclid(T), r.1.div_euclid(T), 1, 1) };
                    if !self.approach(u, b, speed) && u.path.is_empty() && u.patience == 0 { u.patience = 180; self.lose(u); }
                }
            }
        }
        // Keep them from standing inside one another.
        if t % 2 == 0 {
            let mut order: Vec<(i32, i32, usize)> = units.iter().enumerate().filter(|(_, u)| u.mode != Mode::Rest || (u.x - px).abs().max((u.y - py).abs()) < 60 * T).map(|(i, u)| (u.y / T, u.x, i)).collect();
            order.sort_unstable();
            for a in 0..order.len() {
                let i = order[a].2;
                for b in a + 1..(a + 12).min(order.len()) {
                    let j = order[b].2;
                    let (dx, dy) = (units[j].x - units[i].x, units[j].y - units[i].y);
                    let room = (p.combat.units[units[i].kind as usize].scale + p.combat.units[units[j].kind as usize].scale) * T / 320;
                    if dx.abs() >= room || dy.abs() >= room { continue; }
                    let push = 9;
                    let (sx, sy) = (if dx > 0 || (dx == 0 && i < j) { push } else { -push }, if dy > 0 || (dy == 0 && i < j) { push } else { -push });
                    for (k, s) in [(i, -1), (j, 1)] { let (nx, ny) = (units[k].x + sx * s, units[k].y + sy * s); if !self.solid(nx, ny) { units[k].x = nx; units[k].y = ny; } }
                }
            }
        }
        // Anything hatched meanwhile goes after the rest, so ids stay in order.
        units.retain(|u| u.mode != Mode::Gone);
        units.append(&mut self.s.combat.units);
        self.s.combat.units = units;
        self.bury();
    }
    /// Take the dead away.
    pub fn bury(&mut self) {
        let t = self.s.world.tick;
        let dead: Vec<(i32, i32, u8, u8)> = self.s.combat.units.iter().filter(|u| u.health <= 0).map(|u| (u.x, u.y, u.kind, u.face)).collect();
        if dead.is_empty() { return; }
        self.s.combat.units.retain(|u| u.health > 0);
        for (x, y, k, f) in dead { *self.s.combat.kills.entry(self.p.combat.units[k as usize].id.clone()).or_insert(0) += 1; self.s.combat.lie(x, y, t, Show::Body { unit: k, face: f }); }
    }

    /// Its target is gone: go on with the march, look for the next thing to break, or go home.
    fn lose(&mut self, u: &mut Unit) {
        u.target = Target::None; u.path.clear(); u.step = 0;
        if let Some(g) = self.s.combat.groups.iter().find(|g| g.id == u.group) {
            // Back onto the group's way at its nearest point, unless that is the end.
            let near = g.path.iter().enumerate().min_by_key(|(_, w)| (w.0 as i32 - u.x / T).pow(2) + (w.1 as i32 - u.y / T).pow(2)).map_or(0, |x| x.0);
            if near + 3 < g.path.len() || g.settle { u.mode = Mode::March; u.step = near as u32; return; }
            if let Some(id) = self.nearest_ours(u.x, u.y) { u.target = Target::Ent(id); u.mode = Mode::Hunt; return; }
            u.group = 0; u.nest = 0; u.mode = Mode::Rest;
        } else { u.group = 0; u.mode = Mode::Home; }
    }
    /// The nearest machine of a kind that pollutes, within 60 tiles. Poles, belts, chests and the like are only broken when they stand in the way.
    fn nearest_ours(&self, x: i32, y: i32) -> Option<u32> {
        let (tx, ty) = (x / T, y / T);
        self.s.world.iter().filter(|e| self.p.combat.smoke[e.p as usize] > 0 && (e.x - tx).abs() < 60 && (e.y - ty).abs() < 60).min_by_key(|e| (gap(x, y, (e.x, e.y, e.w, e.h)), e.id)).map(|e| e.id)
    }

    /// Head for a box: straight if nothing is in between, otherwise by a way found for the purpose. False when there is none.
    fn approach(&mut self, u: &mut Unit, r: (i32, i32, i32, i32), speed: i32) -> bool {
        let (gx, gy) = (u.x.clamp(r.0 * T + T / 2, (r.0 + r.2) * T - T / 2), u.y.clamp(r.1 * T + T / 2, (r.1 + r.3) * T - T / 2));
        if u.look == 0 || u.stuck > 0 { u.look = 8; u.straight = self.open_line(u.x, u.y, gx, gy, r); } else { u.look -= 1; }
        if u.straight { u.path.clear(); u.step = 0; self.walk(u, gx, gy, speed); return true; }
        // A way goes stale when what it leads to has moved.
        let stale = u.path.last().map_or(true, |l| { let (lx, ly) = (l.0 as i32, l.1 as i32); (lx - lx.clamp(r.0 - 1, r.0 + r.2)).abs().max((ly - ly.clamp(r.1 - 1, r.1 + r.3)).abs()) > 2 });
        if stale || u.step as usize >= u.path.len() || u.stuck > 90 {
            if u.patience > 0 { return true; }
            u.stuck = 0; u.step = 0; u.patience = 30;
            match self.route((u.x.div_euclid(T), u.y.div_euclid(T)), r, 9000) { Some(w) => u.path = w, None => { u.path.clear(); u.patience = 0; return false; } }
        }
        let (wx, wy) = u.path[u.step as usize];
        if (u.x - wx as i32 * T - T / 2).abs().max((u.y - wy as i32 * T - T / 2).abs()) < T * 5 / 8 { u.step += 1; if u.step as usize >= u.path.len() { self.walk(u, gx, gy, speed); return true; } }
        self.press_on(u, wx as i32, wy as i32, speed);
        true
    }
    /// Walk to a tile, and break what stands on it if it is not open ground.
    fn press_on(&mut self, u: &mut Unit, wx: i32, wy: i32, speed: i32) {
        // The same goes for a train that stands across the way.
        let car = |g: &Game, x: i32, y: i32| if g.yard.bulk.is_empty() { None } else { g.yard.bulk.get(&(x, y)).copied() };
        if let Some(i) = car(self, wx, wy) { if self.spot_of(i).map_or(false, |s| self.coach_dist(s, u.x, u.y) <= T * 3 / 4) { self.strike(u, Target::Coach(i)); return; } }
        let e = self.s.world.id_at(wx, wy);
        if e != 0 && self.toll(wx, wy).map_or(false, |t| t > 0) {
            let b = self.s.world.get(e).unwrap();
            if gap(u.x, u.y, (b.x, b.y, b.w, b.h)) <= T * 3 / 4 { self.strike(u, Target::Ent(e)); return; }
        }
        self.walk(u, wx * T + T / 2, wy * T + T / 2, speed);
        // Held up by something beside the way: break that.
        if u.stuck > 30 {
            let near = (-1..=1).flat_map(|b| (-1..=1).map(move |a| (a, b))).map(|(a, b)| self.s.world.id_at(u.x.div_euclid(T) + a, u.y.div_euclid(T) + b)).find(|i| self.s.world.get(*i).map_or(false, |o| self.toll(o.x, o.y).map_or(false, |t| t > 0)));
            if let Some(i) = near { self.strike(u, Target::Ent(i)); }
            else if let Some(i) = (-1..=1).flat_map(|b| (-1..=1).map(move |a| (a, b))).find_map(|(a, b)| car(self, u.x.div_euclid(T) + a, u.y.div_euclid(T) + b)) { self.strike(u, Target::Coach(i)); }
        }
    }
    fn walk(&mut self, u: &mut Unit, gx: i32, gy: i32, speed: i32) {
        let (dx, dy) = (gx - u.x, gy - u.y);
        let d = isqrt(dx as i64 * dx as i64 + dy as i64 * dy as i64) as i32;
        if d == 0 { return; }
        let (sx, sy) = if d <= speed { (dx, dy) } else { (dx * speed / d, dy * speed / d) };
        u.face = way8(dx, dy); u.walking = true;
        let inside = self.solid(u.x, u.y);
        for (a, b) in [(sx, sy), (sx, 0), (0, sy)] { if (a != 0 || b != 0) && (inside || !self.solid(u.x + a, u.y + b)) { u.x += a; u.y += b; u.stuck = if a == sx && b == sy { 0 } else { u.stuck.saturating_add(1) }; return; } }
        u.stuck = u.stuck.saturating_add(2);
    }
    /// Is every tile between two points free to walk, apart from the goal's own?
    fn open_line(&self, x0: i32, y0: i32, x1: i32, y1: i32, r: (i32, i32, i32, i32)) -> bool {
        let n = ((x1 - x0).abs().max((y1 - y0).abs()) / (T / 2)).max(1);
        if n > 60 { return false; }
        (1..=n).all(|i| {
            let (x, y) = (x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n);
            [(-50, -50), (50, -50), (-50, 50), (50, 50)].iter().all(|(a, b)| { let (tx, ty) = ((x + a).div_euclid(T), (y + b).div_euclid(T)); (tx >= r.0 && ty >= r.1 && tx < r.0 + r.2 && ty < r.1 + r.3) || self.toll(tx, ty) == Some(0) })
        })
    }

    /// Where a flying robot is.
    fn flier(&self, k: Target) -> Option<(i32, i32)> { match k { Target::Helper(id) => self.helper(id).map(|h| (h.x, h.y)), Target::Robot(id) => self.s.robots.list.iter().chain(&self.s.garage.squad).find(|r| r.id == id).map(|r| (r.x / 256, r.y / 256)), Target::Car(id) => self.car(id).map(|c| c.at()), Target::Coach(id) => self.spot_of(id).map(|s| (s.x, s.y)), _ => None } }
    fn hurt_flier(&mut self, k: Target, harm: Harm, d: i64) {
        let p = self.p.clone();
        match k { Target::Helper(id) => if let Some(h) = self.s.combat.helpers.iter_mut().find(|h| h.id == id) { h.health -= p.combat.helpers[h.kind as usize].resist.apply(harm, d); }, Target::Robot(id) => self.hurt_robot(id, harm, d), Target::Car(id) => self.hurt_car(id, harm, d), Target::Coach(id) => self.hurt_coach(id, harm, d), _ => {} }
    }
    fn strike(&mut self, u: &mut Unit, at: Target) {
        let (x, y) = match at { Target::Player => (self.s.player.x, self.s.player.y), Target::Ent(id) => match self.s.world.get(id) { Some(e) => (e.cx2() * T / 2, e.cy2() * T / 2), None => return }, k => match self.flier(k) { Some(a) => a, None => return } };
        u.face = way8(x - u.x, y - u.y);
        u.stuck = 0;
        if u.cool > 0 { return; }
        let q = self.p.combat.units[u.kind as usize].clone();
        u.cool = q.cooldown;
        if q.acid.is_some() { self.spit((u.x, u.y), (x, y), (false, u.kind)); return; }
        let t = self.s.world.tick;
        self.s.combat.show((u.x + x) / 2, (u.y + y) / 2, t, Show::Bite);
        match at { Target::Player => self.hurt_player(Harm::Physical, q.damage), Target::Ent(id) => self.hurt_entity(id, Harm::Physical, q.damage), k => self.hurt_flier(k, Harm::Physical, q.damage) }
    }
    /// Acid flies at a fixed pace, aimed at where the player will be if they keep walking the way they are.
    fn spit(&mut self, from: (i32, i32), to: (i32, i32), by: (bool, u8)) {
        let t = self.s.world.tick;
        let d = isqrt(((to.0 - from.0) as i64).pow(2) + ((to.1 - from.1) as i64).pow(2));
        let fly = (d / 90 + 12) as u64;
        let pl = &self.s.player;
        let mut to = to;
        if (pl.x, pl.y) == to && pl.walking { let v = pl.speed; to = (to.0 + v.0 * fly as i32, to.1 + v.1 * fly as i32); }
        self.s.combat.shots.push(Shot { from, to, start: t, land: t + fly, by: Some(by), fuel: 0, what: None, pct: 100, foe: None, dry: false });
    }

    pub fn worms_tick(&mut self) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let (px, py) = (self.s.player.x, self.s.player.y);
        for id in self.s.combat.worms.clone() {
            let Some(e) = self.s.world.get_mut(id) else { continue };
            if e.prog > 0 { e.prog -= 1; if e.prog > 0 { continue; } } else if (t + id as u64) % 10 != 0 { continue; }
            let Some(e) = self.s.world.get(id) else { continue };
            let (x, y) = (e.cx2() * T / 2, e.cy2() * T / 2);
            // `prog` counts down to the next spit, `phase` is the way it faces.
            let Some(k) = p.combat.worm_of[e.p as usize] else { continue };
            // At peace a worm only answers whoever hurt it.
            if p.combat.peace && !self.s.world.hurt.contains_key(&id) || p.combat.quiet { continue; }
            let q = &p.combat.worms[k];
            let reach = q.range_x100 * T / 100;
            let mut best = None;
            if self.s.player.down.is_none() { let d = isqrt(((x - px) as i64).pow(2) + ((y - py) as i64).pow(2)) as i32; if d < reach { best = Some((d, (px, py))); } }
            for i in &self.guns.1 { if let Some(o) = self.s.world.get(*i) { let d = gap(x, y, (o.x, o.y, o.w, o.h)); if d < reach && best.map_or(true, |b| d < b.0) { best = Some((d, (o.cx2() * T / 2, o.cy2() * T / 2))); } } }
            for c in self.s.garage.cars.iter().filter(|c| self.s.garage.riding != Some(c.id)) { let d = self.car_gap(c, x, y); if d < reach && best.map_or(true, |b| d < b.0) { best = Some((d, c.at())); } }
            // Robots thrown to draw their fire do.
            for h in &self.s.combat.helpers { let d = crate::ordnance::dist((x, y), (h.x, h.y)) as i32; let lure = !p.combat.helpers[h.kind as usize].follows; if d < reach && best.map_or(true, |b| if lure { d - reach < b.0 } else { d < b.0 }) { best = Some((if lure { d - reach } else { d }, (h.x, h.y))); } }
            if let Some((_, to)) = best {
                self.spit((x, y - T), to, (true, k as u8));
                let e = self.s.world.get_mut(id).unwrap(); e.prog = q.cooldown as i64; e.phase = way8(to.0 - x, to.1 - y) as i32;
            }
        }
    }

    /// Something near a nest was hurt: everyone at home within 50 tiles goes for the player if they are about, otherwise for the nearest turret.
    pub fn call_help(&mut self, x: i32, y: i32) {
        if self.arms.hush { return; }
        let near = |a: i32, b: i32, d: i32| (a - x).abs().max((b - y).abs()) < d;
        let (px, py) = self.s.player.tile();
        let target = if self.s.player.down.is_none() && near(px, py, 50) { Target::Player } else { match self.military().into_iter().filter(|m| near(m.1 .0, m.1 .1, 40)).min_by_key(|m| (gap(x * T, y * T, m.1), m.0)) { Some(m) => Target::Ent(m.0), None => return } };
        for u in self.s.combat.units.iter_mut() { if matches!(u.mode, Mode::Rest | Mode::Home) && near(u.x / T, u.y / T, if self.p.combat.peace { 12 } else { 50 }) && u.patience == 0 { u.mode = Mode::Hunt; u.target = target; u.path.clear(); u.step = 0; } }
    }
}
