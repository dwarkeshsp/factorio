//! What is set on locomotives and wagons, to be copied from one to another.
use crate::dispatch::*;
use crate::sim::Game;
use crate::proto::Id;
use crate::trains::*;
use serde::{Deserialize, Serialize};

/// Everything that is set on a car. The schedule and group are those of its train, and only locomotives hand them on.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct CarSet { pub item: Id, pub color: Option<[u8; 3]>, pub painted: bool, pub sieve: Vec<Option<Id>>, pub limit: Option<u16>, pub held: bool, pub plan: Plan, pub group: Option<String> }

impl Game {
    pub fn car_set(&self, id: u32) -> Option<CarSet> {
        let (t, k) = self.car_at(id)?;
        let c = &t.cars[k];
        let loco = car_kind(&self.p, c.item) == Some(CarKind::Loco);
        Some(CarSet { item: c.item, color: c.color, painted: c.painted, sieve: c.sieve.clone(), limit: c.limit, held: c.held, plan: if loco { t.plan.clone() } else { Plan::default() }, group: t.group.clone().filter(|_| loco) })
    }
    /// Shift+right-click on a car copies what is set on it, Shift+left-click gives it to another of its kind.
    pub fn copy_coach(&mut self, right: bool, afar: bool) -> bool {
        if self.car_in_hand().is_some() || (!right && self.ghost().is_some()) { return false; }
        let Some(id) = self.coach_under(self.s.player.aim.0, self.s.player.aim.1) else { return false };
        if right { self.s.trains.copied = self.car_set(id); self.say("Settings copied"); return true; }
        let Some(s) = self.s.trains.copied.clone() else { return true };
        let p = self.p.clone();
        let (kind, item) = (|i| car_kind(&p, i), self.coach(id).unwrap().item);
        if kind(item) != kind(s.item) { self.say("Those settings are for another kind of car"); return true; }
        if !afar && !self.car_near(id) { self.say("Too far away to reach"); return true; }
        self.give_set(id, &s);
        if kind(item) == Some(CarKind::Loco) {
            let t = self.car_at(id).unwrap().0.id;
            // Out of its old group first, so that the others there keep their orders.
            self.join_group(t, None);
            self.edit_plan(t, |p| *p = s.plan.clone());
            if s.group.is_some() { self.join_group(t, s.group.clone()); }
        }
        self.say("Settings pasted");
        true
    }
    /// Everything but the schedule.
    pub fn give_set(&mut self, id: u32, s: &CarSet) {
        let Some(c) = self.coach_mut(id) else { return };
        (c.color, c.painted, c.held) = (s.color, s.painted, s.held);
        if !c.sieve.is_empty() { c.limit = s.limit; for (k, f) in c.sieve.iter_mut().enumerate() { *f = s.sieve.get(k).copied().flatten(); } }
    }
}
