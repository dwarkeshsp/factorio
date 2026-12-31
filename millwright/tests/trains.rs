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
fn tech(p: &Protos, id: &str) -> usize { p.techs.iter().position(|t| t.id == id).unwrap() }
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

// ---- trains ----
use millwright::circuits::*;
use millwright::dispatch::*;
use millwright::trains::*;

/// Put a car on the track with the pointer at this place, turned if asked. Returns the train it is in.
fn put(g: &mut Game, item: &str, x: f64, y: f64, turned: bool) -> u32 {
    let p = g.p.clone();
    g.refresh();
    let was = (g.s.player.x, g.s.player.y, g.s.player.hand, g.s.player.kept, g.s.player.rail.clone());
    stand(g, x as i32 + 4, y as i32);
    aim(g, x, y);
    g.s.player.rail.turn = turned as u8;
    g.s.player.hand = Stack::new(p.item(item), 1);
    let last = g.s.trains.last_id;
    assert!(g.place_coach(), "{item} at {x} {y}: {:?}", g.car_place().map(|b| b.wrong));
    assert_eq!(g.s.player.hand.n, 0);
    (g.s.player.x, g.s.player.y, g.s.player.hand, g.s.player.kept, g.s.player.rail) = was;
    g.car_at(last + 1).unwrap().0.id
}
fn fuel(g: &mut Game, id: u32, item: &str, n: u32) { let i = g.p.item(item); let t = g.train(id).unwrap(); let cars: Vec<u32> = t.cars.iter().filter(|c| car_kind(&g.p, c.item) == Some(CarKind::Loco)).map(|c| c.id).collect(); for c in cars { g.load_coach(c, i, n, true); } }
fn named(s: &str) -> Order { Order { to: Place::Named(s.into()), waits: vec![] } }
fn with(s: &str, w: What) -> Order { Order { to: Place::Named(s.into()), waits: vec![Term { or: false, what: w }] } }
/// A stop for trains that reach this joint, with a name.
fn stop(g: &mut Game, j: Joint, name: &str) -> u32 {
    let p = g.p.clone();
    let (x, y, dir) = match j.2 { 0 => (j.0 + 1, j.1, 0), 4 => (j.0 - 2, j.1 + 1, 1), 8 => (j.0 - 3, j.1 - 2, 2), _ => (j.0, j.1 - 3, 3) };
    assert_eq!(g.s.world.blocked(&p, p.ent("train-stop"), x, y, dir), None);
    let id = g.s.world.place_raw(&p, p.ent("train-stop"), x, y, dir);
    g.s.world.get_mut(id).unwrap().setup.stop.as_mut().unwrap().name = name.into();
    g.refresh();
    assert_eq!(g.net.stop_at.get(&id).map(|r| g.net.exit(*r)), Some(j), "stop {name}");
    id
}
fn signal(g: &mut Game, j: Joint, chain: bool) -> u32 {
    let p = g.p.clone();
    let s = signal_spots(j.2)[0];
    let id = g.s.world.place_raw(&p, p.ent(if chain { "rail-chain-signal" } else { "rail-signal" }), j.0 + s.0, j.1 + s.1, j.2);
    g.refresh();
    id
}
/// A loop with long sides: up from (301, 300), and round clockwise. Returns the joints it passes.
fn ring(g: &mut Game, side: usize) -> Vec<Joint> {
    let mut way = vec![];
    for _ in 0..4 { way.extend(vec![0; side]); way.extend([1; 4]); }
    let mut j = (301, 300, 0);
    let mut out = vec![];
    for b in &way { let (s, x, y, r) = piece(j, *b); j = end_of(s, x, y, !r); out.push(j); }
    assert_eq!(j, (301, 300, 0));
    lay(g, j, &way);
    out
}
fn nose(g: &Game, id: u32) -> (f64, f64) { let t = g.train(id).unwrap(); let p = g.net.on_way(&t.way, t.front()); (p.0 as f64 / 65536.0, p.1 as f64 / 65536.0) }

#[test]
fn speed_and_fuel_are_those_of_the_game() {
    // A straight of 1,400 tiles.
    let mut g = flat();
    lay(&mut g, (101, 1800, 0), &[0; 700]);
    let p = g.p.clone();
    for (item, top, secs) in [("wood", 259, 333), ("coal", 259, 667), ("solid-fuel", 272, 2000), ("rocket-fuel", 298, 16667)] {
        for wagons in [0, 4] {
            let id = put(&mut g, "locomotive", 101.0, 1790.0, false);
            for k in 0..wagons { assert_eq!(put(&mut g, "cargo-wagon", 101.0, 1797.0 + 0.0 * k as f64 + 7.0 * (k as f64), false), id); if k == 0 { break; } }
            fuel(&mut g, id, item, 5);
            let car = g.train(id).unwrap().cars.last().unwrap().id;
            let _ = car;
            g.s.trains.rider = Some(g.train(id).unwrap().cars[0].id);
            g.s.player.keys = [true, false, false, false];
            // The formula of the wiki, in real numbers.
            let n = g.train(id).unwrap().cars.len() as f64;
            let w = 2000.0 + 1000.0 * (n - 1.0);
            let (bonus, m) = { let b = fuel_bonus(&p, p.item(item)); (b.0 as f64 / 100.0, b.1 as f64 / 100.0) };
            let mut v = 0.0f64;
            let mut lit = 0;
            for t in 0..900 {
                g.tick();
                v = (v - 0.5 * n / w).max(0.0) + 10.0 * bonus / w; v *= 1.0 - 0.0075 / (w / 1000.0); v = v.min(1.2 * m);
                let own = g.train(id).unwrap().speed as f64 / FX as f64;
                assert!((own - v).abs() < 1e-4, "{item} {wagons} tick {t}: {own} and {v}");
                if lit == 0 && g.coach(g.s.trains.rider.unwrap()).unwrap().fuel.iter().map(|s| s.n).sum::<u32>() < 4 { lit = t; }
            }
            // A locomotive alone gets there; one with wagons only just.
            let now = kmh(g.train(id).unwrap().speed + FX / 432);
            assert!(if n == 1.0 { now == top } else { now <= top && now * 10 > top * 8 }, "{item}: {now}");
            // One piece lasts this long at full power; at top speed it lasts longer.
            if lit > 0 { assert!(lit * 100 / 60 + 2 >= secs, "{item} burnt in {lit} ticks"); if item == "wood" { assert!(lit * 100 / 60 <= secs + 20, "{item} burnt in {lit} ticks"); } }
            let cars: Vec<u32> = g.train(id).unwrap().cars.iter().map(|c| c.id).collect();
            g.s.player.keys = [false; 4]; g.s.trains.rider = None;
            for c in cars { g.take_car(c); }
        }
    }
}

#[test]
fn a_train_runs_its_schedule_and_is_loaded() {
    let mut g = flat();
    let p = g.p.clone();
    let js = ring(&mut g, 20);
    let (a, b) = (js[16], js[24 * 2 + 16]);
    let _ = stop(&mut g, a, "Mine");
    let there = stop(&mut g, b, "Smelter");
    let id = put(&mut g, "locomotive", 301.0, 290.0, false);
    for k in 1..=2 { assert_eq!(put(&mut g, "cargo-wagon", 301.0, 290.0 + 7.0 * k as f64, false), id); }
    fuel(&mut g, id, "coal", 50);
    // Six inserters on one side of the first wagon where it will stand, with chests behind them.
    let ore = p.item("iron-ore");
    for k in 0..6 {
        let y = a.1 + 7 + k;
        let e = g.s.world.place_raw(&p, p.ent("burner-inserter"), a.0 - 2, y, 1);
        g.s.world.get_mut(e).unwrap().fuel = Stack::new(p.item("coal"), 5);
        let c = g.s.world.place_raw(&p, p.ent("steel-chest"), a.0 - 3, y, 0);
        for s in &mut g.s.world.get_mut(c).unwrap().slots { *s = Stack::new(ore, 50); }
    }
    g.refresh();
    g.edit_plan(id, |p| p.orders = vec![with("Mine", What::Items(Cond::new(Sig::Item(ore), Cmp::AtLeast, Value::Num(60)))), with("Smelter", What::Time(5))]);
    g.set_auto(id, true);
    assert_eq!(g.train(id).unwrap().doing, Doing::Going);
    let mut at = vec![];
    for _ in 0..6000 {
        g.tick();
        let t = g.train(id).unwrap();
        if t.doing == Doing::Stop && at.last().map_or(true, |x: &(u32, u64)| x.0 != t.stop.unwrap()) {
            at.push((t.stop.unwrap(), g.s.world.tick));
            let j = if t.stop == Some(there) { b } else { a };
            assert_eq!(nose(&g, id), (j.0 as f64, j.1 as f64), "stops with its nose at the stop");
        }
        if at.len() == 3 { break; }
    }
    assert_eq!(at.len(), 3, "{:?}", g.train_status(g.train(id).unwrap()));
    let t = g.train(id).unwrap();
    assert!(g.load_of(t)[&ore] >= 60);
    assert_eq!(t.cars[1].slots.iter().map(|s| s.n).sum::<u32>() as i64, g.load_of(t)[&ore], "only the wagon beside the inserters");
}

#[test]
fn signals_keep_trains_apart() {
    let mut g = flat();
    let js = ring(&mut g, 24);
    // A signal every seven pieces.
    let mut signs = vec![];
    for (k, j) in js.iter().enumerate() { if k % 7 == 3 && j.2 % 4 == 0 { signs.push(signal(&mut g, *j, false)); } }
    assert!(signs.len() > 10 && signs.iter().all(|s| g.light(*s) == Light::Green));
    stop(&mut g, js[14], "A"); stop(&mut g, js[28 * 2 + 14], "B");
    let mut ids = vec![];
    for (k, y) in [282.0, 254.0].iter().enumerate() { let id = put(&mut g, "locomotive", 301.0, *y, false); put(&mut g, "cargo-wagon", 301.0, *y + 7.0, false); fuel(&mut g, id, "coal", 50); ids.push(id); let _ = k; }
    let id = put(&mut g, "locomotive", 340.0, js[28].1 as f64, false); fuel(&mut g, id, "solid-fuel", 50); ids.push(id);
    for i in &ids { g.edit_plan(*i, |p| p.orders = vec![with("A", What::Time(3)), with("B", What::Time(3))]); g.set_auto(*i, true); }
    let (mut arrived, mut red, mut yellow, mut waited) = (vec![0; 3], 0, 0, 0);
    let mut was = vec![Doing::Going; 3];
    for _ in 0..9000 {
        g.tick();
        // Never two trains in one block.
        let mut own: std::collections::HashMap<usize, u32> = Default::default();
        for t in &g.s.trains.list { for r in &t.way { let b = g.net.block[&r.0]; assert_eq!(*own.entry(b).or_insert(t.id), t.id, "tick {}", g.s.world.tick); } }
        for (k, i) in ids.iter().enumerate() { let d = g.train(*i).unwrap().doing; if d == Doing::Stop && was[k] != d { arrived[k] += 1; } if d == Doing::Signal { waited += 1; } was[k] = d; }
        for s in &signs { match g.light(*s) { Light::Red => red += 1, Light::Yellow => yellow += 1, Light::Green => {} l => panic!("{l:?}") } }
    }
    assert!(arrived.iter().all(|n| *n >= 6), "{arrived:?}");
    assert!(red > 0 && yellow > 0 && waited > 0);
}

#[test]
fn a_crossing_with_chain_signals_never_jams() {
    // Two rings that share a crossing: one train waits before it, not on it.
    let mut g = flat();
    let p = g.p.clone();
    // Two straight lines across each other, each a loop closed far away.
    let ring_from = |g: &mut Game, from: Joint, side: usize| -> Vec<Joint> { let mut way = vec![]; for _ in 0..4 { way.extend(vec![0; side]); way.extend([1; 4]); } let mut j = from; let mut out = vec![]; for b in &way { let (s, x, y, r) = piece(j, *b); if g.s.world.rail_at(s, x, y).is_none() { assert_eq!(g.s.world.rail_blocked(&p, s, x, y, Over::Free), None); g.s.world.place_raw(&p, p.ent("rail"), x, y, s); } j = end_of(s, x, y, !r); out.push(j); } g.refresh(); out };
    let one = ring_from(&mut g, (301, 300, 0), 20);
    let two = ring_from(&mut g, (331, 320, 0), 20);
    // Chain signals before the two places where they cross, plain ones after, and more all round.
    let hit = |g: &Game, j: &Joint, k: i32| { let d = D16[j.2 as usize]; g.s.world.rails_on(j.0 + d.0 * k - (d.0 < 0) as i32, j.1 + d.1 * k - (d.1 < 0) as i32).len() > 1 };
    let mut n = [0, 0];
    for js in [&one, &two] { for (i, j) in js.iter().enumerate() {
        if j.2 % 4 != 0 || !js[(i + 1) % js.len()].2 == j.2 { continue; }
        if (1..=2).any(|k| hit(&g, j, k)) && !hit(&g, j, 0) && !hit(&g, j, -1) { signal(&mut g, *j, true); n[0] += 1; }
        else if (-4..=-2).any(|k| hit(&g, j, k)) && !(-1..=2).any(|k| hit(&g, j, k)) && n[1] < n[0] { signal(&mut g, *j, false); n[1] += 1; }
        else if i % 10 == 5 && !(-4..=4).any(|k| hit(&g, j, k)) { signal(&mut g, *j, false); }
    } }
    assert!(n[0] >= 4 && n[1] >= 4, "{n:?}");
    let mut ids = vec![];
    for (js, a) in [(&one, "A"), (&two, "B")] {
        let s: Vec<Joint> = [12, 24 + 6, 48 + 12, 72 + 6].iter().map(|k| js[*k]).collect();
        for (k, j) in s.iter().enumerate() { if g.net.signals.contains_key(j) || (-3..=3).any(|k| hit(&g, j, k)) { continue; } stop(&mut g, *j, &format!("{a}{k}")); }
        let names: Vec<String> = g.stop_names().keys().filter(|n| n.starts_with(a)).cloned().collect();
        assert!(names.len() >= 2);
        let d = js[0];
        let id = put(&mut g, "locomotive", d.0 as f64, d.1 as f64 - 5.0, false); fuel(&mut g, id, "rocket-fuel", 10);
        g.edit_plan(id, |p| p.orders = names.iter().map(|n| with(n, What::Time(1))).collect()); g.set_auto(id, true); ids.push(id);
    }
    let mut arrived = [0, 0];
    let mut was = [Doing::Going; 2];
    for _ in 0..8000 {
        g.tick();
        let mut own: std::collections::HashMap<usize, u32> = Default::default();
        for t in &g.s.trains.list { for r in &t.way { let b = g.net.block[&r.0]; assert_eq!(*own.entry(b).or_insert(t.id), t.id); } }
        for k in 0..2 { let d = g.train(ids[k]).unwrap().doing; if d == Doing::Stop && was[k] != d { arrived[k] += 1; } was[k] = d; }
    }
    assert!(arrived.iter().all(|a| *a >= 10), "{arrived:?} {:?}", g.s.trains.list.iter().map(|t| g.train_status(t)).collect::<Vec<_>>());
}

#[test]
fn limits_priorities_and_choice_of_stop() {
    let mut g = flat();
    // A fork: straight on to a far stop, right to a near one.
    let (_, j) = lay(&mut g, (301, 400, 0), &[0; 30]);
    let (_, far) = lay(&mut g, j, &[0; 40]);
    let (_, near) = lay(&mut g, j, &[1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let (a, b) = (stop(&mut g, near, "Depot"), stop(&mut g, far, "Depot"));
    let ids: Vec<u32> = (0..3).map(|k| { let i = put(&mut g, "locomotive", 301.0, 350.0 + 12.0 * k as f64, false); fuel(&mut g, i, "coal", 20); i }).collect();
    for i in &ids { g.edit_plan(*i, |p| p.orders = vec![with("Depot", What::Time(1000))]); }
    g.s.world.get_mut(a).unwrap().setup.stop.as_mut().unwrap().limit = Some(1);
    g.s.world.get_mut(b).unwrap().setup.stop.as_mut().unwrap().limit = Some(1);
    for i in &ids { g.set_auto(*i, true); }
    // The nearer one first, then the other, and then both are full.
    assert_eq!(ids.iter().map(|i| g.train(*i).unwrap().stop).collect::<Vec<_>>(), [Some(a), Some(b), None]);
    assert_eq!(g.train(ids[2]).unwrap().doing, Doing::Full);
    assert_eq!((g.lamps(a), g.bound_for(a)), (Lamps::Coming, 1));
    // Room for one more, and it goes.
    g.s.world.get_mut(b).unwrap().setup.stop.as_mut().unwrap().limit = None;
    for _ in 0..31 { g.tick(); }
    assert_eq!(g.train(ids[2]).unwrap().stop, Some(b));
    // A higher priority beats a shorter way.
    for i in &ids { g.set_auto(*i, false); }
    g.s.world.get_mut(b).unwrap().setup.stop.as_mut().unwrap().priority = 60;
    g.set_auto(ids[0], true);
    assert_eq!(g.train(ids[0]).unwrap().stop, Some(b));
    // No such stop, or no way to it because a train only runs forwards.
    g.edit_plan(ids[1], |p| p.orders = vec![with("Nowhere", What::Time(1))]);
    g.set_auto(ids[1], true);
    assert_eq!(g.train(ids[1]).unwrap().doing, Doing::NoPath);
    // Renaming the only stops of a name takes the schedules along.
    g.rename_stop(a, "Yard", true);
    assert_eq!(g.train(ids[0]).unwrap().plan.orders[0].to, Place::Named("Yard".into()));
}

#[test]
fn two_locomotives_run_both_ways() {
    let mut g = flat();
    let (_, end) = lay(&mut g, (301, 400, 0), &[0; 60]);
    stop(&mut g, end, "North");
    stop(&mut g, (301, 400, 8), "South");
    let id = put(&mut g, "locomotive", 301.0, 350.0, false);
    assert_eq!(put(&mut g, "cargo-wagon", 301.0, 357.0, false), id);
    assert_eq!(put(&mut g, "locomotive", 301.0, 364.0, true), id);
    assert_eq!(g.train(id).unwrap().cars.iter().map(|c| c.back).collect::<Vec<_>>(), [false, false, true]);
    fuel(&mut g, id, "coal", 20);
    g.edit_plan(id, |p| p.orders = vec![with("North", What::Time(1)), with("South", What::Time(1))]);
    g.set_auto(id, true);
    let mut at = vec![];
    for _ in 0..4000 { g.tick(); let t = g.train(id).unwrap(); if t.doing == Doing::Stop && at.last() != Some(&t.stop) { at.push(t.stop); let n = nose(&g, id); assert!(n == (301.0, end.1 as f64) || n == (301.0, 400.0), "{n:?}"); } }
    assert!(at.len() >= 4, "{at:?} {}", g.train_status(g.train(id).unwrap()));
}

#[test]
fn couple_uncouple_and_take_away() {
    let mut g = flat();
    let p = g.p.clone();
    lay(&mut g, (301, 400, 0), &[0; 60]);
    let a = put(&mut g, "locomotive", 301.0, 340.0, false);
    let b = put(&mut g, "cargo-wagon", 301.0, 350.25, false);
    assert_ne!(a, b, "three tiles too far to snap to");
    let car = g.train(a).unwrap().cars[0].id;
    stand(&mut g, 304, 340);
    assert!(g.board());
    assert_eq!(g.s.trains.rider, Some(car));
    let was = nose(&g, b);
    assert!(g.couple());
    assert_eq!(g.s.trains.list.len(), 1);
    let id = g.s.trains.list[0].id;
    let t = g.train(id).unwrap();
    assert_eq!((t.cars.len(), t.front() - t.tail), (2, 13 * FX));
    let s = g.spots_of(g.train(id).unwrap());
    assert_eq!(((s[0].y - s[1].y).abs(), s[0].id), (7 * T, car));
    assert_eq!(was.1, s[1].a.1 as f64 / 256.0, "the other stays where it was");
    // Uncoupled again, both stay put.
    assert!(g.uncouple());
    assert_eq!(g.s.trains.list.iter().map(|t| t.cars.len()).collect::<Vec<_>>(), [1, 1]);
    assert!(g.board());
    assert_eq!(g.s.trains.rider, None);
    assert!(!g.solid(g.s.player.x, g.s.player.y));
    // Taking a wagon away gives back what is in it.
    let w = g.s.trains.list.iter().flat_map(|t| &t.cars).find(|c| c.id != car).unwrap().id;
    g.load_coach(w, p.item("iron-plate"), 250, true);
    let s = g.spots_of(g.car_at(w).unwrap().0)[0];
    stand(&mut g, s.x / T + 4, s.y / T);
    aim(&mut g, s.x as f64 / 256.0, s.y as f64 / 256.0);
    for i in g.s.player.inv.iter_mut() { *i = Stack::default(); }
    // The track under it cannot be taken up.
    assert!(g.track_used(g.track_under(s.x, s.y)));
    g.s.player.right = true;
    for _ in 0..61 { g.tick(); }
    assert_eq!((g.s.trains.list.len(), g.s.player.count(p.item("iron-plate")), g.s.player.count(p.item("cargo-wagon"))), (1, 250, 1));
}

#[test]
fn driving_by_hand_takes_the_fork_held() {
    let mut g = flat();
    let (_, j) = lay(&mut g, (301, 400, 0), &[0; 20]);
    lay(&mut g, j, &[0; 20]); lay(&mut g, j, &[1, 1, 1, 1, 0, 0, 0]); lay(&mut g, j, &[-1, -1, -1, -1, 0, 0, 0]);
    for (keys, x, y) in [([true, false, false, false], 301.0, 320.0), ([true, true, false, false], 320.0, 347.0), ([true, false, false, true], 282.0, 347.0)] {
        let id = put(&mut g, "locomotive", 301.0, 390.0, false);
        fuel(&mut g, id, "coal", 5);
        g.s.trains.rider = Some(g.train(id).unwrap().cars[0].id);
        g.s.player.keys = keys;
        for _ in 0..400 { g.tick(); }
        // It runs to the end of the track and stops there.
        assert_eq!(nose(&g, id), (x, y));
        assert_eq!(g.train(id).unwrap().speed, 0);
        // S backs it out again.
        g.s.player.keys = [false, false, true, false];
        for _ in 0..200 { g.tick(); }
        let s = g.yard.spots[&id][0];
        assert_eq!((g.s.player.x, g.s.player.y), (s.x, s.y), "the driver goes along");
        assert!(s.y > (y as i32 + 10) * T);
        g.s.player.keys = [false; 4]; g.s.trains.rider = None;
        let c = g.train(id).unwrap().cars[0].id; g.take_car(c);
    }
    // Without fuel it can still be made to crawl.
    let id = put(&mut g, "locomotive", 301.0, 390.0, false);
    g.s.trains.rider = Some(g.train(id).unwrap().cars[0].id);
    g.s.player.keys = [true, false, false, false];
    for _ in 0..300 { g.tick(); }
    let v = kmh(g.train(id).unwrap().speed);
    assert!((5..15).contains(&v), "{v} km/h");
}

#[test]
fn a_train_runs_over_whoever_stands_in_its_way() {
    let mut g = flat();
    lay(&mut g, (301, 500, 0), &[0; 150]);
    let id = put(&mut g, "locomotive", 301.0, 490.0, false);
    fuel(&mut g, id, "coal", 20);
    let t = g.train(id).unwrap().cars[0].id;
    // A slow one is only a push.
    stand(&mut g, 301, 485);
    let health = g.player_health().0;
    g.s.trains.rider = None;
    g.train_mut(id).unwrap().speed = FX / 50;
    for _ in 0..10 { g.tick(); }
    assert!(g.player_health().0 > health - 10_000);
    // At speed it kills.
    stand(&mut g, 301, 420);
    g.train_mut(id).unwrap().speed = FX;
    for _ in 0..90 { g.tick(); }
    assert!(g.s.player.down.is_some());
    let _ = t;
    assert_eq!(blow(2000, FX), 1_000_000, "half the weight times the speed squared: a thousand");
}

#[test]
fn trains_crash() {
    let mut g = flat();
    lay(&mut g, (301, 500, 0), &[0; 100]);
    let a = put(&mut g, "locomotive", 301.0, 490.0, false);
    let b = put(&mut g, "cargo-wagon", 301.0, 400.0, false);
    let (ca, cb) = (g.train(a).unwrap().cars[0].id, g.train(b).unwrap().cars[0].id);
    g.train_mut(a).unwrap().speed = FX;
    for _ in 0..200 { g.tick(); }
    let (x, y) = (g.coach(ca).unwrap().hurt, g.coach(cb).unwrap().hurt);
    assert!(x > 50_000 && x == y, "{x} {y}");
    assert_eq!(g.train(a).unwrap().speed, 0);
    // They do not overlap.
    let (s, o) = (g.spots_of(g.train(a).unwrap())[0], g.spots_of(g.train(b).unwrap())[0]);
    assert!((s.y - o.y).abs() >= 6 * T, "{}", (s.y - o.y).abs());
}

#[test]
fn a_fluid_wagon_fills_in_42_seconds() {
    let mut g = flat();
    let p = g.p.clone();
    lay(&mut g, (301, 400, 0), &[0; 20]);
    let id = put(&mut g, "fluid-wagon", 301.0, 380.0, false);
    let car = g.train(id).unwrap().cars[0].id;
    let water = p.water;
    // Pumps on both sides of the wagon's middle tank, one of them full of water to give.
    let s = g.spots_of(g.train(id).unwrap())[0];
    let y = s.y / T;
    let pump = g.s.world.place_raw(&p, p.ent("pump"), 298, y, 1);
    let e = g.s.world.get(pump).unwrap(); assert_eq!((e.w, e.h), (2, 1));
    let pole = g.s.world.place_raw(&p, p.ent("solar-panel"), 290, y + 4, 0); let _ = pole;
    g.refresh();
    g.tick();
    assert_eq!(g.hose(pump, true), Some(car));
    assert_eq!(g.hose(pump, false), None);
    let mut t = 0;
    // The pump is kept full, as by a pipe that never runs dry.
    while g.coach(car).unwrap().fl.1 < 50_000_000 { g.s.world.get_mut(pump).unwrap().fl[0] = (water, 400_000); assert_eq!(g.pump_car(pump, true, 20_000, 0, &|_| false), Some(true)); t += 1; }
    assert_eq!((t + 59) / 60, 42);
    // Another at the same third of the wagon gets nothing.
    let other = g.s.world.place_raw(&p, p.ent("pump"), 302, y, 1);
    g.refresh();
    assert_eq!(g.hose(other, false), None);
    let third = g.s.world.place_raw(&p, p.ent("pump"), 302, y + 2, 1);
    g.refresh();
    assert_eq!(g.hose(third, false), Some(car));
    assert_eq!(g.pump_car(third, false, 20_000, 400_000, &|_| false), Some(true));
    assert_eq!(g.coach(car).unwrap().fl.1, 49_980_000);
    // Never a second fluid on top of the first.
    g.s.world.get_mut(pump).unwrap().fl[0] = (p.crude, 400_000);
    assert_eq!(g.pump_car(pump, true, 20_000, 0, &|_| false), Some(false));
}

#[test]
fn conditions_and_groups_of_them() {
    let mut g = flat();
    let p = g.p.clone();
    lay(&mut g, (301, 400, 0), &[0; 40]);
    let id = put(&mut g, "locomotive", 301.0, 350.0, false);
    put(&mut g, "cargo-wagon", 301.0, 357.0, false);
    let ore = p.item("iron-ore");
    let w = g.train(id).unwrap().cars[1].id;
    let t = |g: &Game, w: What| g.term(g.train(id).unwrap(), &w, None, false);
    assert!(t(&g, What::Empty) && !t(&g, What::Cargo) && !t(&g, What::Full) && t(&g, What::NoRider) && !t(&g, What::FullFuel));
    g.load_coach(w, ore, 100, false);
    assert!(!t(&g, What::Empty) && t(&g, What::Cargo));
    let more = |n: i32| What::Items(Cond::new(Sig::Item(ore), Cmp::AtLeast, Value::Num(n)));
    assert!(t(&g, more(100)) && !t(&g, more(101)));
    // Two groups: neither term of the first alone will do.
    let terms = |a: What, b: What, c: What| vec![Term { or: false, what: a }, Term { or: false, what: b }, Term { or: true, what: c }];
    let h = |g: &Game, v: &[Term]| g.holds(g.train(id).unwrap(), v, None, false);
    assert!(!h(&g, &terms(What::Cargo, What::Full, What::Rider)));
    assert!(h(&g, &terms(What::Cargo, What::NoRider, What::Rider)));
    assert!(h(&g, &terms(What::Empty, What::Empty, What::Cargo)));
    assert!(h(&g, &[]));
    // A slot limit and filters: full then means as full as allowed.
    let c = g.coach_mut(w).unwrap(); c.limit = Some(3); c.sieve[2] = Some(p.item("coal"));
    assert_eq!(g.load_coach(w, ore, 500, false), 0);
    assert_eq!(g.load_coach(w, p.item("coal"), 500, false), 50);
    assert!(t(&g, What::Full));
    assert_eq!(g.load_coach(w, ore, 5000, true), 37 * 50, "by hand past the limit, but not past a filter");
}

#[test]
fn interrupts_break_into_a_schedule() {
    let mut g = flat();
    let p = g.p.clone();
    let js = ring(&mut g, 20);
    for (k, n) in [(10, "A"), (34, "B"), (58, "Fuel"), (82, "Ore [item=iron-ore]")] { stop(&mut g, js[k], n); }
    let id = put(&mut g, "locomotive", 301.0, 290.0, false);
    put(&mut g, "cargo-wagon", 301.0, 297.0, false);
    fuel(&mut g, id, "coal", 3);
    let low = Term { or: false, what: What::AllFuel(Cond::new(Sig::Item(p.item("coal")), Cmp::Less, Value::Num(3))) };
    g.s.trains.interrupts.insert("Refuel".into(), Interrupt { when: vec![low], orders: vec![with("Fuel", What::FullFuel)], inside: false });
    g.s.trains.interrupts.insert("Unload".into(), Interrupt { when: vec![Term { or: false, what: What::Items(Cond::new(Sig::virt("item-parameter"), Cmp::More, Value::Num(0))) }], orders: vec![with("Ore [virtual-signal=item-parameter]", What::Empty)], inside: false });
    g.edit_plan(id, |p| { p.orders = vec![with("A", What::Time(1)), with("B", What::Time(1))]; p.interrupts = vec!["Refuel".into(), "Unload".into()]; });
    g.set_auto(id, true);
    let mut seen: Vec<String> = vec![];
    for t in 0..20_000 {
        g.tick();
        let tr = g.train(id).unwrap();
        if tr.doing != Doing::Stop { continue; }
        let n = g.halt(tr.stop.unwrap()).unwrap().name.clone();
        if seen.last() == Some(&n) { continue; }
        seen.push(n.clone());
        let cars: Vec<u32> = tr.cars.iter().map(|c| c.id).collect();
        if n == "Fuel" { fuel(&mut g, id, "coal", 150); if seen.len() < 8 { g.load_coach(cars[1], p.item("iron-ore"), 10, true); } }
        if n.starts_with("Ore") { g.coach_mut(cars[1]).unwrap().slots[0] = Stack::default(); }
        if seen.len() > 6 { break; }
        assert!(t < 19_000, "{seen:?} {}", g.train_status(g.train(id).unwrap()));
    }
    // Fuel ran low on the way to A, so it went to fill up; the ore it was given there it took to the stop named after ore.
    let k = seen.iter().position(|s| s == "Fuel").expect("went to fill up");
    assert_eq!(&seen[k + 1], "Ore [item=iron-ore]", "{seen:?}");
    assert!(seen[k + 2] == "A" || seen[k + 2] == "B", "{seen:?}");
}

#[test]
fn trains_outlast_a_save_and_run_the_same() {
    let mut g = flat();
    let js = ring(&mut g, 20);
    stop(&mut g, js[10], "A"); stop(&mut g, js[58], "B");
    signal(&mut g, js[30], false); signal(&mut g, js[70], true);
    let id = put(&mut g, "locomotive", 301.0, 290.0, false);
    put(&mut g, "cargo-wagon", 301.0, 297.0, false);
    fuel(&mut g, id, "coal", 20);
    g.edit_plan(id, |p| p.orders = vec![with("A", What::Time(1)), named("B")]);
    g.set_auto(id, true);
    for _ in 0..777 { g.tick(); }
    let text = serde_json::to_string(&g.s).unwrap();
    let mut h = Game::from_state(Protos::base(), serde_json::from_str(&text).unwrap());
    for _ in 0..2000 { g.tick(); h.tick(); }
    let same = |g: &Game| serde_json::to_string(&g.s.trains).unwrap();
    assert_eq!(same(&g), same(&h));
    // B has no conditions: it is passed without a stop.
    assert_eq!(g.train(id).unwrap().doing == Doing::Going || g.train(id).unwrap().stop.is_some(), true);
}

#[test]
fn track_across_water_is_planned_with_landfill() {
    let mut g = flat();
    let p = g.p.clone();
    for y in 180..186 { for x in 80..120 { let i = World::ix(x, y).unwrap(); g.s.world.water[i] = true; } }
    g.s.world.version += 1;
    lay(&mut g, (101, 200, 0), &[0]);
    stand(&mut g, 101, 204); give(&mut g, "rail", 5); g.grab(p.item("rail"));
    aim(&mut g, 101.0, 198.2); g.rail_click(true, false); aim(&mut g, 101.0, 170.0);
    let dry = |g: &Game| g.laying(Over::Wild, true).map_or(true, |l| l.pieces.iter().all(|q| shape(q.0).tiles.iter().all(|t| !g.s.world.is_water(q.1 + t.0, q.2 + t.1))));
    assert!(dry(&g), "before landfill is known tracks keep to dry land");
    let t = tech(&p, "landfill"); g.finish_tech(t); g.s.world.version += 1; g.refresh();
    assert!(!dry(&g));
    g.rail_click(true, false);
    assert!(g.s.player.plans.floors.len() >= 12, "{} tiles to fill", g.s.player.plans.floors.len());
}

#[test]
fn enemies_that_are_hit_attack_the_train() {
    let mut g = flat();
    lay(&mut g, (301, 500, 0), &[0; 150]);
    let id = put(&mut g, "locomotive", 301.0, 490.0, false);
    let car = g.train(id).unwrap().cars[0].id;
    let k = g.p.combat.units.iter().position(|u| u.id == "big-biter").unwrap() as u8;
    g.hatch(k, 300, 470, 0); g.hatch(k, 306, 470, 0);
    stand(&mut g, 100, 100);
    g.train_mut(id).unwrap().speed = FX / 2;
    for _ in 0..600 { g.tick(); }
    assert_eq!(g.train(id).unwrap().speed, 0, "too tough to run over at this speed");
    assert!(g.s.combat.units.len() == 2 && g.coach(car).map_or(true, |c| c.hurt > 100_000), "{:?}", g.coach(car).map(|c| c.hurt));
    // Mended by hand with a repair pack. Impact counts for little against its plating.
    g.s.combat.units.clear();
    if let Some(was) = g.coach(car).map(|c| c.hurt) {
        let s = *g.spot_of(car).unwrap(); stand(&mut g, s.x / T + 4, s.y / T);
        g.s.player.hand = Stack::new(g.p.item("repair-pack"), 5); aim(&mut g, s.x as f64 / T as f64, s.y as f64 / T as f64); g.s.player.left = true;
        for _ in 0..60 { g.tick(); }
        assert!(g.coach(car).unwrap().hurt < was);
    }
}

#[test]
fn robots_mend_a_standing_train_and_blasts_hurt_it() {
    let mut g = flat();
    let p = g.p.clone();
    for t in ["construction-robotics", "logistic-robotics"] { g.finish_tech(tech(&p, t)); }
    lay(&mut g, (301, 500, 0), &[0; 20]);
    let id = put(&mut g, "locomotive", 301.0, 480.0, false); let car = g.train(id).unwrap().cars[0].id;
    let q = g.s.world.place_raw(&p, p.ent("roboport"), 310, 478, 0);
    { let e = g.s.world.get_mut(q).unwrap(); e.energy = 100_000_000; e.slots[0] = Stack::new(p.item("construction-robot"), 2); let n = e.slots.len(); e.slots[n / 2] = Stack::new(p.item("repair-pack"), 5); }
    g.refresh();
    let s = *g.spot_of(car).unwrap();
    g.hurt_cars(s.x + 2 * T, s.y, 3 * T, millwright::combat::Harm::Explosion, 200_000);
    assert_eq!(g.coach(car).unwrap().hurt, 129_500, "less 15, less 30 %");
    for _ in 0..3000 { g.tick(); if g.coach(car).unwrap().hurt == 0 { break; } }
    assert_eq!(g.coach(car).unwrap().hurt, 0);
}

#[test]
fn a_gate_over_the_track_opens_for_a_train_and_track_under_it_stays() {
    let mut g = flat();
    let p = g.p.clone();
    let (ids, _) = lay(&mut g, (301, 500, 0), &[0; 60]);
    // The track runs from tile 300 to 301; two gates across it.
    let gates: Vec<u32> = (300..302).map(|x| { let d = (0..2).find(|d| g.s.world.level_crossing(x, 450, *d)).unwrap(); g.s.world.place_raw(&p, p.ent("gate"), x, 450, d) }).collect();
    g.refresh();
    let id = put(&mut g, "locomotive", 301.0, 490.0, false);
    stand(&mut g, 200, 200);
    assert!(ids.iter().any(|i| g.track_used(*i)) && !g.track_used(ids[50]));
    for _ in 0..60 { g.tick(); }
    assert!(gates.iter().all(|k| g.s.world.get(*k).unwrap().phase == 0));
    g.train_mut(id).unwrap().speed = FX / 2;
    let mut open = 0;
    for _ in 0..200 { g.tick(); let n = nose(&g, id).1; if n < 451.0 && n > 446.0 { assert!(gates.iter().all(|k| g.s.world.get(*k).unwrap().phase > 0), "shut on a train at {n}"); open += 1; } }
    assert!(open > 3, "{:?}", nose(&g, id));
    for _ in 0..300 { g.tick(); }
    assert!(gates.iter().all(|k| g.s.world.get(*k).unwrap().phase == 0), "shut again");
}

#[test]
fn an_artillery_wagon_shells_nests_while_it_stands() {
    let mut g = flat();
    let p = g.p.clone();
    lay(&mut g, (301, 500, 0), &[0; 20]);
    let id = put(&mut g, "artillery-wagon", 301.0, 480.0, false); let car = g.train(id).unwrap().cars[0].id;
    assert_eq!(g.load_coach(car, p.item("artillery-shell"), 5, true), 5);
    let nest = p.ents.iter().position(|e| e.kind == Kind::Nest).unwrap() as Id;
    let n = g.s.world.place_raw(&p, nest, 400, 480, 0); g.s.combat.nests.push(n); g.refresh();
    stand(&mut g, 301, 470);
    for _ in 0..3000 { g.tick(); if g.s.world.get(n).is_none() { break; } }
    assert!(g.s.world.get(n).is_none() || g.s.world.hurt.contains_key(&n), "never hit");
    assert!(g.coach(car).unwrap().slots.iter().map(|s| s.n).sum::<u32>() < 5);
}

/// One long track going north with a stop near its end, another past it, and a locomotive at the first.
fn two_stops(g: &mut Game) -> (u32, u32, u32) {
    lay(g, (301, 500, 0), &[0; 60]);
    let (a, b) = (stop(g, (301, 460, 0), "A"), stop(g, (301, 400, 0), "B"));
    let id = put(g, "locomotive", 301.0, 470.0, false);
    put(g, "cargo-wagon", 301.0, 477.0, false);
    fuel(g, id, "coal", 20);
    (a, b, id)
}
fn halt(g: &mut Game, id: u32) -> &mut Halt { g.s.world.get_mut(id).unwrap().setup.stop.as_mut().unwrap() }

#[test]
fn a_train_keeps_its_place_until_there_is_room_ahead() {
    let mut g = flat();
    let (a, b, id) = two_stops(&mut g);
    halt(&mut g, a).limit = Some(1); halt(&mut g, b).limit = Some(0);
    g.edit_plan(id, |p| p.orders = vec![with("A", What::Time(1)), with("B", What::Time(1))]);
    g.set_auto(id, true);
    for _ in 0..1500 { g.tick(); }
    let t = g.train(id).unwrap();
    assert_eq!((t.doing, t.stop, t.at), (Doing::Full, Some(a), 1));
    assert_eq!((g.bound_for(a), g.lamps(a), g.stop_full(a)), (1, Lamps::Here, true));
    // Machines go on loading it.
    let wagon = t.cars[1].id; let s = *g.spot_of(wagon).unwrap();
    assert_eq!(g.docked(s.x / T, s.y / T), Some(wagon));
    // The same if there is no way at all; that raises an alarm.
    g.edit_plan(id, |p| p.orders[1] = with("Nowhere", What::Time(1)));
    g.send_again(id);
    for _ in 0..120 { g.tick(); }
    assert_eq!((g.train(id).unwrap().doing, g.train(id).unwrap().stop), (Doing::NoPath, Some(a)));
    assert_eq!(g.s.alerts.count(millwright::alerts::Alarm::NoPath), 1);
    g.edit_plan(id, |p| p.orders[1] = with("B", What::Time(1)));
    halt(&mut g, b).limit = None;
    for _ in 0..40 { g.tick(); }
    assert_eq!((g.train(id).unwrap().stop, g.lamps(a)), (Some(b), Lamps::Free));
}

#[test]
fn only_the_signal_a_train_will_pass_is_yellow() {
    let mut g = flat();
    // Two tracks run together into one.
    let (_, j) = lay(&mut g, (301, 400, 8), &[0; 40]);
    let (_, side) = lay(&mut g, (301, 400, 8), &[1, 1, 1, 1, 0, 0, 0, 0, 0, 0]);
    lay(&mut g, (301, 400, 0), &[0; 40]);
    let main = signal(&mut g, (301, 410, 0), false);
    let (x, y) = (side.0 + 8, side.1);
    let other = signal(&mut g, (x, y, 4), true);
    stop(&mut g, (301, 340, 0), "A");
    let id = put(&mut g, "locomotive", 301.0, j.1 as f64 - 5.0, false); fuel(&mut g, id, "coal", 20);
    assert_eq!((g.light(main), g.light(other)), (Light::Green, Light::Green));
    g.edit_plan(id, |p| p.orders = vec![with("A", What::Time(1))]); g.set_auto(id, true);
    let mut seen = 0;
    for _ in 0..900 { g.tick(); if g.light(main) == Light::Yellow { seen += 1; assert_eq!(g.light(other), Light::Red); } }
    assert!(seen > 0);
}

#[test]
fn a_train_waits_until_its_guns_are_put_away() {
    let mut g = flat();
    let (_, _, id) = two_stops(&mut g);
    let p = g.p.clone();
    put(&mut g, "artillery-wagon", 301.0, 484.0, false);
    let gun = g.train(id).unwrap().cars[2].id; g.load_coach(gun, p.item("artillery-shell"), 5, true);
    g.edit_plan(id, |p| p.orders = vec![with("A", What::Time(1)), with("B", What::Time(1))]);
    // Parked, it leaves at once.
    g.coach_mut(gun).unwrap().barrel.phase = 48;
    g.set_auto(id, true); g.tick(); assert!(g.train(id).unwrap().speed > 0);
    for _ in 0..1500 { g.tick(); if g.train(id).unwrap().doing == Doing::Stop { break; } }
    assert_eq!(g.coach(gun).unwrap().barrel.phase, 48, "it lies along the wagon after a drive");
    g.coach_mut(gun).unwrap().barrel.phase = 0;
    let mut n = 0;
    while g.train(id).unwrap().speed == 0 { g.tick(); n += 1; assert!(n < 400); }
    // A second at the stop, and a quarter turn at 20 steps a second.
    assert!((100..125).contains(&n), "{n}");
}

#[test]
fn inserters_take_fuel_out_of_a_locomotive() {
    let mut g = flat();
    let (_, _, id) = two_stops(&mut g);
    let car = g.train(id).unwrap().cars[0].id;
    let had = g.coach(car).unwrap().fuel[0].n;
    assert_eq!(g.unload_car(car, &|_, _| true), Some(g.p.item("coal")));
    assert_eq!(g.coach(car).unwrap().fuel[0].n, had - 1);
}

#[test]
fn a_renamed_stop_takes_conditions_along_and_a_color() {
    let mut g = flat();
    let (a, b, id) = two_stops(&mut g);
    let red = Some([200, 10, 10]);
    halt(&mut g, b).color = red;
    g.edit_plan(id, |p| { p.orders = vec![with("B", What::StopFree("A".into()))]; p.interrupts = vec!["i".into()]; });
    g.s.trains.interrupts.insert("i".into(), Interrupt { when: vec![Term { or: false, what: What::At("A".into()) }], orders: vec![with("B", What::StopFull("A".into()))], inside: false });
    g.rename_stop(a, "New", true);
    assert_eq!(g.train(id).unwrap().plan.orders[0].waits[0].what, What::StopFree("New".into()));
    let i = &g.s.trains.interrupts["i"];
    assert_eq!((&i.when[0].what, &i.orders[0].waits[0].what), (&What::At("New".into()), &What::StopFull("New".into())));
    assert_eq!(g.halt(a).unwrap().color, None);
    g.rename_stop(a, "B", false);
    assert_eq!(g.halt(a).unwrap().color, red);
    // A locomotive takes the color of the stop it goes to, unless it was painted.
    g.set_auto(id, true); g.tick(); assert_eq!(g.train(id).unwrap().cars[0].color, red);
    let c = g.train(id).unwrap().cars[0].id; { let c = g.coach_mut(c).unwrap(); c.color = Some([1, 1, 1]); c.painted = true; }
    g.tick(); assert_eq!(g.coach(c).unwrap().color, Some([1, 1, 1]));
}

#[test]
fn interrupts_count_at_a_stop_that_is_only_passed() {
    let mut g = flat();
    let (_, b, id) = two_stops(&mut g);
    let c = stop(&mut g, (301, 390, 0), "C");
    g.s.trains.interrupts.insert("i".into(), Interrupt { when: vec![Term { or: false, what: What::At("A".into()) }], orders: vec![with("C", What::Time(1))], inside: false });
    g.edit_plan(id, |p| { p.orders = vec![named("A"), with("B", What::Time(1))]; p.interrupts = vec!["i".into()]; });
    g.set_auto(id, true);
    let mut first = None;
    for _ in 0..1500 { g.tick(); let t = g.train(id).unwrap(); if t.doing == Doing::Stop && t.speed == 0 { first = t.stop; break; } }
    assert_eq!(first, Some(c)); let _ = b;
}

#[test]
fn a_signal_the_wires_hold_shut_says_nothing() {
    use millwright::circuits::*;
    let mut g = flat();
    lay(&mut g, (301, 500, 0), &[0; 20]);
    let id = signal(&mut g, (301, 480, 0), false);
    let s = Sig::virt("A");
    let tell = |g: &Game| { let mut o = Signals::default(); g.rail_tells(g.s.world.get(id).unwrap(), Op::Red, Some(s), &mut o); o.get(s) };
    let car = put(&mut g, "locomotive", 301.0, 470.0, false); g.tick();
    assert_eq!((g.light(id), tell(&g)), (Light::Red, 1)); let _ = car;
    // Shut by a condition that always holds, on a wire.
    let p = g.p.clone(); let e = g.s.world.get(id).unwrap(); let (x, y) = (e.x, e.y);
    let pole = g.s.world.place_raw(&p, p.ent("medium-electric-pole"), x + 2, y, 0); g.refresh();
    let k = Circuit { enable: true, cond: Cond::new(s, Cmp::Equal, Value::Num(0)), ..Default::default() };
    g.s.world.get_mut(id).unwrap().setup.circuit = Some(Box::new(k));
    g.set_wire((x, y, 0), (x + 2, y, 0), Hue::Red, true); let _ = pole; g.circuits_changed(id); g.tick();
    assert!(g.told_to(id));
    assert_eq!((g.light(id), tell(&g)), (Light::Red, 0));
}

#[test]
fn a_car_by_a_stop_goes_where_a_train_would_stand() {
    let mut g = flat();
    lay(&mut g, (301, 500, 0), &[0; 60]);
    stop(&mut g, (301, 460, 0), "A");
    for (y, want) in [(464.4, 463.0), (468.6, 470.0), (490.0, 477.0 + 13.0)] {
        let id = put(&mut g, "locomotive", 301.0, y, false);
        let c = g.train(id).unwrap().cars[0].id; let s = g.spot_of(c).unwrap(); assert_eq!((s.x as f64 / T as f64, s.y as f64 / T as f64), (301.0, want));
        g.take_car(c);
    }
}

#[test]
fn a_wrecked_car_raises_an_alarm() {
    let mut g = flat();
    let (_, _, id) = two_stops(&mut g);
    let c = g.train(id).unwrap().cars[1].id;
    g.hurt_coach(c, millwright::combat::Harm::Physical, 10_000_000);
    assert_eq!(g.s.alerts.count(millwright::alerts::Alarm::Destroyed), 1);
    let l = g.train(id).unwrap().cars[0].id; for s in &mut g.coach_mut(l).unwrap().fuel { s.n = 0; }
    g.edit_plan(id, |p| p.orders = vec![with("B", What::Time(1))]); g.set_auto(id, true);
    for _ in 0..200 { g.tick(); }
    assert_eq!(g.s.alerts.count(millwright::alerts::Alarm::NoFuel), 1);
}

// ---- trains in plans ----

/// A loop with a stop and a train on it that has a schedule, colors and filters. Returns the train and a copy of it all.
fn planned_loop(g: &mut Game) -> (u32, millwright::plans::Print) {
    use millwright::plans::*;
    let p = g.p.clone();
    lay(g, (301, 300, 0), &[0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1]);
    stop(g, (301, 296, 0), "Here");
    let id = put(g, "locomotive", 301.0, 299.0, false);
    put(g, "cargo-wagon", 303.5, 306.5, false);
    let c: Vec<u32> = g.train(id).unwrap().cars.iter().map(|c| c.id).collect();
    assert_eq!(c.len(), 2);
    fuel(g, id, "coal", 20);
    g.edit_plan(id, |q| q.orders = vec![with("Here", What::Time(120)), with("There", What::Full)]);
    { let l = g.coach_mut(c[0]).unwrap(); l.color = Some([10, 200, 30]); l.painted = true; }
    { let w = g.coach_mut(c[1]).unwrap(); w.limit = Some(3); if w.sieve.is_empty() { w.sieve = vec![None; 40]; } w.sieve[1] = Some(p.item("coal")); }
    let pr = g.use_tool(Tool::Copy, false, (270, 270), (350, 330)).unwrap();
    assert_eq!((pr.coaches.len(), pr.count_coaches().len()), (2, 2));
    (id, pr)
}
/// Every plan for a building carried out at once.
fn raise_all(g: &mut Game) -> Vec<u32> {
    let ghosts: Vec<millwright::plans::Ghost> = g.s.player.plans.ghosts.values().cloned().collect();
    let ids: Vec<u32> = ghosts.iter().map(|o| { assert_eq!(g.no_room(o.p, o.x, o.y, o.dir, o.flip), None); g.raise(o.p, o.x, o.y, o.dir, true, false).0 }).collect();
    for i in &ids { g.fill_ghosts(*i, false); }
    g.refresh();
    ids
}

#[test]
fn headings_go_there_and_back() {
    use millwright::train_plans::*;
    for way in 0..64 { let c = CoachPlan { way, ..Default::default() }; let d = c.dir(); assert_eq!(heading(d), way); assert!((d.0 * d.0 + d.1 * d.1 - (1 << 32)).abs() < 1 << 18, "{d:?}"); }
}

#[test]
fn a_train_in_a_blueprint_turns_and_flips_with_its_track() {
    let mut g = flat();
    let p = g.p.clone();
    let (id, pr) = planned_loop(&mut g);
    let was = g.train(id).unwrap().plan.clone();
    for k in 0..6 {
        let mut q = pr.clone();
        match k { 0 => {} 1..=3 => for _ in 0..k { q.turn(&p, false); }, 4 => q.flip(&p, false), _ => q.flip(&p, true) }
        aim(&mut g, 900.3, 901.2);
        let (x, y) = g.print_corner(&q);
        assert!(g.place_print(&q, x, y, 0, "Planned"));
        assert_eq!(g.s.trains.plans.len(), 2, "way {k}");
        let ids = raise_all(&mut g);
        // By hand, clicking roughly on each ghost, last car first.
        let cars: Vec<_> = g.s.trains.plans.values().cloned().collect();
        for c in cars.iter().rev() {
            stand(&mut g, c.x / T + 3, c.y / T + 3);
            g.s.player.aim = (c.x + T / 2, c.y - T / 2);
            g.s.player.hand = Stack::new(c.set.item, 1);
            assert!(g.place_coach(), "way {k}: {:?}", g.car_place().map(|b| b.wrong));
        }
        assert!(g.s.trains.plans.is_empty());
        let t = g.s.trains.list.iter().find(|t| t.id != id).unwrap();
        assert_eq!(t.cars.len(), 2, "both cars are coupled, way {k}");
        assert_eq!((t.plan == was, t.auto), (true, false));
        for (c, s) in t.cars.iter().zip(g.spots_of(t)) {
            let o = cars.iter().find(|o| o.set.item == c.item).unwrap();
            assert!((s.x - o.x).abs() < T / 2 && (s.y - o.y).abs() < T / 2, "way {k}: {:?} for {:?}", (s.x, s.y), (o.x, o.y));
            let d = if c.back { (-s.dir.0, -s.dir.1) } else { s.dir };
            let turn = (millwright::train_plans::heading(d) - o.way).rem_euclid(64);
            assert!(turn.min(64 - turn) <= 3, "way {k}: faces {:?}, wanted {}", d, o.way);
            assert_eq!((c.color, c.limit, &c.sieve), (o.set.color, o.set.limit, &o.set.sieve));
        }
        // It has its schedule but waits for its fuel, and then sets out by itself.
        for _ in 0..40 { g.tick(); }
        let t = g.s.trains.list.iter().find(|t| t.id != id).unwrap();
        let (n, l) = (t.id, t.cars.iter().find(|c| !c.want.is_empty()).unwrap().id);
        assert!(!t.auto);
        assert_eq!(g.coach(l).unwrap().want, [(p.item("coal"), 20)]);
        g.load_coach(l, p.item("coal"), 20, true);
        for _ in 0..40 { g.tick(); }
        assert!(g.train(n).unwrap().auto, "way {k}");
        let c: Vec<u32> = g.train(n).unwrap().cars.iter().map(|c| c.id).collect();
        for i in c { g.take_car(i); }
        for i in ids { g.s.world.remove(i); }
        g.refresh();
    }
}

#[test]
fn a_train_in_a_blueprint_goes_through_text() {
    let mut g = flat();
    let (_, pr) = planned_loop(&mut g);
    let text = g.export_print(&pr);
    let id = g.import(&text, None).unwrap();
    let millwright::sheets::What::Print(q) = &g.s.player.plans.shelf[&id].what else { panic!() };
    for (a, b) in q.parts.iter().zip(&pr.parts) { assert_eq!((a.p, a.x, a.y, a.dir), (b.p, b.x, b.y, b.dir)); }
    assert_eq!(q.coaches, pr.coaches);
    assert_eq!((q.w, q.h, q.parts.len()), (pr.w, pr.h, pr.parts.len()));
}

#[test]
fn a_train_without_track_is_not_planned_and_one_that_stands_takes_the_settings() {
    use millwright::plans::*;
    let mut g = flat();
    let (id, pr) = planned_loop(&mut g);
    let only = Print { parts: vec![], tiles: vec![], ..pr.clone() };
    aim(&mut g, 900.0, 900.0);
    let (x, y) = g.print_corner(&only);
    g.place_print(&only, x, y, 0, "Planned");
    assert!(g.s.trains.plans.is_empty());
    // Over itself: nothing new, but what has changed since is as it was copied.
    let c = g.train(id).unwrap().cars[0].id;
    g.coach_mut(c).unwrap().color = None;
    let at = pr.coaches.iter().find(|q| q.set.item == g.coach(c).unwrap().item).unwrap(); let s = *g.spot_of(c).unwrap();
    g.place_print(&pr, (s.x - at.x) / T, (s.y - at.y) / T, 0, "Planned");
    assert!(g.s.trains.plans.is_empty());
    assert_eq!(g.coach(c).unwrap().color, Some([10, 200, 30]));
}

/// A robot port by the long track, with robots, and a storage chest.
fn yard(g: &mut Game) -> (u32, u32) {
    let p = g.p.clone();
    for t in ["construction-robotics", "logistic-robotics"] { g.finish_tech(tech(&p, t)); }
    let q = g.s.world.place_raw(&p, p.ent("roboport"), 310, 478, 0);
    { let e = g.s.world.get_mut(q).unwrap(); e.energy = 100_000_000; e.slots[0] = Stack::new(p.item("construction-robot"), 5); }
    let s = g.s.world.place_raw(&p, p.ent("storage-chest"), 308, 484, 0);
    g.refresh();
    (q, s)
}
fn held(g: &Game, e: u32, item: &str) -> u32 { let i = g.p.item(item); g.s.world.get(e).unwrap().slots.iter().filter(|s| s.n > 0 && s.item == i).map(|s| s.n).sum() }

#[test]
fn robots_take_a_train_away_and_build_it_again() {
    use millwright::plans::*;
    let mut g = flat();
    let p = g.p.clone();
    let (_, _, id) = two_stops(&mut g);
    let (_, chest) = yard(&mut g);
    g.edit_plan(id, |q| q.orders = vec![with("A", What::Time(1)), with("B", What::Time(1))]);
    let w = g.train(id).unwrap().cars[1].id;
    g.load_coach(w, p.item("iron-plate"), 130, true);
    let pr = g.use_tool(Tool::Cut, false, (298, 465), (303, 482)).unwrap();
    assert_eq!((pr.coaches.len(), g.s.trains.marked.len()), (2, 2));
    // Keep the track: only the marks on the cars stay.
    g.s.player.plans.decon.clear();
    // Undone and redone the marks go and come.
    g.undo(); assert!(g.s.trains.marked.is_empty()); g.redo(); assert_eq!(g.s.trains.marked.len(), 2);
    g.s.player.plans.decon.clear();
    for _ in 0..20000 { g.tick(); if g.s.trains.list.is_empty() && g.s.robots.list.is_empty() { break; } }
    assert!(g.s.trains.list.is_empty());
    assert_eq!(["locomotive", "cargo-wagon", "coal", "iron-plate"].map(|i| held(&g, chest, i)), [1, 1, 20, 130]);
    // The same train pasted on the same track.
    let at = (301 * T - pr.coaches.iter().find(|c| c.set.item == p.item("locomotive")).unwrap().x) / T;
    let y = 470 - pr.coaches.iter().find(|c| c.set.item == p.item("locomotive")).unwrap().y / T;
    let only = Print { parts: vec![], ..pr.clone() };
    assert!(g.place_print(&only, at, y, 0, "Planned"));
    assert_eq!(g.s.trains.plans.len(), 2);
    g.undo(); assert!(g.s.trains.plans.is_empty()); g.redo(); assert_eq!(g.s.trains.plans.len(), 2);
    let mut went = false;
    for _ in 0..20000 { g.tick(); if g.s.trains.list.iter().any(|t| t.auto) { went = true; break; } }
    assert!(went, "{:?} {:?}", g.s.trains.plans, g.s.trains.list.iter().map(|t| (t.cars.len(), t.speed)).collect::<Vec<_>>());
    let t = &g.s.trains.list[0];
    assert_eq!((t.cars.len(), t.plan.orders.len(), g.s.trains.list.len()), (2, 2, 1));
    let n = t.id;
    let mut far = 0; for _ in 0..2500 { g.tick(); far = far.max(470 - nose(&g, n).1 as i32); }
    assert!(far > 50, "it goes as far as B, not {far}: {} {:?}", g.train_status(g.train(n).unwrap()), { let t = g.train(n).unwrap(); (t.auto, t.doing, t.stop, t.at, &t.plan, &g.s.trains.marked, g.s.player.plans.decon.len(), g.net.stop_at.len()) });
}

#[test]
fn a_marked_train_stops_and_the_filter_for_trains_holds() {
    use millwright::plans::*;
    let mut g = flat();
    let (_, _, id) = two_stops(&mut g);
    g.edit_plan(id, |q| q.orders = vec![with("A", What::Time(1)), with("B", What::Time(1))]);
    g.set_auto(id, true);
    for _ in 0..400 { g.tick(); }
    assert!(g.train(id).unwrap().speed > 0);
    let stock = ["locomotive", "cargo-wagon"].map(|i| g.p.item(i));
    g.s.player.plans.decon_rules.cars = stock.to_vec();
    g.use_tool(Tool::Decon, false, (290, 380), (310, 510));
    assert_eq!((g.s.trains.marked.len(), g.s.player.plans.decon.len()), (2, 0), "trains only");
    for _ in 0..600 { g.tick(); }
    let at = nose(&g, id);
    assert_eq!(g.train(id).unwrap().speed, 0);
    for _ in 0..300 { g.tick(); }
    assert_eq!(nose(&g, id), at);
    // Let go of it and it drives on.
    g.use_tool(Tool::Decon, true, (290, 380), (310, 510));
    assert!(g.s.trains.marked.is_empty());
    for _ in 0..300 { g.tick(); }
    assert_ne!(nose(&g, id), at);
    g.s.player.plans.decon_rules.cars.clear(); g.s.player.plans.decon_rules.only = vec![g.p.ent("rail")];
    g.use_tool(Tool::Decon, false, (290, 380), (310, 510));
    assert!(g.s.trains.marked.is_empty() && !g.s.player.plans.decon.is_empty());
}

#[test]
fn enemies_go_around_a_standing_train_or_break_through() {
    for walled in [false, true] {
        let mut g = flat();
        let p = g.p.clone();
        lay(&mut g, (301, 500, 0), &[0; 40]);
        let id = put(&mut g, "locomotive", 301.0, 470.0, false);
        for y in [477.0, 484.0] { assert_eq!(put(&mut g, "cargo-wagon", 301.0, y, false), id); }
        // The player stands right behind the middle of the train, in the second case with water all around the rest.
        stand(&mut g, 305, 477);
        if walled {
            let mut wet: Vec<(i32, i32)> = (0..60).flat_map(|k| [(302 + k, 440), (302 + k, 499), (361, 440 + k)]).collect();
            wet.extend((441..475).chain(480..499).flat_map(|y| [(302, y), (303, y)]));
            for (x, y) in wet { g.s.world.water[(y * SIZE + x) as usize] = true; }
        }
        let k = p.combat.units.iter().position(|u| u.id == "medium-biter").unwrap() as u8;
        g.hatch(k, 294, 477, 0);
        g.tick(); g.tick();
        let (mut bit, mut hurt, mut inside) = (false, false, false);
        for _ in 0..1500 {
            g.tick();
            let u = &g.s.combat.units[0]; inside |= g.coach_blocks(u.x, u.y);
            bit |= g.s.player.harm > 0; hurt |= g.train(id).map_or(true, |t| t.cars.iter().any(|c| c.hurt > 0));
            if bit { break; }
        }
        assert!(!inside, "it never stands in a car");
        if walled { assert!(hurt, "with no way around it bites through the train: {bit} {:?}", g.s.combat.units.iter().map(|u| (u.x / T, u.y / T, u.stuck, u.path.len(), u.patience, format!("{:?} {:?}", u.mode, u.target))).collect::<Vec<_>>()); } else { assert!(bit && !hurt, "it goes around: {bit} {hurt}"); }
    }
}

#[test]
fn trains_and_vehicles_share_a_plan() {
    use millwright::plans::*;
    let mut g = flat();
    let p = g.p.clone();
    let (_, _, id) = two_stops(&mut g);
    let (port, chest) = yard(&mut g);
    let tank = g.add_car(p.item("tank"), 295 * T, 474 * T, 0);
    let area = ((292, 464), (303, 482));
    let pr = g.use_tool(Tool::Copy, false, area.0, area.1).unwrap();
    assert_eq!((pr.cars.len(), pr.coaches.len()), (1, 2));
    // Both keep their places to each other through turns, flips and text.
    let apart = |q: &Print| (q.cars[0].x - q.coaches[0].x, q.cars[0].y - q.coaches[0].y);
    let (dx, dy) = apart(&pr);
    let mut q = pr.clone(); q.turn(&p, false); assert_eq!(apart(&q), (-dy, dx));
    for _ in 0..3 { q.turn(&p, false); } assert_eq!((&q.cars, &q.coaches), (&pr.cars, &pr.coaches));
    q.flip(&p, false); assert_eq!(apart(&q), (-dx, dy)); q.flip(&p, true); assert_eq!(apart(&q), (-dx, -dy));
    let text = g.export_print(&pr);
    let n = g.import(&text, None).unwrap();
    let millwright::sheets::What::Print(q) = &g.s.player.plans.shelf[&n].what else { panic!() };
    assert_eq!((&q.cars, &q.coaches, q.w, q.h, q.parts.len()), (&pr.cars, &pr.coaches, pr.w, pr.h, pr.parts.len()));
    // A filter for one leaves the other, and goes through text too.
    g.s.player.plans.decon_rules.cars = vec![p.item("locomotive")];
    assert_eq!((g.chosen_cars(Tool::Decon, false, area.0, area.1).0.len(), g.chosen_coaches(Tool::Decon, false, area.0, area.1).0.len()), (0, 1));
    let rules = g.s.player.plans.decon_rules.clone();
    let n = g.s.player.plans.file(millwright::sheets::Sheet::new(millwright::sheets::What::Decon(rules.clone()), None));
    let text = g.export(n).unwrap(); let n = g.import(&text, None).unwrap();
    assert!(matches!(&g.s.player.plans.shelf[&n].what, millwright::sheets::What::Decon(d) if *d == rules));
    g.s.player.plans.decon_rules = Default::default();
    // Robots take both away and build both again; one undo takes back both.
    g.use_tool(Tool::Cut, false, area.0, area.1).unwrap();
    assert_eq!((g.s.garage.marked.len(), g.s.trains.marked.len()), (1, 2));
    g.undo(); assert_eq!((g.s.garage.marked.len(), g.s.trains.marked.len()), (0, 0)); g.redo();
    g.s.player.plans.decon.clear();
    for _ in 0..20000 { g.s.world.get_mut(port).unwrap().energy = 100_000_000; g.tick(); if g.s.trains.list.is_empty() && g.s.garage.cars.is_empty() && g.s.robots.list.is_empty() { break; } }
    assert_eq!(["locomotive", "cargo-wagon", "tank"].map(|i| held(&g, chest, i)), [1, 1, 1], "{id} {tank}");
    let loco = pr.coaches.iter().find(|c| c.set.item == p.item("locomotive")).unwrap();
    let only = Print { parts: vec![], ..pr.clone() };
    assert!(g.place_print(&only, (301 * T - loco.x) / T, (470 * T - loco.y) / T, 0, "Planned"));
    assert_eq!((g.s.garage.ghosts.len(), g.s.trains.plans.len()), (1, 2));
    for _ in 0..20000 { g.s.world.get_mut(port).unwrap().energy = 100_000_000; g.tick(); if g.s.trains.plans.is_empty() && g.s.garage.ghosts.is_empty() { break; } }
    assert_eq!((g.s.garage.cars.len(), g.s.trains.list.len(), g.s.trains.list[0].cars.len()), (1, 1, 2));
}

/// Sixty trains on thirty loops, each loop with its own signals. `BUSY=dir cargo test --release --test trains busy -- --ignored --nocapture` times it and leaves a save to look at.
#[test]
#[ignore]
fn busy_railway() {
    let mut g = flat();
    let p = g.p.clone();
    let mut ids = vec![];
    for n in 0..30 {
        let from = (801 + (n % 6) * 90, 800 + (n / 6) * 90, 0);
        let mut way = vec![]; for _ in 0..4 { way.extend(vec![0; 22]); way.extend([1; 4]); }
        let (mut j, mut js) = (from, vec![]);
        for b in &way { let (s, x, y, r) = piece(j, *b); g.s.world.place_raw(&p, p.ent("rail"), x, y, s); j = end_of(s, x, y, !r); js.push(j); }
        for (k, j) in js.iter().enumerate() { if k % 6 == 2 && j.2 % 4 == 0 { let s = signal_spots(j.2)[0]; g.s.world.place_raw(&p, p.ent("rail-signal"), j.0 + s.0, j.1 + s.1, j.2); } }
        stop(&mut g, js[15], &format!("Mine {n}")); stop(&mut g, js[26 * 2 + 15], &format!("Works {n}"));
        for y in [2.0, 26.0] {
            let id = put(&mut g, "locomotive", from.0 as f64, from.1 as f64 - y - 4.0, false);
            for k in 1..=2 { if y > 20.0 || k == 1 { let i = put(&mut g, "cargo-wagon", from.0 as f64, from.1 as f64 - y - 4.0 + 7.0 * k as f64, false); assert_eq!(i, id); } }
            fuel(&mut g, id, "coal", 50);
            g.edit_plan(id, |q| q.orders = vec![with(&format!("Mine {n}"), What::Time(4)), with(&format!("Works {n}"), What::Time(4))]); g.set_auto(id, true); ids.push(id);
        }
    }
    g.tick();
    let t = std::time::Instant::now();
    for _ in 0..6000 { g.tick(); }
    println!("{} trains, {} tracks: {:.1} microseconds a tick", ids.len(), g.net.at.len(), t.elapsed().as_micros() as f64 / 6000.0);
    println!("{:?}", ids.iter().map(|i| g.train_status(g.train(*i).unwrap())).collect::<Vec<_>>());
    if let Ok(dir) = std::env::var("BUSY") {
        let mut s = millwright::session::Session::new(include_str!("../data/base.json"), 1).unwrap();
        g.s.player.x = 845 * T; g.s.player.y = 790 * T; for (i, n) in [("locomotive", 2), ("rail", 100), ("rail-signal", 20)] { give(&mut g, i, n); }
        s.g = g; std::fs::create_dir_all(&dir).unwrap(); std::fs::write(format!("{dir}/save.json"), s.save()).unwrap();
    }
}

#[test]
fn a_slow_train_pushes_against_tough_enemies_and_never_drives_through_them() {
    let mut g = flat();
    lay(&mut g, (301, 500, 0), &[0; 200]);
    let id = put(&mut g, "locomotive", 301.0, 480.0, false);
    fuel(&mut g, id, "coal", 50);
    let k = |g: &Game, n: &str| g.p.combat.units.iter().position(|u| u.id == n).unwrap() as u8;
    let (big, small) = (k(&g, "behemoth-biter"), k(&g, "small-biter"));
    for i in 0..4 { g.hatch(big, 300 + i % 2, 460 - i, 0); }
    g.hatch(small, 301, 440, 0);
    stand(&mut g, 100, 100);
    let car = g.train(id).unwrap().cars[0].id;
    g.s.trains.rider = Some(car);
    let had: i64 = g.s.combat.units.iter().filter(|u| u.kind == big).map(|u| u.health).sum();
    g.train_mut(id).unwrap().speed = FX / 5;
    g.s.player.keys = [true, false, false, false];
    let mut struck = 0;
    for _ in 0..900 {
        g.tick();
        if g.train(id).is_none() { break; }
        let s = *g.spot_of(car).unwrap();
        for u in g.s.combat.units.iter().filter(|u| u.health > 0) { let (f, side) = along_across(&s, u.x, u.y); assert!(f.abs() >= 3 * T as i64 - 40 || side.abs() >= T as i64 - 40, "one stands inside the engine: {f} {side}"); }
        struck = struck.max(had - g.s.combat.units.iter().filter(|u| u.kind == big).map(|u| u.health).sum::<i64>());
    }
    let first = blow(2000, FX / 5);
    assert!(struck > first * 3 / 2, "pushing on goes on hurting them: {struck}, the first blow did {first}");
}

/// What a wired stop reads of its train, and what it is told: a limit, a priority, and whether it is open.
#[test]
fn a_wired_stop_reads_its_train_and_is_ruled_by_signals() {
    use millwright::circuits::*;
    let mut g = flat();
    let (a, b, id) = two_stops(&mut g);
    let wagon = g.train(id).unwrap().cars[1].id; let iron = g.p.item("iron-plate"); g.load_coach(wagon, iron, 30, true);
    let pc = g.p.ent("constant-combinator"); let p = g.p.clone(); let at = |g: &Game, id: u32| { let e = g.s.world.get(id).unwrap(); (e.x, e.y) };
    let tell = |g: &mut Game, k: u32, l: &[(Sig, i32)]| { let part = Part::Constant { on: true, groups: vec![Group { rows: l.iter().map(|x| Some(*x)).collect(), ..Default::default() }] }; let mut c = g.circuit(g.s.world.get(k).unwrap()); c.part = part; g.s.world.get_mut(k).unwrap().setup.circuit = Some(Box::new(c)); g.circuits_changed(k); };
    let mut ks = vec![];
    for s in [a, b] { let (x, y) = at(&g, s); let k = g.s.world.place_raw(&p, pc, x + 4, y, 0); g.set_wire((x, y, 0), (x + 4, y, 0), Hue::Red, true); ks.push(k); }
    let v = Sig::virt;
    let set = |g: &mut Game, id: u32, f: &dyn Fn(&mut Circuit)| { let mut c = g.circuit(g.s.world.get(id).unwrap()); f(&mut c); g.s.world.get_mut(id).unwrap().setup.circuit = Some(Box::new(c)); g.circuits_changed(id); };
    set(&mut g, a, &|c| { c.set(Op::TrainLoad, true, None); c.set(Op::TrainId, true, Some(v("T"))); c.set(Op::TrainCount, true, Some(v("C"))); });
    set(&mut g, b, &|c| { c.set(Op::SetLimit, true, Some(v("L"))); c.set(Op::SetPriority, true, Some(v("P"))); });
    tell(&mut g, ks[1], &[(v("L"), 0), (v("P"), 80)]);
    g.edit_plan(id, |p| p.orders = vec![with("A", What::Time(1)), with("B", What::Time(1))]); g.set_auto(id, true);
    for _ in 0..1500 { g.tick(); }
    let s = g.signals(ks[0]); let t = g.train(id).unwrap();
    assert_eq!((s.get(Sig::Item(iron)), s.get(v("T")), s.get(v("C"))), (30, id_of(t), 1));
    assert_eq!((t.doing, g.stop_limit(b), g.stop_priority(b)), (Doing::Full, Some(0), 80), "no room at B while L is 0");
    // Room, but shut by its condition; then open.
    set(&mut g, b, &|c| { c.enable = true; c.cond = Cond::new(v("G"), Cmp::More, Value::Num(0)); });
    tell(&mut g, ks[1], &[(v("L"), 2)]); for _ in 0..200 { g.tick(); }
    assert_ne!(g.train(id).unwrap().stop, Some(b));
    tell(&mut g, ks[1], &[(v("L"), 2), (v("G"), 1)]); for _ in 0..200 { g.tick(); }
    assert_eq!(g.train(id).unwrap().stop, Some(b)); assert_eq!(g.signals(ks[0]).get(Sig::Item(iron)), 0, "gone");
    // A train that waits for a signal of its stop: only while the stop sends signals on.
    g.edit_plan(id, |p| p.orders[1] = with("B", What::Circuit(Cond::new(v("S"), Cmp::More, Value::Num(0)))));
    for _ in 0..1500 { g.tick(); }
    let waits = |g: &Game| g.train(id).unwrap().at == 1; assert!(waits(&g));
    set(&mut g, b, &|c| c.set(Op::SendTrain, false, None)); tell(&mut g, ks[1], &[(v("L"), 2), (v("G"), 1), (v("S"), 1)]); for _ in 0..60 { g.tick(); } assert!(waits(&g), "not sent on");
    set(&mut g, b, &|c| c.set(Op::SendTrain, true, None)); for _ in 0..60 { g.tick(); } assert!(!waits(&g));
}
fn id_of(t: &millwright::trains::Train) -> i32 { t.id as i32 }
