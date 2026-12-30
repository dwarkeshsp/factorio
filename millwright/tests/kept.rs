//! What goes along from game to game, and what stays: the two blueprint libraries, many saves, maps as text. Also searching the
//! production window, copying the filters of the inventory, and what the map shows at first.
mod common;
use common::*;
use millwright::{library::Lib, menu::*, plans::*, player::Link, sheets::*, standin::*, terms::{exchange, Terms}, ui::*};

const ALL: Host = Host { saves: true, worlds: true, pause: true };
fn menu(s: &mut millwright::session::Session, m: Menu) { press(s, |a| a == Act::Menu(m), false); }
fn sheet(s: &millwright::session::Session, name: &str) -> Option<usize> { s.g.s.player.plans.shelf.iter().find(|k| k.1.name() == name).map(|k| *k.0) }
fn named(s: &mut millwright::session::Session, name: &str) -> usize { let i = *s.g.s.player.plans.shelf.keys().max_by_key(|k| (s.g.s.player.plans.shelf[k].name().is_empty(), **k)).unwrap(); *s.g.s.player.plans.shelf.get_mut(&i).unwrap().name_mut() = name.into(); i }

#[test]
fn my_blueprints_go_into_every_game_and_those_of_a_game_stay_with_it() {
    let mut s = field(); s.allow(ALL);
    key(&mut s, "b");
    press(&mut s, |a| a == Act::Lib(Lib::NewBook), false);
    let mine = named(&mut s, "mine");
    press(&mut s, |a| a == Act::Lib(Lib::Into(None)), false);
    press(&mut s, |a| a == Act::Lib(Lib::Shelf(true)), false);
    show(&mut s, "library");
    press(&mut s, |a| a == Act::Lib(Lib::NewBook), false);
    let its = named(&mut s, "its");
    assert!(mine >= OWN && its < OWN);
    s.g.s.player.tool = Tool::None;
    let q = &mut s.g.s.player.quick; q[3] = Some(Link::Tool(Tool::Print(mine))); q[4] = Some(Link::Tool(Tool::Print(its)));
    s.keep("first", false);
    // Another of the player's own, made after saving, is there after loading; one of the game is not.
    let p = &mut s.g.s.player.plans;
    let blank = p.shelf[&mine].clone();
    p.game_tab = false; let mut a = blank.clone(); *a.name_mut() = "later".into(); p.file(a);
    p.game_tab = true; let mut a = blank; *a.name_mut() = "later its".into(); p.file(a);
    for _ in 0..4 { if s.ui.open != Open::Menu { key(&mut s, "escape"); } }
    menu(&mut s, Menu::Go(Open::Files(false))); menu(&mut s, Menu::File(0));
    assert!(["mine", "its", "later"].iter().all(|n| sheet(&s, n).is_some()) && sheet(&s, "later its").is_none());
    assert_eq!(s.g.s.player.quick[4], Some(Link::Tool(Tool::Print(its))));
    // A new game has only the player's own, and nothing on its quickbar points at the others.
    for _ in 0..4 { if s.ui.open != Open::Menu { key(&mut s, "escape"); } }
    menu(&mut s, Menu::New); menu(&mut s, Menu::Start);
    assert_eq!((sheet(&s, "mine"), sheet(&s, "its"), sheet(&s, "later").is_some()), (Some(mine), None, true));
    assert!(!s.g.s.player.quick.contains(&Some(Link::Tool(Tool::Print(its)))));
}
#[test]
fn a_sheet_put_down_in_the_other_library_moves_there_and_the_quickbar_follows() {
    let mut s = field();
    key(&mut s, "b"); press(&mut s, |a| a == Act::Lib(Lib::NewBook), false);
    let a = named(&mut s, "moved");
    s.g.s.player.quick[0] = Some(Link::Tool(Tool::Print(a)));
    s.g.s.player.tool = Tool::Print(a);
    press(&mut s, |a| a == Act::Lib(Lib::Into(None)), false);
    press(&mut s, |a| a == Act::Lib(Lib::Shelf(true)), false);
    press(&mut s, |a| a == Act::Lib(Lib::Here), false);
    let b = sheet(&s, "moved").unwrap();
    assert!(b < OWN && s.g.s.player.plans.shelf.len() == 1);
    assert_eq!((s.g.s.player.quick[0].clone(), s.g.s.player.tool), (Some(Link::Tool(Tool::Print(b))), Tool::None));
}
#[test]
fn a_map_is_told_by_its_string_and_made_again_from_it() {
    let mut s = field(); s.allow(ALL);
    let mut t = Terms::preset(5); t.set("pollution.damage", 100);
    let text = exchange(4711, &t);
    key(&mut s, "escape"); menu(&mut s, Menu::New);
    s.ui.more.clipboard = format!("{}\n {}", &text[..20], &text[20..]);
    press(&mut s, |a| a == Act::Focus(Field::Exchange), false); key(&mut s, "ctrl+v"); show(&mut s, "exchange");
    let m = s.ui.more.making.clone().unwrap(); assert!(m.seed == 4711 && m.terms == t);
    assert_eq!(s.ui.more.glimpse.as_ref().unwrap().seed, 4711, "the picture shows it");
    // Something else changes nothing.
    press(&mut s, |a| a == Act::Focus(Field::Exchange), false); s.ui.more.clipboard = "nonsense".into(); key(&mut s, "ctrl+v"); key(&mut s, "enter");
    assert!(s.ui.more.making.as_ref().unwrap().terms == t);
    menu(&mut s, Menu::Start); assert_eq!((s.g.s.world.seed, s.g.p.combat.trees.0), (4711, 100));
    // The list of saves tells the string of each.
    s.keep("rails", false);
    key(&mut s, "escape"); menu(&mut s, Menu::Go(Open::Files(false))); menu(&mut s, Menu::Tell(0)); show(&mut s, "told");
    s.ui.more.clipboard.clear(); key(&mut s, "ctrl+c");
    assert_eq!(s.ui.more.clipboard, text);
    key(&mut s, "z"); assert_eq!(s.ui.more.map_text, text, "it can only be copied");
}
#[test]
fn many_games_are_saved_and_the_wheel_moves_the_list() {
    let mut s = field(); s.allow(ALL);
    for i in 0..30 { assert!(s.keep(&format!("game {i}"), false)); }
    key(&mut s, "escape"); menu(&mut s, Menu::Go(Open::Files(false)));
    let seen = |s: &millwright::session::Session| s.ui.scene(&s.g).iter().filter_map(|e| e.target()).filter_map(|t| if let Act::Menu(Menu::File(k)) = t.1 { Some(k) } else { None }).collect::<Vec<_>>();
    assert_eq!(seen(&s)[0], 0);
    for _ in 0..40 { s.event(&millwright::session::Event::Scroll { up: false }); }
    show(&mut s, "saves");
    assert_eq!(*seen(&s).last().unwrap(), 29);
    s.event(&millwright::session::Event::Scroll { up: true }); assert_eq!(*seen(&s).last().unwrap(), 28);
}
#[test]
fn production_is_searched_by_name() {
    let mut s = field();
    let p = s.g.p.clone();
    for i in ["iron-plate", "copper-plate", "iron-gear-wheel", "coal"] { s.g.s.stats.machine_made[p.item(i) as usize] += 50; }
    s.run(120);
    key(&mut s, "p"); assert_eq!(s.ui.open, Open::Stats);
    let lines = |s: &millwright::session::Session| s.ui.scene(&s.g).iter().filter_map(|e| e.target()).filter_map(|t| if let Act::Only(i) = t.1 { Some(i) } else { None }).collect::<std::collections::BTreeSet<_>>();
    assert!(lines(&s).contains(&p.item("coal")));
    key(&mut s, "ctrl+f"); word(&mut s, "iron"); show(&mut s, "stats");
    let l = lines(&s); assert!(l.contains(&p.item("iron-plate")) && l.contains(&p.item("iron-gear-wheel")) && !l.contains(&p.item("coal")));
}
#[test]
fn the_filter_of_a_slot_is_copied_to_another_with_shift() {
    let mut s = field();
    let gear = s.g.p.item("satellite");
    key(&mut s, "e");
    let n = s.g.s.player.inv.len(); let (a, b) = (52, 50);
    s.g.s.player.notes.only.insert(a, gear);
    press_with(&mut s, &["shift"], "right", |x| x == Act::Inv(a));
    press_with(&mut s, &["shift"], "left", |x| x == Act::Inv(b));
    assert_eq!((s.g.s.player.notes.only.get(&a), s.g.s.player.notes.only.get(&b)), (Some(&gear), Some(&gear)));
}
#[test]
fn a_new_map_leaves_four_layers_off() {
    let s = field();
    assert_eq!([POLLUTION, ROBOTS, TURRETS, POWER, RECIPES, TAGS, TROUBLE].map(|k| s.ui.layer(k)), [false, false, false, false, true, true, true]);
}
#[test]
fn the_settings_of_pollution_change_how_it_spreads_and_harms() {
    let smog = |damage: u32, spread: u32| {
        let mut t = Terms::default(); t.set("pollution.damage", damage); t.set("pollution.spread", spread); t.set("pollution.tree", 20);
        let mut g = millwright::sim::Game::new(millwright::proto::Protos::parse(&millwright::session::with_terms(include_str!("../data/base.json"), &t)).unwrap(), 7);
        let i = g.s.combat.areas.iter().position(|a| a.trees > 60).unwrap();
        g.s.combat.areas[i].smog = 200 * millwright::combat::UNIT;
        for _ in 0..70 { g.tick(); }
        (g.s.combat.areas[i].bare, g.s.combat.areas[i + 1].smog)
    };
    let (a, b, c) = (smog(60, 2), smog(300, 2), smog(60, 10));
    assert!(a.0 > 0 && b.0 == 0, "{a:?} {b:?}");
    assert!(c.1 > a.1 * 3, "{a:?} {c:?}");
}
