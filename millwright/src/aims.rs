//! What turrets aim at first: the list in their window, kept with the rest of a building's settings, so that copies and
//! blueprints carry it and signals can set it.
use crate::gfx::*;
use crate::pack;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::weapons::Foe;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// A kind of enemy, by its place in the rules.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Debug)]
pub enum Prey { Unit(u8), Worm(u8), Nest(u8), /** Anything else that stands in the world, for its picture alone. */ Thing(Id) }
/// How many a turret's list holds.
pub const LIST: usize = 20;

/// Turrets that can be told what to aim at. Artillery cannot.
pub fn chooses(k: Kind) -> bool { matches!(k, Kind::Turret | Kind::Laser | Kind::Flame) }

impl Prey {
    pub fn all(p: &Protos) -> Vec<Prey> { let c = &p.combat; (0..c.units.len() as u8).map(Prey::Unit).chain((0..c.worms.len() as u8).map(Prey::Worm)).chain((0..c.nests.len() as u8).map(Prey::Nest)).collect() }
    pub fn id<'a>(&self, p: &'a Protos) -> &'a str { let c = &p.combat; match *self { Prey::Unit(k) => c.units.get(k as usize).map(|u| &u.id), Prey::Worm(k) => c.worms.get(k as usize).map(|u| &u.id), Prey::Nest(k) => c.nests.get(k as usize).map(|n| &n.id), Prey::Thing(k) => p.ents.get(k as usize).map(|e| &e.id) }.map_or("", |s| s.as_str()) }
    pub fn name(&self, p: &Protos) -> String {
        let c = &p.combat;
        match *self { Prey::Unit(k) => c.units.get(k as usize).map(|u| u.name.clone()), Prey::Worm(k) => c.worms.get(k as usize).map(|u| u.name.clone()), Prey::Nest(_) | Prey::Thing(_) => p.ents.iter().find(|e| e.id == self.id(p)).map(|e| e.name.clone()) }.unwrap_or_default()
    }
    /// By the name it has in the rules, or in the real game's blueprints.
    pub fn find(p: &Protos, id: &str) -> Option<Prey> { let id = id.strip_suffix("-turret").unwrap_or(id); Prey::all(p).into_iter().find(|q| q.id(p) == id) }
    /// Its picture on a square of `px` pixels.
    pub fn icon(&self, p: &Protos, px: i32) -> Option<Sprite> {
        match *self {
            Prey::Unit(k) => { let q = &p.combat.units[k as usize]; pack::fit(&format!("{}/3/0", q.id), px).or_else(|| pack::fit("medium-biter/3/0", px)) }
            Prey::Worm(k) => { let mut s = pack::fit("worm/3/0", px)?; if k > 0 { let c = [0xa8503a, 0x4a68b0, 0x4f9a48].map(rgb)[(k as usize - 1).min(2)]; for q in s.px.iter_mut() { if q[3] > 0 { let a = q[3]; *q = mix(*q, c, 34); q[3] = a; } } } Some(s) }
            Prey::Nest(_) | Prey::Thing(_) => pack::fit(&crate::art::key(self.id(p), 0, 0, true), px),
        }
    }
}

/// Where a kind of enemy stands in a turret's list: the higher up the sooner, what is not on it last, or not at all.
pub fn rank(s: &Setup, q: Option<Prey>) -> Option<usize> { match s.targets.iter().position(|t| Some(*t) == q) { Some(k) => Some(k), None if s.only_targets => None, None => Some(s.targets.len()) } }

impl Game {
    pub fn prey_of(&self, f: Foe) -> Option<Prey> {
        let c = &self.p.combat;
        match f {
            Foe::Unit(id) => self.s.combat.unit(id).map(|u| Prey::Unit(u.kind)),
            Foe::Ent(id) => { let e = self.s.world.get(id)?.p as usize; c.worm_of[e].map(|k| Prey::Worm(k as u8)).or(c.nest_of[e].map(|k| Prey::Nest(k as u8))) }
        }
    }
}

impl Ui {
    /// The part of a turret's window that says what it aims at. Gives where the next part goes.
    pub fn aims_window(&self, g: &Game, e: &Ent, x: i32, mut y: i32, v: &mut Vec<Elem>) -> i32 {
        let word = |v: &mut Vec<Elem>, x: i32, y: i32, t: &str| v.push(Elem::Label { x, y, size: 12, bold: false, text: t.into(), c: rgb(0xb9b2a4) });
        let told = |op| g.wired(e.id) && e.setup.circuit.as_ref().map_or(false, |c| c.has(op));
        word(v, x, y, if told(crate::circuits::Op::SetTargets) { "Aims first at, as signals say, from left to right:" } else { "Aims first at, from left to right:" });
        y += 20;
        let n = e.setup.targets.len();
        for k in 0..(n / 10 * 10 + 10).min(LIST) { v.push(Elem::Prey { r: R::new(x + k as i32 % 10 * (S + 1), y + k as i32 / 10 * (S + 1), S, S), prey: e.setup.targets.get(k).copied(), name: e.setup.targets.get(k).map_or("Choose a kind of enemy".into(), |q| format!("{}. {}  (drag to move, right-click to remove)", k + 1, q.name(&g.p))), act: Act::Aim(k) }); }
        y += (n as i32 / 10 + 1).min(LIST as i32 / 10) * (S + 1) + 6;
        v.push(Elem::Tab { r: R::new(x, y, 250, 26), text: format!("Ignores everything else: {}", if e.setup.only_targets { "on" } else { "off" }), act: Act::AimOnly, on: e.setup.only_targets });
        y + 36
    }
    /// The kinds of enemies to choose from, over the turret's window.
    pub fn prey_picker(&self, g: &Game, v: &mut Vec<Elem>) {
        let (x, y) = ((self.w - 432) / 2, 130);
        let all = Prey::all(&g.p);
        v.push(Elem::Area { r: R::new(0, 0, self.w, self.h), act: Act::Panel });
        v.push(Elem::Panel { r: R::new(x, y, 432, 60 + (all.len() as i32 + 9) / 10 * (S + 1)), title: "What to aim at".into() });
        for (k, q) in all.into_iter().enumerate() { v.push(Elem::Prey { r: R::new(x + 11 + k as i32 % 10 * (S + 1), y + 42 + k as i32 / 10 * (S + 1), S, S), prey: Some(q), name: q.name(&g.p), act: Act::Prey(q) }); }
        v.push(Elem::Button { r: R::new(x + 400, y + 6, 26, 24), text: "x".into(), act: Act::Close, on: true });
    }
    pub fn aim_press(&mut self, g: &mut Game, k: usize, right: bool) {
        let Open::Entity(id) = self.open else { return };
        let n = g.s.world.get(id).map_or(0, |e| e.setup.targets.len());
        if right { if k < n { g.adjust(id, |s| { s.targets.remove(k); }); g.circuits_changed(id); } }
        else if k < n { self.more.aim = Some(k); }
        else { self.pick = Some(Pick::Prey(k)); }
    }
    /// The button let go over the list: on another place the kind moves there, on its own another can be chosen.
    pub fn aim_drop(&mut self, g: &mut Game) {
        let (Some(k), Open::Entity(id)) = (self.more.aim.take(), self.open) else { return };
        let Some(Act::Aim(to)) = self.under(g) else { return };
        if to == k { self.pick = Some(Pick::Prey(k)); return; }
        g.adjust(id, |s| if k < s.targets.len() { let q = s.targets.remove(k); s.targets.insert(to.min(s.targets.len()), q); });
    }
    pub fn prey_choose(&mut self, g: &mut Game, q: Prey) {
        if let (Some(Pick::Prey(k)), Open::Entity(id)) = (self.pick, self.open) {
            g.adjust(id, |s| { if k < s.targets.len() && s.targets[k] != q { s.targets[k] = q; let mut seen = vec![]; for (i, t) in std::mem::take(&mut s.targets).into_iter().enumerate() { if t != q || i == k { seen.push(t); } } s.targets = seen; } else if !s.targets.contains(&q) && s.targets.len() < LIST { s.targets.push(q); } });
        }
        self.pick = None;
    }
}
