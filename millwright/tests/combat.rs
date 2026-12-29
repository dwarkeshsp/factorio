//! Pollution, enemies and defence, against the numbers of the real game's wiki.
use millwright::{combat::*, creatures::*, proto::*, sim::*, world::*};

/// Open ground with nothing on it, enemies included.
fn flat() -> Game {
    let mut g = Game::new(Protos::base(), 1);
    let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version;
    let w = &mut g.s.world;
    w.ents = vec![None]; w.built.clear(); w.free.clear(); w.hurt.clear(); w.grid = vec![0; n]; w.water = vec![false; n]; w.ore = vec![Ore::default(); n]; w.version = v + 1;
    g.s.combat = Combat::new(&g.p, &g.s.world);
    g.s.combat.expand_at = u64::MAX;
    g
}
const C: i32 = SIZE / 2;
fn put(g: &mut Game, e: &str, x: i32, y: i32) -> u32 { let p = g.p.clone(); let id = g.s.world.place_raw(&p, p.ent(e), x, y, 0); g.s.world.get_mut(id).unwrap().status = if p.ents[p.ent(e) as usize].kind.wild() { Status::Working } else { Status::Idle }; id }
fn nest(g: &mut Game, x: i32, y: i32) -> u32 { let id = put(g, "biter-spawner", x, y); g.s.combat.nests.push(id); id }
fn fill(g: &mut Game, id: u32, item: &str, n: u32) -> u32 { let i = g.p.item(item); g.insert(id, i, n, true) }
fn run(g: &mut Game, ticks: u32) { for _ in 0..ticks { g.tick(); } }
fn kind(g: &Game, id: &str) -> u8 { g.p.combat.units.iter().position(|u| u.id == id).unwrap() as u8 }
/// Send creatures straight at the player's things.
fn raid(g: &mut Game, id: &str, n: i32, x: i32, y: i32, at: u32) { let k = kind(g, id); for i in 0..n { g.hatch(k, x + i % 6, y + i / 6, 0); let u = g.s.combat.units.last_mut().unwrap(); u.mode = Mode::Hunt; u.target = Target::Ent(at); } }

#[test]
fn evolution_follows_time() {
    let mut g = flat();
    run(&mut g, 60 * 64);
    assert!((g.s.combat.evo[0] - 4_000_000 * 64).abs() < 1000, "4e-6 a second");
    // 1 - (1 - 4e-6)^n after ten hours is about 13 %; the squeezed sum agrees to a point.
    g.s.combat.evo[0] = 4_000_000 * 36_000;
    let e = g.s.combat.evolution();
    assert!((120..=140).contains(&e), "{e}");
}

#[test]
fn a_burner_drill_smokes_twelve_a_minute() {
    let mut g = flat();
    let ore = g.p.item("iron-ore");
    for y in C + 20..C + 22 { for x in C + 20..C + 22 { g.s.world.ore[World::ix(x, y).unwrap()] = Ore { item: ore, n: 5000 }; } }
    let d = put(&mut g, "burner-mining-drill", C + 20, C + 20);
    let c = put(&mut g, "wooden-chest", C + 20, C + 19);
    assert!(c > 0);
    fill(&mut g, d, "coal", 20);
    run(&mut g, 3600 * 5);
    let made = g.s.combat.made_total as f64 / UNIT as f64;
    assert!((57.0..=61.0).contains(&made), "{made}");
}

#[test]
fn a_turret_uses_ten_shots_a_magazine_and_kills_small_biters() {
    let mut g = flat();
    let t = put(&mut g, "gun-turret", C + 40, C);
    assert_eq!(fill(&mut g, t, "firearm-magazine", 20), 20);
    raid(&mut g, "small-biter", 10, C + 70, C, t);
    run(&mut g, 1200);
    assert_eq!(g.s.combat.units.len(), 0);
    assert_eq!(g.s.combat.kills["small-biter"], 10);
    // 15 health, 5 a shot: three shots each, or a fourth where one has healed a little in between.
    let e = g.s.world.get(t).unwrap();
    let used = 200 - e.slots[0].n * 10 - e.held.n;
    assert!((30..=40).contains(&used), "{used}");
    assert!(g.s.combat.lost.is_empty());
}

#[test]
fn a_turret_without_ammunition_falls_and_leaves_an_alarm() {
    let mut g = flat();
    let t = put(&mut g, "gun-turret", C + 40, C);
    raid(&mut g, "medium-biter", 8, C + 60, C, t);
    for _ in 0..1500 { g.tick(); if g.s.world.get(t).is_none() { break; } }
    assert!(g.s.world.get(t).is_none());
    assert_eq!(g.s.combat.lost["gun-turret"], 1);
    assert!(g.s.combat.alarms.iter().any(|a| a.3 == Alarm::Destroyed));
}

#[test]
fn armour_follows_the_formula() {
    // 5 damage against 4 flat and 10 %: a hit always does something. 15 - 8 = 7, less a tenth.
    let r = |flat: i64, pct| { let mut r = Resist::default(); r.0[Harm::Physical as usize] = (flat * 1000, pct); r };
    assert_eq!(r(8, 10).apply(Harm::Physical, 15_000), 6_300);
    assert_eq!(r(0, 0).apply(Harm::Physical, 5_000), 5_000);
    let weak = r(12, 0).apply(Harm::Physical, 5_000);
    assert!(weak > 0 && weak < 1_000, "{weak}");
}

#[test]
fn a_nest_fed_with_smog_sends_an_attack_that_arrives() {
    let mut g = flat();
    nest(&mut g, C + 60, C);
    let f = put(&mut g, "stone-furnace", C - 10, C);
    let coal = g.p.item("coal");
    g.s.world.get_mut(f).unwrap().fuel = Stack::new(coal, 50);
    g.s.player.x = 20 * T; // out of the way
    let areas = g.s.combat.areas.len();
    for a in 0..areas { g.s.combat.areas[a].smog = 200 * UNIT; }
    let mut lost = false;
    for _ in 0..60 { run(&mut g, 1200); if g.s.world.get(f).is_none() { lost = true; break; } }
    assert!(g.s.combat.attacks >= 1, "no attack in {} ticks, {} creatures", g.s.world.tick, g.s.combat.units.len());
    assert!(lost, "the attack never got there");
}

#[test]
fn walls_are_walked_around_when_there_is_a_gap() {
    let mut g = flat();
    let t = put(&mut g, "wooden-chest", C + 40, C);
    for y in C - 15..C + 15 { if y != C + 12 { put(&mut g, "stone-wall", C + 50, y); } }
    raid(&mut g, "small-biter", 5, C + 65, C, t);
    run(&mut g, 2500);
    assert!(g.s.world.get(t).is_none());
    assert!(!g.s.combat.lost.contains_key("stone-wall"));
}

#[test]
fn dying_leaves_a_body_and_brings_back_a_pistol() {
    let mut g = flat();
    let plate = g.p.item("iron-plate");
    let p = g.p.clone();
    g.s.player.add(&p, plate, 50);
    let had = g.s.player.count(plate);
    g.hurt_player(Harm::Physical, 300_000);
    assert!(g.s.player.down.is_some());
    assert_eq!(g.s.player.count(plate), 0);
    run(&mut g, 700);
    assert!(g.s.player.down.is_none());
    assert_eq!(g.player_health().0, 250_000);
    assert_eq!(g.s.player.guns[0].item, p.item("pistol"));
    assert_eq!(g.s.player.ammo[0].n, 10);
    let c = &g.s.combat.corpses[0];
    g.s.player.aim = (c.x, c.y);
    assert!(g.loot());
    assert_eq!(g.s.player.count(plate), had);
}

#[test]
fn inserters_keep_ten_magazines_in_a_turret() {
    let mut g = flat();
    let p = g.p.clone();
    let c = put(&mut g, "wooden-chest", C + 20, C);
    fill(&mut g, c, "firearm-magazine", 100);
    let i = g.s.world.place_raw(&p, p.ent("burner-inserter"), C + 21, C, 1);
    let coal = p.item("coal"); g.s.world.get_mut(i).unwrap().fuel = Stack::new(coal, 5);
    let t = put(&mut g, "gun-turret", C + 22, C);
    run(&mut g, 3600);
    let n = g.s.world.get(t).unwrap().slots[0].n;
    assert!((10..=11).contains(&n), "{n}");
}

#[test]
fn a_fight_plays_out_the_same_after_loading_a_save() {
    let mut g = Game::new(Protos::base(), 7);
    let c = g.s.world.start.0;
    let t = put(&mut g, "gun-turret", c + 20, c);
    fill(&mut g, t, "firearm-magazine", 50);
    for a in g.s.combat.areas.iter_mut() { a.smog = 300 * UNIT; }
    raid(&mut g, "medium-biter", 6, c + 45, c, t);
    run(&mut g, 100);
    let saved = serde_json::to_string(&g.s).unwrap();
    let mut h = Game::from_state(Protos::base(), serde_json::from_str(&saved).unwrap());
    run(&mut g, 3000); run(&mut h, 3000);
    assert_eq!(serde_json::to_string(&g.s).unwrap(), serde_json::to_string(&h.s).unwrap());
    assert!(!g.s.combat.nests.is_empty());
}

#[test]
fn every_start_is_clear_of_nests() {
    for seed in 1..6 {
        let g = Game::new(Protos::base(), seed);
        let s = g.s.world.start;
        let near = g.s.combat.nests.iter().filter_map(|i| g.s.world.get(*i)).map(|e| isqrt(((e.x - s.0) as i64).pow(2) + ((e.y - s.1) as i64).pow(2))).min().unwrap();
        assert!(near >= 140 && near < 330, "seed {seed}: nearest nest {near} tiles away");
        assert!(g.s.combat.nests.len() > 40, "seed {seed}: {}", g.s.combat.nests.len());
    }
}

#[test]
fn first_attacks_are_small_and_announced() {
    let mut g = flat();
    nest(&mut g, C + 60, C);
    put(&mut g, "stone-furnace", C - 10, C);
    g.s.player.x = 20 * T;
    for a in g.s.combat.areas.iter_mut() { a.smog = 2000 * UNIT; }
    run(&mut g, 64);
    assert!(g.s.combat.reached_at.is_some());
    let first = loop {
        g.tick();
        if let Some(q) = g.s.combat.groups.iter().find(|q| q.marching) { break g.s.combat.units.iter().filter(|u| u.group == q.id).count(); }
        assert!(g.s.world.tick < 60_000, "no attack");
    };
    assert!((1..=6).contains(&first), "{first}");
}

#[test]
fn a_factory_put_down_whole_gets_room_and_no_stale_nests() {
    let mut g = Game::new(Protos::base(), 5);
    let id = g.s.combat.nests[0];
    let (x, y) = { let e = g.s.world.get(id).unwrap(); (e.x, e.y) };
    let before = g.s.combat.nests.len();
    g.s.world.remove(id);
    let chest = put(&mut g, "wooden-chest", x, y);
    let p = g.p.clone();
    make_room(&mut g.s.world, &p);
    g.s.world.version += 1;
    run(&mut g, 2);
    assert!(g.s.combat.nests.len() < before);
    for i in &g.s.combat.nests { let e = g.s.world.get(*i).unwrap(); assert_eq!(p.ents[e.p as usize].kind, Kind::Nest); assert!(((e.x - x) as i64).pow(2) + ((e.y - y) as i64).pow(2) > 130 * 130); }
    assert!(g.s.world.get(chest).is_some());
}
