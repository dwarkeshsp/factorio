//! What goes off and what is fired: explosions, one shot from any gun, cannon shells on their way, capsules landing, poison,
//! forest fires, land mines and the atomic bomb. Vehicles and trains shoot through the same few functions as the player:
//! `goes_off` for an explosion, `aim_gun` and `shoot` for a gun, `power` for what research adds, `artillery` for the big gun.
use crate::combat::*;
use crate::creatures::*;
use crate::proto::*;
use crate::sim::Game;
use crate::weapons::Foe;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Where a gun is pointed: at something, or only at a spot.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Aim { pub foe: Option<Foe>, pub x: i32, pub y: i32 }

/// A cannon shell on its way: where it is and how far it flies in a tick, in 1/65536 of a tile, and how many tiles it has left.
#[derive(Clone, Serialize, Deserialize)]
pub struct Shell { pub x: i64, pub y: i64, pub vx: i64, pub vy: i64, pub left: i32, pub pierce: i64, pub what: Id, pub pct: i64 }
/// Poison hanging in the air.
#[derive(Clone, Serialize, Deserialize)]
pub struct Cloud { pub x: i32, pub y: i32, pub r: i32, pub start: u64, pub until: u64, pub every: u64, pub harm: Harms2 }
/// `Harms` as a plain list, for saving.
pub type Harms2 = [i64; 8];
/// A tree on fire: how many trees the fire came through to get here.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Blaze { pub since: u64, pub steps: u8 }
#[derive(Clone, Serialize, Deserialize)]
pub struct Nuke { pub x: i32, pub y: i32, pub start: u64, pub pct: i64 }
/// Where one went off, for good.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Scar { pub x: i32, pub y: i32 }

/// Things that need a look every tick, listed again whenever something is built or lost.
#[derive(Default)]
pub struct Arms { pub mines: Vec<u32>, pub gates: Vec<Vec<u32>>, pub big: Vec<u32>, pub radars: Vec<u32>, /** Harm done now angers nobody. */ pub hush: bool }

const NUKE_IN: i32 = 7;
const NUKE_OUT: i32 = 35;
/// A forest fire dies after it has been handed on this many times.
const STEPS: u8 = 100;

pub fn dist(a: (i32, i32), b: (i32, i32)) -> i64 { isqrt(((a.0 - b.0) as i64).pow(2) + ((a.1 - b.1) as i64).pow(2)) }

impl Game {
    /// What research adds to the damage and to the rate of fire of a kind of ammunition, in percent.
    pub fn power(&self, f: Fits) -> (i64, i64) {
        let c = &self.s.combat;
        match f {
            Fits::Bullet => (c.bullet_pct, c.rate_pct), Fits::Shell => (self.bonus_of("shotgun_damage_pct"), self.bonus_of("shotgun_speed_pct")),
            Fits::Rocket => (self.bonus_of("rocket_damage_pct"), self.bonus_of("rocket_speed_pct")), Fits::Cannon => (self.bonus_of("cannon_damage_pct"), self.bonus_of("cannon_speed_pct")),
            Fits::Flame => (c.fire_pct, 0), Fits::Artillery => (0, self.bonus_of("artillery_speed_pct")),
        }
    }
    /// Ticks between two shots of a gun with this ammunition, in thousandths.
    pub fn pause(&self, g: &GunP, ammo: Id) -> i64 {
        let pct = self.p.combat.ammo_of[ammo as usize].map_or(100, |a| a.rate_pct) as i64;
        60_000_000_000 / (g.per_second * (100 + self.power(g.fits).1) * pct / 100).max(1) / 10
    }
    /// How far a gun reaches with this ammunition, in 1/256 tiles.
    pub fn reach_of(&self, g: &GunP, ammo: Option<Id>) -> i32 { g.range * T * ammo.and_then(|i| self.p.combat.ammo_of[i as usize]).map_or(100, |a| a.range_pct) / 100 }

    // ---- explosions ----

    /// An explosion: everything within `r` (1/256 tiles) of a point is hurt, whoever it belongs to, unless `spares` what is the
    /// player's. Trees and rocks count too; cliffs never do.
    pub fn goes_off(&mut self, x: i32, y: i32, r: i32, harm: &Harms, spares: bool) {
        let t = self.s.world.tick;
        self.s.combat.show(x, y, t, Show::Burst { r });
        self.hurt_around(x, y, r, harm, spares);
    }
    /// The same with nothing to see.
    pub fn hurt_around(&mut self, x: i32, y: i32, r: i32, harm: &Harms, spares: bool) {
        let r2 = (r as i64).pow(2);
        let units: Vec<u32> = self.s.combat.units.iter().filter(|u| (u.x - x).abs() <= r && (u.y - y).abs() <= r && ((u.x - x) as i64).pow(2) + ((u.y - y) as i64).pow(2) <= r2).map(|u| u.id).collect();
        for u in units { for (k, d) in harm.each() { self.hurt_foe(Foe::Unit(u), k, d); } }
        for id in self.standing(x, y, r) { if !spares || !self.s.world.get(id).map_or(false, |e| self.is_ours(e)) { for (k, d) in harm.each() { self.hurt_entity(id, k, d); } } }
        if spares { return; }
        self.kill_fish(x, y, r);
        for h in self.s.combat.helpers.iter_mut() { if ((h.x - x) as i64).pow(2) + ((h.y - y) as i64).pow(2) <= r2 { for (k, d) in harm.each() { h.health -= self.p.combat.helpers[h.kind as usize].resist.apply(k, d); } } }
        for (k, d) in harm.each() { self.hurt_there(x, y, r, k, d); }
    }
    /// Everything standing within `r` of a point, in reading order.
    pub fn standing(&self, x: i32, y: i32, r: i32) -> Vec<u32> {
        let (mut v, mut seen) = (vec![], BTreeSet::new());
        for ty in (y - r).div_euclid(T)..=(y + r).div_euclid(T) { for tx in (x - r).div_euclid(T)..=(x + r).div_euclid(T) { if let Some(e) = self.s.world.at(tx, ty) { if gap(x, y, (e.x, e.y, e.w, e.h)) <= r && seen.insert(e.id) { v.push(e.id); } } } }
        v
    }

    // ---- guns ----

    /// Where a gun at `from` points when the trigger is held with the pointer at `to`. Most guns take the enemy nearest the
    /// pointer that is in reach, or with `exact` whatever is under it, even what is the player's own. Shotguns, flamethrowers,
    /// cannons and the atomic bomb go where the pointer is, enemy or not. Err says why nothing can be shot at.
    pub fn aim_gun(&self, from: (i32, i32), g: &GunP, ammo: Id, to: (i32, i32), exact: bool) -> Result<Aim, &'static str> {
        let range = self.reach_of(g, Some(ammo));
        let a = self.p.combat.ammo_of[ammo as usize].unwrap();
        if matches!(g.fits, Fits::Shell | Fits::Flame | Fits::Cannon) || a.nuke {
            let d = dist(from, to).max(1);
            let k = if g.fits == Fits::Cannon || d > range as i64 { range as i64 } else { d };
            let at = |a: i32, b: i32| a + ((b - a) as i64 * k / d) as i32;
            return Ok(Aim { foe: None, x: at(from.0, to.0), y: at(from.1, to.1) });
        }
        let (x, y) = from;
        let foe = if exact {
            // A bullet can also be meant for a fish.
            let fish = self.fish_near(to.0, to.1, T * 3 / 4).filter(|_| g.fits == Fits::Bullet && dist(from, to) <= range as i64 && self.foe_under(to.0, to.1).is_none());
            if fish.is_some() { return Ok(Aim { foe: None, x: to.0, y: to.1 }); }
            let f = self.foe_under(to.0, to.1).or_else(|| Some(self.entity_under(to.0, to.1)).filter(|i| *i != 0).map(Foe::Ent)).ok_or("")?;
            let far = match f { Foe::Ent(id) => { let e = self.s.world.get(id).unwrap(); gap(x, y, (e.x, e.y, e.w, e.h)) as i64 } Foe::Unit(id) => { let u = self.s.combat.unit(id).unwrap(); dist(from, (u.x, u.y)) } };
            if far > range as i64 { return Err("Too far away to shoot"); }
            f
        } else {
            let c = &self.s.combat;
            let r2 = (range as i64).pow(2);
            let near = |fx: i32, fy: i32| ((fx - x) as i64).pow(2) + ((fy - y) as i64).pow(2) <= r2;
            let away = |fx: i32, fy: i32| ((fx - to.0) as i64).pow(2) + ((fy - to.1) as i64).pow(2);
            let a = c.units.iter().filter(|u| u.health > 0 && near(u.x, u.y)).map(|u| (away(u.x, u.y), Foe::Unit(u.id))).min_by_key(|k| k.0);
            let b = c.worms.iter().chain(&c.nests).filter_map(|i| self.s.world.get(*i)).filter(|e| gap(x, y, (e.x, e.y, e.w, e.h)) <= range).map(|e| ((gap(to.0, to.1, (e.x, e.y, e.w, e.h)) as i64).pow(2), Foe::Ent(e.id))).min_by_key(|k| k.0);
            match (a, b) { (Some(a), Some(b)) => if a.0 <= b.0 { a.1 } else { b.1 }, (a, b) => a.or(b).ok_or("")?.1 }
        };
        let (x, y) = self.foe_spot(foe).ok_or("")?;
        Ok(Aim { foe: Some(foe), x, y })
    }
    /// Where something is, whoever it belongs to.
    pub fn foe_spot(&self, f: Foe) -> Option<(i32, i32)> { match f { Foe::Unit(id) => self.s.combat.unit(id).filter(|u| u.health > 0).map(|u| (u.x, u.y)), Foe::Ent(id) => self.s.world.get(id).map(|e| (e.cx2() * T / 2, e.cy2() * T / 2)) } }

    /// One shot from any gun: a bullet, a load of shot, a rocket, a spurt of burning fuel or a cannon shell. Counting
    /// ammunition and the wait until the next shot (`pause`) are up to whoever fires.
    pub fn shoot(&mut self, g: &GunP, ammo: Id, from: (i32, i32), aim: Aim) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let a = p.combat.ammo_of[ammo as usize].unwrap();
        let pct = (100 + self.power(a.fits).0) * g.damage_pct as i64 / 100;
        let (x, y) = from;
        match a.fits {
            Fits::Bullet => {
                self.s.combat.show(x, y - T / 2, t, Show::Tracer { x: aim.x, y: aim.y });
                if let Some(f) = aim.foe { for (k, d) in a.hit.pct(pct).each() { self.hurt_foe(f, k, d); } }
                else { self.kill_fish(aim.x, aim.y, T * 3 / 4); }
            }
            // Pellets spread, each hitting the first thing in its way, wall or worm.
            Fits::Shell => for _ in 0..a.pellets {
                let r = self.s.combat.dice(&self.s.world, 301) as i64 - 150;
                let (dx, dy) = ((aim.x - x) as i64, (aim.y - y) as i64);
                let (dx, dy) = (dx * 1000 - dy * r, dy * 1000 + dx * r);
                let l = isqrt(dx * dx + dy * dy).max(1);
                let range = self.reach_of(g, Some(ammo)) as i64;
                let hit = self.in_line(x, y, dx, dy, l, range, true);
                let far = hit.map_or(range, |h| h.0);
                self.s.combat.show(x, y - T / 2, t, Show::Tracer { x: x + (dx * far / l) as i32, y: y + (dy * far / l) as i32 });
                if let Some(h) = hit { for (k, d) in a.hit.pct(pct).each() { self.hurt_foe(h.1, k, d); } }
            },
            Fits::Rocket => { let land = t + (dist(from, (aim.x, aim.y)) / 130 + 12) as u64; self.s.combat.shots.push(Shot { from, to: (aim.x, aim.y), start: t, land, by: None, fuel: 0, what: Some(ammo), pct, foe: aim.foe, dry: false }); }
            Fits::Flame => { let land = t + (dist(from, (aim.x, aim.y)) / 58 + 4) as u64; self.s.combat.shots.push(Shot { from, to: (aim.x, aim.y), start: t, land, by: None, fuel: 100, what: Some(ammo), pct: 100, foe: None, dry: g.dry }); }
            Fits::Cannon => {
                let l = dist(from, (aim.x, aim.y)).max(1);
                let v = |d: i32| d as i64 * 256 * SHELL / l;
                self.s.combat.shells.push(Shell { x: x as i64 * 256, y: y as i64 * 256, vx: v(aim.x - x), vy: v(aim.y - y), left: self.reach_of(g, Some(ammo)), pierce: a.pierce, what: ammo, pct });
                self.s.combat.show(x + ((aim.x - x) as i64 * 400 / l) as i32, y + ((aim.y - y) as i64 * 400 / l) as i32, t, Show::Puff);
            }
            Fits::Artillery => {}
        }
    }
    /// The first thing on a line from a point, no further than `range`, and how far away it is. With `ours` that can be
    /// anything solid, the player's own included; otherwise an enemy or a tree.
    pub fn in_line(&self, x: i32, y: i32, dx: i64, dy: i64, l: i64, range: i64, ours: bool) -> Option<(i64, Foe)> {
        let c = &self.s.combat;
        let l = l.max(1);
        let on = |ux: i32, uy: i32, r: i64| { let (ax, ay) = ((ux - x) as i64, (uy - y) as i64); let along = (ax * dx + ay * dy) / l; (along > 0 && along - r <= range && (ax * dy - ay * dx).abs() / l <= r).then_some((along - r).max(0)) };
        let a = c.units.iter().filter(|u| u.health > 0).filter_map(|u| on(u.x, u.y, (self.p.combat.units[u.kind as usize].scale * T / 200) as i64).map(|k| (k, Foe::Unit(u.id)))).min_by_key(|k| k.0);
        // Along the ground in quarter tiles, up to the nearest creature.
        let end = a.map_or(range, |a| a.0.min(range));
        let mut k = 0;
        while k <= end {
            let (tx, ty) = (((x as i64 + dx * k / l) as i32).div_euclid(T), ((y as i64 + dy * k / l) as i32).div_euclid(T));
            if let Some(e) = self.s.world.at(tx, ty) {
                let q = &self.p.ents[e.p as usize];
                let stops = match q.kind { Kind::Nest | Kind::Worm | Kind::Tree | Kind::Rock => true, Kind::Cliff => false, _ => ours && self.blocks(e) };
                if stops { return Some((k, Foe::Ent(e.id))); }
            }
            k += 64;
        }
        a
    }

    pub fn ordnance_tick(&mut self) {
        self.shells_tick();
        self.clouds_tick();
        self.blazes_tick();
        self.nukes_tick();
        self.mines_tick();
    }
    fn shells_tick(&mut self) {
        if self.s.combat.shells.is_empty() { return; }
        let p = self.p.clone();
        let mut list = std::mem::take(&mut self.s.combat.shells);
        list.retain_mut(|s| {
            let a = p.combat.ammo_of[s.what as usize].unwrap();
            let step = SHELL.min(s.left as i64);
            let (x, y) = ((s.x / 256) as i32, (s.y / 256) as i32);
            // What it kills it flies on through, as long as it has the force.
            while let Some((far, f)) = self.in_line(x, y, s.vx, s.vy, isqrt(s.vx * s.vx + s.vy * s.vy), step, false) {
                let life = |g: &Game| match f { Foe::Unit(id) => g.s.combat.unit(id).map_or(0, |u| u.health.max(0)), Foe::Ent(id) => g.s.world.get(id).map_or(0, |e| g.health(e)) };
                let had = life(self);
                for (k, d) in a.hit.pct(s.pct).each() { self.hurt_foe(f, k, d); }
                let left = life(self);
                s.pierce -= had - left;
                if left > 0 || s.pierce <= 0 { self.burst(&a, (x + (s.vx * far / SHELL / 256) as i32, y + (s.vy * far / SHELL / 256) as i32), s.pct); return false; }
            }
            s.x += s.vx * step / SHELL; s.y += s.vy * step / SHELL; s.left -= step as i32;
            if s.left <= 0 { self.burst(&a, ((s.x / 256) as i32, (s.y / 256) as i32), s.pct); return false; }
            true
        });
        list.append(&mut self.s.combat.shells);
        self.s.combat.shells = list;
    }
    /// The end of a shell or rocket.
    fn burst(&mut self, a: &AmmoP, at: (i32, i32), pct: i64) {
        let t = self.s.world.tick;
        if a.area.sum() > 0 { self.goes_off(at.0, at.1, a.radius_x100 * T / 100, &a.area.pct(pct), false); } else { self.s.combat.show(at.0, at.1, t, Show::Burst { r: T * 3 / 4 }); }
        if a.nuke { self.s.combat.nukes.push(Nuke { x: at.0, y: at.1, start: t, pct }); }
    }
    /// Something fired or thrown comes down.
    pub fn lands(&mut self, s: &Shot) {
        let p = self.p.clone();
        let Some(i) = s.what.or(p.combat.grenade_item) else { return };
        if let Some(a) = p.combat.ammo_of[i as usize] {
            if let Some(f) = s.foe.filter(|f| self.foe_spot(*f).is_some()) { for (k, d) in a.hit.pct(s.pct).each() { self.hurt_foe(f, k, d); } }
            else if a.nuke { for (k, d) in a.hit.pct(s.pct).each() { self.hurt_around(s.to.0, s.to.1, T / 2, &Harms::of(k, d), false); } }
            self.burst(&a, s.to, s.pct);
            if a.fits == Fits::Artillery { self.avenge(s.to, s.from); }
        } else if let Some(c) = p.combat.capsule_of[i as usize].clone() { self.open(&c, s.to.0, s.to.1); }
    }

    // ---- capsules ----

    /// A thrown capsule does what it is for.
    pub fn open(&mut self, c: &CapsuleP, x: i32, y: i32) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let r = c.radius_x100 * T / 100;
        if c.area.sum() > 0 { let more = self.s.combat.grenade_pct; self.goes_off(x, y, r, &c.area.pct(100 + more), false); }
        if c.splits > 0 {
            let what = p.find_item(&c.into);
            let own = what.and_then(|i| p.combat.capsule_of[i as usize].as_ref()).map_or(0, |q| q.radius_x100 * T / 100);
            for k in 0..c.splits {
                let to = self.around(x, y, if k == 0 { 0 } else { (r - own).max(T) });
                self.s.combat.shots.push(Shot { from: (x, y), to, start: t, land: t + 18 + 3 * k as u64, by: None, fuel: 0, what, pct: 100, foe: None, dry: false });
            }
            self.s.combat.show(x, y, t, Show::Burst { r: T });
        }
        if c.cloud.sum() > 0 { self.s.combat.clouds.push(Cloud { x, y, r, start: t, until: t + c.ticks, every: c.every.max(1), harm: c.cloud.0 }); }
        if c.slow_pct > 0 {
            self.s.combat.show(x, y, t, Show::Slime { r });
            for u in self.s.combat.units.iter_mut() { if dist((u.x, u.y), (x, y)) <= r as i64 { u.slowed = (t + c.ticks, c.slow_pct as u8); } }
            for k in self.s.garage.cars.iter_mut().filter(|k| k.feet.len() > 0) { if dist((k.x, k.y), (x, y)) <= r as i64 { k.slowed = (t + c.ticks, c.slow_pct as u8); } }
        }
        if let Some(k) = p.combat.helper(&c.helper) { for _ in 0..c.helpers { let at = self.around(x, y, if c.helpers > 1 { T * 2 } else { 1 }); self.let_loose(k, at.0, at.1); } }
        if c.cliffs {
            let hit: Vec<u32> = self.standing(x, y, r).into_iter().filter(|i| self.s.world.get(*i).map_or(false, |e| p.ents[e.p as usize].kind == Kind::Cliff)).collect();
            for i in hit { self.s.world.remove(i); }
            self.s.combat.show(x, y, t, Show::Burst { r: r * 3 / 2 });
        }
    }
    /// Some spot within `r` of a point.
    pub fn around(&mut self, x: i32, y: i32, r: i32) -> (i32, i32) {
        if r <= 0 { return (x, y); }
        for _ in 0..8 { let (a, b) = (self.s.combat.dice(&self.s.world, 2 * r as u32 + 1) as i32 - r, self.s.combat.dice(&self.s.world, 2 * r as u32 + 1) as i32 - r); if (a as i64).pow(2) + (b as i64).pow(2) <= (r as i64).pow(2) { return (x + a, y + b); } }
        (x, y)
    }
    /// Poison hurts what breathes, trees included; clouds that overlap add up. Nests, machines, robots and vehicles do not mind it, nor does who sits in one.
    fn clouds_tick(&mut self) {
        if self.s.combat.clouds.is_empty() { return; }
        let t = self.s.world.tick;
        self.s.combat.clouds.retain(|c| t < c.until);
        for c in self.s.combat.clouds.clone() {
            if (t - c.start) % c.every != 0 { continue; }
            let harm = Harms(c.harm);
            let units: Vec<u32> = self.s.combat.units.iter().filter(|u| dist((u.x, u.y), (c.x, c.y)) <= c.r as i64).map(|u| u.id).collect();
            for u in units { for (k, d) in harm.each() { self.hurt_foe(Foe::Unit(u), k, d); } }
            for id in self.standing(c.x, c.y, c.r) { if self.s.world.get(id).map_or(false, |e| matches!(self.p.ents[e.p as usize].kind, Kind::Tree | Kind::Worm)) { for (k, d) in harm.each() { self.hurt_entity(id, k, d); } } }
            if !self.seated() && self.dist_to(c.x, c.y) <= c.r { for (k, d) in harm.each() { self.hurt_player(k, d); } }
        }
    }

    // ---- forest fires ----

    /// Set the tree on a tile alight.
    pub fn ignite(&mut self, tx: i32, ty: i32, steps: u8) {
        let Some(e) = self.s.world.at(tx, ty) else { return };
        if self.p.ents[e.p as usize].kind != Kind::Tree { return; }
        let (id, t) = (e.id, self.s.world.tick);
        self.s.combat.blazes.entry(id).or_insert(Blaze { since: t, steps });
    }
    /// A burning tree is gone in some ten seconds and by then has often set its neighbours alight. A gap in the forest wider
    /// than a fire can jump stops it, and so does time: each fire is handed on a hundred times at most.
    fn blazes_tick(&mut self) {
        let t = self.s.world.tick;
        if t % 30 != 0 || self.s.combat.blazes.is_empty() { return; }
        for (id, b) in self.s.combat.blazes.clone() {
            let Some(e) = self.s.world.get(id).filter(|e| self.p.ents[e.p as usize].kind == Kind::Tree) else { self.s.combat.blazes.remove(&id); continue };
            let (x, y) = (e.x, e.y);
            self.s.combat.add_smog(x, y, UNIT * 3 / 10 / 120);
            if t > b.since + 90 && b.steps < STEPS {
                for ty in y - JUMP..=y + JUMP { for tx in x - JUMP..=x + JUMP {
                    if (tx, ty) == (x, y) || !self.s.world.at(tx, ty).map_or(false, |e| self.p.ents[e.p as usize].kind == Kind::Tree && !self.s.combat.blazes.contains_key(&e.id)) { continue; }
                    let near = (tx - x).abs().max((ty - y).abs()) as u32;
                    if self.s.combat.dice(&self.s.world, 100) < 20 / near { self.ignite(tx, ty, b.steps + 1); }
                } }
            }
            self.hurt_there(x * T + T / 2, y * T + T / 2, T - 1, Harm::Fire, 6500);
            self.hurt_entity(id, Harm::Fire, 2500);
        }
    }

    // ---- the atomic bomb ----

    /// Two rings of a thousand small explosions each run outwards: one seven tiles wide that leaves nothing standing, one of
    /// thirty-five that kills all but the very toughest.
    fn nukes_tick(&mut self) {
        let t = self.s.world.tick;
        for n in self.s.combat.nukes.clone() {
            let age = (t - n.start) as i32;
            for (r, ticks, d) in [(NUKE_IN, 20, 100_000), (NUKE_OUT, 70, 400_000)] {
                if age >= ticks { continue; }
                for k in 1000 * age / ticks..1000 * (age + 1) / ticks {
                    // The k-th falls on the circle that holds k thousandths of the whole.
                    let out = isqrt(((r * T) as i64).pow(2) * (k as i64 + 1) / 1000) as i32;
                    let (dx, dy) = loop { let a = self.s.combat.dice(&self.s.world, 2001) as i64 - 1000; let b = self.s.combat.dice(&self.s.world, 2001) as i64 - 1000; let l = a * a + b * b; if l > 10_000 && l <= 1_000_000 { let l = isqrt(l); break ((a * out as i64 / l) as i32, (b * out as i64 / l) as i32); } };
                    self.hurt_around(n.x + dx, n.y + dy, 3 * T, &Harms::of(Harm::Explosion, d * n.pct / 100), false);
                    if k % 12 == 0 && r == NUKE_OUT { self.s.combat.show(n.x + dx, n.y + dy, t, Show::Burst { r: 3 * T }); }
                }
            }
            if age == 0 {
                self.s.combat.show(n.x, n.y, t, Show::Nuke);
                self.s.combat.scars.push(Scar { x: n.x, y: n.y });
                let cliffs: Vec<u32> = self.standing(n.x, n.y, 12 * T).into_iter().filter(|i| self.s.world.get(*i).map_or(false, |e| self.p.ents[e.p as usize].kind == Kind::Cliff)).collect();
                for i in cliffs { self.s.world.remove(i); }
                // The ground in an oval around it is burnt for good: floors are gone, and landfill cannot be dug out any more.
                let (tx, ty) = (n.x.div_euclid(T), n.y.div_euclid(T));
                for y in ty - 9..=ty + 9 { for x in tx - 12..=tx + 12 { if self.s.combat.burnt(x, y) { self.s.world.floor.remove(&(x, y)); self.s.terrain.filled.remove(&(x, y)); } } }
                self.s.world.version += 1;
            }
        }
        self.s.combat.nukes.retain(|n| t < n.start + 71);
    }

    // ---- land mines ----

    /// Has it had time to bury itself? `prog` counts the ticks.
    pub fn armed(&self, e: &Ent) -> bool { e.prog >= self.p.combat.mine.arms }
    fn mines_tick(&mut self) {
        if self.arms.mines.is_empty() { return; }
        let r = self.p.combat.mine.clone();
        let reach = r.reach_x100 * T / 100;
        // Which squares of eight tiles have creatures in or beside them.
        let mut near = BTreeSet::new();
        for u in &self.s.combat.units { let k = 8 * T; for a in [-1, 1] { for b in [-1, 1] { near.insert(((u.x + a * reach).div_euclid(k), (u.y + b * reach).div_euclid(k))); } } }
        for id in self.arms.mines.clone() {
            let Some(e) = self.s.world.get_mut(id) else { continue };
            let (x, y) = e.mid();
            if e.prog < r.arms { e.prog += 1; e.status = Status::Idle; continue; }
            e.status = Status::Working;
            if let Some(now) = self.ruled_by(id) { if now { self.detonate(id); } continue; }
            if !near.contains(&(x.div_euclid(8 * T), y.div_euclid(8 * T))) { continue; }
            if self.s.combat.units.iter().any(|u| u.health > 0 && dist((u.x, u.y), (x, y)) <= reach as i64) { self.detonate(id); }
        }
    }
    /// A mine goes off. What is the player's comes to no harm; robots that build will put a new one down.
    pub fn detonate(&mut self, id: u32) {
        let Some(e) = self.s.world.get(id) else { return };
        let (x, y) = e.mid();
        let left = self.s.robots.leaves.then(|| self.as_ghost(e));
        let r = self.p.combat.mine.clone();
        self.s.world.remove(id);
        if let Some(g) = left { self.leave_ghost(g); }
        let t = self.s.world.tick;
        let wide = r.radius_x100 * T / 100;
        for u in self.s.combat.units.iter_mut() { if dist((u.x, u.y), (x, y)) <= wide as i64 { u.stunned = t + r.stun; } }
        // Nobody comes looking for who laid it.
        self.arms.hush = true;
        self.goes_off(x, y, wide, &r.area.pct(100 + self.bonus_of("mine_damage_pct")), true);
        self.arms.hush = false;
    }
}
/// How far a cannon shell flies in a tick, in 1/256 tiles.
const SHELL: i64 = 256;
/// How many tiles a forest fire can jump.
const JUMP: i32 = 2;
