//! Plans opened like buildings, turns undone, runs of underground pieces, swaps in place, refunds and the layers of the map.
mod common;
use common::*;
use millwright::{plans::*, session::*, standin::*, ui::*, world::*};

fn plan(s: &mut Session, id: &str, x: i32, y: i32) { let (tx, ty) = s.g.s.player.tile(); let g = Ghost { p: s.g.p.ent(id), x: tx + x, y: ty + y, dir: 0, entrance: true, set: Settings::default(), mods: vec![], flip: false, ties: vec![], strung: false }; assert!(s.g.place_ghost(g, 0)); s.g.s.player.tool = Tool::None; }

#[test]
fn a_plan_opens_like_the_machine_it_stands_for() {
    let mut s = field();
    plan(&mut s, "assembling-machine-2", 3, 3);
    click(&mut s, &[], "left", 4, 4);
    assert!(s.ui.on_ghost()); show(&mut s, "ghost-recipes");
    let gear = s.g.p.recipe_for(s.g.p.item("iron-gear-wheel")).unwrap();
    s.ui.tab = 2; press(&mut s, |a| a == Act::Pick(gear), false);
    assert_eq!(ghost(&s, 4, 4).unwrap().set.recipe, Some(gear as u16));
    give(&mut s.g, "speed-module", 2); hold(&mut s, "speed-module");
    press(&mut s, |a| a == Act::Ent(SlotRef::Mod(0)), false);
    show(&mut s, "ghost-set");
    let m = s.g.p.item("speed-module");
    assert_eq!((ghost(&s, 4, 4).unwrap().mods, s.g.s.player.hand.n), (vec![m], 2), "a plan takes nothing out of the hand");
    key(&mut s, "e"); key(&mut s, "q");
    // Built by hand it is what was set.
    hold(&mut s, "assembling-machine-2"); click(&mut s, &[], "left", 4, 4);
    assert_eq!((name(&s, 4, 4).as_str(), at(&s, 4, 4).unwrap().recipe), ("assembling-machine-2", Some(gear as u16)));
    assert!(!s.ui.on_ghost());
}
#[test]
fn a_planned_chest_keeps_its_requests_and_closes_when_its_plan_goes() {
    let mut s = field();
    plan(&mut s, "requester-chest", 3, 3);
    click(&mut s, &[], "left", 3, 3);
    press(&mut s, |a| a == Act::Ask(0, 0), false);
    let gear = s.g.p.item("iron-gear-wheel"); choose(&mut s, gear);
    assert_eq!(ghost(&s, 3, 3).unwrap().set.setup.wanted()[0].item, gear); show(&mut s, "ghost-chest");
    let (tx, ty) = s.g.s.player.tile(); s.g.unplan(tx + 3, ty + 3); s.run(2);
    assert!(s.ui.open == Open::None && s.g.s.world.standin.is_none());
}
#[test]
fn turning_can_be_undone() {
    let mut s = field();
    put(&mut s, "inserter", 3, 3, 0);
    let (x, y) = px(&s, 3, 3); s.event(&Event::Move { x, y, ticks: 1 });
    key(&mut s, "r"); assert_eq!(at(&s, 3, 3).unwrap().dir, 1);
    key(&mut s, "shift+r"); key(&mut s, "shift+r"); assert_eq!(at(&s, 3, 3).unwrap().dir, 3);
    key(&mut s, "ctrl+z"); key(&mut s, "ctrl+z"); assert_eq!(at(&s, 3, 3).unwrap().dir, 1);
    key(&mut s, "ctrl+z"); assert_eq!(at(&s, 3, 3).unwrap().dir, 0);
    key(&mut s, "ctrl+y"); assert_eq!(at(&s, 3, 3).unwrap().dir, 1);
}
#[test]
fn dragging_underground_pieces_spaces_them_as_far_as_they_reach() {
    let mut s = field();
    give(&mut s.g, "pipe-to-ground", 50);
    hold(&mut s, "underground-belt"); s.g.s.player.hand_dir = 1;
    drag(&mut s, &[], "left", &[(-6, 2), (0, 2), (5, 2)]);
    let u = |s: &Session, y: i32| (-9..10).filter(|x| !name(s, *x, y).is_empty()).collect::<Vec<_>>();
    assert_eq!(u(&s, 2), vec![-6, -1, 0, 5]);
    assert!(at(&s, -6, 2).unwrap().pair != 0 && at(&s, 0, 2).unwrap().pair != 0);
    key(&mut s, "q"); hold(&mut s, "pipe-to-ground"); s.g.s.player.hand_dir = 3;
    drag(&mut s, &[], "left", &[(-9, -2), (0, -2), (3, -2)]);
    show(&mut s, "under");
    let v = u(&s, -2); assert_eq!((v.len(), v[1] - v[0], v[2] - v[1]), (3, 10, 1));
    assert!(at(&s, -9, -2).unwrap().pair != 0);
}
#[test]
fn gates_go_over_walls_and_pipes_below_ground_over_pipes() {
    let mut s = field();
    give(&mut s.g, "gate", 5); give(&mut s.g, "pipe-to-ground", 5); give(&mut s.g, "pipe", 5); give(&mut s.g, "stone-wall", 5);
    put(&mut s, "stone-wall", 3, 3, 0); put(&mut s, "pipe", 5, 3, 0);
    hold(&mut s, "gate"); click(&mut s, &[], "left", 3, 3); assert_eq!(name(&s, 3, 3), "gate");
    key(&mut s, "q"); hold(&mut s, "stone-wall"); click(&mut s, &[], "left", 3, 3); assert_eq!(name(&s, 3, 3), "stone-wall");
    key(&mut s, "q"); hold(&mut s, "pipe-to-ground"); click(&mut s, &[], "left", 5, 3); assert_eq!(name(&s, 5, 3), "pipe-to-ground");
    key(&mut s, "q"); hold(&mut s, "pipe"); click(&mut s, &[], "left", 5, 3); assert_eq!(name(&s, 5, 3), "pipe");
}
#[test]
fn a_cancelled_craft_gives_back_what_was_made_on_the_way() {
    let mut s = field();
    s.g.s.player.inv.iter_mut().for_each(|k| *k = Stack::default());
    give(&mut s.g, "iron-plate", 9); give(&mut s.g, "copper-plate", 3);
    let r = s.g.p.recipe_for(s.g.p.item("inserter")).unwrap(); let (circuit, plate, gear) = (s.g.p.item("electronic-circuit"), s.g.p.item("iron-plate"), s.g.p.item("iron-gear-wheel"));
    assert_eq!(s.g.craft(r, 1), 1);
    let t = s.g.job_ticks(&s.g.s.player.jobs[0]) as u32;
    s.run(t - 5); s.g.cancel_job(0);
    let have = |i| s.g.s.player.count(i);
    assert_eq!((have(circuit), have(gear), s.g.s.player.count(plate)), (1, 1, 9 - 1 - 2));
}
#[test]
fn the_map_shows_the_layers_asked_for() {
    let mut s = field();
    for x in 0..5 { put(&mut s, "medium-electric-pole", 8 * x, 5, 0); } put(&mut s, "gun-turret", 4, 12, 0); let a = put(&mut s, "assembling-machine-2", 8, 9, 0);
    let gear = s.g.p.recipe_for(s.g.p.item("iron-gear-wheel")).unwrap(); s.g.set_recipe(a, Some(gear));
    key(&mut s, "m"); for _ in 0..5 { s.event(&Event::Scroll { up: true }); } show(&mut s, "layers");
    let before = s.frame().to_vec();
    press(&mut s, |a| a == Act::Layer(POWER), false); s.event(&Event::Move { x: 5, y: 400, ticks: 0 });
    assert!(s.frame() != before && s.ui.layer(POWER));
}
#[test]
fn over_ore_q_takes_a_plan_of_the_best_drill_known() {
    let mut s = field();
    let (tx, ty) = s.g.s.player.tile(); let i = World::ix(tx + 3, ty + 3).unwrap(); s.g.s.world.ore[i] = Ore { item: s.g.p.item("iron-ore"), n: 500 };
    let d = s.g.p.item("electric-mining-drill"); let n = s.g.s.player.count(d); s.g.s.player.take(d, n); let b = s.g.p.item("burner-mining-drill"); let n = s.g.s.player.count(b); s.g.s.player.take(b, n);
    let (x, y) = px(&s, 3, 3); s.event(&Event::Move { x, y, ticks: 1 }); key(&mut s, "q");
    assert_eq!(s.g.s.player.tool, Tool::Ghost(d));
}
#[test]
fn two_clicks_on_a_technology_queue_it() {
    let mut s = Session::new(include_str!("../data/base.json"), 1).unwrap();
    for k in 0..s.g.p.techs.len() { if s.g.p.techs[k].trigger.is_some() { s.g.finish_tech(k); } }
    let t = s.g.p.techs.iter().position(|t| t.id == "automation").unwrap();
    key(&mut s, "t"); s.ui.tech = t; let p = s.g.p.clone(); s.ui.show_tech(&p); s.run(100);
    assert!(s.g.s.research.current.is_none() && s.g.s.player.plans.queue.is_empty());
    let twice = |s: &mut Session, gap: u32| { press(s, |a| a == Act::Tech(t), false); s.run(gap); press(s, |a| a == Act::Tech(t), false); };
    twice(&mut s, 60); assert!(s.g.s.research.current.is_none() && s.g.s.player.plans.queue.is_empty(), "slow clicks only choose it");
    s.run(60); twice(&mut s, 5); assert!(s.g.s.research.current == Some(t) || s.g.s.player.plans.queue.contains(&t));
}
#[test]
fn the_roboport_window_sets_how_many_robots_it_keeps() {
    let mut s = field();
    let q = put(&mut s, "roboport", 3, 3, 0); power(&mut s, q);
    click(&mut s, &[], "left", 4, 4);
    for _ in 0..2 { press(&mut s, |a| a == Act::Berth(1, 10), false); } press(&mut s, |a| a == Act::Berth(1, -1), false); press(&mut s, |a| a == Act::Berth(0, 1), false);
    assert_eq!(s.g.s.world.get(q).unwrap().setup.berths, [1, 19]); show(&mut s, "roboport");
}
#[test]
fn a_robot_is_caught_in_the_air_and_let_go_again() {
    let mut s = field();
    let p = s.g.p.clone();
    let r = p.item("logistic-robot");
    give(&mut s.g, "logistic-robot", 1);
    hold(&mut s, "logistic-robot");
    click(&mut s, &[], "left", 3, -3);
    assert_eq!((s.g.s.robots.list.len(), s.g.s.player.hand.n), (1, 0));
    s.run(30);
    assert_eq!(s.g.s.robots.list.len(), 1, "with no roboport it waits where it is");
    s.g.s.world.tick += 0;
    click(&mut s, &[], "right", 3, -3);
    assert_eq!((s.g.s.robots.list.len(), s.g.s.player.count(r)), (0, 1));
    // With a roboport about it goes home.
    let port = put(&mut s, "roboport", -6, 2, 0);
    s.g.s.world.get_mut(port).unwrap().energy = 50_000_000;
    put(&mut s, "roboport", -20, 14, 0);
    hold(&mut s, "logistic-robot");
    click(&mut s, &[], "left", 3, -3);
    let q = px(&s, -5, 3); s.event(&Event::Move { x: q.0, y: q.1, ticks: 1 });
    show(&mut s, "ports");
    s.run(900);
    assert!(s.g.s.robots.list.is_empty());
    assert_eq!(s.g.s.world.get(port).unwrap().slots.iter().filter(|k| k.n > 0 && k.item == r).count(), 1);
    let night = (0..60 * 60 * 10).step_by(600).max_by_key(|t| millwright::view::darkness(*t)).unwrap();
    s.g.s.world.tick = night; show(&mut s, "night");
}
#[test]
fn belts_marked_for_removal_stand_still_until_the_mark_is_taken_off() {
    let mut s = field();
    let ids: Vec<u32> = (0..6).map(|x| put(&mut s, "transport-belt", x, 3, 1)).collect();
    let i = s.g.p.item("iron-plate");
    s.g.s.world.get_mut(ids[0]).unwrap().tracks[0].lanes[0].push((i, 0));
    s.g.s.world.version += 1;
    let far = |s: &Session| ids.iter().position(|b| !s.g.s.world.get(*b).unwrap().tracks[0].lanes[0].is_empty()).unwrap();
    s.run(40); assert_eq!(far(&s), 1);
    key(&mut s, "alt+d"); drag(&mut s, &[], "left", &[(3, 3), (3, 3)]);
    assert!(s.g.s.player.plans.decon.contains_key(&ids[3]));
    s.run(300); assert_eq!(far(&s), 2);
    key(&mut s, "q"); key(&mut s, "ctrl+z");
    s.run(300); assert_eq!(far(&s), 5);
}
#[test]
fn roboports_of_one_name_keep_the_same_number_of_robots() {
    let mut s = field();
    let a = put(&mut s, "roboport", 4, 2, 0); let b = put(&mut s, "roboport", -6, 2, 0); let c = put(&mut s, "roboport", 4, -6, 0);
    let of = |s: &Session, id: u32| s.g.s.world.get(id).unwrap().setup.berths;
    s.ui.show(Open::Entity(a)); press(&mut s, |k| k == Act::Berth(1, 10), false);
    press(&mut s, |k| k == Act::Focus(Field::Berth), false); word(&mut s, "wall"); key(&mut s, "enter"); show(&mut s, "berths");
    s.ui.show(Open::Entity(b)); press(&mut s, |k| k == Act::Focus(Field::Berth), false); word(&mut s, "wall"); key(&mut s, "enter");
    assert_eq!([of(&s, a), of(&s, b), of(&s, c)], [[0, 10], [0, 10], [0, 0]], "the second takes over what the name stands for");
    press(&mut s, |k| k == Act::Berth(0, 1), false);
    assert_eq!([of(&s, a), of(&s, b), of(&s, c)], [[1, 10], [1, 10], [0, 0]]);
}
#[test]
fn the_artillery_remote_counts_the_guns_that_reach() {
    let mut s = field();
    let shell = s.g.p.item("artillery-shell");
    let a = put(&mut s, "artillery-turret", 6, 0, 0); put(&mut s, "artillery-turret", 10, 0, 0); s.g.insert(a, shell, 3, true);
    key(&mut s, "alt+t"); press_with(&mut s, &[], "left", |k| k == Act::Quick(0));
    assert_eq!(s.g.s.player.quick[0], Some(millwright::player::Link::Tool(Tool::Artillery)));
    let shown = |s: &Session| { let l = s.ui.scene(&s.g); let i = l.iter().position(|e| matches!(e, Elem::Glyph { tip: "Artillery remote", .. })).unwrap(); if let Elem::Label { text, .. } = &l[i + 1] { text.clone() } else { String::new() } };
    s.run(2); let far = px(&s, -12, 0); s.event(&Event::Move { x: far.0, y: far.1, ticks: 1 });
    let (x, y) = s.g.s.player.aim; let n = s.g.guns_for(x, y);
    assert_eq!(shown(&s), n.to_string());
    let t = s.g.s.player.tile(); assert_eq!(s.g.guns_for((t.0 + 60) * T, t.1 * T), 1, "only the loaded one");
}

#[test]
fn modules_and_ores_change_places_with_what_is_in_the_hand() {
    let mut s = field();
    let (x, y) = s.g.s.player.tile(); let p = s.g.p.clone();
    let a = s.g.s.world.place_raw(&p, p.ent("assembling-machine-3"), x + 3, y, 0);
    let gear = p.recipe_for(p.item("iron-gear-wheel")).unwrap(); s.g.set_recipe(a, Some(gear));
    let (speed, eff) = (p.item("speed-module"), p.item("efficiency-module"));
    s.g.s.world.get_mut(a).unwrap().mods[0] = Stack::new(speed, 1);
    s.g.refresh(); s.ui.open = Open::Entity(a); s.g.s.player.hand = Stack::new(eff, 1);
    press(&mut s, |a| a == Act::Ent(SlotRef::Mod(0)), false);
    assert_eq!((s.g.s.world.get(a).unwrap().mods[0].item, s.g.s.player.hand), (eff, Stack::new(speed, 1)));
    let f = s.g.s.world.place_raw(&p, p.ent("stone-furnace"), x + 7, y, 0);
    let (iron, copper) = (p.item("iron-ore"), p.item("copper-ore"));
    s.g.insert(f, iron, 10, true);
    s.g.refresh(); s.ui.open = Open::Entity(f); s.g.s.player.hand = Stack::new(copper, 20);
    press(&mut s, |a| a == Act::Ent(SlotRef::Slot(0)), false);
    assert_eq!((s.g.s.world.get(f).unwrap().slots[0], s.g.s.player.hand), (Stack::new(copper, 20), Stack::new(iron, 10)));
}
