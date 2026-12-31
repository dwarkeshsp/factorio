//! Tracks: the pieces a railway is laid from, how they join, and the blocks that signals cut it into.
//!
//! A piece runs between two joints. A joint is a point where tile corners meet and one of sixteen headings; pieces join where
//! one leaves a joint the way the other enters it. The headings between straight and diagonal climb one tile in two, so that
//! every piece ends on the grid. All pieces keep to a grid two tiles wide.
use crate::plans::*;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;

/// One tile, in the unit that trains measure distance and speed in.
pub const FX: i64 = 1 << 24;
/// The sixteen headings, clockwise from north.
pub const D16: [(i32, i32); 16] = [(0, -1), (1, -2), (1, -1), (2, -1), (1, 0), (2, 1), (1, 1), (1, 2), (0, 1), (-1, 2), (-1, 1), (-2, 1), (-1, 0), (-2, -1), (-1, -1), (-1, -2)];
/// A joint and the heading in which something leaves it.
pub type Joint = (i32, i32, u8);
/// A piece of track and whether it is travelled from its second end to its first.
pub type Run = (u32, bool);
pub fn back(h: u8) -> u8 { (h + 8) % 16 }
pub fn turn(v: (i32, i32), quarters: u8) -> (i32, i32) { let mut v = v; for _ in 0..quarters % 4 { v = (-v.1, v.0); } v }

/// How far, from which heading, a piece reaches that keeps straight (0) or bears left (-1) or right (1).
pub fn reach(h: u8, bear: i32) -> (i32, i32) {
    let v = match (h % 4, bear) { (0, -1) => (-1, -5), (0, 1) => (1, -5), (1, -1) => (1, -5), (1, 1) => (3, -4), (2, -1) => (3, -4), (2, 1) => (4, -3), (3, -1) => (4, -3), (3, 1) => (5, -1), (k, _) => { let d = D16[k as usize]; (d.0 * 2, d.1 * 2) } };
    turn(v, h / 4)
}
/// Points along a piece, evenly spaced: this many gaps between them.
pub const PARTS: usize = 32;
pub struct Shape {
    /// The two ends, from the top left corner of the tiles it covers, each with the heading that leads away from the piece.
    pub ends: [Joint; 2],
    pub w: i32, pub h: i32,
    /// Tiles it covers, from its corner.
    pub tiles: Vec<(i32, i32)>,
    pub len: i64,
    /// Rails it is laid from.
    pub cost: u32,
    /// Points from the first end to the second, in 1/65536 of a tile from the corner.
    pub line: Vec<(i64, i64)>,
    /// Whether the corner lies on odd columns and rows.
    pub odd: (i32, i32),
    /// Where it lies after a quarter turn clockwise, mirrored left for right, and mirrored top for bottom.
    pub quarter: u8, pub mirror: u8, pub upside: u8,
    /// Its heading at either end is the same.
    pub straight: bool,
}
/// Whether a joint with this heading sits on odd columns and rows.
pub fn parity(h: u8) -> (i32, i32) { match h % 16 { 0 | 8 | 3 | 5 | 11 | 13 => (1, 0), 2 | 6 | 10 | 14 => (1, 1), _ => (0, 1) } }

struct Draft { h: u8, to: (i32, i32), h2: u8 }
/// The curve of a piece as `n` + 1 points from its start at (0, 0). Plain arithmetic only, so every machine gets the same.
fn curve(d: &Draft, n: usize) -> Vec<(f64, f64)> {
    let unit = |h: u8| { let v = D16[h as usize]; let l = ((v.0 * v.0 + v.1 * v.1) as f64).sqrt(); (v.0 as f64 / l, v.1 as f64 / l) };
    let (a, b, e) = (unit(d.h), unit(d.h2), (d.to.0 as f64, d.to.1 as f64));
    let k = (e.0 * e.0 + e.1 * e.1).sqrt() * 0.34;
    let q = [(0.0, 0.0), (a.0 * k, a.1 * k), (e.0 - b.0 * k, e.1 - b.1 * k), e];
    (0..=n).map(|i| { let t = i as f64 / n as f64; let u = 1.0 - t; let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t]; ((0..4).map(|j| w[j] * q[j].0).sum(), (0..4).map(|j| w[j] * q[j].1).sum()) }).collect()
}
pub fn shapes() -> &'static [Shape] {
    static S: OnceLock<Vec<Shape>> = OnceLock::new();
    S.get_or_init(|| {
        let mut list: Vec<Draft> = vec![];
        for h in 0..16u8 { for bear in -1..=1i32 {
            let (to, h2) = (reach(h, bear), ((h as i32 + bear + 16) % 16) as u8);
            if !list.iter().any(|d| d.h == back(h2) && d.to == (-to.0, -to.1) && d.h2 == back(h)) { list.push(Draft { h, to, h2 }); }
        } }
        let find = |h: u8, to: (i32, i32), h2: u8| list.iter().position(|d| (d.h, d.to, d.h2) == (h, to, h2) || (d.h, d.to, d.h2) == (back(h2), (-to.0, -to.1), back(h))).unwrap() as u8;
        list.iter().map(|d| {
            const N: usize = 512;
            let c = curve(d, N);
            let mut sum = vec![0.0f64];
            for i in 0..N { let (x, y) = (c[i + 1].0 - c[i].0, c[i + 1].1 - c[i].1); sum.push(sum[i] + (x * x + y * y).sqrt()); }
            let total = sum[N];
            // A tile is covered if the strip, 1.4 wide, runs over more than its edge.
            let mut tiles = vec![];
            for ty in -7..7 { for tx in -7..7 {
                let hit = (0..25).any(|k| { let q = (tx as f64 + 0.12 + (k % 5) as f64 * 0.19, ty as f64 + 0.12 + (k / 5) as f64 * 0.19);
                    (0..N / 8).any(|i| { let (a, b) = (c[i * 8], c[i * 8 + 8]); let v = (b.0 - a.0, b.1 - a.1); let l = (v.0 * v.0 + v.1 * v.1).sqrt(); let r = (q.0 - a.0, q.1 - a.1); let t = (r.0 * v.0 + r.1 * v.1) / l; t >= -0.02 && t <= l + 0.02 && ((r.0 * v.1 - r.1 * v.0) / l).abs() < 0.7 }) });
                if hit { tiles.push((tx, ty)); }
            } }
            let (x0, y0) = (tiles.iter().map(|t| t.0).min().unwrap(), tiles.iter().map(|t| t.1).min().unwrap());
            let (x1, y1) = (tiles.iter().map(|t| t.0).max().unwrap(), tiles.iter().map(|t| t.1).max().unwrap());
            let mut at = 0;
            let line = (0..=PARTS).map(|i| {
                let s = total * i as f64 / PARTS as f64;
                while at + 1 < N && sum[at + 1] < s { at += 1; }
                let t = (s - sum[at]) / (sum[at + 1] - sum[at]);
                let f = |a: f64, b: f64, o: i32| ((a + (b - a) * t - o as f64) * 65536.0).round() as i64;
                (f(c[at].0, c[at + 1].0, x0), f(c[at].1, c[at + 1].1, y0))
            }).collect();
            let p = parity(d.h);
            let up = |h: u8| (24 - h) % 16;
            let left = |h: u8| (16 - h) % 16;
            Shape { ends: [(-x0, -y0, back(d.h)), (d.to.0 - x0, d.to.1 - y0, d.h2)], w: x1 - x0 + 1, h: y1 - y0 + 1, tiles: tiles.iter().map(|t| (t.0 - x0, t.1 - y0)).collect(), len: (total * FX as f64).round() as i64,
                cost: if d.h != d.h2 { 3 } else if d.h % 2 == 1 { 2 } else { 1 }, line, odd: ((p.0 + x0).rem_euclid(2), (p.1 + y0).rem_euclid(2)), straight: d.h == d.h2,
                quarter: find((d.h + 4) % 16, turn(d.to, 1), (d.h2 + 4) % 16), mirror: find(left(d.h), (-d.to.0, d.to.1), left(d.h2)), upside: find(up(d.h), (d.to.0, -d.to.1), up(d.h2)) }
        }).collect()
    })
}
pub fn shape(s: u8) -> &'static Shape { &shapes()[s as usize % 24] }
/// The piece that leaves a joint this way: its shape, its corner, and whether it is then travelled from its second end.
pub fn piece(from: Joint, bear: i32) -> (u8, i32, i32, bool) {
    static P: OnceLock<Vec<(u8, bool)>> = OnceLock::new();
    let t = P.get_or_init(|| (0..48).map(|k| {
        let (h, bear) = ((k / 3) as u8, k as i32 % 3 - 1);
        let (to, h2) = (reach(h, bear), ((h as i32 + bear + 16) % 16) as u8);
        shapes().iter().enumerate().find_map(|(i, s)| [false, true].into_iter().find(|r| { let (a, b) = (s.ends[*r as usize], s.ends[!*r as usize]); a.2 == back(h) && b.2 == h2 && (b.0 - a.0, b.1 - a.1) == to }).map(|r| (i as u8, r))).unwrap()
    }).collect());
    let (s, r) = t[from.2 as usize * 3 + (bear + 1) as usize];
    let e = shape(s).ends[r as usize];
    (s, from.0 - e.0, from.1 - e.1, r)
}
/// A piece's end in the world, with the heading that leads away from it.
pub fn end_of(s: u8, x: i32, y: i32, second: bool) -> Joint { let e = shape(s).ends[second as usize]; (e.0 + x, e.1 + y, e.2) }
/// Where a point `d` along a piece is, in 1/65536 of a tile.
pub fn along(s: u8, x: i32, y: i32, rev: bool, d: i64) -> (i64, i64) {
    let q = shape(s);
    let d = if rev { q.len - d } else { d }.clamp(0, q.len);
    let k = d as i128 * PARTS as i128 * 65536 / q.len as i128;
    let (i, f) = (((k >> 16) as usize).min(PARTS - 1), k as i64);
    let f = f - ((i as i64) << 16);
    let (a, b) = (q.line[i], q.line[i + 1]);
    (((x as i64) << 16) + a.0 + ((b.0 - a.0) * f >> 16), ((y as i64) << 16) + a.1 + ((b.1 - a.1) * f >> 16))
}
/// The square of the distance from a point to a piece's middle line, in 1/65536 of a tile squared, and how far along the nearest point lies.
pub fn near(s: u8, x: i32, y: i32, p: (i64, i64)) -> (i64, i64) {
    let q = shape(s);
    let (px, py) = (p.0 - ((x as i64) << 16), p.1 - ((y as i64) << 16));
    let mut best = (i64::MAX, 0);
    for i in 0..PARTS {
        let (a, b) = (q.line[i], q.line[i + 1]);
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let l2 = (vx * vx + vy * vy).max(1);
        let t = (((px - a.0) * vx + (py - a.1) * vy) as i128 * 1024 / l2 as i128).clamp(0, 1024) as i64;
        let (dx, dy) = (px - a.0 - vx * t / 1024, py - a.1 - vy * t / 1024);
        best = best.min((dx * dx + dy * dy, q.len * (i as i64 * 1024 + t) / (PARTS as i64 * 1024)));
    }
    best
}
/// Do two pieces lie so close that trains on them would touch? The second is `dx`, `dy` tiles from the first.
fn touching(a: u8, b: u8, dx: i32, dy: i32) -> bool {
    let (p, q) = (shape(a), shape(b));
    if dx >= p.w || dy >= p.h || dx + q.w <= 0 || dy + q.h <= 0 { return false; }
    let r2 = (65536i64 * 138 / 100).pow(2);
    p.line.iter().any(|u| near(b, dx, dy, *u).0 < r2)
}

/// Tiles where a signal for trains that pass a joint this way may stand, from the joint. The first is the usual one.
pub fn signal_spots(h: u8) -> Vec<(i32, i32)> {
    let c: &[(i32, i32)] = match h % 4 { 0 => &[(3, 1), (3, -1)], 1 => &[(3, 1)], 2 => &[(1, 3), (3, 1)], _ => &[(1, 3)] };
    // Middles of tiles, in half tiles, turned and then brought back to the tile's corner.
    c.iter().map(|v| { let t = turn(*v, h / 4); ((t.0 - 1) / 2 - ((t.0 - 1) % 2 != 0 && t.0 < 1) as i32, (t.1 - 1) / 2 - ((t.1 - 1) % 2 != 0 && t.1 < 1) as i32) }).collect()
}
/// Joints that a signal on a tile, facing this way, may belong to, the likeliest first.
pub fn signal_joints(x: i32, y: i32, h: u8) -> Vec<Joint> { signal_spots(h).into_iter().map(|o| (x - o.0, y - o.1, h)).filter(|j| { let p = parity(h); (j.0.rem_euclid(2), j.1.rem_euclid(2)) == p }).collect() }
/// The straight piece a stop belongs to: its corner and shape, and the joint at which trains stop.
pub fn stop_piece(x: i32, y: i32, dir: u8) -> (u8, i32, i32, bool, Joint) {
    let from = match dir % 4 { 0 => (x - 1, y + 2, 0), 1 => (x, y - 1, 4), 2 => (x + 3, y, 8), _ => (x + 2, y + 3, 12) };
    let (s, px, py, r) = piece(from, 0);
    let d = D16[from.2 as usize];
    (s, px, py, r, (from.0 + d.0 * 2, from.1 + d.1 * 2, from.2))
}

#[derive(Clone, Debug)]
pub struct Sign { pub joint: Joint, /** Blocks on either side. */ pub before: Option<usize>, pub after: Option<usize>, pub chain: bool }
impl Sign { /** On a track, and with different blocks before and after it. */ pub fn good(&self) -> bool { self.after.is_some() && self.before != self.after } }

/// Everything worked out from which tracks, signals and stops there are. Not saved.
#[derive(Default)]
pub struct Net {
    pub version: Option<u64>,
    /// Pieces by the joints they end at.
    pub ends: HashMap<Joint, Vec<u32>>,
    /// Shape and corner of each piece.
    pub at: HashMap<u32, (u8, i32, i32)>,
    /// Signals by joint and the heading of the trains they speak to, and what is known of each.
    pub signals: HashMap<Joint, u32>, pub signs: BTreeMap<u32, Sign>,
    /// Stops by the piece that trains stop on, travelled their way, and the other way round.
    pub stops: HashMap<Run, u32>, pub stop_at: BTreeMap<u32, Run>,
    pub block: HashMap<u32, usize>,
    /// The pieces and length of each block.
    pub blocks: Vec<(Vec<u32>, i64)>,
    /// The last answer of the rail planner, and what it was asked.
    /// The signals a train may meet next after passing a chain signal.
    pub exits: BTreeMap<u32, Vec<u32>>,
    last: std::cell::RefCell<Option<(Asked, Laid)>>,
}
type Asked = (Joint, (i32, i32), Option<u8>, Over, bool, u64);
impl Net {
    pub fn build(w: &World, p: &Protos) -> Net {
        let mut n = Net { version: Some(w.rail_version), ..Net::default() };
        let rails: Vec<&Ent> = w.iter().filter(|e| p.ents[e.p as usize].kind == Kind::Rail).collect();
        for e in &rails { n.at.insert(e.id, (e.dir, e.x, e.y)); for k in [false, true] { n.ends.entry(end_of(e.dir, e.x, e.y, k)).or_default().push(e.id); } }
        for e in w.iter() { match p.ents[e.p as usize].kind {
            k @ (Kind::Signal | Kind::ChainSignal) => {
                let js = signal_joints(e.x, e.y, e.dir % 16);
                let on = js.iter().find(|j| (n.ends.contains_key(j) || n.ends.contains_key(&(j.0, j.1, back(j.2)))) && !n.signals.contains_key(j)).copied();
                if let Some(j) = on { n.signals.insert(j, e.id); }
                if let Some(j) = on.or(js.first().copied()) { n.signs.insert(e.id, Sign { joint: j, before: None, after: None, chain: k == Kind::ChainSignal }); }
            }
            Kind::TrainStop => { let (s, x, y, r, _) = stop_piece(e.x, e.y, e.dir); if let Some(id) = w.rail_at(s, x, y) { n.stops.entry((id, r)).or_insert(e.id); n.stop_at.insert(e.id, (id, r)); } }
            _ => {}
        } }
        // Blocks: pieces that join without a signal between them, or that lie across each other.
        let ix: HashMap<u32, usize> = rails.iter().enumerate().map(|(i, e)| (e.id, i)).collect();
        let mut up: Vec<usize> = (0..rails.len()).collect();
        fn top(up: &mut Vec<usize>, mut i: usize) -> usize { while up[i] != i { up[i] = up[up[i]]; i = up[i]; } i }
        let mut join = |a: usize, b: usize| { let (a, b) = (top(&mut up, a), top(&mut up, b)); if a < b { up[b] = a; } else { up[a] = b; } };
        let mut known: HashMap<(u8, u8, i32, i32), bool> = HashMap::new();
        for (i, e) in rails.iter().enumerate() {
            for k in [false, true] {
                let j = end_of(e.dir, e.x, e.y, k);
                let o = (j.0, j.1, back(j.2));
                if n.signals.contains_key(&j) || n.signals.contains_key(&o) { continue; }
                for r in n.ends.get(&o).into_iter().flatten() { join(i, ix[r]); }
            }
            for t in &shape(e.dir).tiles { for r in w.rails_on(e.x + t.0, e.y + t.1) {
                if *r >= e.id { continue; }
                let o = w.get(*r).unwrap();
                // End to end is not across.
                let meets = [false, true].iter().any(|a| [false, true].iter().any(|b| { let (u, v) = (end_of(e.dir, e.x, e.y, *a), end_of(o.dir, o.x, o.y, *b)); (u.0, u.1, back(u.2)) == v }));
                if !meets && *known.entry((e.dir, o.dir, o.x - e.x, o.y - e.y)).or_insert_with(|| touching(e.dir, o.dir, o.x - e.x, o.y - e.y)) { join(i, ix[r]); }
            } }
        }
        let mut names: HashMap<usize, usize> = HashMap::new();
        for (i, e) in rails.iter().enumerate() {
            let t = top(&mut up, i);
            let b = *names.entry(t).or_insert_with(|| { n.blocks.push((vec![], 0)); n.blocks.len() - 1 });
            n.block.insert(e.id, b); n.blocks[b].0.push(e.id); n.blocks[b].1 += shape(e.dir).len;
        }
        let ids: Vec<u32> = n.signs.keys().copied().collect();
        for id in ids {
            let j = n.signs[&id].joint;
            let b = |k: &Joint| n.ends.get(k).and_then(|v| v.first()).map(|r| n.block[r]);
            let (before, after) = if n.signals.get(&j) == Some(&id) { (b(&j), b(&(j.0, j.1, back(j.2)))) } else { (None, None) };
            let s = n.signs.get_mut(&id).unwrap(); s.before = before; s.after = after;
        }
        let chains: Vec<(u32, Joint)> = n.signs.iter().filter(|s| s.1.chain && s.1.good()).map(|s| (*s.0, s.1.joint)).collect();
        for (id, j) in chains {
            let (mut open, mut seen, mut out) = (n.from(j), BTreeSet::new(), BTreeSet::new());
            while let Some(r) = open.pop() { if !seen.insert(r) { continue; } for k in n.next(r) { match n.gate(k) { (Some(s), _) => { out.insert(s); } (None, true) => open.push(k), _ => {} } } }
            n.exits.insert(id, out.into_iter().collect());
        }
        n
    }
    pub fn len(&self, id: u32) -> i64 { self.at.get(&id).map_or(FX, |a| shape(a.0).len) }
    /// The joint at which a run comes out, and the one at which it goes in, both in the direction of travel.
    pub fn exit(&self, r: Run) -> Joint { let a = self.at[&r.0]; end_of(a.0, a.1, a.2, !r.1) }
    pub fn entry(&self, r: Run) -> Joint { let a = self.at[&r.0]; let j = end_of(a.0, a.1, a.2, r.1); (j.0, j.1, back(j.2)) }
    /// Where a train may go on from here, from the leftmost to the rightmost.
    pub fn next(&self, r: Run) -> Vec<Run> { self.from(self.exit(r)) }
    pub fn from(&self, j: Joint) -> Vec<Run> {
        let into = (j.0, j.1, back(j.2));
        let mut v: Vec<(i32, Run)> = self.ends.get(&into).into_iter().flatten().map(|id| { let a = self.at[id]; let r = end_of(a.0, a.1, a.2, false) != into; let out = end_of(a.0, a.1, a.2, !r).2; (((out as i32 - j.2 as i32 + 24) % 16) - 8, (*id, r)) }).collect();
        v.sort();
        v.into_iter().map(|x| x.1).collect()
    }
    /// The signal that speaks to a train about to enter a run, if there is one; and whether automatic trains may pass at all: not if the only signal there faces the other way.
    pub fn gate(&self, into: Run) -> (Option<u32>, bool) { let j = self.entry(into); let s = self.signals.get(&j).copied(); (s, s.is_some() || !self.signals.contains_key(&(j.0, j.1, back(j.2)))) }
    /// The point `d` along a run.
    pub fn point(&self, r: Run, d: i64) -> (i64, i64) { let a = self.at[&r.0]; along(a.0, a.1, a.2, r.1, d) }
}

/// What the rail planner may pass over.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Over { /** Only free ground. */ Free, /** Trees and rocks, which are then to be cleared, and water, to be filled. */ Wild, /** Everything. */ All }

impl World {
    /// The track of this shape at this very place.
    pub fn rail_at(&self, s: u8, x: i32, y: i32) -> Option<u32> { let t = shape(s).tiles[0]; self.rails_on(x + t.0, y + t.1).iter().copied().find(|i| self.get(*i).map_or(false, |e| (e.dir, e.x, e.y) == (s, x, y))) }
    pub fn rails_on(&self, x: i32, y: i32) -> &[u32] { if World::ix(x, y).is_none() { return &[]; } self.rail_tiles.get(&((y * SIZE + x) as u32)).map_or(&[], |v| v.as_slice()) }
    /// Note a track in, or strike it from, the list of what lies on each tile.
    pub fn index_rail(&mut self, id: u32, s: u8, x: i32, y: i32, on: bool) {
        for t in &shape(s).tiles {
            let k = ((y + t.1) * SIZE + x + t.0) as u32;
            if on { let v = self.rail_tiles.entry(k).or_default(); if let Err(i) = v.binary_search(&id) { v.insert(i, id); } }
            else if let Some(v) = self.rail_tiles.get_mut(&k) { v.retain(|i| *i != id); if v.is_empty() { self.rail_tiles.remove(&k); } }
        }
    }
    /// Is every track on this tile straight, along the grid, and across the way a gate of this direction runs?
    pub fn level_crossing(&self, x: i32, y: i32, dir: u8) -> bool { self.rails_on(x, y).iter().all(|i| { let s = shape(self.get(*i).unwrap().dir); s.straight && s.ends[0].2 % 4 == 0 && (s.ends[0].2 / 4) % 2 == dir % 2 }) }
    /// Why a track cannot lie here.
    pub fn rail_blocked(&self, p: &Protos, s: u8, x: i32, y: i32, over: Over) -> Option<&'static str> { self.rail_blocked_but(p, s, x, y, over, &|_| false) }
    pub fn rail_blocked_but(&self, p: &Protos, s: u8, x: i32, y: i32, over: Over, gone: &dyn Fn(u32) -> bool) -> Option<&'static str> {
        let q = shape(s);
        if (x.rem_euclid(2), y.rem_euclid(2)) != q.odd { return Some("Tracks keep to a grid two tiles wide"); }
        for t in &q.tiles {
            let (tx, ty) = (x + t.0, y + t.1);
            if World::ix(tx, ty).is_none() { return Some("Outside the map"); }
            if self.is_water(tx, ty) && (over == Over::Free || !self.landfill) { return Some("Cannot build on water"); }
            if let Some(e) = self.at(tx, ty).filter(|e| !gone(e.id)) {
                let k = p.ents[e.p as usize].kind;
                let pass = match over { Over::Free => false, Over::Wild => matches!(k, Kind::Tree | Kind::Rock | Kind::Cliff), Over::All => !matches!(k, Kind::Nest | Kind::Worm) };
                if !pass && !(k == Kind::Gate && q.straight && q.w == 2 && q.h == 2) { return Some("Something is in the way"); }
            }
        }
        if self.rail_at(s, x, y).map_or(false, |i| !gone(i)) { return Some("There is a track here already"); }
        None
    }
}

/// Find a way for new track from a joint towards a point (1/65536 of a tile): the pieces to lay, as (shape, x, y), and the joint reached.
/// `join` is a joint to arrive at exactly, going that way. No more than `most` pieces. If the point is out of reach, as near as it gets.
pub fn plan(w: &World, p: &Protos, from: Joint, to: (i64, i64), join: Option<Joint>, facing: Option<u8>, over: Over, most: u32) -> (Vec<(u8, i32, i32)>, Joint) {
    use std::cmp::Reverse;
    let goal = join.map_or(to, |j| ((j.0 as i64) << 16, (j.1 as i64) << 16));
    let far = |j: Joint| { let (dx, dy) = (((j.0 as i64) << 16) - goal.0, ((j.1 as i64) << 16) - goal.1); isqrt(dx * dx + dy * dy) };
    let mut open = std::collections::BinaryHeap::new();
    // Cost so far, pieces so far, and the joint and piece each joint was reached by.
    let mut seen: HashMap<Joint, (i64, u32, Joint, (u8, i32, i32))> = HashMap::new();
    seen.insert(from, (0, 0, from, (0, 0, 0)));
    open.push(Reverse((far(from), 0i64, from)));
    let mut best = (far(from), from);
    let mut tried = 0;
    while let Some(Reverse((_, c, j))) = open.pop() {
        let (cost, n, _, _) = seen[&j];
        if c > cost { continue; }
        let d = far(j);
        let end = if let Some(k) = join { j == k } else { d < 65536 * 3 / 2 && facing.map_or(true, |f| f == j.2) };
        if end { best = (d, j); break; }
        if facing.map_or(true, |f| f == j.2) && d < best.0 { best = (d, j); }
        tried += 1;
        if tried > 40_000 { break; }
        if n >= most { continue; }
        for bear in [0, -1, 1] {
            let (s, x, y, r) = piece(j, bear);
            // Track already there is used, not laid again.
            let laid = w.rail_at(s, x, y).is_some();
            if !laid && w.rail_blocked(p, s, x, y, over).is_some() { continue; }
            let to = end_of(s, x, y, !r);
            let c = cost + (shape(s).len >> 8) + if bear != 0 { 40_000 } else { 0 };
            if seen.get(&to).map_or(true, |o| c < o.0) { seen.insert(to, (c, n + 1, j, (s, x, y))); open.push(Reverse((c + far(to), c, to))); }
        }
    }
    let mut out = vec![];
    let mut j = best.1;
    while j != from && out.len() < 100_000 { let s = seen[&j]; out.push(s.3); j = s.2; }
    out.reverse();
    (out, best.1)
}

// ---- laying track by hand ----

/// How track, or a signal or stop, in the hand is to be laid.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Hand {
    /// The joint the rail planner goes on from, while it is at work, and the heading it is to end with if one was chosen.
    pub from: Option<Joint>, pub face: Option<u8>,
    /// Turns made with R.
    pub turn: u8,
}
/// What the planner would lay for the present aim.
#[derive(Clone, Debug)]
pub struct Laid { pub pieces: Vec<(u8, i32, i32)>, pub end: Joint, /** Rails it takes. */ pub cost: u32, /** It arrives at track that is there already. */ pub joined: bool }
/// Pieces the planner lays at most in one go: by hand, and as ghosts.
const BY_HAND: u32 = 10;
const AS_GHOSTS: u32 = 600;

/// Items that building this takes.
pub fn cost(p: &Protos, e: Id, dir: u8) -> u32 { if p.ents[e as usize].kind == Kind::Rail { shape(dir).cost } else { 1 } }
/// Which way a part of the railway faces once a blueprint is turned a quarter (0), mirrored left for right (1) or top for bottom (2).
/// Mirrored signals and stops end up on the other side of their track, so they speak to trains going the other way.
pub fn moved(p: &Protos, g: &Ghost, how: u8) -> Option<u8> {
    Some(match (p.ents[g.p as usize].kind, how) {
        (Kind::Rail, 0) => shape(g.dir).quarter, (Kind::Rail, 1) => shape(g.dir).mirror, (Kind::Rail, _) => shape(g.dir).upside,
        (Kind::Signal | Kind::ChainSignal, 0) => (g.dir + 4) % 16, (Kind::Signal | Kind::ChainSignal, 1) => back((16 - g.dir) % 16), (Kind::Signal | Kind::ChainSignal, _) => back((24 - g.dir) % 16),
        (Kind::TrainStop, 0) => (g.dir + 1) % 4, (Kind::TrainStop, 1) => [2, 1, 0, 3][g.dir as usize % 4], (Kind::TrainStop, _) => [0, 3, 2, 1][g.dir as usize % 4],
        _ => return None,
    })
}
/// A blueprint with tracks in it goes down only where they meet the grid of tracks.
pub fn on_grid(p: &Protos, pr: &Print, aim: (i32, i32), at: (i32, i32)) -> (i32, i32) {
    let Some((g, odd)) = pr.parts.iter().find_map(|g| match p.ents[g.p as usize].kind { Kind::Rail => Some((g, shape(g.dir).odd)), Kind::TrainStop => Some((g, (0, 0))), _ => None }).map(|(g, o)| ((g.x, g.y), o)).or((!pr.coaches.is_empty()).then_some(((0, 0), (0, 0)))) else { return at };
    let f = |at: i32, g: i32, odd: i32, n: i32, aim: i32| if (at + g - odd).rem_euclid(2) == 0 { at } else { [at - 1, at + 1].into_iter().min_by_key(|k| ((2 * k + n) * T / 2 - aim).abs()).unwrap() };
    (f(at.0, g.0, odd.0, pr.w, aim.0), f(at.1, g.1, odd.1, pr.h, aim.1))
}

impl Game {
    /// The item and the entity, if what is in the hand is track.
    pub fn track_in_hand(&self) -> Option<(Id, Id)> {
        let i = match self.s.player.tool { Tool::Ghost(i) => i, Tool::None => self.s.player.hand.get()?, _ => return None };
        self.p.items[i as usize].place.filter(|e| self.p.ents[*e as usize].kind == Kind::Rail).map(|e| (i, e))
    }
    /// A part of the railway in the hand turns its own way: true if that is what R did.
    pub fn turn_track(&mut self, back: bool) -> bool {
        let by = if back { 15 } else { 1 };
        if self.track_in_hand().is_some() {
            if self.s.player.rail.from.is_some() { let now = self.s.player.rail.face.or(self.laying(Over::Free, false).map(|l| l.end.2)).unwrap_or(0); self.s.player.rail.face = Some((now + by) % 16); }
            else { self.s.player.rail.turn = (self.s.player.rail.turn + by) % 16; }
            return true;
        }
        if self.ghost().map_or(false, |g| self.p.ents[g.0 as usize].kind.rail()) { self.s.player.rail.turn = (self.s.player.rail.turn + by) % 16; self.s.player.last_built = None; return true; }
        false
    }
    /// The track whose middle runs nearest to a point, if the point is on it.
    pub fn track_under(&self, wx: i32, wy: i32) -> u32 {
        let q = ((wx as i64) << 8, (wy as i64) << 8);
        self.s.world.rails_on(wx.div_euclid(T), wy.div_euclid(T)).iter().map(|i| { let e = self.s.world.get(*i).unwrap(); (near(e.dir, e.x, e.y, q).0, *i) }).min().filter(|n| n.0 < 65536 * 65536).map_or(0, |n| n.1)
    }
    /// Pieces of track near a point, standing or planned.
    fn tracks_near(&self, wx: i32, wy: i32, r: i32) -> BTreeSet<(u8, i32, i32)> {
        let (tx, ty) = (wx.div_euclid(T), wy.div_euclid(T));
        let mut out = BTreeSet::new();
        for y in ty - r..=ty + r { for x in tx - r..=tx + r {
            for i in self.s.world.rails_on(x, y) { let e = self.s.world.get(*i).unwrap(); out.insert((e.dir, e.x, e.y)); }
            for i in self.s.player.plans.ghosts_at(x, y) { let g = &self.s.player.plans.ghosts[&i]; if self.p.ents[g.p as usize].kind == Kind::Rail { out.insert((g.dir, g.x, g.y)); } }
        } }
        out
    }
    /// The end of a track by the pointer, from which the rail planner can be started.
    pub fn track_end(&self) -> Option<Joint> {
        let (ax, ay) = self.s.player.aim;
        // The arrow stands on the last half tile of the piece, so that at a joint the side the pointer is on decides.
        self.tracks_near(ax, ay, 2).into_iter().flat_map(|(s, x, y)| [end_of(s, x, y, false), end_of(s, x, y, true)]).map(|j| { let (px, py) = unit(j.2); let (dx, dy) = ((j.0 * T - px * 3 / 8 - ax) as i64, (j.1 * T - py * 3 / 8 - ay) as i64); (dx * dx + dy * dy, j) }).min().filter(|m| m.0 < (T as i64 * 5 / 4).pow(2)).map(|m| m.1)
    }
    /// The straight piece the hand would lay without the planner, and why it cannot.
    pub fn single_track(&self) -> ((u8, i32, i32), Option<&'static str>) {
        let h = self.s.player.rail.turn % 8;
        let (s, _, _, _) = piece((parity(h).0, parity(h).1, h), 0);
        let q = shape(s);
        let (ax, ay) = self.s.player.aim;
        let f = |a: i32, n: i32, odd: i32| { let k = (a - n * T / 2 - odd * T + T).div_euclid(2 * T); k * 2 + odd };
        let (x, y) = (f(ax, q.w, q.odd.0), f(ay, q.h, q.odd.1));
        let far = self.dist_to(x * T + q.w * T / 2, y * T + q.h * T / 2) > self.p.character.reach * T;
        ((s, x, y), if far { Some("Too far away to build") } else { self.s.world.rail_blocked(&self.p, s, x, y, Over::Free) })
    }
    /// The track the planner would lay to the pointer.
    pub fn laying(&self, over: Over, ghosts: bool) -> Option<Laid> {
        self.track_in_hand()?;
        let from = self.s.player.rail.from?;
        let (ax, ay) = self.s.player.aim;
        let key = (from, (ax.div_euclid(T / 2), ay.div_euclid(T / 2)), self.s.player.rail.face, over, ghosts, self.s.world.version);
        if let Some((k, l)) = &*self.net.last.borrow() { if *k == key { return Some(l.clone()); } }
        let to = ((ax as i64) << 8, (ay as i64) << 8);
        let most = if ghosts { AS_GHOSTS } else { BY_HAND };
        let (w, p) = (&self.s.world, &*self.p);
        // The end of another track by the pointer is joined.
        let mut best: Option<(Vec<(u8, i32, i32)>, Joint, bool)> = None;
        if self.s.player.rail.face.is_none() { if let Some(j) = self.track_end().filter(|j| *j != from && (j.0, j.1) != (from.0, from.1)) {
            let end = (j.0, j.1, back(j.2));
            let (v, e) = plan(w, p, from, to, Some(end), None, over, most);
            if e == end { best = Some((v, e, true)); }
        } }
        let (v, end, joined) = best.unwrap_or_else(|| { let (v, e) = plan(w, p, from, to, None, self.s.player.rail.face, over, most); (v, e, false) });
        let pieces: Vec<_> = v.into_iter().filter(|q| w.rail_at(q.0, q.1, q.2).is_none()).collect();
        let l = Laid { cost: pieces.iter().map(|q| shape(q.0).cost).sum(), pieces, end, joined };
        *self.net.last.borrow_mut() = Some((key, l.clone()));
        Some(l)
    }
    /// What the keys held mean to the planner: what it may pass over, and whether it leaves ghosts.
    pub fn rail_mode(&self, shift: bool, ctrl: bool) -> (Over, bool) {
        match (shift, ctrl) { (true, true) => (Over::All, true), (true, false) => (Over::Wild, true), (false, true) => (Over::Free, true), _ => (Over::Free, matches!(self.s.player.tool, Tool::Ghost(_))) }
    }
    /// A click with track in the hand.
    pub fn rail_click(&mut self, shift: bool, ctrl: bool) {
        let Some((item, ent)) = self.track_in_hand() else { return };
        let (over, ghosts) = self.rail_mode(shift, ctrl);
        let force = match over { Over::Free => 0, Over::Wild => 1, Over::All => 2 };
        if self.s.player.rail.from.is_none() {
            if let Some(j) = self.track_end() { self.s.player.rail.from = Some(j); self.s.player.rail.face = None; return; }
            let (q, why) = self.single_track();
            if ghosts { self.plan_track(ent, &[q], force); return; }
            if let Some(why) = why { self.say(why); return; }
            self.lay_track(item, ent, &[q]);
            return;
        }
        let Some(l) = self.laying(over, ghosts) else { return };
        if l.end == self.s.player.rail.from.unwrap() { self.say("The tracks find no way there"); return; }
        let done = if ghosts { self.plan_track(ent, &l.pieces, force); l.pieces.len() } else { self.lay_track(item, ent, &l.pieces) };
        self.s.player.rail.face = None;
        if done == l.pieces.len() { self.s.player.rail.from = if l.joined { None } else { Some(l.end) }; }
        else if done > 0 {
            // Short of rails: go on from the last piece that was laid.
            let (s, x, y) = l.pieces[done - 1]; let (n, ny, nz) = l.pieces[done];
            let next = [end_of(n, ny, nz, false), end_of(n, ny, nz, true)];
            self.s.player.rail.from = [end_of(s, x, y, false), end_of(s, x, y, true)].into_iter().find(|e| next.contains(&(e.0, e.1, back(e.2))));
        }
    }
    fn plan_track(&mut self, ent: Id, q: &[(u8, i32, i32)], force: u8) {
        if q.is_empty() { return; }
        let parts = q.iter().map(|(s, x, y)| Ghost { p: ent, x: *x, y: *y, dir: *s, entrance: true, set: Settings::default(), mods: vec![], flip: false, ties: vec![], strung: false }).collect();
        self.place_print(&Print { parts, w: if q.len() == 1 { 0 } else { 1 }, ..Default::default() }, 0, 0, force, "Planned");
    }
    /// Lay pieces one after another as far as the rails last. Returns how many.
    fn lay_track(&mut self, item: Id, ent: Id, q: &[(u8, i32, i32)]) -> usize {
        let p = self.p.clone();
        let mut steps = vec![];
        for (s, x, y) in q {
            let n = shape(*s).cost;
            let have = self.s.player.hand.n + self.s.player.count(item);
            if have < n { self.say(format!("Not enough rails: the next piece takes {n}")); break; }
            let mut left = n - n.min(self.s.player.hand.n);
            self.s.player.hand.n -= n - left;
            if left > 0 { left -= self.s.player.take(item, left); }
            debug_assert_eq!(left, 0);
            if self.s.player.hand.n == 0 { let k = self.s.player.take(item, p.stack(item)); self.s.player.hand = Stack::new(item, k); }
            let (id, lying) = self.raise(ent, *x, *y, *s, true, false);
            for s in lying { self.s.player.add(&p, s.item, s.n); }
            steps.push(Step::Add(self.as_ghost(self.s.world.get(id).unwrap())));
            self.fill_ghosts(id, true);
            if let Some(k) = self.s.player.history.placed.get_mut(ent as usize) { *k += 1; }
            *self.s.stats.built.entry("rail".into()).or_insert(0) += 1;
        }
        let n = steps.len();
        if n > 0 { self.first("built:rail".into()); self.did("Laid rails", steps); self.refresh(); }
        n
    }
    pub fn fit_rail(&self, g: &Ghost) -> Fit {
        let (w, p) = (&self.s.world, &*self.p);
        let wet = shape(g.dir).tiles.iter().any(|t| w.is_water(g.x + t.0, g.y + t.1));
        if w.rail_at(g.dir, g.x, g.y).map_or(false, |i| !self.s.player.plans.decon.contains_key(&i)) { return Fit::Same; }
        if shape(g.dir).tiles.iter().any(|t| !w.is_charted(g.x + t.0, g.y + t.1)) { return Fit::Blocked; }
        let gone = |i: u32| self.s.player.plans.decon.contains_key(&i);
        if w.rail_blocked_but(p, g.dir, g.x, g.y, Over::Free, &gone).is_none() { Fit::Free } else if w.rail_blocked_but(p, g.dir, g.x, g.y, Over::Wild, &gone).is_none() { if wet { Fit::Fill } else { Fit::Wild } } else { Fit::Blocked }
    }
    /// The free places for signals around a point.
    pub fn signal_places(&self, ax: i32, ay: i32, near: i32) -> Vec<(i32, i32)> {
        let mut v = vec![];
        for (s, x, y) in self.tracks_near(ax, ay, near) { for k in [false, true] { let j = end_of(s, x, y, k); for h in [j.2, back(j.2)] { if self.net.signals.contains_key(&(j.0, j.1, h)) { continue; } for o in signal_spots(h) { let q = (j.0 + o.0, j.1 + o.1); if self.s.world.rails_on(q.0, q.1).is_empty() && self.s.world.at(q.0, q.1).is_none() { v.push(q); } } } } }
        v.sort(); v.dedup(); v
    }
    /// Where a signal or stop in the hand goes: beside the nearest track, facing the way its trains go. Away from any track it stands where the pointer is.
    pub fn beside_track(&self, e: Id, kind: Kind) -> Option<(Id, i32, i32, u8)> {
        if kind == Kind::Rail { return None; }
        let (ax, ay) = self.s.player.aim;
        let turn = self.s.player.rail.turn;
        let far = |x: i32, y: i32, w: i32| ((x * T + w * T / 2 - ax) as i64).pow(2) + ((y * T + w * T / 2 - ay) as i64).pow(2);
        let mut spots: Vec<(i64, i32, i32, u8)> = vec![];
        for (s, x, y) in self.tracks_near(ax, ay, 3) {
            let q = shape(s);
            if kind == Kind::TrainStop {
                if !q.straight || (q.w, q.h) != (2, 2) || q.ends[0].2 % 4 != 0 { continue; }
                let two = if q.ends[0].2 % 8 == 0 { [(x + 2, y, 0u8), (x - 2, y, 2)] } else { [(x, y + 2, 1), (x, y - 2, 3)] };
                spots.extend(two.into_iter().map(|(x, y, d)| (far(x, y, 2), x, y, d)));
            } else {
                for k in [false, true] { let j = end_of(s, x, y, k); for h in [j.2, back(j.2)] { for o in signal_spots(h) {
                    let (sx, sy) = (j.0 + o.0, j.1 + o.1);
                    // One signal to a joint for each way.
                    if self.net.signals.get(&(j.0, j.1, h)).map_or(false, |i| self.s.world.get(*i).map_or(true, |e| (e.x, e.y) != (sx, sy))) || !self.s.world.rails_on(sx, sy).is_empty() { continue; }
                    spots.push((far(sx, sy, 1), sx, sy, h));
                } } }
            }
        }
        spots.sort(); spots.dedup();
        let reach = T as i64 * 5 / 2;
        if let Some(b) = spots.first().copied().filter(|b| b.0 < reach * reach) {
            let here: Vec<_> = spots.iter().filter(|q| (q.1, q.2) == (b.1, b.2)).collect();
            let q = here[turn as usize % here.len()];
            return Some((e, q.1, q.2, q.3));
        }
        if kind == Kind::TrainStop { return Some((e, (ax - T).div_euclid(2 * T) * 2 + if (ax - T).rem_euclid(2 * T) >= T { 2 } else { 0 }, (ay - T).div_euclid(2 * T) * 2 + if (ay - T).rem_euclid(2 * T) >= T { 2 } else { 0 }, turn % 4)); }
        Some((e, ax.div_euclid(T), ay.div_euclid(T), turn % 16))
    }
}
/// A step of one tile along a heading, in 1/256 of a tile.
pub fn unit(h: u8) -> (i32, i32) { let v = D16[h as usize % 16]; match v { (0, _) | (_, 0) => (v.0 * T, v.1 * T), (a, b) if a.abs() == b.abs() => (a * 181, b * 181), (a, b) => (a * 114, b * 114) } }
