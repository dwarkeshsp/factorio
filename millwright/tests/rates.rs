//! Rates of the real game, from its wiki, measured in ours.
use millwright::{proto::*, sim::*, world::*};

fn flat() -> Game {
    let mut g = Game::new(Protos::base(), 1);
    let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version;
    g.s.world.ents = vec![None]; g.s.world.free.clear(); g.s.world.grid = vec![0; n]; g.s.world.water = vec![false; n]; g.s.world.ore = vec![Ore::default(); n]; g.s.world.version = v + 1;
    for t in 0..g.p.techs.len() { g.finish_tech(t); }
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
            let near: u64 = (0..SIZE * SIZE).filter(|k| { let (x, y) = (k % SIZE - 256, k / SIZE - 256); x.abs() < 70 && y.abs() < 70 }).map(|k| g.s.world.ore[k as usize]).filter(|o| o.n > 0 && o.item == i).map(|o| o.n as u64).sum();
            assert!(near > 20_000, "seed {seed}: {near} {ore}");
        }
        assert!((0..SIZE * SIZE).any(|k| { let (x, y) = (k % SIZE - 256, k / SIZE - 256); x.abs() < 80 && y.abs() < 80 && g.s.world.water[k as usize] }), "seed {seed} has no water nearby");
    }
}
