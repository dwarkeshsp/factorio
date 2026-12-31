//! What a second reading of the real game's wiki found: harm to vehicles, bodies and ruins, what turrets aim at, and mines.
use millwright::{aims::*, alerts::Alarm, combat::*, ordnance::*, plans::{tile, Settings}, proto::*, session::*, sim::*, ui::*, weapons::Foe, world::*};

const C: i32 = SIZE / 2;
/// Open ground with nothing on it, enemies included.
fn flat() -> Game {
    let mut g = Game::new(Protos::base(), 1);
    let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version;
    let w = &mut g.s.world;
    w.ents = vec![None]; w.built.clear(); w.free.clear(); w.hurt.clear(); w.grid = vec![0; n]; w.water = vec![false; n]; w.ore = vec![Ore::default(); n]; w.version = v + 1;
    for c in w.charted.iter_mut() { *c = true; }
    g.s.combat = Combat::new(&g.p, &g.s.world);
    g.s.combat.expand_at = u64::MAX;
    g.s.player.guns = Default::default(); g.s.player.ammo = Default::default(); g.s.player.open_mag = Default::default();
    g.s.player.x = C * T + T / 2; g.s.player.y = C * T + T / 2;
    g
}
fn put(g: &mut Game, e: &str, x: i32, y: i32) -> u32 { let p = g.p.clone(); let id = g.s.world.place_raw(&p, p.ent(e), x, y, 0); g.s.world.get_mut(id).unwrap().status = Status::Idle; id }
fn run(g: &mut Game, ticks: u32) { for _ in 0..ticks { g.tick(); } }
/// A creature that stands where it is put, and does not die.
fn stand(g: &mut Game, id: &str, x: i32, y: i32) -> u32 { let k = g.p.combat.units.iter().position(|u| u.id == id).unwrap() as u8; let u = g.hatch(k, x, y, 0); let l = g.s.combat.units.last_mut().unwrap(); l.stunned = u64::MAX; l.health = 1 << 40; u }
fn at(x: i32, y: i32) -> (i32, i32) { (x * T + T / 2, y * T + T / 2) }
fn prey(g: &Game, id: &str) -> Prey { Prey::find(&g.p, id).unwrap() }
fn car(g: &mut Game, item: &str, ride: bool) -> u32 { let i = g.p.item(item); let id = g.add_car(i, C * T, C * T + T / 2, 16384); if ride { g.enter(); assert_eq!(g.s.garage.riding, Some(id)); } id }
fn harm(g: &Game, id: u32) -> i64 { g.car(id).unwrap().harm }

#[test]
fn a_blast_hurts_a_vehicle_once_whether_or_not_somebody_drives_it() {
    let hit = |ride: bool, acid: bool| { let mut g = flat(); let id = car(&mut g, "tank", ride); let (x, y) = g.car(id).unwrap().at(); if acid { g.hurt_there(x, y, T, Harm::Acid, 100_000); } else { g.goes_off(x, y, 3 * T, &Harms::of(Harm::Explosion, 100_000), false); } assert_eq!(g.s.player.harm == 0 || !ride, true); harm(&g, id) };
    for acid in [false, true] { assert!(hit(false, acid) > 0); assert_eq!(hit(true, acid), hit(false, acid)); }
}

#[test]
fn poison_harms_neither_vehicles_nor_who_sits_in_them() {
    for ride in [false, true] {
        let mut g = flat();
        let id = car(&mut g, "tank", ride);
        let c = g.p.combat.capsule_of[g.p.item("poison-capsule") as usize].clone().unwrap();
        let (x, y) = g.car(id).unwrap().at();
        g.open(&c, x, y);
        run(&mut g, 200);
        assert_eq!((harm(&g, id), g.s.player.harm > 0), (0, !ride));
    }
}

#[test]
fn acid_on_the_ground_eats_at_vehicles_and_slows_them() {
    let far = |acid: bool| {
        let mut g = flat();
        let id = car(&mut g, "tank", true);
        let f = g.p.item("coal"); g.load_car(id, Stack::new(f, 50), true);
        if acid { for k in 0..10 { g.s.combat.pools.push(Pool { x: (C + 2 * k) * T, y: C * T + T / 2, r: 2 * T, until: 1 << 40, harm: 57_600, slow: 50 }); } }
        g.s.player.keys[0] = true;
        run(&mut g, 120);
        (g.car(id).unwrap().x - C * T, harm(&g, id), g.s.player.harm)
    };
    let (dry, wet) = (far(false), far(true));
    assert!(wet.0 < dry.0 && wet.1 > 0 && dry.1 == 0 && wet.2 == 0, "{dry:?} {wet:?}");
    // An empty one that stands in it is eaten too, and for two seconds after.
    let mut g = flat();
    g.s.player.x += 20 * T;
    let id = car(&mut g, "car", false);
    g.s.combat.pools.push(Pool { x: C * T, y: C * T, r: T, until: 60, harm: 57_600, slow: 50 });
    run(&mut g, 60); let a = harm(&g, id); run(&mut g, 100); let b = harm(&g, id); run(&mut g, 60); let c = harm(&g, id); run(&mut g, 60);
    assert!(a > 0 && b > a && c > b && harm(&g, id) == c, "{a} {b} {c}");
}

#[test]
fn the_body_stays_for_good() {
    let mut g = flat();
    let i = g.p.item("iron-plate"); let p = g.p.clone(); g.s.player.add(&p, i, 40);
    g.hurt_player(Harm::Physical, 1 << 40);
    assert_eq!(g.s.combat.corpses.len(), 1);
    g.s.player.down = None;
    g.s.world.tick += 100 * 3600 * 60;
    run(&mut g, 5);
    assert_eq!(g.s.combat.corpses.len(), 1);
}

#[test]
fn the_flamethrower_of_a_tank_sets_nothing_alight() {
    for (gun, burns) in [("flamethrower", true), ("tank-flamethrower", false)] {
        let mut g = flat();
        let u = stand(&mut g, "big-biter", C + 6, C);
        put(&mut g, "tree", C + 6, C + 1);
        let (q, ammo) = (g.p.combat.gun(gun).unwrap(), g.p.item("flamethrower-ammo"));
        let had = g.s.combat.unit(u).unwrap().health;
        for _ in 0..30 { let from = at(C, C); let to = at(C + 6, C); g.shoot(&q, ammo, from, Aim { foe: None, x: to.0, y: to.1 }); run(&mut g, 1); }
        run(&mut g, 60);
        let b = g.s.combat.unit(u).unwrap();
        assert!(b.health < had, "it hurts all the same");
        assert_eq!((b.burning.0 > 0, !g.s.combat.fires.is_empty(), !g.s.combat.blazes.is_empty()), (burns, burns, burns), "{gun}");
    }
}

#[test]
fn shooting_slows_the_player_by_the_gun() {
    let go = |gun: Option<(&str, &str)>| {
        let mut g = flat();
        stand(&mut g, "big-biter", C, C - 8);
        if let Some((a, b)) = gun { let (a, b) = (g.p.item(a), g.p.item(b)); g.equip(a, 1); g.equip(b, 50); g.s.player.aim = at(C, C - 8); g.s.player.trigger = Some(false); }
        g.s.player.keys[1] = true;
        run(&mut g, 60);
        g.s.player.x - C * T
    };
    let free = go(None);
    let k = |a, b| go(Some((a, b))) * 100 / free;
    let (smg, pistol, rocket) = (k("submachine-gun", "firearm-magazine"), k("pistol", "firearm-magazine"), k("rocket-launcher", "rocket"));
    assert!((68..=73).contains(&smg) && (18..=25).contains(&pistol) && rocket > smg, "{smg} {pistol} {rocket}");
}

#[test]
fn turrets_aim_at_what_their_list_says() {
    let first = |kind: &str, list: &[&str], only: bool, there: &[(&str, i32)]| -> Option<Prey> {
        let mut g = flat();
        let id = put(&mut g, kind, C, C);
        if kind == "gun-turret" { let m = g.p.item("firearm-magazine"); g.insert(id, m, 10, false); }
        for (u, d) in there { if *u == "biter-spawner" { let n = put(&mut g, u, C - 2, C - d - 5); g.s.combat.nests.push(n); g.s.world.get_mut(n).unwrap().prog = 1 << 40; } else { stand(&mut g, u, C, C - d); } }
        let v: Vec<Prey> = list.iter().map(|i| prey(&g, i)).collect();
        g.adjust(id, |s| { s.targets = v; s.only_targets = only; });
        run(&mut g, 30);
        let e = g.s.world.get(id).unwrap();
        g.prey_of(if e.cursor != 0 { Foe::Unit(e.cursor) } else { Foe::Ent(e.pair) })
    };
    let g = flat();
    let (small, spit, nest) = (prey(&g, "small-biter"), prey(&g, "small-spitter"), prey(&g, "biter-spawner"));
    let there = [("small-biter", 8), ("small-spitter", 12), ("biter-spawner", 9)];
    for kind in ["gun-turret", "laser-turret", "flamethrower-turret"] {
        assert_eq!(first(kind, &[], false, &there), Some(small), "{kind}: the nearest");
        assert_eq!(first(kind, &["small-spitter", "biter-spawner"], false, &there), Some(spit), "{kind}: the list from the top");
        assert_eq!(first(kind, &["medium-biter", "biter-spawner"], false, &there), Some(nest), "{kind}");
        assert_eq!(first(kind, &["medium-biter"], false, &there), Some(small), "{kind}: what is not on the list comes last");
        assert_eq!(first(kind, &["medium-biter"], true, &there), None, "{kind}: or not at all");
    }
}

#[test]
fn a_turret_changes_over_when_something_higher_in_its_list_comes_near() {
    let mut g = flat();
    let id = put(&mut g, "gun-turret", C, C);
    let m = g.p.item("firearm-magazine"); g.insert(id, m, 10, false);
    let l = vec![prey(&g, "small-spitter"), prey(&g, "small-biter")]; g.adjust(id, |s| s.targets = l);
    let a = stand(&mut g, "small-biter", C, C - 6);
    run(&mut g, 30);
    assert_eq!(g.s.world.get(id).unwrap().cursor, a);
    let b = stand(&mut g, "small-spitter", C, C - 14);
    run(&mut g, 30);
    assert_eq!(g.s.world.get(id).unwrap().cursor, b);
}

#[test]
fn ruins_stay_until_something_is_built_on_them_and_dead_enemies_lie_a_quarter_of_an_hour() {
    let mut g = flat();
    let id = put(&mut g, "gun-turret", C + 4, C);
    g.hurt_entity(id, Harm::Physical, 1 << 40);
    let u = stand(&mut g, "small-biter", C + 20, C); g.s.combat.units.last_mut().unwrap().health = 1000; g.hurt_foe(Foe::Unit(u), Harm::Physical, 1 << 40);
    run(&mut g, 5);
    assert_eq!((g.s.combat.ruins.len(), g.s.combat.bodies.len()), (1, 1));
    g.s.world.tick += LIES - 100; run(&mut g, 5);
    assert_eq!((g.s.combat.ruins.len(), g.s.combat.bodies.len()), (1, 1));
    g.s.world.tick += 100 * 3600; run(&mut g, 5);
    assert_eq!((g.s.combat.ruins.len(), g.s.combat.bodies.len()), (1, 0));
    let p = g.p.clone();
    g.raise(p.ent("stone-wall"), C + 12, C, 0, false, false);
    assert_eq!(g.s.combat.ruins.len(), 1);
    g.raise(p.ent("stone-wall"), C + 5, C + 1, 0, false, false);
    assert!(g.s.combat.ruins.is_empty());
    // A saved game keeps them.
    g.s.combat.ruin(C * T, C * T, 3);
    let s: State = serde_json::from_str(&serde_json::to_string(&g.s).unwrap()).unwrap();
    assert_eq!(s.combat.ruins.get(&tile(C, C)), Some(&3));
}

#[test]
fn a_turret_that_fights_raises_no_sign_unless_it_is_asked_for() {
    let g = flat();
    assert!(!g.s.alerts.shows(Alarm::Firing));
    for a in [Alarm::Destroyed, Alarm::Attacked, Alarm::NoAmmo, Alarm::NoMaterial] { assert!(g.s.alerts.shows(a)); }
}

#[test]
fn enemies_wait_four_minutes_to_an_hour_between_new_nests() { assert_eq!(Protos::base().combat.expansion.wait, (4 * 3600, 60 * 3600)); }

#[test]
fn an_atomic_bomb_leaves_burnt_ground() {
    let mut g = flat();
    g.s.player.x = 40 * T;
    let (floor, x, y) = (g.p.item("concrete"), C / 32 * 32 + 16, C / 32 * 32 + 16);
    for t in [(x + 11, y), (x + 13, y), (x, y + 8), (x, y + 10)] { g.s.world.floor.insert(t, floor); }
    g.s.terrain.filled.insert((x + 3, y)); g.s.terrain.filled.insert((x + 14, y));
    assert!(g.can_dig(x + 3, y));
    g.s.combat.nukes.push(Nuke { x: x * T, y: y * T, start: g.s.world.tick + 1, pct: 100 });
    run(&mut g, 80);
    assert_eq!([(x + 11, y), (x + 13, y), (x, y + 8), (x, y + 10)].map(|t| g.s.world.floor.contains_key(&t)), [false, true, false, true]);
    assert!(!g.can_dig(x + 3, y) && g.can_dig(x + 14, y));
    // It is counted for what the ground takes in: about pi times 12 times 8.5 tiles.
    run(&mut g, (SIZE / 32 * SIZE / 32) as u32 + 2);
    let n: u32 = g.s.combat.areas.iter().map(|a| a.burnt).sum();
    assert!((300..=340).contains(&n), "{n}");
}

// ---- with the mouse and the keyboard ----

fn field() -> Session { let mut s = Session::new(include_str!("../data/base.json"), 1).unwrap(); s.g = flat(); for i in s.g.s.player.inv.iter_mut() { *i = Stack::default(); } s.run(1); s }
fn px(s: &Session, x: i32, y: i32, dx: i32, dy: i32) -> (i32, i32) { let (tx, ty) = s.g.s.player.tile(); s.ui.to_screen(&s.g, (tx + x) * T + T / 2 + dx, (ty + y) * T + T / 2 + dy) }
fn to(s: &mut Session, p: (i32, i32)) { s.event(&Event::Move { x: p.0, y: p.1, ticks: 1 }); }
fn down(s: &mut Session, b: &str) { s.event(&Event::Down { button: b.into() }); s.run(1); }
fn up(s: &mut Session, b: &str) { s.event(&Event::Up { button: b.into() }); s.run(1); }
fn find(s: &Session, f: impl Fn(Act) -> bool) -> (i32, i32) { s.ui.scene(&s.g).iter().rev().find_map(|e| e.target().filter(|t| f(t.1)).map(|t| (t.0.x + t.0.w / 2, t.0.y + t.0.h / 2))).expect("nothing to press") }
fn press(s: &mut Session, f: impl Fn(Act) -> bool, b: &str) { let p = find(s, f); to(s, p); down(s, b); up(s, b); }
fn keys(s: &mut Session, k: &[&str]) { for k in k { s.event(&Event::KeyDown { key: k.to_string() }); } for k in k.iter().rev() { s.event(&Event::KeyUp { key: k.to_string() }); } s.run(1); }

#[test]
fn holding_the_right_button_goes_on_throwing() {
    let mut s = field();
    let i = s.g.p.item("grenade"); s.g.s.player.hand = Stack::new(i, 50);
    let c = s.g.p.combat.capsule_of[i as usize].clone().unwrap();
    let p = px(&s, 8, 0, 0, 0); to(&mut s, p); down(&mut s, "right");
    s.run(180);
    let left = s.g.s.player.hand.n as i64;
    let most = 181 * c.per_second / 60_000 + 1;
    assert!((50 - left - most).abs() <= 1 && left < 49, "{left} left, {most} thrown at most");
    up(&mut s, "right"); s.run(120);
    assert_eq!(s.g.s.player.hand.n as i64, left);
}

#[test]
fn the_window_of_a_turret_holds_its_list_and_copies_carry_it() {
    let mut s = field();
    let a = put(&mut s.g, "gun-turret", C + 2, C); let b = put(&mut s.g, "laser-turret", C + 2, C + 3); s.g.s.world.version += 1; s.run(1);
    let (small, spit, nest) = (prey(&s.g, "small-biter"), prey(&s.g, "small-spitter"), prey(&s.g, "biter-spawner"));
    let p = px(&s, 2, 0, 0, 0); to(&mut s, p); down(&mut s, "left"); up(&mut s, "left");
    assert_eq!(s.ui.open, Open::Entity(a));
    for (k, q) in [small, spit, nest].into_iter().enumerate() { press(&mut s, |t| t == Act::Aim(k), "left"); press(&mut s, |t| t == Act::Prey(q), "left"); }
    let list = |s: &Session, id: u32| s.g.s.world.get(id).unwrap().setup.targets.clone();
    assert_eq!(list(&s, a), vec![small, spit, nest]);
    // Dragged to another place, and one taken off with the right button.
    let (from, on) = (find(&s, |t| t == Act::Aim(2)), find(&s, |t| t == Act::Aim(0)));
    to(&mut s, from); down(&mut s, "left"); to(&mut s, on); up(&mut s, "left");
    assert_eq!(list(&s, a), vec![nest, small, spit]);
    press(&mut s, |t| t == Act::Aim(1), "right");
    press(&mut s, |t| t == Act::AimOnly, "left");
    assert_eq!((list(&s, a), s.g.s.world.get(a).unwrap().setup.only_targets), (vec![nest, spit], true));
    keys(&mut s, &["e"]);
    // Copied to a turret of another kind, and into a string and back.
    s.event(&Event::KeyDown { key: "shift".into() });
    to(&mut s, p); down(&mut s, "right"); up(&mut s, "right");
    let q = px(&s, 2, 3, 0, 0); to(&mut s, q); down(&mut s, "left"); up(&mut s, "left");
    s.event(&Event::KeyUp { key: "shift".into() });
    assert_eq!((list(&s, b), s.g.s.world.get(b).unwrap().setup.only_targets), (vec![nest, spit], true));
    let g = s.g.as_ghost(s.g.s.world.get(a).unwrap());
    let n = s.g.s.player.plans.file(millwright::sheets::Sheet::new(millwright::sheets::What::Print(millwright::plans::Print { parts: vec![g], w: 2, h: 2, ..Default::default() }), None));
    let t = s.g.export(n).unwrap();
    let n = s.g.import(&t, None).unwrap();
    let millwright::sheets::What::Print(d) = &s.g.s.player.plans.shelf[&n].what else { panic!() };
    assert_eq!((&d.parts[0].set.setup.targets, d.parts[0].set.setup.only_targets), (&vec![nest, spit], true));
}

#[test]
fn alt_y_takes_the_discharge_remote() {
    let mut s = field();
    let t = s.g.p.techs.iter().position(|t| t.id == "discharge-defense-equipment").unwrap(); s.g.finish_tech(t);
    s.event(&Event::KeyDown { key: "alt".into() }); s.event(&Event::KeyDown { key: "y".into() }); s.event(&Event::KeyUp { key: "y".into() }); s.event(&Event::KeyUp { key: "alt".into() }); s.run(1);
    assert_eq!(s.g.s.player.tool, millwright::plans::Tool::Zap);
}

#[test]
fn mines_lie_where_they_are_put_and_not_on_a_grid() {
    let mut s = field();
    let i = s.g.p.item("land-mine"); s.g.s.player.hand = Stack::new(i, 50);
    let set = |s: &mut Session, x: i32, y: i32, dx: i32, dy: i32| { let p = px(s, x, y, dx, dy); to(s, p); down(s, "left"); up(s, "left"); };
    set(&mut s, 4, 0, 90, -60);
    let e = s.g.s.world.at(C + 4, C).expect("a mine").clone();
    assert!((e.setup.nudge.0 - 90).abs() <= 8 && (e.setup.nudge.1 + 60).abs() <= 8, "{:?}", e.setup.nudge);
    // Another does not fit half on top of it, nor a wall on the tile it lies across.
    set(&mut s, 5, 0, -90, -60);
    assert!(s.g.s.world.at(C + 5, C).is_none());
    let p = s.g.p.clone();
    assert!(s.g.s.world.blocked(&p, p.ent("stone-wall"), C + 5, C, 0).is_some() && s.g.s.world.blocked(&p, p.ent("stone-wall"), C + 3, C, 0).is_none());
    set(&mut s, 5, 0, 60, -60);
    assert!(s.g.s.world.at(C + 5, C).is_some());
    // It goes off around where it lies, a plan keeps the place, and so does a quarter turn.
    let g = s.g.as_ghost(&e);
    let mut d = millwright::plans::Print { parts: vec![g], w: 1, h: 1, ..Default::default() };
    d.turn(&p, false);
    assert_eq!(d.parts[0].set.setup.nudge, (-e.setup.nudge.1, e.setup.nudge.0));
    let other = put(&mut s.g, "land-mine", C + 10, C);
    s.g.paste_settings(other, e.p, &Settings { recipe: None, setup: e.setup.clone() });
    assert_eq!(s.g.s.world.get(other).unwrap().setup.nudge, (0, 0), "settings do not move a mine");
}

#[test]
fn shotguns_are_those_of_version_two() {
    let p = Protos::base();
    let (a, b) = (p.combat.gun("shotgun").unwrap(), p.combat.gun("combat-shotgun").unwrap());
    assert_eq!((a.per_second, a.damage_pct, b.per_second, b.damage_pct), (1000, 100, 2000, 120));
    let q = p.combat.ammo_of[p.item("piercing-shotgun-shell") as usize].unwrap();
    assert_eq!((q.pellets, q.damage), (16, 8000));
}
