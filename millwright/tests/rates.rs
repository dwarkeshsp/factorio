//! Rates of the real game, from its wiki, measured in ours.
use millwright::{proto::*, sim::*, world::*};

fn flat() -> Game {
    let mut g = Game::new(Protos::base(), 1);
    let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version;
    g.s.world.ents = vec![None]; g.s.world.built.clear(); g.s.world.free.clear(); g.s.world.grid = vec![0; n]; g.s.world.water = vec![false; n]; g.s.world.ore = vec![Ore::default(); n]; g.s.world.version = v + 1;
    for t in 0..g.p.techs.len() { g.finish_tech(t); }
    // Everything known, without the research that speeds things up.
    g.s.research.drill_productivity_pct = 0; g.s.research.hand = 0; g.s.research.bulk_hand = 0; g.s.research.lab_speed_pct = 100;
    g
}
fn put(g: &mut Game, e: &str, x: i32, y: i32, dir: u8) -> u32 {
    let p = g.p.clone();
    let id = g.s.world.place_raw(&p, p.ent(e), x, y, dir);
    if p.ents[p.ent(e) as usize].kind == Kind::Pole { g.s.world.wire_up(&p, id); }
    id
}
fn fill(g: &mut Game, id: u32, item: &str, n: u32) { let i = g.p.item(item); g.insert(id, i, n, true); }
fn held(g: &Game, id: u32, item: &str) -> u32 { let i = g.p.item(item); let e = g.s.world.get(id).unwrap(); e.slots.iter().chain(&e.out).filter(|s| s.item == i).map(|s| s.n).sum() }
fn run(g: &mut Game, ticks: u32) { for _ in 0..ticks { g.tick(); } }
/// A power plant far enough away not to matter: pump, boiler, two engines, and a pole line to (x, y).
fn plant(g: &mut Game) {
    let p = g.p.clone();
    g.s.world.water[World::ix(10, 21).unwrap()] = true;
    put(g, "offshore-pump", 10, 20, 0);
    // Boiler lying east: water runs north to south along its west column, steam leaves east.
    let b = put(g, "boiler", 10, 17, 1);
    let (w, h) = World::dims(&p, p.ent("boiler"), 1);
    assert_eq!((w, h), (2, 3));
    put(g, "steam-engine", 12, 17, 1);
    put(g, "steam-engine", 17, 17, 1);
    put(g, "small-electric-pole", 16, 20, 0);
    fill(g, b, "coal", 50);
}
fn poles(g: &mut Game, x0: i32, x1: i32, y: i32) { let mut x = x0; while x <= x1 { put(g, "small-electric-pole", x, y, 0); x += 6; } }

#[test]
fn burner_drill_mines_a_quarter_per_second() {
    let mut g = flat();
    let ore = g.p.item("iron-ore");
    for y in 100..102 { for x in 100..102 { g.s.world.ore[World::ix(x, y).unwrap()] = Ore { item: ore, n: 1000 }; } }
    let d = put(&mut g, "burner-mining-drill", 100, 100, 0);
    let c = put(&mut g, "iron-chest", 100, 99, 0);
    fill(&mut g, d, "coal", 50);
    run(&mut g, 6001); // the last piece is handed over a tick after it is dug
    assert_eq!(held(&g, c, "iron-ore"), 25);
    // 150 kW for 100 s is 15 MJ, a little under four pieces of coal.
    assert_eq!(g.s.world.get(d).unwrap().fuel.n, 46);
}

#[test]
fn inserters_move_at_the_published_rates() {
    for (kind, per_second) in [("inserter", 0.86), ("long-handed-inserter", 1.25), ("fast-inserter", 2.5), ("burner-inserter", 0.79)] {
        let mut g = flat();
        plant(&mut g);
        poles(&mut g, 22, 100, 21);
        let r = if kind.starts_with("long") { 2 } else { 1 };
        let i = put(&mut g, kind, 99, 20, 1);
        let a = put(&mut g, "iron-chest", 99 - r, 20, 0);
        let b = put(&mut g, "iron-chest", 99 + r, 20, 0);
        g.s.research.hand = 0;
        fill(&mut g, a, "iron-plate", 1000);
        fill(&mut g, i, "coal", 5);
        run(&mut g, 600);
        let start = held(&g, b, "iron-plate");
        run(&mut g, 6000);
        let rate = (held(&g, b, "iron-plate") - start) as f64 / 100.0;
        assert!((rate - per_second).abs() < 0.02, "{kind}: {rate}/s, expected {per_second}");
    }
}

#[test]
fn belts_carry_fifteen_a_second() {
    let mut g = flat();
    let it = g.p.item("iron-plate");
    let ids: Vec<u32> = (0..40).map(|k| put(&mut g, "transport-belt", 100 + k, 100, 1)).collect();
    let mut out = 0;
    for t in 0..3000 {
        for l in 0..2 { millwright::belts::insert(&mut g.s.world.get_mut(ids[0]).unwrap().tracks[0].lanes[l], it, 0); }
        g.tick();
        for l in 0..2 { let lane = &mut g.s.world.get_mut(ids[39]).unwrap().tracks[0].lanes[l]; if lane.first().map_or(false, |x| x.1 > 200) { lane.remove(0); if t >= 1800 { out += 1; } } }
    }
    assert_eq!(out, 300); // 20 seconds
}

#[test]
fn full_belt_holds_eight_a_tile_and_nothing_is_lost_in_corners_and_splitters() {
    let mut g = flat();
    let it = g.p.item("coal");
    let first = put(&mut g, "transport-belt", 100, 100, 1);
    for x in 101..110 { put(&mut g, "transport-belt", x, 100, 1); }
    for y in 100..110 { put(&mut g, "transport-belt", 110, y, 2); }
    put(&mut g, "splitter", 110, 110, 2);
    for y in 111..120 { for x in 110..112 { put(&mut g, "transport-belt", x, y, 2); } }
    let a = put(&mut g, "underground-belt", 110, 120, 2);
    let b = put(&mut g, "underground-belt", 110, 125, 2);
    g.s.world.get_mut(b).unwrap().entrance = false;
    put(&mut g, "transport-belt", 110, 126, 2);
    let mut fed = 0;
    for _ in 0..6000 { for l in 0..2 { if millwright::belts::insert(&mut g.s.world.get_mut(first).unwrap().tracks[0].lanes[l], it, 0) { fed += 1; } } g.tick(); }
    assert_eq!(g.s.world.get(a).unwrap().pair, b);
    let on: usize = g.s.world.iter().flat_map(|e| &e.tracks).flat_map(|t| &t.lanes).map(|l| l.len()).sum();
    assert_eq!(on, fed);
    let end = g.s.world.at(110, 126).unwrap();
    assert_eq!(end.tracks[0].lanes[0].len() + end.tracks[0].lanes[1].len(), 8);
    let other = g.s.world.at(111, 119).unwrap();
    assert_eq!(other.tracks[0].lanes[0].len() + other.tracks[0].lanes[1].len(), 8, "splitter feeds both sides");
}

#[test]
fn splitter_shares_evenly() {
    let mut g = flat();
    let it = g.p.item("coal");
    let first = put(&mut g, "transport-belt", 100, 101, 0);
    put(&mut g, "splitter", 100, 100, 0);
    let ends: Vec<u32> = (0..2).map(|k| { put(&mut g, "transport-belt", 100 + k, 99, 0); put(&mut g, "iron-chest", 100 + k, 90, 0) }).collect();
    for k in 0..2 { for y in 92..99 { put(&mut g, "transport-belt", 100 + k, y, 0); } }
    let mut got = [0; 2];
    for _ in 0..3000 {
        for l in 0..2 { millwright::belts::insert(&mut g.s.world.get_mut(first).unwrap().tracks[0].lanes[l], it, 0); }
        g.tick();
        for k in 0..2 { let id = g.s.world.id_at(100 + k, 92); for l in 0..2 { let lane = &mut g.s.world.get_mut(id).unwrap().tracks[0].lanes[l]; if lane.first().map_or(false, |x| x.1 > 200) { lane.remove(0); got[k as usize] += 1; } } }
    }
    let _ = ends;
    assert!((got[0] as i32 - got[1] as i32).abs() <= 4, "{got:?}");
}

#[test]
fn side_loading_fills_one_lane() {
    let mut g = flat();
    let it = g.p.item("coal");
    for x in 100..110 { put(&mut g, "transport-belt", x, 100, 1); }
    let f = put(&mut g, "transport-belt", 105, 101, 0);
    for _ in 0..600 { for l in 0..2 { millwright::belts::insert(&mut g.s.world.get_mut(f).unwrap().tracks[0].lanes[l], it, 0); } g.tick(); }
    let e = g.s.world.at(109, 100).unwrap();
    // Joining an eastbound belt from the south fills its right-hand (south) lane only.
    assert_eq!((e.tracks[0].lanes[0].len(), e.tracks[0].lanes[1].len()), (0, 4));
}

#[test]
fn one_boiler_runs_two_engines_at_full_power() {
    let mut g = flat();
    plant(&mut g);
    poles(&mut g, 22, 160, 21);
    // Thirty working electric drills draw 2.7 MW from a 1.8 MW plant.
    let ore = g.p.item("iron-ore");
    for k in 0..30 { let x = 30 + k * 4; for y in 21..26 { for dx in 0..4 { g.s.world.ore[World::ix(x + dx, y).unwrap()] = Ore { item: ore, n: 5000 }; } } put(&mut g, "electric-mining-drill", x, 22, 2); put(&mut g, "iron-chest", x + 1, 25, 0); }
    run(&mut g, 1200);
    let (need, can) = g.s.power[0];
    assert_eq!(need, 30 * 90_000);
    let mut total = 0;
    for _ in 0..600 { g.tick(); total += g.s.power[0].1.min(g.s.power[0].0); }
    let mean = total / 600;
    assert!((mean - 1_800_000).abs() < 40_000, "mean output {mean} W (capacity {can})");
}

#[test]
fn furnace_and_assembler_times() {
    let mut g = flat();
    let f = put(&mut g, "stone-furnace", 200, 200, 0);
    fill(&mut g, f, "iron-ore", 50); fill(&mut g, f, "coal", 5);
    run(&mut g, 1921);
    assert_eq!(held(&g, f, "iron-plate"), 10); // 3.2 s each
    plant(&mut g);
    poles(&mut g, 22, 60, 21);
    let a = put(&mut g, "assembling-machine-1", 58, 22, 0);
    let r = g.p.recipe_for(g.p.item("automation-science-pack")).unwrap();
    millwright::ui::set_recipe(&mut g, a, r);
    fill(&mut g, a, "copper-plate", 100); fill(&mut g, a, "iron-gear-wheel", 100);
    run(&mut g, 300);
    let s = held(&g, a, "automation-science-pack");
    run(&mut g, 6000);
    assert_eq!(held(&g, a, "automation-science-pack") - s, 10); // 10 s each at half speed
}

#[test]
fn ten_labs_of_science() {
    let mut g = flat();
    plant(&mut g);
    poles(&mut g, 22, 60, 21);
    let l = put(&mut g, "lab", 58, 22, 0);
    fill(&mut g, l, "automation-science-pack", 10);
    let t = g.p.techs.iter().position(|t| t.id == "automation").unwrap();
    g.s.research.done[t] = false; g.s.research.progress[t] = 0; g.s.research.current = Some(t); g.s.research.lab_speed_pct = 100;
    run(&mut g, 5900);
    assert!(!g.s.research.done[t]);
    run(&mut g, 400);
    assert!(g.s.research.done[t]); // 10 packs, 10 s each
    assert_eq!(held(&g, l, "automation-science-pack"), 0);
}

#[test]
fn hand_crafting_makes_the_parts_it_needs() {
    let mut g = flat();
    let p = g.p.clone();
    g.s.player.inv = vec![Stack::default(); 80];
    g.s.player.add(&p, p.item("iron-plate"), 9);
    g.s.player.add(&p, p.item("stone"), 5);
    let r = p.recipe_for(p.item("burner-mining-drill")).unwrap();
    assert_eq!(g.craft(r, 5), 1);
    run(&mut g, 60 * 4 - 1); // furnace 0.5, gears 1.5, drill 2
    assert_eq!(g.s.player.count(p.item("burner-mining-drill")), 0);
    run(&mut g, 2);
    assert_eq!(g.s.player.count(p.item("burner-mining-drill")), 1);
    assert_eq!(g.s.player.count(p.item("iron-plate")), 0);
}

#[test]
fn same_seed_same_world_and_saves_resume_exactly() {
    let mk = || { let mut g = Game::new(Protos::base(), 7); g.s.player.keys = [false, true, true, false]; run(&mut g, 200); g };
    let (a, mut b) = (mk(), mk());
    let j = serde_json::to_string(&a.s).unwrap();
    assert!(j == serde_json::to_string(&b.s).unwrap());
    let mut c = Game::from_state(Protos::base(), serde_json::from_str(&j).unwrap());
    run(&mut b, 300); run(&mut c, 300);
    assert!(serde_json::to_string(&b.s).unwrap() == serde_json::to_string(&c.s).unwrap());
}

#[test]
fn every_seed_offers_a_start() {
    for seed in 1..=12 {
        let g = Game::new(Protos::base(), seed);
        for ore in ["iron-ore", "copper-ore", "coal", "stone"] {
            let i = g.p.item(ore);
            let near: u64 = (0..SIZE * SIZE).filter(|k| { let (x, y) = (k % SIZE - SIZE / 2, k / SIZE - SIZE / 2); x.abs() < 70 && y.abs() < 70 }).map(|k| g.s.world.ore[k as usize]).filter(|o| o.n > 0 && o.item == i).map(|o| o.n as u64).sum();
            assert!(near > 20_000, "seed {seed}: {near} {ore}");
        }
        assert!((0..SIZE * SIZE).any(|k| { let (x, y) = (k % SIZE - SIZE / 2, k / SIZE - SIZE / 2); x.abs() < 80 && y.abs() < 80 && g.s.world.water[k as usize] }), "seed {seed} has no water nearby");
    }
}

/// Full power anywhere, day and night: a charged accumulator topped up by the test itself.
fn grid(g: &mut Game, x: i32, y: i32) -> u32 { put(g, "substation", x, y, 0); put(g, "accumulator", x + 2, y, 0) }
fn go(g: &mut Game, cell: u32, ticks: u32) { for _ in 0..ticks { let k = g.s.world.built.iter().copied().filter(|i| g.s.world.get(*i).unwrap().p == g.s.world.get(cell).unwrap().p).collect::<Vec<_>>(); for i in k { g.s.world.get_mut(i).unwrap().energy = 5_000_000; } g.tick(); } }
fn many(g: &mut Game, x: i32, y: i32, n: i32) { for k in 0..n { put(g, "accumulator", x + k % 3 * 2, y - k / 3 * 2, 0); } }
fn set(g: &mut Game, id: u32, r: &str) { let r = g.p.recipe(r); millwright::ui::set_recipe(g, id, r); }
fn amount(g: &mut Game, id: u32, b: usize) -> i64 { g.refresh(); g.layout.segs[g.layout.seg_of.get(&(id, b)).unwrap()].amount / 1000 }
/// Put fluid into the network a pipe or tank belongs to.
fn pour(g: &mut Game, id: u32, fluid: &str, n: i64) { g.refresh(); let f = g.p.item(fluid); let s = g.layout.seg_of.get(&(id, 0)).unwrap(); let q = &mut g.layout.segs[s]; q.fluid = Some(f); q.amount = (n * 1000).min(q.cap); }

#[test]
fn oil_runs_from_the_well_to_plastic() {
    let mut g = flat();
    let p = g.p.clone();
    let cell = grid(&mut g, 100, 100);
    many(&mut g, 104, 100, 4);
    // Four wells at full yield feed one refinery's 20 a second twice over.
    for k in 0..4 { g.s.world.ore[World::ix(92 + k * 4, 107).unwrap()] = Ore { item: p.crude, n: 300 * 100 }; put(&mut g, "pumpjack", 91 + k * 4, 106, 2); }
    let jack = g.s.world.id_at(91, 106);
    // Facing south, a pumpjack's outlet is at the south-west.
    for x in 91..=104 { put(&mut g, "pipe", x, 109, 0); }
    let r = put(&mut g, "oil-refinery", 99, 110, 2);
    set(&mut g, r, "basic-oil-processing");
    // Turned about, its inputs are on the north side; petroleum leaves at the south-west.
    let c = put(&mut g, "chemical-plant", 97, 116, 0);
    set(&mut g, c, "plastic-bar");
    put(&mut g, "pipe", 99, 115, 0); put(&mut g, "pipe", 98, 115, 0); put(&mut g, "pipe", 97, 115, 0);
    fill(&mut g, c, "coal", 50);
    put(&mut g, "substation", 95, 116, 0); put(&mut g, "substation", 105, 113, 0);
    for id in [g.s.world.id_at(95, 116), g.s.world.id_at(105, 113)] { g.s.world.wire_up(&p, id); }
    go(&mut g, cell, 1800);
    assert_eq!(g.s.world.get(jack).unwrap().status, Status::Working);
    assert_eq!(g.s.world.get(r).unwrap().status, Status::Working);
    let (made, crude) = (g.s.stats.machine_made[p.item("petroleum-gas") as usize], g.s.stats.machine_made[p.crude as usize]);
    go(&mut g, cell, 3000);
    // One basic craft every 5 s makes 45 petroleum; four jacks make 40 crude a second.
    assert_eq!(g.s.stats.machine_made[p.item("petroleum-gas") as usize] - made, 450);
    assert!((g.s.stats.machine_made[p.crude as usize] - crude).abs_diff(2000) <= 40);
    assert!(held(&g, c, "plastic-bar") >= 20);
    assert!(g.s.stats.firsts.contains_key("made:plastic-bar"));
}

/// In public blueprints chemical plants with one fluid are fed at the left opening as often as at the right.
#[test]
fn a_chemical_plant_takes_its_only_fluid_at_either_opening() {
    for side in [0, 2] {
        let mut g = flat();
        let p = g.p.clone();
        let cell = grid(&mut g, 100, 100);
        many(&mut g, 104, 100, 2);
        let c = put(&mut g, "chemical-plant", 97, 116, 0);
        set(&mut g, c, "plastic-bar");
        let t = put(&mut g, "pipe", 97 + side, 115, 0);
        g.s.world.get_mut(t).unwrap().fl[0] = (p.item("petroleum-gas"), 100_000);
        fill(&mut g, c, "coal", 50);
        put(&mut g, "substation", 95, 116, 0); put(&mut g, "substation", 105, 113, 0);
        for id in [g.s.world.id_at(95, 116), g.s.world.id_at(105, 113)] { g.s.world.wire_up(&p, id); }
        go(&mut g, cell, 600);
        assert!(held(&g, c, "plastic-bar") >= 4, "fed at opening {side}");
    }
}

#[test]
fn advanced_oil_makes_three_fluids_and_stops_when_one_backs_up() {
    let mut g = flat();
    let p = g.p.clone();
    let cell = grid(&mut g, 100, 96);
    many(&mut g, 104, 96, 3);
    let r = put(&mut g, "oil-refinery", 100, 100, 0);
    set(&mut g, r, "advanced-oil-processing");
    let water = put(&mut g, "storage-tank", 99, 105, 0); // its top-left opening faces north under x = 99
    let _ = water;
    let e = g.s.world.get(r).unwrap().clone();
    let at: Vec<_> = millwright::layout::ports(&p, &e);
    // Inputs at the south: water, then crude. Outputs at the north: heavy, light, petroleum.
    assert_eq!(at, vec![(0, 101, 104, 2), (1, 103, 104, 2), (2, 100, 100, 0), (3, 102, 100, 0), (4, 104, 100, 0)]);
    for (id, f) in [(0usize, "water"), (1, "crude-oil")] { g.s.world.get_mut(r).unwrap().fl[id] = (p.item(f), 200_000); }
    go(&mut g, cell, 310);
    let e = g.s.world.get(r).unwrap();
    assert_eq!((e.fl[2].1, e.fl[3].1, e.fl[4].1), (25_000, 45_000, 55_000));
    go(&mut g, cell, 900);
    // With nowhere to go, a second craft is the last.
    let e = g.s.world.get(r).unwrap();
    assert_eq!((e.fl[2].1, e.status), (50_000, Status::OutputFull));
    // Its status names what is in the way: with room for the others, only petroleum.
    { let e = g.s.world.get_mut(r).unwrap(); e.fl[2].1 = 0; e.fl[3].1 = 0; }
    g.tick();
    let said = g.status_text(g.s.world.get(r).unwrap());
    assert!(said.starts_with("Output full: petroleum gas"), "{said}");
}

#[test]
fn pipes_never_mix_two_fluids() {
    let mut g = flat();
    let a = put(&mut g, "storage-tank", 100, 100, 0);
    let b = put(&mut g, "storage-tank", 106, 100, 0);
    pour(&mut g, a, "water", 1000);
    pour(&mut g, b, "crude-oil", 1000);
    // A pipe run from the first tank's south-east opening to just short of the second tank.
    for x in 103..105 { put(&mut g, "pipe", x, 102, 0); }
    g.refresh();
    let p = g.p.clone();
    let probe = |x, y| Ent { p: p.ent("pipe"), x, y, w: 1, h: 1, fl: vec![(0, 0)], ..Ent::default() };
    assert!(millwright::layout::would_mix(&g.s.world, &p, &g.layout, &probe(105, 102)).is_none());
    for y in 100..102 { put(&mut g, "pipe", 105, y, 0); }
    g.refresh();
    assert!(millwright::layout::would_mix(&g.s.world, &p, &g.layout, &probe(105, 102)).is_some());
    let left = (amount(&mut g, a, 0), amount(&mut g, b, 0));
    assert!(left.0 >= 999 && left.1 >= 999, "{left:?}");
}

#[test]
fn a_solar_plant_carries_its_load_through_the_night() {
    let mut g = flat();
    // Published ratio: 25 panels and 21 accumulators for a steady 1 MW or so (42 kW a panel).
    for k in 0..4 { put(&mut g, "substation", 100 + k * 17, 100, 0); let i = g.s.world.id_at(100 + k * 17, 100); let p = g.p.clone(); g.s.world.wire_up(&p, i); }
    for k in 0..25 { put(&mut g, "solar-panel", 94 + (k % 13) * 3, 103 + k / 13 * 3, 0); }
    for k in 0..21 { put(&mut g, "accumulator", 94 + k * 2, 97, 0); }
    // Three radars and two lamps' worth: 0.9 MW, then up to just over what the panels average.
    for k in 0..3 { put(&mut g, "radar", 94 + k * 3, 93, 0); }
    run(&mut g, DAY as u32);
    let mut worst = 1000;
    for _ in 0..DAY { g.tick(); let (need, can) = g.s.power[0]; worst = worst.min(can * 1000 / need); }
    assert!(worst >= 1000, "{worst}");
    // One radar more than the panels can carry on average drains the accumulators before dawn.
    put(&mut g, "radar", 94 + 9, 93, 0);
    for _ in 0..DAY { g.tick(); let (need, can) = g.s.power[0]; worst = worst.min(can * 1000 / need); }
    assert!(worst < 1000, "{worst}");
}

#[test]
fn modules_and_beacons_change_speed_power_and_yield() {
    let mut g = flat();
    let p = g.p.clone();
    let cell = grid(&mut g, 100, 96);
    many(&mut g, 104, 96, 8);
    let a = put(&mut g, "assembling-machine-3", 100, 100, 0);
    set(&mut g, a, "iron-gear-wheel");
    fill(&mut g, a, "productivity-module-3", 4);
    g.refresh();
    assert_eq!(g.fx(a), Effect { speed: -60, power: 320, productivity: 40, pollution: 40 });
    fill(&mut g, a, "iron-plate", 100);
    go(&mut g, cell, 7200);
    // 100 plates make 50 gears, and four in ten crafts a free one more.
    assert_eq!(g.s.stats.machine_made[p.item("iron-gear-wheel") as usize], 70);
    let b = put(&mut g, "beacon", 96, 100, 0);
    let s = p.item("speed-module-3");
    g.insert(b, s, 2, true);
    g.refresh();
    assert_eq!(g.fx(a).speed, -60 + 150);
    assert_eq!(g.insert(b, p.item("productivity-module"), 1, true), 0);
    // Not for things that are not parts of something else.
    set(&mut g, a, "iron-chest");
    assert!(g.s.world.get(a).unwrap().mods.iter().all(|m| m.n == 0));
}

#[test]
fn inserters_stock_a_machine_as_the_real_ones_do() {
    let mut g = flat();
    let cell = grid(&mut g, 100, 96);
    many(&mut g, 104, 96, 3);
    let a = put(&mut g, "assembling-machine-1", 100, 100, 0);
    set(&mut g, a, "automation-science-pack"); // 5 s: the least stock, two crafts
    let c = put(&mut g, "iron-chest", 98, 101, 0);
    put(&mut g, "inserter", 99, 101, 1);
    fill(&mut g, c, "copper-plate", 100);
    go(&mut g, cell, 1200);
    assert_eq!(held(&g, a, "copper-plate"), 2);
    let b = put(&mut g, "assembling-machine-3", 108, 100, 0);
    set(&mut g, b, "copper-cable"); // 0.5 s at 1.25: three finish within a swing, so four in stock
    let c = put(&mut g, "iron-chest", 106, 101, 0);
    put(&mut g, "bulk-inserter", 107, 101, 1);
    fill(&mut g, c, "copper-plate", 400);
    g.s.research.bulk_hand = 0;
    for _ in 0..600 { go(&mut g, cell, 1); assert!(held(&g, b, "copper-plate") <= 5); }
}

#[test]
fn bulk_inserters_move_whole_handfuls() {
    let mut g = flat();
    let cell = grid(&mut g, 100, 96);
    let a = put(&mut g, "steel-chest", 100, 100, 0);
    let i = put(&mut g, "bulk-inserter", 101, 100, 1);
    let b = put(&mut g, "steel-chest", 102, 100, 0);
    fill(&mut g, a, "iron-plate", 4800);
    g.s.research.bulk_hand = 10;
    go(&mut g, cell, 600);
    let n = held(&g, b, "iron-plate");
    assert_eq!(g.hand_size(&g.p.ents[g.s.world.get(i).unwrap().p as usize]), 12);
    go(&mut g, cell, 2400);
    let rate = (held(&g, b, "iron-plate") - n) as f64 / 40.0;
    assert!((27.0..=30.5).contains(&rate), "{rate}/s"); // the wiki measures 27.7
}

#[test]
fn a_rocket_can_be_built_and_launched() {
    let mut g = flat();
    let cell = grid(&mut g, 100, 96);
    many(&mut g, 104, 96, 12);
    let near = put(&mut g, "substation", 110, 107, 0);
    many(&mut g, 112, 107, 9);
    let q = g.p.clone(); g.s.world.wire_up(&q, near);
    let s = put(&mut g, "rocket-silo", 100, 100, 0);
    let p = g.p.clone();
    assert!(!g.launch(s));
    for _ in 0..100 { for i in ["low-density-structure", "processing-unit", "rocket-fuel"] { let k = p.item(i); let e = held(&g, s, i); if e < 20 { g.insert(s, k, 20 - e, true); } } go(&mut g, cell, 190); }
    assert!(g.s.world.get(s).unwrap().phase >= Game::PARTS);
    // It goes only with something to carry and somewhere for what comes back.
    assert!(!g.launch(s));
    fill(&mut g, s, "satellite", 1);
    assert!(!g.launch(s));
    let pad = put(&mut g, "cargo-landing-pad", 130, 130, 0);
    assert_eq!(g.s.world.blocked(&p, p.ent("cargo-landing-pad"), 150, 150, 0), Some("There can be only one landing pad"));
    // Meanwhile the silo works on the next rocket.
    for _ in 0..10 { for i in ["low-density-structure", "processing-unit", "rocket-fuel"] { let k = p.item(i); let e = held(&g, s, i); if e < 20 { g.insert(s, k, 20 - e, true); } } go(&mut g, cell, 190); }
    let more = g.s.world.get(s).unwrap().phase;
    assert!(more > 105, "{more}");
    assert_eq!(g.status_text(g.s.world.get(s).unwrap()), "Rocket ready to launch. Also building the next one");
    let score = millwright::score::Score::new(&p);
    assert!(score.now(&g) < 10_000.0);
    assert!(g.launch(s));
    // The score goes on past the first rocket, by the parts of the next.
    let (one, made) = (score.now(&g), g.s.stats.machine_made[p.item("rocket-part") as usize]);
    println!("a part is worth {:.2} points, a satellite {:.0}", (one - 10_000.0) / (made - 100) as f64, { g.s.stats.rockets = 2; let x = score.now(&g); g.s.stats.rockets = 1; x - 10_000.0 - (one - 10_000.0) / (made - 100) as f64 * 100.0 });
    assert!(one > 10_000.0 && made > 100);
    assert_eq!((g.s.stats.rockets, g.s.world.get(s).unwrap().phase), (1, more - 100));
    go(&mut g, cell, Game::BACK - 60);
    assert_eq!(held(&g, pad, "space-science-pack"), 0);
    go(&mut g, cell, 120);
    assert_eq!(held(&g, pad, "space-science-pack"), 1000);
    // Machines take from the pad but never fill it.
    assert_eq!(g.insert(pad, p.item("iron-plate"), 5, false), 0);
    assert!(g.s.stats.firsts.contains_key("rocket"));
}

#[test]
fn every_technology_can_be_reached_and_every_part_made() {
    let p = Protos::base();
    let mut known: Vec<bool> = p.recipes.iter().map(|r| r.enabled).collect();
    let mut done = vec![false; p.techs.len()];
    let mut have: Vec<bool> = p.items.iter().map(|i| ["wood", "coal", "stone", "iron-ore", "copper-ore", "crude-oil", "water", "steam", "uranium-ore", "raw-fish"].contains(&i.id.as_str())).collect();
    loop {
        let mut more = false;
        for (i, r) in p.recipes.iter().enumerate() {
            // Something that can make it must itself be made.
            let maker = r.hand || p.ents.iter().any(|e| e.crafts.contains(&r.cat) && e.item.map_or(false, |x| have[x as usize]));
            if known[i] && maker && r.ingr.iter().all(|x| have[x.0 as usize]) { for x in &r.products { if !have[x.0 as usize] { have[x.0 as usize] = true; more = true; } } }
        }
        // Space science comes back from a rocket with a satellite.
        if ["rocket-silo", "rocket-part", "satellite", "cargo-landing-pad"].iter().all(|i| have[p.item(i) as usize]) { let k = p.item("space-science-pack") as usize; more |= !have[k]; have[k] = true; }
        // A reactor leaves its fuel cells behind.
        if have[p.item("uranium-fuel-cell") as usize] && have[p.item("nuclear-reactor") as usize] { let k = p.item("depleted-uranium-fuel-cell") as usize; more |= !have[k]; have[k] = true; }
        let lab = have[p.item("lab") as usize];
        for (i, t) in p.techs.iter().enumerate() {
            let paid = match t.trigger { Some((k, _)) => have[k as usize], None => lab && t.packs.iter().all(|k| have[*k as usize]) };
            if !done[i] && paid && t.prereqs.iter().all(|q| done[*q]) { done[i] = true; more = true; for u in &t.unlocks { known[*u] = true; } }
        }
        if !more { break; }
    }
    let left: Vec<&str> = p.techs.iter().enumerate().filter(|(i, _)| !done[*i]).map(|(_, t)| t.id.as_str()).collect();
    assert!(left.is_empty(), "{left:?}");
    let left: Vec<&str> = p.items.iter().enumerate().filter(|(i, t)| !have[*i] && t.like.is_none() && t.id != "pistol").map(|(_, t)| t.id.as_str()).collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn a_save_with_things_on_the_ground_loads() {
    let mut s = millwright::session::Session::new(include_str!("../data/base.json"), 3).unwrap();
    let at = s.g.s.world.start;
    let coal = s.g.p.item("coal");
    s.g.s.world.ground.insert(at, coal);
    let text = s.save();
    let mut t = millwright::session::Session::load(&text).unwrap();
    assert_eq!(t.g.s.world.ground.get(&at), Some(&coal));
    s.run(100); t.run(100);
    assert!(s.save() == t.save());
}

#[test]
fn floors_speed_walking_and_landfill_makes_land() {
    let mut g = flat();
    let p = g.p.clone();
    let start = (g.s.player.x, g.s.player.y);
    let walk = |g: &mut Game| { g.s.player.x = start.0; g.s.player.y = start.1; g.s.player.keys = [false, true, false, false]; run(g, 60); g.s.player.keys = [false; 4]; g.s.player.x - start.0 };
    let bare = walk(&mut g);
    let (tx, ty) = (start.0 / T, start.1 / T);
    for (item, pct) in [("stone-brick", 130), ("concrete", 140), ("refined-concrete", 150)] {
        for x in tx - 2..tx + 40 { g.s.world.floor.insert((x, ty), p.item(item)); }
        let k = walk(&mut g) * 100 / bare;
        assert!((pct - 3..=pct + 1).contains(&k), "{item} {k}");
    }
    g.s.player.x = start.0; g.s.player.y = start.1;
    // Four tiles of water under the brush take four landfill, and floors come up again.
    for y in 0..2 { for x in 0..2 { g.s.world.water[World::ix(tx + 3 + x, ty + y).unwrap()] = true; } }
    let aim = ((tx + 4) * T, (ty + 1) * T);
    let press = |g: &mut Game, item: &str, right: bool| { g.s.player.hand = Stack::new(p.item(item), 10); g.s.player.aim = aim; g.s.player.aim_world = true; if right { g.s.player.right = true } else { g.s.player.left = true }; run(g, 3); g.s.player.left = false; g.s.player.right = false; g.s.player.hand.n };
    assert_eq!(press(&mut g, "landfill", false), 6);
    assert!(!g.s.world.is_water(tx + 3, ty));
    assert_eq!(press(&mut g, "concrete", false), 6);
    assert_eq!(g.s.world.floor.get(&(tx + 4, ty + 1)), Some(&p.item("concrete")));
    press(&mut g, "concrete", true);
    assert_eq!(g.s.world.floor.get(&(tx + 4, ty + 1)), None);
}

#[test]
fn mirrored_machines_swap_their_openings() {
    let p = Protos::base();
    let e = |id: &str, dir, flip| Ent { p: p.ent(id), x: 10, y: 10, dir, flip, recipe: None, ..Ent::default() };
    let spots = |e: &Ent| { let mut v: Vec<_> = millwright::layout::openings(&p, e).into_iter().map(|o| (o.0 - 10, o.1 - 10, o.2, o.4)).collect(); v.sort(); v };
    for id in ["oil-refinery", "chemical-plant", "pumpjack", "storage-tank"] {
        let n = p.ents[p.ent(id) as usize].w;
        for dir in 0..4 { for flip in [false, true] { for vertical in [false, true] {
            if id == "storage-tank" && flip { continue; }
            let (d, f) = millwright::layout::mirrored(&p, p.ent(id), dir, flip, vertical);
            let mut want: Vec<_> = spots(&e(id, dir, flip)).into_iter().map(|(x, y, d, o)| if vertical { (x, n - 1 - y, if d % 2 == 0 { (d + 2) % 4 } else { d }, o) } else { (n - 1 - x, y, if d % 2 == 1 { (d + 2) % 4 } else { d }, o) }).collect();
            want.sort();
            assert_eq!(spots(&e(id, d, f)), want, "{id} {dir} {flip} {vertical}");
        } } }
    }
}

#[test]
fn losing_power_is_announced_once() {
    let mut g = flat();
    let cell = grid(&mut g, 100, 96);
    let far = put(&mut g, "substation", 100, 110, 0);
    let p = g.p.clone(); g.s.world.wire_up(&p, far);
    for k in 0..3 { put(&mut g, "radar", 102 + k * 3, 106, 0); }
    go(&mut g, cell, 180);
    let said = |g: &Game| g.messages.iter().filter(|m| m.0.contains("lost power")).map(|m| m.0.clone()).collect::<Vec<_>>();
    assert!(said(&g).is_empty(), "{:?}", said(&g));
    g.s.world.remove(far);
    go(&mut g, cell, 180);
    assert!(said(&g).len() == 1 && said(&g)[0].starts_with("3 machines have lost power"), "{:?}", said(&g));
}

#[test]
fn a_second_hand_never_stays_stuck_at_a_laboratory() {
    // Two inserters feed one laboratory with packs that the research under way does not use.
    let mut g = flat();
    let cell = grid(&mut g, 100, 96);
    many(&mut g, 104, 96, 3);
    let p = g.p.clone();
    let l = put(&mut g, "lab", 100, 100, 0);
    // It lacks one of two: both hands set out to bring it.
    fill(&mut g, l, "logistic-science-pack", 1);
    let mut hands = vec![];
    for x in [100, 102] { let c = put(&mut g, "wooden-chest", x, 98, 0); fill(&mut g, c, "logistic-science-pack", 20); hands.push(put(&mut g, "inserter", x, 99, 2)); }
    let t = p.techs.iter().position(|t| t.id == "automation").unwrap();
    g.s.research.done[t] = false; g.s.research.progress[t] = 0; g.s.research.current = Some(t);
    go(&mut g, cell, 900);
    let n = held(&g, l, "logistic-science-pack");
    assert_eq!(n, 3);
    for i in hands { assert_eq!(g.s.world.get(i).unwrap().held.n, 0); }
}

#[test]
fn low_power_names_boilers_without_fuel() {
    let mut g = flat();
    plant(&mut g);
    poles(&mut g, 22, 60, 21);
    let l = put(&mut g, "electric-furnace", 58, 22, 0);
    fill(&mut g, l, "iron-ore", 50);
    run(&mut g, 300);
    let say = |g: &Game| g.status_text(g.s.world.get(l).unwrap());
    assert_eq!(say(&g), "Working");
    let b = g.s.world.ents.iter().flatten().find(|e| g.p.ents[e.p as usize].kind == Kind::Boiler).unwrap().id;
    { let e = g.s.world.get_mut(b).unwrap(); e.fuel = Stack::default(); e.energy = 0; }
    run(&mut g, 9000);
    assert_eq!(say(&g), "No power. The boiler is out of fuel");
}

/// Items a second from a chest onto an empty belt, as measured in 2.0 on the wiki's page "Inserters".
#[test]
fn inserters_wait_for_the_belt_to_move_on() {
    for (kind, hand, bulk, belt, per_second) in [
        ("inserter", 0, 0, "transport-belt", 0.85), ("inserter", 1, 0, "transport-belt", 1.7), ("inserter", 2, 0, "transport-belt", 2.3), ("inserter", 2, 0, "fast-transport-belt", 2.45), ("inserter", 2, 0, "express-transport-belt", 2.5),
        ("long-handed-inserter", 2, 0, "transport-belt", 3.1), ("fast-inserter", 2, 0, "transport-belt", 5.62), ("bulk-inserter", 0, 10, "transport-belt", 6.93), ("bulk-inserter", 0, 10, "fast-transport-belt", 11.23), ("bulk-inserter", 0, 10, "express-transport-belt", 14.4)] {
        let mut g = flat();
        put(&mut g, "small-electric-pole", 100, 17, 0);
        for k in 0..9 { let a = put(&mut g, "accumulator", 101 + 2 * (k % 3), 10 + 2 * (k / 3), 0); g.s.world.get_mut(a).unwrap().energy = 5_000_000; }
        put(&mut g, "substation", 101, 16, 0);
        g.s.research.hand = hand; g.s.research.bulk_hand = bulk;
        let r = if kind.starts_with("long") { 2 } else { 1 };
        put(&mut g, kind, 100, 20, 1);
        let a = put(&mut g, "steel-chest", 100 - r, 20, 0);
        for y in 14..=20 { put(&mut g, belt, 100 + r, y, 0); }
        for s in g.s.world.get_mut(a).unwrap().slots.iter_mut() { *s = Stack::new(0, 0); }
        let it = g.p.item("iron-plate");
        let mut out = 0;
        for t in 0..4200 {
            if t % 60 == 0 { g.insert(a, it, 500, true); }
            g.tick();
            let end = g.s.world.id_at(100 + r, 14);
            for l in 0..2 { let lane = &mut g.s.world.get_mut(end).unwrap().tracks[0].lanes[l]; while lane.first().map_or(false, |x| x.1 > 150) { lane.remove(0); if t >= 600 { out += 1; } } }
        }
        let rate = out as f64 / 60.0;
        assert!((rate / per_second - 1.0).abs() < 0.05, "{kind} hand {hand}/{bulk} to {belt}: {rate}/s, the wiki has {per_second}");
    }
}
