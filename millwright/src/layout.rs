//! Connections worked out from what is built where: belt links, fluid segments and electric networks.
//! Rebuilt whenever the world's version changes; nothing here is saved.
use crate::proto::*;
use crate::world::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Join { End, Straight, Side { lane: usize } }
#[derive(Clone, Copy, Debug)]
pub struct Link { pub id: u32, pub track: usize, pub next: u32, pub next_track: usize, pub join: Join, pub len: [i32; 2], pub speed: i32 }

pub struct Segment { pub steam: bool, pub amount: i64, pub cap: i64, pub members: Vec<(u32, usize, i64)> }

#[derive(Default)]
pub struct Layout {
    pub version: u64,
    /// Belt tracks, downstream first.
    pub links: Vec<Link>,
    pub link_ix: BTreeMap<(u32, usize), usize>,
    pub segs: Vec<Segment>,
    pub seg_of: BTreeMap<(u32, usize), usize>,
    /// Electric network of each entity, or -1.
    pub net: Vec<i32>,
    pub nets: usize,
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

/// Fluid openings: (box, tile, direction it faces).
pub fn ports(p: &Protos, e: &Ent) -> Vec<(usize, i32, i32, u8)> {
    let q = &p.ents[e.p as usize];
    let at = |b: usize, lx: i32, ly: i32, d: u8| { let (rx, ry) = rot(lx, ly, q.w, q.h, e.dir); (b, e.x + rx, e.y + ry, (d + e.dir) % 4) };
    match q.kind {
        Kind::Pipe => (0..4).map(|d| (0, e.x, e.y, d)).collect(),
        Kind::PipeGround => vec![(0, e.x, e.y, e.dir)],
        Kind::Pump => { let (x, y) = pump_outlet(e.x, e.y, e.dir); vec![(0, x, y, e.dir)] }
        Kind::Boiler => vec![at(0, 0, 1, 3), at(0, 2, 1, 1), at(1, 1, 0, 0)],
        Kind::Engine => vec![at(0, 1, 0, 0), at(0, 1, 4, 2)],
        _ => vec![],
    }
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

impl Layout {
    pub fn rebuild(w: &mut World, p: &Protos, old: &Layout) -> Layout {
        // Put segment contents back into the entities before regrouping them.
        for s in &old.segs { for (id, b, cap) in &s.members { let share = if s.cap > 0 { s.amount * cap / s.cap } else { 0 }; if let Some(e) = w.get_mut(*id) { if *b < 2 { e.fl[*b] = share; if *b == 0 { e.steam = s.steam; } } } } }
        let mut l = Layout { version: w.version, ..Default::default() };
        l.pair_undergrounds(w, p);
        l.belts(w, p);
        l.fluids(w, p);
        l.power(w, p);
        l
    }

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
                let mut link = Link { id: e.id, track: t, next: 0, next_track: 0, join: Join::End, len, speed: q.speed };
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
    }

    fn fluids(&mut self, w: &mut World, p: &Protos) {
        let mut nodes: Vec<(u32, usize)> = vec![];
        let mut ix: BTreeMap<(u32, usize), usize> = BTreeMap::new();
        for e in w.iter() {
            let n = match p.ents[e.p as usize].kind { Kind::Boiler => 2, Kind::Pipe | Kind::PipeGround | Kind::Pump | Kind::Engine => 1, _ => 0 };
            for b in 0..n { ix.insert((e.id, b), nodes.len()); nodes.push((e.id, b)); }
        }
        let mut parent: Vec<usize> = (0..nodes.len()).collect();
        fn root(par: &mut Vec<usize>, mut a: usize) -> usize { while par[a] != a { par[a] = par[par[a]]; a = par[a]; } a }
        for i in 0..nodes.len() {
            let e = w.get(nodes[i].0).unwrap();
            for (b, x, y, d) in ports(p, e) {
                if b != nodes[i].1 { continue; }
                let (nx, ny) = (x + DX[d as usize], y + DY[d as usize]);
                if let Some(o) = w.at(nx, ny) { for (ob, ox, oy, od) in ports(p, o) { if (ox, oy) == (nx, ny) && od == (d + 2) % 4 {
                    let (a, c) = (root(&mut parent, i), root(&mut parent, ix[&(o.id, ob)])); parent[a.max(c)] = a.min(c);
                } } }
            }
            if e.pair != 0 && p.ents[e.p as usize].kind == Kind::PipeGround { let (a, c) = (root(&mut parent, i), root(&mut parent, ix[&(e.pair, 0)])); parent[a.max(c)] = a.min(c); }
        }
        let mut seg_ix: BTreeMap<usize, usize> = BTreeMap::new();
        let mut holds: Vec<[i64; 2]> = vec![]; // water, steam
        let mut forced: Vec<bool> = vec![];
        for i in 0..nodes.len() {
            let r = root(&mut parent, i);
            let s = *seg_ix.entry(r).or_insert_with(|| { self.segs.push(Segment { steam: false, amount: 0, cap: 0, members: vec![] }); holds.push([0; 2]); forced.push(false); self.segs.len() - 1 });
            let (id, b) = nodes[i];
            let e = w.get(id).unwrap();
            let q = &p.ents[e.p as usize];
            let cap = q.fluid * 1000;
            let steam = match q.kind { Kind::Boiler => b == 1, Kind::Engine => true, _ => e.steam };
            holds[s][steam as usize] += e.fl[b];
            if q.kind == Kind::Pump || (q.kind == Kind::Boiler && b == 0) { forced[s] = true; }
            self.segs[s].cap += cap;
            self.segs[s].members.push((id, b, cap));
            self.seg_of.insert((id, b), s);
        }
        for (s, seg) in self.segs.iter_mut().enumerate() {
            seg.steam = !forced[s] && (holds[s][1] > 0 || seg.members.iter().any(|(id, b, _)| { let k = p.ents[w.get(*id).unwrap().p as usize].kind; k == Kind::Engine || (k == Kind::Boiler && *b == 1) }));
            seg.amount = holds[s][seg.steam as usize].min(seg.cap);
        }
    }

    fn power(&mut self, w: &World, p: &Protos) {
        self.net = vec![-1; w.ents.len()];
        let mut n = 0;
        for e in w.iter() {
            if p.ents[e.p as usize].kind != Kind::Pole || self.net[e.id as usize] >= 0 { continue; }
            let mut todo = vec![e.id];
            self.net[e.id as usize] = n;
            while let Some(i) = todo.pop() { for k in &w.get(i).unwrap().wires { if self.net[*k as usize] < 0 { self.net[*k as usize] = n; todo.push(*k); } } }
            n += 1;
        }
        self.nets = n as usize;
        for e in w.iter() {
            let q = &p.ents[e.p as usize];
            if q.kind != Kind::Pole { continue; }
            let (x0, y0) = ((e.cx2() - q.supply).div_euclid(2), (e.cy2() - q.supply).div_euclid(2));
            for y in y0..y0 + q.supply { for x in x0..x0 + q.supply {
                let id = w.id_at(x, y);
                if id != 0 && self.net[id as usize] < 0 && p.ents[w.get(id).unwrap().p as usize].kind != Kind::Pole { self.net[id as usize] = self.net[e.id as usize]; }
            } }
        }
    }
}
