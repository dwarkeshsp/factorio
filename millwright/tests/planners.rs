//! What the planners do beyond their plain use: other kinds of things to upgrade, filters turned round, floors along with things,
//! belts led under what is forced down, and new blueprints without their window.
mod common;
use common::*;
use millwright::{plans::*, session::*, sheets::*, ui::*};

fn becomes(s: &mut Session, from: &str, to: &str) -> bool {
    let p = s.g.p.clone();
    s.g.s.player.plans.upgrade_rules = vec![(p.item(from), Some(p.item(to)))];
    s.g.upgrade_for(p.ent(from)) == Some(p.ent(to))
}
#[test]
fn upgrades_reach_poles_signals_engines_and_undergrounds() {
    let mut s = field();
    for (a, b) in [("small-electric-pole", "medium-electric-pole"), ("rail-signal", "rail-chain-signal"), ("steam-engine", "steam-turbine"), ("steam-turbine", "steam-engine"), ("transport-belt", "fast-underground-belt"), ("underground-belt", "transport-belt"), ("steel-chest", "requester-chest")] { assert!(becomes(&mut s, a, b), "{a} to {b}"); }
    for (a, b) in [("transport-belt", "splitter"), ("big-electric-pole", "small-electric-pole"), ("inserter", "steel-chest"), ("assembling-machine-1", "chemical-plant")] { assert!(!becomes(&mut s, a, b), "{a} to {b}"); }
    // A blank one leaves some things alone.
    s.g.s.player.plans.upgrade_rules.clear();
    let p = s.g.p.clone();
    for id in ["burner-inserter", "bulk-inserter", "small-electric-pole", "iron-chest", "steel-furnace", "steam-engine", "express-transport-belt"] { assert_eq!(s.g.upgrade_for(p.ent(id)), None, "{id}"); }
}
#[test]
fn a_pole_a_signal_and_an_engine_are_exchanged_by_the_robots() {
    let mut s = field();
    let p = s.g.p.clone();
    let port = put(&mut s, "roboport", -8, 2, 0);
    s.g.s.world.get_mut(port).unwrap().energy = 100_000_000;
    s.g.insert(port, p.item("construction-robot"), 5, true);
    let chest = put(&mut s, "storage-chest", -4, 0, 0);
    for i in ["medium-electric-pole", "steam-turbine", "fast-underground-belt"] { s.g.insert(chest, p.item(i), 2, true); }
    put(&mut s, "small-electric-pole", 2, 0, 0); put(&mut s, "steam-engine", 4, 0, 0); put(&mut s, "transport-belt", 0, 4, 1); put(&mut s, "transport-belt", 3, 4, 1);
    s.g.s.player.plans.upgrade_rules = [("small-electric-pole", "medium-electric-pole"), ("steam-engine", "steam-turbine"), ("transport-belt", "fast-underground-belt")].iter().map(|k| (p.item(k.0), Some(p.item(k.1)))).collect();
    key(&mut s, "alt+u"); drag(&mut s, &[], "left", &[(-1, -1), (7, 5)]); key(&mut s, "q");
    s.run(2400);
    assert_eq!([name(&s, 2, 0), name(&s, 4, 0), name(&s, 0, 4), name(&s, 3, 4)], ["medium-electric-pole", "steam-turbine", "fast-underground-belt", "fast-underground-belt"]);
    assert_eq!((at(&s, 0, 4).unwrap().entrance, at(&s, 3, 4).unwrap().entrance), (true, false), "the two make a pair");
}
#[test]
fn the_right_button_turns_the_filters_round_and_control_shift_takes_floors_too() {
    let mut s = field();
    let p = s.g.p.clone();
    let wall = put(&mut s, "stone-wall", 2, 2, 0); let chest = put(&mut s, "iron-chest", 3, 2, 0);
    let t = s.g.s.player.tile();
    for x in 2..5 { s.g.s.world.floor.insert((t.0 + x, t.1 + 2), p.item("concrete")); }
    s.g.s.player.plans.decon_rules.only = vec![p.ent("stone-wall")];
    let marked = |s: &Session| (s.g.s.player.plans.decon.keys().copied().collect::<Vec<_>>(), s.g.s.player.plans.lifts.len());
    key(&mut s, "alt+d");
    drag(&mut s, &[], "right", &[(1, 1), (5, 3)]); assert_eq!(marked(&s), (vec![chest], 0));
    drag(&mut s, &["shift"], "left", &[(1, 1), (5, 3)]); assert_eq!(marked(&s), (vec![], 0));
    drag(&mut s, &[], "left", &[(1, 1), (5, 3)]); assert_eq!(marked(&s), (vec![wall], 0));
    key(&mut s, "ctrl+z");
    s.g.s.player.plans.decon_rules = Decon::default();
    drag(&mut s, &["ctrl", "shift"], "left", &[(1, 1), (5, 3)]); assert_eq!(marked(&s), (vec![wall, chest], 3));
}
#[test]
fn belts_go_below_what_is_forced_down_on_them() {
    let mut s = field();
    let p = s.g.p.clone();
    for x in 0..9 { put(&mut s, "transport-belt", x, 3, 1); }
    let (tx, ty) = s.g.s.player.tile();
    let pr = Print { w: 3, h: 3, parts: vec![Ghost { p: p.ent("assembling-machine-1"), x: 0, y: 0, dir: 0, entrance: true, set: Settings::default(), mods: vec![], flip: false, ties: vec![], strung: false }], ..Default::default() };
    assert!(s.g.place_print(&pr, tx + 3, ty + 2, 2, "Planned"));
    let u = |x: i32| ghost(&s, x, 3).map(|g| (p.ents[g.p as usize].id.clone(), g.entrance));
    assert_eq!((u(2), u(6)), (Some(("underground-belt".into(), true)), Some(("underground-belt".into(), false))));
    assert_eq!(ghost(&s, 1, 3), None);
    assert_eq!(s.g.s.player.plans.decon.len(), 5);
    s.g.undo();
    assert!(s.g.s.player.plans.decon.is_empty() && s.g.s.player.plans.ghosts.is_empty());
    // Too wide a thing for one pair: the belt is only cut.
    let far = Print { w: 9, h: 3, parts: (0..3).map(|k| Ghost { x: k * 3, ..pr.parts[0].clone() }).collect(), ..Default::default() };
    s.g.place_print(&far, tx + 1, ty + 2, 2, "Planned");
    assert!(s.g.s.player.plans.ghosts.values().all(|g| p.ents[g.p as usize].id == "assembling-machine-1"));
}
#[test]
fn a_new_blueprint_with_shift_skips_its_window() {
    let mut s = field();
    put(&mut s, "iron-chest", 2, 2, 0);
    key(&mut s, "alt+b"); drag(&mut s, &["shift"], "left", &[(1, 1), (3, 3)]);
    assert!(s.ui.open == Open::None && matches!(s.g.s.player.tool, Tool::Print(_)));
    key(&mut s, "q");
    key(&mut s, "alt+b"); drag(&mut s, &[], "left", &[(1, 1), (3, 3)]);
    assert!(s.ui.open == Open::Draft);
}
#[test]
fn the_deconstruction_planner_has_thirty_slots_for_floors() {
    let mut s = field();
    s.ui.show(Open::Planner(false)); show(&mut s, "decon");
    let n = s.ui.scene(&s.g).iter().filter_map(|e| e.target()).filter(|t| matches!(t.1, Act::Filter(k) if k >= 100)).count();
    assert_eq!(n, 30);
}
