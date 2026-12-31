//! Requests of the player and of chests, trash slots, and groups, with the mouse and keyboard on an empty flat field.
use millwright::{personal::*, session::*, ui::*, world::*};
mod common; use common::*;

const C: i32 = SIZE / 2;

#[test]
fn robots_bring_what_the_player_asks_for_and_take_the_trash() {
    let mut s = field();
    let port = put(&mut s, "roboport", 4, -6, 0); power(&mut s, port);
    let store = put(&mut s, "storage-chest", 8, 0, 0); let from = put(&mut s, "passive-provider-chest", -8, 5, 0);
    let (gear, coal, plate) = (s.g.p.item("iron-gear-wheel"), s.g.p.item("coal"), s.g.p.item("iron-plate"));
    let bot = s.g.p.item("logistic-robot"); s.g.insert(port, bot, 10, true); s.g.insert(from, gear, 200, true);
    key(&mut s, "e"); press(&mut s, |a| a == Act::Own(Own::Page(1)), false);
    // Choose gears and type how many, at least and at most.
    press(&mut s, |a| a == Act::Ask(0, 0), false);
    choose(&mut s, gear); show(&mut s, "logistics");
    word(&mut s, "30"); press(&mut s, |a| a == Act::Focus(Field::Most), false); word(&mut s, "40");
    assert_eq!(s.g.s.player.logi.sections[0].asks, vec![Ask { item: gear, min: 30, max: Some(40) }]);
    // Coal goes to the trash by hand.
    let k = s.g.s.player.inv.iter().position(|x| x.item == coal).unwrap();
    press(&mut s, |a| a == Act::Inv(k), false); press(&mut s, |a| a == Act::Own(Own::Trash(3)), false);
    key(&mut s, "e");
    s.run(3000);
    let n = s.g.s.player.count(gear); assert!((30..=40).contains(&n), "{n} gears");
    assert_eq!((s.g.s.player.count(coal), held(&s, store, coal)), (50, 50));
    // What is over the most allowed goes away by itself.
    give(&mut s.g, "iron-gear-wheel", 60); s.run(3000);
    assert_eq!(s.g.s.player.count(gear), 40); assert_eq!(held(&s, store, gear) , n + 60 - 40);
    // With the rest going to the trash too, everything not asked for leaves.
    key(&mut s, "e"); press(&mut s, |a| a == Act::Own(Own::Page(1)), false); press(&mut s, |a| a == Act::Own(Own::RidAll), false);
    s.run(600);
    s.run(9000); assert_eq!(s.g.s.player.count(plate), 0);
    // Off means nothing is brought or thrown away any more.
    press(&mut s, |a| a == Act::Own(Own::Logistics), false); give(&mut s.g, "iron-plate", 10); let g0 = s.g.s.player.count(gear); s.g.s.player.take(gear, g0); s.run(1200);
    assert_eq!((s.g.s.player.count(plate), s.g.s.player.count(gear)), (10, 0));
}

#[test]
fn robots_whose_player_walks_away_put_their_load_back() {
    let mut s = field();
    let port = put(&mut s, "roboport", 4, -6, 0); power(&mut s, port);
    let store = put(&mut s, "storage-chest", 8, 0, 0); let from = put(&mut s, "passive-provider-chest", -8, 5, 0);
    let (gear, bot) = (s.g.p.item("iron-gear-wheel"), s.g.p.item("logistic-robot")); s.g.insert(port, bot, 3, true); s.g.insert(from, gear, 12, true);
    s.g.s.player.logi.sections[0].asks.push(Ask { item: gear, min: 12, max: None });
    for _ in 0..2000 { s.run(1); if s.g.s.robots.list.iter().any(|r| !r.load.is_empty()) { break; } }
    s.g.s.player.x = (C + 200) * T; s.run(3000);
    assert_eq!(s.g.s.player.count(gear), 0); assert_eq!(held(&s, store, gear) + held(&s, from, gear), 12);
    assert!(s.g.s.robots.list.is_empty());
}

#[test]
fn groups_of_one_name_are_the_same_everywhere() {
    let mut s = field();
    let (a, b) = (put(&mut s, "requester-chest", 2, 0, 0), put(&mut s, "requester-chest", 4, 0, 0));
    let (gear, plate) = (s.g.p.item("iron-gear-wheel"), s.g.p.item("iron-plate"));
    click(&mut s, &[], "left", 2, 0);
    press(&mut s, |a| a == Act::Own(Own::Add), false); press(&mut s, |a| a == Act::Focus(Field::Group(1)), false); word(&mut s, "mall"); key(&mut s, "enter");
    press(&mut s, |a| a == Act::Ask(1, 0), false); choose(&mut s, gear); word(&mut s, "7"); key(&mut s, "e");
    // The second chest takes the group from the list of names, and changes it.
    click(&mut s, &[], "left", 4, 0);
    press(&mut s, |a| a == Act::Own(Own::Add), false); press(&mut s, |a| a == Act::Own(Own::Names(1)), false); press(&mut s, |a| a == Act::Own(Own::Known(0)), false);
    assert_eq!(s.g.s.world.get(b).unwrap().setup.wanted(), vec![Ask { item: gear, min: 7, max: None }]);
    press(&mut s, |a| a == Act::Ask(1, 1), false); choose(&mut s, plate); word(&mut s, "9");
    assert_eq!(s.g.s.world.get(a).unwrap().setup.wanted().len(), 2, "the first chest follows");
    press(&mut s, |a| a == Act::Own(Own::Switch(1)), false);
    assert!(s.g.s.world.get(b).unwrap().setup.wanted().is_empty()); assert_eq!(s.g.s.world.get(a).unwrap().setup.wanted().len(), 2);
    show(&mut s, "groups");
    let again = Session::load(&s.save()).unwrap(); assert_eq!(again.g.sections(a), s.g.sections(a));
}

#[test]
fn robots_supply_a_tank_and_take_its_trash() {
    let mut s = field();
    let port = put(&mut s, "roboport", 4, -6, 0); power(&mut s, port);
    let store = put(&mut s, "storage-chest", 8, 0, 0); let from = put(&mut s, "passive-provider-chest", -8, 5, 0);
    let (shell, coal, tank) = (s.g.p.item("cannon-shell"), s.g.p.item("coal"), s.g.p.item("tank"));
    let bot = s.g.p.item("logistic-robot"); s.g.insert(port, bot, 10, true); s.g.insert(from, shell, 200, true);
    let id = s.g.add_car(tank, (C + 3) * T, (C + 1) * T, 0);
    s.g.load_car(id, Stack::new(coal, 160), true);
    s.run(1); s.ui.show(Open::Car(id));
    let car = |p| Act::Car(p);
    use millwright::vehicle_view::Part;
    press(&mut s, |a| a == car(Part::Page(true)), false);
    press(&mut s, |a| a == Act::Ask(0, 0), false); choose(&mut s, shell);
    word(&mut s, "30"); press(&mut s, |a| a == Act::Focus(Field::Most), false); word(&mut s, "40"); show(&mut s, "tank-logistics");
    assert_eq!(s.g.car(id).unwrap().logi.sections[0].asks, vec![Ask { item: shell, min: 30, max: Some(40) }]);
    key(&mut s, "enter"); s.run(3000);
    let has = |s: &Session, i| s.g.rover_has(id | millwright::vehicles::CAR, i);
    assert!((30..=40).contains(&has(&s, shell)), "{} shells", has(&s, shell));
    assert_eq!(s.g.s.player.count(shell), 0);
    // The rest goes: coal in the trunk, but not what is in the burner.
    let burner = s.g.car(id).unwrap().fuel.iter().map(|s| s.n).sum::<u32>();
    press(&mut s, |a| a == Act::Own(Own::RidAll), false); s.run(6000);
    assert_eq!(s.g.car(id).unwrap().count(coal), 0); assert_eq!(s.g.car(id).unwrap().fuel.iter().map(|s| s.n).sum::<u32>(), burner);
    assert_eq!(held(&s, store, coal) + burner, 160);
    // Taken up and set down again it asks for the same.
    let i = { let c = s.g.car(id).unwrap().clone(); s.g.s.player.aim = c.at(); s.g.s.player.aim_world = true; for _ in 0..200 { if s.g.car(id).is_some() { s.g.mine_car(); } } s.g.s.player.inv.iter().find(|k| k.n > 0 && s.g.p.base_of(k.item) == tank).unwrap().item };
    let id = s.g.add_car(i, (C + 5) * T, (C + 1) * T, 0);
    assert_eq!(s.g.car(id).unwrap().logi.sections[0].asks, vec![Ask { item: shell, min: 30, max: Some(40) }]);
    assert!(s.g.car(id).unwrap().logi.rid);
}
