//! Items moving on belts.
use crate::layout::*;
use crate::proto::Id;
use crate::world::*;

pub const GAP: i32 = 64;

/// Put an item on a lane at `pos` if there is room for it.
pub fn insert(lane: &mut Vec<(Id, i32)>, item: Id, pos: i32) -> bool {
    let i = lane.iter().position(|x| x.1 < pos).unwrap_or(lane.len());
    if i > 0 && lane[i - 1].1 - pos < GAP { return false; }
    if i < lane.len() && pos - lane[i].1 < GAP { return false; }
    lane.insert(i, (item, pos));
    true
}
/// Put an item down near the middle of a lane, wherever there is a gap.
pub fn drop_on(lane: &mut Vec<(Id, i32)>, item: Id, len: i32) -> bool {
    let mid = len.min(T) / 2;
    if insert(lane, item, mid) { return true; }
    let mut d = 8;
    while d < mid { if insert(lane, item, mid - d) || insert(lane, item, mid + d) { return true; } d += 8; }
    false
}

pub fn step(w: &mut World, l: &Layout) {
    for i in 0..l.links.len() {
        let k = l.links[i];
        let e = w.get_mut(k.id).unwrap();
        if e.tracks.len() == 2 {
            // Both halves of a splitter move together, when its first track comes up.
            if k.track == 0 { splitter(w, l, k.id); }
            continue;
        }
        if e.tracks[0].lanes[0].is_empty() && e.tracks[0].lanes[1].is_empty() { continue; }
        let mut tr = std::mem::take(&mut e.tracks[0]);
        for lane in 0..2 { advance(w, &k, lane, &mut tr.lanes[lane], 0); }
        w.get_mut(k.id).unwrap().tracks[0] = tr;
    }
}

/// Move one lane forward. Only items at or past `from` move; returns nothing, items leaving the tile go to the next one.
fn advance(w: &mut World, k: &Link, lane: usize, items: &mut Vec<(Id, i32)>, from: i32) {
    let len = k.len[lane];
    let mut limit = len - 1;
    if k.join == Join::Straight { if let Some(n) = w.get(k.next) { if let Some(last) = n.tracks[k.next_track].lanes[lane].last() { limit = limit.min(last.1 + len - GAP); } } }
    let mut j = 0;
    while j < items.len() && items[j].1 >= from {
        let (item, pos) = items[j];
        let np = pos + k.speed;
        if j == 0 && np >= len {
            let sent = match (k.join, w.get_mut(k.next)) {
                (Join::Straight, Some(n)) => { let nl = &mut n.tracks[k.next_track].lanes[lane]; if nl.last().map_or(true, |x| x.1 - (np - len) >= GAP) { nl.push((item, np - len)); true } else { false } }
                (Join::Side { lane: to }, Some(n)) => insert(&mut n.tracks[k.next_track].lanes[to], item, if (to == 0) == (lane == 0) { 188 } else { 68 }),
                _ => false,
            };
            if sent { items.remove(0); limit = limit.min(np - GAP).min(len - 1); continue_first(items, k.speed, limit, from); return; }
        }
        let to = np.min(limit).max(pos);
        items[j].1 = to;
        limit = to - GAP;
        j += 1;
    }
}
/// After the front item has left, move the rest up behind it.
fn continue_first(items: &mut Vec<(Id, i32)>, speed: i32, mut limit: i32, from: i32) {
    for it in items.iter_mut() { if it.1 < from { break; } it.1 = (it.1 + speed).min(limit).max(it.1); limit = it.1 - GAP; }
}

const MID: i32 = T / 2;
fn splitter(w: &mut World, l: &Layout, id: u32) {
    let (mut tr, mut toggle) = { let e = w.get_mut(id).unwrap(); (std::mem::take(&mut e.tracks), e.toggle) };
    let speed = l.links[l.link_ix[&(id, 0)]].speed;
    for lane in 0..2 {
        for t in 0..2 { let k = l.links[l.link_ix[&(id, t)]]; advance(w, &k, lane, &mut tr[t].lanes[lane], MID); }
        for t in 0..2 {
            let Some(mut j) = tr[t].lanes[lane].iter().position(|x| x.1 < MID) else { continue };
            let mut limit = MID - 1;
            let (item, pos) = tr[t].lanes[lane][j];
            if pos + speed >= MID {
                let first = toggle[lane] as usize;
                for o in [first, 1 - first] {
                    let np = pos + speed;
                    let last = tr[o].lanes[lane].iter().rposition(|x| x.1 >= MID);
                    if last.map_or(true, |q| tr[o].lanes[lane][q].1 - np >= GAP) {
                        tr[t].lanes[lane].remove(j);
                        tr[o].lanes[lane].insert(last.map_or(0, |q| q + 1), (item, np));
                        toggle[lane] = 1 - o as u8;
                        limit = limit.min(np - GAP);
                        if o == t { j += 1; }
                        break;
                    }
                }
            }
            while j < tr[t].lanes[lane].len() { let it = &mut tr[t].lanes[lane][j]; it.1 = (it.1 + speed).min(limit).max(it.1); limit = it.1 - GAP; j += 1; }
        }
    }
    let e = w.get_mut(id).unwrap();
    e.tracks = tr;
    e.toggle = toggle;
}
