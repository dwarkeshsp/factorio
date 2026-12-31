//! Heat: reactors, heat pipes and heat exchangers. An entity's `heat` is what it holds above 15 degrees, in joules.
use crate::layout::Layout;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;

/// The temperature of the surroundings, the least at which a heat exchanger works, and the most anything here reaches.
pub const COLD: i64 = 15;
pub const WORKS: i64 = 500;
pub const MOST: i64 = 1000;
/// A reactor this hot that is destroyed goes up.
pub const GOES_UP: i64 = 900;
/// Heat in a thousandth of a unit of steam from boilers and from heat exchangers, in joules.
pub const STEAM_J: i64 = 30;
pub const HOT_J: i64 = 97;

pub fn hot(k: Kind) -> bool { matches!(k, Kind::Reactor | Kind::HeatPipe | Kind::Exchanger) }
/// Joules it takes to warm this by a thousandth of a degree.
pub fn capacity(k: Kind) -> i64 { if k == Kind::Reactor { 10_000 } else { 1000 } }
/// Temperature in thousandths of a degree.
pub fn temperature(k: Kind, e: &Ent) -> i64 { COLD * 1000 + e.heat / capacity(k) }
pub fn steam_degrees(j: i64) -> i64 { COLD + j * 5 }

/// Where heat goes in and out: tiles, and the side of the tile.
pub fn joints(p: &Protos, e: &Ent) -> Vec<(i32, i32, u8)> {
    match p.ents[e.p as usize].kind {
        Kind::HeatPipe => (0..4).map(|d| (e.x, e.y, d)).collect(),
        Kind::Reactor => [0, 2, 4].iter().flat_map(|k| [(e.x + k, e.y, 0), (e.x + 4, e.y + k, 1), (e.x + k, e.y + 4, 2), (e.x, e.y + k, 3)]).collect(),
        Kind::Exchanger => { let (x, y) = crate::layout::rot(1, 1, 3, 2, e.dir); vec![(e.x + x, e.y + y, (e.dir + 2) % 4)] }
        _ => vec![],
    }
}

/// Two things that touch: what flows between them for each degree of difference beyond `step` (thousandths of a degree), in joules a tick.
pub struct Joint { a: u32, b: u32, flow: i64, step: i64 }
#[derive(Default)]
pub struct Net { pub joints: Vec<Joint>, /** Reactors standing side by side with all three of their connections meeting. */ pub pairs: Vec<(u32, u32)> }

impl Net {
    pub fn of(w: &World, p: &Protos) -> Net {
        let mut n = Net::default();
        for e in w.iter() {
            let k = p.ents[e.p as usize].kind;
            if !hot(k) { continue; }
            let mut met: Vec<(u32, u32)> = vec![];
            for (x, y, d) in joints(p, e) {
                let (nx, ny) = (x + DX[d as usize], y + DY[d as usize]);
                let Some(o) = w.at(nx, ny).filter(|o| o.id > e.id) else { continue };
                if joints(p, o).contains(&(nx, ny, (d + 2) % 4)) { match met.iter_mut().find(|m| m.0 == o.id) { Some(m) => m.1 += 1, None => met.push((o.id, 1)) } }
            }
            for (o, times) in met {
                let ok = p.ents[w.get(o).unwrap().p as usize].kind;
                // A pipe carrying P megawatts is 1 + P / 15 degrees cooler at its far end, a reactor 1 + P / 387: half of that falls to each side.
                // As each joint is settled after the one before it, what is on its way through counts too, which these numbers allow for.
                let (flow, step) = match (k == Kind::Reactor, ok == Kind::Reactor) { (true, true) => (3_920_000 * times as i64 / 3, 1000), (false, false) => (200_000, 1000), _ => (380_000 * times as i64, 1000) };
                n.joints.push(Joint { a: e.id, b: o, flow, step });
                if times == 3 && k == Kind::Reactor && ok == Kind::Reactor { n.pairs.push((e.id, o)); }
            }
        }
        n
    }
}

impl Game {
    pub fn degrees(&self, e: &Ent) -> i64 { temperature(self.p.ents[e.p as usize].kind, e) / 1000 }
    /// Reactors next to this one that are burning fuel too.
    pub fn neighbours(&self, id: u32) -> i64 {
        self.layout.heat.pairs.iter().filter_map(|q| if q.0 == id { Some(q.1) } else if q.1 == id { Some(q.0) } else { None }).filter(|o| self.s.world.get(*o).map_or(false, |e| e.held.n > 0)).count() as i64
    }
    /// Heat runs from the warmer to the cooler.
    pub fn heat_tick(&mut self) {
        let p = self.p.clone();
        let Layout { heat, .. } = &self.layout;
        // To and fro by turns, so that heat runs as well one way as the other.
        let (n, there) = (heat.joints.len(), self.s.world.tick % 2 == 0);
        for j in (0..n).map(|k| &heat.joints[if there { k } else { n - 1 - k }]) {
            let get = |i: u32| self.s.world.get(i).map(|e| { let k = p.ents[e.p as usize].kind; (temperature(k, e), capacity(k)) });
            let (Some((ta, ca)), Some((tb, cb))) = (get(j.a), get(j.b)) else { continue };
            let apart = (ta - tb).abs();
            if apart <= j.step { continue; }
            let k = ((apart - j.step) * j.flow / 1000).min(apart * ca * cb / (ca + cb)) * (ta - tb).signum();
            self.s.world.get_mut(j.a).unwrap().heat -= k;
            self.s.world.get_mut(j.b).unwrap().heat += k;
        }
    }
    /// A reactor burns its cell whether or not anything wants the heat; above a thousand degrees the heat is lost.
    pub fn reactor(&mut self, id: u32) {
        let p = self.p.clone();
        let by = self.neighbours(id);
        let e = self.s.world.get_mut(id).unwrap();
        let power = p.ents[e.p as usize].power;
        if e.energy < power {
            if e.held.n > 0 {
                if let Some(b) = p.items[e.held.item as usize].burnt {
                    if e.out[0].n > 0 && (e.out[0].item != b || e.out[0].n >= p.stack(b)) { e.status = Status::OutputFull; e.active = false; return; }
                    e.out[0] = Stack::new(b, e.out[0].n + 1);
                }
                e.held = Stack::default();
            }
            if e.fuel.n == 0 { e.status = Status::NoFuel; e.active = false; return; }
            let i = e.fuel.item; let f = p.items[i as usize].fuel_j;
            e.held = Stack::new(e.fuel.item, 1); e.fuel.n -= 1; e.energy += f; e.energy_max = f;
            self.burned(i);
        }
        let e = self.s.world.get_mut(id).unwrap();
        e.energy -= power;
        e.heat = (e.heat + power * (1 + by)).min((MOST - COLD) * 1000 * capacity(Kind::Reactor));
        e.status = Status::Working; e.active = true;
    }
    /// Water and heat become steam of 500 degrees, once the exchanger itself is that hot.
    pub fn exchanger(&mut self, id: u32) {
        let (Some(a), Some(b)) = (self.layout.seg_of.get(&(id, 0)), self.layout.seg_of.get(&(id, 1))) else { return };
        let e = self.s.world.get(id).unwrap();
        // What doesn't make up a whole unit of steam waits for the next tick.
        let want = self.p.ents[e.p as usize].power + e.prog;
        let steam = want / HOT_J;
        let need = steam * HOT_J;
        let (sa, sb) = (&self.layout.segs[a], &self.layout.segs[b]);
        let status = if (sa.amount > 0 && sa.fluid != Some(self.p.water)) || (sb.amount > 0 && sb.fluid != Some(self.p.steam)) { Status::WrongFluid }
            else if e.heat - need < (WORKS - COLD) * 1000 * capacity(Kind::Exchanger) { Status::TooCold }
            else if sa.amount < steam / 10 { Status::NoWater }
            else if sb.amount + steam > sb.cap { Status::OutputFull }
            else { self.layout.segs[a].take(steam / 10); self.layout.segs[b].put(self.p.steam, steam, need); let (w, v) = (self.p.water, self.p.steam); self.ran(w, steam / 10, false); self.ran(v, steam, true); self.s.world.get_mut(id).unwrap().heat -= need; Status::Working };
        let e = self.s.world.get_mut(id).unwrap();
        e.status = status; e.active = status == Status::Working;
        if e.active { e.prog = want - need; }
    }
}
