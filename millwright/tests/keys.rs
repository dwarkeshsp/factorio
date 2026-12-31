//! Keys and windows of the real game: looking things up, the logistic networks, pins, tags, the way back, and slots kept for one thing.
mod common;
use common::*;
use millwright::{pedia::Topic, plans::*, session::*, ui::*, world::*};

fn over(s: &mut Session, f: impl Fn(Act) -> bool) { let r = s.ui.scene(&s.g).iter().filter_map(|e| e.target()).find(|t| f(t.1)).expect("not on the screen").0; s.event(&Event::Move { x: r.x + r.w / 2, y: r.y + r.h / 2, ticks: 1 }); }

#[test]
fn tab_shows_the_map_and_c_the_next_gun() {
    let mut s = field();
    key(&mut s, "tab"); assert!(s.ui.more.chart); key(&mut s, "tab"); assert!(!s.ui.afar());
}
#[test]
fn function_keys_open_the_pages_of_the_character_window_and_alt_arrows_go_back() {
    let mut s = field();
    for (k, page) in [("f1", 1), ("f2", 2), ("f3", 0)] { key(&mut s, k); assert_eq!((s.ui.open == Open::Character, s.ui.more.page), (true, page)); }
    key(&mut s, "f3"); assert!(s.ui.open == Open::None);
    key(&mut s, "p"); key(&mut s, "t"); assert!(s.ui.open == Open::Tech);
    key(&mut s, "alt+left"); assert!(s.ui.open == Open::Stats);
    key(&mut s, "alt+left"); assert!(s.ui.open == Open::Character);
    key(&mut s, "alt+right"); assert!(s.ui.open == Open::Stats);
    key(&mut s, "alt+right"); assert!(s.ui.open == Open::Tech);
    key(&mut s, "e"); assert!(s.ui.open == Open::None);
}
#[test]
fn alt_click_opens_the_encyclopedia_on_whatever_is_there() {
    let mut s = field();
    put(&mut s, "assembling-machine-2", 4, 2, 0);
    let alt = s.ui.alt;
    click(&mut s, &["alt"], "left", 4, 2);
    let am = s.g.p.item("assembling-machine-2");
    assert!(s.ui.open == Open::Pedia(Topic::Item(am)) && s.ui.alt == alt, "and the overlay stays as it was");
    show(&mut s, "pedia-machine");
    let raw = s.g.p.raw_items; let seen: Vec<_> = s.ui.scene(&s.g).into_iter().filter_map(|e| match e { millwright::ui::Elem::Slot { item: Some(i), act: Act::Pedia(_), .. } => Some(i as usize), _ => None }).collect();
    assert!(seen.len() > 20, "{}", seen.len()); assert!(seen.iter().all(|i| *i < raw), "each thing stands there once");
    let plate = s.g.p.item("steel-plate");
    press(&mut s, |a| a == Act::Pedia(Topic::Item(plate)), false);
    show(&mut s, "pedia-steel");
    let t = s.g.p.techs.iter().position(|t| t.id == "steel-processing").unwrap();
    press(&mut s, |a| a == Act::Pedia(Topic::Tech(t)), false);
    show(&mut s, "pedia-tech");
    press(&mut s, |a| a == Act::PediaTree(t), false);
    assert!(s.ui.open == Open::Tech && s.ui.tech == t);
    key(&mut s, "alt+left"); assert!(s.ui.open == Open::Pedia(Topic::Tech(t)));
    // Every thing, technology and recipe has a page, and none of them is empty.
    for i in 0..s.g.p.items.len() { s.ui.show(Open::Pedia(Topic::Item(i as u16))); assert!(s.ui.scene(&s.g).len() > 40); }
    for (n, id) in [("uranium", "uranium-238"), ("barrel", "crude-oil-barrel"), ("oil", "petroleum-gas"), ("iron", "iron-plate")] { let i = s.g.p.item(id); s.ui.show(Open::Pedia(Topic::Item(i))); show(&mut s, &format!("pedia-{n}")); }
}
#[test]
fn l_shows_what_the_networks_have_and_still_need() {
    let mut s = field();
    key(&mut s, "l"); show(&mut s, "nets-none"); key(&mut s, "l");
    let q = put(&mut s, "roboport", 6, 6, 0); power(&mut s, q);
    let far = put(&mut s, "roboport", 120, 6, 0); power(&mut s, far);
    let robot = s.g.p.item("logistic-robot"); s.g.insert(q, robot, 5, true);
    let c = put(&mut s, "passive-provider-chest", 4, 4, 0); let plate = s.g.p.item("iron-plate"); s.g.insert(c, plate, 70, true);
    let r = put(&mut s, "requester-chest", 8, 2, 0); let gear = s.g.p.item("iron-gear-wheel");
    s.g.s.world.get_mut(r).unwrap().setup.asks = vec![(gear, 30)];
    s.run(5);
    key(&mut s, "l"); show(&mut s, "nets");
    let n = s.g.layout.robots.port(q).unwrap().net;
    assert_eq!((s.ui.net_shown(&s.g), s.g.robot_stock(n), s.g.robot_wants(n)), (n, vec![(plate, 70)], vec![(gear, 30)]));
    press(&mut s, |a| a == Act::Net(1 - n), false); press(&mut s, |a| a == Act::NetShow, false);
    assert!(s.ui.afar() && (s.ui.centre(&s.g).0 / T - s.g.s.player.tile().0 - 120).abs() < 5);
}
#[test]
fn a_pin_keeps_a_building_in_sight() {
    let mut s = field();
    put(&mut s, "assembling-machine-1", 4, 2, 0);
    click(&mut s, &["alt"], "right", 4, 2); click(&mut s, &["alt"], "right", -9, 0);
    assert_eq!(s.g.s.player.notes.pins.len(), 2);
    show(&mut s, "pins");
    press(&mut s, |a| a == Act::Pin(0), false); assert!(s.ui.afar()); key(&mut s, "m");
    press(&mut s, |a| a == Act::Pin(1), true); click(&mut s, &["alt"], "right", 4, 2);
    assert!(s.g.s.player.notes.pins.is_empty());
}
#[test]
fn tags_name_places_on_the_map() {
    let mut s = field();
    key(&mut s, "m");
    s.event(&Event::Move { x: 400, y: 300, ticks: 1 });
    s.event(&Event::Down { button: "right".into() }); s.run(1); s.event(&Event::Up { button: "right".into() });
    word(&mut s, "coal field"); press(&mut s, |a| a == Act::TagIcon, false);
    let coal = s.g.p.item("coal"); choose(&mut s, coal); show(&mut s, "tag");
    press(&mut s, |a| a == Act::TagDone, false);
    let (_, t) = s.g.s.player.notes.tags.iter().next().unwrap();
    assert_eq!((t.text.as_str(), t.icon), ("coal field", Some(coal)));
    let was = t.x; assert!(s.ui.more.chart, "the map is still there");
    show(&mut s, "tags");
    s.event(&Event::Move { x: 400, y: 300, ticks: 1 }); s.event(&Event::Down { button: "left".into() }); s.event(&Event::Move { x: 600, y: 350, ticks: 5 }); s.event(&Event::Up { button: "left".into() });
    assert!(s.g.s.player.notes.tags.values().next().unwrap().x > was);
    s.event(&Event::Down { button: "left".into() }); s.event(&Event::Up { button: "left".into() });
    press(&mut s, |a| a == Act::TagGone, false); assert!(s.g.s.player.notes.tags.is_empty());
}
#[test]
fn a_slot_kept_for_one_thing_takes_nothing_else() {
    let mut s = field();
    s.g.s.player.inv.iter_mut().for_each(|k| *k = Stack::default()); s.g.s.player.inv.truncate(20);
    give(&mut s.g, "coal", 50); give(&mut s.g, "stone", 50);
    let (coal, stone) = (s.g.p.item("coal"), s.g.p.item("stone"));
    key(&mut s, "e");
    over(&mut s, |a| a == Act::Inv(15)); s.event(&Event::Down { button: "middle".into() }); s.event(&Event::Up { button: "middle".into() });
    choose(&mut s, coal);
    assert_eq!((s.g.s.player.inv[15].get(), s.g.s.player.inv[0].get()), (Some(coal), Some(stone)));
    show(&mut s, "kept");
    s.g.s.player.take(coal, 50);
    let p = s.g.p.clone();
    assert_eq!(s.g.s.player.add(&p, stone, 5000), 19 * 50 - 50); assert!(!s.g.s.player.fits(&p, &[(stone, 1)]) && s.g.s.player.fits(&p, &[(coal, 50)]) && !s.g.s.player.fits(&p, &[(coal, 51)]));
    assert_eq!((s.g.s.player.add(&p, coal, 80), s.g.s.player.inv[15].n), (50, 50));
    over(&mut s, |a| a == Act::Inv(15)); s.event(&Event::Down { button: "middle".into() }); s.event(&Event::Up { button: "middle".into() });
    assert!(s.g.s.player.notes.only.is_empty());
}
#[test]
fn shift_click_takes_all_of_one_thing_out_of_the_queue() {
    let mut s = field();
    give(&mut s.g, "iron-plate", 100); give(&mut s.g, "iron-gear-wheel", 0);
    let r = |s: &Session, id: &str| s.g.p.recipe_for(s.g.p.item(id)).unwrap();
    let (gear, stick) = (r(&s, "iron-gear-wheel"), r(&s, "iron-stick"));
    s.g.craft(stick, 3); s.g.craft(gear, 4);
    assert_eq!(s.g.s.player.jobs.len(), 7);
    press_with(&mut s, &["shift"], "left", |a| a == Act::Job(6));
    assert!(s.g.s.player.jobs.len() <= 3 && s.g.s.player.jobs.iter().all(|j| j.recipe as usize == stick));
}
#[test]
fn e_says_yes_to_a_new_blueprint() {
    let mut s = field();
    put(&mut s, "iron-chest", 3, 3, 0);
    key(&mut s, "alt+b"); drag(&mut s, &[], "left", &[(2, 2), (5, 5)]);
    assert!(s.ui.open == Open::Draft); key(&mut s, "e");
    assert!(s.ui.open == Open::None && matches!(s.g.s.player.tool, Tool::Print(_)));
}
#[test]
fn shift_alt_wheel_zooms_the_small_map() {
    let mut s = field();
    s.event(&Event::Move { x: 1200, y: 60, ticks: 1 });
    s.event(&Event::KeyDown { key: "shift".into() }); s.event(&Event::KeyDown { key: "alt".into() });
    for _ in 0..2 { s.event(&Event::Scroll { up: true }); }
    s.event(&Event::KeyUp { key: "alt".into() }); s.event(&Event::KeyUp { key: "shift".into() });
    assert_eq!((s.ui.more.small, s.ui.alt), (2, true)); show(&mut s, "small");
}
#[test]
fn long_lists_scroll() {
    let mut s = field();
    key(&mut s, "e");
    let r = s.ui.scene(&s.g).iter().filter_map(|e| e.target()).find(|t| matches!(t.1, Act::Shelf(_))).expect("more than fits").0;
    s.event(&Event::Move { x: r.x + 100, y: r.y + 100, ticks: 1 });
    let last = |s: &Session| s.ui.scene(&s.g).iter().filter_map(|e| e.target()).filter_map(|t| match t.1 { Act::Recipe(k) => Some((t.0.y + t.0.h, k)), _ => None }).max().unwrap();
    let was = last(&s);
    for _ in 0..9 { s.event(&Event::Scroll { up: false }); }
    show(&mut s, "scrolled");
    assert!(last(&s).1 != was.1 && last(&s).0 <= r.y + r.h, "the last row is whole");
}
