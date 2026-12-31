//! Robots that fight: defenders and destroyers go with the player, distractors hold the place they were thrown to.
use crate::combat::*;
use crate::creatures::*;
use crate::ordnance::dist;
use crate::sim::Game;
use crate::weapons::Foe;
use crate::world::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Helper { pub id: u32, pub kind: u8, pub x: i32, pub y: i32, pub vx: i32, pub vy: i32, pub health: i64, pub until: u64, pub wait: i64, pub foe: Option<Foe>, pub face: u8 }

/// Fastest flight, and how much of it is gained in a tick, in 1/256 tiles.
const TOP: i32 = 90;
const PUSH: i32 = 6;

impl Game {
    /// How many can follow the player at once.
    pub fn most_followers(&self) -> usize { self.bonus_of("followers").max(0) as usize }
    pub fn followers(&self) -> usize { self.s.combat.helpers.iter().filter(|h| self.p.combat.helpers[h.kind as usize].follows).count() }
    /// Let a robot loose. One too many followers and the oldest gives out.
    pub fn let_loose(&mut self, kind: usize, x: i32, y: i32) {
        let q = self.p.combat.helpers[kind].clone();
        if q.follows && self.followers() >= self.most_followers().max(1) {
            let old = self.s.combat.helpers.iter().position(|h| self.p.combat.helpers[h.kind as usize].follows);
            if let Some(i) = old { let h = self.s.combat.helpers.remove(i); let t = self.s.world.tick; self.s.combat.show(h.x, h.y, t, Show::Burst { r: T / 2 }); }
        }
        let t = self.s.world.tick;
        let c = &mut self.s.combat;
        c.last_id += 1;
        c.helpers.push(Helper { id: c.last_id, kind: kind as u8, x, y, vx: 0, vy: 0, health: q.health, until: t + q.ticks, wait: 0, foe: None, face: 0 });
    }
    pub fn helper(&self, id: u32) -> Option<&Helper> { self.s.combat.helpers.iter().find(|h| h.id == id) }
    /// Damage of a shot after research.
    pub fn helper_damage(&self, k: usize) -> i64 { let q = &self.p.combat.helpers[k]; let c = &self.s.combat; q.damage * (100 + match q.harm { Harm::Physical => c.bullet_pct, Harm::Electric => self.bonus_of("destroyer_damage_pct"), _ => c.laser_pct }) / 100 }

    pub fn helpers_tick(&mut self) {
        if self.s.combat.helpers.is_empty() { return; }
        let p = self.p.clone();
        let t = self.s.world.tick;
        let gone: Vec<(i32, i32)> = self.s.combat.helpers.iter().filter(|h| h.health <= 0 || t >= h.until).map(|h| (h.x, h.y)).collect();
        self.s.combat.helpers.retain(|h| h.health > 0 && t < h.until);
        for (x, y) in gone { self.s.combat.show(x, y, t, Show::Burst { r: T / 2 }); }
        let (px, py) = (self.s.player.x, self.s.player.y);
        let mut list = std::mem::take(&mut self.s.combat.helpers);
        let many = list.iter().filter(|h| p.combat.helpers[h.kind as usize].follows).count().max(1) as i32;
        let mut place = 0;
        for h in list.iter_mut() {
            let q = &p.combat.helpers[h.kind as usize];
            let range = q.range * T;
            let at = h.foe.and_then(|f| self.foe_spot(f)).filter(|a| dist(*a, (h.x, h.y)) <= range as i64 + T as i64);
            if at.is_none() { h.foe = if (t + h.id as u64) % 10 == 0 { self.nearest_foe(h.x, h.y, range, &|_, _| true).map(|f| f.1) } else { None }; }
            let at = at.or_else(|| h.foe.and_then(|f| self.foe_spot(f)));
            if q.follows {
                // They circle the player in a ring, wider the more there are, and lean towards what they shoot at.
                let turn = (t / 4) as i32 % 256 + place * 256 / many; place += 1;
                let (cx, cy) = circle(turn); let r = T * 2 + T * many.min(40) / 8;
                let (mut gx, mut gy) = (px + cx * r / 256, py + cy * r / 256);
                if let Some(a) = at { gx += (a.0 - gx) / 3; gy += (a.1 - gy) / 3; }
                let (dx, dy) = (gx - h.x, gy - h.y);
                let want = |d: i32| (d / 12).clamp(-TOP, TOP);
                h.vx += (want(dx) - h.vx).clamp(-PUSH, PUSH); h.vy += (want(dy) - h.vy).clamp(-PUSH, PUSH);
                h.x += h.vx; h.y += h.vy;
                if h.vx != 0 || h.vy != 0 { h.face = way8(h.vx, h.vy); }
            }
            if h.wait > 0 { h.wait -= q.per_second * (100 + if q.harm == Harm::Physical { self.s.combat.rate_pct } else if q.harm == Harm::Laser { self.s.combat.laser_rate_pct } else { 0 }) / 100; }
            let Some((ax, ay)) = at else { continue };
            h.face = way8(ax - h.x, ay - h.y);
            if h.wait > 0 { continue; }
            h.wait += 60_000;
            self.s.combat.show(h.x, h.y, t, match q.harm { Harm::Physical => Show::Tracer { x: ax, y: ay }, Harm::Laser => Show::Beam { x: ax, y: ay }, _ => Show::Spark { x: ax, y: ay } });
            let d = self.helper_damage(h.kind as usize);
            self.hurt_foe(h.foe.unwrap(), q.harm, d);
        }
        list.append(&mut self.s.combat.helpers);
        self.s.combat.helpers = list;
    }
}
/// A point on a circle of radius 256, `a` in 1/256 of a turn; close enough to round for flying in.
pub fn circle(a: i32) -> (i32, i32) {
    let a = a.rem_euclid(256); let (q, k) = (a / 64, a % 64);
    // A parabola through the ends and the middle of a quarter of a sine.
    let s = |k: i32| k * (128 - k) * 256 / 4096;
    let (x, y) = (s(64 - k), s(k));
    match q { 0 => (x, y), 1 => (-y, x), 2 => (-x, -y), _ => (y, -x) }
}

impl Game {
    /// A builder or carrier robot is hit. What it carried is lost with it.
    pub fn hurt_robot(&mut self, id: u32, harm: Harm, d: i64) {
        let p = self.p.clone();
        // One of a roboport's, or of a personal roboport's.
        let own = self.s.garage.squad.iter().any(|r| r.id == id);
        let list = if own { &mut self.s.garage.squad } else { &mut self.s.robots.list };
        let Some(i) = list.iter().position(|r| r.id == id) else { return };
        let r = &mut list[i];
        let q = &p.items[r.item as usize];
        r.hurt += p.combat.resist_of(&q.id).apply(harm, d);
        if r.hurt < p.combat.health_of(&q.id) { return; }
        let (x, y) = (r.x / 256, r.y / 256);
        list.remove(i);
        let t = self.s.world.tick;
        self.s.combat.show(x, y, t, Show::Burst { r: T / 2 });
        *self.s.combat.lost.entry(q.id.clone()).or_insert(0) += 1;
        self.alarm(x, y, Alarm::Destroyed);
        self.tell(format!("Destroyed: {}", q.name.to_lowercase()));
    }
}
