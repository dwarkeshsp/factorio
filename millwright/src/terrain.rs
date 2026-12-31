//! Fish, cliffs, and land that was once water.
use crate::layout::Index;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Terrain {
    /// The middle tile of each fish's round, in order. None until the first tick of a map.
    #[serde(default)] pub fish: Option<Vec<(i32, i32)>>,
    /// Water filled by the player, which can be dug out again.
    #[serde(default)] pub filled: BTreeSet<(i32, i32)>,
    /// When fish can be eaten again.
    #[serde(default)] pub ready: u64,
}

/// Fish caught at once, and the health one gives back.
pub const CATCH: u32 = 5;
const HEALS: i64 = 80;

/// Where a fish is now: it swims to and fro around its middle, a tile and a quarter either way. Position in sub-tile units, and whether it heads right.
pub fn swim(home: (i32, i32), tick: u64) -> (i32, i32, bool) {
    let h = hash(97, home.0, home.1) as u64;
    let wave = |period: u64, at: u64| { let k = ((tick + at) % period) as i64; let half = period as i64 / 2; let up = k < half; let v = if up { k } else { period as i64 - k }; ((v * 640 / half - 320) as i32, up) };
    let (dx, right) = wave(700 + h % 500, h >> 9); let (dy, _) = wave(900 + (h >> 5) % 600, h >> 14);
    (home.0 * T + T / 2 + dx, home.1 * T + T / 2 + dy, right)
}
fn open_water(w: &World, x: i32, y: i32) -> bool { (-2..=2).all(|b| (-2..=2).all(|a| World::ix(x + a, y + b).map_or(false, |i| w.water[i]))) }
/// The fish of a new map.
fn stock(w: &World) -> Vec<(i32, i32)> { (2..SIZE - 2).flat_map(|y| (2..SIZE - 2).map(move |x| (x, y))).filter(|q| hash(w.seed ^ 0xF15, q.0, q.1) % 1000 < 12 && open_water(w, q.0, q.1)).collect() }

/// Lines of cliffs with gaps, away from the middle of the map. They follow the contours of a made-up height.
pub fn raise(w: &mut World, p: &Protos) {
    let Some(e) = p.ents.iter().position(|e| e.kind == Kind::Cliff) else { return };
    let (n, c, seed) = (SIZE / 2, SIZE / 2, w.seed);
    let off = OLD / 2;
    let often = p.terms.get("cliffs.frequency") as i32;
    if often == 0 || p.terms.get("cliffs.continuity") == 0 { return; }
    let gaps = 400 - p.terms.steps("cliffs.continuity") * 60;
    let high = |x: i32, y: i32| (noise(seed ^ 51, x * 2 - off, y * 2 - off, 90) + noise(seed ^ 52, x * 2 - off, y * 2 - off, 28) / 3) * often / 33_000;
    let mut last: Vec<i32> = (0..n + 1).map(|x| high(x, 0)).collect();
    for y in 0..n - 1 {
        let next: Vec<i32> = (0..n + 1).map(|x| high(x, y + 1)).collect();
        for x in 1..n - 1 {
            let here = last[x as usize];
            if here == last[x as usize + 1] && here == next[x as usize] { continue; }
            let (tx, ty) = (x * 2, y * 2);
            // None near the start, broken by gaps every so often, and whole regions without any.
            if ((tx - c) as i64).pow(2) + ((ty - c) as i64).pow(2) < 130 * 130 || noise(seed ^ 53, tx, ty, 14) < gaps || noise(seed ^ 54, tx, ty, 200) < 430 { continue; }
            if (-1..=2).any(|b| (-1..=2).any(|a| World::ix(tx + a, ty + b).map_or(true, |i| w.water[i] || w.grid[i] != 0 && (0..2).contains(&a) && (0..2).contains(&b) || w.ore[i].n > 0 && w.ore[i].item == p.crude))) { continue; }
            w.place_raw(p, e as Id, tx, ty, 0);
        }
        last = next;
    }
}
/// Which of the four sides a cliff goes on to, for its picture.
pub fn run(w: &World, e: &Ent) -> u8 { (0..4).fold(0, |m, d| if w.at(e.x + DX[d] * 2, e.y + DY[d] * 2).map_or(false, |o| o.p == e.p) { m | 1 << d } else { m }) }

impl Game {
    pub fn fish(&self) -> &[(i32, i32)] { self.s.terrain.fish.as_deref().unwrap_or(&[]) }
    /// Where a fish is now. One that is marked to be caught holds still.
    pub fn swims(&self, home: (i32, i32)) -> (i32, i32, bool) { swim(home, self.s.player.plans.fish.get(&crate::plans::tile(home.0, home.1)).copied().unwrap_or(self.s.world.tick)) }
    /// The fish at a point, if one is within `r` of it.
    pub fn fish_near(&self, x: i32, y: i32, r: i32) -> Option<usize> {
        let f = self.fish();
        // They are kept in rows, so only a few of them need looking at.
        let row = y.div_euclid(T);
        let (a, b) = (f.partition_point(|h| h.1 < row - 3), f.partition_point(|h| h.1 <= row + 3));
        (a..b).filter(|i| (f[*i].0 * T - x).abs() < 4 * T).map(|i| { let q = self.swims(f[i]); ((q.0 - x).pow(2) + (q.1 - y).pow(2), i) }).filter(|q| q.0 <= r * r).min().map(|q| q.1)
    }
    pub fn fish_on(&self, tx: i32, ty: i32) -> Option<usize> { let f = self.fish(); let (a, b) = (f.partition_point(|h| h.1 < ty - 2), f.partition_point(|h| h.1 <= ty + 2)); (a..b).find(|i| { let q = self.swims(f[*i]); (q.0.div_euclid(T), q.1.div_euclid(T)) == (tx, ty) }) }
    pub fn lose_fish(&mut self, i: usize) { if let Some(f) = &mut self.s.terrain.fish { f.remove(i); } }
    /// Everything alive in the water within `r` of a point dies.
pub fn kill_fish(&mut self, x: i32, y: i32, r: i32) {
        let t = self.s.world.tick;
        let row = y.div_euclid(T);
        let Some(f) = self.s.terrain.fish.as_mut() else { return };
        // They are kept in rows, so only those near need looking at.
        let k = r / T + 3;
        let (a, b) = (f.partition_point(|h| h.1 < row - k), f.partition_point(|h| h.1 <= row + k));
        for i in (a..b).rev() { let q = swim(f[i], t); if ((q.0 - x) as i64).pow(2) + ((q.1 - y) as i64).pow(2) <= (r as i64).pow(2) { f.remove(i); } }
    }

    pub fn terrain_tick(&mut self) {
        if self.s.terrain.fish.is_none() { let f = if self.p.find_item("raw-fish").is_some() { let mut f = stock(&self.s.world); f.sort_by_key(|q| (q.1, q.0)); f } else { vec![] }; self.s.terrain.fish = Some(f); }
    }
    /// A left click with fish in hand. True if that is what the click was for.
    pub fn use_on_land(&mut self) -> bool {
        let Some(i) = self.s.player.hand.get() else { return false };
        let (x, y) = self.s.player.aim;
        let (tx, ty) = (x.div_euclid(T), y.div_euclid(T));
        let t = self.s.world.tick;
        match self.p.items[i as usize].id.as_str() {
            "raw-fish" => {
                // Five of them go back into the water they are clicked on; anywhere else one is eaten.
                if self.s.player.hand.n >= CATCH && open_water(&self.s.world, tx, ty) && self.dist_to(x, y) <= self.p.character.reach * T {
                    let f = self.s.terrain.fish.get_or_insert_with(Vec::new);
                    if let Err(k) = f.binary_search_by_key(&(ty, tx), |q| (q.1, q.0)) { f.insert(k, (tx, ty)); self.spend(i, CATCH); }
                    return true;
                }
                if t < self.s.terrain.ready { return true; }
                if self.s.player.harm == 0 { self.say("You are in full health"); return true; }
                self.s.terrain.ready = t + 30;
                let most = self.p.combat.player.health;
                self.s.player.harm = (self.s.player.harm - HEALS * most / 250).max(0);
                self.spend(i, 1);
                true
            }
            _ => false,
        }
    }
    fn spend(&mut self, i: Id, n: u32) { self.s.player.hand.n -= n; if self.s.player.hand.n == 0 { let k = self.s.player.take(i, self.p.stack(i)); self.s.player.hand = Stack::new(i, k); } }
    /// Is there landfill here with nothing on it?
    pub fn can_dig(&self, tx: i32, ty: i32) -> bool { self.s.terrain.filled.contains(&(tx, ty)) && self.s.world.id_at(tx, ty) == 0 && !self.s.world.floor.contains_key(&(tx, ty)) && !self.s.world.ground.contains_key(&(tx, ty)) && self.s.player.tile() != (tx, ty) }
    pub fn dig_out(&mut self, tx: i32, ty: i32) { self.s.terrain.filled.remove(&(tx, ty)); self.s.world.water[World::ix(tx, ty).unwrap()] = true; self.s.world.version += 1; }
    /// Dig landfill out again under the brush, where nothing stands on it. Gives the tiles.
    pub fn dig(&mut self, i: Id, x: i32, y: i32, n: i32) -> usize {
        let p = self.p.clone();
        let mut dug = 0;
        for ty in y..y + n { for tx in x..x + n {
            if !self.can_dig(tx, ty) { continue; }
            if self.s.player.add(&p, i, 1) == 0 { self.say("Inventory is full"); return dug; }
            self.dig_out(tx, ty);
            dug += 1;
        } }
        dug
    }
    /// Does any pipe opening of this machine lead to a segment too long to flow?
    pub fn overlong(&self, id: u32) -> bool { let ix: &Index = &self.layout.seg_of; (0..8).any(|b| ix.get(&(id, b)).map_or(false, |s| self.layout.segs[s].long)) }
}
