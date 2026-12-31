//! Cars, tanks, spidertrons, better armor and equipment, against the numbers of the real game's wiki.
use millwright::{combat::*, creatures::*, equipment::*, proto::*, sim::*, world::*};

/// Open ground with nothing on it, enemies included. The floor is laid with `floor`, if given.
fn flat() -> Game {
    let mut g = Game::new(Protos::base(), 1);
    let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version;
    let w = &mut g.s.world;
    w.ents = vec![None]; w.built.clear(); w.free.clear(); w.hurt.clear(); w.grid = vec![0; n]; w.water = vec![false; n]; w.ore = vec![Ore::default(); n]; w.version = v + 1;
    g.s.combat = Combat::new(&g.p, &g.s.world);
    g.s.combat.expand_at = u64::MAX;
    g.s.player.x = C * T + T / 2; g.s.player.y = C * T + T / 2;
    for s in &mut g.s.player.inv { *s = Stack::default(); }
    g
}
const C: i32 = SIZE / 2;
fn put(g: &mut Game, e: &str, x: i32, y: i32, d: u8) -> u32 { let p = g.p.clone(); let id = g.s.world.place_raw(&p, p.ent(e), x, y, d); g.s.world.get_mut(id).unwrap().status = if p.ents[p.ent(e) as usize].kind.wild() { Status::Working } else { Status::Idle }; id }
fn run(g: &mut Game, ticks: u32) { for _ in 0..ticks { g.tick(); } }
fn pave(g: &mut Game, item: &str) { let i = g.p.item(item); for y in C - 4..C + 5 { for x in 5..SIZE - 5 { g.s.world.floor.insert((x, y), i); } } }
/// A vehicle in the middle of the map, pointing east, with somebody in it.
fn drive(g: &mut Game, item: &str, fuel: &str) -> u32 {
    let i = g.p.item(item);
    let id = g.add_car(i, C * T, C * T + T / 2, 16384);
    if !fuel.is_empty() { let f = g.p.item(fuel); assert!(g.load_car(id, Stack::new(f, 200), true) > 0); }
    g.enter();
    assert_eq!(g.s.garage.riding, Some(id));
    id
}
/// Top speed in tenths of a km/h, on a floor.
fn top(item: &str, fuel: &str, floor: &str) -> i64 {
    let mut g = flat();
    pave(&mut g, floor);
    let id = drive(&mut g, item, fuel);
    g.s.player.keys[0] = true;
    for _ in 0..1500 { g.tick(); if g.car(id).unwrap().x > (SIZE - 60) * T { let c = g.car_mut(id).unwrap(); c.x -= (SIZE - 200) * T; } }
    g.car(id).unwrap().speed * 2160 / 65536
}
fn near(a: i64, b: i64, by: i64) { assert!((a - b).abs() <= by, "{a} should be {b}"); }
fn give(g: &mut Game, item: &str, n: u32) -> Id { let p = g.p.clone(); let i = p.item(item); assert_eq!(g.s.player.add(&p, i, n), n, "{item}"); i }
fn suit(g: &mut Game, armor: &str, gear: &[(&str, u32)]) { let i = g.p.item(armor); g.put_on(i); for (e, n) in gear { let i = g.p.item(e); assert_eq!(g.grid_fill(GridOf::Suit, i, *n).1, *n, "{e}"); } }
fn kind(g: &Game, id: &str) -> u8 { g.p.combat.units.iter().position(|u| u.id == id).unwrap() as u8 }

#[test]
fn a_car_reaches_the_speeds_of_the_wiki() {
    for (fuel, floor, v) in [("coal", "stone-brick", 1122), ("coal", "concrete", 1316)] { near(top("car", fuel, floor), v, 40); }
}
#[test]
fn a_tank_is_slow_on_any_ground() { near(top("tank", "coal", "concrete"), 550, 25); }
#[test]
fn better_fuel_is_faster() {
    let c = top("car", "coal", "stone-brick");
    // On grass 92.9, 101.8, 124.7 and 146.9 km/h: the same steps on any ground.
    for (f, v) in [("solid-fuel", 1018), ("rocket-fuel", 1247), ("nuclear-fuel", 1469)] { near(top("car", f, "stone-brick"), c * v / 929, 25); }
}
#[test]
fn ground_slows_a_car() {
    let mut g = flat();
    let id = drive(&mut g, "car", "coal");
    g.s.player.keys[0] = true;
    run(&mut g, 700);
    let v = g.car(id).unwrap().speed * 2160 / 65536;
    assert!((850..=1010).contains(&v), "{v}");
}
#[test]
fn no_fuel_no_go_and_brakes_stop_it() {
    let mut g = flat();
    let id = drive(&mut g, "car", "");
    let x = g.car(id).unwrap().x;
    g.s.player.keys[0] = true;
    run(&mut g, 60);
    assert_eq!(g.car(id).unwrap().x, x);
    let f = g.p.item("wood"); g.load_car(id, Stack::new(f, 5), true);
    run(&mut g, 120);
    assert!(g.car(id).unwrap().x > x + 10 * T);
    g.s.player.keys = [false, false, true, false];
    run(&mut g, 120);
    assert_eq!(g.car(id).unwrap().speed, 0, "the brakes hold until the key is let go");
    g.s.player.keys[2] = false; g.tick(); g.s.player.keys[2] = true;
    let x = g.car(id).unwrap().x;
    run(&mut g, 60);
    assert!(g.car(id).unwrap().x < x, "backwards");
}
#[test]
fn steering_turns_it() {
    let mut g = flat();
    let id = drive(&mut g, "car", "coal");
    g.s.player.keys = [true, true, false, false];
    run(&mut g, 90);
    let c = g.car(id).unwrap();
    assert_ne!(c.heading, 16384); assert!(c.y > C * T + T, "right of east is south");
    let mut g = flat();
    let id = drive(&mut g, "tank", "coal");
    g.s.player.keys = [false, false, false, true];
    run(&mut g, 60);
    let c = g.car(id).unwrap();
    assert!(c.heading < 16384 && c.speed == 0, "a tank turns on the spot");
}
#[test]
fn a_crash_breaks_trees_and_hurts() {
    let mut g = flat();
    let id = drive(&mut g, "car", "coal");
    let t = put(&mut g, "tree", C + 30, C, 0);
    g.s.player.keys[0] = true;
    run(&mut g, 300);
    assert!(g.s.world.get(t).is_none(), "the tree is gone");
    assert!(g.car(id).unwrap().harm > 0);
    assert_eq!(g.s.player.harm, 0, "the driver is not hurt");
    // A tank goes through a wall of chests hardly noticing.
    let mut g = flat();
    let id = drive(&mut g, "tank", "coal");
    let w = put(&mut g, "wooden-chest", C + 30, C, 0);
    g.s.player.keys[0] = true;
    run(&mut g, 300);
    assert!(g.s.world.get(w).is_none());
    assert!(g.car(id).unwrap().harm < 50_000);
}
#[test]
fn a_car_runs_over_biters() {
    let mut g = flat();
    let id = drive(&mut g, "car", "coal");
    let k = kind(&g, "small-biter");
    g.s.player.keys[0] = true;
    run(&mut g, 120);
    let x = g.car(id).unwrap().x;
    g.hatch(k, x / T + 4, C, 0);
    run(&mut g, 30);
    assert!(g.s.combat.units.is_empty());
}
#[test]
fn water_stops_a_car() {
    let mut g = flat();
    let id = drive(&mut g, "car", "coal");
    for y in C - 10..C + 10 { g.s.world.water[World::ix(C + 30, y).unwrap()] = true; }
    g.s.player.keys[0] = true;
    for _ in 0..400 { g.tick(); assert!(g.car(id).unwrap().x < (C + 30) * T); }
}
#[test]
fn getting_in_and_out() {
    let mut g = flat();
    g.enter();
    assert!(g.s.garage.riding.is_none());
    let id = drive(&mut g, "car", "coal");
    g.enter();
    assert!(g.s.garage.riding.is_none());
    let c = g.car(id).unwrap();
    assert!(g.car_gap(c, g.s.player.x, g.s.player.y) > 0 && !g.car_blocks(g.s.player.x - 51, g.s.player.y - 51, g.s.player.x + 51, g.s.player.y + 51));
    // Nobody walks through a parked car.
    let x = g.s.player.x; g.s.player.y = C * T + 3 * T; g.s.player.x = C * T; let _ = x;
    g.s.player.keys[0] = true;
    run(&mut g, 120);
    assert!(g.s.player.y > C * T + T, "{}", g.s.player.y - C * T);
}
#[test]
fn inserters_load_and_empty_a_car() {
    let mut g = flat();
    let car = g.p.item("car");
    let id = g.add_car(car, C * T + T / 2, C * T + T / 2, 0);
    let plate = g.p.item("iron-plate"); let coal = g.p.item("coal"); let mag = g.p.item("firearm-magazine");
    let a = put(&mut g, "wooden-chest", C - 2, C, 0);
    g.insert(a, plate, 30, true); g.insert(a, coal, 20, true); g.insert(a, mag, 20, true);
    put(&mut g, "burner-inserter", C - 1, C, 1);
    let i = g.s.world.at(C - 1, C).unwrap().id; g.insert(i, coal, 5, true);
    // Whichever way an inserter's direction counts, one of the two runs into the car.
    run(&mut g, 60 * 200);
    let n = g.car(id).unwrap().count(plate);
    let c = g.car(id).unwrap();
    assert_eq!(n, 30); assert_eq!(c.fuel[0].n, 5); assert_eq!(c.guns[0].ammo.n, 10);
    assert_eq!(c.count(coal), 15); assert_eq!(c.count(mag), 10);
    let b = put(&mut g, "wooden-chest", C + 2, C, 0);
    put(&mut g, "burner-inserter", C + 1, C, 1);
    let i = g.s.world.at(C + 1, C).unwrap().id; g.insert(i, coal, 5, true);
    run(&mut g, 60 * 200);
    assert!(g.s.world.get(b).unwrap().slots.iter().filter(|s| s.n > 0 && s.item == plate).map(|s| s.n).sum::<u32>() == 30);
    assert_eq!(g.car(id).unwrap().fuel[0].n, 5, "fuel in use stays");
}
#[test]
fn a_belt_carries_a_car() {
    let mut g = flat();
    let car = g.p.item("car");
    for x in C..C + 20 { put(&mut g, "transport-belt", x, C, 1); }
    let id = g.add_car(car, C * T + T / 2, C * T + T / 2, 0);
    run(&mut g, 240);
    let x = g.car(id).unwrap().x;
    assert!((x - C * T - T / 2 - 75 * T / 10).abs() < T / 2, "1.875 tiles a second: {}", x - C * T);
}
#[test]
fn mining_a_car_keeps_what_was_in_it() {
    let mut g = flat();
    let id = drive(&mut g, "tank", "coal");
    let plate = g.p.item("iron-plate");
    g.load_car(id, Stack::new(plate, 150), true);
    let sh = g.p.item("energy-shield-equipment");
    assert_eq!(g.grid_fill(GridOf::Car(id), sh, 2).1, 2);
    g.car_mut(id).unwrap().name = "Bertha".into();
    g.enter();
    g.s.player.aim = (C * T, C * T + T / 2); g.s.player.aim_world = true; g.s.player.right = true;
    run(&mut g, 120);
    assert!(g.s.garage.cars.is_empty());
    assert_eq!(g.s.player.count(plate), 150);
    let it = g.s.player.inv.iter().find(|s| s.n > 0 && g.p.base_of(s.item) == g.p.item("tank")).unwrap().item;
    // Through a save and back, then down again with its shields and its name.
    let mut g = Game { s: serde_json::from_str(&serde_json::to_string(&g.s).unwrap()).unwrap(), ..g };
    g.s.player.right = false;
    g.s.player.take(it, 1); g.s.player.hand = Stack::new(it, 1);
    g.s.player.aim = (g.s.player.x + 4 * T, g.s.player.y);
    assert!(g.place_car());
    let c = &g.s.garage.cars[0];
    assert_eq!((c.grid.gear.len(), c.name.as_str()), (2, "Bertha"));
}
#[test]
fn trunk_filters_and_slots() {
    let mut g = flat();
    let car = g.p.item("car");
    let id = g.add_car(car, C * T, C * T, 0);
    assert_eq!(g.car(id).unwrap().trunk.len(), 80);
    let (plate, ore) = (g.p.item("iron-plate"), g.p.item("iron-ore"));
    for k in 0..79 { g.car_mut(id).unwrap().kept.insert(k, plate); }
    assert_eq!(g.load_car(id, Stack::new(ore, 500), true), 50, "one slot is free for ore");
    assert_eq!(g.load_car(id, Stack::new(plate, 100), true), 100);
}
#[test]
fn a_tank_fires_its_cannon() {
    let mut g = flat();
    let id = drive(&mut g, "tank", "coal");
    let shell = g.p.item("cannon-shell");
    g.load_car(id, Stack::new(shell, 10), true);
    let k = kind(&g, "medium-biter");
    g.hatch(k, C + 15, C, 0);
    g.s.player.aim = (C * T + 15 * T, C * T + T / 2); g.s.player.aim_world = true; g.s.player.trigger = Some(true);
    run(&mut g, 60);
    assert!(g.s.combat.units.is_empty(), "{:?}", g.s.combat.units.first().map(|u| u.health));
    let c = g.car(id).unwrap();
    assert!(c.guns[0].ammo.n < 10);
}
#[test]
fn a_ridden_car_shields_its_driver() {
    let mut g = flat();
    let id = drive(&mut g, "car", "coal");
    g.hurt_player(Harm::Physical, 100_000);
    assert_eq!(g.s.player.harm, 0);
    assert!(g.car(id).unwrap().harm > 0);
    for _ in 0..20 { g.hurt_player(Harm::Explosion, 100_000); if g.s.garage.riding.is_none() { break; } }
    assert!(g.s.garage.cars.is_empty() && g.s.garage.riding.is_none() && g.s.player.down.is_none());
}
#[test]
fn biters_go_for_a_parked_car() {
    let mut g = flat();
    let car = g.p.item("car");
    let id = g.add_car(car, C * T + 40 * T, C * T, 0);
    let k = kind(&g, "small-biter");
    g.hatch(k, C + 48, C, 0);
    g.s.combat.units[0].mode = Mode::Hunt;
    run(&mut g, 600);
    run(&mut g, 600);
    assert!(g.car(id).unwrap().harm > 0);
}
#[test]
fn a_repair_pack_mends_a_car() {
    let mut g = flat();
    let car = g.p.item("car");
    let id = g.add_car(car, C * T + 3 * T, C * T, 0);
    g.hurt_car(id, Harm::Explosion, 200_000);
    let was = g.car(id).unwrap().harm; assert!(was > 0);
    let i = g.p.item("repair-pack"); g.s.player.hand = Stack::new(i, 5);
    g.s.player.aim = (C * T + 3 * T, C * T); g.s.player.aim_world = true; g.s.player.left = true;
    run(&mut g, 60);
    assert!(g.car(id).unwrap().harm < was);
}

// ---- spidertron ----

#[test]
fn a_spidertron_walks_over_anything_at_46_km_an_hour() {
    let mut g = flat();
    let i = g.p.item("spidertron");
    for y in C - 6..C + 6 { put(&mut g, "stone-wall", C + 12, y, 0); for x in C + 20..C + 23 { g.s.world.water[World::ix(x, y).unwrap()] = true; } }
    let id = g.add_car(i, C * T, C * T, 0);
    g.enter();
    g.s.player.keys[1] = true;
    run(&mut g, 60);
    let x = g.car(id).unwrap().x;
    run(&mut g, 600);
    near((g.car(id).unwrap().x - x) as i64 * 2160 / 600 / 256, 460, 8);
}
#[test]
fn exoskeletons_speed_a_spidertron_up() {
    let mut g = flat();
    let i = g.p.item("spidertron");
    let id = g.add_car(i, C * T, C * T, 0);
    let (r, l) = (g.p.item("fission-reactor-equipment"), g.p.item("exoskeleton-equipment"));
    g.grid_fill(GridOf::Car(id), r, 1); g.grid_fill(GridOf::Car(id), l, 2);
    g.enter();
    g.s.player.keys[1] = true;
    run(&mut g, 200);
    let x = g.car(id).unwrap().x;
    run(&mut g, 600);
    near((g.car(id).unwrap().x - x) as i64 * 2160 / 600 / 256, 680, 10);
}
#[test]
fn a_spidertron_goes_where_it_is_sent_and_shoots_alone() {
    let mut g = flat();
    let i = g.p.item("spidertron");
    let id = g.add_car(i, C * T, C * T, 0);
    g.pick_spiders((C * T - T, C * T - T), (C * T + T, C * T + T), false);
    assert_eq!(g.s.garage.picked, vec![id]);
    g.send_spiders(C * T + 30 * T, C * T, false); g.send_spiders(C * T + 30 * T, C * T + 20 * T, true);
    run(&mut g, 60 * 12);
    let c = g.car(id).unwrap();
    assert!((c.x - C * T - 30 * T).abs() < T && (c.y - C * T - 20 * T).abs() < T, "{} {}", c.x - C * T, c.y - C * T);
    let r = g.p.item("rocket"); assert_eq!(g.load_car(id, Stack::new(r, 20), true), 20);
    let k = kind(&g, "medium-biter");
    let (x, y) = (g.car(id).unwrap().x, g.car(id).unwrap().y);
    g.hatch(k, x / T + 20, y / T, 0);
    run(&mut g, 240);
    assert!(g.s.combat.units.is_empty());
}
#[test]
fn the_remote_drives_from_afar() {
    let mut g = flat();
    let i = g.p.item("spidertron");
    let id = g.add_car(i, C * T + 90 * T, C * T, 0);
    let me = (g.s.player.x, g.s.player.y);
    g.s.garage.pilot = Some(id);
    g.s.player.keys[1] = true;
    run(&mut g, 120);
    assert!(g.car(id).unwrap().x > C * T + 92 * T);
    assert_eq!((g.s.player.x, g.s.player.y), me, "the body stays where it is");
    g.enter();
    assert!(g.s.garage.pilot.is_none());
}

// ---- armor and equipment ----

#[test]
fn armor_adds_slots_and_will_not_come_off_full() {
    let mut g = flat();
    let n = g.s.player.inv.len();
    for (a, more) in [("modular-armor", 10), ("power-armor", 20), ("power-armor-mk2", 30)] {
        let i = give(&mut g, a, 1); g.s.player.take(i, 1);
        g.put_on(i);
        assert_eq!(g.s.player.inv.len(), n + more, "{a}");
        let s = g.undress(); assert_eq!(s.item, i); assert_eq!(g.s.player.inv.len(), n);
    }
    let i = g.p.item("power-armor"); g.put_on(i);
    let p = g.p.clone(); let o = p.item("iron-ore");
    g.s.player.add(&p, o, 100_000);
    g.armor_click(true);
    assert_eq!(g.s.player.armor.n, 1, "it stays on");
    assert_eq!(g.s.player.count(o), 50 * (n as u32 + 20));
}
#[test]
fn a_dead_players_armor_keeps_its_equipment() {
    let mut g = flat();
    suit(&mut g, "power-armor", &[("exoskeleton-equipment", 1), ("battery-equipment", 3)]);
    let p = g.p.clone(); let o = p.item("iron-ore");
    let all = g.s.player.add(&p, o, 100_000);
    g.hurt_player(Harm::Acid, 100_000_000);
    assert!(g.s.player.down.is_some());
    assert!(g.s.combat.corpses[0].items.iter().filter(|s| s.item == o).map(|s| s.n).sum::<u32>() == all, "nothing is lost");
    let (x, y) = (g.s.combat.corpses[0].x, g.s.combat.corpses[0].y);
    let n = g.p.combat.player.respawn as u32 + 5; run(&mut g, n);
    g.s.player.x = x + T; g.s.player.y = y; g.s.player.aim = (x, y); g.s.player.aim_world = true; g.s.player.right = true;
    run(&mut g, 240);
    assert_eq!(g.s.garage.suit.gear.len(), 4, "worn again");
    assert_eq!(g.s.player.count(o), all);
}
#[test]
fn grids_have_the_real_sizes() {
    let g = flat();
    for (i, s) in [("modular-armor", (5, 5)), ("power-armor", (6, 8)), ("power-armor-mk2", (10, 10)), ("tank", (6, 8)), ("spidertron", (10, 6))] { assert_eq!(g.p.items[g.p.item(i) as usize].grid.map(|g| (g.0 as i32, g.1 as i32)), Some(s), "{i}"); }
}
#[test]
fn shields_take_harm_first_and_come_back() {
    let mut g = flat();
    suit(&mut g, "power-armor-mk2", &[("fission-reactor-equipment", 1), ("energy-shield-equipment", 2)]);
    run(&mut g, 1200);
    let p = g.p.clone();
    assert_eq!(g.s.garage.suit.shield(&p), (100_000, 100_000));
    g.hurt_player(Harm::Laser, 40_000);
    assert_eq!(g.s.player.harm, 0);
    let s = g.s.garage.suit.shield(&p).0; assert!(s < 100_000);
    let missing = 100_000 - s;
    run(&mut g, 60);
    // Twelve points a second for each shield.
    near(g.s.garage.suit.shield(&p).0 - s, missing.min(24_000), 1500);
    g.hurt_player(Harm::Impact, 5_000_000);
    assert!(g.s.player.harm > 0 || g.s.player.down.is_some());
}
#[test]
fn exoskeletons_make_you_walk_faster() {
    let walk = |n: u32| { let mut g = flat(); suit(&mut g, "power-armor-mk2", &[("fission-reactor-equipment", 1)]); if n > 0 { let e = g.p.item("exoskeleton-equipment"); assert_eq!(g.grid_fill(GridOf::Suit, e, n).1, n); } run(&mut g, 60); let x = g.s.player.x; g.s.player.keys[1] = true; run(&mut g, 600); (g.s.player.x - x) as i64 };
    let a = walk(0);
    near(walk(1) * 100 / a, 130, 2); near(walk(3) * 100 / a, 190, 2);
}
#[test]
fn solar_panels_need_the_sun_and_batteries_store() {
    let mut g = flat();
    suit(&mut g, "modular-armor", &[("solar-panel-equipment", 5), ("battery-equipment", 1)]);
    let p = g.p.clone();
    run(&mut g, 600);
    // Five panels of 30 kW for ten seconds.
    near(g.s.garage.suit.charge(&p).0 / 1000, 1500, 30);
}
#[test]
fn belts_do_not_move_you_with_immunity() {
    let mut g = flat();
    for x in C - 1..C + 20 { put(&mut g, "transport-belt", x, C, 1); }
    let x = g.s.player.x;
    suit(&mut g, "power-armor", &[("fission-reactor-equipment", 1), ("belt-immunity-equipment", 1)]);
    run(&mut g, 10); let was = g.s.player.x; run(&mut g, 60);
    assert_eq!(g.s.player.x, was); assert!(was - x < T);
}
#[test]
fn personal_lasers_defend_you() {
    let mut g = flat();
    suit(&mut g, "power-armor-mk2", &[("fission-reactor-equipment", 1), ("personal-laser-defense-equipment", 4), ("battery-mk2-equipment", 2)]);
    run(&mut g, 600);
    let k = kind(&g, "medium-biter");
    let (x, y) = (g.s.player.x, g.s.player.y);
    for i in 0..3 { g.hatch(k, x / T + 12, y / T + i, 0); }
    run(&mut g, 300);
    assert!(g.s.combat.units.is_empty());
}
#[test]
fn a_discharge_throws_enemies_back() {
    let mut g = flat();
    suit(&mut g, "power-armor-mk2", &[("fission-reactor-equipment", 1), ("discharge-defense-equipment", 1)]);
    run(&mut g, 1200);
    let k = kind(&g, "big-biter");
    let (x, y) = (g.s.player.x, g.s.player.y);
    g.hatch(k, x / T + 3, y / T, 0);
    let full = g.s.combat.units[0].health;
    g.discharge();
    let u = &g.s.combat.units[0];
    assert!(u.health < full && u.x > x + 5 * T, "{} {}", u.health, u.x - x);
    let h = u.health; g.discharge(); assert_eq!(g.s.combat.units[0].health, h, "it has to charge again");
}
#[test]
fn an_armor_in_the_inventory_can_be_fitted_out() {
    let mut g = flat();
    let a = give(&mut g, "power-armor", 1);
    let e = give(&mut g, "exoskeleton-equipment", 2);
    let (of, n) = g.grid_fill(GridOf::Item(a), e, 1);
    assert_eq!(n, 1);
    let GridOf::Item(i) = of else { panic!() };
    assert_ne!(i, a); assert_eq!(g.s.player.count(i), 1); assert_eq!(g.s.player.count(a), 0);
    assert_eq!(g.p.items[i as usize].name, g.p.items[a as usize].name);
    // Taking it out again makes a plain armor of it.
    let of = g.grid_click(of, 0, 0, true, false);
    assert_eq!(of, GridOf::Item(a));
    assert_eq!(g.s.player.count(e), 3);
}
#[test]
fn a_fixed_seed_gives_the_same_ride() {
    let ride = || { let mut g = flat(); let id = drive(&mut g, "car", "coal"); for y in 0..30 { put(&mut g, "tree", C + 20 + y, C + y % 5 - 2, 0); } g.s.player.keys = [true, false, false, false]; for t in 0..600 { g.s.player.keys[1] = t % 50 < 7; g.tick(); } let c = g.car(id).unwrap(); (c.x, c.y, c.heading, c.speed, c.harm) };
    assert_eq!(ride(), ride());
}

// ---- personal roboports ----

fn builder(g: &mut Game, robots: u32) { suit(g, "power-armor-mk2", &[("fission-reactor-equipment", 2), ("personal-roboport-equipment", 1), ("battery-mk2-equipment", 2)]); give(g, "construction-robot", robots); run(g, 60 * 12); }
fn ghosts(g: &mut Game, e: &str, n: i32) { let id = g.p.ent(e); for k in 0..n { let (x, y) = (C + 3 + k % 5, C - 5 + k / 5); let e = Ent { p: id, x, y, w: 1, h: 1, ..Ent::default() }; let k = g.as_ghost(&e); g.leave_ghost(k); } }
#[test]
fn a_personal_roboport_builds_from_the_inventory() {
    let mut g = flat();
    builder(&mut g, 15);
    let chest = give(&mut g, "iron-chest", 12);
    ghosts(&mut g, "iron-chest", 20);
    run(&mut g, 11);
    assert_eq!(g.s.garage.squad.len(), 10, "ten at a time");
    run(&mut g, 60 * 30);
    assert_eq!(g.s.world.iter().filter(|e| g.p.ents[e.p as usize].id == "iron-chest").count(), 12, "as many as there were chests");
    assert_eq!(g.s.player.plans.ghosts.len(), 8);
    assert!(g.s.garage.squad.is_empty());
    let r = g.p.item("construction-robot");
    assert_eq!(g.s.player.count(r), 15, "all back"); assert_eq!(g.s.player.count(chest), 0);
}
#[test]
fn a_personal_roboport_switched_off_sends_nobody() {
    let mut g = flat();
    builder(&mut g, 5);
    give(&mut g, "iron-chest", 12);
    g.s.garage.port_off = true;
    ghosts(&mut g, "iron-chest", 5);
    run(&mut g, 120);
    assert!(g.s.garage.squad.is_empty());
}
#[test]
fn personal_roboport_areas_add_up_like_the_wiki_says() {
    let mut g = flat();
    let i = g.p.item("power-armor-mk2"); g.put_on(i);
    let r = g.p.item("personal-roboport-equipment");
    for (n, side) in [30, 42, 52, 60, 67, 73, 79, 85, 90].iter().enumerate() { g.grid_fill(GridOf::Suit, r, 1); let k = g.port_of(&g.s.garage.suit); assert_eq!(k, (10 * (n as u32 + 1), *side, 2 * (n as u32 + 1))); }
}
#[test]
fn personal_robots_clear_trees_and_mend_the_tank() {
    let mut g = flat();
    builder(&mut g, 5);
    give(&mut g, "repair-pack", 20);
    let t = put(&mut g, "tree", C + 5, C + 5, 0);
    let e = g.s.world.get(t).unwrap().clone(); g.s.player.plans.decon.insert(t, (e.p, e.x, e.y));
    let tank = g.p.item("tank"); let id = g.add_car(tank, C * T - 6 * T, C * T, 0);
    g.hurt_car(id, Harm::Explosion, 300_000);
    run(&mut g, 60 * 60);
    assert!(g.s.world.get(t).is_none());
    assert!(g.s.player.count(g.p.item("wood")) > 0);
    assert_eq!(g.car(id).unwrap().harm, 0);
    assert!(g.s.garage.squad.is_empty());
}
#[test]
fn a_spidertron_builds_with_its_own_roboport() {
    let mut g = flat();
    let i = g.p.item("spidertron");
    let id = g.add_car(i, C * T, C * T, 0);
    for (e, n) in [("fission-reactor-equipment", 1), ("personal-roboport-mk2-equipment", 1)] { let e = g.p.item(e); assert_eq!(g.grid_fill(GridOf::Car(id), e, n).1, n); }
    let (r, c) = (g.p.item("construction-robot"), g.p.item("iron-chest")); g.load_car(id, Stack::new(r, 10), true); g.load_car(id, Stack::new(c, 10), true);
    run(&mut g, 60 * 15);
    ghosts(&mut g, "iron-chest", 10);
    run(&mut g, 60 * 20);
    assert!(g.s.player.plans.ghosts.is_empty());
    assert_eq!(g.car(id).unwrap().count(r), 10);
}
#[test]
fn a_damaged_car_is_still_damaged_when_it_is_set_down_again() {
    let mut g = flat();
    let i = g.p.item("car");
    let id = g.add_car(i, C * T + 3 * T, C * T, 0);
    let chest = g.p.item("iron-chest");
    g.load_car(id, Stack { item: chest, n: 2, hurt: 30_000 }, true);
    g.car_mut(id).unwrap().harm = 120_000;
    g.s.player.aim = (C * T + 3 * T, C * T); g.s.player.aim_world = true; g.s.player.right = true;
    run(&mut g, 120);
    assert!(g.s.garage.cars.is_empty());
    let find = |g: &Game, i: Id| *g.s.player.inv.iter().find(|s| s.n > 0 && s.item == i).unwrap();
    assert_eq!((find(&g, i).hurt, find(&g, chest).hurt), (120_000, 30_000));
    g.s.player.hand = g.s.player.draw(i, 1);
    assert!(g.place_car());
    assert_eq!(g.s.garage.cars[0].harm, 120_000);
}
#[test]
fn personal_robots_lay_and_lift_floors() {
    let mut g = flat();
    builder(&mut g, 5);
    let brick = give(&mut g, "stone-brick", 10);
    run(&mut g, 60 * 10);
    for k in 0..6 { g.s.player.plans.set_wish(C + 3 + k, C + 4, millwright::plans::Wish::Lay(brick)); }
    run(&mut g, 60 * 15);
    assert!((0..6).all(|k| g.s.world.floor.get(&(C + 3 + k, C + 4)) == Some(&brick)));
    for k in 0..6 { g.s.player.plans.set_wish(C + 3 + k, C + 4, millwright::plans::Wish::Lift); }
    run(&mut g, 60 * 15);
    assert!(g.s.world.floor.is_empty() && g.s.garage.squad.is_empty());
    assert_eq!(g.s.player.count(brick), 10);
}
#[test]
fn a_driver_can_throw_grenades() {
    let mut g = flat();
    drive(&mut g, "tank", "coal");
    let i = g.p.item("grenade"); g.s.player.hand = Stack::new(i, 5);
    g.s.player.aim = (C * T + 8 * T, C * T); g.s.player.aim_world = true;
    assert!(g.use_hand());
    assert_eq!(g.s.player.hand.n, 4);
}
#[test]
fn night_vision_gets_power_before_a_roboport_that_charges() {
    let mut g = flat();
    suit(&mut g, "power-armor-mk2", &[("fission-reactor-equipment", 1), ("personal-roboport-mk2-equipment", 1), ("night-vision-equipment", 1)]);
    g.s.world.tick = 25_200 + 12_000;
    run(&mut g, 60);
    assert!(g.s.garage.aid.night);
}
#[test]
fn a_spidertron_sees_around_itself_and_a_tank_does_not() {
    let mut g = flat();
    let (far, at) = (C + 400, |g: &Game| g.s.world.in_sight(C + 400, C));
    let i = g.p.item("tank"); g.add_car(i, far * T, C * T, 0); run(&mut g, 700); assert!(!at(&g));
    let i = g.p.item("spidertron"); g.add_car(i, far * T, C * T, 0); run(&mut g, 700); assert!(at(&g));
}
#[test]
fn belts_carry_a_spidertron_unless_it_is_immune() {
    for still in [false, true] {
        let mut g = flat();
        for y in C - 5..C + 6 { for x in C - 8..C + 40 { put(&mut g, "transport-belt", x, y, 1); } }
        let i = g.p.item("spidertron"); let id = g.add_car(i, C * T, C * T, 0);
        if still { for (e, n) in [("fission-reactor-equipment", 1), ("belt-immunity-equipment", 1)] { let e = g.p.item(e); g.grid_fill(GridOf::Car(id), e, n); } }
        run(&mut g, 300);
        let moved = g.car(id).unwrap().x - C * T;
        if still { assert!(moved < T / 4, "{moved}"); } else { assert!(moved > 4 * T, "{moved}"); }
    }
}
#[test]
fn personal_robots_can_be_shot_down() {
    let mut g = flat();
    builder(&mut g, 1);
    give(&mut g, "iron-chest", 1);
    ghosts(&mut g, "iron-chest", 1);
    while g.s.garage.squad.is_empty() { g.tick(); }
    let id = g.s.garage.squad[0].id;
    g.hurt_robot(id, Harm::Physical, 1_000_000);
    assert!(g.s.garage.squad.is_empty());
    assert_eq!(g.s.player.count(g.p.item("construction-robot")), 0);
}

// ---- what 2.0 changed about driving, and the red limit ----

#[test]
fn cars_and_tanks_refuel_from_their_trunk() {
    for item in ["car", "tank"] {
        let mut g = flat();
        let id = drive(&mut g, item, "");
        let (wood, plate) = (g.p.item("wood"), g.p.item("iron-plate"));
        let c = g.car_mut(id).unwrap();
        c.trunk[0] = Stack::new(plate, 50); c.trunk[3] = Stack::new(wood, 40);
        g.s.player.keys[0] = true;
        run(&mut g, 60);
        let c = g.car(id).unwrap();
        assert!(c.speed > 0, "{item} drives on what it carries");
        assert_eq!((c.fuel[0].item, c.trunk[3].n, c.trunk[0].n), (wood, 0, 50), "{item}: the wood is in the tank, the plates stay");
        assert!(c.fuel[0].n < 40);
    }
    // Fuel cells for a reactor do not burn in an engine.
    let mut g = flat();
    let id = drive(&mut g, "car", "");
    let cell = g.p.item("uranium-fuel-cell");
    g.car_mut(id).unwrap().trunk[0] = Stack::new(cell, 5);
    g.s.player.keys[0] = true;
    run(&mut g, 60);
    assert_eq!(g.car(id).unwrap().speed, 0);
}
#[test]
fn driving_by_heading_goes_the_way_of_the_key() {
    for item in ["car", "tank"] {
        for (keys, h) in [([true, false, false, false], 0), ([false, false, true, false], 32768), ([true, false, false, true], 57344), ([false, true, false, false], 16384)] {
            let mut g = flat();
            g.s.garage.by_heading = true;
            let id = drive(&mut g, item, "coal");
            g.car_mut(id).unwrap().heading = 24576 + 100;
            g.s.player.keys = keys;
            run(&mut g, 400);
            let c = g.car(id).unwrap();
            assert_eq!(c.heading, h, "{item} {keys:?}");
            assert!(c.speed > 0);
        }
    }
}
#[test]
fn driving_by_heading_gets_away_from_a_wall() {
    let mut g = flat();
    g.s.garage.by_heading = true;
    let id = drive(&mut g, "car", "coal");
    // Its nose against water: only backwards is there a way to turn.
    for y in C - 9..C + 10 { for x in C + 2..C + 6 { g.s.world.water[(y * SIZE + x) as usize] = true; } }
    g.s.world.version += 1;
    g.s.player.keys = [false, false, false, true];
    run(&mut g, 900);
    assert!(g.car(id).unwrap().x < (C - 10) * T, "it is at {}", g.car(id).unwrap().x / T - C);
}
#[test]
fn steering_falls_into_the_main_directions() {
    for (off, want) in [(600, 16384), (-600, 16384), (1500, 17884)] {
        let mut g = flat();
        let id = drive(&mut g, "tank", "coal");
        g.car_mut(id).unwrap().heading = 16384 + off;
        g.s.player.keys[0] = true;
        run(&mut g, 30);
        assert_eq!(g.car(id).unwrap().heading, want, "{off}");
    }
}
#[test]
fn the_red_limit_closes_the_trunk_to_machines_only() {
    let mut g = flat();
    let id = drive(&mut g, "car", "");
    let plate = g.p.item("iron-plate");
    g.car_mut(id).unwrap().limit = Some(2);
    let (x, y) = (C, C);
    let mut had = 0;
    while g.car_wants(x, y, plate) == Some(true) { had += g.car_put(x, y, Stack::new(plate, 1)).unwrap(); }
    assert_eq!(had, 200);
    let p = g.p.clone();
    assert_eq!(g.car(id).unwrap().space(&p, plate), 0, "robots stop there too");
    assert_eq!(g.load_car(id, Stack::new(plate, 100), true), 100, "by hand it takes more");
}
#[test]
fn the_settings_of_a_vehicle_stay_with_it_when_it_is_picked_up() {
    let mut g = flat();
    let coal = g.p.item("coal");
    let car = g.p.item("car");
    let id = g.add_car(car, C * T, C * T, 0);
    { let c = g.car_mut(id).unwrap(); c.limit = Some(5); c.kept.insert(3, coal); }
    g.s.player.aim = (C * T, C * T); g.s.player.aim_world = true; g.s.player.right = true;
    run(&mut g, 200);
    assert!(g.s.garage.cars.is_empty());
    let i = g.s.player.inv.iter().find(|s| s.n > 0).unwrap().item;
    assert_eq!(g.p.base_of(i), car);
    let id = g.add_car(i, C * T, C * T, 0);
    let c = g.car(id).unwrap();
    assert_eq!((c.limit, c.kept.get(&3)), (Some(5), Some(&coal)));
}
#[test]
fn a_spidertron_keeps_its_trunk_in_order() {
    let mut g = flat();
    let i = g.p.item("spidertron");
    let id = g.add_car(i, C * T, C * T, 0);
    let (a, b) = (g.p.item("iron-plate"), g.p.item("wood"));
    let c = g.car_mut(id).unwrap();
    c.trunk[7] = Stack::new(a.max(b), 5); c.trunk[9] = Stack::new(a.min(b), 5);
    run(&mut g, 11);
    let c = g.car(id).unwrap();
    assert_eq!((c.trunk[0].item, c.trunk[1].item, c.trunk[7].n), (a.min(b), a.max(b), 0));
}

// ---- remotes and stand-ins ----

#[test]
fn each_remote_in_the_quickbar_remembers_its_own_spidertrons() {
    use millwright::{plans::Tool, player::Link, ui::{Act, Mouse, Ui}};
    let mut g = flat();
    let mut ui = Ui::new(1280, 720);
    let i = g.p.item("spidertron");
    let v: Vec<u32> = (0..3).map(|k| g.add_car(i, (C + 12 * k) * T, C * T, 0)).collect();
    let at = |k: usize| (((C + 12 * k as i32) * T - T, C * T - T), ((C + 12 * k as i32) * T + T, C * T + T));
    for k in 0..2 { g.s.player.tool = Tool::Spider; let q = at(k); g.pick_spiders(q.0, q.1, false); ui.press(&mut g, Act::Quick(k), Mouse::Left); }
    assert!(matches!(g.s.player.quick[ui.shown_bar(0) * 10], Some(Link::Spiders(_))));
    // Another choice in the hand leaves those in the quickbar as they are.
    let q = at(2); g.pick_spiders(q.0, q.1, false);
    for k in 0..2 { ui.press(&mut g, Act::Quick(k), Mouse::Left); assert_eq!((g.s.player.tool, g.s.garage.picked.clone()), (Tool::Spider, vec![v[k]])); }
    g.send_spiders(C * T, (C + 20) * T, false);
    run(&mut g, 300);
    assert!(g.car(v[1]).unwrap().y > (C + 10) * T && g.car(v[0]).unwrap().y == C * T);
}
#[test]
fn any_number_of_armors_keep_their_equipment() {
    let mut g = flat();
    let (armor, legs) = (g.p.item("power-armor"), g.p.item("exoskeleton-equipment"));
    let chest = put(&mut g, "steel-chest", C + 5, C, 0);
    let more = put(&mut g, "steel-chest", C + 6, C, 0);
    let mut had = vec![];
    for k in 0..80 {
        let i = give(&mut g, "power-armor", 1); give(&mut g, "exoskeleton-equipment", 1);
        let (to, n) = g.grid_fill(GridOf::Item(i), legs, 1);
        g.s.player.take(legs, 1);
        assert_eq!(n, 1);
        let GridOf::Item(i) = to else { panic!() };
        assert_eq!(g.s.player.take(i, 1), 1);
        had.push(i);
        let to = if k < 48 { chest } else { more };
        g.s.world.get_mut(to).unwrap().slots[k % 48] = Stack::new(i, 1);
        g.tick();
    }
    let mut d = had.clone(); d.sort(); d.dedup();
    assert_eq!(d.len(), 80);
    // A saved game keeps them too.
    let g = Game::from_state(Protos::base(), serde_json::from_str(&serde_json::to_string(&g.s).unwrap()).unwrap());
    for i in had { assert_eq!(g.p.base_of(i), armor); assert_eq!(g.s.garage.kept[&i].grid.gear.len(), 1); }
}

// ---- vehicles in the planners ----

use millwright::{motorpool::*, personal::*, plans::*};
/// A roboport with robots, power and a chest of things, and construction robotics known.
fn yard(g: &mut Game, store: &[(&str, u32)]) -> (u32, u32) {
    let port = put(g, "roboport", C - 12, C - 2, 0);
    let bot = g.p.item("construction-robot");
    g.s.world.get_mut(port).unwrap().slots[0] = Stack::new(bot, 20);
    g.s.world.get_mut(port).unwrap().energy = 100_000_000;
    let chest = put(g, "storage-chest", C - 8, C - 8, 0);
    let p = g.p.clone();
    for (k, (i, n)) in store.iter().enumerate() { g.s.world.get_mut(chest).unwrap().slots[k] = Stack::new(p.item(i), *n); }
    g.s.world.version += 1;
    g.s.robots.leaves = true;
    (port, chest)
}
fn powered(g: &mut Game, port: u32, ticks: u32) { for _ in 0..ticks { if let Some(e) = g.s.world.get_mut(port) { e.energy = 100_000_000; } g.tick(); } }
fn held(g: &Game, chest: u32, item: &str) -> u32 { let i = g.p.item(item); g.s.world.get(chest).unwrap().slots.iter().filter(|s| s.n > 0 && g.p.base_of(s.item) == i).map(|s| s.n).sum() }

#[test]
fn robots_take_a_marked_vehicle_away() {
    let mut g = flat();
    let (port, chest) = yard(&mut g, &[]);
    let (tank, plate, coal) = (g.p.item("tank"), g.p.item("iron-plate"), g.p.item("coal"));
    let id = g.add_car(tank, C * T, C * T, 0);
    { let c = g.car_mut(id).unwrap(); c.trunk[4] = Stack::new(plate, 7); c.fuel[0] = Stack::new(coal, 9); }
    assert!(g.use_tool(Tool::Decon, false, (C - 2, C - 2), (C + 2, C + 2)).is_none());
    assert!(g.s.garage.marked.contains(&id));
    // Nobody gets into one that is to go.
    (g.s.player.x, g.s.player.y) = (C * T + 2 * T, C * T);
    g.enter();
    assert_eq!(g.s.garage.riding, None);
    // Shift takes the mark off again, and undo brings it back.
    g.use_tool(Tool::Decon, true, (C - 2, C - 2), (C + 2, C + 2));
    assert!(g.s.garage.marked.is_empty());
    g.undo();
    assert!(g.s.garage.marked.contains(&id));
    powered(&mut g, port, 3000);
    assert!(g.s.garage.cars.is_empty());
    assert_eq!((held(&g, chest, "tank"), held(&g, chest, "iron-plate"), held(&g, chest, "coal")), (1, 7, 9));
}
#[test]
fn a_filter_of_the_deconstruction_planner_can_name_vehicles() {
    let mut g = flat();
    let (car, tank) = (g.p.item("car"), g.p.item("tank"));
    let a = g.add_car(car, C * T, C * T, 0); let b = g.add_car(tank, (C + 6) * T, C * T, 0);
    let area = ((C - 2, C - 2), (C + 9, C + 2));
    g.s.player.plans.decon_rules.cars = vec![tank];
    assert_eq!(g.chosen_cars(Tool::Decon, false, area.0, area.1).0, vec![b]);
    g.s.player.plans.decon_rules.except = true;
    assert_eq!(g.chosen_cars(Tool::Decon, false, area.0, area.1).0, vec![a]);
    g.s.player.plans.decon_rules = Default::default(); g.s.player.plans.decon_rules.wild = true;
    assert!(g.chosen_cars(Tool::Decon, false, area.0, area.1).0.is_empty(), "trees and rocks only");
}
/// A tank with everything set that can be.
fn set_up(g: &mut Game) -> u32 {
    let (tank, coal, plate, legs) = (g.p.item("tank"), g.p.item("coal"), g.p.item("iron-plate"), g.p.item("exoskeleton-equipment"));
    let id = g.add_car(tank, C * T + 60, C * T + 30, 5000);
    let c = g.car_mut(id).unwrap();
    c.kept.insert(2, coal); c.limit = Some(20); c.name = "Mule".into();
    c.logi.sections = vec![Section { name: String::new(), on: true, times: 1000, asks: vec![Ask { item: plate, min: 50, max: Some(100) }] }];
    c.grid.put(legs, 1, 1);
    id
}
#[test]
fn a_blueprint_holds_a_vehicle_and_robots_build_it() {
    let mut g = flat();
    let (port, chest) = yard(&mut g, &[("tank", 1), ("exoskeleton-equipment", 1)]);
    let id = set_up(&mut g);
    let want = Trim::of(g.car(id).unwrap());
    let pr = g.use_tool(Tool::Copy, false, (C - 2, C - 2), (C + 2, C + 2)).unwrap();
    assert_eq!((pr.cars.len(), pr.w, pr.h), (1, 3, 3));
    assert_eq!(pr.icons, vec![millwright::circuits::Sig::Item(g.p.item("tank"))]);
    assert!(g.place_print(&pr, C + 5, C - 7, 0, "Pasted"));
    powered(&mut g, port, 3000);
    assert_eq!((g.s.garage.cars.len(), g.s.garage.ghosts.len()), (2, 0));
    let c = g.s.garage.cars.iter().find(|c| c.id != id).unwrap();
    assert_eq!((c.x, c.y, c.heading), ((C + 6) * T + 60, (C - 6) * T + 30, 5000));
    assert_eq!(Trim::of(c), want);
    assert_eq!((held(&g, chest, "tank"), held(&g, chest, "exoskeleton-equipment")), (0, 0));
}
#[test]
fn a_blueprint_with_vehicles_turns_flips_and_goes_through_a_string() {
    let mut g = flat();
    set_up(&mut g);
    put(&mut g, "steel-chest", C + 4, C + 1, 0);
    let pr = g.use_tool(Tool::Copy, false, (C - 2, C - 2), (C + 4, C + 2)).unwrap();
    let p = g.p.clone();
    let mut t = pr.clone();
    t.turn(&p, false);
    assert_eq!((t.w, t.h, t.cars[0].heading), (pr.h, pr.w, 5000 + 16384));
    assert_eq!((t.cars[0].x, t.cars[0].y), (pr.h * T - pr.cars[0].y, pr.cars[0].x));
    for _ in 0..3 { t.turn(&p, false); }
    assert_eq!(t.cars, pr.cars);
    t.flip(&p, false);
    assert_eq!((t.cars[0].heading, t.cars[0].x), (65536 - 5000, pr.w * T - pr.cars[0].x));
    t.flip(&p, false);
    assert_eq!(t.cars, pr.cars);
    let k = g.import(&g.export_print(&pr), None).unwrap();
    let millwright::sheets::What::Print(back) = &g.s.player.plans.shelf[&k].what else { panic!() };
    assert_eq!(back.cars, pr.cars);
}
#[test]
fn a_vehicle_from_a_string_of_the_real_game() {
    let g = flat();
    let v = serde_json::json!({ "name": "car", "position": { "x": 1.5, "y": 2.25 }, "orientation": 0.25, "trunk_inventory": { "bar": 4, "filters": [{ "index": 1, "name": "coal" }] } });
    let c = g.car_from(&v).unwrap();
    assert_eq!((c.x, c.y, c.heading, c.trim.limit, c.trim.only.get(&0)), (384, 576, 16384, Some(4), Some(&g.p.item("coal"))));
}
#[test]
fn a_vehicle_set_down_on_its_ghost_takes_it_over() {
    let mut g = flat();
    let car = give(&mut g, "car", 1);
    g.s.player.aim_world = true;
    g.s.player.aim = ((C + 5) * T, C * T);
    g.grab(car);
    g.plan_car(0);
    assert_eq!(g.s.garage.ghosts.len(), 1);
    let k = *g.s.garage.ghosts.keys().next().unwrap();
    { let q = g.s.garage.ghosts.get_mut(&k).unwrap(); q.heading = 9000; q.trim.limit = Some(3); }
    g.s.player.aim.0 += 100;
    assert!(g.place_car());
    let c = &g.s.garage.cars[0];
    assert_eq!((c.x, c.heading, c.limit, g.s.garage.ghosts.len()), ((C + 5) * T, 9000, Some(3), 0));
}
#[test]
fn a_destroyed_vehicle_leaves_a_ghost() {
    let mut g = flat();
    let id = set_up(&mut g);
    g.hurt_car(id, Harm::Physical, 100_000_000);
    assert!(g.s.garage.ghosts.is_empty(), "not before construction robotics");
    let id = set_up(&mut g);
    let want = Trim::of(g.car(id).unwrap());
    g.s.robots.leaves = true;
    g.hurt_car(id, Harm::Physical, 100_000_000);
    assert_eq!(g.s.garage.ghosts.values().next().unwrap().trim, want);
}
#[test]
fn settings_go_from_one_vehicle_to_another_with_shift_and_the_buttons() {
    use millwright::ui::{Mouse, Ui};
    let mut g = flat();
    let a = set_up(&mut g);
    let (tank, car, spider) = (g.p.item("tank"), g.p.item("car"), g.p.item("spidertron"));
    let to = [g.add_car(tank, (C + 5) * T, C * T, 0), g.add_car(car, (C - 5) * T, C * T, 0), g.add_car(spider, C * T, (C + 6) * T, 0)];
    let legs = give(&mut g, "exoskeleton-equipment", 1);
    (g.s.player.x, g.s.player.y) = (C * T, (C + 3) * T);
    let want = Trim::of(g.car(a).unwrap());
    let mut ui = Ui::new(1280, 720);
    ui.shift = true;
    let mut click = |g: &mut Game, id: u32, b: Mouse| { let c = g.car(id).unwrap().at(); ui.mouse = ui.to_screen(g, c.0, c.1); ui.mouse_down(g, b); ui.mouse_up(g, b); };
    click(&mut g, a, Mouse::Right);
    for id in to { click(&mut g, id, Mouse::Left); }
    let c = Trim::of(g.car(to[0]).unwrap());
    assert_eq!((c.only, c.limit, c.asks, c.gear, c.name.as_str()), (want.only.clone(), Some(20), want.asks.clone(), want.gear.clone(), ""));
    assert_eq!(g.s.player.count(legs), 0, "the equipment came out of the inventory");
    let c = Trim::of(g.car(to[1]).unwrap());
    assert_eq!((c.only, c.limit, c.asks.len()), (want.only.clone(), Some(20), 0), "a car asks for nothing");
    let c = Trim::of(g.car(to[2]).unwrap());
    assert_eq!((c.limit, c.asks), (None, want.asks));
    assert_eq!(g.gear_wanted(to[2]), want.gear, "there was no second one: robots can bring it");
    // Each can be undone.
    g.undo(); g.undo();
    let c = g.car(to[1]).unwrap();
    assert!(c.kept.is_empty() && c.limit.is_none());
    assert_eq!(g.car(to[0]).unwrap().limit, Some(20));
}
#[test]
fn personal_robots_build_and_take_away_vehicles() {
    let mut g = flat();
    suit(&mut g, "power-armor-mk2", &[("personal-roboport-mk2-equipment", 1), ("fission-reactor-equipment", 1)]);
    give(&mut g, "construction-robot", 10);
    let car = give(&mut g, "car", 1);
    run(&mut g, 600);
    let q = CarPlan { item: car, x: (C + 6) * T, y: C * T, heading: 0, trim: Trim::default() };
    g.place_car_plans(vec![q], 0, &mut vec![]);
    run(&mut g, 600);
    assert_eq!((g.s.garage.cars.len(), g.s.player.count(car)), (1, 0));
    g.use_tool(Tool::Decon, false, (C + 4, C - 2), (C + 8, C + 2));
    run(&mut g, 600);
    assert_eq!((g.s.garage.cars.len(), g.s.player.count(car)), (0, 1));
}
#[test]
fn a_slowdown_capsule_leaves_vehicles_alone() {
    let go = |thrown: bool| {
        let mut g = flat();
        let i = g.p.item("spidertron");
        let id = g.add_car(i, C * T, C * T, 0);
        g.enter();
        let c = g.p.combat.capsule_of[g.p.item("slowdown-capsule") as usize].clone().unwrap();
        if thrown { g.open(&c, C * T, C * T); }
        g.s.player.keys[1] = true;
        run(&mut g, 300);
        g.car(id).unwrap().x
    };
    assert_eq!(go(true), go(false));
}
#[test]
fn leaning_on_something_does_no_harm() {
    for (item, fuel) in [("tank", "coal"), ("car", "coal"), ("tank", "nuclear-fuel"), ("car", "nuclear-fuel")] {
        for wall in [false, true] {
            // This one breaks through a wall from half a tile away.
            if wall && (item, fuel) == ("tank", "nuclear-fuel") { continue; }
            let mut g = flat();
            let id = drive(&mut g, item, fuel);
            for y in C - 5..C + 5 { if wall { put(&mut g, "stone-wall", C + 2, y, 0); } else { g.s.world.water[World::ix(C + 2, y).unwrap()] = true; } }
            // It rolls up to it, and may knock against it once; then the key stays down.
            g.s.player.keys[0] = true;
            run(&mut g, 200);
            let walls = |g: &Game| (C - 5..C + 5).map(|y| g.s.world.at(C + 2, y).map_or(0, |e| g.health(e))).sum::<i64>();
            let (had, stood) = (g.car(id).unwrap().harm, walls(&g));
            assert!(had < 250_000, "{item} {had}");
            run(&mut g, 600);
            assert_eq!((g.car(id).unwrap().harm, walls(&g)), (had, stood), "{item} {fuel} {wall}");
            assert!(g.car(id).unwrap().x < (C + 2) * T, "{item} {fuel} {wall} {}", (g.car(id).unwrap().x - C * T) as f32 / 256.0);
        }
    }
    // Run into at speed, it hurts both.
    let mut g = flat();
    let id = drive(&mut g, "car", "coal");
    let w = put(&mut g, "stone-wall", C + 30, C, 0);
    g.s.player.keys[0] = true;
    for _ in 0..600 { g.tick(); if g.car(id).map_or(true, |c| c.harm > 0) { break; } }
    assert!(g.car(id).map_or(true, |c| c.harm > 20_000));
    assert!(g.s.world.get(w).map_or(true, |e| g.health(e) < 350_000));
    // A tank still pushes a tree over from where it stands.
    let mut g = flat();
    drive(&mut g, "tank", "coal");
    let t = put(&mut g, "tree", C + 2, C, 0);
    g.s.player.keys[0] = true;
    run(&mut g, 120);
    assert!(g.s.world.get(t).is_none());
}
#[test]
fn a_launcher_that_cools_down_is_not_out_of_ammunition() {
    let mut g = flat();
    let (i, r) = (g.p.item("spidertron"), g.p.item("rocket"));
    let id = g.add_car(i, C * T, C * T, 0);
    g.enter();
    g.car_mut(id).unwrap().guns[2].ammo = Stack::new(r, 3);
    let k = kind(&g, "behemoth-biter");
    g.hatch(k, C + 15, C, 0);
    g.s.combat.units[0].stunned = 1 << 40;
    g.s.player.aim = (g.s.combat.units[0].x, g.s.combat.units[0].y); g.s.player.aim_world = true;
    g.s.player.trigger = Some(false);
    let said = |g: &Game| g.messages.iter().any(|m| m.0.contains("No ammunition"));
    for _ in 0..600 { let m = &g.car(id).unwrap().guns[2]; if m.ammo.n + m.open.n == 0 { break; } assert!(!said(&g)); g.tick(); }
    run(&mut g, 200);
    assert!(said(&g), "once it is empty it says so");
}
#[test]
fn both_guns_come_back_from_a_body() {
    let mut g = flat();
    let p = g.p.clone();
    g.s.player.guns = [Stack::new(p.item("submachine-gun"), 1), Stack::new(p.item("shotgun"), 1), Stack::default()];
    g.s.player.ammo = [Stack::new(p.item("piercing-rounds-magazine"), 20), Stack::new(p.item("shotgun-shell"), 9), Stack::default()];
    g.hurt_player(Harm::Physical, 10_000_000);
    for _ in 0..3000 { g.tick(); if g.s.player.down.is_none() { break; } }
    let c = &g.s.combat.corpses[0]; g.s.player.aim = (c.x, c.y); (g.s.player.x, g.s.player.y) = (c.x, c.y + 2 * T);
    g.s.player.aim_world = true;
    assert!(g.loot());
    let mut v: Vec<String> = g.s.player.guns.iter().filter(|s| s.n > 0).map(|s| p.items[s.item as usize].id.clone()).collect(); v.sort();
    assert_eq!(v, ["pistol", "shotgun", "submachine-gun"]);
    assert_eq!(g.s.player.guns.iter().position(|s| s.item == p.item("shotgun")).map(|k| g.s.player.ammo[k].n), Some(9));
}
fn spiders(g: &mut Game, n: i32) -> Vec<u32> { let i = g.p.item("spidertron"); let v: Vec<u32> = (0..n).map(|k| g.add_car(i, (C + 6 * k) * T, C * T, 0)).collect(); g.s.garage.picked = v.clone(); v }
#[test]
fn spidertrons_that_follow_keep_apart() {
    let mut g = flat();
    let v = spiders(&mut g, 4);
    (g.s.player.x, g.s.player.y) = ((C + 40) * T, C * T);
    let at = (g.s.player.x, g.s.player.y);
    g.send_spiders(at.0, at.1, true);
    let apart = |g: &Game| v.iter().flat_map(|a| v.iter().filter(move |b| *b > a).map(move |b| (*a, *b))).map(|(a, b)| { let (a, b) = (g.car(a).unwrap(), g.car(b).unwrap()); (((a.x - b.x) as i64).pow(2) + ((a.y - b.y) as i64).pow(2)).isqrt() }).min().unwrap();
    for x in [40, 80] {
        g.s.player.x = (C + x) * T;
        run(&mut g, 900);
        assert!(apart(&g) > T as i64 * 2, "{}", apart(&g));
        for i in &v { let c = g.car(*i).unwrap(); assert!((c.x - g.s.player.x).abs() < 10 * T && (c.y - g.s.player.y).abs() < 10 * T); assert_eq!(c.goals, vec![millwright::vehicles::Goal::Player]); }
    }
    // Without Shift it is only a place to go to.
    g.send_spiders((C + 80) * T, C * T, false);
    assert!(matches!(g.car(v[0]).unwrap().goals[0], millwright::vehicles::Goal::To(..)));
}
#[test]
fn spidertrons_follow_trains_creatures_and_buildings() {
    use millwright::vehicles::Goal;
    let mut g = flat();
    (g.s.player.x, g.s.player.y) = ((C - 60) * T, C * T);
    let v = spiders(&mut g, 1);
    let chest = put(&mut g, "steel-chest", C + 20, C + 10, 0);
    g.send_spiders((C + 20) * T + 100, (C + 10) * T + 100, true);
    assert_eq!(g.car(v[0]).unwrap().goals, vec![Goal::Ent(chest)]);
    run(&mut g, 600);
    assert!((g.car(v[0]).unwrap().x - (C + 20) * T).abs() < 8 * T);
    g.s.world.remove(chest);
    run(&mut g, 3);
    assert!(g.car(v[0]).unwrap().goals.is_empty(), "what is gone is not followed");
    let k = kind(&g, "small-biter");
    g.hatch(k, C + 50, C, 0);
    let u = g.s.combat.units[0].id;
    let at = (g.s.combat.units[0].x, g.s.combat.units[0].y);
    g.send_spiders(at.0, at.1, true);
    assert_eq!(g.car(v[0]).unwrap().goals, vec![Goal::Unit(u)]);
    g.s.combat.units.clear();
    // A wagon on its track.
    let p = g.p.clone();
    let mut j = (C + 31, C + 40, 0);
    for _ in 0..40 { let (s, x, y, r) = millwright::rails::piece(j, 0); g.s.world.place_raw(&p, p.ent("rail"), x, y, s); j = millwright::rails::end_of(s, x, y, !r); }
    g.refresh();
    g.s.player.x = (C + 30) * T; g.s.player.y = (C + 4) * T;
    g.s.player.hand = Stack::new(p.item("locomotive"), 1); g.s.player.aim = ((C + 31) * T, C * T); g.s.player.aim_world = true;
    assert!(g.place_coach(), "{:?}", g.messages.last());
    g.s.player.x = (C - 60) * T;
    let car = g.s.trains.list[0].cars[0].id;
    let s = *g.spot_of(car).unwrap();
    g.send_spiders(s.x, s.y, false); g.send_spiders(s.x, s.y, true);
    assert_eq!(g.car(v[0]).unwrap().goals[1], Goal::Coach(car));
}
#[test]
fn a_spidertron_that_water_stops_says_so_and_goes_on_to_its_next_stop() {
    let mut g = flat();
    let v = spiders(&mut g, 1);
    for y in 5..SIZE - 5 { for x in C + 20..C + 60 { g.s.world.water[World::ix(x, y).unwrap()] = true; } }
    g.s.world.version += 1;
    g.send_spiders((C + 80) * T, (C + 6) * T, false);
    g.send_spiders((C - 20) * T, (C + 6) * T, true);
    run(&mut g, 60 * 14);
    assert!(g.messages.iter().any(|m| m.0.contains("cannot get across the water")));
    let c = g.car(v[0]).unwrap();
    assert!((c.x - (C - 20) * T).abs() < T && c.goals.is_empty(), "it is {} tiles from the start", c.x / T - C);
}
#[test]
fn the_hand_fills_up_again_after_a_vehicle() {
    for item in ["car", "tank", "spidertron"] {
        let mut g = flat();
        let i = give(&mut g, item, 2);
        g.s.player.take(i, 1); g.s.player.hand = Stack::new(i, 1);
        g.s.player.aim = (g.s.player.x + 6 * T, g.s.player.y); g.s.player.aim_world = true;
        assert!(g.place_car());
        assert_eq!((g.s.garage.cars.len(), g.s.player.hand.item, g.s.player.hand.n, g.s.player.count(i)), (1, i, 1, 0), "{item}");
    }
}
#[test]
fn a_begun_magazine_is_kept_with_the_shots_left_in_it() {
    let all = |s: &[Stack], shots: u32| s.iter().map(|s| s.n as u64 * shots as u64 * 10_000 - s.n as u64 * s.hurt as u64).sum::<u64>().div_ceil(1000) / 10;
    // Picked up with a car.
    let mut g = flat();
    let p = g.p.clone();
    let (car, m) = (p.item("car"), p.item("firearm-magazine"));
    assert_eq!(p.shots(m), 10);
    let id = g.add_car(car, C * T, C * T, 0);
    { let c = &mut g.car_mut(id).unwrap().guns[0]; c.ammo = Stack::new(m, 3); c.open = Stack::new(m, 4); }
    g.s.player.aim = (C * T, C * T); g.s.player.aim_world = true; g.s.player.right = true;
    run(&mut g, 200);
    let got: Vec<Stack> = g.s.player.inv.iter().filter(|s| s.n > 0 && s.item == m).copied().collect();
    assert_eq!((got.len(), got[0].n, got[0].fired(10), all(&got, 10)), (1, 4, 6, 34));
    // Split, joined and opened again, it is still thirty-four shots.
    let mut a = got[0]; let mut b = a.some(1); a.n -= 1; b.pour(a, 3);
    let first = b.unpack(10);
    assert_eq!((first.n, b.n, b.hurt), (4, 3, 0));
    // Two halves are one whole.
    let mut two = Stack::begun(m, 5, 10); two.pour(Stack::begun(m, 5, 10), 1); two.refill(10);
    assert_eq!((two.n, two.hurt), (1, 0));
    // Out of a turret.
    let mut g = flat();
    let t = put(&mut g, "gun-turret", C + 3, C, 0);
    { let e = g.s.world.get_mut(t).unwrap(); e.slots[0] = Stack::new(m, 2); e.held = Stack::new(m, 7); }
    let e = g.s.world.get(t).unwrap().clone();
    let v: Vec<Stack> = g.stacks(&e).into_iter().filter(|s| s.item == m).collect();
    assert_eq!(all(&v, 10), 27);
    // Dying, and changing to a gun it does not fit.
    let mut g = flat();
    g.s.player.guns = [Stack::new(p.item("pistol"), 1), Stack::default(), Stack::default()];
    g.s.player.ammo[0] = Stack::new(m, 5); g.s.player.open_mag[0] = Stack::new(m, 3);
    for s in g.s.player.inv.iter_mut() { s.n = 0; }
    let was = g.s.clone();
    g.hurt_player(Harm::Physical, 10_000_000);
    let v: Vec<Stack> = g.s.combat.corpses[0].items.iter().filter(|s| s.item == m).copied().collect();
    assert_eq!(all(&v, 10), 53);
    g.s = was;
    g.s.player.guns[0] = Stack::new(p.item("shotgun"), 1);
    give(&mut g, "shotgun-shell", 5);
    g.s.player.trigger = Some(false);
    run(&mut g, 2);
    let v: Vec<Stack> = g.s.player.inv.iter().filter(|s| s.n > 0 && s.item == m).copied().collect();
    assert_eq!(all(&v, 10), 53);
}
#[test]
fn the_kills_page_shows_who_was_killed() {
    use millwright::{ui::*, view::*};
    let mut g = flat();
    for k in ["big-biter", "small-worm", "tree"] { g.s.combat.kills.insert(k.into(), 5); }
    run(&mut g, 700);
    let mut ui = Ui::new(1280, 720);
    ui.show(Open::Stats); ui.stat_tab = 4;
    let v: Vec<_> = ui.scene(&g).into_iter().filter_map(|e| if let Elem::Prey { prey, .. } = e { prey } else { None }).collect();
    assert_eq!(v.len(), 3, "{v:?}");
    let mut sp = Sprites::default();
    for q in v { assert!(sp.prey(&g.p, q, 26).is_some(), "{q:?} has a picture"); }
}
#[test]
fn a_key_pressed_again_in_the_same_instant_sets_off() {
    use millwright::ui::Ui;
    let mut g = flat();
    let mut ui = Ui::new(1280, 720);
    let id = drive(&mut g, "car", "coal");
    ui.key_pressed(&mut g, "w"); run(&mut g, 60); ui.key_released(&mut g, "w");
    ui.key_pressed(&mut g, "s"); run(&mut g, 300);
    assert_eq!(g.car(id).unwrap().speed, 0, "it brakes to a stop and stays there");
    ui.key_released(&mut g, "s"); ui.key_pressed(&mut g, "s"); run(&mut g, 30);
    assert!(g.car(id).unwrap().speed < 0);
}
#[test]
fn night_vision_in_a_suit_works_while_a_vehicle_is_driven_from_afar() {
    let mut g = flat();
    let i = g.p.item("spidertron");
    let id = g.add_car(i, (C + 30) * T, C * T, 0);
    g.s.garage.pilot = Some(id);
    assert_eq!(millwright::vehicle_view::dark(&g, 200), 200);
    g.s.garage.aid.night = true;
    assert_eq!(millwright::vehicle_view::dark(&g, 200), 40);
}
