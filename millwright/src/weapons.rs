//! Turrets, the player's guns and grenades, acid and blasts, repair, and being hurt, dying and starting again.
use crate::combat::*;
use crate::creatures::*;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// Anything that can be aimed at.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Foe { Unit(u32), Ent(u32) }


/// Ticks for which a shot slows whoever fired it.
const SLOWED: u64 = 30;

impl Game {
    /// Keep the short list of turrets in step with what is built.
    fn list_guns(&mut self) {
        if self.guns.0 == self.s.world.version { return; }
        let p = self.p.clone();
        // Nests can also go without a fight, when a map is prepared.
        let w = &self.s.world;
        let is = |id: &u32, k: Kind| w.get(*id).map_or(false, |e| p.ents[e.p as usize].kind == k);
        self.s.combat.nests.retain(|i| is(i, Kind::Nest)); self.s.combat.worms.retain(|i| is(i, Kind::Worm));
        self.guns = (self.s.world.version, self.s.world.iter().filter(|e| p.ents[e.p as usize].kind.guard()).map(|e| e.id).collect());
        self.list_arms();
    }

    pub fn weapons_tick(&mut self) {
        self.list_guns();
        self.turrets_tick();
        self.shots_tick();
        self.ordnance_tick();
        self.artillery_tick();
        self.gates_tick();
        self.helpers_tick();
        self.fires_tick();
        self.gun_tick();
        self.repair_tick();
        self.life_tick();
        self.bury();
    }

    /// The nearest creature, nest or worm within `range` (in 1/256 tiles) of a point.
    pub fn nearest_foe(&self, x: i32, y: i32, range: i32, ok: &dyn Fn(i32, i32) -> bool) -> Option<(i64, Foe)> { self.nearest_of(x, y, range, ok, 0, None).map(|f| (f.0.2, f.1)) }
    /// The same for a turret: first what stands highest in its list, then what will not burn at tick `fresh` (if that is not 0),
    /// then the nearest. Gives those three, and what it is.
    fn nearest_of(&self, x: i32, y: i32, range: i32, ok: &dyn Fn(i32, i32) -> bool, fresh: u64, by: Option<&Setup>) -> Option<((usize, bool, i64), Foe)> {
        let c = &self.s.combat;
        let mut best: Option<((usize, bool, i64), Foe)> = None;
        // Most turrets have no list, and then every enemy is worth the same.
        let by = by.filter(|s| !s.targets.is_empty() || s.only_targets);
        let rank = |f: Foe| by.map_or(Some(0), |s| crate::aims::rank(s, self.prey_of(f)));
        for u in &c.units {
            if u.health <= 0 || (u.x - x).abs() > range || (u.y - y).abs() > range { continue; }
            let d = ((u.x - x) as i64).pow(2) + ((u.y - y) as i64).pow(2);
            if d > (range as i64).pow(2) || !ok(u.x, u.y) { continue; }
            let Some(r) = rank(Foe::Unit(u.id)) else { continue };
            let k = (r, fresh > 0 && u.burning.0 > fresh, d);
            if best.map_or(true, |b| k < b.0) { best = Some((k, Foe::Unit(u.id))); }
        }
        for id in c.worms.iter().chain(&c.nests) { if let Some(e) = self.s.world.get(*id) {
            if (e.x * T - x).abs() > range + 6 * T || (e.y * T - y).abs() > range + 6 * T { continue; }
            let d = (gap(x, y, (e.x, e.y, e.w, e.h)) as i64).pow(2);
            if d > (range as i64).pow(2) || !ok(e.cx2() * T / 2, e.cy2() * T / 2) { continue; }
            let Some(r) = rank(Foe::Ent(*id)) else { continue };
            if best.map_or(true, |b| (r, false, d) < b.0) { best = Some(((r, false, d), Foe::Ent(*id))); }
        } }
        best
    }
    pub fn foe_at(&self, f: Foe) -> Option<(i32, i32)> { match f { Foe::Unit(id) => self.s.combat.unit(id).filter(|u| u.health > 0).map(|u| (u.x, u.y)), Foe::Ent(id) => self.s.world.get(id).filter(|e| !self.is_ours(e)).map(|e| (e.cx2() * T / 2, e.cy2() * T / 2)) } }
    pub fn hurt_foe(&mut self, f: Foe, harm: Harm, d: i64) {
        match f {
            Foe::Ent(id) => self.hurt_entity(id, harm, d),
            Foe::Unit(id) => { let p = self.p.clone(); if let Ok(i) = self.s.combat.units.binary_search_by_key(&id, |u| u.id) { let u = &mut self.s.combat.units[i]; u.health -= p.combat.units[u.kind as usize].resist.apply(harm, d); if u.nest != 0 && u.mode == Mode::Rest { let (x, y) = (u.x / T, u.y / T); self.call_help(x, y); } } }
        }
    }

    /// What a turret aims at: the same as before while that is in range and nothing higher in its list is, else the first in the
    /// list and the nearest of those, looked for six times a second.
    fn pick(&mut self, id: u32, (x, y): (i32, i32), range: i32, ok: &dyn Fn(i32, i32) -> bool) -> Option<(Foe, (i32, i32))> {
        let t = self.s.world.tick;
        let e = self.s.world.get(id)?;
        let mut foe = if e.cursor != 0 { Some(Foe::Unit(e.cursor)) } else if e.pair != 0 { Some(Foe::Ent(e.pair)) } else { None };
        let mut at = foe.and_then(|f| self.foe_at(f)).filter(|a| { let d = ((a.0 - x) as i64).pow(2) + ((a.1 - y) as i64).pow(2); ok(a.0, a.1) && d <= (range as i64 + if matches!(foe, Some(Foe::Ent(_))) { 3 * T as i64 } else { 0 }).pow(2) });
        let picky = !e.setup.targets.is_empty() || e.setup.only_targets;
        let now = if picky { foe.and_then(|f| crate::aims::rank(&e.setup, self.prey_of(f))) } else { Some(0) };
        if now.is_none() { at = None; }
        if at.is_some() && picky && now > Some(0) && (t + id as u64) % 10 == 0 {
            if let Some((k, f)) = self.nearest_of(x, y, range, ok, 0, Some(&e.setup)) { if Some(k.0) < now { foe = Some(f); at = self.foe_at(f); } }
        }
        if at.is_none() {
            foe = None;
            if (t + id as u64) % 10 == 0 && (!self.s.combat.units.is_empty() || t % 60 < 10) { foe = self.nearest_of(x, y, range, ok, 0, Some(&e.setup)).map(|f| f.1); at = foe.and_then(|f| self.foe_at(f)); }
        }
        let e = self.s.world.get_mut(id)?;
        (e.cursor, e.pair) = match foe { Some(Foe::Unit(u)) => (u, 0), Some(Foe::Ent(k)) => (0, k), None => (0, 0) };
        foe.zip(at)
    }
    /// Turn towards a point, a sixteenth of a circle every other tick. True once the gun points there.
    fn turn(&mut self, id: u32, dx: i32, dy: i32) -> bool {
        let t = self.s.world.tick;
        let e = self.s.world.get_mut(id).unwrap();
        let turn = (way16(dx, dy) as i32 - e.phase).rem_euclid(16);
        if turn != 0 && t % 2 == 0 { e.phase = (e.phase + if turn <= 8 { 1 } else { -1 }).rem_euclid(16); }
        turn.min(16 - turn) <= 1
    }
    fn turrets_tick(&mut self) {
        let p = self.p.clone();
        for id in self.guns.1.clone() {
            let Some(e) = self.s.world.get(id) else { continue };
            if self.off(id) { self.s.world.get_mut(id).unwrap().status = Status::Disabled; continue; }
            let k = p.ents[e.p as usize].kind;
            // Of what is marked for removal only gun and laser turrets go on.
            if k == Kind::Flame && self.s.player.plans.decon.contains_key(&id) { self.s.world.get_mut(id).unwrap().status = Status::Marked; continue; }
            match k { Kind::Turret => self.gun_turret(id), Kind::Laser => self.laser_turret(id), Kind::Flame => self.flame_turret(id), _ => {} }
        }
    }

    /// Gun turrets: `held` is the open magazine, with the shots left in it; `slots[0]` the spare ones; `cursor` and `pair` the
    /// target (a creature or an entity); `phase` the way the gun points, in sixteenths; `prog` time until the next shot.
    fn gun_turret(&mut self, id: u32) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let r = p.combat.turret;
        let e = self.s.world.get(id).unwrap();
        let (x, y) = (e.cx2() * T / 2, e.cy2() * T / 2);
        let empty = e.held.n == 0 && e.slots[0].n == 0;
        let aim = self.pick(id, (x, y), r.range * T, &|_, _| true);
        if aim.is_some() { self.alarm(x, y, if empty { Alarm::NoAmmo } else { Alarm::Firing }); }
        let rate = self.s.combat.rate_pct;
        let e = self.s.world.get_mut(id).unwrap();
        e.status = if empty { Status::NoAmmo } else if aim.is_some() { Status::Working } else { Status::Idle };
        if e.prog > 0 { e.prog -= r.per_second * (100 + rate); }
        let Some((foe, (ax, ay))) = aim else { return };
        let ready = self.turn(id, ax - x, ay - y);
        let e = self.s.world.get_mut(id).unwrap();
        if empty || !ready || e.prog > 0 { return; }
        if e.held.n == 0 { let n = p.shots(e.slots[0].item); e.held = e.slots[0].unpack(n); }
        let ammo = p.combat.ammo_of[e.held.item as usize].map_or(0, |a| a.damage);
        e.held.n -= 1;
        e.prog += 6000;
        let c = &mut self.s.combat;
        let d = ammo * (100 + c.bullet_pct) / 100 * (100 + c.turret_pct) / 100;
        c.show(x, y, t, Show::Tracer { x: ax, y: ay });
        self.hurt_foe(foe, Harm::Physical, d);
    }

    /// Joules a laser turret takes this tick to fill its store, on top of what it always uses. It can take as much as it
    /// spends when it fires without a break.
    pub fn laser_draw(&self, e: &Ent) -> i64 { let q = &self.p.ents[e.p as usize]; (q.store - e.energy).clamp(0, q.power * (100 + self.s.combat.laser_rate_pct) / 100) }
    pub fn charge(&mut self, id: u32, s: i64) { let e = self.s.world.get(id).unwrap(); let k = self.laser_draw(e) * s / 1000; self.s.world.get_mut(id).unwrap().energy += k; }
    /// Laser turrets: `energy` is what is stored for shots; the rest as for gun turrets.
    fn laser_turret(&mut self, id: u32) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let r = p.combat.laser;
        let e = self.s.world.get(id).unwrap();
        let (x, y) = (e.cx2() * T / 2, e.cy2() * T / 2);
        let flat = e.energy < r.shot_kj * 1000;
        // Between shots the store is only part full, which is no cause for worry unless the network is short.
        let net = self.layout.net.get(id as usize).copied().unwrap_or(-1);
        let short = net < 0 || self.s.power.get(net as usize).map_or(true, |k| k.0 > k.1);
        let aim = self.pick(id, (x, y), r.range * T, &|_, _| true);
        let (rate, more) = (self.s.combat.laser_rate_pct, self.s.combat.laser_pct);
        let e = self.s.world.get_mut(id).unwrap();
        e.status = if flat && short { if net < 0 { Status::NoPower } else { Status::LowPower } } else if aim.is_some() { Status::Working } else { Status::Idle };
        if e.prog > 0 { e.prog -= r.per_second * (100 + rate) / 100; }
        let Some((foe, (ax, ay))) = aim else { return };
        let ready = self.turn(id, ax - x, ay - y);
        let e = self.s.world.get_mut(id).unwrap();
        if flat || !ready || e.prog > 0 { return; }
        e.energy -= r.shot_kj * 1000;
        e.prog += 60_000;
        self.s.combat.show(x, y, t, Show::Beam { x: ax, y: ay });
        self.hurt_foe(foe, Harm::Laser, r.damage * (100 + more) / 100);
    }

    /// Flamethrower turrets throw burning oil from their pipe over whatever is ahead of them, up to 60 degrees to either side.
    fn flame_turret(&mut self, id: u32) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let r = &p.combat.flame;
        let e = self.s.world.get(id).unwrap();
        let (x, y, dir) = (e.cx2() * T / 2, e.cy2() * T / 2, e.dir as usize);
        let seg = self.layout.seg_of.get(&(id, 0));
        let (fuel, have) = seg.map_or((0, 0), |s| { let g = &self.layout.segs[s]; (g.fluid.map_or(0, |f| p.combat.fuel_of[f as usize]), if g.long { 0 } else { g.amount }) });
        let cost = r.use_ / 30;
        let empty = have < cost || fuel == 0;
        let near = (r.near * T) as i64;
        let ahead = move |ax: i32, ay: i32| {
            let (dx, dy) = ((ax - x) as i64, (ay - y) as i64);
            let (dot, l2) = (dx * DX[dir] as i64 + dy * DY[dir] as i64, dx * dx + dy * dy);
            l2 >= near * near && dot > 0 && 4 * dot * dot >= l2
        };
        // It goes for the nearest that does not burn yet, then for the nearest that does.
        if (t + id as u64) % 10 == 0 {
            let next = self.nearest_of(x, y, r.range * T, &ahead, t.max(1), self.s.world.get(id).map(|e| &e.setup)).map(|f| f.1);
            let e = self.s.world.get_mut(id).unwrap();
            (e.cursor, e.pair) = match next { Some(Foe::Unit(u)) => (u, 0), Some(Foe::Ent(k)) => (0, k), None => (0, 0) };
        }
        let aim = self.pick(id, (x, y), r.range * T, &ahead);
        if empty && aim.is_some() { self.alarm(x, y, Alarm::NoAmmo); }
        let e = self.s.world.get_mut(id).unwrap();
        e.status = if have > 0 && fuel == 0 { Status::WrongFluid } else if empty { Status::NoFluid } else if aim.is_some() { Status::Working } else { Status::Idle };
        let Some((_, (ax, ay))) = aim else { let rest = (12 + 4 * dir as i32) % 16; if t % 4 == 0 && e.phase != rest { let k = (rest - e.phase).rem_euclid(16); e.phase = (e.phase + if k <= 8 { 1 } else { -1 }).rem_euclid(16); } return };
        if !self.turn(id, ax - x, ay - y) || empty || t % 2 == 1 { return; }
        self.layout.segs[seg.unwrap()].take(cost);
        // It is aimed at where the enemy is now, so the oil comes down behind a fast one.
        let fly = |tx: i32, ty: i32| isqrt(((tx - x) as i64).pow(2) + ((ty - y) as i64).pow(2)) as i32 / 58 + 4;
        let to = (ax, ay);
        let from = (x + DX[dir] * T * 3 / 4, y + DY[dir] * T * 3 / 4);
        let land = t + fly(to.0, to.1) as u64;
        self.s.combat.shots.push(Shot { from, to, start: t, land, by: None, fuel, what: None, pct: 100 + self.s.combat.fire_pct, foe: None, dry: false });
    }
    /// Burning oil comes down: it sets creatures within two and a half tiles alight and feeds the fire on the ground.
    fn splash(&mut self, x: i32, y: i32, fuel: i64, touch: i64, more: i64, by_hand: bool, dry: bool) {
        let p = self.p.clone();
        let r = &p.combat.flame;
        let t = self.s.world.tick;
        let pct = fuel * (100 + self.s.combat.fire_pct) / 100 * more / 100;
        let d = (T * 5 / 2) as i64;
        let mut hit = vec![];
        for u in self.s.combat.units.iter_mut() { if ((u.x - x) as i64).pow(2) + ((u.y - y) as i64).pow(2) <= d * d { if !dry { u.burning = (t + r.burn_ticks, pct); } hit.push(Foe::Unit(u.id)); } }
        for e in self.s.combat.nests.iter().chain(&self.s.combat.worms).filter_map(|i| self.s.world.get(*i)) { if gap(x, y, (e.x, e.y, e.w, e.h)) as i64 <= d { hit.push(Foe::Ent(e.id)); } }
        for f in hit { self.hurt_foe(f, Harm::Fire, touch * pct / 100); }
        // The one on a tank sets nothing alight.
        if dry { return; }
        let (tx, ty) = (x.div_euclid(T), y.div_euclid(T));
        for b in ty - 1..=ty + 1 { for a in tx - 1..=tx + 1 { self.ignite(a, b, 0); } }
        if self.s.world.is_water(tx, ty) { self.kill_fish(x, y, T); return; }
        // Sprayed on one spot for long, the fire creeps outwards from it.
        let hot = self.s.combat.fires.iter().find(|f| (f.x, f.y) == (tx, ty)).map_or(0, |f| f.heat);
        let (mut tx, mut ty) = (tx, ty);
        if by_hand && hot >= 3000 && t % 4 == 0 {
            let w = (hot / 3000).clamp(1, 2) as i32;
            tx += self.s.combat.dice(&self.s.world, 2 * w as u32 + 1) as i32 - w; ty += self.s.combat.dice(&self.s.world, 2 * w as u32 + 1) as i32 - w;
            if self.s.world.is_water(tx, ty) { return; }
        }
        let fires = &mut self.s.combat.fires;
        match fires.iter_mut().find(|f| (f.x, f.y) == (tx, ty)) {
            Some(f) => if t >= f.fed + 4 { f.fed = t; f.pct = pct; f.heat = (f.heat + 1000).min(r.hotter * 1000); f.until = (f.until + 150).min(t + r.ground_ticks.1); },
            None => fires.push(Fire { x: tx, y: ty, heat: 1000, fed: t, until: t + r.ground_ticks.0, pct }),
        }
    }
    /// Fire on the ground hurts everything that touches it, the player's own things too. Creatures that burn go on burning.
    fn fires_tick(&mut self) {
        let p = self.p.clone();
        let r = &p.combat.flame;
        let t = self.s.world.tick;
        self.s.combat.fires.retain(|f| t < f.until);
        if t % 10 == 0 && !self.s.combat.fires.is_empty() {
            for f in self.s.combat.fires.iter_mut() { f.heat = (f.heat - 50).max(1000); }
            for f in self.s.combat.fires.clone() {
                let d = r.ground * f.heat / (r.hotter * 1000) * f.pct / 100;
                self.s.combat.add_smog(f.x, f.y, UNIT * 3 / 10 / 360);
                let (x, y) = (f.x * T + T / 2, f.y * T + T / 2);
                let units: Vec<u32> = self.s.combat.units.iter().filter(|u| (u.x - x).abs().max((u.y - y).abs()) < T).map(|u| u.id).collect();
                for u in units { self.hurt_foe(Foe::Unit(u), Harm::Fire, d); }
                if let Some(e) = self.s.world.at(f.x, f.y) { if !matches!(p.ents[e.p as usize].kind, Kind::Tree | Kind::Rock) { let id = e.id; self.hurt_entity(id, Harm::Fire, d); } }
                self.hurt_there(x, y, T - 1, Harm::Fire, d);
            }
        }
        if t % 10 == 0 {
            let hot: Vec<(u32, i64)> = self.s.combat.units.iter().filter(|u| u.burning.0 > t).map(|u| (u.id, u.burning.1)).collect();
            for (u, pct) in hot { self.hurt_foe(Foe::Unit(u), Harm::Fire, r.burn / 6 * pct / 100); }
        }
    }

    // ---- things in flight ----

    fn shots_tick(&mut self) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        // Rockets follow what they were fired at.
        for i in 0..self.s.combat.shots.len() { if let Some(f) = self.s.combat.shots[i].foe { if let Some(to) = self.foe_spot(f) { self.s.combat.shots[i].to = to; } } }
        let landed: Vec<Shot> = self.s.combat.shots.iter().filter(|s| t >= s.land).cloned().collect();
        self.s.combat.shots.retain(|s| t < s.land);
        for s in landed {
            let (x, y) = s.to;
            if s.fuel > 0 { let touch = s.what.and_then(|i| p.combat.ammo_of[i as usize]).map_or(p.combat.flame.touch, |a| if s.start % 2 == 0 { a.hit.sum() } else { 0 }); self.splash(x, y, s.fuel, touch, s.pct, s.what.is_some(), s.dry); continue; }
            let Some((worm, k)) = s.by else { self.lands(&s); continue };
            let q = if worm { &p.combat.worms[k as usize] } else { &p.combat.units[k as usize] };
            let a = q.acid.as_ref().unwrap();
            let r = a.radius_x100 * T / 100;
            for id in self.ours_within(x, y, r) { self.hurt_entity(id, Harm::Acid, q.damage); }
            for h in self.s.combat.helpers.iter_mut() { if (h.x - x).abs().max((h.y - y).abs()) <= r { h.health -= p.combat.helpers[h.kind as usize].resist.apply(Harm::Acid, q.damage); } }
            self.hurt_there(x, y, r, Harm::Acid, q.damage);
            self.s.combat.show(x, y, t, Show::Burst { r: r / 2 });
            self.s.combat.pools.retain(|o| (o.x - x).abs().max((o.y - y).abs()) > r / 2);
            self.s.combat.pools.push(Pool { x, y, r, until: t + 32 * 60, harm: a.pool, slow: a.slow_pct });
        }
        self.s.combat.pools.retain(|o| t < o.until);
        // Standing in acid burns and slows, and for two seconds more; the strongest puddle counts.
        let (px, py) = (self.s.player.x, self.s.player.y);
        let mut worst: Option<(i64, i64)> = None;
        for o in &self.s.combat.pools { if ((o.x - px) as i64).pow(2) + ((o.y - py) as i64).pow(2) <= (o.r as i64).pow(2) && worst.map_or(true, |w| o.harm > w.0) { worst = Some((o.harm, o.slow)); } }
        if let Some((h, slow)) = worst { if self.s.player.down.is_none() && !self.seated() { self.s.player.slow = (slow, t + 120); self.s.player.acid = (h, t + 120); } }
        if self.s.player.acid.1 > t && t % 6 == 0 && !self.seated() { let h = self.s.player.acid.0; self.hurt_player(Harm::Acid, h / 10); }
        if self.s.player.slow.1 < t { self.s.player.slow = (100, 0); }
        self.cars_in_acid();
    }
    fn ours_within(&self, x: i32, y: i32, r: i32) -> Vec<u32> {
        let mut v = vec![];
        for ty in (y - r).div_euclid(T)..=(y + r).div_euclid(T) { for tx in (x - r).div_euclid(T)..=(x + r).div_euclid(T) { if let Some(e) = self.s.world.at(tx, ty) { if self.is_ours(e) && !v.contains(&e.id) && gap(x, y, (e.x, e.y, e.w, e.h)) <= r { v.push(e.id); } } } }
        v
    }
    // ---- the player ----

    /// Hold the trigger down: at whatever is nearest the pointer, or only at what is under it.
    fn gun_tick(&mut self) {
        let p = self.p.clone();
        let pl = &mut self.s.player;
        if pl.gun_wait > 0 { pl.gun_wait -= 1000; }
        if pl.throw_wait > 0 { pl.throw_wait -= 1; }
        self.throw_on();
        let Some(precise) = self.s.player.trigger else { return };
        if self.s.player.down.is_some() || self.driven().is_some() { return; }
        let pl = &mut self.s.player;
        let k = pl.gun;
        let Some(g) = pl.guns[k].get().and_then(|i| p.combat.gun_of[i as usize]) else { self.say("You have no gun in this slot. C changes to the next one"); return };
        if pl.gun_wait > 0 { return; }
        // Ammunition left over from another kind of gun goes back to the inventory.
        let fits = |i: Id| p.combat.ammo_of[i as usize].map_or(false, |a| a.fits == g.fits);
        if pl.open_mag[k].n > 0 && !fits(pl.open_mag[k].item) { let m = p.as_magazine(std::mem::take(&mut pl.open_mag[k])); if pl.stow(&p, m) == 0 { pl.open_mag[k] = Stack::new(m.item, p.shots(m.item) - m.fired(p.shots(m.item))); self.say("That ammunition does not fit this gun"); return; } }
        let pl = &mut self.s.player;
        if pl.ammo[k].n > 0 && !fits(pl.ammo[k].item) { let s = pl.ammo[k]; let n = pl.stow(&p, s); pl.ammo[k] = s.some(s.n - n); if pl.ammo[k].n > 0 { self.say("That ammunition does not fit this gun"); return; } }
        let pl = &mut self.s.player;
        if pl.open_mag[k].n == 0 && pl.ammo[k].n == 0 {
            // Out of ammunition: load the best kind carried.
            let best = (0..p.items.len() as Id).filter(|i| fits(*i) && pl.count(*i) > 0).max_by_key(|i| p.combat.ammo_of[*i as usize].unwrap().damage);
            let Some(i) = best else { self.say("No ammunition"); return };
            pl.ammo[k] = pl.draw(i, p.stack(i));
        }
        let (x, y) = (self.s.player.x, self.s.player.y);
        let pl = &self.s.player;
        let ammo = if pl.open_mag[k].n > 0 { pl.open_mag[k].item } else { pl.ammo[k].item };
        let aim = match self.aim_gun((x, y), &g, ammo, pl.aim, precise) { Ok(a) => a, Err(m) => { if !m.is_empty() { self.say(m); } return; } };
        let wait = self.pause(&g, ammo);
        let now = self.s.world.tick;
        let pl = &mut self.s.player;
        if pl.open_mag[k].n == 0 { pl.open_mag[k] = pl.ammo[k].unpack(p.shots(ammo)); }
        pl.open_mag[k].n -= 1;
        pl.gun_wait += wait;
        if g.slow_pct > 0 { pl.shot_slow = (100 - g.slow_pct as i64, now + SLOWED); }
        if !pl.walking { pl.face = way8(aim.x - x, aim.y - y); }
        self.shoot(&g, ammo, (x, y), aim);
    }
    /// The enemy under a world position.
    pub fn foe_under(&self, x: i32, y: i32) -> Option<Foe> {
        let p = &self.p;
        let u = self.s.combat.units.iter().filter(|u| u.health > 0).map(|u| { let r = p.combat.units[u.kind as usize].scale * T / 180; ((u.x - x).abs().max((u.y - T / 6 - y).abs()), r, u.id) }).filter(|k| k.0 <= k.1).min();
        if let Some(k) = u { return Some(Foe::Unit(k.2)); }
        let e = self.s.world.get(self.entity_under(x, y))?;
        if matches!(p.ents[e.p as usize].kind, Kind::Nest | Kind::Worm) { Some(Foe::Ent(e.id)) } else { None }
    }
    pub fn next_gun(&mut self) { if self.next_car_gun() { return; } let pl = &mut self.s.player; for k in 1..=3 { let i = (pl.gun + k) % 3; if pl.guns[i].n > 0 { pl.gun = i; break; } } }

    /// Put a gun or ammunition where it is used from. Returns how many were taken.
    pub fn equip(&mut self, item: Id, n: u32) -> u32 { self.equip_stack(Stack::new(item, n)) }
    pub fn equip_stack(&mut self, more: Stack) -> u32 {
        let Stack { item, n, .. } = more;
        let p = self.p.clone();
        let pl = &mut self.s.player;
        if p.combat.gun_of[item as usize].is_some() { if let Some(s) = pl.guns.iter_mut().find(|s| s.n == 0) { *s = Stack::new(item, 1); return 1; } return 0; }
        if p.combat.armor_of[item as usize].is_some() { if pl.armor.n == 0 { self.put_on(item); return 1; } return 0; }
        let Some(a) = p.combat.ammo_of[item as usize] else { return 0 };
        let cap = p.stack(item);
        for i in (0..3).filter(|i| pl.guns[*i].get().and_then(|g| p.combat.gun_of[g as usize]).map_or(false, |g| g.fits == a.fits)).collect::<Vec<_>>() {
            // What was meant for the gun before this one makes room.
            let old = pl.ammo[i];
            if old.n > 0 && p.combat.ammo_of[old.item as usize].map_or(false, |b| b.fits != a.fits) { let k = pl.stow(&p, old); pl.ammo[i].n -= k; }
            let s = &mut pl.ammo[i]; if s.n == 0 || s.item == item { let k = n.min(cap - s.n); if k > 0 { s.pour(more, k); return k; } } }
        0
    }

    /// A left click on the world with a grenade or a repair pack in hand. True if that is what the click was for.
    /// Whether what is in the hand is used on the world, and with which button: capsules, explosives and fish with the right
    /// one (true), repair packs with the left.
    pub fn hand_uses(&self) -> Option<bool> {
        let i = self.s.player.hand.get()?;
        if Some(i) == self.p.combat.repair_item { return Some(false); }
        (self.p.combat.capsule_of[i as usize].is_some() || self.p.items[i as usize].id == "raw-fish").then_some(true)
    }
    /// With the button held, what is in the hand is thrown again as soon as it can be.
    fn throw_on(&mut self) {
        let pl = &self.s.player;
        let Some(i) = pl.throwing else { return };
        if pl.hand.get() != Some(i) || pl.down.is_some() { self.s.player.throwing = None; return; }
        // Fish and cliff explosives have their own say in when they go; only what can be thrown now is.
        if !pl.aim_world || pl.throw_wait > 0 { return; }
        self.use_hand();
    }
    pub fn use_hand(&mut self) -> bool {
        let p = self.p.clone();
        let Some(i) = self.s.player.hand.get() else { return false };
        if Some(i) == p.combat.repair_item { self.s.player.left = true; return true; }
        if self.use_on_land() { return true; }
        let Some(c) = p.combat.capsule_of[i as usize].clone() else { return false };
        let (x, y) = self.s.player.aim;
        if c.cliffs && !self.s.world.get(self.entity_under(x, y)).map_or(false, |e| p.ents[e.p as usize].kind == Kind::Cliff) { self.say("That only works on cliffs"); return true; }
        let d = self.dist_to(x, y);
        if d > c.range * T { self.say("Too far away to throw"); return true; }
        if self.s.player.throw_wait > 0 { return true; }
        self.s.player.throw_wait = (60_000 / c.per_second.max(1)) as i32;
        self.s.player.hand.n -= 1;
        self.refill_hand(i);
        let t = self.s.world.tick;
        let from = (self.s.player.x, self.s.player.y);
        self.s.combat.shots.push(Shot { from, to: (x, y), start: t, land: t + (d / 70 + 15) as u64, by: None, fuel: 0, what: Some(i), pct: 100, foe: None, dry: false });
        true
    }
    pub fn refill_hand(&mut self, i: Id) { if self.s.player.hand.n == 0 { self.s.player.hand = self.s.player.draw(i, self.p.stack(i)); } }

    /// Holding a repair pack on something damaged mends it, using the pack up.
    fn repair_tick(&mut self) {
        let p = self.p.clone();
        let pl = &self.s.player;
        if !pl.left || !pl.aim_world || pl.down.is_some() || pl.hand.get().is_none() || pl.hand.get() != p.combat.repair_item { return; }
        let id = self.entity_under(pl.aim.0, pl.aim.1);
        if let Some(c) = self.car_under(pl.aim.0, pl.aim.1) {
            if !self.car_in_reach(c) { self.say("Too far away to repair"); return; }
            let k = self.mend_car(c, p.combat.repair.per_tick);
            return self.use_pack(k);
        }
        if let Some(c) = self.coach_under(pl.aim.0, pl.aim.1) {
            if !self.car_near(c) { self.say("Too far away to repair"); return; }
            let k = self.mend_coach(c, p.combat.repair.per_tick);
            return self.use_pack(k);
        }
        let Some(e) = self.s.world.get(id) else { return };
        if !self.is_ours(e) || !self.s.world.hurt.contains_key(&id) { return; }
        if !self.in_reach(id) { self.say("Too far away to repair"); return; }
        let k = self.mend(id, p.combat.repair.per_tick);
        self.use_pack(k);
    }
    fn use_pack(&mut self, k: i64) {
        let p = self.p.clone();
        self.s.player.pack_used += k;
        if self.s.player.pack_used >= p.combat.repair.per_pack { self.s.player.pack_used = 0; let i = self.s.player.hand.item; self.s.player.hand.n -= 1; self.refill_hand(i); }
    }

    /// Does the player sit in a vehicle or on a train, which then takes the blows?
    pub fn seated(&self) -> bool { self.s.garage.riding.is_some() || self.s.trains.rider.is_some() }
    /// Harm to the player, vehicles and trains within `r` of a point. Who sits in one is not hit besides it.
    pub fn hurt_there(&mut self, x: i32, y: i32, r: i32, harm: Harm, d: i64) {
        if !self.seated() && self.dist_to(x, y) <= r { self.hurt_player(harm, d); }
        self.hurt_cars(x, y, r, harm, d);
        // Robots fly over explosions, but not over fire and acid.
        if matches!(harm, Harm::Fire | Harm::Acid) {
            let near = |q: &&crate::robots::Robot| ((q.x / 256) as i32 - x).abs().max(((q.y / 256) as i32 - y).abs()) <= r;
            let hit: Vec<u32> = self.s.robots.list.iter().chain(&self.s.garage.squad).filter(near).map(|q| q.id).collect();
            for id in hit { self.hurt_robot(id, harm, d); }
        }
    }
    pub fn hurt_player(&mut self, harm: Harm, d: i64) {
        if let Some(id) = self.s.garage.riding { return self.hurt_car(id, harm, d); }
        if let Some(id) = self.s.trains.rider { return self.hurt_coach(id, harm, d); }
        let most = self.p.combat.player.health;
        if self.s.player.down.is_some() || most == 0 { return; }
        let t = self.s.world.tick;
        let pl = &mut self.s.player;
        let d = pl.armor.get().and_then(|i| self.p.combat.armor_of[i as usize]).map_or(d, |r| r.apply(harm, d));
        let d = self.s.garage.suit.soak(&self.p, d);
        let pl = &mut self.s.player;
        if d <= 0 { return; }
        pl.harm += d; pl.hurt_at = t;
        if pl.harm >= most { self.fall(); }
    }
    pub fn player_health(&self) -> (i64, i64) { let m = self.p.combat.player.health; ((m - self.s.player.harm).max(0), m) }
    fn life_tick(&mut self) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let r = &p.combat.player;
        self.s.combat.corpses.retain(|c| c.items.iter().any(|s| s.n > 0));
        match self.s.player.down {
            Some(at) => if t >= at { self.rise(); },
            None => if self.s.player.harm > 0 && t >= self.s.player.hurt_at + r.regen_after { self.s.player.harm = (self.s.player.harm - r.regen / 60).max(0); },
        }
    }
    /// The character dies: everything carried stays in the body until it is fetched.
    fn fall(&mut self) {
        let t = self.s.world.tick;
        let r = self.p.combat.player.respawn;
        let carried: Vec<Stack> = self.s.player.inv.iter_mut().map(std::mem::take).collect();
        let armor = self.undress();
        let p = self.p.clone();
        let pl = &mut self.s.player;
        let mut items: Vec<Stack> = carried.into_iter().chain([pl.hand]).chain([armor]).chain(pl.guns).chain((0..3).flat_map(|i| crate::rounds::join(&p, pl.f.ammo[i], pl.f.open_mag[i])).collect::<Vec<_>>()).chain(pl.logi.trash.iter().copied()).filter(|s| s.n > 0).collect();
        for (k, j) in pl.jobs.drain(..).enumerate() { items.extend(j.used.iter().chain(j.lent.iter().filter(|_| k == 0)).map(|u| Stack::new(u.0, u.1))); }
        for s in pl.inv.iter_mut().chain(&mut pl.logi.trash) { s.n = 0; }
        pl.hand.n = 0; pl.armor = Stack::default(); pl.guns = Default::default(); pl.ammo = Default::default(); pl.open_mag = Default::default(); pl.gun = 0;
        pl.left = false; pl.right = false; pl.mining = None; pl.trigger = None; pl.throwing = None; pl.walking = false; pl.shot_slow = (100, 0); pl.slow = (100, 0); pl.acid = (0, 0);
        pl.down = Some(t + r);
        let (x, y) = (pl.x, pl.y);
        let asked = std::mem::take(&mut self.s.player.logi.on);
        self.s.combat.corpses.push(Corpse { x, y, items, asked });
        self.s.combat.deaths += 1;
        self.tell("You died. Your things stay in your body until you fetch them");
    }
    pub(crate) fn rise(&mut self) {
        let p = self.p.clone();
        let (sx, sy) = self.s.world.start;
        let mut spot = (sx, sy);
        'find: for r in 0..40 { for dy in -r..=r { for dx in -r..=r { if i32::max(dx, -dx).max(i32::max(dy, -dy)) == r && !self.s.combat.pools.iter().any(|o| crate::ordnance::dist((o.x, o.y), ((sx + dx) * T + T / 2, (sy + dy) * T + T / 2)) <= (o.r + T) as i64) && !self.solid((sx + dx) * T + T / 2, (sy + dy) * T + T / 2) { spot = (sx + dx, sy + dy); break 'find; } } } }
        let pl = &mut self.s.player;
        pl.x = spot.0 * T + T / 2; pl.y = spot.1 * T + T / 2; pl.harm = 0; pl.down = None;
        for (k, n) in &p.combat.player.kit { if let Some(i) = p.find_item(k) { let took = self.equip(i, *n); if took < *n { self.s.player.add(&p, i, n - took); } } }
        // Ammunition can come before the gun it is for.
        self.load_up();
    }
    /// Move carried guns, then ammunition, into empty slots: at the start and after coming back.
    pub fn load_up(&mut self) {
        let p = self.p.clone();
        for i in 0..p.items.len() { if p.combat.gun_of[i].is_some() && self.s.player.count(i as Id) > 0 && self.s.player.guns.iter().all(|g| g.n == 0 || g.item != i as Id) { let k = self.equip(i as Id, 1); self.s.player.take(i as Id, k); } }
        for i in 0..p.items.len() { if p.combat.armor_of[i].is_some() && self.s.player.armor.n == 0 && self.s.player.count(i as Id) > 0 { let k = self.equip(i as Id, 1); self.s.player.take(i as Id, k); } }
        for i in 0..p.items.len() { if p.combat.ammo_of[i].is_some() { let n = self.s.player.count(i as Id); if n > 0 { self.arm(i as Id, n); } } }
    }
    /// The body under the pointer, if it is close enough to take things from.
    pub fn corpse_under(&self) -> Option<usize> { let (x, y) = self.s.player.aim; self.s.combat.corpses.iter().position(|c| (c.x - x).abs() < T * 3 / 4 && (c.y - y).abs() < T * 3 / 4) }
    pub fn body_at(&self, at: (i32, i32)) -> Option<usize> { self.s.combat.corpses.iter().position(|c| (c.x, c.y) == at) }
    /// A click on a stack in the open body: into the hand, half of it with the right button, or with Shift into the
    /// inventory, and with Ctrl everything of its kind.
    pub fn body_click(&mut self, at: (i32, i32), i: usize, right: bool, shift: bool, ctrl: bool) {
        let Some(k) = self.body_at(at) else { return };
        let p = self.p.clone();
        let Some(s) = self.s.combat.corpses[k].items.get(i).copied().filter(|s| s.n > 0) else { return };
        let half = |n: u32| if right { (n + 1) / 2 } else { n };
        if shift || ctrl {
            for j in 0..self.s.combat.corpses[k].items.len() {
                let o = self.s.combat.corpses[k].items[j];
                if o.n == 0 || if ctrl { o.item != s.item } else { j != i } { continue; }
                let n = self.s.player.stow(&p, o.some(half(o.n)));
                if n < half(o.n) { self.say("Inventory is full"); }
                self.s.combat.corpses[k].items[j].n -= n;
            }
            self.load_up();
        } else {
            if self.s.player.hand.n > 0 { self.say("Things can only be taken out of a body"); return; }
            self.s.player.tool = crate::plans::Tool::None;
            let n = half(s.n);
            self.s.player.hand = s.some(n);
            self.s.combat.corpses[k].items[i].n -= n;
        }
        let c = &mut self.s.combat.corpses[k];
        c.items.retain(|s| s.n > 0);
        if c.items.is_empty() { if self.s.combat.corpses.remove(k).asked { self.s.player.logi.on = true; } }
    }
    /// Mining a body takes back what fits.
    pub fn loot(&mut self) -> bool {
        let Some(k) = self.corpse_under() else { return false };
        let p = self.p.clone();
        let (x, y) = (self.s.combat.corpses[k].x, self.s.combat.corpses[k].y);
        if self.dist_to(x, y) > p.character.reach * T { self.say("Too far away to reach"); return true; }
        let mut items = std::mem::take(&mut self.s.combat.corpses[k].items);
        // The armor first: its slots may be needed for the rest.
        if self.s.player.armor.n == 0 { if let Some(s) = items.iter_mut().find(|s| s.n > 0 && p.combat.armor_of[s.item as usize].is_some()) { s.n -= 1; let i = s.item; self.put_on(i); } }
        for s in items.iter_mut() { s.n -= self.s.player.stow(&p, *s); }
        items.retain(|s| s.n > 0);
        if !items.is_empty() { self.say("Inventory is full"); }
        if items.is_empty() && self.s.combat.corpses[k].asked { self.s.player.logi.on = true; }
        self.s.combat.corpses[k].items = items;
        self.s.player.right = false;
        self.load_up();
        true
    }
}

const TIGHT: &str = "Cannot remove armor: what you carry would not fit without its slots";

/// The fighting side of the player.
#[derive(Clone, Serialize, Deserialize)]
pub struct Fighter {
    pub guns: [Stack; 3], pub ammo: [Stack; 3], /** The magazine in use for each gun, with the shots left in it. */ pub open_mag: [Stack; 3], pub gun: usize, #[serde(default)] pub armor: Stack,
    /// The trigger is held; true for shooting only what is under the pointer.
    pub trigger: Option<bool>, pub gun_wait: i64, pub throw_wait: i32,
    /// Health lost, in thousandths, and when it was last hurt.
    pub harm: i64, pub hurt_at: u64,
    /// Dead until this tick.
    pub down: Option<u64>,
    /// Walking speed in percent, and until when.
    pub slow: (i64, u64), pub speed: (i32, i32), pub pack_used: i64,
    /// Acid sticking to the character: its harm a second, and until when.
    #[serde(default)] pub acid: (i64, u64),
    /// Shooting slows whoever shoots: walking speed in percent, and until when.
    #[serde(default)] pub shot_slow: (i64, u64),
    /// What is thrown again and again while the button is held.
    #[serde(default)] pub throwing: Option<Id>,
}
impl Default for Fighter { fn default() -> Fighter { Fighter { guns: Default::default(), ammo: Default::default(), open_mag: Default::default(), gun: 0, armor: Stack::default(), trigger: None, gun_wait: 0, throw_wait: 0, harm: 0, hurt_at: 0, down: None, slow: (100, 0), speed: (0, 0), pack_used: 0, acid: (0, 0), shot_slow: (100, 0), throwing: None } } }

impl Game {
    /// A click on the gun rack: swap with the hand, or send what is there back to the inventory.
    pub fn rack_click(&mut self, i: usize, gun: bool, away: bool) {
        let p = self.p.clone();
        // The magazine in use goes with the rest of its stack.
        let h = self.s.player.hand;
        if !gun && (away || h.n == 0 || p.shots(h.item) > 0 && self.s.player.f.ammo[i].get().or(self.s.player.f.open_mag[i].get()) != Some(h.item)) { self.unchamber(i); }
        let pl = &mut self.s.player;
        let s = if gun { pl.f.guns[i] } else { pl.f.ammo[i] };
        let set = |pl: &mut crate::player::Player, v: Stack| if gun { pl.guns[i] = v } else { pl.ammo[i] = v };
        if away { if s.n > 0 { let k = pl.stow(&p, s); set(pl, s.some(s.n - k)); } return; }
        let h = pl.hand;
        if h.n == 0 { if s.n > 0 { pl.hand = s; set(pl, Stack::default()); } else if gun && pl.guns[i].n > 0 { pl.gun = i; } return; }
        if gun {
            if p.combat.gun_of[h.item as usize].is_none() { self.say("Only guns go there"); return; }
            if s.n > 0 && h.n > 1 { return; }
            set(pl, Stack::new(h.item, 1)); pl.hand.n -= 1; if s.n > 0 { pl.hand = s; }
        } else {
            let Some(a) = p.combat.ammo_of[h.item as usize] else { self.say("Only ammunition goes there"); return };
            if pl.guns[i].get().and_then(|g| p.combat.gun_of[g as usize]).map_or(false, |g| g.fits != a.fits) { self.say("That ammunition does not fit this gun"); return; }
            if s.n > 0 && s.item != h.item { set(pl, h); pl.hand = s; return; }
            let k = h.n.min(p.stack(h.item) - s.n.min(p.stack(h.item))); let mut all = s; all.pour(h, k); set(pl, all); pl.hand.n -= k;
        }
    }
    /// A click on the armor slot.
    pub fn armor_click(&mut self, away: bool) {
        let p = self.p.clone();
        let pl = &mut self.s.player;
        let (h, s) = (pl.hand, pl.armor);
        if away { if s.n > 0 { if self.can_undress(1) { let a = self.undress(); self.s.player.add(&p, a.item, 1); } else { self.say(TIGHT); } } return; }
        if h.n > 0 && p.combat.armor_of[h.item as usize].is_none() { self.say("Only armor goes there"); return; }
        if h.n > 1 || (h.n == 0 && s.n == 0) { return; }
        // What is carried has to fit into the slots that are left.
        let more = h.get().map_or(0, |i| p.items[i as usize].inventory);
        if s.n > 0 && pl.inv.iter().filter(|s| s.n == 0).count() + more < p.items[s.item as usize].inventory { self.say(TIGHT); return; }
        self.s.player.hand = Stack::default();
        if s.n > 0 && more > 0 { let n = self.s.player.inv.len() + more; self.s.player.inv.resize(n, Stack::default()); let old = self.undress(); let n = self.s.player.inv.len() - more; self.s.player.inv.truncate(n); self.put_on(h.item); self.s.player.hand = old; }
        else { if s.n > 0 { self.s.player.hand = self.undress(); } if h.n > 0 { self.put_on(h.item); } }
    }
    pub fn combat_report(&self) -> serde_json::Value {
        let c = &self.s.combat;
        serde_json::json!({ "evolution": c.evolution() as f64 / 1000.0, "pollution_made": c.made_total / UNIT, "kills": c.kills, "lost": c.lost, "deaths": c.deaths, "attacks": c.attacks, "creatures": c.units.len(), "nests": c.nests.len(), "health": self.player_health().0 / 1000 })
    }
}
