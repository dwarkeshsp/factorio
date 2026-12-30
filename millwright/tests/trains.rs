//! Tracks and trains. Numbers are those of the real game, from its wiki.
use millwright::proto::*;
use millwright::rails::*;
use millwright::sim::*;
use millwright::world::*;

/// Grass all over, with nothing on it.
fn flat() -> Game {
    let mut g = Game::new(Protos::base(), 7);
    let p = g.p.clone();
    g.s.world.water.iter_mut().for_each(|w| *w = false);
    let ids: Vec<u32> = g.s.world.ents.iter().flatten().map(|e| e.id).collect();
    for i in ids { g.s.world.remove(i); }
    g.s.world.ore.iter_mut().for_each(|o| *o = Ore::default());
    g.s.world.charted.iter_mut().for_each(|c| *c = true);
    let _ = p;
    g.refresh();
    g
}
/// Lay pieces one after another from a joint: 0 straight on, -1 and 1 bearing left and right. Returns their ids and the joint reached.
fn lay(g: &mut Game, from: Joint, way: &[i32]) -> (Vec<u32>, Joint) {
    let p = g.p.clone();
    let (mut j, mut ids) = (from, vec![]);
    for b in way {
        let (s, x, y, r) = piece(j, *b);
        let id = g.s.world.rail_at(s, x, y).unwrap_or_else(|| { assert_eq!(g.s.world.rail_blocked(&p, s, x, y, Over::Free), None); g.s.world.place_raw(&p, p.ent("rail"), x, y, s) });
        ids.push(id);
        j = end_of(s, x, y, !r);
    }
    g.refresh();
    (ids, j)
}

#[test]
fn the_pieces_of_track() {
    // Eight straight pieces, one for each heading, and sixteen curves.
    assert_eq!(shapes().len(), 24);
    assert_eq!(shapes().iter().filter(|s| s.straight).count(), 8);
    for (i, s) in shapes().iter().enumerate() {
        for e in &s.ends { let p = parity(e.2); assert_eq!(((e.0 + s.odd.0) % 2, (e.1 + s.odd.1) % 2), p, "shape {i} ends off the grid"); }
        // Turned four times or mirrored twice, a piece is itself again.
        let q = |k: u8| shape(k).quarter;
        assert_eq!(q(q(q(q(i as u8)))), i as u8);
        assert_eq!(shape(s.mirror).mirror, i as u8);
        assert_eq!(shape(s.upside).upside, i as u8);
        assert!((s.w, s.h) == (shape(s.quarter).h, shape(s.quarter).w));
    }
    // A straight costs one rail, a diagonal of half slope two, a curve three.
    let s = |h: u8, b: i32| shape(piece((101, 100, h), b).0);
    assert_eq!((s(0, 0).cost, s(0, 1).cost), (1, 3));
    assert_eq!((s(0, 0).w, s(0, 0).h, s(0, 0).tiles.len()), (2, 2, 4));
}

#[test]
fn a_quarter_turn_is_thirteen_tiles() {
    let mut g = flat();
    let (ids, j) = lay(&mut g, (101, 100, 0), &[1, 1, 1, 1]);
    assert_eq!(j, (114, 87, 4));
    let sum: i64 = ids.iter().map(|i| g.net.len(*i)).sum();
    // The arc of a circle of radius 13 is 20.4 tiles long.
    assert!((sum * 100 / FX - 2042).abs() < 40, "{}", sum * 100 / FX);
    // The same joints from the other side, bearing left.
    let (back, j) = lay(&mut g, (114, 87, 12), &[-1, -1, -1, -1]);
    assert_eq!(j, (101, 100, 8));
    assert!(back.iter().rev().eq(ids.iter()));
}

#[test]
fn tracks_join_fork_and_cross() {
    let mut g = flat();
    let (a, j) = lay(&mut g, (101, 200, 0), &[0, 0, 0]);
    let (b, _) = lay(&mut g, j, &[0, 0]);
    let (c, _) = lay(&mut g, j, &[1, 1]);
    let (d, _) = lay(&mut g, j, &[-1]);
    assert_eq!(g.net.next((a[2], false)).iter().map(|r| r.0).collect::<Vec<_>>(), [d[0], b[0], c[0]], "left, ahead, right");
    // The way back from any branch leads onto the stem.
    for k in [b[0], c[0], d[0]] { let into = [false, true].into_iter().find(|r| g.net.exit((k, *r)) == (j.0, j.1, 8)).unwrap(); assert_eq!(g.net.next((k, into)).iter().map(|r| r.0).collect::<Vec<_>>(), [a[2]]); }
    assert_eq!(g.net.blocks.len(), 1);
    // Tracks a tile apart from each other are blocks of their own; tracks that cross are one.
    lay(&mut g, (105, 200, 0), &[0, 0, 0]);
    assert_eq!(g.net.blocks.len(), 1 + 1 - if g.net.block[&g.s.world.rail_at(piece((105, 200, 0), 0).0, 104, 198).unwrap()] == g.net.block[&c[0]] { 1 } else { 0 });
    let (e, _) = lay(&mut g, (96, 199, 4), &[0, 0, 0, 0, 0, 0]);
    assert_eq!(g.net.block[&e[0]], g.net.block[&a[0]]);
}

#[test]
fn signals_cut_blocks() {
    let mut g = flat();
    let p = g.p.clone();
    let (a, j) = lay(&mut g, (101, 200, 0), &[0; 6]);
    assert_eq!(g.net.blocks.len(), 1);
    // To the right of the track, for trains going north.
    let at = (101, 194, 0);
    let s = signal_spots(0)[0];
    let id = g.s.world.place_raw(&p, p.ent("rail-signal"), at.0 + s.0, at.1 + s.1, 0);
    g.refresh();
    assert_eq!(g.net.blocks.len(), 2);
    let n = &g.net.signs[&id];
    assert!(n.good() && n.joint == at);
    assert_eq!((n.before, n.after), (Some(g.net.block[&a[2]]), Some(g.net.block[&a[3]])));
    // It speaks to trains going north; for others there is no way through.
    let north = |i: u32| (i, g.net.exit((i, false)).2 != 0);
    assert_eq!(g.net.gate(north(a[3])), (Some(id), true));
    let south = |i: u32| (i, g.net.exit((i, false)).2 != 8);
    assert_eq!(g.net.gate(south(a[2])), (None, false));
    let _ = j;
}

#[test]
fn signals_stand_beside_every_track() {
    let mut g = flat();
    let p = g.p.clone();
    for h in 0..16u8 {
        let c = parity(h);
        let (x, y) = (300 + h as i32 * 20 + c.0, 300 + c.1);
        let (r, j) = lay(&mut g, (x, y, h), &[0, 0]);
        assert_eq!(j.2, h);
        let m = (x + reach(h, 0).0, y + reach(h, 0).1, h);
        for o in signal_spots(h) { assert_eq!(g.s.world.blocked(&p, p.ent("rail-signal"), m.0 + o.0, m.1 + o.1, h), None, "heading {h}, {o:?}"); }
        let o = signal_spots(h)[0];
        g.s.world.place_raw(&p, p.ent("rail-signal"), m.0 + o.0, m.1 + o.1, h);
        g.refresh();
        assert_ne!(g.net.block[&r[0]], g.net.block[&r[1]], "heading {h}");
    }
}

#[test]
fn a_stop_stands_to_the_right_of_its_track() {
    let mut g = flat();
    let p = g.p.clone();
    for (d, from) in [(0u8, (101, 100, 0u8)), (1, (150, 101, 4)), (2, (201, 100, 8)), (3, (250, 101, 12))] {
        let (r, _) = lay(&mut g, from, &[0, 0, 0]);
        let v = D16[from.2 as usize]; let q = turn(v, 1);
        // Middle of the second piece, then two tiles to the right.
        let (mx, my) = (from.0 + v.0 * 3 + q.0 * 2, from.1 + v.1 * 3 + q.1 * 2);
        let id = g.s.world.place_raw(&p, p.ent("train-stop"), mx - 1, my - 1, d);
        g.refresh();
        assert_eq!(g.net.stop_at[&id].0, r[1], "direction {d}");
        assert_eq!(g.net.exit(g.net.stop_at[&id]).2, from.2);
    }
}

#[test]
fn the_planner_finds_a_way() {
    let g = flat();
    let p = g.p.clone();
    let to = |x: i64, y: i64| (x << 16, y << 16);
    let from = (101, 200, 0);
    // Straight on.
    let (way, j) = plan(&g.s.world, &p, from, to(101, 180), None, None, Over::Free, 100);
    assert_eq!((way.len(), j), (10, (101, 180, 0)));
    // To arrive heading east.
    let (way, j) = plan(&g.s.world, &p, from, to(130, 171), None, Some(4), Over::Free, 100);
    assert_eq!(j, (130, 171, 4));
    assert!(way.len() < 14);
    // Onto a joint that waits for it.
    let (_, j) = plan(&g.s.world, &p, from, to(0, 0), Some((140, 151, 8 + 4)), None, Over::Free, 100);
    assert_eq!(j, (140, 151, 12));
}

#[test]
fn tracks_outlast_a_save() {
    let mut g = flat();
    let (ids, _) = lay(&mut g, (101, 200, 0), &[0, 1, 1, 0, -1, -1]);
    let text = serde_json::to_string(&g.s).unwrap();
    let mut h = Game::from_state(Protos::base(), serde_json::from_str(&text).unwrap());
    h.refresh();
    for i in &ids { let (a, b) = (g.s.world.get(*i).unwrap(), h.s.world.get(*i).unwrap()); assert_eq!((a.x, a.y, a.dir, a.w, a.h, a.p), (b.x, b.y, b.dir, b.w, b.h, b.p)); }
    assert_eq!(g.s.world.rail_tiles, h.s.world.rail_tiles);
    assert_eq!(g.s.world.built, h.s.world.built);
    assert_eq!(h.net.blocks.len(), 1);
}
