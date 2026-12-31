//! What a third reading found: things done from afar, the search on the map, settings that are plain, and windows that got in each other's way.
mod common;
use common::*;
use millwright::{plans::*, player::Link, circuits::Hue, session::*, ui::*, world::*};

fn go(s: &mut Session, x: i32, y: i32) { let t = s.g.s.player.tile(); s.ui.show(Open::None); s.ui.more.chart = false; s.ui.more.far = Some(((t.0 + x) * T + T / 2, (t.1 + y) * T + T / 2)); s.run(2); }
/// A roboport with robots, a chest that gives and one that keeps, all out of the character's reach.
fn robots(s: &mut Session, x: i32) -> (u32, u32) {
    let q = put(s, "roboport", x, 0, 0); power(s, q);
    let i = s.g.p.item("construction-robot"); s.g.insert(q, i, 10, true);
    let give = put(s, "passive-provider-chest", x + 6, 0, 0); let keep = put(s, "storage-chest", x + 6, 2, 0);
    put(s, "radar", x, 8, 0); s.run(5);
    (give, keep)
}
fn stock(s: &mut Session, c: u32, i: &str, n: u32) { let i = s.g.p.item(i); assert_eq!(s.g.insert(c, i, n, true), n); }
fn see(s: &mut Session) { let w = &mut s.g.s.world; let t = w.tick + 100_000_000; for k in 0..((SIZE / 32) * (SIZE / 32)) as u32 { w.seen.insert(k, t); } }

#[test]
fn robots_fill_and_empty_a_machine_looked_at_from_afar() {
    let mut s = field();
    let (give, keep) = robots(&mut s, 40);
    stock(&mut s, give, "speed-module", 3); stock(&mut s, give, "iron-plate", 150);
    let m = put(&mut s, "assembling-machine-2", 46, 8, 0);
    let gear = s.g.p.recipe("iron-gear-wheel"); set_recipe(&mut s.g, m, gear);
    see(&mut s); go(&mut s, 46, 8);
    click(&mut s, &[], "left", 46, 8); show(&mut s, "opened"); assert_eq!(s.ui.open, Open::Entity(m));
    // An item is taken in hand from the quickbar without having one: only the thought of it.
    let (module, plate) = (s.g.p.item("speed-module"), s.g.p.item("iron-plate"));
    s.g.s.player.quick[3] = Some(Link::Item(module)); s.g.s.player.quick[4] = Some(Link::Item(plate));
    let had = s.g.s.player.count(plate); s.g.s.player.take(plate, had);
    key(&mut s, "4"); assert_eq!(s.g.s.player.tool, Tool::Ghost(module));
    press(&mut s, |a| a == Act::Ent(SlotRef::Mod(0)), false);
    key(&mut s, "5"); press(&mut s, |a| a == Act::Ent(SlotRef::Slot(0)), true); press(&mut s, |a| a == Act::Ent(SlotRef::Slot(0)), true);
    show(&mut s, "order");
    assert!(s.g.s.world.get(m).unwrap().mods[0].n == 0, "nothing is there before a robot is");
    s.run(1500);
    let e = s.g.s.world.get(m).unwrap();
    assert_eq!(e.mods.iter().filter(|m| m.n > 0).count(), 1); assert_eq!(held(&s, give, module), 2); assert_eq!(held(&s, give, plate), 148);
    assert!(s.g.s.player.plans.orders.is_empty());
    // With nothing in the hand the same click has it taken away.
    key(&mut s, "q"); assert_eq!(s.ui.open, Open::Entity(m));
    press(&mut s, |a| a == Act::Ent(SlotRef::Mod(0)), false); show(&mut s, "order2");
    s.run(1500);
    assert!(s.g.s.world.get(m).unwrap().mods.iter().all(|m| m.n == 0)); assert_eq!(held(&s, keep, module), 1);
}
#[test]
fn a_chest_is_filled_and_emptied_from_afar_and_an_order_can_be_taken_back() {
    let mut s = field();
    let (give, keep) = robots(&mut s, 40);
    stock(&mut s, give, "coal", 60);
    let c = put(&mut s, "iron-chest", 46, 8, 0); let coal = s.g.p.item("coal"); let had = s.g.s.player.count(coal); s.g.s.player.take(coal, had);
    see(&mut s); go(&mut s, 46, 8); click(&mut s, &[], "left", 46, 8);
    s.g.s.player.quick[3] = Some(Link::Item(coal)); key(&mut s, "4");
    press(&mut s, |a| a == Act::Ent(SlotRef::Slot(0)), false);
    assert_eq!(s.g.s.player.plans.orders[&c].put, vec![(coal, 50)]);
    s.run(9000); assert_eq!(held(&s, c, coal), 50);
    key(&mut s, "q");
    press(&mut s, |a| a == Act::Ent(SlotRef::Slot(0)), false); assert!(!s.g.s.player.plans.orders[&c].out.is_empty());
    press(&mut s, |a| a == Act::Ent(SlotRef::Slot(0)), false); assert!(s.g.s.player.plans.orders.get(&c).map_or(true, |o| o.out.is_empty()), "the second click takes it back");
    s.run(600); let left = held(&s, c, coal);
    press(&mut s, |a| a == Act::Ent(SlotRef::Slot(0)), false); s.run(9000);
    assert_eq!(held(&s, c, coal), 0); assert!(left > 40 && held(&s, keep, coal) == 50);
}
#[test]
fn the_map_is_searched_for_tags_stops_products_and_ores() {
    let mut s = field();
    let m = put(&mut s, "assembling-machine-2", 60, 0, 0); let gear = s.g.p.recipe("iron-gear-wheel"); set_recipe(&mut s.g, m, gear);
    let (tx, ty) = s.g.s.player.tile(); let ore = s.g.p.item("iron-ore");
    for y in 0..20 { for x in 0..20 { let i = World::ix(tx - 200 + x, ty + y).unwrap(); s.g.s.world.ore[i] = Ore { item: ore, n: 500 }; } }
    see(&mut s);
    key(&mut s, "m"); key(&mut s, "ctrl+f"); word(&mut s, "iron");
    let found = s.ui.more.finding.clone().unwrap();
    assert_eq!(found.len(), 2, "{found:?}"); assert!(found[0].text.contains("made here by 1") && found[1].text.contains("200"), "{found:?}");
    show(&mut s, "find");
    assert_eq!(s.ui.open, Open::None, "letters are not shortcuts");
    press(&mut s, |a| a == Act::Find(1), false);
    let c = s.ui.centre(&s.g); assert!((c.0 / T - (tx - 190)).abs() < 3, "it goes there");
    show(&mut s, "found");
    key(&mut s, "escape"); assert!(s.ui.more.finding.is_none() && s.ui.afar(), "first the box, then the map");
    key(&mut s, "ctrl+f"); word(&mut s, "zzz"); assert!(s.ui.more.finding.as_ref().unwrap().is_empty());
    key(&mut s, "escape"); assert!(s.ui.more.finding.is_none() && s.ui.afar()); key(&mut s, "escape"); assert!(!s.ui.afar());
}
#[test]
fn a_plain_building_pasted_over_a_set_one_takes_its_settings_away() {
    let mut s = field();
    let a = put(&mut s, "assembling-machine-2", 4, 0, 0); let b = put(&mut s, "assembling-machine-2", 4, 6, 0);
    let gear = s.g.p.recipe("iron-gear-wheel"); set_recipe(&mut s.g, b, gear);
    let recipe = |s: &Session, i: u32| s.g.s.world.get(i).unwrap().recipe;
    key(&mut s, "ctrl+c"); drag(&mut s, &[], "left", &[(3, -1), (6, 2)]);
    let x = if s.g.s.world.get(b).unwrap().x == s.g.s.player.tile().0 + 4 { 5 } else { 4 }; click(&mut s, &[], "left", x, 7); key(&mut s, "q");
    show(&mut s, "pasted");
    assert_eq!((recipe(&s, a), recipe(&s, b)), (None, None));
    key(&mut s, "ctrl+z"); assert_eq!(recipe(&s, b), Some(gear as u16));
    // The same by hand: from the plain one to the other.
    click(&mut s, &["shift"], "right", x, 1); click(&mut s, &["shift"], "left", x, 7);
    assert_eq!(recipe(&s, b), None);
    // A ghost from the hand over a building asks nothing of it.
    set_recipe(&mut s.g, b, gear); hold(&mut s, "assembling-machine-2"); click(&mut s, &["shift"], "left", x, 7); assert_eq!(recipe(&s, b), Some(gear as u16));
}
#[test]
fn wires_are_tied_from_afar_where_something_sees() {
    let mut s = field();
    let a = put(&mut s, "iron-chest", 50, 0, 0); let b = put(&mut s, "iron-chest", 53, 0, 0);
    go(&mut s, 50, 0); s.g.s.world.seen.clear();
    key(&mut s, "alt+r"); click(&mut s, &[], "left", 50, 0); assert!(s.g.s.circuits.anchor.is_none(), "nothing sees it");
    see(&mut s); click(&mut s, &[], "left", 50, 0); click(&mut s, &[], "left", 53, 0);
    assert!(s.g.s.world.joined((a, 0), (b, 0), Hue::Red));
}
#[test]
fn a_tag_is_done_with_one_enter_and_given_up_with_escape() {
    let mut s = field();
    key(&mut s, "m"); click(&mut s, &[], "right", 20, 5);
    word(&mut s, "mine"); key(&mut s, "enter");
    assert!(s.ui.open == Open::None && s.ui.more.chart); assert_eq!(s.g.s.player.notes.tags.values().map(|t| t.text.clone()).collect::<Vec<_>>(), ["mine"]);
    click(&mut s, &[], "right", -20, 5); word(&mut s, "no"); key(&mut s, "escape");
    assert!(s.ui.open == Open::None && s.ui.more.chart); assert_eq!(s.g.s.player.notes.tags.len(), 1);
    // An old one stays when its window is closed with Escape.
    click(&mut s, &[], "left", 20, 5); assert!(matches!(s.ui.open, Open::Tag(_))); key(&mut s, "escape"); assert_eq!(s.g.s.player.notes.tags.len(), 1);
}
#[test]
fn blueprints_books_and_planners_have_descriptions() {
    let mut s = field();
    put(&mut s, "iron-chest", 4, 0, 0);
    key(&mut s, "alt+b"); drag(&mut s, &[], "left", &[(3, -1), (6, 2)]);
    press(&mut s, |a| a == Act::Focus(Field::About), false); word(&mut s, "one chest for the ore of the north field, to be put beside the belt"); key(&mut s, "enter");
    show(&mut s, "about"); press(&mut s, |a| a == Act::SaveDraft, false); key(&mut s, "q");
    let i = *s.g.s.player.plans.shelf.keys().next().unwrap();
    assert!(s.g.s.player.plans.shelf[&i].notes.starts_with("one chest"));
    key(&mut s, "b"); press(&mut s, |a| a == Act::Take(i), true); assert!(s.ui.more.about.starts_with("one chest")); key(&mut s, "escape");
    key(&mut s, "b"); let r = s.ui.scene(&s.g).iter().filter_map(|e| e.target()).find(|e| e.1 == Act::Take(i)).unwrap().0; s.event(&Event::Move { x: r.x + 9, y: r.y + 9, ticks: 1 }); show(&mut s, "about-tip");
    press(&mut s, |a| a == Act::Lib(millwright::library::Lib::NewDecon), false); show(&mut s, "about-planner");
    press(&mut s, |a| a == Act::Focus(Field::About), false); word(&mut s, "walls"); key(&mut s, "enter");
    assert!(s.g.s.player.plans.shelf.values().any(|s| s.notes == "walls"));
    key(&mut s, "escape"); key(&mut s, "b"); press(&mut s, |a| a == Act::Lib(millwright::library::Lib::NewBook), false); show(&mut s, "about-book");
    press(&mut s, |a| a == Act::Focus(Field::About), false); word(&mut s, "all"); assert!(s.g.s.player.plans.shelf.values().any(|s| s.notes == "all"));
}
#[test]
fn the_shared_planner_says_what_it_is() { let mut s = field(); s.ui.show(Open::Planner(false)); show(&mut s, "shared"); s.ui.show(Open::Planner(true)); show(&mut s, "shared-up"); }
#[test]
fn a_chosen_recipe_ends_the_search_for_it() {
    let mut s = field();
    put(&mut s, "assembling-machine-2", 4, 0, 0); click(&mut s, &[], "left", 5, 1);
    key(&mut s, "ctrl+f"); word(&mut s, "gear"); let gear = s.g.p.recipe("iron-gear-wheel"); press(&mut s, |a| a == Act::Pick(gear), false);
    press(&mut s, |a| a == Act::ClearRecipe, false);
    assert!(s.ui.search.is_empty() && s.ui.scene(&s.g).iter().filter_map(|e| e.target()).filter(|e| matches!(e.1, Act::Pick(_))).count() > 5);
}
#[test]
fn slots_are_not_kept_for_fluids() {
    let mut s = field();
    let water = s.g.p.item("water");
    for pick in [Pick::Quick(9), Pick::Slot(60), Pick::Trunk(0), Pick::Ask] {
        s.ui.show(Open::Character); s.ui.pick = Some(pick); key(&mut s, "ctrl+f"); word(&mut s, "water");
        assert!(!s.ui.scene(&s.g).iter().filter_map(|e| e.target()).any(|e| e.1 == Act::Choose(water)));
    }
}
#[test]
fn parts_that_are_made_on_the_way_stand_in_the_queue() {
    let mut s = field();
    for i in ["iron-gear-wheel", "copper-cable", "electronic-circuit"] { let i = s.g.p.item(i); let n = s.g.s.player.count(i); s.g.s.player.take(i, n); }
    give(&mut s.g, "copper-plate", 100);
    let r = s.g.p.recipe("inserter"); assert_eq!(s.g.craft(r, 1), 1);
    let (gear, ins) = (s.g.p.item("iron-gear-wheel"), s.g.p.item("inserter"));
    let line = |s: &Session| -> Vec<u16> { s.ui.scene(&s.g).iter().filter_map(|e| match e { Elem::Slot { item: Some(i), act: Act::Job(_), .. } => Some(*i), _ => None }).collect() };
    let l = line(&s); assert!(l.len() == 4 && l.contains(&gear) && l[3] == ins, "{l:?}"); show(&mut s, "queue");
    s.run(80); assert!(line(&s).len() < 4, "what is made is gone from it");
    press(&mut s, |a| a == Act::Job(0), false); assert!(line(&s).is_empty());
}
#[test]
fn messages_and_long_lists_keep_clear_of_windows_and_bars() {
    let mut s = field();
    key(&mut s, "t"); s.g.say("The research queue is full: it holds 7"); s.g.say("Something else that is long enough to see how far it goes across"); show(&mut s, "said");
    key(&mut s, "t");
    let c = put(&mut s, "steel-chest", 4, 0, 0); let d = put(&mut s, "steel-chest", 6, 0, 0);
    for i in ["coal", "stone", "iron-plate", "copper-plate", "steel-plate", "iron-ore", "copper-ore", "wood", "stone-brick"] { for c in [c, d] { stock(&mut s, c, i, 20); } }
    s.g.s.world.cable((c, 0), (d, 0), Hue::Red, true); s.run(5);
    let at = px(&s, 4, 0); s.event(&Event::Move { x: at.0, y: at.1, ticks: 3 }); show(&mut s, "hover");
}
#[test]
fn the_artillery_remote_says_once_how_many_guns_reach() { let mut s = field(); key(&mut s, "alt+t"); s.event(&Event::Move { x: 900, y: 300, ticks: 2 }); show(&mut s, "guns"); s.event(&Event::Move { x: 1255, y: 400, ticks: 2 }); show(&mut s, "guns2"); key(&mut s, "q"); key(&mut s, "t"); for (k, t) in s.g.p.clone().techs.iter().enumerate() { if t.grow.is_some() { s.ui.tech = k; key(&mut s, "ctrl+f"); word(&mut s, "productivity"); break; } } show(&mut s, "endless"); }
