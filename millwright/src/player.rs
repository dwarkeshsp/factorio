//! The character: walking, mining, building, carrying and crafting by hand.
use crate::history::History;
use crate::layout::*;
use crate::plans::*;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// One hand-craft of one recipe, with the intermediate steps it needs.
#[derive(Clone, Serialize, Deserialize)]
pub struct Job { pub recipe: u16, pub steps: Vec<(u16, u32)>, pub used: Vec<(Id, u32)>, pub spare: Vec<(Id, u32)>, pub prog: i64,
    /// What the job before it leaves over goes into this one, if it is tied to it.
    #[serde(default)] pub tied: bool, #[serde(default)] pub lent: Vec<(Id, u32)> }

/// What a quickbar slot leads to: an item, or a planning tool or blueprint.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Link { Item(Id), Tool(Tool), /** A remote with its own spidertrons, by its number in `Garage::remotes`. */ Spiders(u32) }

#[derive(Clone, Serialize, Deserialize)]
pub struct Player {
    /// Position of the character's feet, in 1/256 of a tile.
    pub x: i32, pub y: i32, pub face: u8, pub walking: bool,
    #[serde(default)] pub notes: crate::keys::Notes,
    pub inv: Vec<Stack>, pub hand: Stack, pub hand_dir: u8, #[serde(default)] pub hand_flip: bool,
    /// Tiles across that a floor or landfill in hand covers, less two.
    #[serde(default)] pub brush: i32, /// Ten quickbars of ten slots.
    pub quick: Vec<Option<Link>>,
    /// The inventory slot that the stack in hand came from: it stays empty, so that the rest keep their places.
    #[serde(default)] pub kept: Option<usize>,
    /// Stacks are being swept out of the inventory: it is put in order when that is over.
    #[serde(default)] pub still: bool,
    /// Where and when the last of what was in hand went. Q there or right after, meant to empty the hand, does not pick up what is under the pointer.
    #[serde(default)] pub spent: Option<((i32, i32), u64)>,
    /// Something has been mined since the right button went down.
    #[serde(default)] pub mined: bool,
    pub jobs: Vec<Job>,
    /// What is being mined and how far along, in tick-thousandths.
    pub mining: Option<(u32, i32, i32)>, pub mine_prog: i64, pub mining_pct: i64,
    /// Held keys and buttons, as (left, right) and [w, d, s, a].
    /// Looking at a place from afar: what is in the hand is only planned there.
    #[serde(default)] pub afar: bool,
    pub keys: [bool; 4], pub left: bool, pub right: bool, pub aim: (i32, i32), pub aim_world: bool,
    pub last_built: Option<(i32, i32)>,
    /// The first tile of a belt being dragged out, so that it stays in line.
    pub line: Option<(i32, i32)>,
    /// Entity settings copied with shift and the right button.
    pub copied: Option<(Id, Settings)>,
    pub tool: Tool,
    /// The button is held to lay ghosts, with this much force.
    pub planning: Option<u8>,
    /// Held: pick up things nearby; hand things over to every building passed; has this press of the button done something yet.
    pub picking: bool, pub same_press: bool,
    pub plans: Plans, pub history: History,
    /// How track in the hand is to be laid.
    #[serde(default)] pub rail: crate::rails::Hand,
    #[serde(default)] pub logi: crate::personal::Logi,
    #[serde(flatten)] pub f: crate::weapons::Fighter,
}
impl std::ops::Deref for Player { type Target = crate::weapons::Fighter; fn deref(&self) -> &crate::weapons::Fighter { &self.f } }
impl std::ops::DerefMut for Player { fn deref_mut(&mut self) -> &mut crate::weapons::Fighter { &mut self.f } }

impl Player {
    pub fn new(p: &Protos, start: (i32, i32)) -> Player {
        let mut pl = Player { still: false, notes: Default::default(), x: start.0 * T + T / 2, y: start.1 * T + T / 2, face: 4, walking: false, mined: false, spent: None, inv: vec![Stack::default(); p.character.inventory_slots], hand: Stack::default(), hand_dir: 0, hand_flip: false, brush: 0,
            quick: vec![None; 100], kept: None, jobs: vec![], mining: None, mine_prog: 0, mining_pct: 100, afar: false, keys: [false; 4], left: false, right: false, aim: (start.0 * T, start.1 * T), aim_world: false, last_built: None, line: None, copied: None, tool: Tool::None, planning: None, picking: false, same_press: false, plans: Plans::default(), history: History::default(), rail: Default::default(), logi: Default::default(), f: Default::default() };
        for (i, n) in &p.start_items { pl.add(p, *i, *n); }
        pl
    }
    pub fn count(&self, item: Id) -> u32 { self.inv.iter().filter(|s| s.n > 0 && s.item == item).map(|s| s.n).sum() }
    /// Add to the inventory; returns how many fitted.
    pub fn add(&mut self, p: &Protos, item: Id, n: u32) -> u32 { self.stow(p, Stack::new(item, n)) }
    /// The same for a stack that may be damaged.
    pub fn stow(&mut self, p: &Protos, more: Stack) -> u32 {
        let Stack { item, n, .. } = more;
        let mut left = n;
        let cap = p.stack(item);
        let kept = self.reserved();
        let only = &self.notes.only;
        for pass in 0..2 { for (i, s) in self.inv.iter_mut().enumerate() { if left > 0 && Some(i) != kept && ((pass == 0 && s.n > 0 && s.item == item && s.n < cap) || (pass == 1 && s.n == 0 && only.get(&i).map_or(true, |k| *k == item))) { let k = left.min(cap - s.n); s.pour(more, k); left -= k; if s.hurt > 0 && p.shots(item) > 0 { s.refill(p.shots(item)); } } } }
        self.sort();
        n - left
    }
    pub fn take(&mut self, item: Id, n: u32) -> u32 { self.draw(item, n).n }
    /// Take up to `n` out, with the damage they have.
    pub fn draw(&mut self, item: Id, n: u32) -> Stack {
        let mut got = Stack::new(item, 0);
        for s in self.inv.iter_mut().rev() { if got.n < n && s.n > 0 && s.item == item { let k = (n - got.n).min(s.n); got.pour(*s, k); s.n -= k; } }
        self.sort();
        got
    }
    /// The empty slot that waits for the stack in hand to come back; nothing else goes in it.
    fn reserved(&self) -> Option<usize> { self.kept.filter(|i| self.hand.n > 0 && self.inv.get(*i).map_or(false, |s| s.n == 0)) }
    /// Whether all of this would fit in the inventory.
    pub fn fits(&self, p: &Protos, gain: &[(Id, u32)]) -> bool {
        let only = &self.notes.only;
        let mut free = self.inv.iter().enumerate().filter(|(k, s)| s.n == 0 && !only.contains_key(k)).count() as u32;
        free = free.saturating_sub(self.reserved().is_some() as u32);
        let mut sum: std::collections::BTreeMap<Id, u32> = Default::default();
        for (i, n) in gain { *sum.entry(*i).or_insert(0) += n; }
        sum.into_iter().all(|(i, n)| { let cap = p.stack(i); let open: u32 = self.inv.iter().filter(|s| s.n > 0 && s.item == i).map(|s| cap.saturating_sub(s.n)).sum(); let own = self.inv.iter().enumerate().filter(|(k, s)| s.n == 0 && only.get(k) == Some(&i)).count() as u32; let more = n.saturating_sub(open).div_ceil(cap).saturating_sub(own); if more > free { return false; } free -= more; true })
    }
    pub fn sort(&mut self) {
        if self.still { return; }
        if !self.notes.only.is_empty() { self.kept = None; self.inv.sort_by_key(|s| if s.n == 0 { (u16::MAX, 0) } else { (s.item, u32::MAX - s.n) }); crate::keys::settle(&mut self.inv, &self.notes.only); return; }
        self.inv.sort_by_key(|s| if s.n == 0 { (u16::MAX, 0) } else { (s.item, u32::MAX - s.n) });
        if self.hand.n == 0 { self.kept = None; }
        if let Some(i) = self.kept { if self.inv.last().map_or(false, |s| s.n == 0) { let s = self.inv.pop().unwrap(); self.inv.insert(i.min(self.inv.len()), s); } }
    }
    /// Take up to `n` of an item into the empty hand, from slot `i`.
    pub fn pick_up(&mut self, i: usize, item: Id, n: u32) {
        let used = |v: &Vec<Stack>| v.iter().filter(|s| s.n > 0).count();
        let before = used(&self.inv);
        self.hand = self.draw(item, n);
        if used(&self.inv) < before { self.kept = Some(i); self.sort(); }
    }
    pub fn tile(&self) -> (i32, i32) { (self.x.div_euclid(T), self.y.div_euclid(T)) }
}

/// How far an entity's solid part sits inside its tiles; None if it can be walked over.
pub fn inset(k: Kind, w: i32) -> Option<i32> { match k { Kind::Rail | Kind::Belt | Kind::Underground | Kind::Splitter | Kind::HeatPipe | Kind::PipeGround | Kind::Mine => None, Kind::Pole | Kind::Inserter | Kind::Signal | Kind::ChainSignal => Some(90), Kind::Tree => Some(80), Kind::Pipe | Kind::Chest => Some(38), _ => Some(if w == 1 { 38 } else { 70 }) } }
const HALF: i32 = 51;
/// Whether the player must move for something to be built, and where to.
enum Aside { Stay, To(i32, i32), Stuck }

/// Assembling machines have pipe openings only once their recipe needs them.
pub fn layout_free(p: &Protos, e: Id) -> bool { p.ents[e as usize].crafts.iter().any(|c| c == "craft") }

impl Game {
    /// Does it stand in the way of walking and of shot?
    pub fn blocks(&self, e: &Ent) -> bool { let k = self.p.ents[e.p as usize].kind; inset(k, e.w).is_some() && !(k == Kind::Gate && e.phase >= crate::gates::OPEN) }
    pub fn solid(&self, x: i32, y: i32) -> bool { self.solid_ground(x, y) || (!self.yard.spots.is_empty() && self.coach_blocks(x, y)) }
    /// The same, but for trains.
    pub fn solid_ground(&self, x: i32, y: i32) -> bool {
        for ty in (y - HALF).div_euclid(T)..=(y + HALF).div_euclid(T) { for tx in (x - HALF).div_euclid(T)..=(x + HALF).div_euclid(T) {
            if self.s.world.is_water(tx, ty) { return true; }
            if let Some(e) = self.s.world.at(tx, ty).filter(|e| self.blocks(e)) { if let Some(i) = inset(self.p.ents[e.p as usize].kind, e.w) {
                if x + HALF > e.x * T + i && x - HALF < (e.x + e.w) * T - i && y + HALF > e.y * T + i && y - HALF < (e.y + e.h) * T - i { return true; }
            } }
        } }
        false
    }
    fn barred(&self, x: i32, y: i32) -> bool { self.solid(x, y) || self.car_blocks(x - HALF, y - HALF, x + HALF, y + HALF) }
    fn shift(&mut self, dx: i32, dy: i32) -> bool {
        let stuck = self.barred(self.s.player.x, self.s.player.y);
        let (nx, ny) = (self.s.player.x + dx, self.s.player.y + dy);
        if stuck || !self.barred(nx, ny) { self.s.player.x = nx.clamp(T, (SIZE - 1) * T); self.s.player.y = ny.clamp(T, (SIZE - 1) * T); true } else { false }
    }
    /// Walking straight into something: the way to step aside, if its corner or a gap is within half a tile. A straight wall just stops you.
    fn round_corner(&self, dx: i32, dy: i32, v: i32) -> i32 {
        let (x, y) = (self.s.player.x, self.s.player.y);
        let v = v.max(1);
        let past = |way: i32| { let mut k = 0; while k < T / 2 { k = (k + v).min(T / 2); let (sx, sy) = if dx != 0 { (0, way * k) } else { (way * k, 0) }; if self.barred(x + sx, y + sy) { return None; } if !self.barred(x + sx + dx, y + sy + dy) { return Some(k); } } None };
        match (past(1), past(-1)) { (Some(a), Some(b)) if b < a => -v.min(b), (Some(a), _) => v.min(a), (None, Some(b)) => -v.min(b), _ => 0 }
    }
    pub fn dist_to(&self, x: i32, y: i32) -> i32 { let (dx, dy) = ((x - self.s.player.x) as i64, (y - self.s.player.y) as i64); isqrt(dx * dx + dy * dy) as i32 }
    pub fn dist_ent(&self, e: &Ent) -> i32 { let x = self.s.player.x.clamp(e.x * T, (e.x + e.w) * T); let y = self.s.player.y.clamp(e.y * T, (e.y + e.h) * T); self.dist_to(x, y) }
    pub fn in_reach(&self, id: u32) -> bool { self.s.world.get(id).map_or(false, |e| self.dist_ent(e) <= self.p.character.reach * T) }

    pub fn player_tick(&mut self) {
        if self.s.player.down.is_some() { return; }
        if self.s.player.kept.is_some() && self.s.player.hand.n == 0 { self.s.player.sort(); }
        let was = (self.s.player.x, self.s.player.y);
        // Walking.
        let k = if self.helm().is_some() || self.driven().is_some() { [false; 4] } else { self.s.player.keys };
        let ride = self.s.garage.riding.is_some();
        let (mut dx, mut dy) = (k[1] as i32 - k[3] as i32, k[2] as i32 - k[0] as i32);
        let at = self.s.player.tile();
        let floor = self.s.world.floor.get(&at).map_or(100, |i| self.p.items[*i as usize].floor.max(100));
        let shot = if self.s.player.shot_slow.1 > self.s.world.tick { self.s.player.shot_slow.0 as i32 } else { 100 };
        let sp = self.p.character.walk * self.s.player.slow.0 as i32 / 100 * shot / 100 * floor / 100 * (100 + self.s.garage.aid.legs as i32) / 100;
        self.s.player.walking = dx != 0 || dy != 0;
        if self.s.player.walking {
            self.s.player.face = [[7, 0, 1], [6, self.s.player.face, 2], [5, 4, 3]][(dy.signum() + 1) as usize][(dx.signum() + 1) as usize];
            let v = if dx != 0 && dy != 0 { sp * 181 / 256 } else { sp };
            dx *= v; dy *= v;
            if dx != 0 && !self.shift(dx, 0) && dy == 0 { let k = self.round_corner(dx, 0, v / 2); self.shift(0, k); }
            if dy != 0 && !self.shift(0, dy) && dx == 0 { let k = self.round_corner(0, dy, v / 2); self.shift(k, 0); }
        }
        if !ride { self.s.player.speed = (self.s.player.x - was.0, self.s.player.y - was.1); }
        let (tx, ty) = self.s.player.tile();
        if let Some(e) = self.s.world.at(tx, ty).filter(|_| !ride && !self.s.garage.aid.still) { let q = &self.p.ents[e.p as usize]; if self.on_belt(e) { let (d, v) = (e.dir as usize, q.speed); self.shift(DX[d] * v, DY[d] * v); } }
        if self.s.world.tick % 15 == 0 { self.s.world.chart(tx, ty); }
        if self.s.player.left && self.s.player.aim_world { self.build_at_aim(); }
        if self.s.player.picking && self.s.world.tick % 4 == 0 { self.pick_ground(); }
        if self.s.player.rail.from.is_some() && self.track_in_hand().is_none() { self.s.player.rail.from = None; }
        self.trash_tick();
        self.tidy_plans();
        self.queue_tick();
        self.history_tick();
        self.mine_tick();
        self.craft_tick();
    }

    /// Does the player stand on moving belt? Of an underground belt only the open half moves things.
    fn on_belt(&self, e: &Ent) -> bool {
        let along = [T - 1 - self.s.player.y.rem_euclid(T), self.s.player.x.rem_euclid(T), self.s.player.y.rem_euclid(T), T - 1 - self.s.player.x.rem_euclid(T)][e.dir as usize];
        match self.p.ents[e.p as usize].kind { Kind::Belt | Kind::Splitter => true, Kind::Underground => (along < T / 2) == e.entrance, _ => false }
    }

    /// The entity under a world position, or None.
    /// A tree is taken hold of anywhere on it, not only at its foot: the one in front where two overlap.
    pub fn entity_under(&self, wx: i32, wy: i32) -> u32 {
        let (tx, ty) = (wx.div_euclid(T), wy.div_euclid(T));
        let id = self.s.world.id_at(tx, ty);
        if id != 0 { return id; }
        for y in (ty - 1..=ty + 2).rev() { for x in [tx, tx - 1, tx + 1] {
            let Some(e) = self.s.world.at(x, y) else { continue };
            let (dx, dy) = (wx - (x * T + T / 2), wy - (y * T + T / 2));
            if e.setup.nudge != (0, 0) { let m = e.mid(); if (wx - m.0).abs() <= T * 2 / 5 && (wy - m.1).abs() <= T * 2 / 5 { return e.id; } }
            if self.p.ents[e.p as usize].kind == Kind::Tree && dx.abs() <= T * 4 / 5 && (-T * 2..=T / 2).contains(&dy) { return e.id; }
        } }
        self.track_under(wx, wy)
    }

    /// Is there anything under this point that the right button does something with?
    pub fn minable(&self, wx: i32, wy: i32) -> bool {
        let t = (wx.div_euclid(T), wy.div_euclid(T));
        self.entity_under(wx, wy) != 0 || self.coach_under(wx, wy).is_some() || self.car_under(wx, wy).is_some() || self.coach_ghost_at(wx, wy).is_some() || self.s.player.plans.ghost_at(t.0, t.1).is_some() || self.s.player.plans.floors.contains_key(&crate::plans::tile(t.0.clamp(0, SIZE - 1), t.1.clamp(0, SIZE - 1))) || self.paving().is_some() || self.s.world.ground.contains_key(&t) || self.corpse_under().is_some()
            || self.by_hand(t.0, t.1) || self.fish_near(wx, wy, T).is_some()
    }

    fn mine_tick(&mut self) {
        let pl = &self.s.player;
        if !pl.right || !pl.aim_world {
            // Letting go early on something slow: say so, since nothing else shows for it.
            if let Some((id, _, _)) = pl.mining.filter(|m| m.0 != 0) { let k = pl.mine_prog * 100 / self.mine_need().max(1); if k >= 20 { if let Some(e) = self.s.world.get(id) { let n = self.p.ents[e.p as usize].name.to_lowercase(); self.say(format!("Stopped mining the {n} at {k}%: hold until it is gone")); } } }
            self.s.player.mining = None; self.s.player.mine_prog = 0; self.s.player.mined = false; self.s.garage.mining = None; return;
        }
        if self.coach_under(self.s.player.aim.0, self.s.player.aim.1).is_none() && self.unplan_coach(self.s.player.aim.0, self.s.player.aim.1) { self.s.player.right = false; return; }
        if self.mine_coach() || self.mine_car() || self.loot() { return; }
        if self.paving().is_some() { self.unpave(); return; }
        let pl = &self.s.player;
        let (tx, ty) = (pl.aim.0.div_euclid(T), pl.aim.1.div_euclid(T));
        let id = self.entity_under(pl.aim.0, pl.aim.1);
        if self.s.world.get(id).map_or(false, |e| matches!(self.p.ents[e.p as usize].kind, Kind::Nest | Kind::Worm)) { return; }
        if self.s.world.get(id).map_or(false, |e| self.p.ents[e.p as usize].kind == Kind::Cliff) { self.say("Cliffs can't be mined: it takes cliff explosives"); return; }
        if id == 0 && self.s.world.is_water(tx, ty) { self.catch_fish(); return; }
        let target = if id != 0 && self.track_used(id) { self.say("A train is standing on it"); None }
            else if id != 0 { if !self.in_reach(id) { self.say("Too far away to mine"); None } else { Some((id, 0, 0)) } }
            else if self.s.player.plans.ghost_at(tx, ty).is_some() || matches!(self.s.player.plans.wish(tx, ty), Wish::Lay(_)) { None }
            else if self.by_hand(tx, ty) {
                if self.dist_to(tx * T + T / 2, ty * T + T / 2) * 10 <= self.p.character.resource_reach_x10 * T { Some((0, tx, ty)) } else { if !self.s.player.mined { self.say("Too far away to mine: walk closer to the ore"); } None }
            } else { None };
        if id == 0 && (self.s.player.plans.ghost_at(tx, ty).is_some() || matches!(self.s.player.plans.wish(tx, ty), Wish::Lay(_))) { self.unplan(tx, ty); return; }
        if target != self.s.player.mining { self.s.player.mining = target; self.s.player.mine_prog = 0; }
        let Some((id, x, y)) = target else { return };
        let speed = self.p.character.mining_speed_pm * self.s.player.mining_pct / 100;
        self.s.player.mine_prog += speed;
        let need = self.mine_need();
        if self.s.player.mine_prog < need { return; }
        self.s.player.mine_prog = 0;
        self.s.player.mined = true;
        if id == 0 {
            let i = World::ix(x, y).unwrap();
            let item = self.s.world.ore[i].item;
            if self.s.player.add(&self.p.clone(), item, 1) == 0 { self.say("Inventory is full"); return; }
            self.s.world.ore[i].n -= 1;
            self.s.stats.hand_mined[item as usize] += 1;
            self.made(item, 1, false);
            self.gained(item, 1);
        } else { self.mine_entity(id); self.s.player.mining = None; }
    }
    /// Ore here that a pickaxe can get: not oil, and not uranium, which takes acid.
    pub fn by_hand(&self, x: i32, y: i32) -> bool { World::ix(x, y).map_or(false, |i| { let o = self.s.world.ore[i]; o.n > 0 && o.item != self.p.crude && o.item != self.p.uranium }) }
    /// Holding the right button on a fish: it counts as the one being mined for as long as the pointer keeps to it.
    fn catch_fish(&mut self) {
        let (x, y) = self.s.player.aim;
        let Some(k) = self.fish_near(x, y, T) else { self.s.player.mining = None; self.s.player.mine_prog = 0; return };
        if self.dist_to(x, y) > self.p.character.reach * T { self.say("Too far away to catch"); return; }
        let home = self.fish()[k];
        let it = Some((0, home.0, home.1));
        if self.s.player.mining != it { self.s.player.mining = it; self.s.player.mine_prog = 0; }
        self.s.player.mine_prog += self.p.character.mining_speed_pm * self.s.player.mining_pct / 100;
        if self.s.player.mine_prog < self.mine_need() { return; }
        self.s.player.mine_prog = 0; self.s.player.mining = None; self.s.player.mined = true;
        let (p, fish) = (self.p.clone(), self.p.find_item("raw-fish").unwrap());
        let n = crate::terrain::CATCH;
        if !self.s.player.fits(&p, &[(fish, n)]) { self.say("Inventory is full"); return; }
        self.lose_fish(k);
        self.s.player.add(&p, fish, n);
        self.s.stats.hand_mined[fish as usize] += n as u64;
        self.made(fish, n, false);
        self.gained(fish, n);
    }
    pub fn mine_need(&self) -> i64 { match self.s.player.mining { Some((0, x, y)) => if self.s.world.is_water(x, y) { 24_000 } else { 60_000 }, Some((id, _, _)) => self.s.world.get(id).map_or(1, |e| self.p.ents[e.p as usize].mine_ticks * 1000), None => 1 } }

    /// What taking something down gives back, the thing itself first.
    pub fn contents(&self, e: &Ent) -> Vec<(Id, u32)> { self.stacks(e).iter().map(|s| (s.item, s.n)).collect() }
    /// The same with the damage it all has: a building that was shot at stays damaged in the bag.
    pub fn stacks(&self, e: &Ent) -> Vec<Stack> {
        let p = &self.p;
        let q = &p.ents[e.p as usize];
        let mut gain: Vec<Stack> = vec![];
        if let Some(i) = q.item { gain.push(Stack { item: i, n: crate::rails::cost(p, e.p, e.dir), hurt: self.wear(e.id) }); }
        for s in e.slots.iter().chain(&e.out).chain(&e.mods).chain([&e.fuel, &e.held]) { if s.n > 0 && !(matches!(q.kind, Kind::Turret | Kind::Reactor) && std::ptr::eq(s, &e.held)) { gain.push(*s); } }
        if q.kind == Kind::Turret && e.held.n > 0 { gain.push(p.as_magazine(e.held)); }
        // A craft cut short gives its ingredients back.
        if e.active && matches!(q.kind, Kind::Furnace | Kind::Assembler | Kind::Silo) { if let Some(r) = e.recipe { gain.extend(p.recipes[r as usize].solid.iter().map(|x| Stack::new(x.0, x.1))); } }
        for t in &e.tracks { for l in &t.lanes { for it in l { gain.push(Stack::new(it.0, 1)); } } }
        gain
    }
    /// How much health a building has lost.
    pub fn wear(&self, id: u32) -> u32 { self.s.world.hurt.get(&id).map_or(0, |h| (*h).clamp(0, u32::MAX as i64) as u32) }
    /// Give a building the damage its item had.
    pub fn worn(&mut self, id: u32, hurt: u32) {
        let Some(e) = self.s.world.get(id) else { return };
        let most = self.max_health(e) - 1000;
        if hurt > 0 { self.s.world.hurt.insert(id, (hurt as i64).min(most.max(1))); }
    }
    /// What a tree or a rock gives when it is taken down.
    pub fn drops_of(&self, e: &Ent) -> Vec<(Id, u32)> { let q = &self.p.ents[e.p as usize]; q.drops.iter().map(|d| (d.0, d.1 + hash(self.s.world.seed ^ 0x57, e.x * 8 + d.0 as i32, e.y) % (q.more + 1))).collect() }
    fn mine_entity(&mut self, id: u32) {
        let p = self.p.clone();
        let e = self.s.world.get(id).unwrap().clone();
        let q = &p.ents[e.p as usize];
        let gain = self.stacks(&e);
        if !self.s.player.fits(&p, &self.contents(&e)) {
            // What a full chest holds goes into the bag as far as there is room; the chest stays with the rest.
            if matches!(q.kind, Kind::Chest | Kind::Pad) { for (k, s) in e.slots.iter().enumerate().filter(|(_, s)| s.n > 0) { let n = self.s.player.stow(&p, *s); if n > 0 { self.gained(s.item, n); let o = self.s.world.get_mut(id).unwrap(); o.slots[k].n -= n; if o.slots[k].n == 0 { o.slots[k] = Stack::default(); } } } }
            self.say("Inventory is full"); return;
        }
        if !q.drops.is_empty() { for (i, n) in self.drops_of(&e) { self.s.player.add(&p, i, n); self.s.stats.hand_mined[i as usize] += n as u64; self.made(i, n, false); self.gained(i, n); } }
        for s in gain { self.s.player.stow(&p, s); self.gained(s.item, s.n); }
        if q.item.is_some() { let g = self.as_ghost(&e); self.did("Removed", vec![Step::Del(g)]); }
        if let Some(k) = self.s.player.history.taken.get_mut(e.p as usize) { *k += 1; }
        self.bridge(id);
        self.s.world.remove(id);
    }

    /// What the hand would build, where, for the current aim: (entity, x, y, direction).
    pub fn ghost(&self) -> Option<(Id, i32, i32, u8)> {
        let item = match self.s.player.tool { Tool::Ghost(i) => Some(i), _ => self.s.player.hand.get() };
        let e = item.and_then(|i| self.p.items[i as usize].place)?;
        let kind = self.p.ents[e as usize].kind;
        if kind.rail() { return self.beside_track(e, kind); }
        let dir = if turns(kind) && !(kind == Kind::Assembler && layout_free(&self.p, e)) { self.s.player.hand_dir } else { 0 };
        let (w, h) = World::dims(&self.p, e, dir);
        let (ax, ay) = self.s.player.aim;
        let x = if w % 2 == 1 { ax.div_euclid(T) - w / 2 } else { (ax + T / 2).div_euclid(T) - w / 2 };
        let y = if h % 2 == 1 { ay.div_euclid(T) - h / 2 } else { (ay + T / 2).div_euclid(T) - h / 2 };
        // A belt being dragged out keeps to its line.
        if let (Some(l), Kind::Belt) = (self.s.player.line, kind) { return Some(if dir % 2 == 0 { (e, l.0, y, dir) } else { (e, x, l.1, dir) }); }
        Some((e, x, y, dir))
    }
    /// Why the thing in hand cannot be built at the aim, or None.
    pub fn ghost_problem(&self) -> Option<&'static str> {
        let (e, x, y, dir) = self.ghost()?;
        let (w, h) = World::dims(&self.p, e, dir);
        if !self.s.player.afar && self.dist_to(x * T + w * T / 2, y * T + h * T / 2) > self.p.character.reach * T { return Some("Too far away to build"); }
        if self.replaceable(e, x, y, dir) || self.belts_under(e, x, y, dir).is_some() {
            if self.p.ents[e as usize].kind != Kind::PipeGround { return None; }
            let mut e2 = Ent { p: e, x, y, w, h, dir, ..Ent::default() }; e2.fl = vec![(0, 0)];
            return would_mix(&self.s.world, &self.p, &self.layout, &e2).map(|_| "That would join pipes holding different fluids");
        }
        if self.p.ents[e as usize].kind == Kind::Mine && self.mine_clash(x, y) { return Some("Something is in the way"); }
        self.no_room(e, x, y, dir, self.flip_for(e))
    }
    /// Where in its tile a mine set down at the pointer would lie.
    pub fn nudge(&self) -> (i16, i16) { let (x, y) = self.s.player.aim; ((x.rem_euclid(T) - T / 2) as i16, (y.rem_euclid(T) - T / 2) as i16) }
    /// Would a mine at the pointer lie on something in one of the tiles around?
    fn mine_clash(&self, x: i32, y: i32) -> bool {
        let m = self.s.player.aim;
        (y - 1..=y + 1).any(|ty| (x - 1..=x + 1).any(|tx| (tx, ty) != (x, y) && self.s.world.at(tx, ty).map_or(false, |o| {
            let k = self.p.ents[o.p as usize].kind;
            if k == Kind::Mine { let c = o.mid(); (c.0 - m.0).abs() < T * 4 / 5 && (c.1 - m.1).abs() < T * 4 / 5 } else { k != Kind::Tree && juts(m, (o.x, o.y, o.w, o.h)) }
        })))
    }
    /// The thing in hand would take the place of what is under the pointer, were it within reach.
    pub fn upgrade_too_far(&self) -> bool {
        let Some((e, x, y, dir)) = self.ghost() else { return false };
        self.ghost_problem() == Some("Too far away to build") && self.replaceable(e, x, y, dir)
    }
    /// Why a building cannot stand here, whoever puts it there.
    pub fn no_room(&self, e: Id, x: i32, y: i32, dir: u8, flip: bool) -> Option<&'static str> {
        let (w, h) = World::dims(&self.p, e, dir);
        if let Some(b) = self.s.world.blocked(&self.p, e, x, y, dir) { return Some(b); }
        let mut e2 = Ent { p: e, x, y, w, h, dir, ..Ent::default() }; e2.fl = vec![(0, 0); 2]; e2.flip = flip;
        if let Some((a, b)) = would_mix(&self.s.world, &self.p, &self.layout, &e2) { let _ = (a, b); return Some("That would join pipes holding different fluids"); }
        // Not on top of the character, unless it can be walked over.
        if matches!(self.aside(e, x, y, w, h), Aside::Stuck) { return Some("You are standing in the way"); }
        if inset(self.p.ents[e as usize].kind, w).is_some() && self.car_blocks(x * T + 38, y * T + 38, (x + w) * T - 38, (y + h) * T - 38) { return Some("A vehicle is in the way"); }
        if self.s.combat.units.iter().any(|u| u.x + HALF > x * T && u.x - HALF < (x + w) * T && u.y + HALF > y * T && u.y - HALF < (y + h) * T) && inset(self.p.ents[e as usize].kind, w).is_some() { return Some("A creature is in the way"); }
        None
    }
    /// The same in words, naming what is in the way.
    pub fn problem_text(&self) -> Option<String> {
        let why = self.ghost_problem()?;
        let (e, x, y, dir) = self.ghost()?;
        let (w, h) = World::dims(&self.p, e, dir);
        let by = if why == "Something is in the way" { (y..y + h).flat_map(|b| (x..x + w).map(move |a| (a, b))).find_map(|t| self.s.world.at(t.0, t.1)) } else { None };
        Some(by.map_or(why.into(), |o| format!("{why}: {}", self.p.ents[o.p as usize].name.to_lowercase())))
    }
    /// Empty the pipes something is part of. The fluid is lost.
    pub fn flush(&mut self, id: u32) {
        let Some(s) = self.layout.seg_of.get(&(id, 0)) else { return };
        let g = &mut self.layout.segs[s];
        let (Some(f), true) = (g.fluid, g.amount > 0) else { return };
        let n = g.amount / 1000;
        (g.amount, g.fluid, g.hot) = (0, None, 0);
        self.s.world.version += 1;
        let name = self.p.items[f as usize].name.to_lowercase();
        self.say(format!("Flushed {n} {name}"));
    }
    pub fn flip_for(&self, e: Id) -> bool { self.s.player.hand_flip && crate::layout::mirrors(&self.p, e) }
    /// Where the player steps for a building to go here.
    fn aside(&self, e: Id, x: i32, y: i32, w: i32, h: i32) -> Aside {
        let Some(i) = inset(self.p.ents[e as usize].kind, w) else { return Aside::Stay };
        let (px, py) = (self.s.player.x, self.s.player.y);
        let (x0, y0, x1, y1) = (x * T + i - HALF, y * T + i - HALF, (x + w) * T - i + HALF, (y + h) * T - i + HALF);
        if px <= x0 || px >= x1 || py <= y0 || py >= y1 { return Aside::Stay; }
        [(x0, py), (x1, py), (px, y0), (px, y1)].into_iter().filter(|q| !self.solid(q.0, q.1)).min_by_key(|q| (q.0 - px).abs() + (q.1 - py).abs()).map_or(Aside::Stuck, |q| Aside::To(q.0, q.1))
    }
    /// The floor or landfill in hand, if that is what is in hand.
    pub fn paving(&self) -> Option<Id> { if self.s.player.tool != Tool::None { return None; } self.s.player.hand.get().filter(|i| { let k = &self.p.items[*i as usize]; k.floor > 0 || k.fills }) }
    /// The same, or the floor of which ghosts are to be laid.
    pub fn paver(&self) -> Option<Id> { match self.s.player.tool { Tool::Ghost(i) if { let k = &self.p.items[i as usize]; k.floor > 0 || k.fills } => Some(i), _ => self.paving() } }
    /// The tiles under the brush: top left corner and size.
    pub fn brush(&self) -> (i32, i32, i32) {
        let n = (self.s.player.brush + 2).clamp(1, 5);
        let f = |a: i32| if n % 2 == 1 { a.div_euclid(T) - n / 2 } else { (a + T / 2).div_euclid(T) - n / 2 };
        (f(self.s.player.aim.0), f(self.s.player.aim.1), n)
    }
    /// Why nothing under the brush can be paved, or None.
    pub fn paving_problem(&self) -> Option<&'static str> {
        let i = self.paver()?;
        let (x, y, n) = self.brush();
        if self.s.player.tool == Tool::None && !self.s.player.afar && self.dist_to(x * T + n * T / 2, y * T + n * T / 2) > self.p.character.reach * T { return Some("Too far away to build"); }
        if (y..y + n).any(|ty| (x..x + n).any(|tx| self.can_pave(i, tx, ty))) { return None; }
        Some(if self.p.items[i as usize].fills { "Goes only on water" } else if (y..y + n).all(|ty| (x..x + n).all(|tx| self.s.world.is_water(tx, ty))) { "Cannot build on water" } else { return None })
    }
    fn can_pave(&self, i: Id, x: i32, y: i32) -> bool {
        let w = &self.s.world;
        if World::ix(x, y).is_none() { return false; }
        if self.p.items[i as usize].fills { w.is_water(x, y) && w.id_at(x, y) == 0 } else { !w.is_water(x, y) && w.floor.get(&(x, y)) != Some(&i) }
    }
    fn pave(&mut self) {
        let Some(i) = self.paving() else { return };
        if let Some(why) = self.paving_problem() { if !self.s.player.same_press { self.say(why); } return; }
        let p = self.p.clone();
        let (x, y, n) = self.brush();
        let mut steps = vec![];
        for ty in y..y + n { for tx in x..x + n {
            if self.s.player.hand.n == 0 || !self.can_pave(i, tx, ty) { continue; }
            if p.items[i as usize].fills { self.s.world.water[World::ix(tx, ty).unwrap()] = false; self.s.world.version += 1; self.s.terrain.filled.insert((tx, ty)); while let Some(k) = self.fish_on(tx, ty) { self.lose_fish(k); } steps.push(Step::Fill); }
            else { let old = self.s.world.floor.insert((tx, ty), i); if let Some(old) = old { self.hand_over(Stack::new(old, 1)); } steps.push(Step::Floor { x: tx, y: ty, from: old, to: Some(i) }); }
            self.s.player.plans.set_wish(tx, ty, Wish::None);
            self.s.player.hand.n -= 1;
            if self.s.player.hand.n == 0 { let k = self.s.player.take(i, p.stack(i)); self.s.player.hand = Stack::new(i, k); }
        } }
        if !steps.is_empty() { self.did(&format!("Laid {}", p.items[i as usize].name.to_lowercase()), steps); }
    }
    /// Take up the floor under the brush.
    fn unpave(&mut self) {
        let p = self.p.clone();
        let (x, y, n) = self.brush();
        if self.dist_to(x * T + n * T / 2, y * T + n * T / 2) > p.character.reach * T { return; }
        if let Some(i) = self.paving().filter(|i| p.items[*i as usize].fills) { let k = self.dig(i, x, y, n); if k > 0 { self.gained(i, k as u32); } return; }
        let mut steps = vec![];
        'all: for ty in y..y + n { for tx in x..x + n { if self.s.player.plans.floors.contains_key(&tile(tx, ty)) { self.s.player.plans.set_wish(tx, ty, Wish::None); } if let Some(i) = self.s.world.floor.get(&(tx, ty)).copied() { if self.s.player.add(&p, i, 1) == 0 { self.say("Inventory is full"); break 'all; } self.s.world.floor.remove(&(tx, ty)); self.s.player.plans.set_wish(tx, ty, Wish::None); steps.push(Step::Floor { x: tx, y: ty, from: Some(i), to: None }); } } }
        if !steps.is_empty() { self.did("Took up floor", steps); }
    }
    /// A splitter may be set straight on belts that run its way: the belts it takes the place of.
    fn belts_under(&self, e: Id, x: i32, y: i32, dir: u8) -> Option<Vec<u32>> {
        if self.p.ents[e as usize].kind != Kind::Splitter { return None; }
        let (w, h) = World::dims(&self.p, e, dir);
        let mut out = vec![];
        for ty in y..y + h { for tx in x..x + w { match self.s.world.at(tx, ty) {
            Some(o) if self.p.ents[o.p as usize].kind == Kind::Belt && o.dir == dir => out.push(o.id),
            None if !self.s.world.is_water(tx, ty) => {}
            _ => return None,
        } } }
        (!out.is_empty()).then_some(out)
    }
    /// Belts over belts, inserters over inserters and so on are swapped in place.
    fn replaceable(&self, e: Id, x: i32, y: i32, dir: u8) -> bool {
        let Some(o) = self.s.world.at(x, y) else { return false };
        let (a, b) = (&self.p.ents[e as usize], &self.p.ents[o.p as usize]);
        let pair = |x: Kind, y: Kind| (a.kind, b.kind) == (x, y) || (a.kind, b.kind) == (y, x);
        let mixed = pair(Kind::Pipe, Kind::PipeGround) || pair(Kind::Wall, Kind::Gate) || pair(Kind::Engine, Kind::Turbine) && (o.w, o.h) == World::dims(&self.p, e, dir);
        if mixed && (o.x, o.y) == (x, y) { return true; }
        let same = a.kind == b.kind || matches!((a.kind, b.kind), (Kind::Signal, Kind::ChainSignal) | (Kind::ChainSignal, Kind::Signal)) || (is_belt(a.kind) && is_belt(b.kind) && a.w == 1 && b.w == 1);
        same && a.crafts.first() == b.crafts.first() && matches!(a.kind, Kind::Belt | Kind::Underground | Kind::Splitter | Kind::Inserter | Kind::Chest | Kind::Furnace | Kind::Assembler | Kind::Pole | Kind::Drill | Kind::Signal | Kind::ChainSignal) && (a.kind != Kind::Drill || o.p == e) && (a.kind != Kind::Pole || a.w == 1) && (o.x, o.y) == (x, y) && (o.w, o.h) == World::dims(&self.p, e, dir) && (o.p != e || (o.dir != dir && matches!(a.kind, Kind::Belt | Kind::Inserter | Kind::Splitter | Kind::Drill)))
    }

    pub fn drag_build(&mut self) { self.build_at_aim(); }
    fn build_at_aim(&mut self) {
        if self.paver().is_some() { if self.s.player.planning.is_some() { self.plan_brush(); } else { self.pave(); } return; }
        let Some((e, x, y, _)) = self.ghost() else { return };
        if let (Some(l), Kind::Belt) = (self.s.player.line, self.p.ents[e as usize].kind) {
            let a = self.s.player.aim;
            let (a, d) = ((a.0.div_euclid(T), a.1.div_euclid(T)), self.s.player.hand_dir % 2);
            let (aside, along) = if d == 0 { (a.0 - l.0, a.1 - l.1) } else { (a.1 - l.1, a.0 - l.0) };
            if aside.abs() >= 2 && along.abs() <= 1 { self.say("Belts are laid only along the way they face: turn with R"); }
        }
        if self.s.player.last_built == Some((x, y)) { return; }
        if let Some(f) = self.s.player.planning { self.plan_at_aim(f); return; }
        if self.p.ents[e as usize].kind == Kind::Belt && self.drag_belt(e, x, y) { return; }
        if matches!(self.p.ents[e as usize].kind, Kind::Underground | Kind::PipeGround) && self.drag_under(e) { return; }
        let q = &self.p.ents[e as usize];
        // While dragging, poles are spaced as far apart as their wires allow.
        if q.kind == Kind::Pole { if let Some((lx, ly)) = self.s.player.last_built { let d = ((x - lx).pow(2) + (y - ly).pow(2)) * 100; if d <= (q.wire_x10 - 10).max(0).pow(2) { return; } } }
        self.build(true);
    }
    /// Dragging on with something that runs below ground: each piece goes as far from the last as it reaches, and the next pair starts right behind it. Returns whether there is nothing more to do.
    fn drag_under(&mut self, e: Id) -> bool {
        let Some((lx, ly)) = self.s.player.last_built else { return false };
        let p = self.p.clone();
        let q = &p.ents[e as usize];
        let Some(o) = self.s.world.at(lx, ly).filter(|o| o.p == e) else { return false };
        let pipe = q.kind == Kind::PipeGround;
        // The way the line goes on: a belt runs its way, a pipe goes below ground away from its opening and comes up the other way round.
        let open = if pipe { o.pair == 0 } else { o.entrance && o.pair == 0 };
        let d = if pipe && open { (o.dir + 2) % 4 } else { o.dir } as usize;
        let aim = self.s.player.aim;
        let k = (aim.0.div_euclid(T) - lx) * DX[d] + (aim.1.div_euclid(T) - ly) * DY[d];
        let step = if open { if pipe { q.range - 1 } else { q.range } } else { 1 };
        if k < step { return true; }
        self.s.player.aim = ((lx + DX[d] * step) * T + T / 2, (ly + DY[d] * step) * T + T / 2);
        self.build(true);
        self.s.player.aim = aim;
        true
    }
    /// Dragging a belt on: leave belts that cross the line alone, and once past something in the way, pass under it if there are underground belts to do it with. Returns whether that was all there was to do here.
    fn drag_belt(&mut self, e: Id, x: i32, y: i32) -> bool {
        let Some((lx, ly)) = self.s.player.last_built else { return false };
        let p = self.p.clone();
        let dir = self.s.player.hand_dir;
        let d = dir as usize;
        if self.s.world.at(x, y).map_or(false, |o| is_belt(p.ents[o.p as usize].kind) && (o.dir % 2 != dir % 2 || p.ents[o.p as usize].kind != Kind::Belt)) { return true; }
        let k = (x - lx) * DX[d] + (y - ly) * DY[d];
        if k < 2 || self.ghost_problem().is_some() { return false; }
        let Some(u) = p.ents.iter().position(|q| q.kind == Kind::Underground && q.speed == p.ents[e as usize].speed) else { return false };
        let item = p.ents[u].item.unwrap();
        if k > p.ents[u].range { self.say("Too far to pass under"); return false; }
        if self.s.player.count(item) < 2 { self.say(format!("You need two of {} to pass under", p.items[item as usize].name.to_lowercase())); return false; }
        let id = self.s.world.id_at(lx, ly);
        if self.s.world.get(id).map_or(true, |o| p.ents[o.p as usize].kind != Kind::Belt) { return false; }
        // Swap the last belt for the way down, then come up here.
        let hand = self.s.player.hand;
        let aim = self.s.player.aim;
        self.s.player.hand = self.s.player.draw(item, 2);
        for (tx, ty) in [(lx, ly), (x, y)] { self.s.player.aim = (tx * T + T / 2, ty * T + T / 2); self.build(true); }
        let left = self.s.player.hand;
        self.s.player.hand = hand;
        if left.n > 0 && left.item == item { self.s.player.stow(&p, left); }
        self.s.player.aim = aim;
        true
    }
    /// The direction in hand has changed in the middle of dragging a belt: the last piece turns and the line goes on from it.
    pub fn turn_line(&mut self) {
        let Some((x, y)) = self.s.player.last_built.filter(|_| self.s.player.left && self.s.player.line.is_some()) else { self.s.player.last_built = None; return };
        let dir = self.s.player.hand_dir;
        self.s.player.line = Some((x, y));
        if let Some((i, _)) = self.s.player.plans.ghost_at(x, y) { self.s.player.plans.ghosts.get_mut(&i).unwrap().dir = dir; }
        let id = self.s.world.id_at(x, y);
        let p = self.p.clone();
        if let Some(e) = self.s.world.get_mut(id) { if p.ents[e.p as usize].kind == Kind::Belt { e.dir = dir; self.s.world.version += 1; } }
    }

    /// Put a ghost of what is in hand at the aim.
    pub fn plan_at_aim(&mut self, force: u8) -> bool {
        let Some((e, x, y, dir)) = self.ghost() else { return false };
        if self.s.player.last_built == Some((x, y)) { return false; }
        let from = self.s.player.last_built.replace((x, y));
        if self.p.ents[e as usize].kind == Kind::Belt && self.s.player.line.is_none() { self.s.player.line = Some((x, y)); }
        let entrance = self.goes_down(e, x, y, dir);
        let mut set = Settings::default();
        if self.p.ents[e as usize].kind == Kind::Mine { set.setup.nudge = self.nudge(); }
        let done = self.place_ghost(Ghost { p: e, x, y, dir, entrance, set, mods: vec![], flip: self.flip_for(e), ties: vec![], strung: false }, force);
        if done && self.p.ents[e as usize].kind == Kind::Pole { self.drag_wires(from, (x, y)); }
        // Easily taken for the real thing.
        if let (true, crate::plans::Tool::Ghost(i)) = (done, self.s.player.tool) { let n = self.p.items[i as usize].name.to_lowercase(); self.say(format!("You have no {n}: only planned it, as a ghost")); }
        done
    }
    /// Where an underground belt or pipe here would run: which way below ground, how many tiles at most, and how far on its other end is.
    pub fn tunnel(&self, e: Id, x: i32, y: i32, dir: u8, down: bool) -> Option<(u8, i32, Option<i32>)> {
        let q = &self.p.ents[e as usize];
        let (belt, back) = (q.kind == Kind::Underground, (dir + 2) % 4);
        if !belt && q.kind != Kind::PipeGround { return None; }
        let d = if belt && down { dir } else { back };
        let most = if belt { q.range } else { q.range - 1 };
        let mine = self.s.world.id_at(x, y);
        for k in 1..=most {
            let Some(o) = self.s.world.at(x + DX[d as usize] * k, y + DY[d as usize] * k).filter(|o| o.p == e) else { continue };
            if if belt { o.dir != dir } else { o.dir != d } { continue; }
            return Some((d, most, ((o.pair == 0 || o.pair == mine) && (!belt || o.entrance != down)).then_some(k)));
        }
        Some((d, most, None))
    }
    /// The second end of an underground belt comes out if the first is in line behind it.
    pub fn goes_down(&self, e: Id, x: i32, y: i32, dir: u8) -> bool {
        let (q, d) = (&self.p.ents[e as usize], dir as usize);
        if q.kind != Kind::Underground { return true; }
        for k in 1..=q.range {
            let (tx, ty) = (x - DX[d] * k, y - DY[d] * k);
            if let Some(o) = self.s.world.at(tx, ty) { if o.p == e && o.dir == dir { return !(o.entrance && o.pair == 0); } }
            if let Some((_, o)) = self.s.player.plans.ghost_at(tx, ty) { if o.p == e && o.dir == dir { return !o.entrance; } }
        }
        true
    }
    /// Build what is in hand at the aim. Returns whether it worked.
    pub fn build(&mut self, quiet: bool) -> bool {
        let Some((e, x, y, mut dir)) = self.ghost() else { return false };
        if let Some(why) = self.problem_text() {
            // A line dragged past a tree or a rock has a gap in it: say so.
            let left = self.s.world.at(x, y).map(|o| &self.p.ents[o.p as usize]).filter(|q| matches!(q.kind, Kind::Tree | Kind::Rock)).map(|q| q.name.to_lowercase());
            // A line begun on the last piece of an older one is no mistake.
            let same = self.s.world.at(x, y).map_or(false, |o| o.p == e && (o.x, o.y) == (x, y));
            // A line of poles may start from one that stands, and goes on with its wires.
            if same && self.p.ents[e as usize].kind == Kind::Pole { self.s.player.last_built = Some((x, y)); }
            if !quiet { if !same { self.say(why); } } else if let Some(n) = left { self.say(format!("Something is in the way: left a gap at the {n}")); }
            return false;
        }
        let p = self.p.clone();
        let item = self.s.player.hand.item;
        let kind = p.ents[e as usize].kind;
        let (mut steps, mut was) = (vec![], None);
        if let Some(belts) = self.belts_under(e, x, y, dir) {
            for id in belts { let o = self.s.world.get(id).unwrap().clone(); steps.push(Step::Del(self.as_ghost(&o))); let had = self.stacks(&o); self.s.world.remove(id); for s in had { self.hand_over(s); } }
        }
        if self.s.world.at(x, y).is_some() {
            let old = self.s.world.at(x, y).unwrap().clone();
            if old.p == e {
                let from = (old.dir, old.flip, old.entrance);
                self.s.world.get_mut(old.id).unwrap().dir = dir; self.s.world.version += 1; self.s.player.last_built = Some((x, y));
                self.did("Turned", vec![Step::Turn { x, y, from, to: (dir, from.1, from.2) }]);
                return true;
            }
            let (id, spare) = self.swap_in(old.id, e, dir);
            self.worn(id, self.s.player.hand.hurt);
            for s in spare { self.hand_over(s); }
            was = Some(old);
            if kind == Kind::PipeGround { dir = (dir + 2) % 4; self.s.player.hand_dir = dir; }
            if let Some(w) = self.s.player.plans.wants.get(&id) { let m = w.3.clone(); self.ask_modules(id, m, true); }
        } else {
            let entrance = self.goes_down(e, x, y, dir);
            let (id, lying) = self.raise(e, x, y, dir, entrance, self.flip_for(e));
            if kind == Kind::Mine { let n = self.nudge(); self.s.world.get_mut(id).unwrap().setup.nudge = n; }
            self.worn(id, self.s.player.hand.hurt);
            for s in lying { self.hand_over(s); }
            if kind == Kind::PipeGround { dir = (dir + 2) % 4; self.s.player.hand_dir = dir; }
        }
        if kind == Kind::Belt && self.s.player.line.is_none() { self.s.player.line = Some((x, y)); }
        let id = self.s.world.id_at(x, y);
        if kind == Kind::Pole { self.drag_wires(self.s.player.last_built, (x, y)); }
        let now = self.s.world.get(id).unwrap();
        match was {
            // Undoing a replacement orders the old thing back.
            Some(o) if family(&p, o.p, e) => { if o.dir != now.dir { steps.push(Step::Turn { x, y, from: (o.dir, o.flip, o.entrance), to: (now.dir, now.flip, now.entrance) }); } steps.push(Step::Upgrade { x, y, to: e, from: Some(o.p) }); }
            _ => steps.push(Step::Add(self.as_ghost(now))),
        }
        self.did(&format!("Built {}", p.ents[e as usize].name), steps);
        self.fill_ghosts(id, true);
        if let Some(k) = self.s.player.history.placed.get_mut(e as usize) { *k += 1; }
        self.s.player.hand.n -= 1;
        if self.s.player.hand.n == 0 { self.s.player.hand = self.s.player.draw(item, p.stack(item)); }
        self.s.player.spent = (self.s.player.hand.n == 0).then_some((self.s.player.aim, self.s.world.tick));
        self.s.player.last_built = Some((x, y));
        let name = p.ents[e as usize].id.clone();
        *self.s.stats.built.entry(name.clone()).or_insert(0) += 1;
        self.first(format!("built:{name}"));
        self.refresh();
        true
    }

    /// Set a building down where there is room for it. Returns it, and what was lying there.
    pub fn raise(&mut self, e: Id, x: i32, y: i32, dir: u8, entrance: bool, flip: bool) -> (u32, Vec<Stack>) {
        let p = self.p.clone();
        let (w, h) = World::dims(&p, e, dir);
        let step = self.aside(e, x, y, w, h);
        self.s.combat.clear_ruins(x, y, w, h);
        let id = self.s.world.place_raw(&p, e, x, y, dir);
        { let n = self.s.world.get_mut(id).unwrap(); n.entrance = entrance; n.flip = flip; }
        if let Aside::To(px, py) = step { self.s.player.x = px; self.s.player.y = py; }
        if p.ents[e as usize].kind == Kind::Pole { self.string_pole(id); }
        (id, cover(&p, &Ghost { p: e, x, y, dir, entrance, set: Settings::default(), mods: vec![], flip, ties: vec![], strung: false }).into_iter().filter_map(|t| self.s.world.ground.remove(&t).map(|i| Stack::new(i, 1))).collect())
    }
    /// Put a building in the place of another of its family, with what that held and was set to. Returns it, and what is left over: the old building and whatever no longer fits.
    pub fn swap_in(&mut self, old: u32, e: Id, dir: u8) -> (u32, Vec<Stack>) {
        let p = self.p.clone();
        let old = self.s.world.get(old).unwrap().clone();
        let kind = p.ents[e as usize].kind;
        let mut spare: Vec<Stack> = p.ents[old.p as usize].item.map(|i| Stack { item: i, n: 1, hurt: self.wear(old.id) }).into_iter().collect();
        let wants = self.s.player.plans.wants.remove(&old.id);
        let down = self.goes_down(e, old.x, old.y, dir);
        let ties = self.ties(&old);
        self.s.world.remove(old.id);
        let id = self.s.world.place_raw(&p, e, old.x, old.y, dir);
        let n = self.s.world.get_mut(id).unwrap();
        n.slots = old.slots; n.out = old.out; n.fuel = old.fuel; n.recipe = old.recipe; n.held = old.held; n.setup = old.setup.by_hand();
        if n.tracks.len() == old.tracks.len() { n.tracks = old.tracks; }
        if p.ents[old.p as usize].kind == kind { n.entrance = old.entrance; } else if kind == Kind::Underground { n.entrance = down; }
        if kind == Kind::Chest { let k = p.ents[e as usize].slots; spare.extend(n.slots.drain(k.min(n.slots.len())..)); n.slots.resize(k, Stack::default()); }
        n.fl = old.fl; n.flip = old.flip;
        // Work under way goes on.
        if kind == p.ents[old.p as usize].kind && old.recipe.map_or(true, |r| p.makes(e, r as usize)) { n.active = old.active; n.prog = old.prog; n.bonus = old.bonus; }
        if p.ents[e as usize].burner == p.ents[old.p as usize].burner { n.energy = old.energy; n.energy_max = old.energy_max; }
        self.tie_up(id, &ties);
        if kind == Kind::Pole { self.string_further(id, old.p); }
        let n = self.s.world.get_mut(id).unwrap();
        // Modules move across as far as there are slots; a recipe the new machine cannot make is dropped.
        let mut mods = old.mods; let k = n.mods.len().min(mods.len()); for (i, m) in mods.drain(..k).enumerate() { n.mods[i] = m; }
        spare.extend(mods);
        if kind == Kind::Assembler && old.recipe.map_or(false, |r| !p.makes(e, r as usize)) { spare.extend(self.set_recipe(id, None)); }
        if let Some(w) = wants { self.s.player.plans.wants.insert(id, (e, old.x, old.y, w.3)); }
        spare.retain(|s| s.n > 0);
        (id, spare)
    }

    pub fn rotate_entity(&mut self, id: u32, back: bool) {
        let p = self.p.clone();
        let Some(e) = self.s.world.get_mut(id) else { return };
        let q = &p.ents[e.p as usize];
        let piped = e.recipe.map_or(false, |r| p.recipes[r as usize].has_fluid());
        if !matches!(q.kind, Kind::Belt | Kind::Underground | Kind::Splitter | Kind::Inserter | Kind::Drill | Kind::Pumpjack | Kind::Tank | Kind::Mover | Kind::PipeGround | Kind::Boiler | Kind::Exchanger | Kind::Combinator) && !(q.kind == Kind::Assembler && (piped || !layout_free(&p, e.p))) { return; }
        if !e.fl.is_empty() {
            // What a pipe held stays behind in the pipes it leaves.
            let mut to = e.clone();
            let by = if q.w != q.h { 2 } else if back { 3 } else { 1 };
            to.dir = (to.dir + by) % 4; to.pair = 0;
            if q.kind == Kind::PipeGround { to.fl = vec![(0, 0); to.fl.len()]; }
            if would_mix(&self.s.world, &p, &self.layout, &to).is_some() { self.say("That would join pipes holding different fluids"); return; }
            let e = self.s.world.get_mut(id).unwrap();
            e.fl = to.fl;
        }
        let e = self.s.world.get_mut(id).unwrap();
        if q.kind == Kind::Underground {
            // Both ends of a tunnel turn together, so that it runs the other way.
            let pair = e.pair;
            for k in [id, pair] { if let Some(e) = self.s.world.get_mut(k).filter(|_| k != 0) { e.entrance = !e.entrance; e.dir = (e.dir + 2) % 4; } }
        } else { let by = if q.w != q.h { 2 } else if back { 3 } else { 1 }; e.dir = (e.dir + by) % 4; }
        self.s.world.version += 1;
    }

    pub fn put_hand_away(&mut self) {
        let h = self.s.player.hand;
        if h.n == 0 { return; }
        self.s.player.kept = None;
        let k = self.s.player.stow(&self.p.clone(), h);
        self.s.player.hand.n -= k;
        if self.s.player.hand.n > 0 { self.say("Inventory is full: this stays in hand"); }
    }
    pub fn grab(&mut self, item: Id) {
        self.put_hand_away();
        if self.s.player.hand.n > 0 { return; }
        self.s.player.tool = Tool::None;
        if let Some(i) = self.s.player.inv.iter().position(|s| s.n > 0 && s.item == item) { let n = self.p.stack(item); self.s.player.pick_up(i, item, n); }
    }

    /// Put one of what is in hand down at the aim: into a machine, onto a belt or on the ground.
    pub fn drop_one(&mut self) {
        let Some(item) = self.s.player.hand.get() else { return };
        if !self.s.player.aim_world { return; }
        let (ax, ay) = self.s.player.aim;
        let (x, y) = (ax.div_euclid(T), ay.div_euclid(T));
        if self.dist_to(ax, ay) > self.p.character.reach * T { self.say("Too far away to reach"); return; }
        let id = self.s.world.id_at(x, y);
        let done = if id == 0 {
            if self.s.world.is_water(x, y) || self.s.world.ground.contains_key(&(x, y)) { false } else { self.s.world.ground.insert((x, y), item); true }
        } else {
            let p = self.p.clone();
            let e = self.s.world.get(id).unwrap();
            if is_belt(p.ents[e.p as usize].kind) {
                let t = track_at(&p, e, x, y);
                // The half of the belt the pointer is on.
                let (fx, fy) = (ax.rem_euclid(T) - T / 2, ay.rem_euclid(T) - T / 2);
                let side = [fx, fy, -fx, -fy][e.dir as usize];
                let lane = (side > 0) as usize;
                let len = if e.tracks.len() == 2 { crate::belts::MID } else { self.layout.link_ix.get(&(id, t)).map_or(T, |i| self.layout.links[i].len[lane]) };
                crate::belts::drop_on(&mut self.s.world.get_mut(id).unwrap().tracks[t].lanes[lane], item, len)
            } else { let k = self.insert_worn(id, self.s.player.hand.some(1), true) == 1; if !k { let why = self.why_not(id, item); self.say(why); return; } k }
        };
        if done { self.s.player.hand.n -= 1; if self.s.player.hand.n == 0 { self.grab(item); } } else { self.say("No room for it there"); }
    }

    pub fn pick_ground(&mut self) {
        let (x, y) = self.s.player.tile();
        let p = self.p.clone();
        for ty in y - 1..=y + 1 { for tx in x - 1..=x + 1 {
            if let Some(i) = self.s.world.ground.get(&(tx, ty)).copied() { if self.s.player.add(&p, i, 1) == 1 { self.s.world.ground.remove(&(tx, ty)); self.gained(i, 1); } }
            let id = self.s.world.id_at(tx, ty);
            if id != 0 && is_belt(p.ents[self.s.world.get(id).unwrap().p as usize].kind) {
                let t = track_at(&p, self.s.world.get(id).unwrap(), tx, ty);
                for l in 0..2 { if let Some(it) = self.s.world.get_mut(id).unwrap().tracks[t].lanes[l].pop() { if self.s.player.add(&p, it.0, 1) == 0 { self.s.world.get_mut(id).unwrap().tracks[t].lanes[l].push(it); } else { self.gained(it.0, 1); } } }
            }
        } }
    }

    // ---- crafting by hand ----

    /// Work out how to make one craft of a recipe from `have`, taking what it uses. None if something is missing.
    fn plan(&self, r: usize, times: u32, have: &mut Vec<i64>, steps: &mut Vec<(u16, u32)>, depth: u32) -> bool {
        let rec = &self.p.recipes[r];
        if !rec.hand || !self.s.research.enabled[r] || depth > 12 { return false; }
        for (i, n) in &rec.ingr {
            let need = *n as i64 * times as i64;
            let gap = need - have[*i as usize];
            if gap > 0 {
                let Some(sub) = self.p.recipe_for(*i) else { return false };
                let c = self.p.recipes[sub].count as i64;
                let k = (gap + c - 1) / c;
                if !self.plan(sub, k as u32, have, steps, depth + 1) { return false; }
                have[*i as usize] += k * c;
            }
            have[*i as usize] -= need;
        }
        steps.push((r as u16, times));
        true
    }
    pub fn stock(&self) -> Vec<i64> { let mut v = vec![0i64; self.p.items.len()]; for s in self.s.player.inv.iter().chain([&self.s.player.hand]) { if s.n > 0 { v[s.item as usize] += s.n as i64; } } v }
    /// How many crafts of a recipe the inventory allows, up to `most`.
    pub fn craftable(&self, r: usize, most: u32) -> u32 {
        let have = self.stock();
        let can = |k: u32| self.plan(r, k, &mut have.clone(), &mut vec![], 0);
        // Double it until it fails, then close in.
        let mut no = 1;
        while no <= most && can(no) { no *= 2; }
        let (mut yes, mut no) = (no / 2, no.min(most + 1));
        while no - yes > 1 { let k = (yes + no) / 2; if can(k) { yes = k; } else { no = k; } }
        yes
    }
    /// What is missing for one craft: ": 3 more iron plate".
    fn short_of(&self, r: usize) -> String {
        let p = &self.p;
        let have = self.stock();
        let mut out = vec![];
        for (item, n) in &p.recipes[r].solid {
            let lack = *n as i64 - have[*item as usize];
            if lack <= 0 { continue; }
            out.push(format!("{lack} more {}", p.items[*item as usize].name.to_lowercase()));
        }
        if out.is_empty() { String::new() } else { format!(": {}", out.join(", ")) }
    }
    pub fn craft(&mut self, r: usize, times: u32) -> u32 {
        let p = self.p.clone();
        let mut done = 0;
        // What the crafts so far leave over is there for the next one.
        let mut pool: Vec<(Id, u32)> = vec![];
        for _ in 0..times {
            let before = self.stock();
            let mut have = before.clone();
            for (i, n) in &pool { have[*i as usize] += *n as i64; }
            let mut steps = vec![];
            if !self.plan(r, 1, &mut have, &mut steps, 0) { break; }
            let (mut used, mut spare) = (vec![], vec![]);
            for i in 0..have.len() { let d = have[i] - before[i]; if d < 0 { used.push((i as Id, -d as u32)); } else if d > 0 { spare.push((i as Id, d as u32)); } }
            for (i, n) in &used {
                let k = self.s.player.take(*i, *n);
                if k < *n { self.s.player.hand.n -= n - k; }
            }
            let tied = !pool.is_empty();
            if tied { self.s.player.jobs.last_mut().unwrap().spare.clear(); }
            let lent = std::mem::replace(&mut pool, spare.clone());
            self.s.player.jobs.push(Job { recipe: r as u16, steps, used, spare, prog: 0, tied, lent });
            done += 1;
        }
        if done == 0 { let lack = self.short_of(r);
            self.say(format!("Not enough ingredients to craft {}{lack}", p.recipes[r].name)); }
        done
    }
    /// Into the inventory; what has no room there falls on the ground.
    pub fn hand_over(&mut self, s: Stack) {
        let left = s.n - self.s.player.stow(&self.p.clone(), s);
        if left == 0 { return; }
        self.say(format!("Inventory is full: {left} {} on the ground", self.p.items[s.item as usize].name.to_lowercase()));
        let at = (self.s.player.x.div_euclid(T), self.s.player.y.div_euclid(T), 1, 1);
        self.spill(at, s.item, left, false);
    }
    /// Lay things on the free ground around a box, one to a tile, for robots to fetch if `mark` says so.
    pub fn spill(&mut self, (x, y, w, h): (i32, i32, i32, i32), item: Id, n: u32, mark: bool) {
        let mut left = n;
        for r in 1..SIZE { for ty in y - r..y + h + r { for tx in x - r..x + w + r {
            if left == 0 { return; }
            let edge = ty == y - r || ty == y + h + r - 1 || tx == x - r || tx == x + w + r - 1;
            if !edge || World::ix(tx, ty).is_none() || self.s.world.id_at(tx, ty) != 0 || self.s.world.is_water(tx, ty) || self.s.world.ground.contains_key(&(tx, ty)) { continue; }
            self.s.world.ground.insert((tx, ty), item); left -= 1;
            if mark { self.s.player.plans.litter.insert(tile(tx, ty)); }
        } } }
    }
    pub fn cancel_job(&mut self, i: usize) {
        if i >= self.s.player.jobs.len() { return; }
        // The crafts that count on what this one leaves over are planned again without it.
        let m = self.s.player.jobs[i + 1..].iter().take_while(|j| j.tied).count();
        if m > 0 {
            let r = self.s.player.jobs[i].recipe as usize;
            for k in (i..=i + m).rev() { self.cancel_job(k); }
            let at = self.s.player.jobs.len();
            if self.craftable(r, m as u32) > 0 { self.craft(r, m as u32); }
            let again = self.s.player.jobs.split_off(at);
            self.s.player.jobs.splice(i..i, again);
            return;
        }
        let mut j = self.s.player.jobs.remove(i);
        if j.tied { if i > 0 { self.s.player.jobs[i - 1].spare = std::mem::take(&mut j.lent); } else { j.used.append(&mut j.lent); } }
        for (k, n) in self.refund(&j) { self.hand_over(Stack::new(k, n)); }
    }
    pub fn job_ticks(&self, j: &Job) -> i64 { j.steps.iter().map(|(r, n)| self.p.recipes[*r as usize].ticks * *n as i64).sum() }
    fn craft_tick(&mut self) {
        let Some(j) = self.s.player.jobs.first() else { return };
        if j.prog + 1 < self.job_ticks(j) { self.s.player.jobs[0].prog += 1; return; }
        let j = self.s.player.jobs[0].clone();
        let p = self.p.clone();
        let rec = &p.recipes[j.recipe as usize];
        if !self.s.player.fits(&p, &[(rec.item, rec.count)]) { self.say("Inventory is full: crafting has stopped"); return; }
        self.s.player.jobs.remove(0);
        self.s.player.add(&p, rec.item, rec.count);
        self.gained(rec.item, rec.count);
        for (i, n) in &j.spare { self.hand_over(Stack::new(*i, *n)); }
        for (r, n) in &j.steps { let q = &p.recipes[*r as usize]; self.made(q.item, q.count * n, false); for (i, k) in &q.ingr { if let Some(u) = self.s.player.history.hand_used.get_mut(*i as usize) { *u += (k * n) as u64; } } }
    }
}
