//! Trains with the mouse and keyboard: putting them on the track, their windows, schedules, and the keys for riding.
mod common;
use common::*;
use millwright::{circuits::*, dispatch::*, rails::*, session::*, train_ui::*, trains::*, ui::*, world::*};

/// A straight track along the character's north side, `n` pieces long, with parts for a railway carried.
fn yard(n: i32) -> Session {
    let mut s = field();
    // On even tiles, as track needs.
    let (x, y) = s.g.s.player.tile(); s.g.s.player.x = (x / 2 * 2) * T + T / 2; s.g.s.player.y = (y / 2 * 2) * T + T / 2;
    for (i, k) in [("locomotive", 3), ("cargo-wagon", 3), ("fluid-wagon", 1), ("artillery-wagon", 1), ("train-stop", 5), ("rail", 200), ("rail-signal", 10), ("coal", 200)] { give(&mut s.g, i, k); }
    let p = s.g.p.clone(); let (tx, ty) = s.g.s.player.tile();
    for k in 0..n { let (q, x, y, _) = piece(((tx - n) / 2 * 2 + 2 * k, ty / 2 * 2 - 3, 4), 0); s.g.s.world.place_raw(&p, p.ent("rail"), x, y, q); }
    s.g.refresh();
    s
}
const L: i32 = -3;
fn train(s: &Session) -> &Train { &s.g.s.trains.list[0] }
/// Put a car from the hand on the track, `x` tiles east of the character, and empty the hand.
fn put_car(s: &mut Session, item: &str, x: i32) { hold(s, item); click(s, &[], "left", x, L); s.g.put_hand_away(); }
fn rail(s: &mut Session, a: Rail) { press(s, |x| x == Act::Rail(a), false); }
fn pick_name(s: &mut Session, n: &str) { word(s, n); rail(s, Rail::Name(0)); }
/// A stop north or south of the track, whichever side its trains need, with a name.
fn stop(s: &mut Session, x: i32, name: &str) -> u32 {
    hold(s, "train-stop"); click(s, &[], "left", x, L + 2); s.g.put_hand_away();
    let id = *s.g.net.stop_at.keys().last().expect("a stop beside the track");
    let e = s.g.s.world.get(id).unwrap(); let (tx, ty) = s.g.s.player.tile(); let at = (e.x - tx, e.y - ty);
    click(s, &[], "left", at.0, at.1);
    assert_eq!(s.ui.open, Open::Entity(id));
    press(s, |a| a == Act::Focus(Field::Rail(Box_::StopName)), false); word(s, name); key(s, "enter");
    assert_eq!(s.g.halt(id).unwrap().name, name);
    key(s, "e");
    id
}

#[test]
fn a_train_is_put_together_and_filled_by_hand() {
    let mut s = yard(40);
    put_car(&mut s, "locomotive", 0);
    // Pointing behind it couples a wagon on.
    put_car(&mut s, "cargo-wagon", -7);
    assert_eq!(s.g.s.trains.list.len(), 1);
    assert_eq!(train(&s).cars.len(), 2);
    let coal = s.g.p.item("coal"); let iron = s.g.p.item("iron-plate");
    // Ctrl+click with coal in the hand.
    hold(&mut s, "coal"); click(&mut s, &["ctrl"], "left", 0, L); s.g.put_hand_away();
    let loco = train(&s).cars.iter().find(|c| !c.fuel.is_empty()).unwrap().clone(); let wagon = train(&s).cars.iter().find(|c| c.fuel.is_empty()).unwrap().id;
    assert_eq!(loco.fuel[0].item, coal); assert!(loco.fuel[0].n > 0);
    // The wagon's window: shift+click moves a stack over, a slot can be kept for an item, and machines be kept off slots.
    click(&mut s, &[], "left", -7, L);
    assert_eq!(s.ui.open, Open::Coach(wagon));
    let i = s.g.s.player.inv.iter().position(|k| k.n > 0 && k.item == iron).unwrap();
    press_with(&mut s, &["shift"], "left", |a| a == Act::Inv(i));
    assert_eq!(s.g.coach(wagon).unwrap().slots[0], Stack::new(iron, 100));
    press_with(&mut s, &[], "middle", |a| a == Act::Rail(Rail::Slot(0)));
    assert_eq!(s.g.coach(wagon).unwrap().sieve[0], Some(iron));
    press_with(&mut s, &[], "middle", |a| a == Act::Rail(Rail::Slot(5)));
    let c = s.g.p.item("copper-plate"); let n = "copper plate"; key(&mut s, "ctrl+f"); word(&mut s, n); rail(&mut s, Rail::Sign(Sig::Item(c)));
    assert_eq!(s.g.coach(wagon).unwrap().sieve[5], Some(c));
    rail(&mut s, Rail::Limit); rail(&mut s, Rail::Slot(10));
    assert_eq!(s.g.coach(wagon).unwrap().limit, Some(10));
    press_with(&mut s, &["shift"], "left", |a| a == Act::Rail(Rail::Slot(0)));
    assert_eq!(s.g.coach(wagon).unwrap().slots[0].n, 0);
    key(&mut s, "e");
    assert_eq!(s.ui.open, Open::None);
    // Held right button: the wagon comes back to the inventory.
    let had = s.g.s.player.count(s.g.p.item("cargo-wagon"));
    let q = px(&s, -7, L); s.event(&Event::Move { x: q.0, y: q.1, ticks: 1 }); s.event(&Event::Down { button: "right".into() }); s.run(70); s.event(&Event::Up { button: "right".into() });
    assert_eq!((train(&s).cars.len(), s.g.s.player.count(s.g.p.item("cargo-wagon"))), (1, had + 1));
}

#[test]
fn riding_driving_coupling() {
    let mut s = yard(60);
    put_car(&mut s, "locomotive", 0); put_car(&mut s, "cargo-wagon", -7);
    hold(&mut s, "coal"); click(&mut s, &["ctrl"], "left", 0, L); s.g.put_hand_away();
    // K with the pointer on the train cuts it, J puts it together again. V and G are for other things.
    let q = px(&s, 0, L); s.event(&Event::Move { x: q.0, y: q.1, ticks: 1 });
    key(&mut s, "v"); assert_eq!(s.g.s.trains.list.len(), 1);
    key(&mut s, "k"); assert_eq!(s.g.s.trains.list.len(), 2);
    key(&mut s, "g"); assert_eq!(s.g.s.trains.list.len(), 2);
    key(&mut s, "j"); assert_eq!(s.g.s.trains.list.len(), 1);
    key(&mut s, "enter"); assert!(s.g.riding());
    let x = s.g.s.player.x;
    s.event(&Event::KeyDown { key: "w".into() }); s.run(120); s.event(&Event::KeyUp { key: "w".into() });
    assert!((s.g.s.player.x - x).abs() > 5 * T, "it did not move");
    assert!(train(&s).speed > 0);
    s.event(&Event::KeyDown { key: "s".into() }); for _ in 0..600 { s.run(1); if train(&s).speed == 0 { break; } } s.event(&Event::KeyUp { key: "s".into() });
    key(&mut s, "enter"); assert!(!s.g.riding());
}

#[test]
fn a_schedule_is_made_with_the_mouse() {
    let mut s = yard(90);
    put_car(&mut s, "locomotive", 0); put_car(&mut s, "cargo-wagon", -7);
    hold(&mut s, "coal"); click(&mut s, &["ctrl"], "left", 0, L); s.g.put_hand_away();
    let a = stop(&mut s, 8, "ore"); let at = s.g.s.world.get(a).unwrap().dir;
    assert_eq!(s.g.net.stop_at.len(), 1, "{at}");
    click(&mut s, &[], "left", 0, L);
    rail(&mut s, Rail::Open(Menu::NewOrder)); pick_name(&mut s, "ore");
    assert_eq!(train(&s).plan.orders, vec![Order { to: Place::Named("ore".into()), waits: vec![Term { or: false, what: What::Time(30) }] }]);
    // The seconds are typed in; a second condition counts items.
    press(&mut s, |x| x == Act::Focus(Field::Rail(Box_::Number(Some(0), 0))), false); word(&mut s, "x12"); key(&mut s, "enter");
    rail(&mut s, Rail::Open(Menu::Waits(Some(0)))); rail(&mut s, Rail::Wait(5));
    let iron = s.g.p.item("iron-plate"); key(&mut s, "ctrl+f"); word(&mut s, "iron plate"); rail(&mut s, Rail::Sign(Sig::Item(iron)));
    rail(&mut s, Rail::Cmp(Some(0), 1)); rail(&mut s, Rail::Or(Some(0), 1));
    press(&mut s, |x| x == Act::Focus(Field::Rail(Box_::Number(Some(0), 1))), false); word(&mut s, "400"); key(&mut s, "enter");
    assert_eq!(train(&s).plan.orders[0].waits, vec![Term { or: false, what: What::Time(12) }, Term { or: true, what: What::Items(Cond::new(Sig::Item(iron), Cmp::Less, Value::Num(400))) }]);
    // An interrupt of its own, with a condition and a station.
    rail(&mut s, Rail::Open(Menu::Interrupts)); word(&mut s, "refuel"); rail(&mut s, Rail::Typed);
    assert_eq!(s.ui.more.rail.editing.as_deref(), Some("refuel"));
    rail(&mut s, Rail::Open(Menu::Waits(None))); rail(&mut s, Rail::Wait(8));
    let coal = s.g.p.item("coal"); rail(&mut s, Rail::Sign(Sig::Item(coal))); rail(&mut s, Rail::Cmp(None, 0));
    rail(&mut s, Rail::Open(Menu::NewOrder)); pick_name(&mut s, "ore"); rail(&mut s, Rail::Done);
    let i = &s.g.s.trains.interrupts["refuel"];
    assert_eq!((i.when.len(), i.orders.len()), (1, 1)); assert_eq!(i.when[0].what, What::AnyFuel(Cond::new(Sig::Item(coal), Cmp::Less, Value::Num(0))));
    assert_eq!(train(&s).plan.interrupts, vec!["refuel".to_string()]);
    // Groups by name.
    rail(&mut s, Rail::Open(Menu::Groups)); word(&mut s, "ore trains"); rail(&mut s, Rail::Typed);
    assert_eq!(train(&s).group.as_deref(), Some("ore trains"));
    rail(&mut s, Rail::LeaveGroup); assert_eq!(train(&s).group, None);
    // A second station, moved up and taken out again.
    rail(&mut s, Rail::Open(Menu::NewOrder)); word(&mut s, "dump"); rail(&mut s, Rail::Typed); rail(&mut s, Rail::Shift(1, true));
    assert_eq!(train(&s).plan.orders[0].to, Place::Named("dump".into()));
    rail(&mut s, Rail::Drop(0)); assert_eq!(train(&s).plan.orders.len(), 1);
    rail(&mut s, Rail::Auto(true)); assert!(train(&s).auto);
    // E leaves the list first, then the window.
    rail(&mut s, Rail::Open(Menu::Waits(Some(0)))); key(&mut s, "e"); assert!(s.ui.more.rail.menu.is_none() && s.ui.open != Open::None);
}

#[test]
fn stops_have_limits_priorities_and_names_in_common() {
    let mut s = yard(90);
    let a = stop(&mut s, 0, "same"); let b = stop(&mut s, 8, "same");
    assert_ne!(a, b);
    let e = s.g.s.world.get(b).unwrap(); let (tx, ty) = s.g.s.player.tile(); let at = (e.x - tx, e.y - ty);
    click(&mut s, &[], "left", at.0, at.1);
    rail(&mut s, Rail::LimitOn);
    press(&mut s, |x| x == Act::Focus(Field::Rail(Box_::StopLimit)), false); word(&mut s, "3"); key(&mut s, "enter");
    press(&mut s, |x| x == Act::Focus(Field::Rail(Box_::StopPriority)), false); word(&mut s, "200"); key(&mut s, "enter");
    rail(&mut s, Rail::StopPaint(Some(6)));
    let h = s.g.halt(b).unwrap(); assert_eq!((h.limit, h.priority, h.color), (Some(3), 200, Some(PAINTS[6])));
    // Ctrl+Enter renames both.
    press(&mut s, |x| x == Act::Focus(Field::Rail(Box_::StopName)), false); word(&mut s, "new"); key(&mut s, "ctrl+enter");
    assert_eq!((s.g.halt(a).unwrap().name.as_str(), s.g.halt(b).unwrap().name.as_str()), ("new", "new"));
    // A picture in the name.
    rail(&mut s, Rail::Open(Menu::NameIcon)); let iron = s.g.p.item("iron-ore"); key(&mut s, "ctrl+f"); word(&mut s, "iron ore"); rail(&mut s, Rail::Sign(Sig::Item(iron)));
    assert_eq!(s.g.halt(b).unwrap().name, "new[item=iron-ore]");
}

#[test]
fn a_click_on_the_map_sends_a_train() {
    let mut s = yard(90);
    put_car(&mut s, "locomotive", 0);
    hold(&mut s, "coal"); click(&mut s, &["ctrl"], "left", 0, L); s.g.put_hand_away();
    let id = stop(&mut s, 8, "far");
    click(&mut s, &[], "left", 0, L); rail(&mut s, Rail::Side(true));
    // The middle of the map is the train; the stop lies east of it.
    let r = s.ui.map_box(); let e = s.g.s.world.get(id).unwrap().clone(); let mid = s.ui.rail_map_middle(&s.g).unwrap(); let z = s.ui.more.rail.zoom_now();
    let q = (r.x + r.w / 2 + ((e.x + 1) * T - mid.0) * z / T, r.y + r.h / 2 + ((e.y + 1) * T - mid.1) * z / T);
    for (m, extra, orders) in [("shift", 0, 1), ("ctrl", 1, 1)] {
        s.event(&Event::Move { x: q.0, y: q.1, ticks: 1 }); s.event(&Event::KeyDown { key: m.into() }); s.event(&Event::Down { button: "left".into() }); s.event(&Event::Up { button: "left".into() }); s.event(&Event::KeyUp { key: m.into() });
        assert_eq!((train(&s).extra.len(), train(&s).plan.orders.len()), (extra, orders), "{m}");
    }
    assert!(train(&s).auto);
    key(&mut s, "e"); key(&mut s, "o"); assert_eq!(s.ui.open, Open::Trains);
    let t = train(&s).id; rail(&mut s, Rail::Train(t)); assert!(matches!(s.ui.open, Open::Coach(_)));
}

#[test]
fn a_train_is_driven_from_afar() {
    let mut s = yard(90);
    put_car(&mut s, "locomotive", 0);
    hold(&mut s, "coal"); click(&mut s, &["ctrl"], "left", 0, L); s.g.put_hand_away();
    let me = (s.g.s.player.x, s.g.s.player.y);
    // On the map, a click on the train opens it from wherever the character is.
    key(&mut s, "m"); let c = s.g.yard.spots.values().next().unwrap()[0]; let q = s.ui.to_screen(&s.g, c.x, c.y);
    s.event(&Event::Move { x: q.0, y: q.1, ticks: 1 }); s.event(&Event::Down { button: "left".into() }); s.event(&Event::Up { button: "left".into() });
    assert_eq!(s.ui.open, Open::Coach(c.id));
    rail(&mut s, Rail::Drive);
    s.event(&Event::KeyDown { key: "w".into() }); s.run(120); s.event(&Event::KeyUp { key: "w".into() });
    assert!(train(&s).speed > 0);
    assert_eq!((s.g.s.player.x, s.g.s.player.y), me);
    let c = s.g.yard.spots.values().next().unwrap()[0]; assert_eq!(s.g.eye(), (c.x, c.y));
    key(&mut s, "enter"); assert_eq!(s.g.eye(), me);
}

#[test]
fn a_train_wrecks_a_car_on_the_track() {
    let mut s = yard(420);
    put_car(&mut s, "locomotive", 0);
    hold(&mut s, "coal"); click(&mut s, &["ctrl"], "left", 0, L); s.g.put_hand_away();
    let c = s.g.yard.spots.values().next().unwrap()[0]; let ahead = if c.dir.0 > 0 { 1 } else { -1 };
    let car = s.g.p.item("car");
    s.g.add_car(car, c.x + ahead * 100 * T, c.y, 0);
    let n = s.g.s.garage.cars.len(); assert_eq!(n, 1);
    key(&mut s, "enter"); assert!(s.g.riding());
    s.event(&Event::KeyDown { key: "w".into() }); s.run(520); s.event(&Event::KeyUp { key: "w".into() });
    // Badly dented and pushed along in front of the train.
    let o = s.g.s.garage.cars[0].clone(); let nose = s.g.yard.spots.values().next().unwrap()[0];
    assert!(o.harm > 300_000 && o.x * ahead > (c.x + ahead * 100 * T) * ahead, "{} {}", o.harm, o.x - c.x);
    assert!((o.x - nose.x) * ahead > 3 * T, "the train went through it");
    // A second blow at full speed is its end.
    let u = s.g.s.garage.cars[0].id; { let k = s.g.car_mut(u).unwrap(); k.x -= ahead * 70 * T; k.y -= 20 * T; }
    s.event(&Event::KeyDown { key: "w".into() }); s.run(300);
    let nose = s.g.yard.spots.values().next().unwrap()[0]; { let k = s.g.car_mut(u).unwrap(); k.x = nose.x + ahead * 8 * T; k.y = nose.y; }
    s.run(30); s.event(&Event::KeyUp { key: "w".into() });
    assert!(s.g.s.garage.cars.is_empty(), "{:?} nose {} {}", s.g.s.garage.cars.iter().map(|c| (c.x, c.y, c.harm)).collect::<Vec<_>>(), nose.x, train(&s).speed); assert!(train(&s).speed > 0, "a wreck costs only part of the speed");
}

#[test]
fn enter_takes_the_name_that_was_typed() {
    let mut s = yard(40);
    put_car(&mut s, "locomotive", 0); click(&mut s, &[], "left", 0, L);
    rail(&mut s, Rail::Open(Menu::Interrupts)); word(&mut s, "low fuel"); key(&mut s, "enter");
    assert_eq!(train(&s).plan.interrupts, vec!["low fuel".to_string()]); assert!(s.ui.more.rail.menu.is_none());
    rail(&mut s, Rail::Done); rail(&mut s, Rail::Open(Menu::NewOrder)); word(&mut s, "ore"); key(&mut s, "enter");
    assert_eq!(train(&s).plan.orders.len(), 1);
}

#[test]
fn settings_are_copied_from_car_to_car_and_r_turns_one() {
    let mut s = yard(90);
    put_car(&mut s, "locomotive", -4); put_car(&mut s, "cargo-wagon", -11); put_car(&mut s, "locomotive", 10); put_car(&mut s, "cargo-wagon", 3);
    let car = |s: &Session, x: i32| { let (tx, ty) = s.g.s.player.tile(); s.g.coach_under((tx + x) * T, (ty + L) * T).unwrap_or_else(|| panic!("a car at {x}")) };
    let point = |s: &mut Session, x: i32| { let q = px(s, x, L); s.event(&Event::Move { x: q.0, y: q.1, ticks: 1 }); };
    let (a, w, b, v) = (car(&s, -4), car(&s, -11), car(&s, 10), car(&s, 3));
    // K takes the car pointed at off on both sides.
    assert_eq!(s.g.s.trains.list.len(), 1);
    point(&mut s, 3); key(&mut s, "k");
    let alone = s.g.car_at(v).unwrap().0; assert_eq!((alone.cars.len(), s.g.s.trains.list.len()), (1, 3));
    assert_eq!(s.g.car_at(a).unwrap().0.id, s.g.car_at(w).unwrap().0.id);
    // The schedule and color of one locomotive to the other, the filters and limit of one wagon to the other.
    let iron = s.g.p.item("iron-plate");
    { let c = s.g.coach_mut(w).unwrap(); c.sieve[3] = Some(iron); c.limit = Some(9); }
    { let t = s.g.car_at(a).unwrap().0.id; s.g.edit_plan(t, |p| p.orders = vec![Order { to: Place::Named("ore".into()), waits: vec![] }]); let c = s.g.coach_mut(a).unwrap(); c.color = Some([1, 2, 3]); c.painted = true; }
    click(&mut s, &["shift"], "right", -4, L); click(&mut s, &["shift"], "left", 3, L);
    assert_eq!(s.g.coach(v).unwrap().color, None, "a locomotive's settings are not for a wagon");
    click(&mut s, &["shift"], "left", 10, L);
    assert_eq!(s.g.coach(b).unwrap().color, Some([1, 2, 3])); assert_eq!(s.g.car_at(b).unwrap().0.plan.orders.len(), 1);
    click(&mut s, &["shift"], "right", -11, L); click(&mut s, &["shift"], "left", 3, L);
    assert_eq!((s.g.coach(v).unwrap().sieve[3], s.g.coach(v).unwrap().limit), (Some(iron), Some(9)));
    // R.
    let was = s.g.coach(b).unwrap().back; point(&mut s, 10); key(&mut s, "r"); assert_ne!(s.g.coach(b).unwrap().back, was);
}

#[test]
fn colors_are_mixed_and_conditions_moved() {
    let mut s = yard(90);
    put_car(&mut s, "locomotive", 0);
    let id = train(&s).cars[0].id;
    stop(&mut s, 8, "ore");
    click(&mut s, &[], "left", 0, L);
    rail(&mut s, Rail::Open(Menu::Color)); rail(&mut s, Rail::Mix(2));
    // The middle of the bar for blue.
    let c = s.g.coach(id).unwrap(); assert_eq!(c.color, Some([PAINT[0], PAINT[1], 128])); assert!(c.painted);
    key(&mut s, "e");
    rail(&mut s, Rail::LikeStop); assert!(!s.g.coach(id).unwrap().painted);
    rail(&mut s, Rail::Open(Menu::NewOrder)); pick_name(&mut s, "ore");
    rail(&mut s, Rail::Open(Menu::Waits(Some(0)))); rail(&mut s, Rail::Wait(2)); rail(&mut s, Rail::Or(Some(0), 1));
    rail(&mut s, Rail::Move(Some(0), 1, true));
    assert_eq!(train(&s).plan.orders[0].waits, vec![Term { or: false, what: What::Full }, Term { or: true, what: What::Time(30) }]);
    // What it waits for at a temporary stop can be changed too.
    let t = train(&s).id; s.g.send_to(t, Place::Named("ore".into()));
    rail(&mut s, Rail::DropWait(None, 0)); assert!(train(&s).extra[0].waits.is_empty()); assert_eq!(train(&s).plan.orders[0].waits.len(), 2);
    rail(&mut s, Rail::Open(Menu::Waits(None))); rail(&mut s, Rail::Wait(1)); assert_eq!(train(&s).extra[0].waits, vec![Term { or: false, what: What::Idle(5) }]);
}
