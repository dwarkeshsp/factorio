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
    let said = g.messages.iter().find(|m| m.0.starts_with("Destroyed: gun turret")).map(|m| m.0.clone()).expect("the loss is told");
    assert!(said.ends_with(" of you"), "the message says where: {said}");
    assert!(g.s.alerts.count(Alarm::Destroyed) > 0);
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
        assert!(g.s.combat.nests.len() > 25, "seed {seed}: {}", g.s.combat.nests.len());
    }
}

#[test]
fn an_attack_is_announced_and_grows_with_the_smog_that_reaches_the_nest() {
    let first = |a_minute: i64| {
        let mut g = flat();
        nest(&mut g, C + 60, C);
        put(&mut g, "stone-furnace", C - 10, C);
        g.s.player.x = 20 * T;
        let i = ((C / 32) * (SIZE / 32) + (C + 62) / 32) as usize;
        loop {
            if g.s.world.tick % 600 == 0 { g.s.combat.areas[i].smog += a_minute * UNIT / 6; }
            g.tick();
            if g.s.world.tick == 1300 { assert!(g.s.combat.reached_at.is_some()); }
            if let Some(q) = g.s.combat.groups.iter().find(|q| q.marching) { break g.s.combat.units.iter().filter(|u| u.group == q.id).count(); }
            assert!(g.s.world.tick < 90_000, "no attack");
        }
    };
    let (thin, thick) = (first(6), first(200));
    // Six a minute pays for 1.5 small biters a minute, for ten minutes at most.
    assert!((1..=16).contains(&thin), "{thin}");
    assert!(thick > 2 * thin, "{thin}, then {thick}");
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

#[test]
fn productivity_modules_smoke_more() {
    // 40 % more energy and 5 % more pollution a module: two of them make 1.8 times 1.1 as much.
    let made = |module: Option<&str>| {
        let mut g = flat();
        let p = g.p.clone();
        let m = put(&mut g, "assembling-machine-2", C + 20, C + 20);
        put(&mut g, "substation", C + 24, C + 20);
        for i in 0..8 { put(&mut g, "accumulator", C + 26 + 2 * i, C + 20); }
        let ids: Vec<u32> = g.s.world.iter().filter(|e| p.ents[e.p as usize].kind == Kind::Accumulator).map(|e| e.id).collect();
        for i in ids { g.s.world.get_mut(i).unwrap().energy = 5_000_000; }
        let r = p.recipes.iter().position(|r| r.id == "engine-unit").unwrap();
        g.s.research.enabled[r] = true;
        g.set_recipe(m, Some(r));
        for i in ["steel-plate", "iron-gear-wheel", "pipe"] { let i = p.item(i); let e = g.s.world.get_mut(m).unwrap(); let k = p.recipes[r].slot_of(i).unwrap(); e.slots[k] = Stack::new(i, 50); }
        if let Some(k) = module { let e = g.s.world.get_mut(m).unwrap(); for s in e.mods.iter_mut() { *s = Stack::new(p.item(k), 1); } g.s.world.version += 1; }
        run(&mut g, 1280);
        g.s.combat.made_total
    };
    let (plain, with) = (made(None), made(Some("productivity-module")));
    assert!(plain > 0);
    assert!((197..=198).contains(&(with * 100 / plain)));
}

/// A laser turret with charged accumulators to feed it.
fn laser(g: &mut Game, cells: i32) -> u32 {
    let t = put(g, "laser-turret", C + 40, C);
    if cells > 0 { put(g, "substation", C + 38, C); }
    for i in 0..cells { let a = put(g, "accumulator", C + 36 - 2 * i, C); g.s.world.get_mut(a).unwrap().energy = 5_000_000; }
    t
}
#[test]
fn a_laser_turret_kills_on_electricity_alone() {
    let mut g = flat();
    let t = laser(&mut g, 4);
    run(&mut g, 120);
    assert_eq!(g.s.world.get(t).unwrap().energy, 801_000, "full before anything comes");
    let left = |g: &Game| g.s.world.iter().filter(|e| g.p.ents[e.p as usize].kind == Kind::Accumulator).map(|e| e.energy).sum::<i64>();
    let before = left(&g);
    raid(&mut g, "medium-biter", 2, C + 75, C, t);
    run(&mut g, 900);
    assert_eq!(g.s.combat.kills["medium-biter"], 2);
    // 75 health at 20 a shot: four shots each, or five where one has healed; 800 kJ a shot and 24 kW all the time.
    let used = (before - left(&g)) / 1000 - 24 * 15;
    assert!((6400..=8100).contains(&used), "{used} kJ");
}
#[test]
fn turrets_marked_for_removal_go_on_but_flamethrowers_stop() {
    let mut g = flat();
    let t = laser(&mut g, 4);
    g.mark_one(t); run(&mut g, 120);
    assert_eq!(g.s.world.get(t).unwrap().energy, 801_000, "it charges");
    raid(&mut g, "small-biter", 2, C + 75, C, t); run(&mut g, 900);
    assert_eq!(g.s.combat.kills["small-biter"], 2);
    let f = flamer(&mut g, "crude-oil"); g.mark_one(f); run(&mut g, 2);
    assert_eq!(g.s.world.get(f).unwrap().status, Status::Marked);
}
#[test]
fn a_laser_turret_without_power_does_nothing() {
    let mut g = flat();
    let t = laser(&mut g, 0);
    raid(&mut g, "small-biter", 3, C + 60, C, t);
    run(&mut g, 60);
    assert_eq!(g.s.world.get(t).unwrap().status, Status::NoPower);
    run(&mut g, 3600);
    assert!(g.s.combat.kills.is_empty());
}

/// A flamethrower turret facing north with a tank of `oil` on its pipe.
fn flamer(g: &mut Game, oil: &str) -> u32 {
    let t = put(g, "flamethrower-turret", C + 40, C);
    let k = put(g, "storage-tank", C + 43, C + 2);
    put(g, "pipe", C + 42, C + 2);
    let f = g.p.item(oil);
    g.s.world.get_mut(k).unwrap().fl[0] = (f, 20_000_000);
    g.s.world.version += 1;
    t
}
#[test]
fn a_flamethrower_turret_burns_what_is_ahead_of_it() {
    let mut g = flat();
    let t = flamer(&mut g, "crude-oil");
    run(&mut g, 5);
    assert_eq!(g.s.world.get(t).unwrap().status, Status::Idle, "joined to the tank");
    // The oil comes down where they were, so what runs straight at it gets through: they are held up by something stout.
    let bait = put(&mut g, "artillery-turret", C + 39, C - 20);
    raid(&mut g, "big-biter", 6, C + 38, C - 45, bait);
    run(&mut g, 1800);
    assert_eq!(g.s.combat.kills.get("big-biter"), Some(&6), "{:?}", g.combat_report());
    let oil: i64 = g.layout.segs.iter().map(|s| s.amount).max().unwrap();
    let used = 20_000_000 - oil;
    assert!(used > 1000 && used <= 3000 * 30, "three units a second at most: {used}");
    // Fires go out in the end.
    run(&mut g, 2000);
    assert!(g.s.combat.fires.is_empty());
}
#[test]
fn a_flamethrower_turret_reaches_neither_behind_nor_with_water() {
    let mut g = flat();
    let t = flamer(&mut g, "crude-oil");
    raid(&mut g, "small-biter", 3, C + 40, C + 28, t);
    run(&mut g, 120);
    assert!(g.s.combat.shots.is_empty() && g.s.combat.kills.is_empty());
    let mut g = flat();
    let t = flamer(&mut g, "water");
    raid(&mut g, "small-biter", 3, C + 40, C - 20, t);
    run(&mut g, 60);
    assert_eq!(g.s.world.get(t).unwrap().status, Status::WrongFluid);
    assert!(g.s.combat.shots.is_empty());
}

#[test]
fn armor_takes_its_share_and_stays_with_the_body() {
    let mut g = flat();
    let a = g.p.item("heavy-armor");
    g.hurt_player(Harm::Physical, 15_000);
    assert_eq!(g.s.player.harm, 15_000);
    g.s.player.harm = 0;
    assert_eq!(g.equip(a, 1), 1);
    g.hurt_player(Harm::Physical, 15_000);
    assert_eq!(g.s.player.harm, 6300, "6 less, then 30 % less");
    g.hurt_player(Harm::Acid, 400_000 + 100_000);
    assert!(g.s.player.down.is_some());
    // The body waits until it is fetched.
    run(&mut g, 16 * 3600);
    assert_eq!(g.s.player.armor.n, 0);
    assert!(g.s.combat.corpses[0].items.iter().any(|s| s.item == a));
}

#[test]
fn a_shotgun_hits_hard_up_close_and_takes_only_shells() {
    let mut g = flat();
    g.s.player.guns = Default::default(); g.s.player.ammo = Default::default(); g.s.player.open_mag = Default::default();
    let (gun, shell, mag) = (g.p.item("shotgun"), g.p.item("shotgun-shell"), g.p.item("firearm-magazine"));
    assert_eq!(g.equip(gun, 1), 1);
    assert_eq!(g.equip(mag, 10), 0);
    assert_eq!(g.equip(shell, 10), 10);
    let (px, py) = g.s.player.tile();
    let k = kind(&g, "medium-biter");
    g.hatch(k, px + 2, py, 0);
    let u = g.s.combat.units.last().unwrap();
    g.s.player.aim = (u.x, u.y);
    g.s.player.trigger = Some(false);
    run(&mut g, 1);
    // Twelve pellets of 8 damage against 4 and 10 %: 3.6 each, all of them from two tiles away.
    let left = g.s.combat.units.first().map_or(0, |u| u.health);
    assert!((75_000 - 12 * 3600..=75_000 - 9 * 3600).contains(&left), "{left}");
    run(&mut g, 58);
    let after = g.s.combat.units.first().map_or(0, |u| u.health);
    assert!(after >= left, "one shot a second, not more");
    run(&mut g, 3);
    assert!(g.s.combat.units.first().map_or(0, |u| u.health) < left - 20_000);
    // A turret refuses shells.
    let t = put(&mut g, "gun-turret", C + 40, C);
    assert_eq!(fill(&mut g, t, "shotgun-shell", 5), 0);
}

#[test]
fn a_factory_without_power_does_not_smoke() {
    let made = |charged: bool| {
        let mut g = flat();
        let ore = g.p.item("iron-ore");
        for y in C..C + 5 { for x in C + 20..C + 25 { g.s.world.ore[World::ix(x, y).unwrap()] = Ore { item: ore, n: 5000 }; } }
        put(&mut g, "electric-mining-drill", C + 21, C + 1);
        put(&mut g, "wooden-chest", C + 22, C);
        put(&mut g, "substation", C + 25, C + 1);
        let a = put(&mut g, "accumulator", C + 28, C + 1);
        if charged { g.s.world.get_mut(a).unwrap().energy = 5_000_000; }
        run(&mut g, 640);
        g.s.combat.made_total
    };
    assert_eq!(made(false), 0);
    assert!(made(true) > 0);
}

#[test]
fn a_settler_shut_out_by_the_others_nest_settles_beside_it() {
    let mut g = flat();
    g.s.player.x = 20 * T;
    nest(&mut g, C + 28, C - 2);
    let path: Vec<(i16, i16)> = (0..=30).map(|k| ((C + k) as i16, C as i16)).collect();
    g.s.combat.last_id = 900;
    g.s.combat.groups.push(Group { id: 900, x: C, y: C, leave: 0, marching: true, settle: true, path, rear: 0, next_settler: 1 });
    let k = kind(&g, "small-biter");
    g.hatch(k, C, C, 0);
    let u = g.s.combat.units.last_mut().unwrap(); u.group = 900; u.mode = Mode::March; u.step = 0;
    run(&mut g, 1200);
    assert!(g.s.combat.groups.is_empty(), "still on the way");
}

#[test]
fn an_attacker_that_cannot_get_going_gives_up_and_goes_home() {
    let mut g = flat();
    g.s.player.x = 20 * T;
    let home = nest(&mut g, C - 12, C);
    // The way starts under a nest put up since.
    nest(&mut g, C + 2, C - 2);
    let path: Vec<(i16, i16)> = (4..=60).map(|k| ((C + k) as i16, C as i16)).collect();
    g.s.combat.last_id = 900;
    g.s.combat.groups.push(Group { id: 900, x: C, y: C, leave: 0, marching: true, settle: false, path, rear: 0, next_settler: 0 });
    let k = kind(&g, "small-spitter");
    for i in 0..4 {
        g.hatch(k, C, C - 1 + i, home);
        let u = g.s.combat.units.last_mut().unwrap(); u.group = 900; u.mode = Mode::March; u.step = 0;
    }
    // Pushed about by the others, none counts as stuck for long.
    for _ in 0..170 { run(&mut g, 100); for u in &mut g.s.combat.units { u.stuck = 0; } }
    assert!(g.s.combat.units.iter().all(|u| u.group != 900), "still waiting there");
}

#[test]
fn the_warning_names_the_side_the_nest_is_on() {
    for (x, y, side) in [(60, 0, "to the east:"), (-60, 0, "to the west:"), (40, -40, "to the northeast:"), (0, 60, "to the south:")] {
        let mut g = flat();
        nest(&mut g, C + x, C + y);
        (g.s.player.x, g.s.player.y) = (C * T, C * T);
        for a in 0..g.s.combat.areas.len() { g.s.combat.areas[a].smog = 200 * UNIT; }
        run(&mut g, 130);
        let mut v = vec![];
        millwright::combat_view::scene(&g, &millwright::ui::Ui::new(1280, 720), &mut v);
        assert!(v.iter().any(|e| matches!(e, millwright::ui::Elem::Label { text, .. } if text.contains(side))), "{side}");
    }
}

#[test]
fn every_map_has_a_few_nests_at_a_similar_distance_and_quiet_sides() {
    for seed in 1..=12 {
        let g = Game::new(Protos::base(), seed);
        let (sx, sy) = g.s.world.start;
        let near: Vec<(i32, i32)> = g.s.combat.nests.iter().map(|i| { let e = g.s.world.get(*i).unwrap(); (e.x - sx, e.y - sy) }).filter(|d| d.0 * d.0 + d.1 * d.1 < 240 * 240).collect();
        assert!((1..=14).contains(&near.len()), "seed {seed}: {} nests within 240 tiles", near.len());
    }
}

#[test]
fn a_group_waits_out_its_time_even_when_many_have_come() {
    let mut g = flat();
    nest(&mut g, C + 60, C);
    g.s.player.x = 20 * T;
    let f = put(&mut g, "stone-furnace", C - 10, C);
    let coal = g.p.item("coal");
    g.s.world.get_mut(f).unwrap().fuel = Stack::new(coal, 50);
    let k = kind(&g, "small-biter");
    let t = g.s.world.tick;
    g.s.combat.last_id = 900;
    g.s.combat.groups.push(Group { id: 900, x: C + 50, y: C, leave: t + 3600, marching: false, settle: false, path: vec![], rear: 0, next_settler: 0 });
    for i in 0..12 { g.hatch(k, C + 48 + i % 4, C + i / 4, 0); let u = g.s.combat.units.last_mut().unwrap(); u.group = 900; u.mode = Mode::Join; }
    run(&mut g, 3500);
    assert_eq!(g.s.combat.attacks, 0);
    run(&mut g, 200);
    assert_eq!(g.s.combat.attacks, 1);
}

#[test]
fn the_made_up_worlds_have_nests_too() {
    for n in 1..=2 {
        let rules = std::fs::read_to_string(format!("data/worlds/made-up-{n}.json")).unwrap();
        assert!(Game::new(Protos::parse(&rules).unwrap(), 1).s.combat.nests.len() > 25, "world {n}");
    }
}
