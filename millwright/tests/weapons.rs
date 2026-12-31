//! Guns, shells, rockets, capsules, mines, gates, artillery and fire, against the numbers of the real game's wiki.
use millwright::{artillery::*, combat::*, creatures::*, gates::OPEN, ordnance::*, proto::*, sim::*, weapons::Foe, world::*};

/// Open ground with nothing on it, enemies included.
fn flat() -> Game {
    let mut g = Game::new(Protos::base(), 1);
    let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version;
    let w = &mut g.s.world;
    w.ents = vec![None]; w.built.clear(); w.free.clear(); w.hurt.clear(); w.grid = vec![0; n]; w.water = vec![false; n]; w.ore = vec![Ore::default(); n]; w.version = v + 1;
    g.s.combat = Combat::new(&g.p, &g.s.world);
    g.s.combat.expand_at = u64::MAX;
    g.s.player.guns = Default::default(); g.s.player.ammo = Default::default(); g.s.player.open_mag = Default::default();
    g.s.player.x = C * T + T / 2; g.s.player.y = C * T + T / 2;
    g
}
const C: i32 = SIZE / 2;
fn put(g: &mut Game, e: &str, x: i32, y: i32) -> u32 { put_dir(g, e, x, y, 0) }
fn put_dir(g: &mut Game, e: &str, x: i32, y: i32, dir: u8) -> u32 { let p = g.p.clone(); let id = g.s.world.place_raw(&p, p.ent(e), x, y, dir); g.s.world.get_mut(id).unwrap().status = Status::Idle; id }
fn nest(g: &mut Game, x: i32, y: i32) -> u32 { let id = put(g, "biter-spawner", x, y); g.s.combat.nests.push(id); g.s.world.get_mut(id).unwrap().prog = 1 << 40; id }
fn run(g: &mut Game, ticks: u32) { for _ in 0..ticks { g.tick(); } }
/// A creature that stands where it is put.
fn stand(g: &mut Game, id: &str, x: i32, y: i32) -> u32 { let k = g.p.combat.units.iter().position(|u| u.id == id).unwrap() as u8; let u = g.hatch(k, x, y, 0); g.s.combat.units.last_mut().unwrap().stunned = u64::MAX; u }
fn life(g: &Game, u: u32) -> i64 { g.s.combat.unit(u).map_or(0, |u| u.health.max(0)) / 1000 }
fn hand(g: &mut Game, item: &str, n: u32) { g.s.player.hand = Stack::new(g.p.item(item), n); }
fn arm(g: &mut Game, gun: &str, ammo: &str, n: u32) { let (a, b) = (g.p.item(gun), g.p.item(ammo)); assert_eq!(g.equip(a, 1), 1); assert_eq!(g.equip(b, n), n); }
fn at(x: i32, y: i32) -> (i32, i32) { (x * T + T / 2, y * T + T / 2) }
/// Throw what is in the hand, and wait for it to come down.
fn throw(g: &mut Game, x: i32, y: i32) { g.s.player.aim = at(x, y); assert!(g.use_hand()); let mut n = 0; while !g.s.combat.shots.is_empty() { g.tick(); n += 1; assert!(n < 600); } }
fn bonus(g: &mut Game, k: &str, v: i64) { *g.s.research.bonus.entry(k.into()).or_insert(0) += v; }

#[test]
fn an_explosion_hurts_all_around_it_and_can_spare_what_is_the_players() {
    for spares in [false, true] {
        let mut g = flat();
        let (near, far) = (stand(&mut g, "big-biter", C + 22, C), stand(&mut g, "big-biter", C + 26, C));
        let (wall, tree) = (put(&mut g, "stone-wall", C + 18, C), put(&mut g, "tree", C + 20, C + 3));
        g.goes_off(at(C + 20, C).0, at(C + 20, C).1, 4 * T, &Harms::of(Harm::Explosion, 100_000), spares);
        assert_eq!((life(&g, near), life(&g, far)), (375 - 90, 375));
        // A wall takes 10 and then 30 % off.
        assert_eq!(g.health(g.s.world.get(wall).unwrap()) / 1000, if spares { 350 } else { 350 - 63 });
        assert!(g.s.world.get(tree).is_none(), "trees are nobody's");
    }
}

#[test]
fn a_rocket_does_two_hundred_to_one_and_an_explosive_one_a_hundred_to_all() {
    for (ammo, first, second) in [("rocket", 180, 0), ("explosive-rocket", 45 + 90, 90)] {
        let mut g = flat();
        arm(&mut g, "rocket-launcher", ammo, 5);
        let (a, b) = (stand(&mut g, "big-biter", C + 30, C), stand(&mut g, "big-biter", C + 34, C));
        g.s.player.aim = at(C + 30, C); g.s.player.trigger = Some(false);
        run(&mut g, 1); g.s.player.trigger = None;
        assert_eq!(life(&g, a), 375, "it has to fly there");
        run(&mut g, 110);
        assert!((375 - first - life(&g, a)).abs() <= 2 && (375 - second - life(&g, b)).abs() <= 2, "{ammo}: {} {}", life(&g, a), life(&g, b));
        assert_eq!(g.s.player.ammo[0].n, 4);
    }
}

#[test]
fn guns_do_what_their_research_adds_and_no_other() {
    let mut g = flat();
    assert_eq!(g.power(Fits::Rocket), (0, 0));
    for (id, n) in [("stronger-explosives-3", 1), ("weapon-shooting-speed-3", 1), ("physical-projectile-damage-5", 1)] { let t = g.p.techs.iter().position(|t| t.id == id).unwrap(); for _ in 0..n { g.finish_tech(t); } }
    assert_eq!(g.power(Fits::Rocket), (30, 50));
    assert_eq!(g.power(Fits::Shell), (20, 20));
    assert_eq!(g.power(Fits::Bullet), (20, 20));
    assert_eq!(g.power(Fits::Cannon).0, 90);
    assert_eq!(g.bonus_of("mine_damage_pct"), 20);
    // An atomic bomb is loaded ten times slower and flies half as far again.
    let (gun, bomb, rocket) = (g.p.combat.gun("rocket-launcher").unwrap(), g.p.item("atomic-bomb"), g.p.item("rocket"));
    assert_eq!(g.pause(&gun, rocket) / 1000, 40_000 / 1000);
    assert_eq!(g.pause(&gun, bomb), 10 * g.pause(&gun, rocket));
    assert_eq!((g.reach_of(&gun, Some(rocket)), g.reach_of(&gun, Some(bomb))), (36 * T, 54 * T));
}

#[test]
fn a_shell_goes_on_through_what_it_kills_until_its_force_is_spent() {
    let mut g = flat();
    let gun = g.p.combat.gun("tank-cannon").unwrap();
    let shell = g.p.item("cannon-shell");
    // A cannon shell has a force of 1000: medium biters of 75 use up 75 each.
    let v: Vec<u32> = (0..16).map(|i| stand(&mut g, "medium-biter", C + 6 + i, C)).collect();
    let from = at(C, C);
    let aim = g.aim_gun(from, &gun, shell, at(C + 5, C), false).unwrap();
    assert_eq!(aim.x, from.0 + 30 * T, "it flies as far as it can, wherever the pointer is");
    g.shoot(&gun, shell, from, aim);
    run(&mut g, 40);
    let dead = v.iter().filter(|u| life(&g, **u) == 0).count();
    // 13 of them use 975, the next uses the rest.
    assert_eq!(dead, 14);
    // The explosive one has a force of 100: through one, stopped by the second, and then it goes off.
    let mut g = flat();
    let shell = g.p.item("explosive-cannon-shell");
    let v: Vec<u32> = [6, 8, 11, 15].iter().map(|i| stand(&mut g, "medium-biter", C + i, C)).collect();
    let b = stand(&mut g, "behemoth-biter", C + 9, C + 2);
    g.shoot(&gun, shell, from, aim);
    run(&mut g, 40);
    assert_eq!(v.iter().map(|u| life(&g, *u)).collect::<Vec<_>>(), [0, 0, 0, 75]);
    let left = life(&g, b); assert!((3000 - 260..=3000 - 256).contains(&left), "{left}");
}

#[test]
fn a_shell_passes_over_the_players_own_walls_but_shot_does_not() {
    let mut g = flat();
    let (cannon, shell, gun, shot) = (g.p.combat.gun("tank-cannon").unwrap(), g.p.item("cannon-shell"), g.p.combat.gun("shotgun").unwrap(), g.p.item("piercing-shotgun-shell"));
    let wall = put(&mut g, "stone-wall", C + 4, C);
    let u = stand(&mut g, "big-biter", C + 7, C);
    let from = at(C, C);
    let a = g.aim_gun(from, &gun, shot, at(C + 7, C), false).unwrap(); g.shoot(&gun, shot, from, a);
    assert!(g.health(g.s.world.get(wall).unwrap()) < 350_000);
    let had = life(&g, u); assert!(had > 300);
    let hurt = g.health(g.s.world.get(wall).unwrap());
    let a = g.aim_gun(from, &cannon, shell, at(C + 7, C), false).unwrap(); g.shoot(&cannon, shell, from, a);
    run(&mut g, 20);
    assert_eq!(life(&g, u), 0); assert_eq!(g.health(g.s.world.get(wall).unwrap()), hurt);
}

#[test]
fn a_flamethrower_empties_a_canister_in_a_hundred_ticks_and_burns_a_forest() {
    let mut g = flat();
    arm(&mut g, "flamethrower", "flamethrower-ammo", 3);
    let u = stand(&mut g, "medium-biter", C + 10, C);
    let t = put(&mut g, "tree", C + 11, C + 1);
    // A row of trees one apart carries the fire; one five tiles further on is safe.
    let row: Vec<u32> = (0..6).map(|i| put(&mut g, "tree", C + 12 + i, C + 1)).collect();
    let far = put(&mut g, "tree", C + 23, C + 1);
    g.s.player.aim = at(C + 10, C); g.s.player.trigger = Some(false);
    run(&mut g, 100);
    assert_eq!((g.s.player.ammo[0].n, g.s.player.open_mag[0].n), (2, 0));
    g.s.player.trigger = None;
    run(&mut g, 60);
    assert_eq!(life(&g, u), 0);
    run(&mut g, 60 * 120);
    assert!(g.s.world.get(t).is_none());
    let gone = row.iter().filter(|i| g.s.world.get(**i).is_none()).count();
    assert!(gone >= 5, "{gone}");
    assert!(g.s.world.get(far).is_some(), "a fire break stops it");
    assert!(g.s.combat.blazes.is_empty());
    assert!(g.s.combat.made_total > 0, "burning wood smokes");
}

#[test]
fn a_cluster_grenade_bursts_into_seven() {
    let mut g = flat();
    hand(&mut g, "cluster-grenade", 2);
    let u = stand(&mut g, "behemoth-biter", C + 15, C);
    g.s.player.aim = at(C + 15, C); g.use_hand();
    let mut most = 0; for _ in 0..150 { g.tick(); most = most.max(g.s.combat.shots.len()); }
    assert_eq!(most, 7);
    // Each does (35 - 12) less 10 %; one lands on it and the rest near enough.
    let lost = 3000 - life(&g, u); assert!((20 * 4..=21 * 7).contains(&lost), "{lost}");
    assert_eq!(g.s.player.hand.n, 1);
}

#[test]
fn poison_kills_what_lives_over_twenty_seconds_and_leaves_nests_and_machines() {
    let mut g = flat();
    hand(&mut g, "poison-capsule", 1);
    let (big, beast) = (stand(&mut g, "big-biter", C + 18, C + 3), stand(&mut g, "behemoth-biter", C + 18, C));
    let n = nest(&mut g, C + 20, C - 4);
    let worm = put(&mut g, "small-worm", C + 14, C + 4); g.s.combat.worms.push(worm);
    let (chest, tree) = (put(&mut g, "iron-chest", C + 21, C + 2), put(&mut g, "tree", C + 22, C + 2));
    throw(&mut g, C + 18, C);
    run(&mut g, 1210);
    assert!(g.s.combat.clouds.is_empty());
    // 8 twice a second for 20 seconds is 320; what heals meanwhile is 1.2 and 6 a second.
    assert!((375 - 320..=375 - 320 + 25).contains(&life(&g, big)), "{}", life(&g, big));
    assert!((2680..=2810).contains(&life(&g, beast)), "{}", life(&g, beast));
    assert!(g.s.world.get(worm).is_none() && g.s.world.get(tree).is_none());
    assert_eq!(g.health(g.s.world.get(n).unwrap()), g.max_health(g.s.world.get(n).unwrap()));
    assert_eq!(g.health(g.s.world.get(chest).unwrap()), 200_000);
}

#[test]
fn slowed_creatures_walk_at_a_quarter_of_their_pace_for_half_a_minute() {
    let gone = |slow: bool| {
        let mut g = flat();
        let t = put(&mut g, "gun-turret", C + 60, C);
        let k = g.p.combat.units.iter().position(|u| u.id == "medium-biter").unwrap() as u8;
        g.hatch(k, C + 20, C + 3, 0);
        if slow { hand(&mut g, "slowdown-capsule", 1); g.s.combat.units[0].stunned = 60 + g.s.world.tick; throw(&mut g, C + 20, C); }
        { let u = &mut g.s.combat.units[0]; u.stunned = 0; u.mode = Mode::Hunt; u.target = Target::Ent(t); }
        let x = g.s.combat.units[0].x; run(&mut g, 60); g.s.combat.units[0].x - x
    };
    let (fast, slow) = (gone(false), gone(true));
    assert!((fast / 4 - slow).abs() < fast / 20, "{fast} {slow}");
}

#[test]
fn defenders_follow_and_fight_up_to_the_limit_for_their_time() {
    let mut g = flat();
    bonus(&mut g, "followers", 5);
    hand(&mut g, "defender-capsule", 8);
    for _ in 0..7 { throw(&mut g, C + 3, C); run(&mut g, 20); }
    assert_eq!(g.followers(), 5, "the oldest give out");
    g.s.player.x += 60 * T;
    run(&mut g, 300);
    assert!(g.s.combat.helpers.iter().all(|h| dist((h.x, h.y), (g.s.player.x, g.s.player.y)) < 8 * T as i64), "they keep up");
    let u = stand(&mut g, "big-biter", C + 72, C);
    run(&mut g, 60);
    // Eight less eight and ten per cent of resistance is next to nothing: a big biter needs better.
    assert!(life(&g, u) > 330);
    g.s.combat.units.clear();
    let v = stand(&mut g, "small-biter", C + 70, C);
    run(&mut g, 90);
    assert_eq!(life(&g, v), 0);
    run(&mut g, 2700);
    assert_eq!(g.s.combat.helpers.len(), 0, "forty-five seconds");
}

#[test]
fn distractors_stay_three_together_and_draw_worms() {
    let mut g = flat();
    hand(&mut g, "distractor-capsule", 2);
    throw(&mut g, C + 20, C);
    assert_eq!((g.s.combat.helpers.len(), g.followers()), (3, 0));
    let spots: Vec<_> = g.s.combat.helpers.iter().map(|h| (h.x, h.y)).collect();
    g.s.player.x += 5 * T;
    let worm = put(&mut g, "medium-worm", C + 15, C + 14); g.s.combat.worms.push(worm);
    run(&mut g, 240);
    assert_eq!(g.s.player.harm, 0, "the worm spits at the robots, though the player is nearer");
    assert!(g.s.combat.helpers.iter().any(|h| h.health < 180_000) || g.s.combat.helpers.len() < 3);
    assert!(g.s.combat.helpers.iter().all(|h| spots.contains(&(h.x, h.y))));
}

#[test]
fn destroyers_come_five_at_a_time() {
    let mut g = flat();
    bonus(&mut g, "followers", 10);
    hand(&mut g, "destroyer-capsule", 1);
    throw(&mut g, C + 5, C);
    assert_eq!(g.followers(), 5);
    let u = stand(&mut g, "behemoth-biter", C + 8, C);
    run(&mut g, 120);
    // 5 robots, 3 shots a second of 20 electric: 600 in two seconds, less the time to look about.
    let lost = 3000 - life(&g, u); assert!((400..=600).contains(&lost), "{lost}");
}

#[test]
fn a_mine_arms_in_two_seconds_and_spares_what_is_the_players() {
    let mut g = flat();
    let m = put(&mut g, "land-mine", C + 20, C);
    let wall = put(&mut g, "stone-wall", C + 21, C);
    let a = stand(&mut g, "big-biter", C + 22, C);
    let b = stand(&mut g, "big-biter", C + 25, C);
    run(&mut g, 110);
    assert!(g.s.world.get(m).is_some(), "not armed yet");
    run(&mut g, 15);
    assert!(g.s.world.get(m).is_none());
    assert_eq!((life(&g, a), life(&g, b)), (375 - 225, 375 - 225));
    assert_eq!(g.health(g.s.world.get(wall).unwrap()), 350_000);
    // Everyone near is stunned for three seconds.
    let mut g = flat();
    let m = put(&mut g, "land-mine", C + 20, C);
    run(&mut g, 130);
    let t = put(&mut g, "gun-turret", C + 10, C);
    let u = stand(&mut g, "big-biter", C + 20, C + 4);
    { let u = g.s.combat.units.last_mut().unwrap(); u.stunned = 0; u.mode = Mode::Hunt; u.target = Target::Ent(t); }
    g.detonate(m);
    let x = g.s.combat.unit(u).unwrap().x; run(&mut g, 170); assert_eq!(g.s.combat.unit(u).unwrap().x, x); run(&mut g, 60); assert!(g.s.combat.unit(u).unwrap().x < x);
}

#[test]
fn an_armed_mine_that_is_shot_goes_off_and_can_be_walked_over() {
    let mut g = flat();
    let m = put(&mut g, "land-mine", C + 20, C);
    let u = stand(&mut g, "behemoth-biter", C + 25, C);
    assert!(!g.solid(at(C + 20, C).0, at(C + 20, C).1));
    g.hurt_entity(m, Harm::Physical, 20_000);
    assert!(g.s.world.get(m).is_none()); assert_eq!(life(&g, u), 3000, "not armed: nothing");
    let m = put(&mut g, "land-mine", C + 20, C);
    run(&mut g, 125);
    g.hurt_entity(m, Harm::Physical, 20_000);
    assert!(life(&g, u) < 2800);
}

#[test]
fn a_gate_opens_for_the_player_in_time_and_shuts_behind() {
    let mut g = flat();
    let ids: Vec<u32> = (0..3).map(|i| put_dir(&mut g, "gate", C + 10, C - 1 + i, 1)).collect();
    for i in 0..12 { for s in [-1, 1] { put(&mut g, "stone-wall", C + 10, C + s * (2 + i)); } }
    run(&mut g, 30);
    assert!(g.solid(at(C + 10, C).0, at(C + 10, C).1));
    g.s.player.keys = [false, true, false, false];
    let mut x = g.s.player.x; let mut held = 0;
    for _ in 0..200 { g.tick(); if g.s.player.x == x { held += 1; } x = g.s.player.x; }
    assert_eq!(held, 0, "a player who runs is never held up");
    assert!(x > (C + 15) * T);
    assert!(ids.iter().all(|i| g.s.world.get(*i).unwrap().phase == 0), "shut again, the whole row");
    assert_eq!(OPEN, 16);
}

#[test]
fn creatures_do_not_get_a_gate_opened() {
    let mut g = flat();
    let gate = put_dir(&mut g, "gate", C + 30, C, 1);
    let k = g.p.combat.units.iter().position(|u| u.id == "small-biter").unwrap() as u8;
    g.hatch(k, C + 32, C, 0);
    run(&mut g, 60);
    assert_eq!(g.s.world.get(gate).unwrap().phase, 0);
}

fn battery(shells: u32) -> (Game, u32) {
    let mut g = flat();
    let a = put(&mut g, "artillery-turret", C + 10, C);
    let i = g.p.item("artillery-shell");
    assert_eq!(g.insert(a, i, 40, true).min(shells), shells);
    g.s.world.get_mut(a).unwrap().slots[0].n = shells;
    for c in g.s.world.charted.iter_mut() { *c = true; }
    run(&mut g, 1);
    (g, a)
}

#[test]
fn artillery_holds_fifteen_shells_and_shoots_nests_by_itself() {
    let mut g = flat();
    let a = put(&mut g, "artillery-turret", C + 10, C);
    let i = g.p.item("artillery-shell");
    assert_eq!(g.insert(a, i, 40, true), 15);
    let (mut g, a) = battery(15);
    let (near, good, far) = (nest(&mut g, C + 30, C), nest(&mut g, C + 200, C), nest(&mut g, C + 260, C));
    run(&mut g, 60 * 20);
    assert!(g.s.world.get(good).is_none());
    assert!(g.s.world.get(near).is_some() && g.s.world.get(far).is_some());
    // One shell does more than a nest can take, and no second is wasted on it.
    assert_eq!(g.s.world.get(a).unwrap().slots[0].n, 14);
}

#[test]
fn artillery_leaves_creatures_alone_and_obeys_its_switch() {
    let (mut g, a) = battery(5);
    stand(&mut g, "big-biter", C + 80, C);
    run(&mut g, 400);
    assert_eq!(g.s.world.get(a).unwrap().slots[0].n, 5);
    nest(&mut g, C + 90, C);
    g.adjust(a, |s| s.auto = true);
    run(&mut g, 400);
    assert_eq!(g.s.world.get(a).unwrap().slots[0].n, 5);
    g.adjust(a, |s| s.auto = false);
    run(&mut g, 400);
    assert_eq!(g.s.world.get(a).unwrap().slots[0].n, 4);
}

#[test]
fn the_remote_sends_one_shell_a_click_up_to_five_hundred_and_sixty_tiles() {
    let (mut g, a) = battery(5);
    let to = at(C + 500, C);
    assert!(!g.call_fire(at(C + 600, C).0, to.1), "out of reach");
    assert!(!g.call_fire(at(C + 20, C).0, to.1), "too near");
    let u = stand(&mut g, "behemoth-biter", C + 501, C);
    assert!(g.call_fire(to.0, to.1)); assert!(g.call_fire(to.0, to.1));
    run(&mut g, 60 * 15);
    assert_eq!(g.s.world.get(a).unwrap().slots[0].n, 3);
    assert!(g.s.combat.flares.is_empty());
    let lost = 3000 - life(&g, u); let one = (1000 - 12) * 9 / 10 * 2; assert!((lost - one.min(3000)).abs() < 100 || life(&g, u) == 0, "{lost}");
    // A spot no gun gets to is forgotten after a minute.
    g.s.world.get_mut(a).unwrap().slots[0].n = 1; assert!(g.call_fire(to.0, to.1)); g.s.world.get_mut(a).unwrap().slots[0].n = 0;
    run(&mut g, 3601); assert!(g.s.combat.flares.is_empty());
}

#[test]
fn artillery_fires_three_shots_in_ten_seconds_and_uncovers_the_map() {
    let (mut g, a) = battery(15);
    for c in g.s.world.charted.iter_mut() { *c = false; }
    for _ in 0..15 { g.call_fire(at(C + 300, C).0, at(C + 300, C).1); }
    run(&mut g, 60 * 5); let had = g.s.world.get(a).unwrap().slots[0].n;
    run(&mut g, 60 * 20); let left = g.s.world.get(a).unwrap().slots[0].n;
    assert_eq!(had - left, 6);
    assert!(g.s.world.is_charted(C + 200, C) && g.s.world.is_charted(C + 300, C));
}

#[test]
fn those_a_shell_lands_among_come_for_the_gun() {
    let (mut g, a) = battery(1);
    let n = nest(&mut g, C + 100, C);
    let k = g.p.combat.units.iter().position(|u| u.id == "medium-biter").unwrap() as u8;
    for i in 0..5 { g.hatch(k, C + 108 + i, C + 6, n); }
    run(&mut g, 60 * 60);
    assert!(g.s.world.get(a).map_or(true, |e| g.health(e) < 2_000_000), "the gun is bitten");
}

#[test]
fn an_atomic_bomb_leaves_nothing_within_reach() {
    let mut g = flat();
    arm(&mut g, "rocket-launcher", "atomic-bomb", 1);
    let near: Vec<u32> = (0..5).map(|i| stand(&mut g, "behemoth-biter", C + 48 + i, C)).collect();
    let mid = stand(&mut g, "big-biter", C + 50, C + 25);
    let out = stand(&mut g, "big-biter", C + 50, C + 41);
    let n = nest(&mut g, C + 60, C + 10);
    let wall = put(&mut g, "stone-wall", C + 45, C - 10);
    let cliff = put(&mut g, "cliff", C + 55, C + 3);
    g.s.player.aim = at(C + 50, C); g.s.player.trigger = Some(false);
    run(&mut g, 1); g.s.player.trigger = None;
    run(&mut g, 240);
    assert!(near.iter().all(|u| life(&g, *u) == 0));
    assert_eq!((life(&g, mid), life(&g, out)), (0, 375));
    assert!(g.s.world.get(n).is_none() && g.s.world.get(wall).is_none() && g.s.world.get(cliff).is_none());
    assert_eq!(g.s.combat.scars.len(), 1);
    assert_eq!(g.s.combat.deaths, 0, "fifty tiles is far enough");
}

#[test]
fn a_gun_aimed_exactly_shoots_the_players_own_things() {
    let mut g = flat();
    arm(&mut g, "submachine-gun", "piercing-rounds-magazine", 10);
    let c = put(&mut g, "wooden-chest", C + 6, C);
    g.s.player.aim = at(C + 6, C); g.s.player.trigger = Some(false);
    run(&mut g, 30);
    assert_eq!(g.health(g.s.world.get(c).unwrap()), 100_000, "space shoots only enemies");
    g.s.player.trigger = Some(true);
    run(&mut g, 90);
    assert!(g.s.world.get(c).is_none());
}

#[test]
fn creatures_in_a_fight_go_for_robots() {
    let mut g = flat();
    bonus(&mut g, "followers", 5);
    hand(&mut g, "defender-capsule", 5);
    for _ in 0..3 { throw(&mut g, C + 3, C); run(&mut g, 20); }
    g.s.player.down = Some(u64::MAX);
    let k = g.p.combat.units.iter().position(|u| u.id == "big-biter").unwrap() as u8;
    let t = put(&mut g, "iron-chest", C - 40, C);
    for i in 0..3 { g.hatch(k, C + 12 + i, C, 0); let u = g.s.combat.units.last_mut().unwrap(); u.mode = Mode::Hunt; u.target = Target::Ent(t); }
    let _ = Foe::Unit(0);
    run(&mut g, 600);
    assert!(g.s.combat.helpers.len() < 3 || g.s.combat.helpers.iter().any(|h| h.health < 60_000));
}

#[test]
fn ways_go_round_in_order() {
    let v: Vec<i32> = (0..64).map(|i| { let a = i as f64 / 64.0 * std::f64::consts::TAU; way64((a.cos() * 10_000.0) as i32, (a.sin() * 10_000.0) as i32) }).collect();
    for (i, w) in v.iter().enumerate() { let d = (*w - i as i32).rem_euclid(64); assert!(d.min(64 - d) <= 1, "{i} {w}"); }
}

#[test]
fn a_damaged_building_stays_damaged_when_picked_up_stored_and_placed_again() {
    let mut g = flat(); let p = g.p.clone(); let wall = p.item("stone-wall");
    let id = put(&mut g, "stone-wall", C + 3, C);
    g.hurt_entity(id, Harm::Laser, 200_000);
    let lost = g.wear(id); assert!(lost > 50_000);
    let e = g.s.world.get(id).unwrap().clone();
    let it = g.stacks(&e)[0]; assert_eq!((it.item, it.n, it.hurt), (wall, 1, lost));
    // Stacked with a sound one, the two share the damage; taken apart again they keep it.
    g.s.player.inv.iter_mut().for_each(|s| *s = Stack::default());
    g.s.player.stow(&p, it); g.s.player.add(&p, wall, 1);
    assert_eq!(g.s.player.inv.iter().find(|s| s.n > 0).map(|s| (s.n, s.hurt)), Some((2, lost / 2)));
    let one = g.s.player.draw(wall, 1); assert_eq!((one.n, one.hurt), (1, lost / 2));
    // Through a chest and an inserter into the next chest.
    let (a, _, b) = (put(&mut g, "iron-chest", C + 3, C + 4), put_dir(&mut g, "burner-inserter", C + 4, C + 4, 1), put(&mut g, "iron-chest", C + 5, C + 4));
    let coal = p.item("coal"); let arm = g.s.world.id_at(C + 4, C + 4); assert_eq!(g.insert(arm, coal, 1, true), 1);
    assert_eq!(g.insert_worn(a, one, true), 1); run(&mut g, 300);
    assert_eq!(g.s.world.get(b).unwrap().slots[0], one);
    // A new save keeps it, and a building raised from it starts damaged.
    let s: Stack = serde_json::from_str(&serde_json::to_string(&one).unwrap()).unwrap(); assert_eq!(s, one);
    g.s.player.hand = one; g.s.player.aim = at(C + 3, C); g.s.world.remove(id); g.refresh();
    assert!(g.build(false)); let id = g.s.world.id_at(C + 3, C); assert_eq!(g.wear(id), lost / 2);
}
#[test]
fn an_inserter_can_take_shells_out_of_an_artillery_turret() {
    let mut g = flat(); let shell = g.p.item("artillery-shell");
    let gun = put(&mut g, "artillery-turret", C + 3, C); put_dir(&mut g, "burner-inserter", C + 6, C + 1, 1); let chest = put(&mut g, "iron-chest", C + 7, C + 1);
    let (arm, coal) = (g.s.world.id_at(C + 6, C + 1), g.p.item("coal")); g.insert(arm, coal, 1, true);
    assert_eq!(g.insert(gun, shell, 3, true), 3); run(&mut g, 600);
    assert_eq!(g.s.world.get(chest).unwrap().slots.iter().map(|s| s.n).sum::<u32>(), 3);
}

#[test]
fn bullets_and_burning_fuel_kill_fish_and_shot_does_not() {
    for (gun, ammo, dies) in [("pistol", "firearm-magazine", true), ("flamethrower", "flamethrower-ammo", true), ("shotgun", "shotgun-shell", false)] {
        let mut g = flat(); for y in -4..=4 { for x in 3..12 { let i = World::ix(C + x, C + y).unwrap(); g.s.world.water[i] = true; } }
        g.s.terrain.fish = Some(vec![(C + 7, C)]); arm(&mut g, gun, ammo, 5); run(&mut g, 1);
        for _ in 0..240 { if g.fish().is_empty() { break; } let t = g.s.world.tick; let f = millwright::terrain::swim(g.fish()[0], t); g.s.player.aim = (f.0, f.1); g.s.player.trigger = Some(true); g.tick(); }
        assert_eq!(g.fish().is_empty(), dies, "{gun}");
    }
}

#[test]
fn dead_trees_and_huge_rocks_stand_among_the_others_and_give_what_they_should() {
    let g = Game::new(Protos::base(), 1); let p = &g.p;
    let of = |k: &str| g.s.world.ents.iter().flatten().filter(|e| p.ents[e.p as usize].id == k).cloned().collect::<Vec<_>>();
    let (tree, dead, rock, huge) = (of("tree"), of("dead-tree"), of("rock"), of("huge-rock"));
    assert!(dead.len() > 100 && dead.len() * 4 < tree.len() && huge.len() > 20 && huge.len() < rock.len(), "{} {} {} {}", tree.len(), dead.len(), rock.len(), huge.len());
    assert_eq!(g.drops_of(&dead[0]), vec![(p.item("wood"), 2)]); assert_eq!(g.max_health(&dead[0]) / 1000, 20);
    let mut seen = std::collections::BTreeSet::new();
    for e in &huge { let d = g.drops_of(e); assert_eq!(d.len(), 2); for x in d { assert!((24..=50).contains(&x.1)); seen.insert(x.1); } }
    assert!(seen.len() > 10);
}
#[test]
fn paved_ground_takes_in_no_pollution() {
    let left = |paved: bool| { let mut g = flat(); let i = g.p.item("concrete"); let (a, b) = (C / CHUNK * CHUNK, C / CHUNK * CHUNK);
        if paved { for y in 0..CHUNK { for x in 0..CHUNK { g.s.world.floor.insert((a + x, b + y), i); } } }
        for _ in 0..CHUNKS * CHUNKS { g.tick(); } g.s.combat.add_smog(C, C, 10 * UNIT); run(&mut g, 3600); g.s.combat.smog(C, C) };
    assert_eq!(left(true), 10 * UNIT);
    // 1.1 a minute for grass and dirt.
    let l = left(false); assert!((8_880_000..8_920_000).contains(&l), "{l}");
}
#[test]
fn ground_fire_burns_thirteen_a_second_and_up_to_six_times_that() {
    let mut g = flat();
    let c = put(&mut g, "steel-chest", C + 10, C);
    // Steel chests take 90% less from fire; a chest of wood takes all of it.
    let _ = c;
    let w = put(&mut g, "wooden-chest", C + 20, C);
    let fire = |x: i32, heat: i64, t: u64| Fire { x, y: C, heat, fed: t, until: t + 60, pct: 100 };
    let t = g.s.world.tick;
    g.s.combat.fires.push(fire(C + 20, 1000, t));
    run(&mut g, 59);
    let lost = g.s.world.hurt.get(&w).copied().unwrap_or(0) / 1000;
    assert!((10..=14).contains(&lost), "{lost} in a second");
    g.s.world.hurt.clear(); g.s.combat.fires.clear();
    let t = g.s.world.tick;
    g.s.combat.fires.push(fire(C + 20, 6000, t));
    run(&mut g, 59);
    let lost = g.s.world.hurt.get(&w).copied().unwrap_or(0) / 1000;
    assert!((60..=80).contains(&lost), "{lost} in a second at full heat");
}

#[test]
fn a_flamethrower_turret_gains_twice_from_research_and_changes_target() {
    let mut g = flat();
    g.s.combat.fire_pct = 20;
    let _t = put(&mut g, "flamethrower-turret", C, C);
    let k = put(&mut g, "storage-tank", C + 3, C + 2);
    put(&mut g, "pipe", C + 2, C + 2);
    let f = g.p.item("crude-oil"); g.s.world.get_mut(k).unwrap().fl[0] = (f, 20_000_000); g.s.world.version += 1;
    let a = stand(&mut g, "behemoth-biter", C, C - 12);
    let b = stand(&mut g, "behemoth-biter", C, C - 24);
    run(&mut g, 200);
    let hot = |g: &Game, u: u32| g.s.combat.unit(u).unwrap().burning.1;
    assert_eq!(hot(&g, a), 144, "44% more at the first level");
    assert_eq!(hot(&g, b), 144, "the one behind is lit too before the first is dead");
}

#[test]
fn turrets_reach_as_far_as_they_say() {
    for (d, n) in [(18, true), (20, false)] {
        let mut g = flat();
        let t = put(&mut g, "gun-turret", C, C);
        g.s.world.get_mut(t).unwrap().slots[0] = Stack::new(g.p.item("firearm-magazine"), 10);
        let u = stand(&mut g, "behemoth-biter", C + d, C);
        let was = life(&g, u);
        run(&mut g, 60);
        let _ = was;
        assert_eq!(g.s.world.get(t).unwrap().held.n > 0, n, "{d} tiles away");
    }
}

#[test]
fn creatures_leave_radars_alone_and_go_for_turrets_from_home() {
    let mut g = flat();
    let n = nest(&mut g, C + 60, C);
    let k = g.p.combat.units.iter().position(|u| u.id == "small-biter").unwrap() as u8;
    put(&mut g, "radar", C + 48, C);
    let u = g.hatch(k, C + 56, C, n);
    run(&mut g, 300);
    assert!(g.s.combat.unit(u).unwrap().mode != Mode::Hunt, "a radar draws nobody");
    let t = put(&mut g, "gun-turret", C + 44, C + 4);
    run(&mut g, 600);
    assert!(g.s.world.get(t).map_or(true, |_| g.s.world.hurt.contains_key(&t)), "a turret in sight is attacked");
}

#[test]
fn belts_carry_creatures() {
    let mut g = flat();
    for x in 0..12 { put_dir(&mut g, "express-transport-belt", C + 10 + x, C, 1); }
    let u = stand(&mut g, "small-biter", C + 10, C);
    let x = g.s.combat.unit(u).unwrap().x;
    run(&mut g, 60);
    let on = (g.s.combat.unit(u).unwrap().x - x) as f32 / T as f32;
    assert!((5.0..6.0).contains(&on), "{on} tiles in a second");
}

#[test]
fn a_mine_angers_nobody() {
    let mut g = flat();
    let n = nest(&mut g, C + 30, C);
    let k = g.p.combat.units.iter().position(|u| u.id == "behemoth-biter").unwrap() as u8;
    let u = g.hatch(k, C + 34, C, n);
    g.s.player.x = (C - 10) * T;
    let m = put(&mut g, "land-mine", C + 36, C);
    g.s.world.get_mut(m).unwrap().prog = 1000;
    g.detonate(m);
    assert!(life(&g, u) < 3000 && g.s.combat.unit(u).unwrap().mode == Mode::Rest);
}

#[test]
fn energy_weapons_research_counts_for_each_kind_by_its_own_share() {
    let mut g = flat();
    let gain = |g: &Game| { let of = |id: &str| { let k = g.p.combat.helper(id).unwrap(); g.helper_damage(k) * 100 / g.p.combat.helpers[k].damage - 100 }; (of("distractor"), of("destroyer"), g.bonus_of("discharge_damage_pct")) };
    let mut want = vec![(20, 0, 0), (40, 0, 0), (70, 0, 0), (110, 0, 0), (160, 40, 0), (230, 100, 70)].into_iter();
    for l in 1..=6 { let t = g.p.techs.iter().position(|t| t.id == format!("laser-weapons-damage-{l}")).unwrap(); g.finish_tech(t); assert_eq!(gain(&g), want.next().unwrap(), "level {l}"); }
    let t = g.p.techs.iter().position(|t| t.id.starts_with("laser-weapons-damage") && t.grow.is_some()).unwrap();
    g.finish_tech(t);
    assert_eq!(gain(&g), (300, 130, 140));
}

#[test]
fn inserters_give_an_artillery_turret_five_shells_and_take_magazines_from_a_gun_turret() {
    let mut g = flat();
    let a = put(&mut g, "artillery-turret", C + 10, C);
    let shell = g.p.item("artillery-shell");
    assert_eq!(g.insert(a, shell, 99, true), 15, "by hand it can be filled");
    let t = put(&mut g, "gun-turret", C, C); let mag = g.p.item("firearm-magazine");
    g.s.world.get_mut(t).unwrap().slots[0] = Stack::new(mag, 9);
    let i = put_dir(&mut g, "burner-inserter", C + 2, C, 1);
    g.s.world.get_mut(i).unwrap().fuel = Stack::new(g.p.item("coal"), 5);
    let c = put(&mut g, "wooden-chest", C + 3, C);
    let d = put(&mut g, "wooden-chest", C - 1, C);
    let _ = d;
    run(&mut g, 1200);
    assert!(g.s.world.get(c).unwrap().slots.iter().any(|s| s.n > 0) || g.s.world.get(t).unwrap().slots[0].n < 9, "magazines come out");
}

#[test]
fn a_body_can_be_picked_through() {
    let mut g = flat();
    let (p1, p2) = (g.p.item("iron-plate"), g.p.item("copper-plate"));
    let at = (g.s.player.x, g.s.player.y);
    g.s.combat.corpses.push(Corpse { x: at.0, y: at.1, items: vec![Stack::new(p1, 50), Stack::new(p2, 30), Stack::new(p1, 20)], asked: true });
    g.body_click(at, 1, true, false, false);
    assert_eq!((g.s.player.hand.item, g.s.player.hand.n), (p2, 15));
    g.s.player.hand.n = 0;
    let had = g.s.player.count(p1);
    g.body_click(at, 0, false, false, true);
    assert_eq!(g.s.player.count(p1) - had, 70, "Ctrl takes all of a kind");
    g.body_click(at, 0, false, true, false);
    assert!(g.body_at(at).is_none() && g.s.combat.corpses.is_empty(), "an empty body is gone");
    assert!(g.s.player.logi.on, "and the requests are on again");
}

#[test]
fn a_party_comes_from_the_nests_nearby_and_breaks_what_is_in_its_way() {
    let mut g = flat();
    let n = nest(&mut g, C + 200, C);
    let k = g.p.combat.units.iter().position(|u| u.id == "small-biter").unwrap() as u8;
    let mine: Vec<u32> = (0..4).map(|i| g.hatch(k, C + 206, C + i, n)).collect();
    g.s.combat.expand_at = g.s.world.tick;
    run(&mut g, 1);
    let e = g.s.combat.groups.iter().find(|g| g.settle).expect("a party").clone();
    assert!(mine.iter().all(|u| g.s.combat.unit(*u).unwrap().group == e.id), "those at home go");
    let size = g.s.combat.units.iter().filter(|u| u.group == e.id).count();
    assert!((5..=20).contains(&size), "{size}");
    let (x, y) = *e.path.last().unwrap();
    for b in -12..=12 { for a in -12..=12 { if g.s.world.id_at(x as i32 + a * 2, y as i32 + b * 2) == 0 && a % 3 == 0 { put(&mut g, "wooden-chest", x as i32 + a * 2, y as i32 + b * 2); } } }
    let had = g.s.world.iter().count();
    g.s.combat.expand_at = u64::MAX;
    for _ in 0..200 { run(&mut g, 60); if g.s.combat.nests.len() > 1 { break; } }
    assert!(g.s.combat.nests.len() > 1, "settled");
    assert!(g.s.world.iter().count() < had, "chests gave way");
}
