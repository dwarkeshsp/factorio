//! Magazines that were begun. In a stack of ammunition `hurt` is what has been fired from it, shared out over all of it, so that
//! splitting and joining stacks neither makes nor loses a shot.
use crate::{proto::*, sim::*, vehicles::*, world::*};

/// One shot, as it is counted in `Stack::hurt`.
pub const SHOT: u64 = 10_000;

impl Stack {
    /// A magazine with this many shots left in it.
    pub fn begun(item: Id, left: u32, shots: u32) -> Stack { if left == 0 { Stack::default() } else { Stack { item, n: 1, hurt: ((shots.saturating_sub(left)) as u64 * SHOT) as u32 } } }
    /// Shots fired from the magazine on top, out of `shots`.
    pub fn fired(&self, shots: u32) -> u32 { ((self.n as u64 * self.hurt as u64 + SHOT / 2) / SHOT).min(shots.max(1) as u64 - 1) as u32 }
    /// Take the magazine on top, the one that was begun: what is left in it.
    pub fn unpack(&mut self, shots: u32) -> Stack {
        if self.n == 0 { return Stack::default(); }
        let (all, gone) = (self.n as u64 * self.hurt as u64, self.fired(shots));
        self.n -= 1;
        self.hurt = if self.n == 0 { 0 } else { (all.saturating_sub(gone as u64 * SHOT) / self.n as u64) as u32 };
        Stack::new(self.item, shots.max(1) - gone)
    }
    /// Several begun magazines together make whole ones: the empty ones are gone.
    pub fn refill(&mut self, shots: u32) {
        let full = shots as u64 * SHOT;
        while self.n > 1 && full > 0 && self.n as u64 * self.hurt as u64 + self.n as u64 >= full { let all = self.n as u64 * self.hurt as u64; self.n -= 1; self.hurt = (all.saturating_sub(full) / self.n as u64) as u32; }
    }
}
impl Protos {
    /// Shots in a magazine; 0 for what is no ammunition.
    pub fn shots(&self, item: Id) -> u32 { self.combat.ammo_of.get(item as usize).copied().flatten().map_or(0, |a| a.shots) }
    /// The magazine in a gun as a thing in a slot again. In a gun `n` counts the shots left.
    pub fn as_magazine(&self, open: Stack) -> Stack { Stack::begun(open.item, open.n, self.shots(open.item)) }
}
impl Mount {
    /// Everything loaded, as one stack where it is of one kind.
    pub fn loaded(&self, p: &Protos) -> Vec<Stack> { join(p, self.ammo, self.open) }
}
/// A gun's spare magazines and the one in use: together if they are alike.
pub fn join(p: &Protos, ammo: Stack, open: Stack) -> Vec<Stack> {
    let m = p.as_magazine(open);
    if m.n == 0 { return vec![ammo].into_iter().filter(|s| s.n > 0).collect(); }
    if ammo.n == 0 || ammo.item != m.item { return [ammo, m].into_iter().filter(|s| s.n > 0).collect(); }
    let mut all = ammo; all.pour(m, 1);
    vec![all]
}

impl Game {
    /// Put carried ammunition, guns or armor where they are used from. Returns how many went.
    pub fn arm(&mut self, item: Id, n: u32) -> u32 {
        let p = self.p.clone();
        if p.shots(item) == 0 { let k = self.equip(item, n); self.s.player.take(item, k); return k; }
        let got = self.s.player.draw(item, n);
        let k = self.equip_stack(got);
        if k < got.n { self.s.player.stow(&p, got.some(got.n - k)); }
        k
    }
    /// Take the begun magazine of one of the player's guns out of it, onto the spare ones if they are of its kind, else into the bag.
    pub(crate) fn unchamber(&mut self, i: usize) {
        let p = self.p.clone();
        let f = &mut self.s.player.f;
        let m = p.as_magazine(std::mem::take(&mut f.open_mag[i]));
        if m.n == 0 { return; }
        if f.ammo[i].n == 0 || f.ammo[i].item == m.item { f.ammo[i].pour(m, 1); f.ammo[i].refill(p.shots(m.item)); } else { self.s.player.stow(&p, m); }
    }
    /// The same for a gun of a vehicle; what does not go with the rest goes in the trunk.
    pub(crate) fn unchamber_car(&mut self, id: u32, k: usize) {
        let p = self.p.clone();
        let Some(c) = self.car_mut(id) else { return };
        let m = p.as_magazine(std::mem::take(&mut c.guns[k].open));
        if m.n == 0 { return; }
        if c.guns[k].ammo.n == 0 || c.guns[k].ammo.item == m.item { c.guns[k].ammo.pour(m, 1); c.guns[k].ammo.refill(p.shots(m.item)); } else { c.stow(&p, m); }
    }
}
