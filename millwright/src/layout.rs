//! Connections worked out from what is built where: belt links, fluid segments and electric networks.
//! Rebuilt whenever the world's version changes; nothing here is saved.
use crate::proto::*;
use crate::world::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Join { End, Straight, Side { lane: usize } }
#[derive(Clone, Copy, Debug)]
pub struct Link { pub id: u32, pub track: usize, pub next: u32, pub next_track: usize, pub join: Join, pub len: [i32; 2], pub speed: i32,
    /// Joining the open half of an underground belt from the side: which items meet its hood, those that land further on or those further back.
    pub half: Option<bool> }

#[derive(Default)]
/// Joined pipes and tanks, sharing what they hold.
pub struct Segment { pub fluid: Option<Id>, pub amount: i64, pub cap: i64, pub members: Vec<(u32, usize, i64)>,
    /// The heat in it, if it is steam, in joules; the box of tiles it spans; and whether that is wider than `REACH`, so that nothing flows until a pump breaks it up.
    pub hot: i64, pub span: [i32; 4], pub long: bool }
/// The most tiles pipes joined together may span.
pub const REACH: i32 = 320;
/// The most that passes one opening in a tick.
const FLOW: i64 = 100_000;
impl Segment {
    /// How much an opening lets out of this in a tick, the more the fuller it is, and how much it lets in, the more the emptier.
    pub fn gives(&self) -> i64 { if self.long || self.cap == 0 { 0 } else { (FLOW * self.amount + self.cap - 1) / self.cap } }
    pub fn accepts(&self) -> i64 { if self.long || self.cap == 0 { 0 } else { (FLOW * (self.cap - self.amount) + self.cap - 1) / self.cap } }
    /// Take fluid out; returns the heat that goes with it.
    pub fn take(&mut self, n: i64) -> i64 { let j = if self.amount > 0 { (self.hot as i128 * n as i128 / self.amount as i128) as i64 } else { 0 }; self.amount -= n; self.hot -= j; if self.amount == 0 { self.hot = 0; } j }
    pub fn put(&mut self, f: Id, n: i64, hot: i64) { self.fluid = Some(f); self.amount += n; self.hot += hot; }
    /// Joules in a thousandth of a unit.
    pub fn warmth(&self) -> i64 { if self.amount > 0 { self.hot / self.amount } else { 0 } }
}

/// Looks things up by entity and by its track or fluid box, without hashing: this is read many times a tick.
#[derive(Default)]
pub struct Index(Vec<[u32; 8]>);
impl Index {
    fn sized(n: usize) -> Index { Index(vec![[u32::MAX; 8]; n]) }
    pub fn insert(&mut self, k: (u32, usize), v: usize) { self.0[k.0 as usize][k.1] = v as u32; }
    pub fn get(&self, k: &(u32, usize)) -> Option<usize> { match self.0.get(k.0 as usize).map(|r| r[k.1]) { None | Some(u32::MAX) => None, Some(v) => Some(v as usize) } }
}

#[derive(Default)]
pub struct Layout {
    pub version: u64,
    /// Belt tracks, downstream first.
    pub links: Vec<Link>,
    pub link_ix: Index,
    /// The tracks that feed each track, and whether it needs looking at: a track where nothing moved stays put until it, or
    /// the one it feeds, changes.
    pub feeds: Vec<[u32; 3]>, pub awake: Vec<bool>,
    pub segs: Vec<Segment>,
    /// The segment each fluid box is part of or, for machines that keep their own fluids, opens onto.
    pub seg_of: Index,
    /// Electric network of each entity, or -1.
    pub net: Vec<i32>,
    pub nets: usize,
    /// Every network of whatever stands in the reach of more than one.
    pub both: Vec<Vec<i32>>, /** Where in `both` each entity stands, counted from 1. */ pub many: Vec<u32>,
    /// What modules and beacons do to each entity, in percent added.
    pub fx: Vec<Effect>,
    /// Machines with something to do each tick, and whatever makes, stores or takes electricity, in order of id.
    pub works: Vec<u32>, pub electric: Vec<u32>,
    /// Roboports and logistic chests, with the robot network each belongs to.
    pub robots: crate::robots::Net,
    /// Red and green networks, and the tracks of belts that a condition has stopped.
    pub web: crate::circuits::Web, pub held: Vec<bool>, pub any_held: bool,
    pub heat: crate::heat::Net,
}

pub fn is_belt(k: Kind) -> bool { matches!(k, Kind::Belt | Kind::Underground | Kind::Splitter) }

/// Rotate a tile inside an unrotated w by h box to where it lands for a direction.
pub fn rot(lx: i32, ly: i32, w: i32, h: i32, dir: u8) -> (i32, i32) { match dir { 0 => (lx, ly), 1 => (h - 1 - ly, lx), 2 => (w - 1 - lx, h - 1 - ly), _ => (ly, w - 1 - lx) } }

/// Which track of a belt-like entity runs over a tile.
pub fn track_at(p: &Protos, e: &Ent, x: i32, y: i32) -> usize {
    if p.ents[e.p as usize].kind != Kind::Splitter { return 0; }
    let first = match e.dir { 0 => (e.x, e.y), 1 => (e.x, e.y), 2 => (e.x + 1, e.y), _ => (e.x, e.y + 1) };
    if (x, y) == first { 0 } else { 1 }
}
pub fn track_tile(p: &Protos, e: &Ent, t: usize) -> (i32, i32) {
    if p.ents[e.p as usize].kind != Kind::Splitter { return (e.x, e.y); }
    match (e.dir, t) { (0, 0) | (1, 0) => (e.x, e.y), (0, _) => (e.x + 1, e.y), (1, _) => (e.x, e.y + 1), (2, 0) => (e.x + 1, e.y), (2, _) => (e.x, e.y), (_, 0) => (e.x, e.y + 1), _ => (e.x, e.y) }
}

/// Does this kind keep its fluids to itself, rather than share them with the pipes it touches? A lab's opened packs count as such.
pub fn keeps(k: Kind) -> bool { matches!(k, Kind::Assembler | Kind::Pumpjack | Kind::Mover | Kind::Lab) }

/// Does turning this never give its mirror image? Then it remembers which of the two it is.
pub fn mirrors(p: &Protos, e: Id) -> bool { let q = &p.ents[e as usize]; q.kind == Kind::Pumpjack || (q.kind == Kind::Assembler && !q.crafts.iter().any(|c| c == "craft" || c == "assemble")) }
/// The direction and handedness of the mirror image.
pub fn mirrored(p: &Protos, e: Id, dir: u8, flip: bool, vertical: bool) -> (u8, bool) {
    if p.ents[e as usize].kind == Kind::Tank { return ((dir + 1) % 4, false); }
    (if (dir % 2 == 0) == vertical { (dir + 2) % 4 } else { dir }, mirrors(p, e) && !flip)
}
/// Fluid openings: (box, tile, direction it faces). An opening the machine's recipe has no use for has box `NONE`.
pub const NONE: usize = usize::MAX;
pub fn ports(p: &Protos, e: &Ent) -> Vec<(usize, i32, i32, u8)> {
    let q = &p.ents[e.p as usize];
    let at = |b: usize, lx: i32, ly: i32, d: u8| { let (lx, d) = if e.flip { (q.w - 1 - lx, if d % 2 == 1 { (d + 2) % 4 } else { d }) } else { (lx, d) }; let (rx, ry) = rot(lx, ly, q.w, q.h, e.dir); (b, e.x + rx, e.y + ry, (d + e.dir) % 4) };
    match q.kind {
        Kind::Pipe => (0..4).map(|d| (0, e.x, e.y, d)).collect(),
        Kind::PipeGround => vec![(0, e.x, e.y, e.dir)],
        Kind::Pump => { let (x, y) = pump_outlet(e.x, e.y, e.dir); vec![(0, x, y, e.dir)] }
        Kind::Boiler | Kind::Exchanger => vec![at(0, 0, 1, 3), at(0, 2, 1, 1), at(1, 1, 0, 0)],
        Kind::Engine | Kind::Turbine => vec![at(0, 1, 0, 0), at(0, 1, 4, 2)],
        Kind::Tank => vec![at(0, 0, 0, 0), at(0, 0, 0, 3), at(0, 2, 2, 2), at(0, 2, 2, 1)],
        Kind::Mover => vec![at(0, 0, 1, 2), at(1, 0, 0, 0)],
        // Over uranium only, and like a pipe: what one drill has no need of reaches the next.
        Kind::Drill if !e.fl.is_empty() && q.w == 3 && !q.burner => vec![at(0, 0, 1, 3), at(0, 2, 1, 1), at(0, 1, 2, 2)],
        Kind::Flame => vec![at(0, 0, 2, 3), at(0, 1, 2, 1)],
        // The outlet does not turn with the machine: it is at the right end of the top or the top of the right side, and so on.
        Kind::Pumpjack => {
            let d = if e.flip { (4 - e.dir) % 4 } else { e.dir };
            let (x, y) = [(2, 0), (2, 0), (0, 2), (0, 2)][d as usize];
            vec![(0, e.x + if e.flip { 2 - x } else { x }, e.y + y, e.dir)]
        }
        Kind::Assembler => {
            let rec = e.recipe.map(|r| &p.recipes[r as usize]);
            let (ins, outs): (&[(i32, i32, u8)], &[(i32, i32, u8)]) = if q.w == 5 { (&[(1, 4, 2), (3, 4, 2)], &[(0, 0, 0), (2, 0, 0), (4, 0, 0)]) }
                else if q.crafts.iter().any(|c| c == "chem") { (&[(0, 0, 0), (2, 0, 0)], &[(0, 2, 2), (2, 2, 2)]) }
                else if rec.map_or(false, |r| r.has_fluid()) { (&[(1, 0, 0)], &[(1, 2, 2)]) } else { (&[], &[]) };
            let (fi, fo): (&[_], &[_]) = rec.map_or((&[], &[]), |r| (&r.fluid_in, &r.fluid_out));
            // A chemical plant takes the only fluid of a recipe at either opening, and gives it at either: real blueprints use both alike.
            let chem = q.w == 3 && q.crafts.iter().any(|c| c == "chem");
            let find = |v: &[(usize, Id, u32)], k: usize, base: usize| if chem && v.len() == 1 { base } else { v.iter().position(|f| f.0 == k).map_or(NONE, |i| i + base) };
            let mut v: Vec<_> = ins.iter().enumerate().map(|(k, o)| at(find(fi, k, 0), o.0, o.1, o.2)).collect();
            v.extend(outs.iter().enumerate().map(|(k, o)| at(find(fo, k, fi.len()), o.0, o.1, o.2)));
            // Assembling machines show only the openings they use.
            if q.w == 3 && !q.crafts.iter().any(|c| c == "chem") { v.retain(|o| o.0 != NONE); }
            v
        }
        _ => vec![],
    }
}
/// The openings of a machine as signs for the player: tile just outside, direction out of the machine, the fluid if it is
/// known, and whether it goes in or comes out (`None`: both).
pub fn openings(p: &Protos, e: &Ent) -> Vec<(i32, i32, u8, Option<Id>, Option<bool>)> {
    let q = &p.ents[e.p as usize];
    if matches!(q.kind, Kind::Pipe | Kind::PipeGround) { return vec![]; }
    let ins = if q.w == 5 || q.crafts.iter().any(|c| c == "chem") { 2 } else { 0 };
    ports(p, e).into_iter().enumerate().filter(|(_, o)| e.recipe.is_none() || o.0 != NONE).map(|(k, (b, x, y, d))| {
        let (f, out) = if b == NONE { (None, k >= ins) } else { meant(p, e, b) };
        (x + DX[d as usize], y + DY[d as usize], d, f, if q.kind == Kind::Tank { None } else { Some(!out) })
    }).collect()
}
/// What is wrong at the openings of a machine: the tile, the fluid it needs or gives, and the fluid found there.
pub fn clash(w: &World, p: &Protos, l: &Layout, e: &Ent) -> Option<(Id, bool, Id)> {
    for (b, x, y, d) in ports(p, e) {
        if b == NONE { continue; }
        let (Some(f), out) = meant(p, e, b) else { continue };
        let (nx, ny) = (x + DX[d as usize], y + DY[d as usize]);
        let Some(o) = w.at(nx, ny) else { continue };
        for (ob, ox, oy, od) in ports(p, o) { if (ox, oy) == (nx, ny) && od == (d + 2) % 4 && ob != NONE {
            let g = if keeps(p.ents[o.p as usize].kind) { meant(p, o, ob).0 } else { l.seg_of.get(&(o.id, ob)).and_then(|s| l.segs[s].fluid) };
            if let Some(g) = g { if g != f { return Some((f, out, g)); } }
        } }
    }
    None
}
/// The fluid a box can hold, if it is fixed, and whether it gives fluid out.
fn meant(p: &Protos, e: &Ent, b: usize) -> (Option<Id>, bool) {
    match p.ents[e.p as usize].kind {
        Kind::Pump => (Some(p.water), true), Kind::Boiler | Kind::Exchanger => if b == 0 { (Some(p.water), false) } else { (Some(p.steam), true) }, Kind::Drill => (Some(p.acid), false), Kind::Engine | Kind::Turbine => (Some(p.steam), false), Kind::Pumpjack => (Some(p.crude), true),
        Kind::Assembler => match e.recipe { Some(r) => { let r = &p.recipes[r as usize]; match r.fluid_in.get(b) { Some(f) => (Some(f.1), false), None => (r.fluid_out.get(b.wrapping_sub(r.fluid_in.len())).map(|f| f.1), true) } } None => (None, false) },
        Kind::Mover => (e.fl.first().filter(|f| f.1 > 0).map(|f| f.0), b == 1),
        _ => (None, false),
    }
}
/// Does the opening of this box meet a pipe or another machine's opening?
pub fn joined(w: &World, p: &Protos, e: &Ent, b: usize) -> bool {
    ports(p, e).into_iter().any(|(k, x, y, d)| {
        let (nx, ny) = (x + DX[d as usize], y + DY[d as usize]);
        k == b && w.at(nx, ny).map_or(false, |o| ports(p, o).into_iter().any(|(j, ox, oy, od)| j != NONE && (ox, oy) == (nx, ny) && od == (d + 2) % 4))
    })
}
/// Would putting this down join pipes that hold different fluids?
pub fn would_mix(w: &World, p: &Protos, l: &Layout, e: &Ent) -> Option<(Id, Id)> {
    let mut seen: BTreeMap<usize, Id> = BTreeMap::new();
    for (b, x, y, d) in ports(p, e) {
        if b == NONE { continue; }
        if let (None, Some(f)) = (seen.get(&b), meant(p, e, b).0) { seen.insert(b, f); }
        let (nx, ny) = (x + DX[d as usize], y + DY[d as usize]);
        let Some(o) = w.at(nx, ny) else { continue };
        for (ob, ox, oy, od) in ports(p, o) { if (ox, oy) == (nx, ny) && od == (d + 2) % 4 && ob != NONE {
            let f = if keeps(p.ents[o.p as usize].kind) { meant(p, o, ob).0 } else { l.seg_of.get(&(o.id, ob)).and_then(|s| l.segs[s].fluid) };
            if let Some(f) = f { match seen.get(&b) { Some(k) if *k != f => return Some((*k, f)), _ => { seen.insert(b, f); } } }
        } }
    }
    // The other end of a pipe below ground counts as a neighbour too.
    let q = &p.ents[e.p as usize];
    if q.kind == Kind::PipeGround {
        let d = (e.dir + 2) % 4;
        for k in 1..q.range {
            let Some(o) = w.at(e.x + DX[d as usize] * k, e.y + DY[d as usize] * k).filter(|o| o.p == e.p && o.dir == d) else { continue };
            if o.pair != 0 && o.pair != e.id { break; }
            if let (Some(f), Some(k)) = (l.seg_of.get(&(o.id, 0)).and_then(|s| l.segs[s].fluid), seen.get(&0)) { if *k != f { return Some((*k, f)); } }
            break;
        }
    }
    None
}

/// The belt a tile feeds: does the belt-like thing at `from` push items into tile (x, y)?
fn feeds(w: &World, p: &Protos, fx: i32, fy: i32, dir: u8) -> bool {
    match w.at(fx, fy) { Some(o) => { let k = p.ents[o.p as usize].kind; is_belt(k) && o.dir == dir && !(k == Kind::Underground && o.entrance) } None => false }
}
/// If a plain belt bends, the direction its items arrive in.
pub fn bend(w: &World, p: &Protos, e: &Ent) -> Option<u8> {
    if p.ents[e.p as usize].kind != Kind::Belt { return None; }
    let d = e.dir as usize;
    if feeds(w, p, e.x - DX[d], e.y - DY[d], e.dir) { return None; }
    let l = (d + 1) % 4; let r = (d + 3) % 4; // directions of travel for items arriving from the left and from the right
    let fl = feeds(w, p, e.x - DX[l], e.y - DY[l], l as u8);
    let fr = feeds(w, p, e.x - DX[r], e.y - DY[r], r as u8);
    match (fl, fr) { (true, false) => Some(l as u8), (false, true) => Some(r as u8), _ => None }
}

/// Machines that do something each tick, apart from belts and what makes or stores electricity.
fn works(k: Kind) -> bool { matches!(k, Kind::Inserter | Kind::Pump | Kind::Boiler | Kind::Drill | Kind::Furnace | Kind::Assembler | Kind::Lab | Kind::Pumpjack | Kind::Mover | Kind::Silo | Kind::Beacon | Kind::Lamp | Kind::Radar | Kind::Laser | Kind::Pad | Kind::Roboport | Kind::Combinator | Kind::Speaker | Kind::Reactor | Kind::Exchanger) }

impl Layout {
    /// Something on this track changed: look at it and at the tracks that feed it.
    pub fn wake(&mut self, link: usize) { self.awake[link] = true; for f in self.feeds[link] { if f != u32::MAX { self.awake[f as usize] = true; } } }

    pub fn rebuild(w: &mut World, p: &Protos, old: &Layout) -> Layout {
        // Put segment contents back into the entities before regrouping them.
        // What was in a pipe or tank that has been taken away goes to what is left of its segment, as far as there is room.
        for s in &old.segs {
            let cap_left: i64 = s.members.iter().filter(|m| w.get(m.0).map_or(false, |e| e.fl.len() > m.1)).map(|m| m.2).sum();
            let amount = s.amount.min(cap_left);
            for (id, b, cap) in &s.members {
                let share = if cap_left > 0 { (amount as i128 * *cap as i128 / cap_left as i128) as i64 } else { 0 };
                let hot = if s.amount > 0 { (s.hot as i128 * share as i128 / s.amount as i128) as i64 } else { 0 };
                if let Some(e) = w.get_mut(*id) { if let Some(q) = e.fl.get_mut(*b) { if keeps(p.ents[e.p as usize].kind) { q.1 += share; e.hot += hot; } else { *q = (s.fluid.unwrap_or(0), share); if share == 0 || s.fluid == Some(p.steam) { e.hot = if s.fluid == Some(p.steam) { hot } else { 0 }; } } } }
            }
        }
        let mut l = Layout { version: w.version, link_ix: Index::sized(w.ents.len()), seg_of: Index::sized(w.ents.len()), ..Default::default() };
        for e in w.iter() {
            let q = &p.ents[e.p as usize];
            if works(q.kind) { l.works.push(e.id); }
            if matches!(q.kind, Kind::Engine | Kind::Turbine | Kind::Solar | Kind::Accumulator) || (works(q.kind) && q.wired() && !(q.kind == Kind::Combinator && q.power == 0)) { l.electric.push(e.id); }
        }
        l.pair_undergrounds(w, p);
        l.belts(w, p);
        l.fluids(w, p);
        l.power(w, p);
        l.effects(w, p);
        l.robots = crate::robots::Net::of(w, p);
        l.web = crate::circuits::Web::of(w, p);
        l.held = vec![false; l.links.len()];
        for id in l.web.users.clone() { let e = w.get(id).unwrap(); if p.ents[e.p as usize].kind == Kind::Belt && e.setup.circuit.as_ref().map_or(false, |c| c.mode == 2) { let v = crate::circuits::Web::line(&l, id); l.web.lines.insert(id, v); } }
        l.heat = crate::heat::Net::of(w, p);
        l
    }
    /// Stop a belt, or let it run.
    pub fn hold(&mut self, id: u32, on: bool) { if let Some(i) = self.link_ix.get(&(id, 0)) { if self.held[i] != on { self.held[i] = on; self.any_held = self.held.contains(&true); self.wake(i); } } }

    /// Belts, undergrounds and splitters marked for removal stand still.
    pub fn hold_all<'a>(&mut self, ids: impl Iterator<Item = &'a u32>) { for id in ids { for t in 0..2 { if let Some(i) = self.link_ix.get(&(*id, t)) { self.held[i] = true; self.any_held = true; } } } }

    fn pair_undergrounds(&self, w: &mut World, p: &Protos) {
        let ids: Vec<u32> = w.iter().filter(|e| matches!(p.ents[e.p as usize].kind, Kind::Underground | Kind::PipeGround)).map(|e| e.id).collect();
        for id in &ids { w.get_mut(*id).unwrap().pair = 0; }
        for id in ids {
            let e = w.get(id).unwrap().clone();
            let q = &p.ents[e.p as usize];
            let belt = q.kind == Kind::Underground;
            if (belt && !e.entrance) || e.pair != 0 { continue; }
            let d = if belt { e.dir } else { (e.dir + 2) % 4 } as usize;
            for k in 1..=q.range - if belt { 0 } else { 1 } {
                if let Some(o) = w.at(e.x + DX[d] * k, e.y + DY[d] * k) {
                    if o.p != e.p { continue; }
                    if belt { if o.dir != e.dir { continue; } if o.entrance { break; } } else if o.dir != d as u8 { continue; }
                    if o.pair != 0 { break; }
                    let oid = o.id;
                    w.get_mut(id).unwrap().pair = oid;
                    w.get_mut(oid).unwrap().pair = id;
                    break;
                }
            }
        }
    }

    fn belts(&mut self, w: &World, p: &Protos) {
        let mut raw: Vec<Link> = vec![];
        let mut ix: BTreeMap<(u32, usize), usize> = BTreeMap::new();
        for e in w.iter() {
            let q = &p.ents[e.p as usize];
            if !is_belt(q.kind) { continue; }
            for t in 0..e.tracks.len() {
                let mut len = [T, T];
                if let Some(from) = bend(w, p, e) { len = if from == (e.dir + 1) % 4 { [106, 295] } else { [295, 106] }; }
                let mut link = Link { id: e.id, track: t, next: 0, next_track: 0, join: Join::End, len, speed: q.speed, half: None };
                let d = e.dir as usize;
                if q.kind == Kind::Underground && e.entrance {
                    if let Some(o) = w.get(e.pair) { link.next = o.id; link.join = Join::Straight; let dist = (o.x - e.x).abs() + (o.y - e.y).abs(); link.len = [T * dist, T * dist]; }
                } else {
                    let (tx, ty) = track_tile(p, e, t);
                    let (nx, ny) = (tx + DX[d], ty + DY[d]);
                    if let Some(o) = w.at(nx, ny) {
                        let k = p.ents[o.p as usize].kind;
                        if is_belt(k) {
                            if o.dir == e.dir { if !(k == Kind::Underground && !o.entrance) { link.next = o.id; link.next_track = track_at(p, o, nx, ny); link.join = Join::Straight; } }
                            else if (o.dir + 2) % 4 != e.dir && k != Kind::Splitter {
                                link.next = o.id;
                                // Travelling (o.dir + 1) means arriving from the left-hand side.
                                link.join = if bend(w, p, o).is_some() { Join::Straight } else { Join::Side { lane: if e.dir == (o.dir + 1) % 4 { 0 } else { 1 } } };
                                if k == Kind::Underground { link.half = Some(o.entrance); }
                            }
                        }
                    }
                }
                ix.insert((e.id, t), raw.len());
                raw.push(link);
            }
        }
        // Order the tracks so that each is moved after the one it feeds.
        let mut state = vec![0u8; raw.len()];
        for s in 0..raw.len() {
            let mut path = vec![];
            let mut c = s;
            while state[c] == 0 { state[c] = 1; path.push(c); match raw[c].join { Join::End => break, _ => c = ix[&(raw[c].next, raw[c].next_track)] } }
            while let Some(c) = path.pop() { state[c] = 2; self.link_ix.insert((raw[c].id, raw[c].track), self.links.len()); self.links.push(raw[c]); }
        }
        self.awake = vec![true; self.links.len()];
        self.feeds = vec![[u32::MAX; 3]; self.links.len()];
        for (i, k) in self.links.iter().enumerate() { if k.join != Join::End { let n = self.link_ix.get(&(k.next, k.next_track)).unwrap(); *self.feeds[n].iter_mut().find(|f| **f == u32::MAX).expect("a belt is fed from three sides at most") = i as u32; } }
    }

    fn fluids(&mut self, w: &mut World, p: &Protos) {
        let mut nodes: Vec<(u32, usize)> = vec![];
        let mut ix: BTreeMap<(u32, usize), usize> = BTreeMap::new();
        // Openings of machines that keep their own fluids: (entity, box, node it opens onto).
        let mut taps: Vec<(u32, usize, usize)> = vec![];
        for e in w.iter() {
            let k = p.ents[e.p as usize].kind;
            if !keeps(k) { for b in 0..e.fl.len() { ix.insert((e.id, b), nodes.len()); nodes.push((e.id, b)); } }
        }
        let mut parent: Vec<usize> = (0..nodes.len()).collect();
        fn root(par: &mut Vec<usize>, mut a: usize) -> usize { while par[a] != a { par[a] = par[par[a]]; a = par[a]; } a }
        for e in w.iter() {
            let own = keeps(p.ents[e.p as usize].kind);
            for (b, x, y, d) in ports(p, e) {
                if b == NONE { continue; }
                let (nx, ny) = (x + DX[d as usize], y + DY[d as usize]);
                let Some(o) = w.at(nx, ny) else { continue };
                for (ob, ox, oy, od) in ports(p, o) { if (ox, oy) == (nx, ny) && od == (d + 2) % 4 && ob != NONE {
                    let theirs = keeps(p.ents[o.p as usize].kind);
                    if !own && !theirs { let (a, c) = (root(&mut parent, ix[&(e.id, b)]), root(&mut parent, ix[&(o.id, ob)])); parent[a.max(c)] = a.min(c); }
                    else if own && !theirs { taps.push((e.id, b, ix[&(o.id, ob)])); }
                    // Two machines back to back: a small joint of its own between the outlet and the inlet.
                    else if own && theirs && meant(p, e, b).1 && !meant(p, o, ob).1 { let n = nodes.len(); nodes.push((e.id, b)); parent.push(n); taps.push((e.id, b, n)); taps.push((o.id, ob, n)); }
                } }
            }
            if e.pair != 0 && p.ents[e.p as usize].kind == Kind::PipeGround { let (a, c) = (root(&mut parent, ix[&(e.id, 0)]), root(&mut parent, ix[&(e.pair, 0)])); parent[a.max(c)] = a.min(c); }
        }
        // Pipes on both openings for one fluid of a machine are joined by it, unless something else is in one of them.
        let mut two: BTreeMap<(u32, usize), usize> = BTreeMap::new();
        for (id, b, n) in &taps { if let Some(m) = two.insert((*id, *b), *n) {
            let (r, s) = (root(&mut parent, m), root(&mut parent, *n));
            if r == s { continue; }
            let f = w.get(*id).and_then(|e| meant(p, e, *b).0);
            if (0..nodes.len()).all(|i| { let (o, k) = nodes[i]; w.get(o).and_then(|o| o.fl.get(k)).map_or(true, |x| x.1 == 0 || Some(x.0) == f) || { let q = root(&mut parent, i); q != r && q != s } }) { parent[r.max(s)] = r.min(s); }
        } }
        let mut seg_ix: BTreeMap<usize, usize> = BTreeMap::new();
        let mut holds: Vec<BTreeMap<Id, i64>> = vec![];
        let mut set: Vec<Option<Id>> = vec![];
        for i in 0..nodes.len() {
            let r = root(&mut parent, i);
            let s = *seg_ix.entry(r).or_insert_with(|| { self.segs.push(Segment { span: [SIZE, SIZE, 0, 0], ..Default::default() }); holds.push(BTreeMap::new()); set.push(None); self.segs.len() - 1 });
            let (id, b) = nodes[i];
            let e = w.get(id).unwrap();
            let joint = keeps(p.ents[e.p as usize].kind);
            let cap = if joint { 100_000 } else { p.ents[e.p as usize].fluid * 1000 };
            if !joint { if e.fl[b].1 > 0 { *holds[s].entry(e.fl[b].0).or_insert(0) += e.fl[b].1; } self.seg_of.insert((id, b), s); }
            let (f, gives) = meant(p, e, b);
            if gives || set[s].is_none() { set[s] = f.or(set[s]); }
            self.segs[s].cap += cap;
            let v = &mut self.segs[s].span; *v = [v[0].min(e.x), v[1].min(e.y), v[2].max(e.x + e.w), v[3].max(e.y + e.h)];
            // Steam saved before its heat was kept came from a boiler.
            if !joint && e.fl[b].0 == p.steam && e.fl[b].1 > 0 { self.segs[s].hot += if e.hot > 0 { e.hot } else { e.fl[b].1 * crate::heat::STEAM_J }; }
            self.segs[s].members.push((id, b, cap));
        }
        for (id, b, n) in taps { let r = root(&mut parent, n); self.seg_of.insert((id, b), seg_ix[&r]); }
        for (s, seg) in self.segs.iter_mut().enumerate() {
            // Whatever there is most of wins; an empty pipe takes the fluid of the machines on it.
            let most = holds[s].iter().max_by_key(|h| h.1).map(|h| *h.0);
            seg.fluid = most.or(set[s]);
            seg.amount = seg.fluid.and_then(|f| holds[s].get(&f).copied()).unwrap_or(0).min(seg.cap);
            if seg.fluid != Some(p.steam) || seg.amount == 0 { seg.hot = 0; }
            seg.long = seg.span[2] - seg.span[0] > REACH || seg.span[3] - seg.span[1] > REACH;
        }
    }

    /// Modules in each machine, and in the beacons that reach it.
    fn effects(&mut self, w: &World, p: &Protos) {
        self.fx = vec![Effect::default(); w.ents.len()];
        let sum = |e: &Ent| e.mods.iter().filter(|m| m.n > 0).filter_map(|m| p.items[m.item as usize].module).fold(Effect::default(), |a, b| Effect { speed: a.speed + b.speed, power: a.power + b.power, productivity: a.productivity + b.productivity, pollution: a.pollution + b.pollution });
        let mut far: BTreeMap<u32, (i64, Effect)> = BTreeMap::new();
        for e in w.iter() {
            let q = &p.ents[e.p as usize];
            if q.kind != Kind::Beacon { if q.modules > 0 { self.fx[e.id as usize] = sum(e); } continue; }
            if self.net[e.id as usize] < 0 || e.phase != 0 { continue; }
            let (s, k) = (sum(e), (q.area - q.w) / 2);
            for o in w.within(e.x - k, e.y - k, e.x + e.w + k - 1, e.y + e.h + k - 1) {
                let oq = &p.ents[o.p as usize];
                if oq.modules == 0 || oq.kind == Kind::Beacon { continue; }
                let f = far.entry(o.id).or_default(); f.0 += 1; f.1.speed += s.speed; f.1.power += s.power;
            }
        }
        for (id, (n, s)) in far {
            // Each beacon passes on 1.5 times its modules, divided by the root of how many reach the machine.
            let root = isqrt(n * 1_000_000);
            let f = &mut self.fx[id as usize]; f.speed += s.speed * 1500 / root; f.power += s.power * 1500 / root;
        }
        for f in &mut self.fx { f.speed = f.speed.max(-80); f.power = f.power.max(-80); }
    }

    /// The networks an entity is part of.
    pub fn nets_of(&self, id: u32) -> &[i32] {
        match self.many[id as usize] { 0 => { let n = std::slice::from_ref(&self.net[id as usize]); if n[0] < 0 { &[] } else { n } } k => &self.both[k as usize - 1] }
    }
    pub fn power(&mut self, w: &World, p: &Protos) {
        self.net = vec![-1; w.ents.len()]; self.many = vec![0; w.ents.len()]; self.both.clear();
        let mut n = 0;
        for e in w.iter() {
            if p.ents[e.p as usize].kind != Kind::Pole || self.net[e.id as usize] >= 0 { continue; }
            let mut todo = vec![e.id];
            self.net[e.id as usize] = n;
            while let Some(i) = todo.pop() {
                let e = w.get(i).unwrap();
                for k in &e.wires { if self.net[*k as usize] < 0 { self.net[*k as usize] = n; todo.push(*k); } }
                // Through power switches: always along one side, and across while they are on.
                if e.cables.is_empty() { continue; }
                let mut ends: Vec<(u32, u8)> = e.cables.iter().filter(|c| c.hue == crate::circuits::Hue::Copper).map(|c| (c.to, c.into)).collect();
                let mut seen = ends.clone();
                while let Some((s, side)) = ends.pop() {
                    let Some(s) = w.get(s) else { continue };
                    if p.ents[s.p as usize].kind != Kind::Switch { if self.net[s.id as usize] < 0 { self.net[s.id as usize] = n; todo.push(s.id); } continue; }
                    for to in s.cables.iter().filter(|c| c.hue == crate::circuits::Hue::Copper && (c.from == side || s.active)).map(|c| (c.to, c.into)) { if !seen.contains(&to) { seen.push(to); ends.push(to); } }
                }
            }
            n += 1;
        }
        self.nets = n as usize;
        for e in w.iter() {
            let q = &p.ents[e.p as usize];
            if q.kind != Kind::Pole { continue; }
            let (x0, y0) = ((e.cx2() - q.supply).div_euclid(2), (e.cy2() - q.supply).div_euclid(2));
            for y in y0..y0 + q.supply { for x in x0..x0 + q.supply {
                let id = w.id_at(x, y);
                if id == 0 || p.ents[w.get(id).unwrap().p as usize].kind == Kind::Pole { continue; }
                let (was, now) = (self.net[id as usize], self.net[e.id as usize]);
                if was < 0 { self.net[id as usize] = now; } else if was != now { let k = &mut self.many[id as usize]; if *k == 0 { self.both.push(vec![was]); *k = self.both.len() as u32; } let v = &mut self.both[*k as usize - 1]; if !v.contains(&now) { v.push(now); } }
            } }
        }
    }
}
