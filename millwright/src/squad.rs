//! Personal roboports: construction robots that set out from whoever wears one, or from a vehicle that has one in its grid, with
//! what is carried there, and come back to it. They do the same work as a roboport's robots, in a square around their owner.
use crate::equipment::Grid;
use crate::plans::untile;
use crate::proto::*;
use crate::robots::*;
use crate::sim::Game;
use crate::vehicles::{Make, CAR};
use crate::world::*;
use std::collections::BTreeSet;

/// Work is handed out every so many ticks.
const BEAT: u64 = 10;
/// Watts one charger gives a robot.
const CHARGER: i64 = 1_000_000;
/// The owner of a robot: the character, or else a vehicle by its number.
const ME: u32 = 0;
/// Half tiles from a robot's coordinates.
const HALF: i32 = F / 2;

impl Game {
    /// The square, in tiles, that personal roboports in a grid cover: robots, side, chargers.
    pub fn port_of(&self, g: &Grid) -> (u32, i32, u32) {
        let v: Vec<&EquipP> = g.of(&self.p, "roboport").map(|k| k.1).collect();
        // Rounded to the nearest whole tile.
        let sum: i64 = v.iter().map(|q| (q.area as i64).pow(2)).sum();
        (v.iter().map(|q| q.robots).sum(), ((isqrt(sum * 4) + 1) / 2) as i32, v.iter().map(|q| q.chargers).sum())
    }
    fn owner_grid(&self, o: u32) -> Option<&Grid> { if o == ME { Some(&self.s.garage.suit) } else { self.car(o).map(|c| &c.grid) } }
    fn owner_at(&self, o: u32) -> (i32, i32) { let (x, y) = if o == ME { (self.s.player.x, self.s.player.y) } else { self.car(o).map_or((self.s.player.x, self.s.player.y), |c| c.at()) }; (x * (F / T), y * (F / T)) }
    fn owner_has(&self, o: u32, i: Id) -> u32 { if o == ME { self.s.player.inv.iter().filter(|s| s.n > 0 && s.item == i).map(|s| s.n).sum() } else { self.car(o).map_or(0, |c| c.count(i)) } }
    fn owner_take(&mut self, o: u32, i: Id, n: u32) -> Stack { if o == ME { self.s.player.draw(i, n) } else { self.car_mut(o).map_or(Stack::default(), |c| c.draw(i, n)) } }
    fn owner_add(&mut self, o: u32, s: Stack) -> u32 { let p = self.p.clone(); if o == ME { self.s.player.stow(&p, s) } else { self.car_mut(o).map_or(0, |c| { let n = c.open(); c.stow_in(&p, s, n) }) } }
    /// Whoever has a personal roboport that is switched on: a vehicle's always is.
    fn owners(&self) -> Vec<u32> {
        let has = |g: &Grid| g.has(&self.p, "roboport");
        let me = self.s.player.down.is_none() && !self.s.garage.port_off && has(&self.s.garage.suit);
        me.then_some(ME).into_iter().chain(self.s.garage.cars.iter().filter(|c| has(&c.grid)).map(|c| c.id)).collect()
    }

    pub fn squad_tick(&mut self) {
        let t = self.s.world.tick;
        if t % BEAT == 0 { for o in self.owners() { self.squad_send(o); } }
        if self.s.garage.squad.is_empty() { return; }
        let mut list = std::mem::take(&mut self.s.garage.squad);
        let mut bays: Vec<(u32, u32)> = vec![];
        list.retain_mut(|r| self.squad_robot(r, &mut bays));
        self.s.garage.squad = list;
    }
    /// One robot's tick. False when it is back in the inventory.
    fn squad_robot(&mut self, r: &mut Robot, bays: &mut Vec<(u32, u32)>) -> bool {
        if r.home != ME && self.car(r.home).is_none() { r.home = ME; }
        if let Job::Work(task) = r.job {
            let Some(to) = self.spot(task) else { r.job = Job::Rest; return true };
            if !self.fly(r, to) { return true; }
            if !matches!(task, Task::Mend(_)) && self.s.world.tick % 6 != 0 { return true; }
            self.refresh();
            if self.work(r, task) { r.job = Job::Rest; }
            return true;
        }
        let at = self.owner_at(r.home);
        if !self.fly(r, at) || (r.home == ME && self.s.player.down.is_some()) { return true; }
        // Back: what it carries first. What does not fit it goes on holding.
        if r.used > 0 { self.s.player.pack_used += r.used; r.used = 0; let per = self.p.combat.repair.per_pack; if self.s.player.pack_used >= per { self.s.player.pack_used -= per; if let Some(s) = r.load.first_mut() { s.n -= 1; } } }
        for s in &mut r.load { if s.n > 0 { s.n -= self.owner_add(r.home, *s); } }
        r.load.retain(|s| s.n > 0);
        if !r.load.is_empty() { if self.s.world.tick % 600 == 0 { self.say("Your robots cannot put down what they bring: there is no room left"); } return true; }
        let most = self.p.items[r.item as usize].robot.unwrap().battery;
        if r.energy < most {
            let n = self.owner_grid(r.home).map_or(0, |g| self.port_of(g).2);
            let k = match bays.iter_mut().find(|b| b.0 == r.home) { Some(b) => { b.1 += 1; b.1 } None => { bays.push((r.home, 1)); 1 } };
            // With no roboport left to charge at, it goes in as it is.
            if n > 0 { if k <= n { let want = (CHARGER / 60).min(most - r.energy); r.energy += self.port_draw(r.home, want); } if r.energy < most { return true; } }
        }
        self.owner_add(r.home, Stack::new(r.item, 1)) == 0
    }
    /// Energy out of the roboports' own store.
    fn port_draw(&mut self, o: u32, mut j: i64) -> i64 {
        let p = self.p.clone();
        let g = if o == ME { &mut self.s.garage.suit } else { match self.car_mut(o) { Some(c) => &mut c.grid, None => return 0 } };
        let all = j;
        for k in g.gear.iter_mut().filter(|k| p.items[k.id as usize].equip.as_ref().map_or(false, |q| q.kind == "roboport")) { let n = j.min(k.energy); k.energy -= n; j -= n; }
        all - j
    }
    /// Send robots out of an owner's inventory to whatever there is to do around it.
    fn squad_send(&mut self, o: u32) {
        let p = self.p.clone();
        let Some(robot) = (0..p.raw_items as Id).find(|i| p.items[*i as usize].robot.map_or(false, |q| q.builds)) else { return };
        let g = self.owner_grid(o).unwrap();
        let (_, side, _) = self.port_of(g);
        // Only roboports with a fifth of their charge let robots go.
        let most: u32 = g.of(&p, "roboport").filter(|k| k.0.energy * 5 >= k.1.store_kj * 1000).map(|k| k.1.robots).sum();
        let out = self.s.garage.squad.iter().filter(|r| r.home == o).count() as u32;
        let mut free = most.saturating_sub(out).min(self.owner_has(o, robot));
        if free == 0 { return; }
        // Not from something so fast that they could not keep up.
        let pace = if o == ME { let v = self.s.player.speed; isqrt((v.0 as i64).pow(2) + (v.1 as i64).pow(2)) * 256 } else { self.car(o).map_or(0, |c| c.speed.abs()) };
        let q = p.items[robot as usize].robot.unwrap();
        if pace > q.speed * (100 + self.s.robots.speed_pct) / 100 && (o != ME || self.s.garage.riding.is_some()) { return; }
        self.refresh();
        let at = self.owner_at(o);
        let l = &self.s.player.plans;
        let mut jobs: Vec<(i64, Task, Option<Id>, u32)> = vec![];
        let near = |cx: i32, cy: i32| { let (dx, dy) = ((cx * HALF - at.0) as i64, (cy * HALF - at.1) as i64); (dx.abs().max(dy.abs()) <= side as i64 * HALF as i64).then_some(dx * dx + dy * dy) };
        if let Some(pack) = p.combat.repair_item {
            for id in self.s.world.hurt.keys() { if let Some(e) = self.s.world.get(*id) { if self.is_ours(e) && !l.decon.contains_key(id) { if let Some(d) = near(e.cx2(), e.cy2()) { jobs.push((d, Task::Mend(*id), Some(pack), 1)); } } } }
            for c in self.s.garage.cars.iter().filter(|c| c.harm > 0 && !self.s.garage.marked.contains(&c.id)) { if let Some(d) = near(c.x * 2 / T, c.y * 2 / T) { jobs.push((d, Task::Mend(c.id | CAR), Some(pack), 1)); } }
        }
        for id in l.decon.keys() { if let Some(e) = self.s.world.get(*id) { if !matches!(p.ents[e.p as usize].kind, Kind::Nest | Kind::Worm) { if let Some(d) = near(e.cx2(), e.cy2()) { let bomb = if p.ents[e.p as usize].kind == Kind::Cliff { let Some(b) = self.blaster() else { continue }; Some(b) } else { None }; jobs.push((d, Task::Remove(*id), bomb, 1)); } } } }
        for (id, m) in &l.upgrade { if let (Some(i), Some(e)) = (p.ents[m.3 as usize].item, self.s.world.get(*id)) { if !l.decon.contains_key(id) { if let Some(d) = near(e.cx2(), e.cy2()) { jobs.push((d, Task::Upgrade(*id), Some(i), 1)); } } } }
        for (id, g) in &l.ghosts { let (w, h) = World::dims(&p, g.p, g.dir); if let (Some(i), Some(d)) = (p.ents[g.p as usize].item, near(2 * g.x + w, 2 * g.y + h)) { jobs.push((d, Task::Build(*id), Some(i), 1)); } }
        for (t, need) in self.coach_jobs() { if let Some(d) = self.coach_task(t).flatten().and_then(|q| near(q.0 * 2 / T, q.1 * 2 / T)) { jobs.push((d, t, need.map(|n| n.0), need.map_or(1, |n| n.1))); } }
        for id in l.wants.keys() { if let Some(e) = self.s.world.get(*id) { if let Some(d) = near(e.cx2(), e.cy2()) { let k = self.lacks(*id); if let Some(i) = k.first() { jobs.push((d, Task::Fill(*id), Some(*i), k.iter().filter(|x| *x == i).count() as u32)); } } } }
        for (id, o) in &l.orders { if let Some(d) = self.s.world.get(*id).and_then(|e| near(e.cx2(), e.cy2())) { if let Some((i, n)) = o.put.first() { jobs.push((d, Task::Bring(*id), Some(*i), *n)); } if !o.out.is_empty() { jobs.push((d, Task::Take(*id), None, 0)); } } }
        for (t, need, n, (x, y)) in self.car_jobs() { if let Some(d) = near(x * 2 / T, y * 2 / T) {
            // Its own robots cannot take a vehicle apart: they would bring everything back to it.
            if matches!(t, Task::Remove(k) if k ^ CAR == o) { continue; }
            let i = match t { Task::Build(k) => self.car_for(k ^ CAR, &|i| self.owner_has(o, i) > 0).or(need), _ => need };
            jobs.push((d, t, i, if need.is_some() { n } else { 1 }));
        } }
        // Floors, things on the ground and fish.
        let tile = |t: u32| { let q = untile(t); near(2 * q.0 + 1, 2 * q.1 + 1) };
        for (t, i) in &l.floors { if let Some(d) = tile(*t) { jobs.push((d, Task::Floor(*t), Some(*i), 1)); } }
        for t in &l.lifts { if let Some(d) = tile(*t) { let q = untile(*t); if self.s.world.floor.contains_key(&q) || self.can_dig(q.0, q.1) { jobs.push((d, Task::Lift(*t), None, 0)); } } }
        for t in &l.litter { if let Some(d) = tile(*t) { jobs.push((d, Task::Litter(*t), None, 0)); } }
        for t in l.fish.keys() { if let Some(d) = tile(*t) { jobs.push((d, Task::Fish(*t), None, 0)); } }
        if jobs.is_empty() { return; }
        // What somebody is at already.
        let taken: BTreeSet<Task> = self.s.robots.list.iter().chain(&self.s.garage.squad).filter_map(|r| match r.job { Job::Work(t) | Job::Fetch { task: t, .. } => Some(t), _ => None }).collect();
        jobs.retain(|j| !taken.contains(&j.1));
        jobs.sort_by_key(|j| (j.0, j.1));
        let cargo = self.robot_cargo();
        for (_, task, item, n) in jobs {
            if free == 0 { break; }
            if let Some(i) = item { if self.owner_has(o, i) == 0 { continue; } }
            if let (Task::Build(k), false) = (task, task.of_car() || task.of_coach()) { let g = &self.s.player.plans.ghosts[&k]; if self.no_room(g.p, g.x, g.y, g.dir, g.flip).is_some() { continue; } }
            if self.owner_take(o, robot, 1).n == 0 { break; }
            let mut load = vec![];
            if let Some(i) = item { let k = self.owner_take(o, i, n.min(cargo)); load.push(k); }
            self.s.garage.squad_id += 1;
            self.s.garage.squad.push(Robot { id: 1 << 24 | self.s.garage.squad_id, item: robot, x: at.0, y: at.1, energy: q.battery, load, job: Job::Work(task), home: o, charge: None, used: 0, more: vec![], hurt: 0 });
            free -= 1;
        }
    }
    /// What the player's own robots will do about a task at a place given in half tiles; None if it is none of their business.
    pub fn squad_say(&self, cx: i32, cy: i32, item: Option<Id>, tasks: &[Task]) -> Option<String> {
        if self.s.garage.squad.iter().any(|r| matches!(r.job, Job::Work(t) if tasks.contains(&t))) { return Some("One of your robots is on its way".into()); }
        if !self.owners().contains(&ME) { return None; }
        let (_, side, _) = self.port_of(&self.s.garage.suit);
        let at = self.owner_at(ME);
        if (cx * HALF - at.0).abs().max((cy * HALF - at.1).abs()) > side * HALF { return None; }
        if let Some(i) = item { if self.owner_has(ME, i) == 0 { return None; } }
        Some("Your own robots will see to it".into())
    }
    /// Side of the square to draw around whoever carries a personal roboport.
    pub fn squad_areas(&self) -> Vec<((i32, i32), i32)> { self.owners().into_iter().filter(|o| *o == ME || self.car(*o).map_or(false, |c| self.make(c.item) != Some(Make::Car))).map(|o| { let a = self.owner_at(o); ((a.0 / (F / T), a.1 / (F / T)), self.port_of(self.owner_grid(o).unwrap()).1) }).collect() }
}
