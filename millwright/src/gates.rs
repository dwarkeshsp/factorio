//! Gates: walls that open for the player and their vehicles, and close behind them.
use crate::ordnance::dist;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;

/// Steps from shut to open, one a tick.
pub const OPEN: i32 = 16;

impl Game {
    /// Group gates that touch end to end, and list mines and big guns, whenever the map has changed.
    pub fn list_arms(&mut self) {
        let p = self.p.clone();
        let kind = |e: &Ent| p.ents[e.p as usize].kind;
        let (mut mines, mut big, mut gates, mut radars) = (vec![], vec![], vec![], vec![]);
        for e in self.s.world.iter() { match kind(e) { Kind::Mine => mines.push(e.id), Kind::Artillery => big.push(e.id), Kind::Gate => gates.push(e.id), Kind::Radar => radars.push(e.id), _ => {} } }
        let mut done = std::collections::BTreeSet::new();
        let mut rows = vec![];
        for id in gates {
            if !done.insert(id) { continue; }
            let e = self.s.world.get(id).unwrap();
            let (x, y, along) = (e.x, e.y, gate_axis(e));
            let mut row = vec![id];
            for s in [-1, 1] {
                let mut k = 1;
                while let Some(o) = self.s.world.at(x + along.0 * s * k, y + along.1 * s * k).filter(|o| kind(o) == Kind::Gate && gate_axis(o) == along) { done.insert(o.id); row.push(o.id); k += 1; }
            }
            rows.push(row);
        }
        self.arms = crate::ordnance::Arms { mines, gates: rows, big, radars, hush: false };
    }
    /// Whoever gates open for: where they are and how far they move in a tick. Vehicles and trains add themselves here.
    fn comers(&self) -> Vec<((i32, i32), (i32, i32))> {
        let pl = &self.s.player;
        let mut v = if pl.down.is_some() { vec![] } else { vec![((pl.x, pl.y), if pl.walking || self.s.garage.riding.is_some() { pl.speed } else { (0, 0) })] };
        for c in &self.s.garage.cars { if self.make(c.item) != Some(crate::vehicles::Make::Spider) { v.push((c.at(), ((c.vel.0 / 256) as i32, (c.vel.1 / 256) as i32))); } }
        v
    }
    /// `phase` is how far it is open, `active` whether the circuit network holds it open.
    pub fn gates_tick(&mut self) {
        if self.arms.gates.is_empty() { return; }
        let who = self.comers();
        for row in self.arms.gates.clone() {
            let ents: Vec<&Ent> = row.iter().filter_map(|i| self.s.world.get(*i)).collect();
            // Those standing close hold it open; those coming towards it get it opened in time, sooner the faster they are.
            let open = ents.iter().any(|e| self.yard.gates.contains(&e.id) || who.iter().any(|(at, v)| {
                let m = (e.x * T + T / 2, e.y * T + T / 2);
                let d = dist(*at, m);
                let speed = isqrt((v.0 as i64).pow(2) + (v.1 as i64).pow(2));
                let coming = (m.0 - at.0) as i64 * v.0 as i64 + (m.1 - at.1) as i64 * v.1 as i64 > 0;
                d < 5 * T as i64 / 2 || (coming && d < 5 * T as i64 / 2 + speed * (OPEN as i64 + 1))
            }));
            // A wall at the row that is wired tells whoever comes, and may take charge of the gates.
            let ids: Vec<u32> = ents.iter().map(|e| e.id).collect();
            let (open, held) = self.gate_rule(&ids, open);
            let ents: Vec<&Ent> = ids.iter().filter_map(|i| self.s.world.get(*i)).collect();
            let t2 = |e: &Ent| ((e.x, e.y), e.id);
            let spots: Vec<((i32, i32), u32)> = ents.iter().map(|e| t2(e)).collect();
            // It never shuts on anyone standing in it.
            let busy = |g: &Game| ids.iter().any(|i| g.yard.gates.contains(i)) || spots.iter().any(|((x, y), _)| who.iter().any(|(a, _)| (a.0 - x * T - T / 2).abs() < T && (a.1 - y * T - T / 2).abs() < T) || g.s.combat.units.iter().any(|u| (u.x - x * T - T / 2).abs() < T * 3 / 4 && (u.y - y * T - T / 2).abs() < T * 3 / 4));
            let now = ents.first().map_or(0, |e| e.phase);
            let next = if open { (now + 1).min(OPEN) } else if now > 0 && busy(self) { now } else { (now - 1).max(0) };
            if next != now || ents.iter().any(|e| e.phase != next) { for (_, id) in &spots { let e = self.s.world.get_mut(*id).unwrap(); e.phase = next; e.active = held; } }
        }
    }
}
/// Which way a row of gates runs: across the way it faces.
pub fn gate_axis(e: &Ent) -> (i32, i32) { if e.dir % 2 == 0 { (1, 0) } else { (0, 1) } }
