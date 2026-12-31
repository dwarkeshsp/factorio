//! Plans laid over plans and over what is to go, books in books, blueprints that ask, and quick hand-overs that go on.
mod common;
use common::*;
use millwright::{library::Lib, plans::*, session::*, sheets::*, train_ui::Rail, circuits::Sig, ui::*};

fn lib(s: &mut Session, l: Lib) { press(s, |a| a == Act::Lib(l), false); }
fn part(id: &str, x: i32, y: i32) -> Ghost { Ghost { p: millwright::proto::Protos::base().ent(id), x, y, dir: 0, entrance: false, set: Settings::default(), mods: vec![], flip: false, ties: vec![], strung: false } }
fn file(s: &mut Session, parts: Vec<Ghost>, params: Vec<Param>, within: Option<usize>) -> usize { let mut d = Print { name: format!("p{}", parts[0].p), parts, params, ..Default::default() }; d.square(&s.g.p); s.g.s.player.plans.file(Sheet::new(What::Print(d), within)) }
fn ask(what: Asked, of: Option<(usize, usize)>) -> Param { Param { what, name: String::new(), of, var: String::new(), formula: String::new() } }
fn plans(s: &Session) -> usize { s.g.s.player.plans.ghosts.len() }
fn wheel(s: &mut Session, up: bool) { s.event(&Event::KeyDown { key: "shift".into() }); s.event(&Event::Scroll { up }); s.event(&Event::KeyUp { key: "shift".into() }); }

#[test]
fn what_is_marked_for_removal_does_not_block_a_blueprint() {
    let mut s = field();
    let c = put(&mut s, "iron-chest", 3, 3, 0);
    let a = file(&mut s, vec![part("stone-furnace", 0, 0)], vec![], None);
    s.g.s.player.tool = Tool::Print(a);
    click(&mut s, &[], "left", 3, 3); assert_eq!(plans(&s), 0, "a chest that stays is in the way");
    s.g.mark_one(c);
    click(&mut s, &[], "left", 3, 3); show(&mut s, "marked");
    assert_eq!(plans(&s), 1); assert!(s.g.s.player.plans.decon.contains_key(&c), "it still has to go");
    // Undone, only the plan goes.
    key(&mut s, "q"); key(&mut s, "ctrl+z"); assert_eq!(plans(&s), 0); assert!(s.g.s.player.plans.decon.contains_key(&c));
    // Neither do marked tracks and things under planned tracks.
    let g = part("rail", 0, 0); let (tx, ty) = s.g.s.player.tile();
    let q = millwright::rails::shape(0).odd; let even = |v: i32, o: i32| v - (v - o).rem_euclid(2);
    let r = Ghost { x: even(tx + 3, q.0), y: even(ty + 3, q.1), ..g };
    assert_eq!(s.g.fit(&r), Fit::Free); s.g.s.player.plans.decon.remove(&c); assert_eq!(s.g.fit(&r), Fit::Blocked);
}

#[test]
fn robots_build_where_the_marked_thing_was() {
    let mut s = field();
    let q = put(&mut s, "roboport", 8, 0, 0); power(&mut s, q);
    let i = s.g.p.item("construction-robot"); s.g.insert(q, i, 5, true);
    let give = put(&mut s, "passive-provider-chest", 8, 5, 0); let f = s.g.p.item("stone-furnace"); s.g.insert(give, f, 1, true); put(&mut s, "storage-chest", 10, 5, 0);
    let c = put(&mut s, "iron-chest", 3, 3, 0); s.g.mark_one(c); s.run(2);
    let a = file(&mut s, vec![part("stone-furnace", 0, 0)], vec![], None); s.g.s.player.tool = Tool::Print(a);
    click(&mut s, &[], "left", 3, 3); s.run(1500);
    assert_eq!(name(&s, 3, 3), "stone-furnace"); assert_eq!(plans(&s), 0);
}

#[test]
fn only_super_force_replaces_other_plans() {
    let mut s = field();
    let (a, b) = (file(&mut s, vec![part("iron-chest", 0, 0), part("iron-chest", 3, 0)], vec![], None), file(&mut s, vec![part("small-electric-pole", 0, 0), part("small-electric-pole", 1, 0)], vec![], None));
    s.g.s.player.tool = Tool::Print(a); click(&mut s, &[], "left", 0, 3); assert_eq!(plans(&s), 2);
    let first = s.g.s.player.plans.ghosts.values().next().unwrap().clone(); let t = s.g.s.player.tile();
    let at = (first.x - t.0, first.y - t.1); let chest = |s: &Session| ghost(s, at.0, at.1).map(|g| s.g.p.ents[g.p as usize].id.clone()).unwrap();
    s.g.s.player.tool = Tool::Print(b);
    click(&mut s, &[], "left", at.0, at.1); show(&mut s, "over"); assert_eq!((plans(&s), chest(&s)), (2, "iron-chest".into()), "nothing is laid and nothing lost");
    click(&mut s, &["shift"], "left", at.0, at.1); assert_eq!((plans(&s), chest(&s)), (3, "iron-chest".into()), "the rest goes round it");
    click(&mut s, &["ctrl", "shift"], "left", at.0, at.1); assert_eq!((plans(&s), chest(&s)), (3, "small-electric-pole".into()));
    // Another version of the same thing takes the place of a plan at once.
    let c = file(&mut s, vec![part("steel-chest", 0, 0)], vec![], None); s.g.s.player.tool = Tool::Print(c);
    let far = s.g.s.player.plans.ghosts.values().find(|g| s.g.p.ents[g.p as usize].id == "iron-chest").unwrap().clone(); let far = (far.x - t.0, far.y - t.1);
    click(&mut s, &[], "left", far.0, far.1); assert_eq!(ghost(&s, far.0, far.1).unwrap().p, s.g.p.ent("steel-chest")); assert_eq!(plans(&s), 3);
}

#[test]
fn the_wheel_goes_on_through_books_in_books() {
    let mut s = field();
    let l = |s: &mut Session, w: What, b| s.g.s.player.plans.file(Sheet::new(w, b));
    let outer = l(&mut s, What::Book(None), None);
    let one = file(&mut s, vec![part("iron-chest", 0, 0)], vec![], Some(outer));
    let inner = l(&mut s, What::Book(None), Some(outer));
    let two = file(&mut s, vec![part("steel-chest", 0, 0)], vec![], Some(inner)); let three = file(&mut s, vec![part("inserter", 0, 0)], vec![], Some(inner));
    l(&mut s, What::Book(None), Some(outer));
    let four = file(&mut s, vec![part("lab", 0, 0)], vec![], Some(outer));
    s.g.s.player.tool = Tool::Print(outer); s.event(&Event::Move { x: 640, y: 200, ticks: 1 });
    let now = |s: &Session| s.g.held_sheet().unwrap().0;
    assert_eq!(now(&s), one);
    for i in [two, three, four, one, two] { wheel(&mut s, false); assert_eq!(now(&s), i); }
    for i in [one, four, three, two, one] { wheel(&mut s, true); assert_eq!(now(&s), i); }
}

#[test]
fn an_ingredient_that_is_not_there_takes_the_setting_away() {
    let mut s = field(); let p = s.g.p.clone();
    let (circuit, plate, cable) = (p.item("electronic-circuit"), p.item("iron-plate"), p.item("copper-cable"));
    let mut m = part("assembling-machine-2", 0, 0); m.set.recipe = Some(p.recipe("electronic-circuit") as u16);
    let mut c = part("requester-chest", 4, 0); c.set.setup.asks = vec![(plate, 100), (cable, 200)];
    let a = file(&mut s, vec![m, c], vec![ask(Asked::Item(circuit), None), ask(Asked::Item(plate), Some((0, 0))), ask(Asked::Item(cable), Some((0, 1)))], None);
    s.g.s.player.tool = Tool::Print(a); click(&mut s, &[], "left", 3, 3);
    // What its machine makes is all that can be chosen.
    lib(&mut s, Lib::Answer(0)); show(&mut s, "recipes");
    let sc = s.ui.scene(&s.g); let offers = |i: &str| { let i = p.item(i); sc.iter().filter_map(|e| e.target()).any(|t| t.1 == Act::Rail(Rail::Sign(Sig::Item(i)))) };
    assert!(!sc.iter().filter_map(|e| e.target()).any(|t| t.1 == Act::Rail(Rail::Signs))); assert!(offers("pipe") || offers("transport-belt")); assert!(!offers("coal") && !offers("iron-ore"));
    let gear = p.item("iron-gear-wheel"); key(&mut s, "ctrl+f"); word(&mut s, "gear"); press(&mut s, |k| k == Act::Rail(Rail::Sign(Sig::Item(gear))), false); show(&mut s, "nothing");
    lib(&mut s, Lib::Build);
    let g = s.g.s.player.plans.ghosts.values().find(|g| g.p == p.ent("requester-chest")).unwrap();
    assert_eq!(g.set.setup.asks, vec![(plate, 100)], "a gear wheel takes plates and nothing else");
}

#[test]
fn links_between_parameters_outlive_changes_to_the_list() {
    let p = millwright::proto::Protos::base(); let i = |n: &str| Asked::Item(p.item(n));
    let mut l = vec![ask(i("coal"), None), ask(i("electronic-circuit"), None), ask(i("iron-plate"), Some((1, 0))), Param { formula: "p1_s*2 + p0_s".into(), ..ask(Asked::Count(5), None) }];
    millwright::params::renumber(&mut l, &|k| if k == 0 { None } else { Some(k - 1) });
    assert_eq!((l.len(), l[1].of), (3, Some((0, 0)))); assert_eq!(l[2].formula, "p0_s*2 + p_s");
    // Moved before what it follows from, it is asked for itself.
    millwright::params::renumber(&mut l, &|k| Some([1, 0, 2][k]));
    assert_eq!((l[0].what, l[0].of, l[2].formula.as_str()), (i("iron-plate"), None, "p1_s*2 + p_s"));
}

#[test]
fn a_part_can_be_the_sixth_and_the_right_button_goes_back() {
    let mut s = field(); let p = s.g.p.clone();
    let mut c = part("requester-chest", 0, 0); c.set.setup.asks = vec![(p.item("iron-plate"), 1), (p.item("copper-plate"), 2)];
    let a = file(&mut s, vec![c], vec![], None);
    key(&mut s, "b"); press(&mut s, |k| k == Act::Take(a), true); lib(&mut s, Lib::Params); lib(&mut s, Lib::Param(0)); lib(&mut s, Lib::Param(1));
    let most = p.recipes.iter().map(|r| r.ingr.len()).max().unwrap(); assert!(most >= 6);
    press(&mut s, |k| k == Act::Lib(Lib::Of(1)), true); show(&mut s, "params2"); assert_eq!(s.ui.draft.as_ref().unwrap().params[1].of, Some((0, most - 1)));
    lib(&mut s, Lib::Of(1)); assert_eq!(s.ui.draft.as_ref().unwrap().params[1].of, None);
}

#[test]
fn many_questions_scroll_and_numbers_can_be_sums() {
    let mut s = field(); let p = s.g.p.clone();
    let list = ["iron-plate", "copper-plate", "coal", "stone", "steel-plate", "pipe", "iron-ore"];
    let mut c = part("requester-chest", 0, 0); c.set.setup.asks = list.iter().enumerate().map(|(k, i)| (p.item(i), 100 + k as u32)).collect();
    let mut q: Vec<Param> = list.iter().map(|i| ask(Asked::Item(p.item(i)), None)).collect(); q.extend((0..7).map(|k| ask(Asked::Count(100 + k), None)));
    let a = file(&mut s, vec![c], q, None); s.g.s.player.tool = Tool::Print(a); click(&mut s, &[], "left", 3, 3); show(&mut s, "questions");
    let low = s.ui.scene(&s.g).iter().filter_map(|e| e.target()).filter(|t| matches!(t.1, Act::Lib(_) | Act::Focus(_))).map(|t| t.0.y + t.0.h).max().unwrap(); assert!(low < 720);
    for _ in 0..20 { s.event(&Event::Scroll { up: false }); }
    show(&mut s, "questions2");
    for (k, t) in [(12, "1.5k"), (13, "20*3-4")] {
        press(&mut s, |a| a == Act::Focus(Field::Answer(k)), false); key(&mut s, "ctrl+a"); for c in t.chars() { key(&mut s, &c.to_string()); } key(&mut s, "enter");
    }
    // Enter may have built it already, as the green button does.
    if s.ui.open == Open::Answers { lib(&mut s, Lib::Build); }
    let g = s.g.s.player.plans.ghosts.values().next().unwrap();
    assert_eq!((g.set.setup.asks[5].1, g.set.setup.asks[6].1), (1500, 56));
}

#[test]
fn handing_out_by_dragging_never_turns_into_taking() {
    let mut s = field(); let p = s.g.p.clone(); let coal = p.item("coal");
    let ids: Vec<u32> = (0..4).map(|k| put(&mut s, "iron-chest", -2 + 2 * k, 3, 0)).collect();
    let plate = p.item("iron-plate"); s.g.insert(ids[3], plate, 7, true);
    let had = s.g.s.player.count(coal); s.g.s.player.take(coal, had); give(&mut s.g, "coal", 120); hold(&mut s, "coal");
    drag(&mut s, &["ctrl"], "left", &[(-2, 3), (0, 3), (2, 3), (4, 3)]);
    // The hand is filled again from what is carried: three stacks go out, and the last chest keeps what it has.
    assert_eq!(ids.iter().map(|i| held(&s, *i, coal)).collect::<Vec<_>>(), [50, 50, 20, 0]); assert_eq!(held(&s, ids[3], plate), 7);
    // With an empty hand a drag takes.
    key(&mut s, "q"); drag(&mut s, &["ctrl"], "left", &[(-2, 3), (0, 3), (2, 3), (4, 3)]);
    assert!(ids.iter().all(|i| held(&s, *i, coal) + held(&s, *i, plate) == 0)); assert_eq!(s.g.s.player.count(coal), 120);
}

#[test]
fn better_modules_take_the_place_of_lesser_ones() {
    let mut s = field(); let p = s.g.p.clone();
    let (one, two, three, eff) = (p.item("speed-module"), p.item("speed-module-2"), p.item("speed-module-3"), p.item("efficiency-module"));
    let m = put(&mut s, "assembling-machine-2", 3, 3, 0); let mods = |s: &Session| s.g.s.world.get(m).unwrap().mods.iter().map(|m| m.item).collect::<Vec<_>>();
    for i in [one, two, three, eff] { let n = s.g.s.player.count(i); s.g.s.player.take(i, n); }
    s.g.insert(m, one, 2, true); assert_eq!(mods(&s), [one, one]);
    give(&mut s.g, "speed-module-2", 1); hold(&mut s, "speed-module-2"); click(&mut s, &["ctrl"], "left", 3, 3);
    assert_eq!(mods(&s), [two, one]); assert_eq!((s.g.s.player.count(one), s.g.s.player.count(two)), (1, 0));
    // Neither a lesser one nor one of another kind pushes any out.
    key(&mut s, "q"); hold(&mut s, "speed-module"); click(&mut s, &["ctrl"], "left", 3, 3); assert_eq!(mods(&s), [two, one]);
    key(&mut s, "q"); give(&mut s.g, "efficiency-module", 1); hold(&mut s, "efficiency-module"); click(&mut s, &["ctrl"], "left", 3, 3); assert_eq!(mods(&s), [two, one]);
    // From the inventory beside its window as well.
    key(&mut s, "q"); give(&mut s.g, "speed-module-3", 5); click(&mut s, &[], "left", 3, 3); assert_eq!(s.ui.open, Open::Entity(m));
    let k = s.g.s.player.inv.iter().position(|k| k.n > 0 && k.item == three).unwrap(); press_with(&mut s, &["shift"], "left", |a| a == Act::Inv(k));
    assert_eq!(mods(&s), [three, three]); assert_eq!([one, two, three].map(|i| s.g.s.player.count(i)), [2, 1, 3]);
}

#[test]
fn two_parameters_answered_alike_leave_one_request() {
    let p = millwright::proto::Protos::base(); let i = |n: &str| p.item(n);
    let (iron, copper, coal) = (i("iron-plate"), i("copper-plate"), i("coal"));
    let mut c = part("requester-chest", 0, 0); c.set.setup.asks = vec![(iron, 100), (copper, 50), (coal, 5)]; c.set.setup.caps = vec![(iron, 200)];
    let mut a = part("fast-inserter", 2, 0); a.set.setup.filters = vec![iron, copper];
    let d = Print { parts: vec![c, a], params: vec![ask(Asked::Item(iron), None), ask(Asked::Item(copper), None)], ..Default::default() };
    let d = d.answered(&p, &[Asked::Item(copper), Asked::Item(copper)]);
    let s = &d.parts[0].set.setup;
    // The larger number stands, not the sum; and one of the two had no most.
    assert_eq!((s.asks.clone(), s.caps.clone()), (vec![(copper, 100), (coal, 5)], vec![]));
    assert_eq!(d.parts[1].set.setup.filters, vec![copper]);
}
