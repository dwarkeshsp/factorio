//! The mouse and keyboard, used as a player would, on an empty flat field.
use millwright::{plans::*, player::Link, proto::Id, session::*, sim::*, ui::*, world::*};
use millwright::sheets::OWN;

fn field() -> Session {
    let mut s = Session::new(include_str!("../data/base.json"), 1).unwrap();
    let g = &mut s.g;
    let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version;
    g.s.world.ents = vec![None]; g.s.world.free.clear(); g.s.world.built.clear(); g.s.world.grid = vec![0; n]; g.s.world.water = vec![false; n]; g.s.world.ore = vec![Ore::default(); n]; g.s.world.version = v + 1;
    for t in 0..g.p.techs.len() { g.finish_tech(t); }
    g.s.player.inv.resize(200, Stack::default());
    for (i, n) in [("transport-belt", 200), ("underground-belt", 10), ("inserter", 50), ("assembling-machine-1", 20), ("assembling-machine-2", 5), ("iron-chest", 20), ("small-electric-pole", 50), ("iron-plate", 300), ("coal", 100), ("stone-furnace", 10), ("copper-plate", 100), ("burner-mining-drill", 5)] { give(g, i, n); }
    s
}
fn give(g: &mut Game, item: &str, n: u32) { let p = g.p.clone(); g.s.player.add(&p, p.item(item), n); }
fn ev(s: &mut Session, t: &str) { for e in serde_json::from_str::<Vec<Event>>(t).unwrap() { s.event(&e); } }
fn key(s: &mut Session, k: &str) {
    let mut parts: Vec<&str> = k.split('+').collect();
    let last = parts.pop().unwrap();
    for m in &parts { s.event(&Event::KeyDown { key: m.to_string() }); }
    s.event(&Event::KeyDown { key: last.into() }); s.run(2); s.event(&Event::KeyUp { key: last.into() });
    for m in &parts { s.event(&Event::KeyUp { key: m.to_string() }); }
}
/// The middle of a tile, counted from the character's, on the screen.
fn px(s: &Session, x: i32, y: i32) -> (i32, i32) { let (tx, ty) = s.g.s.player.tile(); s.ui.to_screen(&s.g, (tx + x) * T + T / 2, (ty + y) * T + T / 2) }
fn drag(s: &mut Session, mods: &[&str], b: &str, path: &[(i32, i32)]) {
    let at: Vec<_> = path.iter().map(|q| px(s, q.0, q.1)).collect();
    s.event(&Event::Move { x: at[0].0, y: at[0].1, ticks: 2 });
    for m in mods { s.event(&Event::KeyDown { key: m.to_string() }); }
    s.event(&Event::Down { button: b.into() }); s.run(1);
    for q in &at[1..] { s.event(&Event::Move { x: q.0, y: q.1, ticks: 6 }); }
    s.run(1); s.event(&Event::Up { button: b.into() }); s.run(1);
    for m in mods { s.event(&Event::KeyUp { key: m.to_string() }); }
}
fn click(s: &mut Session, mods: &[&str], b: &str, x: i32, y: i32) { drag(s, mods, b, &[(x, y)]) }
fn hold(s: &mut Session, item: &str) { let i = s.g.p.item(item); s.g.grab(i); }
fn at(s: &Session, x: i32, y: i32) -> Option<&Ent> { let (tx, ty) = s.g.s.player.tile(); s.g.s.world.at(tx + x, ty + y) }
fn name(s: &Session, x: i32, y: i32) -> String { at(s, x, y).map_or(String::new(), |e| s.g.p.ents[e.p as usize].id.clone()) }
fn ghost(s: &Session, x: i32, y: i32) -> Option<Ghost> { let (tx, ty) = s.g.s.player.tile(); s.g.s.player.plans.ghost_at(tx + x, ty + y).map(|g| g.1.clone()) }

#[test]
fn a_belt_dragged_crookedly_stays_straight_and_turns_with_r() {
    let mut s = field();
    s.g.s.player.hand_dir = 1;
    hold(&mut s, "transport-belt");
    let (a, b, c) = (px(&s, -6, 2), px(&s, 0, 3), px(&s, 0, 6));
    s.event(&Event::Move { x: a.0, y: a.1, ticks: 2 });
    s.event(&Event::Down { button: "left".into() });
    s.event(&Event::Move { x: b.0, y: b.1, ticks: 4 });
    key(&mut s, "r");
    s.event(&Event::Move { x: c.0, y: c.1, ticks: 4 });
    s.event(&Event::Up { button: "left".into() });
    for x in -6..0 { assert_eq!(at(&s, x, 2).unwrap().dir, 1, "tile {x}"); }
    for y in 2..=6 { assert_eq!(at(&s, 0, y).unwrap().dir, 2, "tile {y}"); }
    assert!(at(&s, 0, 7).is_none() && at(&s, -3, 3).is_none());
}

#[test]
fn a_belt_dragged_over_a_machine_goes_under_it() {
    let mut s = field();
    hold(&mut s, "assembling-machine-1");
    click(&mut s, &[], "left", 0, 4);
    s.g.s.player.hand_dir = 1;
    hold(&mut s, "transport-belt");
    drag(&mut s, &[], "left", &[(-5, 4), (5, 4)]);
    assert_eq!((name(&s, -2, 4).as_str(), name(&s, 2, 4).as_str(), name(&s, 0, 4).as_str()), ("underground-belt", "underground-belt", "assembling-machine-1"));
    assert!(at(&s, -2, 4).unwrap().entrance && !at(&s, 2, 4).unwrap().entrance);
    assert_eq!(s.g.s.player.count(s.g.p.item("underground-belt")), 8);
    assert_eq!(name(&s, 5, 4), "transport-belt");
}

#[test]
fn copy_paste_turn_fill_and_undo() {
    let mut s = field();
    hold(&mut s, "assembling-machine-1");
    click(&mut s, &[], "left", -5, -3);
    let id = at(&s, -5, -3).unwrap().id;
    let gear = s.g.p.recipe_for(s.g.p.item("iron-gear-wheel")).unwrap();
    set_recipe(&mut s.g, id, gear);
    s.g.s.player.hand_dir = 2;
    hold(&mut s, "inserter");
    click(&mut s, &[], "left", -5, -1);
    key(&mut s, "q");
    key(&mut s, "ctrl+c");
    drag(&mut s, &[], "left", &[(-7, -5), (-3, 0)]);
    assert_eq!(s.g.s.player.tool, Tool::Paste);
    // A quarter turn puts the inserter on the west side, reaching west.
    let p = px(&s, 4, 3);
    s.event(&Event::Move { x: p.0, y: p.1, ticks: 2 });
    key(&mut s, "r");
    click(&mut s, &[], "left", 4, 3);
    let i = s.g.s.player.plans.ghosts.values().find(|g| g.p == s.g.p.ent("inserter")).unwrap().clone();
    let a = s.g.s.player.plans.ghosts.values().find(|g| g.p != i.p).unwrap().clone();
    assert_eq!((i.dir, i.x + 1, a.set.recipe), (3, a.x, Some(gear as u16)));
    // Building the machine on its ghost gives it the recipe.
    key(&mut s, "q");
    hold(&mut s, "assembling-machine-1");
    let t = s.g.s.player.tile();
    click(&mut s, &[], "left", a.x + 1 - t.0, a.y + 1 - t.1);
    let e = at(&s, a.x + 1 - t.0, a.y + 1 - t.1).unwrap();
    assert_eq!((e.recipe, s.g.s.player.plans.ghosts.len()), (Some(gear as u16), 1));
    let built = e.id;
    // Undo: first the building, which is marked for removal, then the paste.
    key(&mut s, "q");
    key(&mut s, "ctrl+z");
    assert!(s.g.s.player.plans.decon.contains_key(&built));
    key(&mut s, "ctrl+z");
    assert!(s.g.s.player.plans.ghosts.is_empty());
    key(&mut s, "ctrl+y"); key(&mut s, "ctrl+shift+z");
    assert!(!s.g.s.player.plans.decon.contains_key(&built));
    assert_eq!(s.g.s.player.plans.ghosts.len(), 1);
}

#[test]
fn undoing_a_removal_leaves_a_ghost_that_the_item_fills() {
    let mut s = field();
    hold(&mut s, "iron-chest");
    drag(&mut s, &[], "left", &[(2, 2), (5, 2)]);
    key(&mut s, "q");
    let p = px(&s, 3, 2);
    s.event(&Event::Move { x: p.0, y: p.1, ticks: 1 });
    s.event(&Event::Down { button: "right".into() }); s.run(60); s.event(&Event::Up { button: "right".into() });
    assert_eq!(name(&s, 3, 2), "");
    key(&mut s, "ctrl+z");
    assert!(ghost(&s, 3, 2).is_some());
    key(&mut s, "q");
    assert_eq!(s.g.s.player.hand.get(), Some(s.g.p.item("iron-chest")));
    click(&mut s, &[], "left", 3, 2);
    assert_eq!((name(&s, 3, 2).as_str(), ghost(&s, 3, 2)), ("iron-chest", None));
}

#[test]
fn a_machine_put_on_its_ghost_faces_the_way_the_ghost_did() {
    let mut s = field();
    let acid = (0..s.g.p.recipes.len()).find(|r| s.g.p.recipes[*r].name == "Processing unit").unwrap() as u16;
    s.g.s.research.enabled[acid as usize] = true;
    hold(&mut s, "assembling-machine-2");
    click(&mut s, &[], "left", 4, 0);
    key(&mut s, "q");
    let e = at(&s, 4, 0).unwrap().id;
    millwright::ui::set_recipe(&mut s.g, e, acid as usize);
    s.g.s.world.get_mut(e).unwrap().dir = 1;
    let p = px(&s, 4, 0);
    s.event(&Event::Move { x: p.0, y: p.1, ticks: 1 });
    s.event(&Event::Down { button: "right".into() }); s.run(60); s.event(&Event::Up { button: "right".into() });
    assert_eq!(name(&s, 4, 0), "");
    key(&mut s, "ctrl+z");
    assert_eq!(ghost(&s, 4, 0).unwrap().dir, 1);
    key(&mut s, "q");
    click(&mut s, &[], "left", 4, 0);
    let e = at(&s, 4, 0).unwrap();
    assert_eq!((e.recipe, e.dir, ghost(&s, 4, 0)), (Some(acid), 1, None));
}

#[test]
fn the_window_of_a_pipe_empties_the_whole_line() {
    let mut s = field();
    give(&mut s.g, "pipe", 20);
    hold(&mut s, "pipe");
    drag(&mut s, &[], "left", &[(3, 0), (6, 0)]);
    // With pipes in hand, clicking a pipe opens nothing.
    click(&mut s, &[], "left", 4, 0);
    assert_eq!(s.ui.open, Open::None);
    key(&mut s, "q");
    s.g.refresh();
    let id = at(&s, 3, 0).unwrap().id;
    let water = s.g.p.water;
    let k = s.g.layout.seg_of.get(&(id, 0)).unwrap();
    (s.g.layout.segs[k].fluid, s.g.layout.segs[k].amount) = (Some(water), 250_000);
    click(&mut s, &[], "left", 5, 0);
    assert!(matches!(s.ui.open, Open::Entity(_)));
    press(&mut s, |a| a == Act::Flush, false);
    s.run(2);
    let k = s.g.layout.seg_of.get(&(id, 0)).unwrap();
    assert_eq!((s.g.layout.segs[k].fluid, s.g.layout.segs[k].amount), (None, 0));
}

#[test]
fn planners_mark_and_unmark_and_building_on_top_upgrades() {
    let mut s = field();
    hold(&mut s, "assembling-machine-1");
    click(&mut s, &[], "left", -4, 0); click(&mut s, &[], "left", 4, 0);
    key(&mut s, "q");
    key(&mut s, "alt+u");
    drag(&mut s, &[], "left", &[(-6, -2), (6, 2)]);
    assert_eq!(s.g.s.player.plans.upgrade.len(), 2);
    assert!(s.ui.alt, "Alt in a combination must not switch the machine labels");
    drag(&mut s, &["shift"], "left", &[(-6, -2), (-3, 2)]);
    assert_eq!(s.g.s.player.plans.upgrade.len(), 1);
    key(&mut s, "q");
    hold(&mut s, "assembling-machine-2");
    click(&mut s, &[], "left", 4, 0);
    assert_eq!((name(&s, 4, 0).as_str(), s.g.s.player.plans.upgrade.len()), ("assembling-machine-2", 0));
    key(&mut s, "q");
    key(&mut s, "alt+d");
    drag(&mut s, &[], "left", &[(-6, -2), (6, 2)]);
    assert_eq!(s.g.s.player.plans.decon.len(), 2);
    drag(&mut s, &["shift"], "left", &[(-6, -2), (6, 2)]);
    assert_eq!(s.g.s.player.plans.decon.len(), 0);
}

#[test]
fn trees_block_a_paste_until_shift_marks_them() {
    let mut s = field();
    let (x, y) = s.g.s.player.tile();
    let p = s.g.p.clone();
    s.g.s.world.place_raw(&p, p.ent("tree"), x + 4, y + 3, 0);
    hold(&mut s, "iron-chest");
    click(&mut s, &[], "left", -4, 3);
    key(&mut s, "q"); key(&mut s, "ctrl+c");
    drag(&mut s, &[], "left", &[(-4, 3), (-4, 3)]);
    click(&mut s, &[], "left", 4, 3);
    assert!(ghost(&s, 4, 3).is_none());
    click(&mut s, &["shift"], "left", 4, 3);
    assert!(ghost(&s, 4, 3).is_some() && s.g.s.player.plans.decon.len() == 1);
    // Cutting the tree leaves the ghost.
    key(&mut s, "q");
    let q = px(&s, 4, 3);
    s.event(&Event::Move { x: q.0, y: q.1, ticks: 1 });
    s.event(&Event::Down { button: "right".into() }); s.run(70); s.event(&Event::Up { button: "right".into() });
    assert!(at(&s, 4, 3).is_none());
}

#[test]
fn quickbars_pages_and_links() {
    let mut s = field();
    let belt = s.g.p.item("transport-belt");
    hold(&mut s, "transport-belt");
    let (qx, qy) = (640 - 210 + 20, 720 - 90 + 20);
    let slot = |s: &mut Session, i: i32, row: i32, b: &str| { s.event(&Event::Move { x: qx + i * 42, y: qy + row * 42, ticks: 1 }); s.event(&Event::Down { button: b.into() }); s.event(&Event::Up { button: b.into() }); };
    slot(&mut s, 2, 0, "left");
    assert_eq!(s.g.s.player.quick[2], Some(Link::Item(belt)));
    key(&mut s, "q"); key(&mut s, "3");
    assert_eq!(s.g.s.player.hand.get(), Some(belt));
    key(&mut s, "3");
    assert_eq!(s.g.s.player.hand.n, 0);
    key(&mut s, "shift+4");
    assert_eq!(s.ui.bars, [3, 1]);
    key(&mut s, "3");
    assert_eq!(s.g.s.player.hand.n, 0);
    key(&mut s, "shift+1"); key(&mut s, "x");
    assert_eq!(s.ui.bars, [1, 0]);
    slot(&mut s, 2, 1, "right");
    assert_eq!(s.g.s.player.hand.n, 50);
    key(&mut s, "q");
    slot(&mut s, 2, 1, "middle");
    assert_eq!(s.g.s.player.quick[2], None);
    // An item that has run out gives a ghost to plan with.
    s.g.s.player.quick[0] = Some(Link::Item(s.g.p.item("lab")));
    key(&mut s, "x"); key(&mut s, "1");
    assert_eq!(s.g.s.player.tool, Tool::Ghost(s.g.p.item("lab")));
    click(&mut s, &[], "left", 5, 0);
    assert!(ghost(&s, 5, 0).is_some());
}

#[test]
fn control_drag_fills_every_furnace() {
    let mut s = field();
    hold(&mut s, "stone-furnace");
    for x in [-6, -3, 0, 3] { click(&mut s, &[], "left", x, 3); }
    key(&mut s, "q");
    hold(&mut s, "coal");
    drag(&mut s, &["ctrl"], "right", &[(-6, 3), (3, 3)]);
    let fuel: Vec<u32> = [-6, -3, 0, 3].iter().map(|x| at(&s, *x, 3).unwrap().fuel.n).collect();
    assert!(fuel.iter().all(|n| *n > 0), "{fuel:?}");
}

#[test]
fn z_drops_on_ground_and_belt_and_a_save_keeps_it() {
    let mut s = field();
    s.g.s.player.hand_dir = 1;
    hold(&mut s, "transport-belt");
    drag(&mut s, &[], "left", &[(-2, 3), (3, 3)]);
    key(&mut s, "q");
    hold(&mut s, "iron-plate");
    for (x, y) in [(2, 1), (-2, 3)] { let p = px(&s, x, y); s.event(&Event::Move { x: p.0, y: p.1, ticks: 1 }); key(&mut s, "z"); }
    assert_eq!(s.g.s.world.ground.len(), 1);
    assert_eq!((-2..4).map(|x| { let t = &at(&s, x, 3).unwrap().tracks[0]; t.lanes[0].len() + t.lanes[1].len() }).sum::<usize>(), 1);
    let saved = s.save();
    let mut t = Session::load(&saved).unwrap();
    assert_eq!(t.g.s.world.ground.len(), 1);
    t.g.s.world.version -= 1; // each save counts as a change
    assert!(saved == t.save());
}

#[test]
fn blueprints_are_named_kept_and_placed() {
    let mut s = field();
    hold(&mut s, "iron-chest");
    drag(&mut s, &[], "left", &[(-6, 3), (-4, 3)]);
    key(&mut s, "q"); key(&mut s, "alt+b");
    drag(&mut s, &[], "left", &[(-7, 2), (-3, 4)]);
    assert_eq!(s.ui.open, Open::Draft);
    s.ui.field = Some(Field::Name);
    for k in ["shift+r", "o", "w", "space", "2", "enter"] { key(&mut s, k); }
    assert!(s.g.s.player.keys == [false; 4], "typing must not walk");
    s.ui.press(&mut s.g, Act::SaveDraft, Mouse::Left);
    assert_eq!((s.g.s.player.plans.shelf[&OWN].name(), s.g.s.player.tool, s.ui.open), ("Row 2", Tool::Print(OWN), Open::None));
    click(&mut s, &[], "left", 4, 3);
    assert_eq!(s.g.s.player.plans.ghosts.len(), 3);
}

#[test]
fn four_turns_or_two_flips_change_nothing() {
    let s = field();
    let p = &s.g.p;
    let part = |id: &str, x, y, dir| Ghost { p: p.ent(id), x, y, dir, entrance: true, set: Settings::default(), mods: vec![], flip: false, ties: vec![], strung: false };
    let a = Print { parts: vec![part("splitter", 0, 0, 1), part("boiler", 2, 0, 0), part("steam-engine", 0, 3, 1), part("transport-belt", 5, 1, 2)], w: 6, h: 6, ..Default::default() };
    let mut b = a.clone();
    for _ in 0..4 { b.turn(p, false); } assert_eq!(a.parts, b.parts);
    b.turn(p, false); b.turn(p, true); assert_eq!(a.parts, b.parts);
    for v in [true, false] { b.flip(p, v); assert_ne!(a.parts, b.parts); b.flip(p, v); assert_eq!(a.parts, b.parts); }
}

#[test]
fn the_research_queue_runs_in_order() {
    let mut s = Session::new(include_str!("../data/base.json"), 1).unwrap();
    let t = |s: &Session, id: &str| s.g.p.techs.iter().position(|t| t.id == id).unwrap();
    let pack = t(&s, "automation-science-pack");
    for k in ["electronics", "steam-power"] { let k = t(&s, k); s.g.finish_tech(k); }
    s.g.finish_tech(pack);
    let (a, b, c) = (t(&s, "logistics"), t(&s, "logistic-science-pack"), t(&s, "logistics-2"));
    assert!(!s.g.can_queue(c));
    for k in [a, b, c] { s.ui.press(&mut s.g, Act::StartResearch(k), Mouse::Left); }
    s.run(1);
    assert_eq!((s.g.s.player.plans.queue.clone(), s.g.s.research.current), (vec![a, b, c], Some(a)));
    s.g.finish_tech(a); s.run(1);
    assert_eq!(s.g.s.research.current, Some(b));
    s.g.dequeue(b); s.run(1);
    assert_eq!((s.g.s.player.plans.queue.len(), s.g.s.research.current), (0, None));
}

#[test]
fn graphs_count_what_was_made_and_used() {
    let mut s = field();
    let gear = s.g.p.recipe_for(s.g.p.item("iron-gear-wheel")).unwrap();
    s.run(3);
    s.g.craft(gear, 5);
    s.run(360);
    let h = &s.g.s.player.history;
    let (g, i) = (s.g.p.item("iron-gear-wheel"), s.g.p.item("iron-plate"));
    assert!(h.made.totals(1).contains(&(g, 5)) && h.used.totals(1).contains(&(i, 10)), "{:?} {:?}", h.made.totals(1), h.used.totals(1));
}

#[test]
fn every_window_draws_and_escape_opens_the_menu() {
    let mut s = field();
    for k in ["e", "e", "t", "t", "p", "p", "b", "b", "m", "m", "tab", "tab", "l", "l", "escape", "escape"] { key(&mut s, k); s.frame(); }
    assert_eq!(s.ui.open, Open::None);
    ev(&mut s, r#"[{"t":"key_down","key":"escape"}]"#);
    assert_eq!(s.ui.open, Open::Menu);
    press(&mut s, |a| a == Act::Menu(millwright::menu::Menu::Go(Open::Help)), false);
    assert_eq!(s.ui.open, Open::Help);
}

fn put(s: &mut Session, e: &str, x: i32, y: i32, dir: u8) -> u32 { let (tx, ty) = s.g.s.player.tile(); let p = s.g.p.clone(); let id = s.g.s.world.place_raw(&p, p.ent(e), tx + x, ty + y, dir); s.g.s.world.version += 1; s.g.refresh(); id }
fn press(s: &mut Session, f: impl Fn(Act) -> bool, right: bool) {
    let r = s.ui.scene(&s.g).iter().rev().find_map(|e| match e { Elem::Slot { r, act, .. } | Elem::Button { r, act, .. } | Elem::Tab { r, act, .. } | Elem::Glyph { r, act, .. } if f(*act) => Some(*r), _ => None }).expect("nothing to press");
    let b = if right { "right" } else { "left" };
    s.event(&Event::Move { x: r.x + r.w / 2, y: r.y + r.h / 2, ticks: 1 }); s.event(&Event::Down { button: b.into() }); s.run(1); s.event(&Event::Up { button: b.into() });
}
/// Items by name on a column of belts running up from `y`.
fn riding(s: &Session, x: i32, ys: std::ops::Range<i32>) -> std::collections::BTreeMap<String, usize> { let mut m = std::collections::BTreeMap::new(); for y in ys { if let Some(e) = at(s, x, y) { for t in &e.tracks { for l in &t.lanes { for i in l { *m.entry(s.g.p.items[i.0 as usize].id.clone()).or_insert(0) += 1; } } } } } m }

#[test]
fn a_splitter_set_in_its_window_sorts_and_undo_brings_the_old_setting_back() {
    let mut s = field();
    let id = put(&mut s, "splitter", 2, 0, 0);
    for x in [2, 3] { for y in 1..4 { put(&mut s, "transport-belt", x, y, 0); } for y in -6..0 { put(&mut s, "transport-belt", x, y, 0); } }
    click(&mut s, &[], "left", 2, 0);
    assert_eq!(s.ui.open, Open::Entity(id));
    press(&mut s, |a| a == Act::Side(1, 1), false);
    press(&mut s, |a| a == Act::Sieve(0), false);
    let iron = s.g.p.item("iron-plate");
    for k in "iron plate".chars() { if s.ui.field.is_none() { key(&mut s, "ctrl+f"); } key(&mut s, &if k == ' ' { "space".to_string() } else { k.to_string() }); }
    press(&mut s, |a| a == Act::Choose(iron), false);
    let set = s.g.s.world.get(id).unwrap().setup.clone();
    assert_eq!((set.prio, set.filters), ([0, 1], vec![iron]));
    key(&mut s, "e"); key(&mut s, "e"); if s.ui.open != Open::None { key(&mut s, "e"); }
    let (tx, ty) = s.g.s.player.tile();
    let copper = s.g.p.item("copper-plate");
    for x in [2, 3] { let b = s.g.s.world.id_at(tx + x, ty + 3); let t = &mut s.g.s.world.get_mut(b).unwrap().tracks[0]; for l in 0..2 { t.lanes[l] = vec![(iron, 200), (copper, 120), (iron, 40)]; } }
    s.run(200);
    assert_eq!(riding(&s, 2, -6..0).into_iter().collect::<Vec<_>>(), vec![("copper-plate".to_string(), 4)]);
    assert_eq!(riding(&s, 3, -6..0).into_iter().collect::<Vec<_>>(), vec![("iron-plate".to_string(), 8)]);
    key(&mut s, "ctrl+z");
    assert!(s.g.s.world.get(id).unwrap().setup.filters.is_empty());
}

#[test]
fn filters_and_limits_bind_machines_and_travel_with_copies() {
    let mut s = field();
    let from = put(&mut s, "steel-chest", 1, 2, 0); let ins = put(&mut s, "burner-inserter", 2, 2, 1); let to = put(&mut s, "iron-chest", 3, 2, 0);
    let p = s.g.p.clone();
    for (i, n) in [("iron-plate", 250), ("copper-plate", 100)] { s.g.insert(from, p.item(i), n, true); }
    s.g.insert(ins, p.item("coal"), 5, true);
    let copper = p.item("copper-plate");
    s.g.adjust(ins, |k| { k.filters = vec![copper]; k.except = true; });
    click(&mut s, &[], "left", 3, 2);
    press(&mut s, |a| a == Act::Limit, false);
    press(&mut s, |a| a == Act::Ent(SlotRef::Slot(1)), false);
    assert_eq!(s.g.s.world.get(to).unwrap().setup.limit, Some(1));
    key(&mut s, "e");
    s.run(60 * 200);
    let got: Vec<_> = s.g.s.world.get(to).unwrap().slots.iter().filter(|s| s.n > 0).copied().collect();
    assert_eq!(got, vec![Stack::new(p.item("iron-plate"), 100)]);
    // The settings are copied to another of the same kind, and into a blueprint.
    let other = put(&mut s, "inserter", 2, 4, 1);
    click(&mut s, &["shift"], "right", 2, 2); click(&mut s, &["shift"], "left", 2, 4);
    assert!(s.g.s.world.get(other).unwrap().setup.except);
    // Out of reach nothing is pasted, and the game says so.
    let far = put(&mut s, "inserter", 14, 4, 1);
    click(&mut s, &["shift"], "left", 14, 4);
    assert!(!s.g.s.world.get(far).unwrap().setup.except && s.g.messages.iter().any(|m| m.0 == "Too far away to reach"), "{:?}", s.g.messages);
    key(&mut s, "ctrl+c"); drag(&mut s, &[], "left", &[(1, 2), (3, 2)]);
    assert_eq!(s.g.held_print().unwrap().parts.iter().filter(|g| !g.set.setup.plain()).count(), 2);
}

#[test]
fn the_tree_scrolls_and_a_far_goal_queues_what_it_needs() {
    let mut s = field();
    for t in 0..s.g.p.techs.len() { let k = &s.g.p.techs[t]; if k.trigger.is_none() { s.g.s.research.done[t] = false; } }
    let (w, z) = (s.ui.tech_pan, s.ui.zoom);
    key(&mut s, "t");
    s.event(&Event::Move { x: 800, y: 400, ticks: 1 });
    s.event(&Event::Scroll { up: false }); assert!(s.ui.tech_pan.1 < w.1); assert_eq!(s.ui.zoom, z);
    key(&mut s, "pagedown"); key(&mut s, "right"); assert!(s.ui.tech_pan.0 < 0);
    s.event(&Event::Down { button: "left".into() }); s.event(&Event::Move { x: 1000, y: 700, ticks: 2 }); s.event(&Event::Up { button: "left".into() });
    for _ in 0..200 { s.event(&Event::Scroll { up: false }); }
    let low = s.ui.tech_pan.1; key(&mut s, "down"); assert_eq!(s.ui.tech_pan.1, low);
    let goal = s.g.p.techs.iter().position(|t| t.id == "automation-2").unwrap();
    s.ui.tech = goal;
    press(&mut s, |a| a == Act::StartResearch(goal), false);
    let q = s.g.s.player.plans.queue.clone();
    assert!(q.len() > 1 && *q.last().unwrap() == goal, "{q:?}");
    for (i, t) in q.iter().enumerate() { for r in &s.g.p.techs[*t].prereqs { assert!(s.g.s.research.done[*r] || q[..i].contains(r)); } }
}

#[test]
fn control_a_replaces_a_search_and_letting_go_of_a_rock_says_so() {
    let mut s = field();
    key(&mut s, "e"); key(&mut s, "ctrl+f");
    for k in ["g", "e", "ctrl+a", "b", "o"] { key(&mut s, k); }
    assert_eq!(s.ui.search, "bo");
    key(&mut s, "ctrl+a"); key(&mut s, "backspace"); assert_eq!(s.ui.search, "");
    key(&mut s, "escape"); key(&mut s, "escape");
    put(&mut s, "rock", 2, 1, 0);
    let p = px(&s, 2, 1);
    s.event(&Event::Move { x: p.0, y: p.1, ticks: 1 });
    s.event(&Event::Down { button: "right".into() }); s.run(100); assert!(s.g.s.player.mine_prog > 0); s.event(&Event::Up { button: "right".into() }); s.run(1);
    assert!(s.g.messages.iter().any(|m| m.0.starts_with("Stopped mining the rock at ")), "{:?}", s.g.messages);
    assert!(at(&s, 2, 1).is_some());
}

#[test]
fn long_production_lists_scroll_to_the_last_item() {
    let mut s = field();
    s.run(3);
    for i in 0..40 { s.g.s.stats.machine_made[i] += 100 - i as u64; }
    s.run(120);
    key(&mut s, "p");
    let seen = |s: &Session| -> Vec<Id> { s.ui.scene(&s.g).iter().filter_map(|e| match e { Elem::Slot { act: Act::Only(i), .. } => Some(*i), _ => None }).collect() };
    let first = seen(&s); assert_eq!(first.len(), 16);
    s.event(&Event::Move { x: 300, y: 400, ticks: 1 });
    for _ in 0..30 { s.event(&Event::Scroll { up: false }); }
    assert!(seen(&s).contains(&39)); assert!(!seen(&s).contains(&first[0]));
    for _ in 0..12 { s.event(&Event::Scroll { up: true }); }
    assert_eq!(seen(&s), first);
}

#[test]
fn modules_travel_with_copies_and_missing_ones_are_named() {
    let mut s = field();
    let p = s.g.p.clone();
    let (tx, ty) = s.g.s.player.tile();
    let a = s.g.s.world.place_raw(&p, p.ent("assembling-machine-3"), tx - 6, ty - 4, 0);
    s.g.s.world.version += 1; s.g.refresh();
    s.g.set_recipe(a, Some(p.recipe("electronic-circuit")));
    let fast = p.item("speed-module-3");
    assert_eq!(s.g.insert(a, fast, 3, true), 3);
    give(&mut s.g, "assembling-machine-3", 1); give(&mut s.g, "speed-module-3", 1);
    key(&mut s, "ctrl+c");
    drag(&mut s, &[], "left", &[(-6, -4), (-4, -2)]);
    click(&mut s, &[], "left", 3, -3);
    assert_eq!(ghost(&s, 3, -3).unwrap().mods, vec![fast; 3]);
    key(&mut s, "q"); hold(&mut s, "assembling-machine-3");
    click(&mut s, &[], "left", 3, -3);
    let id = at(&s, 3, -3).unwrap().id;
    assert_eq!(at(&s, 3, -3).unwrap().mods.iter().filter(|m| m.n > 0).count(), 1);
    assert_eq!(s.g.lacks(id), vec![fast; 2]);
    assert!(s.g.messages.iter().any(|m| m.0 == "Assembling machine 3 needs 2 x speed module 3"), "{:?}", s.g.messages);
    // Filled by hand, it asks for nothing more.
    s.g.insert(id, fast, 2, true); s.run(2);
    assert!(s.g.lacks(id).is_empty());
}

#[test]
fn the_first_rocket_brings_a_victory_window() {
    let mut s = field();
    let p = s.g.p.clone();
    let (tx, ty) = s.g.s.player.tile();
    let id = s.g.s.world.place_raw(&p, p.ent("rocket-silo"), tx + 2, ty - 4, 0);
    s.g.s.world.version += 1; s.g.refresh();
    s.g.s.world.get_mut(id).unwrap().phase = Game::PARTS;
    s.g.insert(id, p.item("satellite"), 1, true);
    s.g.s.world.place_raw(&p, p.ent("cargo-landing-pad"), tx - 14, ty - 4, 0);
    click(&mut s, &[], "left", 5, 0);
    let r = s.ui.scene(&s.g).into_iter().find_map(|e| match e { Elem::Button { r, act: Act::Launch, .. } => Some(r), _ => None }).unwrap();
    s.event(&Event::Move { x: r.x + 9, y: r.y + 9, ticks: 2 });
    s.event(&Event::Down { button: "left".into() }); s.event(&Event::Up { button: "left".into() });
    assert_eq!(s.g.s.stats.rockets, 1);
    s.run(200); assert!(s.ui.open == Open::None);
    s.run(150); assert!(s.ui.open == Open::Victory);
    key(&mut s, "e"); s.run(400); assert!(s.ui.open == Open::None);
}

#[test]
fn recipes_for_one_product_look_different() {
    let s = field();
    let p = &s.g.p;
    let of: Vec<_> = ["basic-oil-processing", "advanced-oil-processing", "light-oil-cracking"].iter().map(|r| millwright::windows::recipe_art(p, p.recipe(r), 32).px).collect();
    assert!(of[0] != of[1] && of[1] != of[2] && of[0] != of[2]);
}

#[test]
fn q_after_the_last_one_is_placed_leaves_the_hand_empty() {
    let mut s = field();
    let i = s.g.p.item("steel-furnace");
    s.g.s.player.hand = Stack::new(i, 1);
    click(&mut s, &[], "left", 3, 3);
    assert_eq!((name(&s, 3, 3).as_str(), s.g.s.player.hand.n), ("steel-furnace", 0));
    s.g.s.player.hand_dir = 1;
    key(&mut s, "q");
    assert_eq!((s.g.s.player.tool, s.g.s.player.hand.n), (Tool::None, 0));
    key(&mut s, "q");
    assert_ne!(s.g.s.player.tool, Tool::None);
    assert_eq!(s.g.s.player.hand_dir, 1, "a furnace has no direction to copy");
}

#[test]
fn a_stack_taken_in_hand_leaves_its_place_empty_until_it_is_put_back() {
    let mut s = field();
    let order: Vec<Id> = s.g.s.player.inv.iter().filter(|x| x.n > 0).map(|x| x.item).collect();
    s.g.s.player.pick_up(1, order[1], s.g.s.player.inv[1].n);
    s.run(5);
    assert_eq!(s.g.s.player.inv[1].n, 0);
    assert_eq!(s.g.s.player.inv[2].item, order[2]);
    key(&mut s, "q");
    s.run(5);
    assert_eq!(s.g.s.player.inv.iter().filter(|x| x.n > 0).map(|x| x.item).collect::<Vec<_>>(), order);
}

#[test]
fn a_refusal_names_what_is_wrong() {
    let mut s = field();
    hold(&mut s, "stone-furnace");
    click(&mut s, &[], "left", 3, 3);
    key(&mut s, "q");
    hold(&mut s, "coal");
    click(&mut s, &["ctrl"], "left", 3, 3);
    key(&mut s, "q");
    let id = at(&s, 3, 3).unwrap().id;
    let wood = s.g.p.item("wood");
    assert_eq!(s.g.why_not(id, wood), "Wood does not go in the stone furnace: its fuel slot already holds coal");
    hold(&mut s, "iron-chest");
    let q = px(&s, 3, 3);
    s.event(&Event::Move { x: q.0, y: q.1, ticks: 2 });
    assert_eq!(s.g.problem_text().unwrap(), "Something is in the way: stone furnace");
}

#[test]
fn dragging_a_belt_sideways_says_why_nothing_follows() {
    let mut s = field();
    let said = |s: &Session| s.g.messages.iter().any(|m| m.0.starts_with("Belts are laid only"));
    s.g.s.player.hand_dir = 1;
    hold(&mut s, "transport-belt");
    drag(&mut s, &[], "left", &[(-3, 4), (4, 4)]);
    assert!(!said(&s) && name(&s, 4, 4) == "transport-belt");
    drag(&mut s, &[], "left", &[(-3, 2), (-3, -4)]);
    assert!(said(&s) && at(&s, -3, -2).is_none());
}

#[test]
fn what_is_taken_from_a_chest_is_counted_once_an_item() {
    let mut s = field();
    hold(&mut s, "iron-chest");
    click(&mut s, &[], "left", 3, 3);
    let (id, coal) = (at(&s, 3, 3).unwrap().id, s.g.p.item("coal"));
    assert_eq!(s.g.insert(id, coal, 120, true), 120);
    key(&mut s, "q");
    click(&mut s, &["ctrl"], "left", 3, 3);
    assert!(s.g.messages.iter().any(|m| m.0 == "Took 120 coal (now 220)"), "{:?}", s.g.messages);
}

#[test]
fn floors_can_be_undone_and_landfill_says_it_stays() {
    let mut s = field();
    let (tx, ty) = s.g.s.player.tile();
    let c = s.g.p.item("concrete");
    give(&mut s.g, "concrete", 20);
    hold(&mut s, "concrete");
    drag(&mut s, &[], "left", &[(3, 3), (7, 3)]);
    let laid = s.g.s.world.floor.len();
    assert!(laid >= 8, "{laid}");
    // Undoing marks the floor to be taken up, doing it again takes the marks off, and so it works from far away too.
    key(&mut s, "ctrl+z");
    assert_eq!((s.g.s.world.floor.len(), s.g.s.player.plans.lifts.len()), (laid, laid));
    let x = s.g.s.player.x; s.g.s.player.x += 60 * T;
    key(&mut s, "ctrl+y");
    assert_eq!(s.g.s.player.plans.lifts.len(), 0);
    s.g.s.player.x = x;
    assert_eq!(s.g.s.player.count(c) + s.g.s.player.hand.n, 20 - laid as u32);
    drag(&mut s, &[], "right", &[(3, 3), (7, 3)]);
    assert_eq!(s.g.s.world.floor.len(), 0);
    let i = World::ix(tx + 5, ty + 5).unwrap(); s.g.s.world.water[i] = true;
    give(&mut s.g, "landfill", 5);
    key(&mut s, "q");
    hold(&mut s, "landfill");
    click(&mut s, &[], "left", 5, 5);
    assert!(!s.g.s.world.water[i]);
    key(&mut s, "ctrl+z");
    assert!(!s.g.s.world.water[i] && s.g.messages.iter().any(|m| m.0.contains("landfill")));
}

#[test]
fn a_long_wall_stops_a_walker_and_a_corner_lets_them_round() {
    let mut s = field();
    let start = (s.g.s.player.x, s.g.s.player.y);
    for x in -9..=9 { put(&mut s, "iron-chest", x, 3, 0); }
    s.event(&Event::KeyDown { key: "s".into() }); s.run(60); s.event(&Event::KeyUp { key: "s".into() });
    assert_eq!(s.g.s.player.x, start.0);
    let mut s = field();
    put(&mut s, "iron-chest", 0, 3, 0);
    s.g.s.player.x += T / 3;
    s.event(&Event::KeyDown { key: "s".into() }); s.run(120); s.event(&Event::KeyUp { key: "s".into() });
    assert!(s.g.s.player.y > start.1 + 5 * T);
}

#[test]
fn a_pipe_is_not_turned_to_join_another_fluid() {
    let mut s = field();
    let a = put(&mut s, "pipe-to-ground", 3, 3, 1);
    let b = put(&mut s, "pipe-to-ground", 3, 2, 3);
    let (w, o) = (s.g.p.water, s.g.p.item("light-oil"));
    s.g.s.world.get_mut(a).unwrap().fl[0] = (w, 50_000); s.g.s.world.get_mut(b).unwrap().fl[0] = (o, 50_000);
    s.g.s.world.version += 1; s.run(3);
    s.g.rotate_entity(b, true); s.run(2);
    assert_eq!(s.g.s.world.get(b).unwrap().dir, 2, "nothing to join yet");
    s.g.rotate_entity(a, true); s.run(2);
    let e = s.g.s.world.get(a).unwrap();
    let held: Vec<_> = [a, b].iter().map(|i| s.g.s.world.get(*i).unwrap().fl[0]).filter(|f| f.1 > 0).map(|f| f.0).collect();
    assert!(e.dir == 1 || held.len() < 2, "{} {held:?}", e.dir);
}

#[test]
fn a_machine_names_what_it_waits_for() {
    let mut s = field();
    let id = put(&mut s, "assembling-machine-2", 3, 3, 0);
    put(&mut s, "small-electric-pole", 5, 3, 0);
    let r = s.g.p.recipe("electronic-circuit"); s.g.set_recipe(id, Some(r));
    s.run(5);
    let t = s.g.status_text(s.g.s.world.get(id).unwrap());
    assert!(t.contains("copper cable") && t.contains("iron plate"), "{t}");
}

#[test]
fn everything_that_can_be_built_draws_in_hand_and_as_a_window() {
    let s = field();
    let items: Vec<Id> = (0..s.g.p.items.len() as Id).filter(|i| { let q = &s.g.p.items[*i as usize]; q.place.is_some() || q.floor > 0 || q.fills }).collect();
    for i in items {
        let mut s2 = field();
        let id = s2.g.p.items[i as usize].id.clone();
        give(&mut s2.g, &id, 1);
        hold(&mut s2, &id);
        for turn in 0..4 { let at = px(&s2, 3, 3); s2.event(&Event::Move { x: at.0, y: at.1, ticks: 1 }); s2.frame(); if turn < 3 { key(&mut s2, "r"); } }
        click(&mut s2, &[], "left", 3, 3); key(&mut s2, "q");
        s2.run(3); s2.frame();
        click(&mut s2, &[], "left", 3, 3); s2.run(2); s2.frame();
    }
}

#[test]
fn pumps_and_tanks_say_what_is_not_connected() {
    let mut s = field();
    let id = put(&mut s, "pump", 3, 3, 1);
    put(&mut s, "small-electric-pole", 3, 5, 0);
    put(&mut s, "solar-panel", 4, 6, 0);
    let say = |s: &mut Session, id: u32| { s.run(2); s.g.status_text(s.g.s.world.get(id).unwrap()) };
    assert_eq!(say(&mut s, id), "Neither end is connected");
    put(&mut s, "pipe", 5, 3, 0);
    assert_eq!(say(&mut s, id), "Its intake is not connected");
    put(&mut s, "pipe", 2, 3, 0);
    assert!(!say(&mut s, id).contains("connected"));
    let tank = put(&mut s, "storage-tank", -6, 3, 0);
    assert_eq!(say(&mut s, tank), "Not connected to anything");
}

#[test]
fn requests_are_set_typed_pasted_and_brought() {
    let mut s = field();
    let port = put(&mut s, "roboport", 4, -6, 0);
    let ask = put(&mut s, "requester-chest", 2, 0, 0);
    let from = put(&mut s, "passive-provider-chest", -8, 5, 0);
    let mach = put(&mut s, "assembling-machine-2", -5, -3, 0);
    s.g.s.world.get_mut(port).unwrap().energy = 100_000_000;
    // Robots go in with a control click, like anything else.
    give(&mut s.g, "logistic-robot", 5); hold(&mut s, "logistic-robot");
    click(&mut s, &["ctrl"], "left", 5, -4);
    assert_eq!(s.g.s.world.get(port).unwrap().slots[0].n, 5);
    key(&mut s, "q");
    let gear = s.g.p.item("iron-gear-wheel"); let plate = s.g.p.item("iron-plate");
    assert_eq!(s.g.insert(from, gear, 80, true), 80);
    // Choose an item in the window, then type how many.
    click(&mut s, &[], "left", 2, 0);
    press(&mut s, |a| a == Act::Ask(0, 0), false);
    key(&mut s, "ctrl+f"); for k in "gear".chars() { key(&mut s, &k.to_string()); }
    press(&mut s, |a| a == Act::Choose(gear), false);
    assert_eq!(s.g.s.world.get(ask).unwrap().setup.asks, vec![(gear, s.g.p.stack(gear))]);
    key(&mut s, "3"); key(&mut s, "0");
    assert_eq!(s.g.s.world.get(ask).unwrap().setup.asks, vec![(gear, 30)]);
    // E closes the window although a number was being typed.
    key(&mut s, "e");
    assert_eq!(s.ui.open, Open::None);
    s.run(1800);
    // A robot carries four and always flies full, so there may be up to three too many.
    assert_eq!(s.g.s.world.get(ask).unwrap().slots.iter().map(|k| k.n).sum::<u32>(), 32);
    // A machine's settings pasted on it ask for what the machine uses in half a minute: 0.75 gears of 2 plates in 0.5 s.
    let r = s.g.p.recipe("iron-gear-wheel");
    s.g.set_recipe(mach, Some(r));
    click(&mut s, &["shift"], "right", -4, -2);
    click(&mut s, &["shift"], "left", 2, 0);
    assert_eq!(s.g.s.world.get(ask).unwrap().setup.asks, vec![(plate, 90)]);
    key(&mut s, "ctrl+z");
    assert_eq!(s.g.s.world.get(ask).unwrap().setup.asks, vec![(gear, 30)]);
    // The right button takes a request off.
    click(&mut s, &[], "left", 2, 0);
    press(&mut s, |a| a == Act::Ask(0, 0), true);
    assert!(s.g.s.world.get(ask).unwrap().setup.asks.is_empty());
}

#[test]
fn a_splitter_goes_straight_onto_a_belt() {
    let mut s = field();
    for y in -3..4 { put(&mut s, "transport-belt", 2, y, 2); }
    give(&mut s.g, "splitter", 1);
    s.g.s.player.hand_dir = 2;
    hold(&mut s, "splitter");
    let had = s.g.s.player.count(s.g.p.item("transport-belt"));
    let m = { let (a, b) = (px(&s, 2, 0), px(&s, 3, 0)); ((a.0 + b.0) / 2, a.1) };
    s.event(&Event::Move { x: m.0, y: m.1, ticks: 2 });
    s.event(&Event::Down { button: "left".into() }); s.run(1); s.event(&Event::Up { button: "left".into() });
    assert_eq!((name(&s, 2, 0), name(&s, 3, 0)), ("splitter".to_string(), "splitter".to_string()));
    assert_eq!(s.g.s.player.count(s.g.p.item("transport-belt")), had + 1);
    // Undoing it marks the splitter and says so.
    key(&mut s, "ctrl+z");
    assert!(s.g.messages.iter().any(|m| m.0.contains("to be mined")));
}

#[test]
fn an_idle_inserter_says_which_end_is_at_fault() {
    let mut s = field();
    let i = put(&mut s, "inserter", 2, 0, 1);
    put(&mut s, "small-electric-pole", 2, 1, 0);
    let say = |s: &mut Session, id: u32| { s.run(5); s.g.s.world.get_mut(id).unwrap().status = millwright::world::Status::Idle; s.g.status_text(s.g.s.world.get(id).unwrap()) };
    assert_eq!(say(&mut s, i), "Idle: nothing stands where it picks up");
    let c = put(&mut s, "wooden-chest", 1, 0, 0);
    assert_eq!(say(&mut s, i), "Idle: the wooden chest has nothing to take");
    put(&mut s, "stone-furnace", 3, 0, 0);
    let w = s.g.p.item("wooden-chest");
    s.g.s.world.get_mut(c).unwrap().slots[0] = millwright::world::Stack::new(w, 1);
    assert_eq!(say(&mut s, i), "Idle: the stone furnace needs nothing that is on offer");
}

#[test]
fn a_blocked_inserter_and_a_silent_ghost_speak_up() {
    let mut s = field();
    let i = put(&mut s, "inserter", 2, 0, 1);
    let say = |s: &Session| s.g.status_text(s.g.s.world.get(i).unwrap());
    s.g.s.world.get_mut(i).unwrap().status = millwright::world::Status::OutputFull;
    assert_eq!(say(&s), "Nothing stands where it drops, and an item lies there already");
    put(&mut s, "wooden-chest", 3, 0, 0);
    assert_eq!(say(&s), "Waiting: the wooden chest takes no more of this");
    // A filter that lets nothing through is named, not the machine it feeds.
    let c = put(&mut s, "wooden-chest", 1, 0, 0);
    let (w, g) = (s.g.p.item("wooden-chest"), s.g.p.item("iron-gear-wheel"));
    s.g.s.world.get_mut(c).unwrap().slots[0] = millwright::world::Stack::new(w, 1);
    { let e = s.g.s.world.get_mut(i).unwrap(); e.status = millwright::world::Status::Idle; e.setup.filters = vec![g]; }
    assert_eq!(say(&s), "Idle: its filter lets through nothing that is on offer");
    // Built from an empty quickbar slot: a ghost, and it says so.
    s.g.s.player.tool = Tool::Ghost(s.g.p.item("lab"));
    click(&mut s, &[], "left", -4, 0);
    assert!(ghost(&s, -4, 0).is_some());
    assert!(s.g.messages.iter().any(|m| m.0 == "You have no lab: only planned it, as a ghost"));
}

#[test]
fn control_and_shift_put_a_technology_first() {
    let mut s = field();
    for t in 0..s.g.p.techs.len() { let k = &s.g.p.techs[t]; if k.trigger.is_none() { s.g.s.research.done[t] = false; } }
    let t = |s: &Session, n: &str| s.g.p.techs.iter().position(|t| t.id == n).unwrap();
    let (a, b) = (t(&s, "stone-wall"), t(&s, "gun-turret"));
    s.g.s.player.plans.queue = vec![a]; s.run(2);
    assert_eq!(s.g.s.research.current, Some(a));
    s.ui.shift = true; s.ui.ctrl = true;
    s.ui.show(Open::Tech); s.ui.tech = b; s.ui.show_tech(&s.g.p.clone());
    s.run(1);
    let r = s.ui.scene(&s.g).iter().rev().find_map(|e| match e { Elem::TechCard { r, t, .. } if *t == b => Some(*r), _ => None }).unwrap();
    s.event(&Event::Move { x: r.x + r.w / 2, y: r.y + r.h / 2, ticks: 1 });
    s.event(&Event::Down { button: "left".into() }); s.event(&Event::Up { button: "left".into() });
    s.run(2);
    assert_eq!((s.g.s.research.current, &s.g.s.player.plans.queue[..]), (Some(b), &[b, a][..]));
}

#[test]
fn an_underground_belt_pairs_when_both_ends_replace_belts() {
    let mut s = field();
    for y in -2..5 { put(&mut s, "transport-belt", 2, y, 2); }
    give(&mut s.g, "underground-belt", 2);
    hold(&mut s, "underground-belt"); s.g.s.player.hand_dir = 2;
    click(&mut s, &[], "left", 2, -1);
    click(&mut s, &[], "left", 2, 2);
    s.run(2);
    let (a, b) = (at(&s, 2, -1).unwrap(), at(&s, 2, 2).unwrap());
    assert_eq!((a.entrance, b.entrance, a.pair, b.pair), (true, false, b.id, a.id));
}

#[test]
fn a_full_inventory_is_the_reason_given_for_taking_nothing() {
    let mut s = field();
    let c = put(&mut s, "wooden-chest", 2, 0, 0);
    let (w, i) = (s.g.p.item("wood"), s.g.p.item("iron-gear-wheel"));
    s.g.s.world.get_mut(c).unwrap().slots[0] = millwright::world::Stack::new(i, 5);
    for k in s.g.s.player.inv.iter_mut() { *k = millwright::world::Stack::new(w, 100); }
    click(&mut s, &["ctrl"], "left", 2, 0);
    assert!(s.g.messages.iter().any(|m| m.0 == "Inventory is full: nothing taken from the wooden chest"));
}

#[test]
fn a_search_names_what_is_not_researched_yet() {
    let mut s = field();
    let r = s.g.p.recipe("repair-pack");
    s.g.s.research.enabled[r] = false;
    key(&mut s, "e"); key(&mut s, "ctrl+f"); for k in "repair".chars() { key(&mut s, &k.to_string()); }
    let says = |s: &Session, t: &str| s.ui.scene(&s.g).iter().any(|e| matches!(e, Elem::Label { text, .. } if text == t));
    assert!(says(&s, "Repair pack is not researched yet"));
    key(&mut s, "x"); key(&mut s, "q");
    assert!(says(&s, "Nothing by that name"));
}

#[test]
fn the_place_of_a_stack_in_hand_is_not_filled_by_other_things() {
    let mut s = field();
    let (belt, wood) = (s.g.p.item("transport-belt"), s.g.p.item("wood"));
    let p = s.g.p.clone();
    s.g.s.player.inv = vec![Stack::new(belt, 100), Stack::new(p.item("coal"), 50)];
    s.g.grab(belt);
    assert!(!s.g.s.player.fits(&p, &[(wood, 1)]));
    assert_eq!(s.g.s.player.add(&p, wood, 5), 0, "that place waits for the belts");
    s.g.put_hand_away();
    assert_eq!((s.g.s.player.hand.n, s.g.s.player.count(belt)), (0, 100));
    // With nowhere to go it stays in hand, and says so.
    s.g.s.player.hand = Stack::new(wood, 5);
    s.g.put_hand_away();
    assert_eq!(s.g.s.player.hand.n, 5);
    assert!(s.g.messages.iter().any(|m| m.0.starts_with("Inventory is full")));
}

#[test]
fn q_over_what_is_worn_leaves_the_hand_empty() {
    let mut s = field();
    give(&mut s.g, "heavy-armor", 2);
    let i = s.g.p.item("heavy-armor");
    s.g.grab(i);
    s.g.armor_click(false);
    assert_eq!(s.g.s.player.armor.get(), Some(i));
    key(&mut s, "q");
    // The slot beside the guns, at the bottom right.
    let (x, y) = (1240, 669);
    s.event(&Event::Move { x, y, ticks: 2 });
    key(&mut s, "q");
    assert_eq!(s.g.s.player.hand.get(), None);
}

#[test]
fn a_grenade_goes_with_the_right_button_and_a_body_opens_with_the_left() {
    let mut s = field();
    let i = s.g.p.item("grenade"); let p = s.g.p.clone(); s.g.s.player.add(&p, i, 20);
    hold(&mut s, "grenade");
    let n = s.g.s.player.hand.n;
    let q = (8, 0);
    click(&mut s, &[], "left", q.0, q.1);
    assert_eq!(s.g.s.player.hand.n, n, "the left button throws nothing");
    click(&mut s, &[], "right", q.0, q.1);
    assert_eq!(s.g.s.player.hand.n, n - 1);
    s.run(120);
    s.g.put_hand_away();
    let iron = s.g.p.item("iron-plate");
    let (x, y) = (s.g.s.player.x + 2 * T, s.g.s.player.y);
    s.g.s.combat.corpses.push(millwright::combat::Corpse { x, y, items: vec![Stack::new(iron, 40)], until: 1 << 40 });
    let q = (2, 0);
    click(&mut s, &[], "left", q.0, q.1);
    assert!(matches!(s.ui.open, Open::Body(..)), "{:?}", s.ui.open);
}
