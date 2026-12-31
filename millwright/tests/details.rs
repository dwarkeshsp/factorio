//! Small rules of machines, belts, inserters, power, radar and rockets that the real game's wiki states.
use millwright::{belts, proto::*, sim::*, world::*};

fn flat() -> Game {
    let mut g = Game::new(Protos::base(), 1);
    let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version;
    g.s.world.ents = vec![None]; g.s.world.built.clear(); g.s.world.free.clear(); g.s.world.grid = vec![0; n]; g.s.world.water = vec![false; n]; g.s.world.ore = vec![Ore::default(); n]; g.s.world.version = v + 1;
    g.s.terrain.fish = Some(vec![]);
    for t in 0..g.p.techs.len() { if g.p.techs[t].grow.is_none() { g.finish_tech(t); } }
    g.s.research.drill_productivity_pct = 0;
    g
}
fn put(g: &mut Game, e: &str, x: i32, y: i32, dir: u8) -> u32 {
    let p = g.p.clone();
    let id = g.s.world.place_raw(&p, p.ent(e), x, y, dir);
    if p.ents[p.ent(e) as usize].kind == Kind::Pole { g.s.world.wire_up(&p, id); }
    id
}
fn give(g: &mut Game, id: u32, item: &str, n: u32) -> u32 { let i = g.p.item(item); g.insert(id, i, n, true) }
fn run(g: &mut Game, ticks: u32) { for _ in 0..ticks { g.tick(); } }
fn n(g: &Game, id: u32, item: &str) -> u32 { let i = g.p.item(item); let e = g.s.world.get(id).unwrap(); e.slots.iter().chain(&e.out).filter(|s| s.n > 0 && s.item == i).map(|s| s.n).sum() }
fn lane(g: &Game, id: u32, t: usize, l: usize) -> usize { g.s.world.get(id).unwrap().tracks[t].lanes[l].len() }
/// Power from a store that never runs down while a test lasts.
fn cell(g: &mut Game, x: i32, y: i32) -> u32 { let a = put(g, "accumulator", x, y, 0); g.s.world.get_mut(a).unwrap().energy = 5_000_000; a }

#[test]
fn what_a_recipe_gives_back_is_not_multiplied() {
    let mut g = flat();
    let c = put(&mut g, "centrifuge", 100, 100, 0);
    let r = g.p.recipes.iter().position(|r| r.id == "kovarex-enrichment-process").unwrap();
    g.set_recipe(c, Some(r));
    put(&mut g, "substation", 104, 100, 0);
    for k in 0..12 { cell(&mut g, 106 + 2 * (k % 4), 96 + 2 * (k / 4)); }
    give(&mut g, c, "uranium-235", 40); give(&mut g, c, "uranium-238", 5);
    // On the verge of a free craft: it brings one more of the 235 that was won, and none of the 238, of which more went in than came out.
    let e = g.s.world.get_mut(c).unwrap(); e.bonus = 9_990;
    let m = g.p.item("productivity-module"); e.mods[0] = Stack::new(m, 1);
    run(&mut g, 6000);
    assert_eq!((n(&g, c, "uranium-235"), n(&g, c, "uranium-238")), (42, 2));
}

#[test]
fn fuel_is_handed_down_a_row_of_boilers() {
    let mut g = flat();
    // Boilers three wide, with an inserter between them.
    let (a, b) = (put(&mut g, "boiler", 100, 100, 0), put(&mut g, "boiler", 104, 100, 0));
    let i = put(&mut g, "burner-inserter", 103, 100, 1);
    give(&mut g, i, "coal", 1); give(&mut g, a, "coal", 5);
    run(&mut g, 600);
    let f = |g: &Game, id: u32| g.s.world.get(id).unwrap().fuel.n;
    assert!(f(&g, b) >= 3 && f(&g, a) == 0, "{} {}", f(&g, a), f(&g, b));
}

#[test]
fn opened_science_packs_last_through_a_change_of_research() {
    let mut g = flat();
    let l = put(&mut g, "lab", 100, 100, 0);
    put(&mut g, "medium-electric-pole", 103, 100, 0); cell(&mut g, 104, 100);
    let t = |g: &Game, s: &str| g.p.techs.iter().position(|t| t.id == s).unwrap();
    let (a, b) = (t(&g, "automation"), t(&g, "stone-wall"));
    let red = g.p.item("automation-science-pack");
    assert!(g.p.techs[a].packs == [red] && g.p.techs[b].packs == [red]);
    for k in [a, b] { g.s.research.done[k] = false; g.s.research.progress[k] = 0; }
    give(&mut g, l, "automation-science-pack", 1);
    g.s.research.current = Some(a);
    run(&mut g, 60);
    g.s.research.current = Some(b);
    run(&mut g, 3000);
    let done = |k: usize| g.s.research.progress[k] as f64 / (g.p.techs[k].unit_ticks * 1000) as f64;
    assert!(done(a) > 0.05 && done(b) > 0.05);
    assert!((done(a) + done(b) - 1.0).abs() < 0.001, "one pack is one unit of research in all: {} and {}", done(a), done(b));
    assert_eq!(g.s.stats.science_used[red as usize], 1);
}

#[test]
fn radars_look_round_from_the_top_left_and_then_again_at_what_they_saw_first() {
    let mut g = flat();
    for c in &mut g.s.world.charted { *c = false; }
    g.s.world.seen.clear();
    g.s.player.x = 100 * T; g.s.player.y = 100 * T;
    let (x, y) = (1024, 1024);
    put(&mut g, "radar", x, y, 0); put(&mut g, "substation", x + 3, y, 0);
    for k in 0..9 { cell(&mut g, x + 5 + 2 * (k % 3), y + 2 * (k / 3)); }
    run(&mut g, 70);
    let w = &g.s.world;
    assert!(w.in_sight(x - 96, y - 96) && w.in_sight(x + 127, y + 127) && !w.is_charted(x + 128, y));
    run(&mut g, 2010);
    assert!(g.s.world.in_sight(x - 14 * 32, y - 14 * 32), "the top left corner first");
    run(&mut g, 2000);
    assert!(g.s.world.in_sight(x - 13 * 32, y - 14 * 32), "then on along the top");
    assert!(g.s.world.is_charted(x - 14 * 32, y - 14 * 32) && !g.s.world.in_sight(x - 14 * 32, y - 14 * 32), "ten seconds later it is only remembered");
    // With everything known the place not seen for the longest time comes next.
    for c in &mut g.s.world.charted { *c = true; }
    let t = g.s.world.tick;
    for cy in 0..64 { for cx in 0..64 { g.s.world.seen.insert(cy * 64 + cx, t); } }
    g.s.world.seen.insert((32 + 9) * 64 + 32 - 5, 1);
    run(&mut g, 2010);
    assert!(g.s.world.in_sight(x - 5 * 32, y + 9 * 32));
}

#[test]
fn a_pole_takes_five_wires_by_itself() {
    let mut g = flat();
    let a = put(&mut g, "small-electric-pole", 100, 100, 0);
    // All in reach of the one in the middle, but not of each other.
    let r = [(0, -7), (7, 0), (0, 7), (-7, 0)];
    for q in r { put(&mut g, "small-electric-pole", 100 + q.0, 100 + q.1, 0); }
    let w = |g: &Game| g.s.world.get(a).unwrap().wires.len();
    assert_eq!(w(&g), 4);
    g.s.world.get_mut(a).unwrap().wires.push(a);
    let b = put(&mut g, "small-electric-pole", 105, 105, 0);
    assert!(!g.s.world.get(b).unwrap().wires.contains(&a) && w(&g) == 5);
}

#[test]
fn an_accumulator_between_two_networks_passes_power_on() {
    let mut g = flat();
    // Solar panels on one side, a radar on the other, one accumulator in the reach of both poles.
    let (a, b) = (put(&mut g, "small-electric-pole", 100, 100, 0), put(&mut g, "small-electric-pole", 105, 100, 0));
    for q in [a, b] { g.s.world.get_mut(q).unwrap().wires.clear(); }
    g.s.world.version += 1;
    put(&mut g, "solar-panel", 97, 100, 0);
    let c = put(&mut g, "accumulator", 102, 100, 0);
    let r = put(&mut g, "radar", 106, 100, 0);
    run(&mut g, 600);
    assert_eq!(g.layout.nets_of(c).len(), 2);
    assert_eq!(g.layout.nets, 2);
    let e = g.s.world.get(r).unwrap();
    assert!(e.prog > 0, "the radar runs");
    // Sixty kilowatts of sun, no more.
    let kw = e.prog as f64 / 600_000.0 * 300.0;
    assert!((40.0..=62.0).contains(&kw), "{kw}");
}

#[test]
fn the_hood_of_an_underground_belt_stops_one_lane_from_the_side() {
    for entrance in [true, false] {
        let mut g = flat();
        // A belt running east, joined from the south.
        let u = put(&mut g, "underground-belt", 100, 100, 1);
        g.s.world.get_mut(u).unwrap().entrance = entrance;
        let o = put(&mut g, "underground-belt", if entrance { 103 } else { 97 }, 100, 1);
        g.s.world.get_mut(o).unwrap().entrance = !entrance;
        let s = put(&mut g, "transport-belt", 100, 101, 0);
        g.s.world.version += 1;
        let i = g.p.item("iron-plate");
        for l in 0..2 { g.s.world.get_mut(s).unwrap().tracks[0].lanes[l].push((i, 0)); }
        run(&mut g, 200);
        // The left lane of a belt going north lies to the west, which is the open half where the belt goes down.
        let left = [lane(&g, s, 0, 0), lane(&g, s, 0, 1)];
        assert_eq!(left, if entrance { [0, 1] } else { [1, 0] });
    }
}

#[test]
fn things_are_pressed_into_gaps_that_are_too_small() {
    let mut l = vec![(1, 200), (1, 90)];
    assert!(!belts::insert(&mut l, 2, 136) && belts::squeeze(&mut l, 2, 136));
    assert_eq!(l, vec![(1, 200), (2, 136), (1, 90)]);
    assert!(!belts::squeeze(&mut l, 2, 110));
}

#[test]
fn what_is_dropped_on_a_splitter_is_sorted_by_it() {
    let mut g = flat();
    let s = put(&mut g, "splitter", 100, 100, 1);
    let (a, b) = (put(&mut g, "transport-belt", 101, 100, 1), put(&mut g, "transport-belt", 101, 101, 1));
    let iron = g.p.item("iron-plate");
    { let e = g.s.world.get_mut(s).unwrap(); e.setup.filters = vec![iron]; e.setup.prio[1] = 1; }
    // An inserter puts plates on the half that they are not to leave by.
    let c = put(&mut g, "iron-chest", 100, 98, 0);
    give(&mut g, c, "iron-plate", 6);
    let i = put(&mut g, "burner-inserter", 100, 99, 2);
    give(&mut g, i, "coal", 1);
    run(&mut g, 900);
    let on = |id: u32| lane(&g, id, 0, 0) + lane(&g, id, 0, 1);
    assert_eq!(on(a), 0);
    assert!(on(b) >= 3, "{}", on(b));
}

#[test]
fn inserters_wait_for_what_is_only_planned() {
    let mut g = flat();
    let c = put(&mut g, "iron-chest", 100, 100, 0);
    give(&mut g, c, "iron-plate", 6);
    let i = put(&mut g, "burner-inserter", 101, 100, 1);
    give(&mut g, i, "coal", 1);
    let chest = g.p.ent("iron-chest");
    let plan = millwright::plans::Ghost { p: chest, x: 102, y: 100, dir: 0, entrance: true, set: Default::default(), mods: vec![], flip: false, ties: vec![], strung: false };
    for c in &mut g.s.world.charted { *c = true; }
    assert!(g.place_ghost(plan, 0));
    run(&mut g, 300);
    assert_eq!(n(&g, c, "iron-plate"), 6);
    let id = g.s.player.plans.ghost_at(102, 100).unwrap().0;
    g.s.player.plans.drop_ghost(id);
    run(&mut g, 300);
    assert!(n(&g, c, "iron-plate") < 6);
}

#[test]
fn rockets_follow_each_other_every_twenty_seven_seconds() {
    let mut g = flat();
    let (s, pad) = (put(&mut g, "rocket-silo", 100, 100, 0), put(&mut g, "cargo-landing-pad", 120, 100, 0));
    let e = g.s.world.get_mut(s).unwrap();
    e.phase = 2 * Game::PARTS;
    let r = g.p.recipes.iter().position(|r| r.id == "rocket-part").unwrap();
    assert_eq!(g.s.world.get(s).unwrap().recipe, Some(r as u16));
    assert_eq!(give(&mut g, s, "satellite", 1), 1);
    let t = g.s.world.tick;
    assert!(g.launch(s));
    assert_eq!(give(&mut g, s, "satellite", 1), 0, "the next rocket is not there yet");
    run(&mut g, Game::RISE + 1);
    assert_eq!(give(&mut g, s, "satellite", 1), 1);
    assert!(!g.launch(s));
    while g.no_launch(s).is_some() { run(&mut g, 1); }
    assert_eq!(g.s.world.tick - t, 1632);
    assert!(g.launch(s));
    run(&mut g, 110);
    assert_eq!(n(&g, pad, "space-science-pack"), 1000);
    run(&mut g, 1632);
    assert_eq!(n(&g, pad, "space-science-pack"), 2000);
    // A fish brings nothing back.
    g.s.world.get_mut(s).unwrap().phase = Game::PARTS;
    run(&mut g, 1700);
    assert_eq!(give(&mut g, s, "raw-fish", 1), 1);
    assert!(g.launch(s));
    run(&mut g, 2000);
    assert_eq!(n(&g, pad, "space-science-pack"), 2000);
}

#[test]
fn beacons_without_power_do_nothing() {
    let mut g = flat();
    let (b, a) = (put(&mut g, "beacon", 100, 100, 0), put(&mut g, "assembling-machine-2", 104, 100, 0));
    put(&mut g, "medium-electric-pole", 103, 100, 0);
    let m = g.p.item("speed-module");
    g.s.world.get_mut(b).unwrap().mods[0] = Stack::new(m, 1);
    g.s.world.version += 1;
    run(&mut g, 5);
    assert_eq!(g.fx(a).speed, 0);
    let c = cell(&mut g, 103, 103);
    run(&mut g, 5);
    assert!(g.fx(a).speed > 0);
    g.s.world.remove(c);
    run(&mut g, 5);
    assert_eq!(g.fx(a).speed, 0);
}

#[test]
fn both_ends_of_a_tunnel_turn_together() {
    let mut g = flat();
    let (a, b) = (put(&mut g, "underground-belt", 100, 100, 1), put(&mut g, "underground-belt", 103, 100, 1));
    g.s.world.get_mut(b).unwrap().entrance = false;
    run(&mut g, 2);
    assert_eq!(g.s.world.get(a).unwrap().pair, b);
    g.rotate_entity(b, false);
    run(&mut g, 2);
    let e = |i: u32| { let e = g.s.world.get(i).unwrap(); (e.dir, e.entrance, e.pair) };
    assert_eq!((e(a), e(b)), ((3, false, b), (3, true, a)));
}
#[test]
fn there_is_a_lake_at_the_start_even_without_other_water() {
    let mut t = millwright::terms::Terms::default();
    t.set("water.coverage", 0);
    let g = Game::new(Protos::parse(&millwright::session::with_terms(include_str!("../data/base.json"), &t)).unwrap(), 1);
    let wet = g.s.world.water.iter().enumerate().filter(|(i, w)| **w && ((*i as i32 % SIZE) - SIZE / 2).abs() < 100 && ((*i as i32 / SIZE) - SIZE / 2).abs() < 100).count();
    assert!(wet > 500, "{wet}");
}
#[test]
fn what_does_not_fit_stays_in_the_chest_that_is_mined() {
    let mut g = flat();
    let c = put(&mut g, "steel-chest", 100, 100, 0);
    give(&mut g, c, "iron-plate", 1600);
    let (wood, iron) = (g.p.item("wood"), g.p.item("iron-plate"));
    let p = g.p.clone();
    while g.s.player.add(&p, wood, 100) == 100 {}
    let mut left = 3; for s in g.s.player.inv.iter_mut() { if left > 0 && s.n > 0 && s.item == wood { *s = Stack::default(); left -= 1; } }
    g.s.player.x = 98 * T; g.s.player.y = 100 * T + 128; g.s.player.aim = (100 * T + 128, 100 * T + 128); g.s.player.aim_world = true; g.s.player.right = true;
    run(&mut g, 60);
    assert_eq!(g.s.player.inv.iter().filter(|s| s.item == iron).map(|s| s.n).sum::<u32>(), 400);
    assert_eq!(n(&g, c, "iron-plate"), 1208);
}
#[test]
fn a_better_machine_goes_on_with_the_work() {
    let mut g = flat();
    let a = put(&mut g, "assembling-machine-1", 100, 100, 0);
    let r = g.p.recipes.iter().position(|r| r.id == "iron-gear-wheel").unwrap();
    g.set_recipe(a, Some(r));
    let e = g.s.world.get_mut(a).unwrap(); e.active = true; e.prog = 1234;
    let to = g.p.ent("assembling-machine-2");
    let (b, _) = g.swap_in(a, to, 0);
    let e = g.s.world.get(b).unwrap();
    assert_eq!((e.active, e.prog), (true, 1234));
}
#[test]
fn a_medium_pole_over_a_small_one_keeps_its_wires() {
    let mut g = flat();
    let (a, b) = (put(&mut g, "small-electric-pole", 100, 100, 0), put(&mut g, "small-electric-pole", 107, 100, 0));
    let to = g.p.ent("medium-electric-pole");
    let (m, _) = g.swap_in(a, to, 0);
    assert_eq!((g.s.world.get(m).unwrap().wires.clone(), g.s.world.get(b).unwrap().wires.clone()), (vec![b], vec![m]));
}
#[test]
fn inserters_put_things_on_the_far_side_of_a_curve() {
    for (from, want) in [((100, 99, 2u8), 0), ((100, 101, 0u8), 1)] {
        let mut g = flat();
        put(&mut g, "transport-belt", from.0, from.1, from.2);
        let c = put(&mut g, "transport-belt", 100, 100, 1);
        put(&mut g, "transport-belt", 101, 100, 1);
        let i = put(&mut g, "burner-inserter", 99, 100, 1);
        let chest = put(&mut g, "wooden-chest", 98, 100, 0);
        give(&mut g, chest, "iron-plate", 1); give(&mut g, i, "coal", 1);
        let mut got = None;
        for _ in 0..200 { g.tick(); for l in 0..2 { if lane(&g, c, 0, l) > 0 { got = got.or(Some(l)); } } }
        assert_eq!(got, Some(want));
    }
}
#[test]
fn the_wreck_of_the_ship_lies_near_the_start() {
    let g = Game::new(Protos::base(), 7);
    let ship = g.p.ent("crash-ship");
    let e = g.s.world.iter().find(|e| e.p == ship).expect("no wreck");
    assert!((e.x - SIZE / 2).abs() < 30 && (e.y - SIZE / 2).abs() < 30);
    assert_eq!((e.slots[0].item, e.slots[0].n), (g.p.item("firearm-magazine"), 8));
}
#[test]
fn robots_fetch_from_the_landing_pad() {
    let p = Protos::base();
    assert_eq!(p.ents[p.ent("cargo-landing-pad") as usize].role, p.ents[p.ent("passive-provider-chest") as usize].role);
    assert!(p.ents[p.ent("cargo-landing-pad") as usize].role.is_some());
}

/// A game with a full bag and the pointer on a tile near the player.
fn stuffed(x: i32, y: i32) -> Game {
    let mut g = flat();
    let (p, wood) = (g.p.clone(), g.p.item("wood"));
    for s in g.s.player.inv.iter_mut() { *s = Stack::default(); }
    while g.s.player.add(&p, wood, 100) == 100 {}
    g.s.player.x = (x - 3) * T; g.s.player.y = y * T + 128;
    point(&mut g, x, y);
    g
}
fn point(g: &mut Game, x: i32, y: i32) { g.s.player.aim = (x * T + 128, y * T + 128); g.s.player.aim_world = true; }
fn hold(g: &mut Game, item: &str, n: u32, dir: u8) { let i = g.p.item(item); g.s.player.hand = Stack::new(i, n); g.s.player.hand_dir = dir; }
fn lying(g: &Game, item: &str) -> usize { let i = g.p.item(item); g.s.world.ground.values().filter(|k| **k == i).count() }

#[test]
fn opened_packs_stay_in_the_lab_when_something_is_built() {
    let mut g = flat();
    let l = put(&mut g, "lab", 100, 100, 0);
    put(&mut g, "substation", 104, 100, 0); cell(&mut g, 106, 100);
    let t = g.p.techs.iter().position(|t| t.grow.is_some()).unwrap();
    g.s.research.current = Some(t);
    let packs: Vec<Id> = g.p.packs.clone();
    for i in packs { g.insert(l, i, 5, true); }
    run(&mut g, 60);
    let had = g.s.world.get(l).unwrap().fl.clone();
    assert!(had.iter().any(|f| f.1 > 0));
    put(&mut g, "pipe", 120, 120, 0); g.refresh();
    assert_eq!(g.s.world.get(l).unwrap().fl, had);
}
#[test]
fn nothing_is_lost_when_the_bag_is_full() {
    // The building that is replaced falls down.
    let mut g = stuffed(100, 100);
    put(&mut g, "burner-inserter", 100, 100, 0);
    hold(&mut g, "inserter", 1, 0);
    assert!(g.build(false));
    assert_eq!(lying(&g, "burner-inserter"), 1);
    // So does what a cancelled craft gives back.
    let plate = g.p.item("iron-plate"); let p = g.p.clone();
    let k = g.s.player.inv.iter().position(|s| s.n > 0).unwrap(); g.s.player.inv[k] = Stack::new(plate, 10); g.s.player.sort();
    let r = g.p.recipes.iter().position(|r| r.id == "iron-gear-wheel").unwrap();
    assert_eq!(g.craft(r, 5), 5);
    let wood = g.p.item("wood"); g.s.player.add(&p, wood, 100);
    g.cancel_job(0);
    assert_eq!(lying(&g, "iron-plate"), 2);
}
#[test]
fn a_replacement_undone_orders_the_old_thing_back() {
    let mut g = flat(); g.s.player.x = 97 * T; g.s.player.y = 100 * T;
    let (small, medium) = (g.p.ent("small-electric-pole"), g.p.ent("medium-electric-pole"));
    put(&mut g, "small-electric-pole", 100, 100, 0); point(&mut g, 100, 100); hold(&mut g, "medium-electric-pole", 1, 0);
    assert!(g.build(false));
    let id = g.s.world.id_at(100, 100);
    assert_eq!(g.s.world.get(id).unwrap().p, medium);
    g.undo();
    assert_eq!(g.s.player.plans.upgrade.get(&id).map(|m| m.3), Some(small));
    assert!(g.s.player.plans.decon.is_empty());
    g.redo();
    assert!(g.s.player.plans.upgrade.is_empty());
}
#[test]
fn a_belt_turned_by_building_over_it_turns_back() {
    let mut g = flat(); g.s.player.x = 97 * T; g.s.player.y = 100 * T; point(&mut g, 100, 100);
    hold(&mut g, "transport-belt", 5, 0); assert!(g.build(false)); g.s.player.same_press = false;
    g.s.player.hand_dir = 1; assert!(g.build(false)); g.s.player.same_press = false;
    let id = g.s.world.id_at(100, 100);
    assert_eq!((g.s.world.get(id).unwrap().dir, g.s.player.hand.n), (1, 4));
    g.undo();
    assert_eq!(g.s.world.get(id).unwrap().dir, 0);
    assert!(g.s.player.plans.decon.is_empty());
    // A drill as well.
    put(&mut g, "electric-mining-drill", 103, 100, 0); point(&mut g, 104, 101); hold(&mut g, "electric-mining-drill", 1, 2);
    assert!(g.build(false));
    assert_eq!((g.s.world.at(104, 101).unwrap().dir, g.s.player.hand.n), (2, 1));
}
#[test]
fn burner_inserters_come_with_a_little_energy() {
    let mut g = flat();
    let (a, b) = (put(&mut g, "wooden-chest", 100, 99, 0), put(&mut g, "wooden-chest", 100, 101, 0));
    put(&mut g, "burner-inserter", 100, 100, 0);
    give(&mut g, a, "stone", 50); give(&mut g, b, "stone", 50);
    run(&mut g, 3000);
    let moved = (n(&g, a, "stone") as i32 - 50).abs();
    assert!((4..=9).contains(&moved), "{moved}");
}
#[test]
fn a_launch_waits_for_room_on_the_pad_and_a_fish_finds_nothing() {
    let mut g = flat();
    let pad = put(&mut g, "cargo-landing-pad", 150, 150, 0);
    let s = put(&mut g, "rocket-silo", 100, 100, 0);
    let (sat, fish, wood) = (g.p.item("satellite"), g.p.item("raw-fish"), g.p.item("wood"));
    let space = g.p.techs.iter().position(|t| t.launched).unwrap();
    g.s.research.done[space] = false;
    let load = |g: &mut Game, i: Id| { let e = g.s.world.get_mut(s).unwrap(); e.phase = 100; e.cursor = 0; *e.slots.last_mut().unwrap() = Stack::new(i, 1); };
    load(&mut g, fish); assert!(g.launch(s)); assert!(!g.s.research.done[space]);
    for k in g.s.world.get_mut(pad).unwrap().slots.iter_mut() { *k = Stack::new(wood, 100); }
    load(&mut g, sat); assert!(!g.launch(s));
    g.s.world.get_mut(pad).unwrap().slots[0] = Stack::default();
    assert!(g.launch(s)); assert!(g.s.research.done[space]);
    // Filled up meanwhile, it still loses nothing.
    g.s.world.get_mut(pad).unwrap().slots[0] = Stack::new(wood, 100);
    run(&mut g, 3000);
    assert_eq!(lying(&g, "space-science-pack"), 1000);
}
#[test]
fn levels_of_an_endless_technology_wait_one_behind_the_other() {
    let mut g = flat();
    let t = g.p.techs.iter().position(|t| t.grow.is_some()).unwrap();
    for k in 0..3 { assert!(g.can_queue(t)); let l = g.needed(t); assert_eq!(l, vec![t]); g.s.player.plans.queue.extend(l); g.queue_tick(); assert_eq!(g.s.player.plans.queue.len(), k + 1); }
    let first = g.level(t);
    g.finish_tech(t); g.queue_tick();
    assert_eq!((g.level(t), g.s.player.plans.queue.len(), g.s.research.current), (first + 1, 2, Some(t)));
    g.dequeue(t); assert_eq!(g.s.player.plans.queue.len(), 1);
    g.dequeue(t); assert!(g.s.player.plans.queue.is_empty());
}
#[test]
fn crafts_of_one_order_share_what_is_left_over() {
    let mut g = flat();
    for s in g.s.player.inv.iter_mut() { *s = Stack::default(); }
    let p = g.p.clone(); let (iron, copper, board, cable) = (p.item("iron-plate"), p.item("copper-plate"), p.item("electronic-circuit"), p.item("copper-cable"));
    let r = p.recipe_for(board).unwrap();
    g.s.player.add(&p, iron, 20); g.s.player.add(&p, copper, 30);
    assert_eq!(g.craftable(r, 10_000), 20);
    assert_eq!(g.craft(r, 5000), 20);
    // One out of the middle: the rest is still made and nothing is lost.
    g.cancel_job(7);
    assert_eq!(g.s.player.jobs.len(), 19);
    run(&mut g, 600);
    while !g.s.player.jobs.is_empty() { if g.s.player.jobs.len() == 9 { g.cancel_job(8); } run(&mut g, 1); }
    let worth = |g: &Game| (g.s.player.count(iron) + g.s.player.count(board), 2 * g.s.player.count(copper) + g.s.player.count(cable) + 3 * g.s.player.count(board));
    assert_eq!((g.s.player.count(board), worth(&g)), (18, (20, 60)));
    // Cancelled from the first on, everything comes back.
    g.craft(r, 2); run(&mut g, 40); while !g.s.player.jobs.is_empty() { g.cancel_job(0); }
    assert_eq!(worth(&g), (20, 60));
}
#[test]
fn statistics_count_water_steam_and_fuel_but_not_catalysts() {
    let mut g = flat();
    let p = g.p.clone();
    let c = put(&mut g, "centrifuge", 100, 100, 0);
    let r = p.recipes.iter().position(|r| r.id == "kovarex-enrichment-process").unwrap();
    g.set_recipe(c, Some(r)); put(&mut g, "substation", 104, 100, 0);
    for k in 0..12 { cell(&mut g, 106 + 2 * (k % 4), 96 + 2 * (k / 4)); }
    give(&mut g, c, "uranium-235", 40); give(&mut g, c, "uranium-238", 5);
    run(&mut g, 6000);
    let (a, b) = (p.item("uranium-235") as usize, p.item("uranium-238") as usize);
    let st = &g.s.stats;
    assert_eq!((st.machine_made[a], st.machine_used[a], st.machine_made[b], st.machine_used[b]), (1, 0, 0, 3));
    let (w, v) = (p.water, p.steam);
    g.ran(w, 700, true); g.ran(w, 700, true); g.ran(v, 2500, false);
    assert_eq!((g.s.stats.machine_made[w as usize], g.s.stats.machine_used[v as usize]), (1, 2));
}
#[test]
fn coal_liquefaction_uses_the_openings_of_advanced_processing() {
    let g = flat();
    let outs = |id: &str| g.p.recipes.iter().find(|r| r.id == id).unwrap().fluid_out.iter().map(|x| (x.0, x.1)).collect::<Vec<_>>();
    assert_eq!(outs("coal-liquefaction"), outs("advanced-oil-processing"));
}
#[test]
fn a_constant_combinator_needs_no_power() {
    let mut g = flat();
    let c = put(&mut g, "constant-combinator", 100, 100, 0);
    run(&mut g, 5);
    assert!(g.s.world.get(c).unwrap().status == Status::Working);
}
#[test]
fn a_new_floor_leaves_the_old_one_when_the_bag_is_full() {
    let mut g = stuffed(100, 100);
    let b = g.p.item("stone-brick");
    g.s.world.floor.insert((100, 100), b);
    hold(&mut g, "concrete", 5, 0); g.s.player.brush = 1; g.s.player.left = true;
    run(&mut g, 2);
    assert_eq!((g.s.world.floor.get(&(100, 100)).copied(), lying(&g, "stone-brick")), (Some(g.p.item("concrete")), 1));
}

#[test]
fn a_splitter_mixes_two_full_belts() {
    let mut g = flat();
    let (iron, copper) = (g.p.item("iron-plate"), g.p.item("copper-plate"));
    for x in 90..100 { for y in 100..102 { put(&mut g, "transport-belt", x, y, 1); } }
    put(&mut g, "splitter", 100, 100, 1);
    for y in 100..102 { for x in 101..105 { put(&mut g, "transport-belt", x, y, 1); } }
    // Two belts kept full, one of iron and one of copper; what leaves is counted and taken off the last belts.
    let mut out = [[0; 2]; 2];
    for _ in 0..3000 {
        for (y, item) in [(100, iron), (101, copper)] { for side in 0..2 { let id = g.s.world.at(90, y).unwrap().id; let l = &mut g.s.world.get_mut(id).unwrap().tracks[0].lanes[side]; if l.last().map_or(true, |q| q.1 >= belts::GAP) { l.push((item, 0)); } } }
        g.tick();
        for y in 0..2 { let id = g.s.world.at(104, 100 + y as i32).unwrap().id; for side in 0..2 { for (i, _) in g.s.world.get_mut(id).unwrap().tracks[0].lanes[side].drain(..) { out[y][(i == copper) as usize] += 1; } } }
    }
    for o in out { assert!(o[0] > 100 && (o[0] as i32 - o[1] as i32).abs() <= 6, "{out:?}"); }
}

#[test]
fn the_first_look_at_an_older_save_counts_nothing_as_new() {
    let mut g = flat();
    run(&mut g, 100);
    g.s.combat.kills.insert("small-biter".into(), 9000);
    let mut v = serde_json::to_value(&g.s.player.history).unwrap();
    for k in ["begun", "before"] { v.as_object_mut().unwrap().remove(k); }
    g.s.player.history = serde_json::from_value(v).unwrap();
    run(&mut g, 200);
    assert!(g.s.player.history.killed.totals(1).is_empty());
    *g.s.combat.kills.get_mut("small-biter").unwrap() += 2;
    run(&mut g, 100);
    assert_eq!(g.s.player.history.killed.totals(1)[0].1, 2);
}

#[test]
fn a_drill_tells_what_it_really_gives() {
    let mut g = flat();
    let d = put(&mut g, "electric-mining-drill", 100, 100, 1);
    let says = |g: &Game| millwright::ui::Ui::new(1280, 720).facts(g, g.s.world.get(d).unwrap(), true).into_iter().find(|l| l.starts_with("Mines")).unwrap();
    let ore = |g: &mut Game, o: &str| { let i = g.p.item(o); for y in 98..106 { for x in 98..106 { g.s.world.ore[World::ix(x, y).unwrap()] = Ore { item: i, n: 500 }; } } };
    ore(&mut g, "iron-ore"); assert_eq!(says(&g), "Mines 0.50 a second");
    ore(&mut g, "uranium-ore"); assert_eq!(says(&g), "Mines 0.25 a second");
    g.s.research.drill_productivity_pct = 20; assert_eq!(says(&g), "Mines 0.30 a second");
}

#[test]
fn robots_are_hurt_by_fire_and_acid_and_walls_mend_twice_as_fast() {
    let mut g = flat();
    let item = g.p.item("construction-robot");
    let robot = |id: u32| serde_json::from_value::<millwright::robots::Robot>(serde_json::json!({"id": id, "item": item, "x": 100 * T as i64 * 256, "y": 100 * T as i64 * 256, "energy": 1_000_000, "load": [], "job": "Rest", "home": 0, "charge": null, "used": 0, "more": [], "hurt": 0})).unwrap();
    g.s.robots.list = vec![robot(1), robot(2)];
    g.s.player.x = 0; g.s.player.y = 0;
    let (x, y) = (100 * T, 100 * T);
    // Of 100 health, a hundred points of fire take fifteen; an explosion passes below.
    g.hurt_there(x, y, T, millwright::combat::Harm::Fire, 100_000); assert_eq!(g.s.robots.list[0].hurt, 15_000);
    g.hurt_there(x, y, T, millwright::combat::Harm::Explosion, 500_000); assert_eq!(g.s.robots.list[0].hurt, 15_000);
    g.hurt_there(x, y, T, millwright::combat::Harm::Acid, 50_000); assert_eq!(g.s.robots.list[1].hurt, 65_000);
    g.hurt_there(x, y, T, millwright::combat::Harm::Acid, 50_000); assert!(g.s.robots.list.is_empty());
    let (w, t) = (put(&mut g, "stone-wall", 110, 110, 0), put(&mut g, "gun-turret", 112, 110, 0));
    for i in [w, t] { g.s.world.hurt.insert(i, 100_000); }
    let by = g.p.combat.repair.per_tick;
    assert_eq!((g.mend(w, by), g.mend(t, by)), (2 * by, by));
}

#[test]
fn a_heat_exchanger_gives_its_whole_ten_megawatts() {
    let mut g = flat();
    let e = put(&mut g, "heat-exchanger", 100, 100, 0);
    run(&mut g, 1);
    let (a, b) = (g.layout.seg_of.get(&(e, 0)).unwrap(), g.layout.seg_of.get(&(e, 1)).unwrap());
    let mut made = 0;
    for _ in 0..600 {
        g.s.world.get_mut(e).unwrap().heat = 900 * 1000 * 1000;
        let had = g.layout.segs[b].amount;
        let w = g.p.water; g.layout.segs[a].amount = 0; g.layout.segs[a].put(w, 50_000, 0);
        g.exchanger(e); made += g.layout.segs[b].amount - had;
        g.layout.segs[b].amount = 0;
    }
    assert!((made * millwright::heat::HOT_J - 100_000_000).abs() < 600, "{made}");
}
