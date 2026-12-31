//! Floors as plans, the library with its books and planners, strings, grids and questions, all by mouse and keyboard on an empty flat field.
mod common;
use common::*;
use millwright::{library::Lib, plans::*, sheets::*, session::*, ui::*, world::*};

fn here(s: &Session, x: i32, y: i32) -> (i32, i32) { let t = s.g.s.player.tile(); (t.0 + x, t.1 + y) }
fn wish(s: &Session, x: i32, y: i32) -> Wish { let q = here(s, x, y); s.g.s.player.plans.wish(q.0, q.1) }
fn floor(s: &Session, x: i32, y: i32) -> Option<u16> { s.g.s.world.floor.get(&here(s, x, y)).copied() }
fn lib(s: &mut Session, a: Lib) { press(s, |b| b == Act::Lib(a), false) }
/// Copy an area into a new blueprint, name it and keep it.
fn keep(s: &mut Session, a: (i32, i32), b: (i32, i32), name: &str) -> usize {
    key(s, "alt+b"); drag(s, &[], "left", &[a, b]);
    assert_eq!(s.ui.open, Open::Draft);
    press(s, |a| a == Act::Focus(Field::Name), false); word(s, name); key(s, "enter");
    press(s, |a| a == Act::SaveDraft, false); key(s, "q");
    *s.g.s.player.plans.shelf.keys().last().unwrap()
}

#[test]
fn floors_are_planned_laid_by_robots_and_taken_up_again() {
    let mut s = field();
    let q = put(&mut s, "roboport", 6, 6, 0); power(&mut s, q);
    let robot = s.g.p.item("construction-robot"); s.g.insert(q, robot, 10, true);
    let c = put(&mut s, "storage-chest", 11, 6, 0); let i = s.g.p.item("concrete"); s.g.insert(c, i, 40, true);
    hold(&mut s, "concrete");
    // Ghosts of floor, by Shift and a drag; one is taken away again, one is laid by hand.
    drag(&mut s, &["shift"], "left", &[(-4, 3), (4, 3)]);
    let n = s.g.s.player.plans.floors.len();
    assert!(n >= 9 && floor(&s, 0, 3).is_none(), "{n}");
    show(&mut s, "floor-ghosts");
    key(&mut s, "q");
    click(&mut s, &[], "right", 0, 3);
    assert_eq!((wish(&s, 0, 3), s.g.s.player.plans.floors.len()), (Wish::None, n - 1));
    key(&mut s, "ctrl+z"); assert_eq!(wish(&s, 0, 3), Wish::Lay(i));
    for _ in 0..3000 { s.run(1); if s.g.s.robots.list.is_empty() && s.g.s.player.plans.floors.is_empty() { break; } }
    assert_eq!((s.g.s.world.floor.len(), held(&s, c, i)), (n, 40 - n as u32));
    // The deconstruction planner takes floors up where nothing stands on them.
    key(&mut s, "alt+d"); drag(&mut s, &[], "left", &[(-5, 1), (5, 4)]);
    assert_eq!(s.g.s.player.plans.lifts.len(), n);
    show(&mut s, "floor-marks");
    for _ in 0..3000 { s.run(1); if s.g.s.robots.list.is_empty() && s.g.s.player.plans.lifts.is_empty() { break; } }
    assert_eq!((s.g.s.world.floor.len(), held(&s, c, i)), (0, 40));
}

#[test]
fn things_on_the_ground_are_picked_up_by_robots() {
    let mut s = field();
    let q = put(&mut s, "roboport", 6, 6, 0); power(&mut s, q);
    let robot = s.g.p.item("construction-robot"); s.g.insert(q, robot, 10, true);
    let c = put(&mut s, "storage-chest", 11, 6, 0); let i = s.g.p.item("iron-plate");
    for x in 0..6 { let t = here(&s, x - 3, 2); s.g.s.world.ground.insert(t, i); }
    key(&mut s, "alt+d"); drag(&mut s, &[], "left", &[(-5, 1), (5, 4)]);
    assert_eq!(s.g.s.player.plans.litter.len(), 6);
    for _ in 0..3000 { s.run(1); if s.g.s.robots.list.is_empty() && s.g.s.player.plans.litter.is_empty() { break; } }
    assert_eq!((s.g.s.world.ground.len(), held(&s, c, i)), (0, 6));
}

#[test]
fn a_print_over_water_plans_landfill_first() {
    let mut s = field();
    put(&mut s, "iron-chest", -5, 3, 0); put(&mut s, "iron-chest", -4, 3, 0);
    let q = put(&mut s, "roboport", 6, 6, 0); power(&mut s, q);
    let robot = s.g.p.item("construction-robot"); s.g.insert(q, robot, 5, true);
    let c = put(&mut s, "storage-chest", 11, 6, 0);
    for i in ["landfill", "iron-chest"] { let i = s.g.p.item(i); s.g.insert(c, i, 10, true); }
    let w = here(&s, 3, 2); let w = World::ix(w.0, w.1).unwrap(); s.g.s.world.water[w] = true;
    drag(&mut s, &["ctrl", "c"], "left", &[(-5, 3), (-4, 3)]);
    click(&mut s, &[], "left", 3, 2);
    assert!(s.g.s.player.plans.ghosts.is_empty());
    click(&mut s, &["shift"], "left", 3, 2);
    let g = s.g.s.player.plans.ghosts.len();
    assert_eq!((g, s.g.s.player.plans.floors.len()), (2, 1));
    for _ in 0..4000 { s.run(1); if s.g.s.robots.list.is_empty() && s.g.s.player.plans.ghosts.is_empty() { break; } }
    assert!(!s.g.s.world.water[w] && s.g.s.world.id_at(here(&s, 3, 2).0, here(&s, 3, 2).1) != 0, "{:?} {:?}", s.g.s.player.plans.ghosts, s.g.s.robots.list);
}

#[test]
fn books_hold_prints_that_the_wheel_leafs_through() {
    let mut s = field();
    put(&mut s, "iron-chest", -5, 3, 0); put(&mut s, "stone-furnace", 4, 3, 0);
    let a = keep(&mut s, (-5, 3), (-5, 3), "one");
    let b = keep(&mut s, (4, 3), (5, 4), "two");
    key(&mut s, "b"); lib(&mut s, Lib::NewBook);
    let book = s.ui.more.folder.unwrap();
    press(&mut s, |a| a == Act::Focus(Field::Title(book)), false); word(&mut s, "both"); key(&mut s, "enter");
    assert_eq!(s.g.s.player.plans.shelf[&book].name(), "both");
    lib(&mut s, Lib::Into(None));
    // Each is taken in hand and put into the book by clicking on it.
    for i in [a, b] { if s.ui.open != Open::Library { key(&mut s, "b"); } press(&mut s, |k| k == Act::Take(i), false); assert_eq!(s.g.s.player.tool, Tool::Print(i)); key(&mut s, "b"); if s.ui.more.folder.is_some() { lib(&mut s, Lib::Into(None)); } show(&mut s, "library"); press(&mut s, |k| k == Act::Take(book), false); assert_eq!(s.g.s.player.tool, Tool::None); }
    assert_eq!(s.g.s.player.plans.sheets_in(Some(book)), vec![a, b]);
    press(&mut s, |k| k == Act::Take(book), true); show(&mut s, "book"); lib(&mut s, Lib::Take(book));
    s.event(&Event::Move { x: 640, y: 200, ticks: 1 });
    let first = s.g.held_print().unwrap().name.clone();
    s.event(&Event::KeyDown { key: "shift".into() }); s.event(&Event::Scroll { up: false }); s.event(&Event::KeyUp { key: "shift".into() });
    let second = s.g.held_print().unwrap().name.clone();
    assert!(first != second, "{first} {second}");
    click(&mut s, &[], "left", 0, -3);
    assert_eq!(s.g.s.player.plans.ghosts.len(), 1);
    // The book keeps its page and its place on the quickbar through saving.
    let t = Session::load(&s.save()).unwrap();
    assert_eq!(t.g.held_print().unwrap().name, second);
    // Throwing it away takes a second click and all in it with it.
    key(&mut s, "q"); key(&mut s, "b"); if s.ui.more.folder.is_none() { press(&mut s, |k| k == Act::Take(book), true); }
    lib(&mut s, Lib::Throw(book)); assert_eq!(s.g.s.player.plans.shelf.len(), 3);
    lib(&mut s, Lib::Throw(book)); assert!(s.g.s.player.plans.shelf.is_empty());
}

#[test]
fn strings_carry_a_book_from_one_game_to_another() {
    let mut s = field();
    let e = put(&mut s, "assembling-machine-2", -6, 3, 0); let gear = s.g.p.recipe("iron-gear-wheel"); s.g.set_recipe(e, Some(gear));
    put(&mut s, "inserter", -3, 4, 1); let t = here(&s, -2, 6); let c = s.g.p.item("concrete"); s.g.s.world.floor.insert(t, c);
    let a = keep(&mut s, (-7, 2), (-1, 7), "gears");
    key(&mut s, "b"); press(&mut s, |k| k == Act::Take(a), true); show(&mut s, "draft");
    lib(&mut s, Lib::DraftString);
    let text = s.ui.more.text.clone();
    assert!(text.starts_with('0') && text.len() > 60);
    show(&mut s, "string");
    key(&mut s, "ctrl+c");
    let mut o = field();
    o.ui.more.clipboard = s.ui.more.clipboard.clone();
    key(&mut o, "b"); lib(&mut o, Lib::Import); key(&mut o, "ctrl+v"); lib(&mut o, Lib::Read);
    let (p, q) = (&s.g.s.player.plans.shelf[&a].what, &o.g.s.player.plans.shelf.values().next().unwrap().what);
    assert_eq!(p, q);
    key(&mut o, "escape"); key(&mut o, "b"); lib(&mut o, Lib::Import); word(&mut o, "nonsense"); lib(&mut o, Lib::Read);
    assert_eq!(o.g.s.player.plans.shelf.len(), 1, "what can't be read leaves nothing behind");
}

#[test]
fn a_print_with_a_grid_repeats_side_by_side() {
    let mut s = field();
    put(&mut s, "iron-chest", -5, 5, 0);
    let a = keep(&mut s, (-5, 5), (-5, 5), "dot");
    key(&mut s, "b"); press(&mut s, |k| k == Act::Take(a), true);
    lib(&mut s, Lib::Snap); lib(&mut s, Lib::Cell(0, 1)); lib(&mut s, Lib::Cell(0, 1)); show(&mut s, "grid");
    press(&mut s, |k| k == Act::SaveDraft, false);
    drag(&mut s, &[], "left", &[(-6, 2), (-3, 2), (0, 2), (3, 2)]);
    let mut xs: Vec<i32> = s.g.s.player.plans.ghosts.values().map(|g| g.x).collect(); xs.sort();
    assert_eq!(xs.len(), 4); assert!(xs.windows(2).all(|w| w[1] - w[0] == 3), "{xs:?}");
    // Fixed to the world, it lands on the same lines wherever the mouse is in a cell.
    key(&mut s, "b"); press(&mut s, |k| k == Act::Take(a), true); lib(&mut s, Lib::Fixed); press(&mut s, |k| k == Act::SaveDraft, false);
    for x in -6..6 { let q = here(&s, x, -3); s.event(&Event::Move { x: px(&s, x, -3).0, y: px(&s, x, -3).1, ticks: 1 }); let c = s.g.print_corner(s.g.held_print().unwrap()); assert_eq!(c.0, q.0.div_euclid(3) * 3); }
}

#[test]
fn a_print_asks_for_its_recipe_each_time() {
    let mut s = field();
    let e = put(&mut s, "assembling-machine-2", -6, 3, 0); let (gear, cable) = (s.g.p.recipe("iron-gear-wheel"), s.g.p.recipe("copper-cable") as u16); s.g.set_recipe(e, Some(gear));
    let a = keep(&mut s, (-7, 2), (-3, 6), "any");
    key(&mut s, "b"); press(&mut s, |k| k == Act::Take(a), true); lib(&mut s, Lib::Params); lib(&mut s, Lib::Param(0)); show(&mut s, "params");
    press(&mut s, |k| k == Act::SaveDraft, false);
    click(&mut s, &[], "left", 3, 3);
    assert_eq!(s.ui.open, Open::Answers);
    lib(&mut s, Lib::Answer(0)); let i = s.g.p.item("copper-cable"); key(&mut s, "ctrl+f"); word(&mut s, "copper cable"); press(&mut s, |k| k == Act::Rail(millwright::train_ui::Rail::Sign(millwright::circuits::Sig::Item(i))), false); show(&mut s, "answers"); lib(&mut s, Lib::Build);
    assert_eq!(s.g.s.player.plans.ghosts.values().map(|g| g.set.recipe).collect::<Vec<_>>(), vec![Some(cable)]);
}

#[test]
fn planners_have_their_own_rules_and_work_backwards() {
    let mut s = field();
    for x in 0..3 { put(&mut s, "transport-belt", x - 5, 3, 1); } put(&mut s, "iron-chest", -5, 5, 0);
    key(&mut s, "b"); lib(&mut s, Lib::NewDecon);
    press(&mut s, |k| k == Act::Filter(0), false); let i = s.g.p.item("transport-belt"); choose(&mut s, i); lib(&mut s, Lib::Except); show(&mut s, "decon");
    let id = s.ui.more.planner.unwrap(); lib(&mut s, Lib::Take(id));
    drag(&mut s, &[], "left", &[(-6, 2), (-1, 6)]);
    assert_eq!(s.g.s.player.plans.decon.len(), 1, "all but the belts");
    // The upgrade planner forward, then with the other button backward.
    key(&mut s, "q"); key(&mut s, "alt+u"); drag(&mut s, &[], "left", &[(-6, 2), (-1, 4)]);
    let up = s.g.s.player.plans.upgrade.len(); assert_eq!(up, 3);
    let mut t = field(); for x in 0..3 { put(&mut t, "fast-transport-belt", x - 5, 3, 1); }
    key(&mut t, "alt+u"); drag(&mut t, &[], "right", &[(-6, 2), (-1, 4)]);
    let belt = t.g.p.ent("transport-belt"); assert!(t.g.s.player.plans.upgrade.len() == 3 && format!("{:?}", t.g.s.player.plans.upgrade).contains(&belt.to_string()));
}

#[test]
fn modules_are_exchanged_by_the_upgrade_planner() {
    let mut s = field();
    let q = put(&mut s, "roboport", 6, 6, 0); power(&mut s, q);
    let robot = s.g.p.item("construction-robot"); s.g.insert(q, robot, 5, true);
    let c = put(&mut s, "storage-chest", 11, 6, 0);
    let (one, two) = (s.g.p.item("speed-module"), s.g.p.item("speed-module-2")); s.g.insert(c, two, 2, true);
    let e = put(&mut s, "assembling-machine-2", -6, 3, 0); for m in &mut s.g.s.world.get_mut(e).unwrap().mods { *m = Stack::new(one, 1); }
    let id = s.g.s.player.plans.file(Sheet::new(What::Upgrade(vec![(one, Some(two)).into()]), None));
    key(&mut s, "b"); press(&mut s, |k| k == Act::Take(id), true); show(&mut s, "upgrade"); lib(&mut s, Lib::Take(id));
    drag(&mut s, &[], "left", &[(-7, 2), (-3, 6)]);
    for _ in 0..4000 { s.run(1); if s.g.s.robots.list.is_empty() && s.g.s.player.plans.swaps.is_empty() { break; } }
    assert!(s.g.s.world.get(e).unwrap().mods.iter().all(|m| m.n == 1 && m.item == two));
    assert_eq!((held(&s, c, one), held(&s, c, two)), (2, 0));
}

#[test]
fn robots_blow_up_cliffs_catch_fish_and_dig_out_landfill() {
    let mut s = field();
    let q = put(&mut s, "roboport", 6, 6, 0); power(&mut s, q);
    let robot = s.g.p.item("construction-robot"); s.g.insert(q, robot, 5, true);
    let c = put(&mut s, "storage-chest", 11, 6, 0);
    let (boom, fish, fill) = (s.g.p.item("cliff-explosives"), s.g.p.item("raw-fish"), s.g.p.item("landfill")); s.g.insert(c, boom, 1, true);
    let cliff = s.g.p.ents.iter().position(|e| e.kind == millwright::proto::Kind::Cliff).unwrap() as u16;
    let p = s.g.p.clone(); let t = here(&s, -6, 2); s.g.s.world.place_raw(&p, cliff, t.0, t.1, 0);
    for y in 0..7 { for x in 0..7 { let t = here(&s, x - 8, y - 9); let i = World::ix(t.0, t.1).unwrap(); s.g.s.world.water[i] = true; } }
    let home = here(&s, -5, -6); s.g.s.terrain.fish = Some(vec![home]);
    let t = here(&s, 2, -3); s.g.s.terrain.filled.insert(t);
    s.g.s.player.plans.decon_rules.tiles = vec![fill]; s.g.s.player.plans.decon_rules.mode = 1;
    key(&mut s, "alt+d"); drag(&mut s, &[], "left", &[(-9, -9), (4, 4)]);
    { let l = &s.g.s.player.plans; assert_eq!((l.decon.len(), l.fish.len(), l.lifts.len()), (1, 1, 1)); }
    show(&mut s, "wild");
    for _ in 0..4000 { s.run(1); if s.g.s.robots.list.is_empty() && s.g.s.player.plans.decon.is_empty() && s.g.s.player.plans.fish.is_empty() { break; } }
    assert_eq!((held(&s, c, boom), held(&s, c, fish), held(&s, c, fill)), (0, 5, 1), "{:?}", s.g.s.robots.list);
    assert!(s.g.s.world.is_water(t.0, t.1) && s.g.fish().is_empty() && at(&s, -6, 2).is_none());
}

#[test]
fn formulas_count_as_written() {
    let n = [("x".to_string(), 7)].into_iter().collect();
    for (t, v) in [("2+3*4", Some(14)), ("(2+3)*4", Some(20)), ("x*2 - 1", Some(13)), ("2^3^1", Some(8)), ("9/0", None), ("2+", None), ("y", None), ("-x+10", Some(3))] { assert_eq!(millwright::library::formula(t, &n), v, "{t}"); }
}
