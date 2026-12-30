//! Nuclear power, steam, fluids, cliffs, fish and landfill, against the numbers of the real game's wiki.
use millwright::{heat, proto::*, sim::*, terrain, world::*};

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
fn warm(g: &mut Game, id: u32, degrees: i64) { let k = g.p.ents[g.s.world.get(id).unwrap().p as usize].kind; g.s.world.get_mut(id).unwrap().heat = (degrees - 15) * 1000 * heat::capacity(k); }
fn deg(g: &Game, id: u32) -> i64 { g.degrees(g.s.world.get(id).unwrap()) }
fn soak(g: &mut Game, id: u32, b: usize, fluid: &str, units: i64) { g.refresh(); let f = g.p.item(fluid); let s = g.layout.seg_of.get(&(id, b)).unwrap(); let k = &mut g.layout.segs[s]; k.fluid = Some(f); k.amount = units * 1000; k.hot = if fluid == "steam" { k.amount * 97 } else { 0 }; }
fn holds(g: &Game, id: u32, b: usize) -> i64 { g.layout.segs[g.layout.seg_of.get(&(id, b)).unwrap()].amount }

#[test]
fn a_cell_burns_for_two_hundred_seconds_and_leaves_a_used_one() {
    let mut g = flat();
    let r = put(&mut g, "nuclear-reactor", 100, 100, 0);
    assert_eq!(give(&mut g, r, "coal", 1), 0, "only fuel cells go in");
    assert_eq!(give(&mut g, r, "uranium-fuel-cell", 2), 2);
    run(&mut g, 12_000);
    // 40 MW for 200 s is 8 GJ: from 15 degrees that is 800 more.
    assert!((deg(&g, r) - 815).abs() <= 1, "{}", deg(&g, r));
    let e = g.s.world.get(r).unwrap();
    assert_eq!((e.fuel.n, e.held.n, e.out[0].n), (1, 1, 0));
    run(&mut g, 2);
    let e = g.s.world.get(r).unwrap();
    assert_eq!((e.fuel.n, e.held.n, e.out[0].n), (0, 1, 1));
    // The rest of the heat is lost above a thousand degrees.
    run(&mut g, 12_010);
    assert_eq!(deg(&g, r), 1000);
    assert_eq!(g.s.world.get(r).unwrap().out[0].n, 2);
    assert_eq!(g.s.world.get(r).unwrap().status, Status::NoFuel);
}

#[test]
fn a_reactor_full_of_used_cells_stops() {
    let mut g = flat();
    let r = put(&mut g, "nuclear-reactor", 100, 100, 0);
    let used = g.p.item("depleted-uranium-fuel-cell");
    g.s.world.get_mut(r).unwrap().out[0] = Stack::new(used, 50);
    give(&mut g, r, "uranium-fuel-cell", 2);
    run(&mut g, 12_100);
    assert_eq!(g.s.world.get(r).unwrap().status, Status::OutputFull);
}

#[test]
fn running_neighbours_double_the_heat() {
    let mut g = flat();
    let a = put(&mut g, "nuclear-reactor", 100, 100, 0);
    let b = put(&mut g, "nuclear-reactor", 105, 100, 0);
    let c = put(&mut g, "nuclear-reactor", 110, 102, 0); // touches, but its connections do not all meet
    for r in [a, b, c] { give(&mut g, r, "uranium-fuel-cell", 1); }
    run(&mut g, 10);
    assert_eq!((g.neighbours(a), g.neighbours(b), g.neighbours(c)), (1, 1, 0));
    // Two by two makes 480 MW.
    let mut g = flat();
    let v: Vec<u32> = [(100, 100), (105, 100), (100, 105), (105, 105)].iter().map(|q| put(&mut g, "nuclear-reactor", q.0, q.1, 0)).collect();
    for r in &v { give(&mut g, *r, "uranium-fuel-cell", 1); }
    run(&mut g, 600);
    let sum: i64 = v.iter().map(|r| g.s.world.get(*r).unwrap().heat).sum();
    let mw = sum / 10 / 1_000_000;
    assert!((478..=480).contains(&mw), "{mw}");
}

#[test]
fn a_line_of_heat_pipes_loses_one_degree_and_a_fifteenth_for_each_megawatt() {
    let mut g = flat();
    let r = put(&mut g, "nuclear-reactor", 100, 100, 0);
    let pipes: Vec<u32> = (0..60).map(|k| put(&mut g, "heat-pipe", 105 + k, 102, 0)).collect();
    for p in &pipes { warm(&mut g, *p, 700); }
    // Hold the ends: 1,000 degrees at the reactor, and 40 MW taken out at the far end.
    for _ in 0..30_000 { warm(&mut g, r, 1000); g.tick(); let last = *pipes.last().unwrap(); let e = g.s.world.get_mut(last).unwrap(); e.heat = (e.heat - 40_000_000 / 60).max(0); }
    // It runs to and fro by turns, so look at two ticks.
    let apart = |g: &Game| deg(g, pipes[5]) - deg(g, pipes[55]);
    let first = apart(&g);
    warm(&mut g, r, 1000); g.tick();
    let drop = (first + apart(&g)) / 2;
    let want = 50.0 * (1.0 + 40.0 / 15.0);
    assert!((drop as f64 - want).abs() < 4.0, "{drop} over 50 pipes, expected {want}");
}

/// Reactor, exchangers and turbines as they stand in a real plant, with water on tap.
#[test]
fn one_reactor_runs_four_exchangers_and_seven_turbines() {
    let mut g = flat();
    let r = put(&mut g, "nuclear-reactor", 100, 100, 0);
    // Twenty cold pipes would swallow four minutes of the reactor's heat.
    for x in 105..125 { let h = put(&mut g, "heat-pipe", x, 100, 0); warm(&mut g, h, 520); }
    // Exchangers above the pipe, their heat side down, the water running through them.
    let ex: Vec<u32> = (0..4).map(|k| put(&mut g, "heat-exchanger", 106 + 3 * k, 98, 0)).collect();
    let pump_at = 105; g.s.world.water[World::ix(pump_at, 100 - 2).unwrap()] = false;
    let tank = put(&mut g, "pipe", pump_at, 99, 0);
    // Steam goes up into a pipe that joins two turbines to each exchanger.
    for x in 106..118 { put(&mut g, "pipe", x, 97, 0); }
    let tb: Vec<u32> = (0..4).flat_map(|k| [92, 87].map(|y| (106 + 3 * k, y))).map(|q| put(&mut g, "steam-turbine", q.0, q.1, 0)).collect();
    put(&mut g, "substation", 119, 92, 0);
    let mut more = vec![];
    for y in 0..3 { for x in 0..3 { put(&mut g, "substation", 130 + 16 * x, 76 + 16 * y, 0); } }
    put(&mut g, "substation", 123, 84, 0); put(&mut g, "substation", 104, 90, 0);
    let p = g.p.clone();
    for y in 0..22 { for x in 0..22 { if g.s.world.blocked(&p, p.ent("accumulator"), 123 + 2 * x, 70 + 2 * y, 0).is_none() { more.push(put(&mut g, "accumulator", 123 + 2 * x, 70 + 2 * y, 0)); } } }
    give(&mut g, r, "uranium-fuel-cell", 50);
    for id in ex.iter().chain(&[r]) { warm(&mut g, *id, 500); }
    let mut made = 0i64;
    for k in 0..24_000 {
        soak(&mut g, tank, 0, "water", 300);
        for a in &more { g.s.world.get_mut(*a).unwrap().energy = 0; }
        g.tick();
        if k >= 12_000 { made += tb.iter().map(|t| g.s.world.get(*t).unwrap().prog).sum::<i64>(); }
    }
    let mw = made / 12_000 / 100_000;
    assert!((395..=405).contains(&mw), "{} MW from a 40 MW reactor: {:?} {:?} {:?}", mw as f64 / 10.0, deg(&g, r), ex.iter().map(|x| (deg(&g, *x), g.s.world.get(*x).unwrap().status)).collect::<Vec<_>>(), tb.iter().map(|t| { let e = g.s.world.get(*t).unwrap(); (e.prog, e.status) }).collect::<Vec<_>>());
    assert!(deg(&g, ex[3]) >= 500);
}

#[test]
fn turbines_and_engines_make_what_the_steam_is_worth() {
    // (machine, heat of the steam, watts, units used a second)
    for (m, j, watts, units) in [("steam-turbine", 97, 5_820_000, 60), ("steam-turbine", 30, 1_800_000, 60), ("steam-engine", 97, 900_000, 30), ("steam-engine", 30, 900_000, 30)] {
        let mut g = flat();
        let t = put(&mut g, m, 100, 100, 0);
        let tank = put(&mut g, "storage-tank", 101, 105, 0); // its opening at the top left meets the machine's
        put(&mut g, "substation", 104, 101, 0); let _ = t;
        let a: Vec<u32> = (0..30).map(|k| put(&mut g, "accumulator", 106 + 2 * (k % 3), 93 + 2 * (k / 3), 0)).collect();
        soak(&mut g, tank, 0, "steam", 20_000);
        let s = g.layout.seg_of.get(&(t, 0)).unwrap(); g.layout.segs[s].hot = 20_000_000 * j;
        for _ in 0..600 { for x in &a { g.s.world.get_mut(*x).unwrap().energy = 0; } g.tick(); }
        let e = g.s.world.get(t).unwrap();
        assert_eq!(e.prog, watts, "{m} on steam of {j}");
        assert_eq!((20_000_000 - holds(&g, t, 0)) / 10_000, units, "{m} on steam of {j}");
    }
}

#[test]
fn steam_keeps_its_heat_through_saves_and_mixing() {
    let mut g = flat();
    let a = put(&mut g, "storage-tank", 100, 100, 0);
    soak(&mut g, a, 0, "steam", 1000);
    let text = serde_json::to_string(&{ g.s.world.version += 1; g.refresh(); g.s.clone() }).unwrap();
    let s: State = serde_json::from_str(&text).unwrap();
    let mut g = Game::from_state(Protos::base(), s);
    g.refresh();
    let k = &mut g.layout.segs[0];
    assert_eq!((k.amount, k.warmth()), (1_000_000, 97));
    let f = g.p.steam; k.put(f, 1_000_000, 30_000_000);
    assert_eq!(k.warmth(), 63);
    k.take(500_000);
    assert_eq!(k.warmth(), 63);
}

#[test]
fn uranium_takes_a_unit_of_acid_for_each_piece_and_an_electric_drill() {
    let mut g = flat();
    let u = g.p.item("uranium-ore");
    for y in 100..110 { for x in 100..110 { g.s.world.ore[World::ix(x, y).unwrap()] = Ore { item: u, n: 1000 }; } }
    let p = g.p.clone();
    assert!(g.s.world.blocked(&p, p.ent("burner-mining-drill"), 103, 103, 0).is_some());
    let d = put(&mut g, "electric-mining-drill", 101, 101, 0);
    let c = put(&mut g, "iron-chest", 102, 100, 0);
    let d2 = put(&mut g, "electric-mining-drill", 104, 101, 0);
    put(&mut g, "iron-chest", 105, 100, 0);
    put(&mut g, "substation", 101, 104, 0);
    for k in 0..40 { let a = put(&mut g, "accumulator", 90 + 2 * (k % 4), 90 + 2 * (k / 4), 0); g.s.world.get_mut(a).unwrap().energy = 5_000_000; }
    run(&mut g, 60);
    assert_eq!(g.s.world.get(d).unwrap().status, Status::NoAcid);
    soak(&mut g, d, 0, "sulfuric-acid", 200);
    assert_eq!(g.layout.seg_of.get(&(d, 0)), g.layout.seg_of.get(&(d2, 0)), "one drill passes acid to the next");
    for k in 0..6001 { if k % 600 == 0 { for id in g.layout.electric.clone() { if g.p.ents[g.s.world.get(id).unwrap().p as usize].kind == Kind::Accumulator { g.s.world.get_mut(id).unwrap().energy = 5_000_000; } } } g.tick(); }
    let got: u32 = g.s.world.get(c).unwrap().slots.iter().map(|s| s.n).sum();
    assert_eq!(got, 25, "a quarter of a piece a second");
    assert_eq!(holds(&g, d, 0), 150_000);
}

#[test]
fn fluid_flows_only_so_far_and_pumps_slow_at_the_ends() {
    let mut g = flat();
    for x in 100..421 { put(&mut g, "pipe", x, 100, 0); }
    g.refresh();
    assert!(g.layout.segs[0].long, "321 tiles is too long");
    let last = g.s.world.id_at(420, 100); g.s.world.remove(last); g.refresh();
    assert!(!g.layout.segs[0].long, "320 is not");
    // A full pump rate of 20 a tick needs the source a fifth full and the target no more than four fifths.
    let k = &mut g.layout.segs[0]; k.cap = 1_000_000; k.amount = 200_000;
    assert_eq!(k.gives(), 20_000);
    k.amount = 800_000; assert_eq!(k.accepts(), 20_000);
}

#[test]
fn a_tank_taken_away_leaves_its_fluid_to_the_next() {
    let mut g = flat();
    let a = put(&mut g, "storage-tank", 100, 100, 0);
    let b = put(&mut g, "storage-tank", 103, 103, 1);
    put(&mut g, "pipe", 102, 103, 0);
    g.refresh();
    if g.layout.seg_of.get(&(a, 0)) != g.layout.seg_of.get(&(b, 0)) { g.s.world.remove(b); }
    let b = g.s.world.id_at(103, 103);
    let b = if b == 0 { put(&mut g, "storage-tank", 103, 103, 0) } else { b };
    g.refresh();
    assert_eq!(g.layout.seg_of.get(&(a, 0)), g.layout.seg_of.get(&(b, 0)));
    soak(&mut g, a, 0, "crude-oil", 10_000);
    g.s.world.remove(a); g.refresh();
    let sum: i64 = g.layout.segs.iter().map(|s| s.amount).sum();
    assert!((9_999_000..=10_000_000).contains(&sum), "{sum}");
}

#[test]
fn barrels_and_coal_liquefaction_run() {
    let mut g = flat();
    for k in 0..40 { let a = put(&mut g, "accumulator", 90 + 2 * (k % 10), 80 + 2 * (k / 10), 0); g.s.world.get_mut(a).unwrap().energy = 5_000_000; }
    put(&mut g, "substation", 98, 90, 0);
    let recipe = |g: &Game, id: &str| g.p.recipes.iter().position(|r| r.id == id).unwrap_or_else(|| panic!("no recipe {id}"));
    let m = put(&mut g, "assembling-machine-2", 95, 90, 0);
    let fill = g.p.recipes.iter().position(|r| r.products.iter().any(|x| g.p.items[x.0 as usize].id == "water-barrel")).unwrap();
    g.set_recipe(m, Some(fill));
    assert_eq!(give(&mut g, m, "barrel", 1), 1);
    let w = g.p.water; g.s.world.get_mut(m).unwrap().fl[0] = (w, 50_000);
    run(&mut g, 60);
    let e = g.s.world.get(m).unwrap(); assert_eq!((g.p.items[e.out[0].item as usize].id.as_str(), e.out[0].n), ("water-barrel", 1));
    let empty = g.p.recipes.iter().position(|r| r.solid.iter().any(|x| g.p.items[x.0 as usize].id == "water-barrel")).unwrap();
    g.set_recipe(m, Some(empty)); give(&mut g, m, "water-barrel", 1);
    run(&mut g, 60);
    let e = g.s.world.get(m).unwrap(); assert_eq!((g.p.items[e.out[0].item as usize].id.as_str(), e.out[0].n, e.fl[0].1), ("barrel", 1, 50_000));
    let r = put(&mut g, "oil-refinery", 100, 92, 0);
    let l = recipe(&g, "coal-liquefaction"); g.set_recipe(r, Some(l));
    give(&mut g, r, "coal", 10);
    let rec = g.p.recipes[l].clone();
    for (i, f) in rec.fluid_in.iter().enumerate() { g.s.world.get_mut(r).unwrap().fl[i] = (f.1, f.2 as i64 * 1000); }
    run(&mut g, 330);
    let e = g.s.world.get(r).unwrap();
    let heavy = g.p.item("heavy-oil");
    let got = rec.fluid_out.iter().position(|f| f.1 == heavy).map(|i| e.fl[rec.fluid_in.len() + i].1);
    assert_eq!(got, Some(90_000), "{:?} {:?}", e.status, e.fl);
}

#[test]
fn a_centrifuge_gives_uranium_238_nearly_always() {
    let mut g = flat();
    let (a, b) = (g.p.item("uranium-235"), g.p.item("uranium-238"));
    let id = put(&mut g, "centrifuge", 100, 100, 0);
    put(&mut g, "substation", 103, 100, 0);
    let cells: Vec<u32> = (0..10).map(|k| put(&mut g, "accumulator", 95 + 2 * k, 95, 0)).collect();
    let r = g.p.recipes.iter().position(|r| r.id == "uranium-processing").unwrap();
    g.set_recipe(id, Some(r));
    let mut n = [0u32; 2];
    for _ in 0..3000 {
        for c in &cells { g.s.world.get_mut(*c).unwrap().energy = 5_000_000; }
        g.s.world.get_mut(id).unwrap().slots[0] = Stack::new(g.p.item("uranium-ore"), 20);
        g.s.world.get_mut(id).unwrap().prog = 720_000 - 1000; g.tick();
        for s in g.s.world.get_mut(id).unwrap().out.iter_mut() { if s.n > 0 { if s.item == a { n[0] += s.n; } else if s.item == b { n[1] += s.n; } s.n = 0; } }
    }
    let share = n[0] as f64 / (n[0] + n[1]).max(1) as f64;
    assert!(n[0] + n[1] > 900 && share > 0.002 && share < 0.014, "{n:?}");
}

#[test]
fn cliffs_stand_in_lines_away_from_the_start_and_explosives_clear_them() {
    let mut g = Game::new(Protos::base(), 7);
    let c = SIZE / 2;
    let cliffs: Vec<(i32, i32)> = g.s.world.ents.iter().flatten().filter(|e| g.p.ents[e.p as usize].kind == Kind::Cliff).map(|e| (e.x, e.y)).collect();
    assert!((1500..30_000).contains(&cliffs.len()), "{}", cliffs.len());
    assert!(cliffs.iter().all(|q| (q.0 - c).pow(2) + (q.1 - c).pow(2) >= 130 * 130));
    let alone = cliffs.iter().filter(|q| !(-2..=2).step_by(2).any(|b| (-2..=2).step_by(2).any(|a| (a, b) != (0, 0) && g.s.world.at(q.0 + a, q.1 + b).map_or(false, |o| g.p.ents[o.p as usize].kind == Kind::Cliff)))).count();
    assert!(alone * 12 < cliffs.len(), "{alone} of {} stand alone", cliffs.len());
    let q = cliffs[cliffs.len() / 2];
    let near = |g: &Game| g.s.world.within(q.0 - 1, q.1 - 1, q.0 + 2, q.1 + 2).iter().filter(|e| g.p.ents[e.p as usize].kind == Kind::Cliff).count();
    assert!(near(&g) > 0);
    // From nine tiles off, thrown by hand.
    let e = g.p.item("cliff-explosives");
    g.s.player.x = (q.0 + 1) * T; g.s.player.y = (q.1 - 8) * T;
    g.s.player.hand = Stack::new(e, 5); g.s.player.aim = ((q.0 + 1) * T, (q.1 + 1) * T); g.s.player.aim_world = true;
    assert!(g.use_hand());
    assert_eq!(g.s.player.hand.n, 4);
    for _ in 0..90 { g.tick(); }
    assert_eq!(near(&g), 0);
}

#[test]
fn fish_are_caught_five_at_a_time_and_heal() {
    let mut g = Game::new(Protos::base(), 7);
    g.tick();
    let n = g.fish().len();
    assert!((100..20_000).contains(&n), "{n}");
    let home = g.fish()[n / 2];
    for dt in 0..2000 { let q = terrain::swim(home, dt * 7); assert!(g.s.world.is_water(q.0.div_euclid(T), q.1.div_euclid(T))); }
    g.s.player.x = home.0 * T; g.s.player.y = home.1 * T; // over water, for the test only
    g.s.player.right = true; g.s.player.aim_world = true;
    let fish = g.p.item("raw-fish");
    for _ in 0..60 { let q = terrain::swim(home, g.s.world.tick); g.s.player.aim = (q.0, q.1); g.tick(); if g.fish().len() < n { break; } }
    assert_eq!((g.fish().len(), g.s.player.count(fish)), (n - 1, 5));
    g.s.player.right = false;
    let most = g.p.combat.player.health;
    g.s.player.harm = most / 2;
    g.s.player.hand = Stack::new(fish, 4);
    let tick = g.s.world.tick;
    assert!(g.use_hand());
    assert_eq!((g.s.player.harm, g.s.player.hand.n), (most / 2 - most * 80 / 250, 3));
    assert!(g.use_hand()); assert_eq!(g.s.player.hand.n, 3, "not twice in half a second"); let _ = tick;
}

#[test]
fn landfill_can_be_dug_out_again() {
    let mut g = flat();
    for y in 100..110 { for x in 100..110 { g.s.world.water[World::ix(x, y).unwrap()] = true; } }
    let l = g.p.item("landfill");
    g.s.player.x = 99 * T; g.s.player.y = 105 * T; g.s.player.aim = (102 * T, 105 * T); g.s.player.aim_world = true;
    g.s.player.hand = Stack::new(l, 10);
    let water = |g: &Game| g.s.world.water.iter().filter(|w| **w).count();
    g.s.player.left = true; g.drag_build(); g.s.player.left = false;
    let now = water(&g);
    assert!(now < 100);
    g.s.player.right = true; for _ in 0..5 { g.tick(); }
    assert_eq!(water(&g), 100);
}

#[test]
fn a_reactor_over_nine_hundred_degrees_goes_up_when_destroyed() {
    for (t, gone) in [(850, false), (950, true)] {
        let mut g = flat();
        let r = put(&mut g, "nuclear-reactor", 100, 100, 0);
        let far = put(&mut g, "steel-chest", 120, 102, 0);
        warm(&mut g, r, t);
        g.s.player.x = 200 * T;
        g.hurt_entity(r, millwright::combat::Harm::Physical, 100_000_000);
        assert!(g.s.world.get(r).is_none());
        run(&mut g, 100);
        assert_eq!(g.s.world.get(far).is_none(), gone, "at {t} degrees");
    }
}
