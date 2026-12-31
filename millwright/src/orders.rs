//! Things asked for from afar: what construction robots are to put into a building's slots, or take out of them.
use crate::proto::*;
use crate::robots::{Robot, Task};
use crate::sim::Game;
use crate::ui::SlotRef;
use crate::world::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Order { /** What the building is and where, so that a reused number is not mistaken for it. */ pub at: (Id, i32, i32), pub put: Vec<(Id, u32)>, pub out: Vec<(Id, u32)> }

fn less(l: &mut Vec<(Id, u32)>, i: Id, n: u32) { if let Some(k) = l.iter().position(|x| x.0 == i) { l[k].1 = l[k].1.saturating_sub(n); if l[k].1 == 0 { l.remove(k); } } }
fn slots(e: &mut Ent) -> impl Iterator<Item = &mut Stack> { e.out.iter_mut().chain(&mut e.slots).chain(&mut e.mods).chain([&mut e.fuel]) }

impl Game {
    fn order(&mut self, id: u32) -> &mut Order { let e = self.s.world.get(id).unwrap(); let at = (e.p, e.x, e.y); let o = self.s.player.plans.orders.entry(id).or_default(); if o.at != at { *o = Order { at, ..Default::default() }; } o }
    /// A click on a slot of a building looked at from afar: robots are to bring what is in the hand, or to take away what lies there. The same again takes that back.
    pub fn order_slot(&mut self, id: u32, r: SlotRef, right: bool) {
        let p = self.p.clone();
        let Some(e) = self.s.world.get(id) else { return };
        let name = p.ents[e.p as usize].name.to_lowercase();
        let here = match r { SlotRef::Slot(i) => e.slots.get(i), SlotRef::Out(i) => e.out.get(i), SlotRef::Fuel => Some(&e.fuel), SlotRef::Mod(i) => e.mods.get(i) }.copied().unwrap_or_default();
        let held = match self.s.player.tool { crate::plans::Tool::Ghost(i) => Some(i), _ => self.s.player.hand.get() };
        let Some(i) = held else {
            let waits: u32 = self.s.player.plans.orders.get(&id).map_or(0, |o| o.put.iter().map(|x| x.1).sum());
            if here.n == 0 {
                // An empty slot with nothing in the hand: whatever was asked for is not to come after all.
                if waits > 0 { self.order(id).put.clear(); self.say("Robots will not bring it after all"); }
                else if matches!(r, SlotRef::Mod(_)) && self.s.player.plans.wants.remove(&id).is_some() { self.s.player.plans.swaps.remove(&id); self.say("Robots will not bring it after all"); }
                else { self.say("Take something in the hand first: robots will bring it"); }
            } else {
                let n = if right { (here.n + 1) / 2 } else { here.n };
                let o = self.order(id);
                if o.out.iter().any(|x| x.0 == here.item) { o.out.retain(|x| x.0 != here.item); self.say("It stays there after all"); }
                else { o.out.push((here.item, n)); self.say(format!("Robots are to take {n} {} out of the {name}", p.items[here.item as usize].name.to_lowercase())); }
            }
            self.order_done(id);
            self.s.world.version += 1;
            return;
        };
        let thing = p.items[i as usize].name.to_lowercase();
        if let SlotRef::Mod(k) = r {
            if !self.module_fits(id, i) { self.say(format!("{} does not go in there", p.items[i as usize].name)); return; }
            if here.get() == Some(i) { return; }
            let e = self.s.world.get(id).unwrap();
            let mut list: Vec<Id> = e.mods.iter().enumerate().filter(|m| m.0 != k && m.1.n > 0).map(|m| m.1.item).chain(self.lacks(id)).collect();
            if list.len() >= e.mods.len() { self.say("All its places are spoken for"); return; }
            list.push(i);
            if here.n > 0 { self.s.player.plans.swaps.insert(id); }
            self.ask_modules(id, list, false);
            self.s.world.version += 1;
            return;
        }
        if matches!(r, SlotRef::Out(_)) { self.say("Only finished things come out there"); return; }
        // Would the building take it? It is tried on a copy.
        let was = self.s.world.get(id).unwrap().clone();
        let takes = self.insert(id, i, 1, true) > 0;
        *self.s.world.get_mut(id).unwrap() = was;
        if !takes { let why = self.why_not(id, i); self.say(why); return; }
        let n = if right { 1 } else { p.stack(i) };
        let o = self.order(id);
        match o.put.iter_mut().find(|x| x.0 == i) { Some(x) => x.1 += n, None => o.put.push((i, n)) }
        self.s.world.version += 1;
        self.say(format!("Robots are to bring {n} {thing} to the {name}"));
    }
    /// Robots are to take one of these out.
    pub fn fetch(&mut self, id: u32, i: Id) { let o = self.order(id); match o.out.iter_mut().find(|x| x.0 == i) { Some(x) => x.1 += 1, None => o.out.push((i, 1)) } }
    fn order_done(&mut self, id: u32) { let l = &mut self.s.player.plans.orders; if l.get(&id).map_or(false, |o| o.put.is_empty() && o.out.is_empty()) { l.remove(&id); } }
    /// A robot with things that were asked for. What does not fit goes back with it, and is not sent again.
    pub fn order_in(&mut self, r: &mut Robot, id: u32) {
        let Some(s) = r.load.first().copied() else { return };
        let k = self.insert_worn(id, s, true);
        r.load[0].n -= k; r.load.retain(|s| s.n > 0);
        less(&mut self.order(id).put, s.item, s.n); self.order_done(id);
    }
    /// A robot fetches a load of what is to come out.
    pub fn order_out(&mut self, r: &mut Robot, id: u32) {
        let Some(&(item, n)) = self.s.player.plans.orders.get(&id).and_then(|o| o.out.first()) else { return };
        let most = n.min(self.robot_cargo()); let mut got = 0;
        for s in slots(self.s.world.get_mut(id).unwrap()) { if s.n > 0 && s.item == item && got < most { let k = s.n.min(most - got); let some = s.some(k); s.n -= k; got += k; match r.load.iter_mut().find(|l| l.item == item) { Some(l) => l.pour(some, k), None => r.load.push(some) } } }
        less(&mut self.order(id).out, item, if got == 0 { n } else { got }); self.order_done(id);
        // Modules and settings may have changed what the machine does.
        self.s.world.version += 1;
    }
    /// What robots are still to do about a building, in words.
    pub fn order_text(&self, e: &Ent, f: &mut Vec<String>) {
        let Some(o) = self.s.player.plans.orders.get(&e.id).filter(|o| o.at == (e.p, e.x, e.y)) else { return };
        let list = |l: &[(Id, u32)]| l.iter().map(|(i, n)| format!("{n} {}", self.p.items[*i as usize].name.to_lowercase())).collect::<Vec<_>>().join(", ");
        for (t, l, task) in [("Robots are to bring", &o.put, Task::Bring(e.id)), ("Robots are to take out", &o.out, Task::Take(e.id))] { if let Some(first) = l.first() { f.push(format!("{t} {}", list(l))); if let Some(t) = self.robots_say(e.cx2(), e.cy2(), matches!(task, Task::Bring(_)).then_some(first.0), &[task]) { f.push(t); } } }
    }
}
