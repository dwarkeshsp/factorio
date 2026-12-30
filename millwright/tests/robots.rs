//! Construction and logistic robots at work, on an empty flat field.
use millwright::{combat::Harm, plans::*, robots::*, session::*, world::*};

const C: i32 = SIZE / 2;
fn field() -> Session {
    let mut s = Session::new(include_str!("../data/base.json"), 1).unwrap();
    let g = &mut s.g;
    let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version;
    g.s.world.ents = vec![None]; g.s.world.free.clear(); g.s.world.built.clear(); g.s.world.grid = vec![0; n]; g.s.world.water = vec![false; n]; g.s.world.ore = vec![Ore::default(); n]; g.s.world.version = v + 1;
    g.s.combat.nests.clear(); g.s.combat.worms.clear(); g.s.combat.units.clear();
    for c in &mut g.s.world.charted { *c = true; }
    for t in 0..g.p.techs.len() { g.finish_tech(t); }
    // Without the research into speed and cargo, for numbers as they are at first.
    g.s.robots.speed_pct = 0; g.s.robots.cargo = 0;
    s
}
/// Build something, by tiles from the middle of the map.
fn put(s: &mut Session, id: &str, x: i32, y: i32) -> u32 { let p = s.g.p.clone(); let e = s.g.s.world.place_raw(&p, p.ent(id), C + x, C + y, 0); s.g.refresh(); e }
fn fill(s: &mut Session, e: u32, item: &str, n: u32) { let i = s.g.p.item(item); assert_eq!(s.g.insert(e, i, n, true), n); }
fn port(s: &mut Session, x: i32, y: i32, robots: &[(&str, u32)]) -> u32 { let e = put(s, "roboport", x, y); s.g.s.world.get_mut(e).unwrap().energy = 100_000_000; for (i, n) in robots { fill(s, e, i, *n); } e }
fn count(s: &Session, e: u32, item: &str) -> u32 { let i = s.g.p.item(item); s.g.s.world.get(e).unwrap().slots.iter().filter(|k| k.n > 0 && k.item == i).map(|k| k.n).sum() }
fn name(s: &Session, x: i32, y: i32) -> String { s.g.s.world.at(C + x, C + y).map_or(String::new(), |e| s.g.p.ents[e.p as usize].id.clone()) }
fn plan(s: &Session, id: &str, x: i32, y: i32, dir: u8) -> Ghost { Ghost { p: s.g.p.ent(id), x: C + x, y: C + y, dir, entrance: true, set: Settings::default(), mods: vec![], flip: false, ties: vec![], strung: false } }
fn ask(s: &mut Session, e: u32, list: &[(&str, u32)]) { let v = list.iter().map(|(i, n)| (s.g.p.item(i), *n)).collect(); s.g.s.world.get_mut(e).unwrap().setup.asks = v; }
/// Run until all robots are back inside, or fail.
fn settle(s: &mut Session, most: u32) -> u32 { for t in 0..most { s.run(1); if t > 12 && s.g.s.robots.list.is_empty() { return t; } } panic!("robots still out: {:?}", s.g.s.robots.list) }

#[test]
fn robots_build_what_is_planned_with_its_settings_and_modules() {
    let mut s = field();
    let q = port(&mut s, 0, 0, &[("construction-robot", 10)]);
    let c = put(&mut s, "passive-provider-chest", 6, 0);
    fill(&mut s, c, "transport-belt", 30); fill(&mut s, c, "assembling-machine-2", 1); fill(&mut s, c, "speed-module", 2); fill(&mut s, c, "small-electric-pole", 2);
    for x in 0..20 { let g = plan(&s, "transport-belt", x, 20, 1); s.g.place_ghost(g, 0); }
    let mut g = plan(&s, "assembling-machine-2", 5, 30, 0);
    let gear = s.g.p.recipe("iron-gear-wheel") as u16;
    g.set.recipe = Some(gear); g.mods = vec![s.g.p.item("speed-module"); 2];
    s.g.place_ghost(g, 0);
    for x in [0, 5] { let g = plan(&s, "small-electric-pole", x, 24, 0); s.g.place_ghost(g, 0); }
    // One plan is out of reach and stays a plan.
    let g = plan(&s, "transport-belt", 80, 0, 1); s.g.place_ghost(g, 0);
    settle(&mut s, 6000);
    for x in 0..20 { let e = s.g.s.world.at(C + x, C + 20).expect("a belt"); assert_eq!(e.dir, 1); }
    let e = s.g.s.world.at(C + 5, C + 30).unwrap();
    assert_eq!(e.recipe, Some(gear)); assert!(e.mods.iter().all(|m| m.n == 1), "both modules are in");
    assert_eq!(s.g.s.world.at(C, C + 24).unwrap().wires.len(), 1, "the poles are wired to each other");
    assert_eq!((count(&s, c, "transport-belt"), count(&s, c, "speed-module"), count(&s, q, "construction-robot")), (10, 0, 10));
    assert_eq!(s.g.s.player.plans.ghosts.len(), 1);
}

#[test]
fn marked_things_go_to_storage_and_upgrades_bring_back_the_old_one() {
    let mut s = field();
    port(&mut s, 0, 0, &[("construction-robot", 10)]);
    let st = put(&mut s, "storage-chest", 6, 0);
    let pp = put(&mut s, "passive-provider-chest", 7, 0); fill(&mut s, pp, "fast-transport-belt", 5);
    let old = put(&mut s, "iron-chest", 15, 15); fill(&mut s, old, "iron-plate", 23);
    put(&mut s, "tree", 18, 15); put(&mut s, "transport-belt", 10, 10);
    let mut s2 = Session::load(&s.save()).unwrap();
    for s in [&mut s, &mut s2] {
        assert!(s.g.use_tool(Tool::Decon, false, (C + 15, C + 15), (C + 18, C + 15)).is_none());
        s.g.use_tool(Tool::Upgrade, false, (C + 10, C + 10), (C + 10, C + 10));
        settle(s, 6000);
        assert_eq!((name(s, 15, 15), name(s, 18, 15), name(s, 10, 10)), (String::new(), String::new(), "fast-transport-belt".into()));
        assert_eq!((count(s, st, "iron-plate"), count(s, st, "iron-chest"), count(s, st, "wood"), count(s, st, "transport-belt")), (23, 1, 4, 1));
    }
}

#[test]
fn without_a_storage_chest_marked_things_stay_and_the_player_is_told() {
    let mut s = field();
    port(&mut s, 0, 0, &[("construction-robot", 2)]);
    put(&mut s, "iron-chest", 15, 15);
    s.g.use_tool(Tool::Decon, false, (C + 15, C + 15), (C + 15, C + 15));
    s.run(300);
    assert_eq!(name(&s, 15, 15), "iron-chest");
    assert!(s.g.news.iter().any(|n| n.0.contains("storage chest")), "{:?}", s.g.news);
}

#[test]
fn damage_is_mended_with_packs_and_what_is_destroyed_is_built_again() {
    let mut s = field();
    let q = port(&mut s, 0, 0, &[("construction-robot", 4), ("repair-pack", 10)]);
    let c = put(&mut s, "storage-chest", 6, 0); fill(&mut s, c, "steel-chest", 1);
    let a = put(&mut s, "assembling-machine-1", 10, 10);
    s.g.hurt_entity(a, Harm::Physical, 250_000);
    let b = put(&mut s, "steel-chest", 14, 10);
    s.g.s.world.get_mut(b).unwrap().setup.limit = Some(3);
    s.g.hurt_entity(b, Harm::Physical, 9_000_000);
    assert_eq!(name(&s, 14, 10), "");
    settle(&mut s, 6000);
    assert!(s.g.s.world.hurt.is_empty());
    assert_eq!(name(&s, 14, 10), "steel-chest");
    assert_eq!(s.g.s.world.at(C + 14, C + 10).unwrap().setup.limit, Some(3), "it keeps its settings");
    // 250 health is most of one pack.
    let left = count(&s, q, "repair-pack"); assert!(left == 9 || left == 10, "{left} packs left");
    // Before the technology nothing is left behind.
    s.g.s.robots.leaves = false;
    s.g.hurt_entity(a, Harm::Physical, 9_000_000);
    assert!(s.g.s.player.plans.ghosts.is_empty());
}

#[test]
fn chests_are_served_in_the_right_order() {
    let mut s = field();
    port(&mut s, 0, 0, &[("logistic-robot", 20)]);
    let r = put(&mut s, "requester-chest", 10, 0);
    let (pp, st, ac, bu) = (put(&mut s, "passive-provider-chest", 10, 2), put(&mut s, "storage-chest", 10, 8), put(&mut s, "active-provider-chest", 10, 12), put(&mut s, "buffer-chest", 10, 4));
    for (c, n) in [(pp, 50), (st, 10), (ac, 10), (bu, 30)] { fill(&mut s, c, "iron-plate", n); }
    ask(&mut s, r, &[("iron-plate", 40)]);
    settle(&mut s, 20_000);
    assert_eq!(count(&s, r, "iron-plate"), 40);
    assert_eq!((count(&s, bu, "iron-plate"), count(&s, pp, "iron-plate") + count(&s, st, "iron-plate"), count(&s, ac, "iron-plate")), (30, 30, 0), "buffers are left alone and the active provider is emptied");
    // Allowed to, it draws on the buffer too.
    for c in [pp, st] { for k in &mut s.g.s.world.get_mut(c).unwrap().slots { k.n = 0; } }
    s.g.s.world.get_mut(r).unwrap().setup.from_buffers = true;
    ask(&mut s, r, &[("iron-plate", 60)]);
    settle(&mut s, 20_000);
    assert_eq!((count(&s, r, "iron-plate"), count(&s, bu, "iron-plate")), (60, 10));
    // A requester that wants rid of the rest has it taken to storage.
    ask(&mut s, r, &[("iron-plate", 5)]);
    s.g.s.world.get_mut(r).unwrap().setup.trash = true;
    settle(&mut s, 20_000);
    assert_eq!((count(&s, r, "iron-plate"), count(&s, st, "iron-plate")), (5, 55));
}

#[test]
fn storage_goes_by_its_filter_and_cargo_research_fills_the_robots() {
    let mut s = field();
    port(&mut s, 0, 0, &[("logistic-robot", 5)]);
    let ac = put(&mut s, "active-provider-chest", 10, 0); fill(&mut s, ac, "iron-plate", 9); fill(&mut s, ac, "coal", 4);
    let (a, b) = (put(&mut s, "storage-chest", 12, 0), put(&mut s, "storage-chest", 14, 0));
    let coal = s.g.p.item("coal"); s.g.s.world.get_mut(b).unwrap().setup.filters = vec![coal];
    s.g.s.robots.cargo = 3;
    s.run(12);
    assert!(s.g.s.robots.list.iter().any(|r| matches!(r.job, Job::Fetch { n: 4, .. })));
    settle(&mut s, 5000);
    assert_eq!((count(&s, a, "iron-plate"), count(&s, a, "coal"), count(&s, b, "coal")), (9, 0, 4));
}

#[test]
fn robots_fly_and_charge_by_the_numbers() {
    let mut s = field();
    let q = port(&mut s, 0, 0, &[("logistic-robot", 1)]);
    let (a, b) = (put(&mut s, "passive-provider-chest", 2, -20), put(&mut s, "requester-chest", 2, 22));
    fill(&mut s, a, "iron-plate", 10); ask(&mut s, b, &[("iron-plate", 1)]);
    let start = s.g.s.world.tick;
    while count(&s, b, "iron-plate") == 0 { s.run(1); assert!(s.g.s.world.tick < start + 3000); }
    // Up 21.5 and a little and then down 42 tiles, at three tiles a second.
    let took = s.g.s.world.tick - start;
    assert!((1270..=1285).contains(&took), "{took} ticks");
    let r = &s.g.s.robots.list[0];
    let used = 1_500_000 - r.energy;
    assert!((370_000..=390_000).contains(&used), "used {used} J: 5 kJ a tile and 3 kW");
    let before = s.g.s.world.get(q).unwrap().energy;
    settle(&mut s, 3000);
    let gave = before - s.g.s.world.get(q).unwrap().energy;
    assert!(gave > 400_000, "the port gave {gave} J and its own drain");
    // Four chargers: with many robots at once the rest wait their turn.
    let mut s = field();
    port(&mut s, 0, 0, &[("logistic-robot", 40)]);
    let (a, b) = (put(&mut s, "passive-provider-chest", 2, -20), put(&mut s, "requester-chest", 2, 22));
    fill(&mut s, a, "iron-plate", 40); ask(&mut s, b, &[("iron-plate", 40)]);
    let mut most = 0;
    for _ in 0..4000 { s.run(1); most = most.max(s.g.s.robots.list.iter().filter(|r| matches!(r.charge, Some((_, Some(_))))).count()); }
    assert_eq!(most, 4);
}

#[test]
fn networks_join_where_their_logistic_areas_touch() {
    let mut s = field();
    for x in [0, 50, 101] { put(&mut s, "roboport", x, 0); }
    let l = &s.g.layout.robots;
    assert_eq!(l.n, 2);
    assert_eq!(l.ports[0].net, l.ports[1].net);
    // 25 tiles each way from the middle for chests, 55 for building.
    let n = l.ports[2].net;
    assert!(l.builds_at(n, 2 * (C + 101 + 2 - 55) + 1, 2 * (C + 2)) && !l.builds_at(n, 2 * (C + 101 + 2 - 56) + 1, 2 * (C + 2)));
    let (a, b) = (put(&mut s, "storage-chest", -23, 0), put(&mut s, "storage-chest", -24, 0));
    assert!(s.g.layout.robots.chest_net(a).is_some() && s.g.layout.robots.chest_net(b).is_none());
}

/// A busy network: plans to build, things to remove and goods to carry at once.
fn busy(robots: u32) -> Session {
    let mut s = field();
    for (x, y) in [(0, 0), (48, 0), (0, 48), (48, 48)] { port(&mut s, x, y, &[("construction-robot", robots / 8), ("logistic-robot", robots / 8), ("repair-pack", 5)]); }
    for k in 0..4 { let c = put(&mut s, "passive-provider-chest", 10 + k, 10); fill(&mut s, c, "transport-belt", 4000); let c = put(&mut s, "storage-chest", 10 + k, 12); fill(&mut s, c, "coal", 20); let c = put(&mut s, "active-provider-chest", 40, 10 + k); fill(&mut s, c, "iron-plate", 2000); let c = put(&mut s, "requester-chest", 30 + k, 60); ask(&mut s, c, &[("iron-plate", 2000), ("coal", 15)]); }
    for y in 20..40 { for x in -20..60 { if s.g.s.world.at(C + x, C + y).is_none() { let g = plan(&s, "transport-belt", x, y, 1); s.g.place_ghost(g, 0); } } }
    for x in 0..40 { put(&mut s, "iron-chest", x, 70); }
    s.g.use_tool(Tool::Decon, false, (C, C + 70), (C + 39, C + 70));
    s
}

#[test]
fn the_same_game_twice_ends_the_same_also_through_a_save() {
    let run = |cut: u32| { let mut s = busy(120); s.save(); for k in 1..=30 { s.run(100); if k == cut { s = Session::load(&s.save()).unwrap(); } else if k == 7 || k == 16 { s.save(); } } let v: serde_json::Value = serde_json::from_str(&s.save()).unwrap(); v["state"].to_string() };
    let a = run(0);
    assert!(a.len() > 1000);
    assert!(a == run(0), "two runs differ");
    assert!(a == run(7), "a save changes what follows");
    assert!(a == run(16), "a later save changes what follows");
}

#[test]
fn hundreds_of_robots_are_no_burden() {
    let mut s = busy(400);
    let t = std::time::Instant::now();
    let mut most = 0;
    for _ in 0..30 { s.run(60); most = most.max(s.g.s.robots.list.len()); }
    let ms = t.elapsed().as_secs_f64() * 1000.0 / 1800.0;
    println!("{ms:.3} ms a tick with up to {most} robots out");
    assert!(most > 250, "{most}");
    if !cfg!(debug_assertions) { assert!(ms < 4.0, "{ms} ms a tick"); }
}

#[test]
fn a_port_draws_idle_robots_from_others_of_its_network() {
    let mut s = field();
    let a = port(&mut s, 0, 0, &[("logistic-robot", 60), ("construction-robot", 5)]);
    let b = port(&mut s, 40, 0, &[]);
    let far = port(&mut s, 400, 0, &[("logistic-robot", 50)]);
    s.g.s.world.get_mut(b).unwrap().setup.berths = [25, 9];
    settle(&mut s, 8000);
    // Every one asked for came; of the builders there were only five.
    assert_eq!((count(&s, b, "logistic-robot"), count(&s, b, "construction-robot")), (25, 5));
    assert_eq!((count(&s, a, "logistic-robot"), count(&s, a, "construction-robot"), count(&s, far, "logistic-robot")), (35, 0, 50));
    // What another port wants for itself is left there.
    s.g.s.world.get_mut(a).unwrap().setup.berths = [30, 0]; s.g.s.world.get_mut(b).unwrap().setup.berths = [50, 0];
    settle(&mut s, 8000);
    assert_eq!((count(&s, a, "logistic-robot"), count(&s, b, "logistic-robot")), (30, 30));
}
#[test]
fn an_empty_storage_chest_comes_before_one_with_other_things() {
    let mut s = field();
    port(&mut s, 0, 0, &[("logistic-robot", 5)]);
    let (a, b) = (put(&mut s, "storage-chest", 6, 0), put(&mut s, "storage-chest", 7, 0));
    fill(&mut s, a, "copper-plate", 10);
    let c = put(&mut s, "active-provider-chest", 9, 0);
    fill(&mut s, c, "iron-plate", 3);
    settle(&mut s, 3000);
    assert_eq!((count(&s, a, "iron-plate"), count(&s, b, "iron-plate")), (0, 3));
}
