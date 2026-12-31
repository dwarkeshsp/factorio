//! The big gun, on a turret or a wagon: it finds nests and worms far away by itself, or fires where the remote says.
use crate::combat::*;
use crate::creatures::*;
use crate::ordnance::dist;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// A spot marked with the remote, and whether a gun has taken it.
#[derive(Clone, Serialize, Deserialize)]
pub struct Flare { pub id: u32, pub x: i32, pub y: i32, pub until: u64, pub taken: bool }
/// The moving part of one gun: which way it points in 64ths of a turn from east, the wait until it can fire, and its target.
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct Barrel { pub phase: i32, pub wait: i64, pub at: Option<(i32, i32)>, pub flare: u32 }

/// How far a shell flies in a tick, in 1/256 tiles.
const PACE: i64 = 256;

/// Which of 64 ways (dx, dy) points: 0 is east, going clockwise on the screen.
pub fn way64(dx: i32, dy: i32) -> i32 {
    let (a, b) = (dx.abs() as i64, dy.abs() as i64);
    // Within an eighth of a turn the slope is near enough a straight line in the angle.
    let k = if a >= b { b * 8 / a.max(1) } else { 16 - a * 8 / b } as i32;
    (match (dx >= 0, dy >= 0) { (true, true) => k, (false, true) => 32 - k, (false, false) => 32 + k, (true, false) => 64 - k }) % 64
}

impl Game {
    /// How far artillery reaches, in tiles: by itself, and where it is told to.
    pub fn artillery_range(&self) -> (i32, i32) { let r = self.p.combat.artillery; let k = 100 + self.bonus_of("artillery_range_pct") as i32; (r.range * k / 100, r.far * k / 100) }
    pub fn has_artillery(&self) -> bool { self.p.combat.shell_item.is_some() && self.p.techs.iter().position(|t| t.id == "artillery").map_or(false, |t| self.s.research.done[t]) }
    /// Mark a spot for the guns. False if none that is loaded can reach it.
    pub fn call_fire(&mut self, x: i32, y: i32) -> bool {
        if self.guns_for(x, y) == 0 { let guns = self.big_guns(); let near = (self.p.combat.artillery.near * T) as i64;
            self.say(if guns.is_empty() { "No artillery has a shell loaded" } else if guns.iter().any(|g| dist(*g, (x, y)) < near) { "Too close to the artillery to hit" } else { "Too far away for the artillery" }.to_string()); return false; }
        let t = self.s.world.tick;
        let c = &mut self.s.combat;
        c.last_id += 1;
        c.flares.push(Flare { id: c.last_id, x, y, until: t + self.p.combat.artillery.flare, taken: false });
        true
    }
    /// How many loaded artillery turrets could hit a spot.
    pub fn guns_for(&self, x: i32, y: i32) -> usize {
        let far = (self.artillery_range().1 * T) as i64; let near = (self.p.combat.artillery.near * T) as i64;
        self.big_guns().iter().filter(|g| { let d = dist(**g, (x, y)); d <= far && d >= near }).count()
    }
    /// Where the loaded guns stand. Those on wagons belong here too.
    pub fn big_guns(&self) -> Vec<(i32, i32)> { self.arms.big.iter().filter_map(|i| self.s.world.get(*i)).filter(|e| e.slots[0].n > 0).map(|e| (e.cx2() * T / 2, e.cy2() * T / 2)).chain(self.wagon_guns()).collect() }

    pub fn artillery_tick(&mut self) {
        let t = self.s.world.tick;
        if !self.s.combat.flares.is_empty() { self.s.combat.flares.retain(|f| t < f.until); }
        // Shells in the air uncover the map below them.
        if t % 8 == 0 {
            let shell = self.p.combat.shell_item;
            for s in self.s.combat.shots.iter().filter(|s| s.what.is_some() && s.what == shell).map(|s| { let k = (t - s.start) as i64; let n = (s.land - s.start).max(1) as i64; (s.from.0 as i64 + (s.to.0 - s.from.0) as i64 * k / n, s.from.1 as i64 + (s.to.1 - s.from.1) as i64 * k / n) }).collect::<Vec<_>>() {
                self.s.world.chart_one((s.0 as i32).div_euclid(32 * T), (s.1 as i32).div_euclid(32 * T));
            }
        }
        // A turret keeps its barrel in `phase`, `prog` and `cursor`; `setup.auto` stops it from finding targets
        // by itself.
        for id in self.arms.big.clone() {
            if self.s.player.plans.decon.contains_key(&id) { self.s.world.get_mut(id).unwrap().status = Status::Marked; continue; }
            if self.off(id) { self.s.world.get_mut(id).unwrap().status = Status::Disabled; continue; }
            let Some(e) = self.s.world.get(id) else { continue };
            let from = (e.cx2() * T / 2, e.cy2() * T / 2);
            let (loaded, by_itself) = (e.slots[0].n > 0, !e.setup.auto);
            let mut b = self.arms_of(id);
            let shot = self.artillery(from, &mut b, loaded, by_itself);
            let e = self.s.world.get_mut(id).unwrap();
            if shot { e.slots[0].n -= 1; }
            e.phase = b.phase; e.prog = b.wait;
            e.status = if !loaded { Status::NoAmmo } else if b.at.is_some() { Status::Working } else { Status::Idle };
            self.s.combat.barrels.insert(id, b);
        }
        if t % 600 == 0 { let w = &self.s.world; self.s.combat.barrels.retain(|i, _| w.get(*i).is_some()); }
    }
    fn arms_of(&self, id: u32) -> Barrel { self.s.combat.barrels.get(&id).cloned().unwrap_or_default() }

    /// One tick of a gun that stands at `from`. True when it has fired, which uses up a shell. A wagon calls this too.
    pub fn artillery(&mut self, from: (i32, i32), b: &mut Barrel, loaded: bool, by_itself: bool) -> bool {
        let t = self.s.world.tick;
        let r = self.p.combat.artillery;
        let (range, far) = self.artillery_range();
        if b.wait > 0 { b.wait -= r.per_second * (100 + self.power(Fits::Artillery).1) / 100; }
        if !loaded { self.let_go(b); return false; }
        // What it was turning to may have gone.
        if b.flare != 0 && !self.s.combat.flares.iter().any(|f| f.id == b.flare) { b.at = None; b.flare = 0; }
        if b.at.is_none() && t % 10 == from.0 as u64 / T as u64 % 10 {
            let fits = |x: i32, y: i32, most: i32| { let d = dist(from, (x, y)); d >= (r.near * T) as i64 && d <= (most * T) as i64 };
            if let Some(f) = self.s.combat.flares.iter_mut().filter(|f| !f.taken && fits(f.x, f.y, far)).min_by_key(|f| f.id) { f.taken = true; b.at = Some((f.x, f.y)); b.flare = f.id; }
            else if by_itself { b.at = self.far_foe(from, range); }
        }
        let Some(at) = b.at else { return false };
        let turn = (way64(at.0 - from.0, at.1 - from.1) - b.phase).rem_euclid(64);
        if turn != 0 && t % 3 == 0 { b.phase = (b.phase + if turn <= 32 { 1 } else { -1 }).rem_euclid(64); }
        if turn.min(64 - turn) > 1 || b.wait > 0 { return false; }
        let Some(what) = self.p.combat.shell_item else { return false };
        b.wait += 60_000;
        let fly = dist(from, at) / PACE + 20;
        self.s.combat.shots.push(Shot { from, to: at, start: t, land: t + fly as u64, by: None, fuel: 0, what: Some(what), pct: 100 + self.power(Fits::Artillery).0, foe: None, dry: false });
        self.s.combat.show(from.0, from.1, t, Show::Muzzle { way: b.phase as u8 });
        if b.flare != 0 { let k = b.flare; self.s.combat.flares.retain(|f| f.id != k); }
        b.at = None; b.flare = 0;
        true
    }
    pub fn let_go(&mut self, b: &mut Barrel) { if b.flare != 0 { for f in self.s.combat.flares.iter_mut() { if f.id == b.flare { f.taken = false; } } } b.at = None; b.flare = 0; }
    /// The nearest nest or worm on the map that the shells already in the air will not finish off, with a little to spare.
    fn far_foe(&self, from: (i32, i32), range: i32) -> Option<(i32, i32)> {
        let c = &self.s.combat;
        let shell = self.p.combat.shell_item?;
        let a = self.p.combat.ammo_of[shell as usize]?;
        c.nests.iter().chain(&c.worms).filter_map(|i| self.s.world.get(*i)).filter_map(|e| {
            let at = (e.cx2() * T / 2, e.cy2() * T / 2);
            let d = dist(from, at);
            if d > (range * T) as i64 || d < (self.p.combat.artillery.near * T) as i64 || !self.s.world.is_charted(e.x, e.y) { return None; }
            let armor = &self.p.combat.armor[e.p as usize];
            let coming: i64 = c.shots.iter().filter(|s| s.what == Some(shell) && gap(s.to.0, s.to.1, (e.x, e.y, e.w, e.h)) <= a.radius_x100 * T / 100).map(|s| a.area.pct(s.pct).each().map(|(k, d)| armor.apply(k, d)).sum::<i64>()).sum();
            (coming * 100 < self.health(e) * 105).then_some((d, e.id, at))
        }).min().map(|k| k.2)
    }
    /// Those near where a shell came down set out for the gun it came from.
    pub fn avenge(&mut self, hit: (i32, i32), gun: (i32, i32)) {
        let near: Vec<usize> = self.s.combat.units.iter().enumerate().filter(|(_, u)| u.health > 0 && matches!(u.mode, Mode::Rest | Mode::Home) && dist((u.x, u.y), hit) < 40 * T as i64).map(|x| x.0).collect();
        let Some(first) = near.first().map(|i| (self.s.combat.units[*i].x / T, self.s.combat.units[*i].y / T)) else { return };
        let to = match self.s.world.at(gun.0 / T, gun.1 / T) { Some(e) => (e.x, e.y, e.w, e.h), None => (gun.0 / T, gun.1 / T, 1, 1) };
        let Some(path) = self.route(first, to, 600_000) else { return };
        let t = self.s.world.tick;
        let c = &mut self.s.combat;
        c.last_id += 1;
        let id = c.last_id;
        c.groups.push(Group { id, x: first.0, y: first.1, leave: t, marching: true, settle: false, path, rear: 0, next_settler: 0 });
        c.attacks += 1;
        for i in near { let u = &mut c.units[i]; u.group = id; u.mode = Mode::March; u.step = 0; u.path.clear(); u.target = Target::None; }
    }
}
