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
/// Press an item into a gap too small for it, as long as it is at least half a gap: what comes behind waits until there is room again.
pub fn squeeze(lane: &mut Vec<(Id, i32)>, item: Id, pos: i32) -> bool {
    let i = lane.iter().position(|x| x.1 < pos).unwrap_or(lane.len());
    if i > 0 && lane[i - 1].1 - pos < GAP { return false; }
    if i < lane.len() && pos - lane[i].1 < GAP / 2 { return false; }
    lane.insert(i, (item, pos));
    true
}
/// Put an item down near the middle of a lane, wherever there is a gap.
pub fn drop_on(lane: &mut Vec<(Id, i32)>, item: Id, len: i32) -> bool {
    let mid = len.min(T) / 2;
    if insert(lane, item, mid) { return true; }
    let mut d = 8;
    while d < mid { if insert(lane, item, mid - d) || insert(lane, item, mid + d) { return true; } d += 8; }
    d = 0;
    while d < mid { if squeeze(lane, item, mid - d) || squeeze(lane, item, mid + d) { return true; } d += 8; }
    false
}

/// An inserter lets go at one spot, the middle of the tile, or just ahead of what it put there a moment ago. Then it waits for the belt to move on.
pub fn let_go(lane: &mut Vec<(Id, i32)>, item: Id, len: i32, speed: i32) -> bool {
    let mid = len.min(T) / 2;
    if insert(lane, item, mid) { return true; }
    // Right behind the last one, if that is off the middle only because the belt moves by steps that a gap is no multiple of.
    if let Some(x) = lane.iter().rev().find(|x| x.1 >= mid) { if x.1 - GAP >= mid - GAP % speed.max(1) && insert(lane, item, x.1 - GAP) { return true; } }
    let ahead = lane.iter().rev().find(|x| x.1 >= mid).map_or(len, |x| x.1 + GAP);
    ahead < (mid + 2 * GAP).min(len) && insert(lane, item, ahead) || squeeze(lane, item, mid)
}

/// The entity itself, without noting that it was changed.
fn raw(w: &mut World, id: u32) -> Option<&mut Ent> { w.ents.get_mut(id as usize).and_then(|e| e.as_mut()) }

pub fn step(w: &mut World, l: &mut Layout) {
    for id in std::mem::take(&mut w.touched) { for t in 0..2 { if let Some(i) = l.link_ix.get(&(id, t)) { l.wake(i); } } }
    for i in 0..l.links.len() {
        if !l.awake[i] { continue; }
        let k = open_to(l, i);
        if l.held[i] { continue; }
        let e = raw(w, k.id).unwrap();
        if e.tracks.len() == 2 {
            // Both halves of a splitter move together, when its first track comes up. Splitters never rest.
            if k.track == 0 { splitter(w, l, k.id); }
            continue;
        }
        let mut tr = std::mem::take(&mut e.tracks[0]);
        let mut moved = false;
        for lane in 0..2 { let (m, sent) = advance(w, &k, lane, &mut tr.lanes[lane], 0); moved |= m; if sent { wake_next(l, &k); if l.web.any { enters(w, l, &k); } } }
        raw(w, k.id).unwrap().tracks[0] = tr;
        if moved { l.wake(i); } else { l.awake[i] = false; }
    }
}
/// Where a belt leads now: nothing moves on to one that a condition has stopped.
fn open_to(l: &Layout, i: usize) -> Link { let mut k = l.links[i]; if l.any_held && l.link_ix.get(&(k.next, k.next_track)).map_or(false, |n| l.held[n]) { k.join = Join::End; } k }
/// An item has just moved on to the next belt: note it if that belt tells its network.
fn enters(w: &mut World, l: &Layout, k: &Link) { if l.web.at.contains_key(&k.next) { if let Some(i) = w.last_moved { w.entered.push((k.next, i)); } } }
fn wake_next(l: &mut Layout, k: &Link) { if let Some(n) = l.link_ix.get(&(k.next, k.next_track)) { l.wake(n); } }

/// Move one lane forward. Only items at or past `from` move, and those leaving the tile go to the next one. Returns whether
/// anything moved, and whether an item left.
fn advance(w: &mut World, k: &Link, lane: usize, items: &mut Vec<(Id, i32)>, from: i32) -> (bool, bool) {
    let len = k.len[lane];
    let mut limit = len - 1;
    if k.join == Join::Straight { if let Some(n) = w.get(k.next) { if let Some(last) = n.tracks[k.next_track].lanes[lane].last() { limit = limit.min(last.1 + len - GAP); } } }
    let (mut j, mut moved) = (0, false);
    while j < items.len() && items[j].1 >= from {
        let (item, pos) = items[j];
        let np = pos + k.speed;
        if j == 0 && np >= len {
            let sent = match (k.join, raw(w, k.next)) {
                (Join::Straight, Some(n)) => { let nl = &mut n.tracks[k.next_track].lanes[lane]; if nl.last().map_or(true, |x| x.1 - (np - len) >= GAP) { nl.push((item, np - len)); true } else { false } }
                (Join::Side { lane: to }, Some(n)) => { let far = (to == 0) == (lane == 0); k.half != Some(far) && squeeze(&mut n.tracks[k.next_track].lanes[to], item, if far { 188 } else { 68 }) }
                _ => false,
            };
            if sent { w.last_moved = Some(item); items.remove(0); limit = limit.min(np - GAP).min(len - 1); continue_first(items, k.speed, limit, from); return (true, true); }
        }
        let to = np.min(limit).max(pos);
        moved |= to != pos;
        items[j].1 = to;
        limit = to - GAP;
        j += 1;
    }
    (moved, false)
}
/// After the front item has left, move the rest up behind it.
fn continue_first(items: &mut Vec<(Id, i32)>, speed: i32, mut limit: i32, from: i32) {
    for it in items.iter_mut() { if it.1 < from { break; } it.1 = (it.1 + speed).min(limit).max(it.1); limit = it.1 - GAP; }
}

pub const MID: i32 = T / 2;
/// Items cross from the back half of either track to the front half of either. In `toggle`, for each lane, bit 0 is the output
/// that is next in turn and bit 1 the input.
fn splitter(w: &mut World, l: &mut Layout, id: u32) {
    let (mut tr, mut toggle, set) = { let e = raw(w, id).unwrap(); (std::mem::take(&mut e.tracks), e.toggle, e.setup.clone()) };
    let speed = l.links[l.link_ix.get(&(id, 0)).unwrap()].speed;
    let side = |p: i8| (p > 0) as usize;
    for lane in 0..2 {
        for t in 0..2 { let i = l.link_ix.get(&(id, t)).unwrap(); let k = open_to(l, i); if advance(w, &k, lane, &mut tr[t].lanes[lane], MID).1 { wake_next(l, &k); if l.web.any { enters(w, l, &k); } } l.wake(i); }
        // Bit 1 says which side goes first; bits 0 and 2 say where the next item from each side goes, so that two full belts are mixed.
        let lead = if set.prio[0] != 0 { side(set.prio[0]) } else { (toggle[lane] >> 1 & 1) as usize };
        for t in [lead, 1 - lead] {
            let Some(mut j) = tr[t].lanes[lane].iter().position(|x| x.1 < MID) else { continue };
            let mut limit = MID - 1;
            let (item, pos) = tr[t].lanes[lane][j];
            if pos + speed >= MID {
                let first = if set.prio[1] != 0 { side(set.prio[1]) } else { (toggle[lane] >> (2 * t) & 1) as usize };
                // A filtered item goes only to the preferred side, and nothing else goes there.
                let ways = match set.filters.first() { Some(f) if *f == item => [side(set.prio[1]); 2], Some(_) => [1 - side(set.prio[1]); 2], None => [first, 1 - first] };
                for o in ways {
                    let np = pos + speed;
                    let last = tr[o].lanes[lane].iter().rposition(|x| x.1 >= MID);
                    if last.map_or(true, |q| tr[o].lanes[lane][q].1 - np >= GAP) {
                        tr[t].lanes[lane].remove(j);
                        tr[o].lanes[lane].insert(last.map_or(0, |q| q + 1), (item, np));
                        toggle[lane] = toggle[lane] & !(1 << (2 * t) | 2) | (1 - o as u8) << (2 * t) | (1 - t as u8) << 1;
                        limit = limit.min(np - GAP);
                        if o == t { j += 1; }
                        break;
                    }
                }
            }
            while j < tr[t].lanes[lane].len() { let it = &mut tr[t].lanes[lane][j]; it.1 = (it.1 + speed).min(limit).max(it.1); limit = it.1 - GAP; j += 1; }
        }
    }
    let e = raw(w, id).unwrap();
    e.tracks = tr;
    e.toggle = toggle;
}
