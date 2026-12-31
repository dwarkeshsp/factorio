//! What a last round of play found: saving with Enter, trash slots, copies of what is being upgraded, modules put in by the planner, hints with the player's own keys.
mod common;
use common::*;
use millwright::{binding::*, library::Lib, menu::*, personal::Own, plans::*, session::*, sheets::*, standin, ui::*, world::*};

const ALL: Host = Host { saves: true, worlds: true, pause: true };
fn stacks(s: &Session, item: &str) -> u32 { s.g.s.player.count(s.g.p.item(item)) }
fn only(s: &mut Session, l: &[(&str, u32)]) { for k in &mut s.g.s.player.inv { *k = Stack::default(); } for (i, n) in l { give(&mut s.g, i, *n); } }
fn slot(s: &Session, f: impl Fn(Act) -> bool) -> (i32, i32) { let r = s.ui.scene(&s.g).iter().filter_map(|e| e.target()).find(|t| f(t.1)).expect("on the screen").0; (r.x + r.w / 2, r.y + r.h / 2) }
fn sweep(s: &mut Session, m: &str, a: (i32, i32), b: (i32, i32)) {
    s.event(&Event::Move { x: a.0, y: a.1, ticks: 1 }); s.event(&Event::KeyDown { key: m.into() }); s.event(&Event::Down { button: "left".into() }); s.run(1);
    s.event(&Event::Move { x: b.0, y: b.1, ticks: 4 }); s.event(&Event::Up { button: "left".into() }); s.event(&Event::KeyUp { key: m.into() }); s.run(1);
}
fn mods(s: &Session, e: u32) -> Vec<String> { s.g.s.world.get(e).unwrap().mods.iter().filter(|m| m.n > 0).map(|m| s.g.p.items[m.item as usize].id.clone()).collect() }
fn words(s: &Session) -> String { s.ui.scene(&s.g).iter().filter_map(|e| match e { Elem::Label { text, .. } => Some(text.clone()), _ => None }).collect::<Vec<_>>().join("\n") }

#[test]
fn enter_saves_under_the_name() {
    let mut s = field(); s.allow(ALL);
    key(&mut s, "escape"); press(&mut s, |a| a == Act::Menu(Menu::Go(Open::Files(true))), false);
    press(&mut s, |a| a == Act::Focus(Field::File), false); word(&mut s, "wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww"); key(&mut s, "enter");
    assert_eq!((s.ui.open, s.slots.len()), (Open::None, 1)); assert!(s.slots[0].name.ends_with("wwww"));
    // Without a click in the box it is the same.
    key(&mut s, "escape"); press(&mut s, |a| a == Act::Menu(Menu::Go(Open::Files(true))), false); show(&mut s, "long"); key(&mut s, "enter");
    assert_eq!(s.ui.open, Open::None);
}
#[test]
fn quick_transfers_go_to_the_trash_slots_while_they_are_open() {
    let mut s = field(); only(&mut s, &[("coal", 120), ("iron-plate", 10), ("piercing-rounds-magazine", 5)]);
    key(&mut s, "e"); press(&mut s, |a| a == Act::Own(Own::Page(1)), false);
    let at = |s: &Session, i: &str| s.g.s.player.inv.iter().position(|k| k.n > 0 && k.item == s.g.p.item(i)).unwrap();
    let trash = |s: &Session, i: &str| s.g.s.player.logi.trash.iter().filter(|k| k.n > 0 && k.item == s.g.p.item(i)).map(|k| k.n).sum::<u32>();
    let k = at(&s, "coal"); press_with(&mut s, &["shift"], "left", |a| a == Act::Inv(k)); assert_eq!((trash(&s, "coal"), stacks(&s, "coal")), (50, 70));
    let k = at(&s, "coal"); press_with(&mut s, &["ctrl"], "left", |a| a == Act::Inv(k)); assert_eq!((trash(&s, "coal"), stacks(&s, "coal")), (120, 0));
    let k = at(&s, "piercing-rounds-magazine"); press_with(&mut s, &["shift"], "left", |a| a == Act::Inv(k)); assert_eq!(trash(&s, "piercing-rounds-magazine"), 5, "whatever kind of thing it is"); show(&mut s, "trash");
    let k = s.g.s.player.inv.iter().position(|k| k.n == 0).unwrap(); press_with(&mut s, &["ctrl"], "left", |a| a == Act::Inv(k)); assert_eq!(stacks(&s, "iron-plate"), 10, "an empty slot moves nothing");
    // On the other pages it is about guns, as before.
    press(&mut s, |a| a == Act::Own(Own::Page(0)), false); let k = at(&s, "iron-plate"); press_with(&mut s, &["shift"], "left", |a| a == Act::Inv(k)); assert_eq!(trash(&s, "iron-plate"), 0);
}
#[test]
fn copies_follow_an_upgrade_order() {
    let mut s = field();
    let a = put(&mut s, "assembling-machine-2", 3, 3, 0); put(&mut s, "transport-belt", 0, 3, 1);
    let (one, three) = (s.g.p.item("speed-module"), s.g.p.item("speed-module-3")); s.g.s.world.get_mut(a).unwrap().mods[0] = Stack::new(one, 1);
    s.g.s.player.plans.upgrade_rules = [("assembling-machine-2", "assembling-machine-3"), ("transport-belt", "fast-transport-belt")].iter().map(|k| (s.g.p.item(k.0), Some(s.g.p.item(k.1))).into()).chain([(one, Some(three)).into()]).collect();
    drag_tool(&mut s, "alt+u", (-1, 2), (6, 6));
    assert_eq!(s.g.s.player.plans.upgrade.len(), 2);
    drag_tool(&mut s, "ctrl+c", (-1, 2), (6, 6));
    let pr = &s.g.s.player.plans.clips[0];
    let mut l: Vec<_> = pr.parts.iter().map(|g| (s.g.p.ents[g.p as usize].id.as_str(), g.mods.clone())).collect(); l.sort();
    assert_eq!(l, [("assembling-machine-3", vec![three]), ("fast-transport-belt", vec![])]);
}
fn drag_tool(s: &mut Session, k: &str, a: (i32, i32), b: (i32, i32)) { key(s, k); drag(s, &[], "left", &[a, b]); key(s, "q"); }
#[test]
fn the_upgrade_planner_puts_modules_in_free_slots() {
    let mut s = field();
    let (two, three) = (put(&mut s, "assembling-machine-2", 3, 3, 0), put(&mut s, "assembling-machine-3", 7, 3, 0));
    only(&mut s, &[("speed-module", 9), ("efficiency-module", 2)]);
    let ids = |s: &Session| (s.g.p.item("speed-module"), s.g.p.item("assembling-machine-3"));
    // The right slot of an empty pair takes a module, and only a module.
    let (m, host) = ids(&s);
    key(&mut s, "alt+u"); key(&mut s, "q");
    press(&mut s, |a| a == Act::Do(Glyph::Upgrade), true); press(&mut s, |a| a == Act::Rule(0, true), false);
    assert!(!s.ui.scene(&s.g).iter().any(|e| matches!(e, Elem::Slot { act: Act::Choose(i), .. } if s.g.p.items[*i as usize].module.is_none())));
    choose(&mut s, m);
    press(&mut s, |a| a == Act::Rule(0, true), false); press(&mut s, |a| a == Act::Most(0, 1), false); press(&mut s, |a| a == Act::Most(0, 1), false); show(&mut s, "module"); key(&mut s, "escape");
    if s.ui.open == Open::None { press(&mut s, |a| a == Act::Do(Glyph::Upgrade), true); }
    press(&mut s, |a| a == Act::Rule(0, true), false); press(&mut s, |a| a == Act::Host(0), false); choose(&mut s, host); show(&mut s, "rules");
    assert_eq!(s.g.s.player.plans.upgrade_rules, [Rule { from: None, to: Some(m), only: Some(s.g.p.ent("assembling-machine-3")), most: 2 }]);
    press(&mut s, |a| a == Act::Lib(Lib::TakeOwn(true)), false); assert_eq!(s.g.s.player.tool, Tool::Upgrade);
    drag(&mut s, &[], "left", &[(2, 2), (10, 6)]); key(&mut s, "q");
    assert_eq!((mods(&s, two).len(), mods(&s, three).len(), stacks(&s, "speed-module")), (0, 2, 7), "two in each, and only in the better machine");
    // Undone they come out again, and redone they go back.
    key(&mut s, "ctrl+z"); assert_eq!((mods(&s, three).len(), stacks(&s, "speed-module")), (0, 9));
    key(&mut s, "ctrl+y"); assert_eq!((mods(&s, three).len(), stacks(&s, "speed-module")), (2, 7));
    // A pair of modules together with one that fills, and what does not go in a machine.
    let e = s.g.p.item("efficiency-module"); let r = &mut s.g.s.player.plans.upgrade_rules; r.clear(); r.push((m, Some(e)).into()); r[0].most = 1; r.push(Rule { to: Some(m), ..Default::default() });
    drag_tool(&mut s, "alt+u", (2, 2), (10, 6));
    let l = mods(&s, three); assert_eq!((l.len(), l.iter().filter(|i| *i == "efficiency-module").count(), mods(&s, two).len()), (4, 1, 2));
}
#[test]
fn robots_put_in_and_take_out_what_the_planner_says() {
    let mut s = field();
    let q = put(&mut s, "roboport", 40, 6, 0); power(&mut s, q); let robot = s.g.p.item("construction-robot"); s.g.insert(q, robot, 5, true);
    let c = put(&mut s, "storage-chest", 45, 6, 0); let m = s.g.p.item("speed-module"); s.g.insert(c, m, 4, true);
    let e = put(&mut s, "assembling-machine-2", 34, 6, 0); s.run(2);
    s.g.s.player.plans.upgrade_rules = vec![Rule { to: Some(m), ..Default::default() }];
    let t = s.g.s.player.tile(); s.g.use_tool(Tool::Upgrade, false, (t.0 + 33, t.1 + 5), (t.0 + 38, t.1 + 9)); s.run(1500);
    assert_eq!((mods(&s, e).len(), held(&s, c, m)), (2, 2));
    s.g.undo(); s.run(1500); assert_eq!((mods(&s, e).len(), held(&s, c, m)), (0, 4));
}
#[test]
fn module_rules_go_through_strings_and_old_saves() {
    let mut s = field(); let p = s.g.p.clone();
    let l = vec![Rule { from: Some(p.item("speed-module")), to: Some(p.item("speed-module-2")), only: Some(p.ent("beacon")), most: 1 }, Rule { to: Some(p.item("productivity-module")), most: 3, ..Default::default() }, (p.item("inserter"), Some(p.item("fast-inserter"))).into()];
    let id = s.g.s.player.plans.file(Sheet::new(What::Upgrade(l.clone()), None));
    let t = s.g.export(id).unwrap(); let to = s.g.import(&t, None).unwrap();
    assert_eq!(s.g.s.player.plans.shelf[&to].what, What::Upgrade(l));
    assert_eq!(serde_json::from_str::<Pairs>("[[3,4],[5,null]]").unwrap(), [Rule::from((3, Some(4))), Rule::from((5, None))]);
}
#[test]
fn hints_name_the_keys_in_use() {
    let mut s = field();
    let of = |n: &str| CONTROLS.iter().position(|c| c.0 == n).unwrap() as u8;
    s.g.s.research.current = None;
    assert!(words(&s).contains("Press T for"));
    s.ui.more.bound.own = [("Technologies", "u"), ("Production", "ctrl+p"), ("Empty the hand, or pick a like one", "g"), ("Undo", "alt+z"), ("Walk left", "left"), ("Turn", ""), ("Get in or out", "n")].iter().map(|k| (of(k.0), k.1.to_string())).collect();
    let b = s.ui.more.bound.clone();
    for (t, to) in [("Technologies  T", "Technologies  U"), ("Undo  Ctrl+Z", "Undo  Alt+Z"), ("Copper wire  Alt+C", "Copper wire  Alt+C"), ("Map.  Drag or W A S D: move.  M or E: back", "Map.  Drag or W Left S D: move.  M or E: back"), ("A blueprint, R: turn.  Q: stop", "A blueprint, (no key): turn.  G: stop"), ("Enter: get in.  Shift+R", "N: get in.  Shift+R"), ("Enter a name", "Enter a name")] { assert_eq!(b.hint(t), to); }
    assert_eq!((b.named("W A S D").as_str(), b.named("Enter").as_str()), ("W Left S D", "N"));
    assert!(words(&s).contains("Press U for")); key(&mut s, "alt+d"); assert!(words(&s).contains("G: stop")); show(&mut s, "hints");
    s.ui.show(Open::Help); assert!(!words(&s).contains("Press T")); show(&mut s, "help");
}
#[test]
fn take_in_hand_never_puts_away() {
    let mut s = field();
    for (g, t, up) in [(Glyph::Upgrade, Tool::Upgrade, true), (Glyph::Decon, Tool::Decon, false)] {
        s.g.s.player.tool = t; press(&mut s, |a| a == Act::Do(g), true); assert_eq!(s.ui.open, Open::Planner(up));
        press(&mut s, |a| a == Act::Lib(Lib::TakeOwn(up)), false); assert_eq!((s.g.s.player.tool, s.ui.open), (t, Open::None));
    }
}
#[test]
fn a_sweep_with_shift_moves_every_stack_it_passes() {
    let mut s = field(); let c = put(&mut s, "steel-chest", 2, 0, 0);
    let l = ["coal", "copper-plate", "iron-ore", "iron-plate", "stone", "wood"]; only(&mut s, &l.map(|i| (i, 20)));
    s.ui.show(Open::Entity(c)); s.run(1); show(&mut s, "sweep0");
    let (a, b) = (slot(&s, |a| a == Act::Inv(0)), slot(&s, |a| a == Act::Inv(3))); sweep(&mut s, "shift", a, b); show(&mut s, "sweep");
    let kinds = |s: &Session| s.g.s.world.get(c).unwrap().slots.iter().filter(|k| k.n > 0).count();
    assert_eq!((kinds(&s), s.g.s.player.inv.iter().filter(|k| k.n > 0).count()), (4, 2), "the four slots it went over");
    assert!(s.g.s.player.inv[0].n > 0 && s.g.s.player.inv[1].n > 0 && !s.g.s.player.still, "and then the rest moves up");
    // Back again from the chest, past empty slots.
    let (a, b) = (slot(&s, |a| a == Act::Ent(SlotRef::Slot(0))), slot(&s, |a| a == Act::Ent(SlotRef::Slot(8)))); sweep(&mut s, "shift", a, b); assert_eq!(kinds(&s), 0);
    // Ctrl on the way over an empty slot does not empty the pockets.
    let (a, b) = (slot(&s, |a| a == Act::Inv(4)), slot(&s, |a| a == Act::Inv(8))); sweep(&mut s, "ctrl", a, b); assert_eq!(kinds(&s), 2);
}
#[test]
fn all_time_statistics_are_totals() {
    let mut s = field(); let i = s.g.p.item("iron-gear-wheel");
    s.g.s.stats.machine_made[i as usize] += 1234; s.run(1200);
    key(&mut s, "p"); let n = millwright::history::SPANS.len() - 1;
    press(&mut s, |a| a == Act::Span(n), false); show(&mut s, "all"); assert!(words(&s).lines().any(|l| l == "1.2k"), "{}", words(&s));
    press(&mut s, |a| a == Act::Span(1), false); assert!(!words(&s).lines().any(|l| l == "1.2k"));
}
#[test]
fn the_encyclopedia_opens_at_the_things_own_shelf() {
    let mut s = field(); s.ui.tab = 0;
    for id in ["rocket-silo", "grenade", "iron-chest", "plutonium-fuel-cell", "nuclear-fuel", "rail"] {
        let Some(i) = s.g.p.find_item(id) else { continue };
        s.g.s.player.quick[0] = Some(millwright::player::Link::Item(i)); s.ui.show(Open::None);
        press_with(&mut s, &["alt"], "left", |a| a == Act::Quick(0)); assert_eq!(s.ui.open, Open::Pedia(millwright::pedia::Topic::Item(i)));
        assert!(s.ui.scene(&s.g).iter().any(|e| matches!(e, Elem::Slot { act: Act::Pedia(millwright::pedia::Topic::Item(k)), mark: true, .. } if *k == i)), "{id} is in sight and marked"); show(&mut s, id);
        key(&mut s, "escape");
    }
}
#[test]
fn a_new_tag_shows_even_with_its_layer_off() {
    let mut s = field(); key(&mut s, "m"); press(&mut s, |a| a == Act::Layer(standin::TAGS), false); assert!(!s.ui.layer(standin::TAGS));
    click(&mut s, &[], "right", 4, 4); assert!(matches!(s.ui.open, Open::Tag(_))); assert!(s.ui.layer(standin::TAGS));
}
#[test]
fn windows_that_were_cut() {
    let mut s = field();
    for (k, id) in ["stone-furnace", "programmable-speaker", "oil-refinery", "big-electric-pole", "land-mine", "cargo-landing-pad", "rocket-silo", "small-lamp", "chemical-plant", "transport-belt"].iter().enumerate() {
        if !s.g.p.ents.iter().any(|e| e.id == *id) { continue; }
        let e = put(&mut s, id, 3, 2, 0); s.run(2); s.g.say("A long line about something that went wrong, to see where it stands beside a window that is open");
        s.ui.show(Open::Entity(e)); show(&mut s, &format!("w{k}")); s.ui.show(Open::None);
        s.g.s.world.remove(e); s.g.refresh();
    }
    let q = s.g.s.player.plans.file(Sheet::new(What::Print(Print { name: "x".into(), w: 1, h: 1, ..Default::default() }), None)); s.ui.open_sheet(&mut s.g, q); s.ui.more.params = true; show(&mut s, "params");
}
