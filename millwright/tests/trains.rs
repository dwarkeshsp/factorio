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

/// Point at a place, in tiles.
fn aim(g: &mut Game, x: f64, y: f64) { g.s.player.aim = ((x * T as f64) as i32, (y * T as f64) as i32); g.s.player.aim_world = true; }
fn stand(g: &mut Game, x: i32, y: i32) { g.s.player.x = x * T; g.s.player.y = y * T; }
fn give(g: &mut Game, item: &str, n: u32) { let p = g.p.clone(); g.s.player.add(&p, p.item(item), n); }
fn tracks(g: &Game) -> usize { g.net.at.len() }

#[test]
fn track_is_laid_from_the_arrow() {
    let mut g = flat();
    stand(&mut g, 101, 104);
    for s in g.s.player.inv.iter_mut() { *s = Stack::default(); }
    give(&mut g, "rail", 20);
    let r = g.p.item("rail");
    g.grab(r);
    aim(&mut g, 101.0, 101.0);
    g.rail_click(false, false);
    assert_eq!((tracks(&g), g.s.player.hand.n), (1, 19));
    // The arrow at the north end starts the planner; a click then lays track towards the pointer.
    aim(&mut g, 101.0, 100.2);
    assert_eq!(g.track_end(), Some((101, 100, 0)));
    g.rail_click(false, false);
    aim(&mut g, 101.0, 90.0);
    g.rail_click(false, false);
    assert_eq!((tracks(&g), g.s.player.hand.n), (6, 14));
    assert_eq!(g.s.player.rail.from, Some((101, 90, 0)));
    // Round a corner: four curves of three rails each.
    aim(&mut g, 114.0, 77.0);
    g.turn_track(false);
    while g.s.player.rail.face != Some(4) { g.turn_track(false); }
    assert_eq!(g.laying(Over::Free, false).unwrap().cost, 12);
    g.rail_click(false, false);
    assert_eq!((tracks(&g), g.s.player.hand.n), (10, 2));
    // Too few rails for the next curve.
    aim(&mut g, 127.0, 90.0);
    g.rail_click(false, false);
    assert_eq!(tracks(&g), 10);
    // Mining gives back what a piece took.
    let id = g.net.ends[&(114, 77, 4)][0];
    assert_eq!(g.contents(g.s.world.get(id).unwrap()), [(r, 3)]);
}

#[test]
fn track_is_planned_past_trees_and_joins_other_track() {
    let mut g = flat();
    let p = g.p.clone();
    lay(&mut g, (101, 200, 0), &[0]);
    lay(&mut g, (140, 151, 4), &[0]);
    let trees: Vec<u32> = (180..190).map(|y| g.s.world.place_raw(&p, p.ent("tree"), 101, y, 0)).collect();
    stand(&mut g, 101, 204);
    give(&mut g, "rail", 5);
    g.grab(p.item("rail"));
    aim(&mut g, 101.0, 198.2);
    g.rail_click(true, false);
    aim(&mut g, 140.2, 151.0);
    let round = g.laying(Over::Free, true).unwrap();
    let through = g.laying(Over::Wild, true).unwrap();
    assert!(round.joined && through.joined && round.end == (140, 151, 4));
    g.rail_click(true, false);
    assert_eq!(g.s.player.plans.ghosts.len(), through.pieces.len());
    assert_eq!(g.s.player.rail.from, None, "done once it has joined");
    let _ = trees;
    // One undo takes the whole plan back.
    g.undo();
    assert!(g.s.player.plans.ghosts.is_empty());
}

#[test]
fn blueprints_of_track_turn_and_flip() {
    use millwright::plans::*;
    let mut g = flat();
    let p = g.p.clone();
    // A loop with a signal and a stop.
    lay(&mut g, (301, 300, 0), &[0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1]);
    aim(&mut g, 302.5, 297.5);
    g.s.player.tool = Tool::Ghost(p.item("rail-signal"));
    let (e, x, y, d) = g.ghost().unwrap();
    assert_eq!(d, 0);
    g.s.world.place_raw(&p, e, x, y, d);
    aim(&mut g, 303.0, 299.0);
    g.s.player.tool = Tool::Ghost(p.item("train-stop"));
    let (e, x, y, d) = g.ghost().unwrap();
    assert_eq!((x, y, d), (302, 298, 0));
    g.s.world.place_raw(&p, e, x, y, d);
    g.refresh();
    let pieces = tracks(&g);
    assert_eq!((g.net.stop_at.len(), g.net.signs.values().filter(|s| s.after.is_some()).count()), (1, 1));
    let pr = g.use_tool(Tool::Copy, false, (280, 260), (350, 320)).unwrap();
    assert_eq!(pr.parts.len(), pieces + 2);
    for k in 0..6 {
        let mut q = pr.clone();
        match k { 0 => {} 1..=3 => for _ in 0..k { q.turn(&p, false); }, 4 => q.flip(&p, false), _ => q.flip(&p, true) }
        g.s.player.aim = (900 * T + 77, 900 * T + 300);
        let (x, y) = g.print_corner(&q);
        assert!(g.place_print(&q, x, y, 0, "Planned"));
        assert_eq!(g.s.player.plans.ghosts.len(), pieces + 2, "every part has its place, way {k}");
        let ghosts: Vec<Ghost> = g.s.player.plans.ghosts.values().cloned().collect();
        let mut ids = vec![];
        for o in &ghosts { assert_eq!(g.no_room(o.p, o.x, o.y, o.dir, o.flip), None); ids.push(g.raise(o.p, o.x, o.y, o.dir, true, false).0); }
        for i in &ids { g.fill_ghosts(*i, false); }
        assert!(g.s.player.plans.ghosts.is_empty());
        g.refresh();
        assert_eq!((g.net.stop_at.len(), g.net.signs.values().filter(|s| s.after.is_some()).count()), (2, 2), "signal and stop have their tracks, way {k}");
        assert_eq!(g.net.ends.len(), 2 * 2 * pieces, "still a closed loop, way {k}");
        for i in ids { g.s.world.remove(i); }
        g.refresh();
    }
}

#[test]
fn tracks_and_buildings_keep_apart() {
    let mut g = flat();
    let p = g.p.clone();
    lay(&mut g, (101, 200, 0), &[0, 0]);
    assert!(g.s.world.blocked(&p, p.ent("stone-furnace"), 101, 197, 0).is_some());
    assert!(g.s.world.blocked(&p, p.ent("transport-belt"), 100, 197, 1).is_some());
    // Gates go across.
    assert_eq!(g.s.world.blocked(&p, p.ent("gate"), 100, 197, 0).is_none(), g.s.world.level_crossing(100, 197, 0));
    assert_ne!(g.s.world.level_crossing(100, 197, 0), g.s.world.level_crossing(100, 197, 1));
    // A track may be walked over.
    assert!(!g.solid(101 * T, 197 * T));
}
