//! Turrets, the player's guns and grenades, acid and blasts, repair, and being hurt, dying and starting again.
use crate::combat::*;
use crate::creatures::*;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// Anything that can be aimed at.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Foe { Unit(u32), Ent(u32) }

impl Game {
    /// Keep the short list of turrets and radars in step with what is built.
    fn list_guns(&mut self) {
        if self.guns.0 == self.s.world.version { return; }
        let p = self.p.clone();
        // Nests can also go without a fight, when a map is prepared.
        let w = &self.s.world;
        let is = |id: &u32, k: Kind| w.get(*id).map_or(false, |e| p.ents[e.p as usize].kind == k);
        self.s.combat.nests.retain(|i| is(i, Kind::Nest)); self.s.combat.worms.retain(|i| is(i, Kind::Worm));
        self.guns = (self.s.world.version, self.s.world.iter().filter(|e| matches!(p.ents[e.p as usize].kind, Kind::Turret | Kind::Radar)).map(|e| e.id).collect());
    }

    pub fn weapons_tick(&mut self) {
        self.list_guns();
        self.turrets_tick();
        self.shots_tick();
        self.gun_tick();
        self.repair_tick();
        self.life_tick();
        self.bury();
    }

    /// The nearest creature, nest or worm within `range` (in 1/256 tiles) of a point.
    fn nearest_foe(&self, x: i32, y: i32, range: i32) -> Option<(i64, Foe)> {
        let c = &self.s.combat;
        let mut best: Option<(i64, Foe)> = None;
        for u in &c.units {
            if u.health <= 0 || (u.x - x).abs() > range || (u.y - y).abs() > range { continue; }
            let d = ((u.x - x) as i64).pow(2) + ((u.y - y) as i64).pow(2);
            if d <= (range as i64).pow(2) && best.map_or(true, |b| d < b.0) { best = Some((d, Foe::Unit(u.id))); }
        }
        for id in c.worms.iter().chain(&c.nests) { if let Some(e) = self.s.world.get(*id) {
            if (e.x * T - x).abs() > range + 6 * T || (e.y * T - y).abs() > range + 6 * T { continue; }
            let d = (gap(x, y, (e.x, e.y, e.w, e.h)) as i64).pow(2);
            if d <= (range as i64).pow(2) && best.map_or(true, |b| d < b.0) { best = Some((d, Foe::Ent(*id))); }
        } }
        best
    }
    fn foe_at(&self, f: Foe) -> Option<(i32, i32)> { match f { Foe::Unit(id) => self.s.combat.unit(id).filter(|u| u.health > 0).map(|u| (u.x, u.y)), Foe::Ent(id) => self.s.world.get(id).filter(|e| !self.is_ours(e)).map(|e| (e.cx2() * T / 2, e.cy2() * T / 2)) } }
    fn hurt_foe(&mut self, f: Foe, harm: Harm, d: i64) {
        match f {
            Foe::Ent(id) => self.hurt_entity(id, harm, d),
            Foe::Unit(id) => { let p = self.p.clone(); if let Ok(i) = self.s.combat.units.binary_search_by_key(&id, |u| u.id) { let u = &mut self.s.combat.units[i]; u.health -= p.combat.units[u.kind as usize].resist.apply(harm, d); if u.nest != 0 && u.mode == Mode::Rest { let (x, y) = (u.x / T, u.y / T); self.call_help(x, y); } } }
        }
    }

    /// Turrets: `held` is the open magazine, with the shots left in it; `slots[0]` the spare ones; `cursor` and `pair` the target
    /// (a creature or an entity); `phase` the way the gun points, in sixteenths; `prog` time until the next shot.
    fn turrets_tick(&mut self) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let r = p.combat.turret;
        let range = r.range * T + T;
        let any = !self.s.combat.units.is_empty();
        for id in self.guns.1.clone() {
            let Some(e) = self.s.world.get(id) else { continue };
            if p.ents[e.p as usize].kind != Kind::Turret { continue; }
            let (x, y) = (e.cx2() * T / 2, e.cy2() * T / 2);
            let empty = e.held.n == 0 && e.slots[0].n == 0;
            let mut foe = if e.cursor != 0 { Some(Foe::Unit(e.cursor)) } else if e.pair != 0 { Some(Foe::Ent(e.pair)) } else { None };
            let mut at = foe.and_then(|f| self.foe_at(f)).filter(|a| { let d = ((a.0 - x) as i64).pow(2) + ((a.1 - y) as i64).pow(2); d <= (range as i64 + if matches!(foe, Some(Foe::Ent(_))) { 3 * T as i64 } else { 0 }).pow(2) });
            if at.is_none() {
                foe = None;
                if (t + id as u64) % 10 == 0 && (any || t % 60 < 10) { foe = self.nearest_foe(x, y, range).map(|f| f.1); at = foe.and_then(|f| self.foe_at(f)); }
            }
            if empty && at.is_some() { self.alarm(x, y, Alarm::NoAmmo); }
            let e = self.s.world.get_mut(id).unwrap();
            (e.cursor, e.pair) = match foe { Some(Foe::Unit(u)) => (u, 0), Some(Foe::Ent(k)) => (0, k), None => (0, 0) };
            e.status = if empty { Status::NoAmmo } else if at.is_some() { Status::Working } else { Status::Idle };
            if e.prog > 0 { e.prog -= r.per_second * (100 + self.s.combat.rate_pct); }
            let Some((ax, ay)) = at else { continue };
            let want = way16(ax - x, ay - y) as i32;
            let turn = (want - e.phase).rem_euclid(16);
            if turn != 0 && t % 2 == 0 { e.phase = (e.phase + if turn <= 8 { 1 } else { -1 }).rem_euclid(16); }
            if empty || turn.min(16 - turn) > 1 || e.prog > 0 { continue; }
            if e.held.n == 0 { let s = e.slots[0]; e.slots[0].n -= 1; e.held = Stack::new(s.item, p.combat.ammo_of[s.item as usize].map_or(1, |a| a.shots)); }
            let ammo = p.combat.ammo_of[e.held.item as usize].map_or(0, |a| a.damage);
            e.held.n -= 1;
            e.prog += 6000;
            let c = &mut self.s.combat;
            let d = ammo * (100 + c.bullet_pct) / 100 * (100 + c.turret_pct) / 100;
            c.show(x, y, t, Show::Tracer { x: ax, y: ay });
            self.hurt_foe(foe.unwrap(), Harm::Physical, d);
        }
    }

    // ---- things in flight ----

    fn shots_tick(&mut self) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let landed: Vec<Shot> = self.s.combat.shots.iter().filter(|s| t >= s.land).cloned().collect();
        self.s.combat.shots.retain(|s| t < s.land);
        for s in landed {
            let (x, y) = s.to;
            let Some((worm, k)) = s.by else { self.blast(x, y, p.combat.grenade.radius_x100 * T / 100, p.combat.grenade.damage); continue };
            let q = if worm { &p.combat.worms[k as usize] } else { &p.combat.units[k as usize] };
            let a = q.acid.as_ref().unwrap();
            let r = a.radius_x100 * T / 100;
            for id in self.ours_within(x, y, r) { self.hurt_entity(id, Harm::Acid, q.damage); }
            if self.dist_to(x, y) <= r { self.hurt_player(Harm::Acid, q.damage); }
            self.s.combat.show(x, y, t, Show::Burst { r: r / 2 });
            self.s.combat.pools.retain(|o| (o.x - x).abs().max((o.y - y).abs()) > r / 2);
            self.s.combat.pools.push(Pool { x, y, r, until: t + 32 * 60, harm: a.pool, slow: a.slow_pct });
        }
        self.s.combat.pools.retain(|o| t < o.until);
        // Standing in acid burns and slows; the strongest puddle counts.
        let (px, py) = (self.s.player.x, self.s.player.y);
        let mut worst: Option<(i64, i64)> = None;
        for o in &self.s.combat.pools { if ((o.x - px) as i64).pow(2) + ((o.y - py) as i64).pow(2) <= (o.r as i64).pow(2) && worst.map_or(true, |w| o.harm > w.0) { worst = Some((o.harm, o.slow)); } }
        if let Some((h, slow)) = worst { if self.s.player.down.is_none() { self.s.player.slow = (slow, t + 120); if t % 6 == 0 { self.hurt_player(Harm::Acid, h / 10); } } }
        if self.s.player.slow.1 < t { self.s.player.slow = (100, 0); }
    }
    fn ours_within(&self, x: i32, y: i32, r: i32) -> Vec<u32> {
        let mut v = vec![];
        for ty in (y - r).div_euclid(T)..=(y + r).div_euclid(T) { for tx in (x - r).div_euclid(T)..=(x + r).div_euclid(T) { if let Some(e) = self.s.world.at(tx, ty) { if self.is_ours(e) && !v.contains(&e.id) && gap(x, y, (e.x, e.y, e.w, e.h)) <= r { v.push(e.id); } } } }
        v
    }
    /// A grenade hurts everything around it, the thrower's own things and the thrower included.
    fn blast(&mut self, x: i32, y: i32, r: i32, d: i64) {
        let t = self.s.world.tick;
        self.s.combat.show(x, y, t, Show::Burst { r });
        let units: Vec<u32> = self.s.combat.units.iter().filter(|u| ((u.x - x) as i64).pow(2) + ((u.y - y) as i64).pow(2) <= (r as i64).pow(2)).map(|u| u.id).collect();
        for u in units { self.hurt_foe(Foe::Unit(u), Harm::Explosion, d); }
        let mut ids = vec![];
        for ty in (y - r).div_euclid(T)..=(y + r).div_euclid(T) { for tx in (x - r).div_euclid(T)..=(x + r).div_euclid(T) { if let Some(e) = self.s.world.at(tx, ty) { if !ids.contains(&e.id) && gap(x, y, (e.x, e.y, e.w, e.h)) <= r { ids.push(e.id); } } } }
        for id in ids { self.hurt_entity(id, Harm::Explosion, d); }
        if self.dist_to(x, y) <= r { self.hurt_player(Harm::Explosion, d); }
    }

    // ---- the player ----

    /// Hold the trigger down: at whatever is nearest the pointer, or only at what is under it.
    fn gun_tick(&mut self) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let pl = &mut self.s.player;
        if pl.gun_wait > 0 { pl.gun_wait -= 60 * (100 + self.s.combat.rate_pct); }
        if pl.throw_wait > 0 { pl.throw_wait -= 1; }
        let Some(precise) = pl.trigger else { return };
        if pl.down.is_some() { return; }
        let k = pl.gun;
        let Some(g) = pl.guns[k].get().and_then(|i| p.combat.gun_of[i as usize]) else { self.say("You have no gun in this slot. C changes to the next one"); return };
        if pl.gun_wait > 0 { return; }
        if pl.open_mag[k].n == 0 && pl.ammo[k].n == 0 {
            // Out of ammunition: load the best kind carried.
            let best = (0..p.items.len() as Id).filter(|i| p.combat.ammo_of[*i as usize].is_some() && pl.count(*i) > 0).max_by_key(|i| p.combat.ammo_of[*i as usize].unwrap().damage);
            let Some(i) = best else { self.say("No ammunition"); return };
            let n = pl.take(i, 10); pl.ammo[k] = Stack::new(i, n);
        }
        let (x, y) = (self.s.player.x, self.s.player.y);
        let (ax, ay) = self.s.player.aim;
        let range = g.range * T;
        let foe = if precise { self.foe_under(ax, ay) } else {
            // The one closest to the pointer among those in range.
            let c = &self.s.combat;
            let near = |fx: i32, fy: i32| ((fx - x) as i64).pow(2) + ((fy - y) as i64).pow(2) <= (range as i64).pow(2);
            let to = |fx: i32, fy: i32| ((fx - ax) as i64).pow(2) + ((fy - ay) as i64).pow(2);
            let a = c.units.iter().filter(|u| u.health > 0 && near(u.x, u.y)).map(|u| (to(u.x, u.y), Foe::Unit(u.id))).min_by_key(|k| k.0);
            let b = c.worms.iter().chain(&c.nests).filter_map(|i| self.s.world.get(*i)).filter(|e| gap(x, y, (e.x, e.y, e.w, e.h)) <= range).map(|e| ((gap(ax, ay, (e.x, e.y, e.w, e.h)) as i64).pow(2), Foe::Ent(e.id))).min_by_key(|k| k.0);
            match (a, b) { (Some(a), Some(b)) => Some(if a.0 <= b.0 { a.1 } else { b.1 }), (a, b) => a.or(b).map(|k| k.1) }
        };
        let Some(foe) = foe else { return };
        let Some((fx, fy)) = self.foe_at(foe) else { return };
        let far = match foe { Foe::Ent(id) => { let e = self.s.world.get(id).unwrap(); self.dist_ent(e) } _ => self.dist_to(fx, fy) };
        if far > range { self.say("Too far away to shoot"); return; }
        let pl = &mut self.s.player;
        if pl.open_mag[k].n == 0 { let i = pl.ammo[k].item; pl.ammo[k].n -= 1; pl.open_mag[k] = Stack::new(i, p.combat.ammo_of[i as usize].map_or(1, |a| a.shots)); }
        let d = p.combat.ammo_of[pl.open_mag[k].item as usize].map_or(0, |a| a.damage) * (100 + self.s.combat.bullet_pct) / 100;
        pl.open_mag[k].n -= 1;
        pl.gun_wait += 360_000 / g.per_second.max(1);
        if !pl.walking { pl.face = way8(fx - x, fy - y); }
        self.s.combat.show(x, y - T / 2, t, Show::Tracer { x: fx, y: fy });
        self.hurt_foe(foe, Harm::Physical, d);
    }
    /// The enemy under a world position.
    pub fn foe_under(&self, x: i32, y: i32) -> Option<Foe> {
        let p = &self.p;
        let u = self.s.combat.units.iter().filter(|u| u.health > 0).map(|u| { let r = p.combat.units[u.kind as usize].scale * T / 180; ((u.x - x).abs().max((u.y - T / 6 - y).abs()), r, u.id) }).filter(|k| k.0 <= k.1).min();
        if let Some(k) = u { return Some(Foe::Unit(k.2)); }
        let e = self.s.world.get(self.entity_under(x, y))?;
        if matches!(p.ents[e.p as usize].kind, Kind::Nest | Kind::Worm) { Some(Foe::Ent(e.id)) } else { None }
    }
    pub fn next_gun(&mut self) { let pl = &mut self.s.player; for k in 1..=3 { let i = (pl.gun + k) % 3; if pl.guns[i].n > 0 { pl.gun = i; break; } } }

    /// Put a gun or ammunition where it is used from. Returns how many were taken.
    pub fn equip(&mut self, item: Id, n: u32) -> u32 {
        let p = self.p.clone();
        let pl = &mut self.s.player;
        if p.combat.gun_of[item as usize].is_some() { if let Some(s) = pl.guns.iter_mut().find(|s| s.n == 0) { *s = Stack::new(item, 1); return 1; } return 0; }
        if p.combat.ammo_of[item as usize].is_none() { return 0; }
        let cap = p.stack(item);
        for i in (0..3).filter(|i| pl.guns[*i].n > 0).collect::<Vec<_>>() { let s = &mut pl.ammo[i]; if s.n == 0 || s.item == item { let k = n.min(cap - s.n); if k > 0 { *s = Stack::new(item, s.n + k); return k; } } }
        0
    }

    /// A left click on the world with a grenade or a repair pack in hand. True if that is what the click was for.
    pub fn use_hand(&mut self) -> bool {
        let p = self.p.clone();
        let Some(i) = self.s.player.hand.get() else { return false };
        if Some(i) == p.combat.repair_item { self.s.player.left = true; return true; }
        if Some(i) != p.combat.grenade_item { return false; }
        let (x, y) = self.s.player.aim;
        let d = self.dist_to(x, y);
        if d > p.combat.grenade.range * T { self.say("Too far away to throw"); return true; }
        if self.s.player.throw_wait > 0 { return true; }
        self.s.player.throw_wait = 30;
        self.s.player.hand.n -= 1;
        self.refill_hand(i);
        let t = self.s.world.tick;
        let from = (self.s.player.x, self.s.player.y);
        self.s.combat.shots.push(Shot { from, to: (x, y), start: t, land: t + (d / 70 + 15) as u64, by: None });
        true
    }
    fn refill_hand(&mut self, i: Id) { if self.s.player.hand.n == 0 { let k = self.s.player.take(i, self.p.stack(i)); self.s.player.hand = Stack::new(i, k); } }

    /// Holding a repair pack on something damaged mends it, using the pack up.
    fn repair_tick(&mut self) {
        let p = self.p.clone();
        let pl = &self.s.player;
        if !pl.left || !pl.aim_world || pl.down.is_some() || pl.hand.get().is_none() || pl.hand.get() != p.combat.repair_item { return; }
        let id = self.entity_under(pl.aim.0, pl.aim.1);
        let Some(e) = self.s.world.get(id) else { return };
        if !self.is_ours(e) || !self.s.world.hurt.contains_key(&id) { return; }
        if !self.in_reach(id) { self.say("Too far away to repair"); return; }
        let k = self.mend(id, p.combat.repair.per_tick);
        self.s.player.pack_used += k;
        if self.s.player.pack_used >= p.combat.repair.per_pack { self.s.player.pack_used = 0; let i = self.s.player.hand.item; self.s.player.hand.n -= 1; self.refill_hand(i); }
    }

    pub fn hurt_player(&mut self, _harm: Harm, d: i64) {
        let most = self.p.combat.player.health;
        if self.s.player.down.is_some() || most == 0 { return; }
        let t = self.s.world.tick;
        let pl = &mut self.s.player;
        pl.harm += d; pl.hurt_at = t;
        if pl.harm >= most { self.fall(); }
    }
    pub fn player_health(&self) -> (i64, i64) { let m = self.p.combat.player.health; ((m - self.s.player.harm).max(0), m) }
    fn life_tick(&mut self) {
        let p = self.p.clone();
        let t = self.s.world.tick;
        let r = &p.combat.player;
        self.s.combat.corpses.retain(|c| t < c.until && c.items.iter().any(|s| s.n > 0));
        match self.s.player.down {
            Some(at) => if t >= at { self.rise(); },
            None => if self.s.player.harm > 0 && t >= self.s.player.hurt_at + r.regen_after { self.s.player.harm = (self.s.player.harm - r.regen / 60).max(0); },
        }
    }
    /// The character dies: everything carried stays in the body for a quarter of an hour.
    fn fall(&mut self) {
        let t = self.s.world.tick;
        let r = self.p.combat.player.respawn;
        let pl = &mut self.s.player;
        let mut items: Vec<Stack> = pl.inv.iter().copied().chain([pl.hand]).chain(pl.guns).chain(pl.ammo).filter(|s| s.n > 0).collect();
        for j in pl.jobs.drain(..) { items.extend(j.used.iter().map(|u| Stack::new(u.0, u.1))); }
        for s in pl.inv.iter_mut() { s.n = 0; }
        pl.hand.n = 0; pl.guns = Default::default(); pl.ammo = Default::default(); pl.open_mag = Default::default(); pl.gun = 0;
        pl.left = false; pl.right = false; pl.mining = None; pl.trigger = None; pl.walking = false; pl.slow = (100, 0);
        pl.down = Some(t + r);
        let (x, y) = (pl.x, pl.y);
        self.s.combat.corpses.push(Corpse { x, y, items, until: t + 15 * 3600 });
        self.s.combat.deaths += 1;
        self.tell("You died. Your things stay in your body for 15 minutes");
    }
    fn rise(&mut self) {
        let p = self.p.clone();
        let (sx, sy) = self.s.world.start;
        let mut spot = (sx, sy);
        'find: for r in 0..40 { for dy in -r..=r { for dx in -r..=r { if i32::max(dx, -dx).max(i32::max(dy, -dy)) == r && !self.solid((sx + dx) * T + T / 2, (sy + dy) * T + T / 2) { spot = (sx + dx, sy + dy); break 'find; } } } }
        let pl = &mut self.s.player;
        pl.x = spot.0 * T + T / 2; pl.y = spot.1 * T + T / 2; pl.harm = 0; pl.down = None;
        for (k, n) in &p.combat.player.kit { if let Some(i) = p.find_item(k) { let took = self.equip(i, *n); if took < *n { self.s.player.add(&p, i, n - took); } } }
        // Ammunition can come before the gun it is for.
        self.load_up();
    }
    /// Move carried guns, then ammunition, into empty slots: at the start and after coming back.
    pub fn load_up(&mut self) {
        let p = self.p.clone();
        for i in 0..p.items.len() { if p.combat.gun_of[i].is_some() && self.s.player.count(i as Id) > 0 && self.s.player.guns.iter().all(|g| g.n == 0) { let k = self.equip(i as Id, 1); self.s.player.take(i as Id, k); } }
        for i in 0..p.items.len() { if p.combat.ammo_of[i].is_some() { let n = self.s.player.count(i as Id); if n > 0 { let k = self.equip(i as Id, n); self.s.player.take(i as Id, k); } } }
    }
    /// The body under the pointer, if it is close enough to take things from.
    pub fn corpse_under(&self) -> Option<usize> { let (x, y) = self.s.player.aim; self.s.combat.corpses.iter().position(|c| (c.x - x).abs() < T * 3 / 4 && (c.y - y).abs() < T * 3 / 4) }
    /// Mining a body takes back what fits.
    pub fn loot(&mut self) -> bool {
        let Some(k) = self.corpse_under() else { return false };
        let p = self.p.clone();
        let (x, y) = (self.s.combat.corpses[k].x, self.s.combat.corpses[k].y);
        if self.dist_to(x, y) > p.character.reach * T { self.say("Too far away to reach"); return true; }
        let mut items = std::mem::take(&mut self.s.combat.corpses[k].items);
        for s in items.iter_mut() { s.n -= self.s.player.add(&p, s.item, s.n); }
        items.retain(|s| s.n > 0);
        if !items.is_empty() { self.say("Inventory is full"); }
        self.s.combat.corpses[k].items = items;
        self.s.player.right = false;
        self.load_up();
        true
    }
}

/// The fighting side of the player.
#[derive(Clone, Serialize, Deserialize)]
pub struct Fighter {
    pub guns: [Stack; 3], pub ammo: [Stack; 3], /** The magazine in use for each gun, with the shots left in it. */ pub open_mag: [Stack; 3], pub gun: usize,
    /// The trigger is held; true for shooting only what is under the pointer.
    pub trigger: Option<bool>, pub gun_wait: i64, pub throw_wait: i32,
    /// Health lost, in thousandths, and when it was last hurt.
    pub harm: i64, pub hurt_at: u64,
    /// Dead until this tick.
    pub down: Option<u64>,
    /// Walking speed in percent, and until when.
    pub slow: (i64, u64), pub speed: (i32, i32), pub pack_used: i64,
}
impl Default for Fighter { fn default() -> Fighter { Fighter { guns: Default::default(), ammo: Default::default(), open_mag: Default::default(), gun: 0, trigger: None, gun_wait: 0, throw_wait: 0, harm: 0, hurt_at: 0, down: None, slow: (100, 0), speed: (0, 0), pack_used: 0 } } }

impl Game {
    /// A click on the gun rack: swap with the hand, or send what is there back to the inventory.
    pub fn rack_click(&mut self, i: usize, gun: bool, away: bool) {
        let p = self.p.clone();
        let pl = &mut self.s.player;
        let s = if gun { pl.f.guns[i] } else { pl.f.ammo[i] };
        let set = |pl: &mut crate::player::Player, v: Stack| if gun { pl.guns[i] = v } else { pl.ammo[i] = v };
        if away { if s.n > 0 { let k = pl.add(&p, s.item, s.n); set(pl, Stack::new(s.item, s.n - k)); } return; }
        let h = pl.hand;
        if h.n == 0 { if s.n > 0 { pl.hand = s; set(pl, Stack::default()); } else if gun && pl.guns[i].n > 0 { pl.gun = i; } return; }
        if gun {
            if p.combat.gun_of[h.item as usize].is_none() { self.say("Only guns go there"); return; }
            if s.n > 0 && h.n > 1 { return; }
            set(pl, Stack::new(h.item, 1)); pl.hand.n -= 1; if s.n > 0 { pl.hand = s; }
        } else {
            if p.combat.ammo_of[h.item as usize].is_none() { self.say("Only magazines go there"); return; }
            if s.n > 0 && s.item != h.item { set(pl, h); pl.hand = s; return; }
            let k = h.n.min(p.stack(h.item) - s.n.min(p.stack(h.item))); set(pl, Stack::new(h.item, s.n + k)); pl.hand.n -= k;
        }
    }
    pub fn combat_report(&self) -> serde_json::Value {
        let c = &self.s.combat;
        serde_json::json!({ "evolution": c.evolution() as f64 / 1000.0, "pollution_made": c.made_total / UNIT, "kills": c.kills, "lost": c.lost, "deaths": c.deaths, "attacks": c.attacks, "creatures": c.units.len(), "nests": c.nests.len(), "health": self.player_health().0 / 1000 })
    }
}
