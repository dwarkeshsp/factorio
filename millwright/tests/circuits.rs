//! Circuit networks, checked against what the real game's wiki says of them.
use millwright::{circuit_view::{At, Do, Menu, Spot, Text}, circuits::*, proto::*, session::*, sim::*, ui::{Act, Elem, Open}, world::*};

// ---- help ----

/// Flat empty ground, everything researched, and solar panels with a substation that powers the tiles around (100, 100).
fn flat() -> Game {
    let mut g = Game::new(Protos::base(), 1);
    clear(&mut g);
    g
}
fn clear(g: &mut Game) {
    let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version;
    g.s.world.ents = vec![None]; g.s.world.built.clear(); g.s.world.free.clear(); g.s.world.grid = vec![0; n]; g.s.world.water = vec![false; n]; g.s.world.ore = vec![Ore::default(); n]; g.s.world.version = v + 1;
    for t in 0..g.p.techs.len() { g.finish_tech(t); }
}
fn powered() -> Game {
    let mut g = flat();
    put(&mut g, "substation", 100, 100, 0);
    for k in 0..4 { put(&mut g, "solar-panel", 102 + k * 3, 106, 0); }
    g
}
fn put(g: &mut Game, e: &str, x: i32, y: i32, dir: u8) -> u32 {
    let p = g.p.clone();
    let id = g.s.world.place_raw(&p, p.ent(e), x, y, dir);
    if p.ents[p.ent(e) as usize].kind == Kind::Pole { g.s.world.wire_up(&p, id); }
    id
}
fn end(g: &Game, id: u32, t: u8) -> (i32, i32, u8) { let e = g.s.world.get(id).unwrap(); (e.x, e.y, t) }
fn wire(g: &mut Game, hue: Hue, a: (u32, u8), b: (u32, u8)) { let (a, b) = (end(g, a.0, a.1), end(g, b.0, b.1)); g.set_wire(a, b, hue, true); }
fn red(g: &mut Game, a: u32, b: u32) { wire(g, Hue::Red, (a, 0), (b, 0)); }
fn change(g: &mut Game, id: u32, f: impl FnOnce(&mut Circuit)) { let mut c = g.circuit(g.s.world.get(id).unwrap()); f(&mut c); g.s.world.get_mut(id).unwrap().setup.circuit = Some(Box::new(c)); g.circuits_changed(id); }
fn part(g: &mut Game, id: u32, p: Part) { change(g, id, |c| c.part = p); }
fn run(g: &mut Game, n: u32) { for _ in 0..n { g.tick(); } }
fn v(s: &str) -> Sig { Sig::virt(s) }
fn it(g: &Game, s: &str) -> Sig { Sig::Item(g.p.item(s)) }
fn cond(l: Sig, c: Cmp, r: i32) -> Cond { Cond::new(l, c, Value::Num(r)) }
fn constant(g: &mut Game, x: i32, y: i32, s: &[(Sig, i32)]) -> u32 { let id = put(g, "constant-combinator", x, y, 0); tell(g, id, s); id }
fn tell(g: &mut Game, id: u32, s: &[(Sig, i32)]) { part(g, id, Part::Constant { on: true, groups: vec![Group { rows: s.iter().map(|x| Some(*x)).collect(), ..Default::default() }] }); }
fn arith(a: Value, sum: Sum, b: Value, out: Sig) -> Part { Part::Arith(Arith { a, sum, b, out: Some(out), ..Default::default() }) }
fn decide(when: Vec<Clause>, then: Vec<Send>, other: Vec<Send>) -> Part { Part::Decide(Decide { when, then, other }) }
fn when(c: Cond) -> Clause { Clause { cond: c, ..Default::default() } }
fn copies(s: Sig) -> Send { Send { sig: Some(s), ..Default::default() } }
fn gives(s: Sig, n: i32) -> Send { Send { sig: Some(s), count: false, value: n, ..Default::default() } }
/// A pole to read a network from.
fn probe(g: &mut Game, x: i32, y: i32) -> u32 { let p = g.p.clone(); g.s.world.place_raw(&p, p.ent("small-electric-pole"), x, y, 0) }
fn fill(g: &mut Game, id: u32, item: &str, n: u32) { let i = g.p.item(item); g.insert(id, i, n, true); }
fn set(g: &mut Game, id: u32, f: impl FnOnce(&mut Setup)) { f(&mut g.s.world.get_mut(id).unwrap().setup); g.s.world.version += 1; }
fn holds(g: &Game, id: u32) -> u32 { g.s.world.get(id).unwrap().slots.iter().map(|s| s.n).sum() }
fn recipe(g: &Game, s: &str) -> usize { g.p.recipes.iter().position(|r| r.id == s).unwrap() }

// ---- networks ----

#[test]
fn wires_of_one_color_add_up_and_receivers_add_both_colors() {
    let mut g = flat();
    let (a, b, c, p) = (constant(&mut g, 100, 100, &[(v("A"), 3)]), constant(&mut g, 102, 100, &[(v("A"), 4), (v("B"), 1)]), constant(&mut g, 104, 100, &[(v("A"), 10), (v("B"), -1)]), probe(&mut g, 102, 102));
    red(&mut g, a, p); red(&mut g, b, p); wire(&mut g, Hue::Green, (c, 0), (p, 0));
    run(&mut g, 1);
    let (r, k) = g.on_wires(p, 0);
    assert_eq!((r.get(v("A")), r.get(v("B")), k.get(v("A"))), (7, 1, 10));
    assert_eq!(g.signals(p), Signals::of(&[(v("A"), 17)]), "what adds up to nothing is gone");
    // A network of two separate wires stays two networks.
    let q = probe(&mut g, 106, 102); wire(&mut g, Hue::Green, (q, 0), (c, 0)); run(&mut g, 1);
    assert_eq!((g.on_wires(q, 0).0.0.len(), g.signals(q).get(v("A"))), (0, 10));
    // A constant combinator that is switched off, or a group of one, says nothing.
    part(&mut g, c, Part::Constant { on: false, groups: vec![Group { rows: vec![Some((v("A"), 1))], ..Default::default() }] }); run(&mut g, 1);
    assert!(g.signals(q).is_empty());
    part(&mut g, c, Part::Constant { on: true, groups: vec![Group { on: false, rows: vec![Some((v("A"), 1))], ..Default::default() }, Group { rows: vec![Some((v("C"), 5))], ..Default::default() }] }); run(&mut g, 1);
    assert_eq!(g.signals(q), Signals::of(&[(v("C"), 5)]));
}

#[test]
fn radars_join_the_networks_wired_to_them() {
    let mut g = flat();
    let (a, r, q, p) = (constant(&mut g, 100, 100, &[(v("A"), 3)]), put(&mut g, "radar", 102, 100, 0), put(&mut g, "radar", 180, 100, 0), probe(&mut g, 184, 102));
    red(&mut g, a, r); red(&mut g, q, p); run(&mut g, 1);
    assert_eq!(g.signals(p).get(v("A")), 3);
}

// ---- combinators ----

/// What a combinator with these settings makes of a red and a green input, after its one tick of thought.
fn makes(kind: &str, part_: Part, r: &[(Sig, i32)], gr: &[(Sig, i32)]) -> Signals {
    let mut g = powered();
    let (a, b, c, p) = (constant(&mut g, 97, 100, r), constant(&mut g, 97, 102, gr), put(&mut g, kind, 99, 100, 1), probe(&mut g, 99, 103));
    part(&mut g, c, part_);
    red(&mut g, a, c); wire(&mut g, Hue::Green, (b, 0), (c, 0)); wire(&mut g, Hue::Red, (c, 1), (p, 0));
    run(&mut g, 4);
    g.signals(p)
}

#[test]
fn arithmetic_works_like_the_real_one() {
    let two = |a: i32, s: Sum, b: i32| makes("arithmetic-combinator", arith(Value::Sig(v("A")), s, Value::Sig(v("B")), v("C")), &[(v("A"), a)], &[(v("B"), b)]).get(v("C"));
    for (a, s, b, r) in [(7, Sum::Times, -3, -21), (7, Sum::Divide, 2, 3), (-7, Sum::Divide, 2, -3), (7, Sum::Divide, 0, 0), (-7, Sum::Modulo, 3, -1), (7, Sum::Modulo, -3, 1), (3, Sum::Power, 4, 81), (1, Sum::Left, 4, 16), (-16, Sum::Right, 2, -4), (6, Sum::And, 3, 2), (6, Sum::Or, 3, 7), (6, Sum::Xor, 3, 5), (i32::MAX, Sum::Plus, 1, i32::MIN), (5, Sum::Minus, 9, -4)] {
        assert_eq!(two(a, s, b), r, "{a} {} {b}", s.sign());
    }
    let (a, b) = (v("A"), v("B"));
    let each = |out| makes("arithmetic-combinator", arith(Value::Sig(EACH), Sum::Times, Value::Num(2), out), &[(a, 1), (b, 5)], &[(a, 1)]);
    assert_eq!(each(EACH), Signals::of(&[(a, 4), (b, 10)]));
    assert_eq!(each(v("X")), Signals::of(&[(v("X"), 14)]), "each with one output adds up");
    // Reading only one wire.
    let one = Part::Arith(Arith { a: Value::Sig(a), a_from: Wires { red: true, green: false }, sum: Sum::Minus, b: Value::Sig(a), b_from: Wires { red: false, green: true }, out: Some(a) });
    assert_eq!(makes("arithmetic-combinator", one, &[(a, 9)], &[(a, 4)]).get(a), 5);
}

#[test]
fn deciders_choose_by_groups_of_conditions() {
    let (a, b, c) = (v("A"), v("B"), v("C"));
    let d = |p: Part, s: &[(Sig, i32)]| makes("decider-combinator", p, s, &[]);
    let input = [(a, 5), (b, 1), (c, 9)];
    assert_eq!(d(decide(vec![when(cond(a, Cmp::More, 4))], vec![copies(b), gives(v("X"), 7)], vec![]), &input), Signals::of(&[(b, 1), (v("X"), 7)]));
    assert_eq!(d(decide(vec![when(cond(a, Cmp::More, 5))], vec![copies(b)], vec![gives(v("X"), 3)]), &input), Signals::of(&[(v("X"), 3)]), "the other outputs, when not met");
    // (A > 9 and B = 1) or C = 9.
    let or = Clause { or: true, ..when(cond(c, Cmp::Equal, 9)) };
    assert_eq!(d(decide(vec![when(cond(a, Cmp::More, 9)), when(cond(b, Cmp::Equal, 1)), or], vec![copies(EVERYTHING)], vec![]), &input), Signals::of(&input));
    // And binds tighter than or.
    let or = Clause { or: true, ..when(cond(c, Cmp::Equal, 8)) };
    assert!(d(decide(vec![when(cond(a, Cmp::More, 4)), when(cond(b, Cmp::Equal, 2)), or], vec![copies(EVERYTHING)], vec![]), &input).is_empty());
    assert_eq!(d(decide(vec![when(cond(EACH, Cmp::More, 4))], vec![copies(EACH)], vec![]), &input), Signals::of(&[(a, 5), (c, 9)]));
    assert_eq!(d(decide(vec![when(cond(EACH, Cmp::More, 4))], vec![gives(EACH, 1)], vec![]), &input), Signals::of(&[(a, 1), (c, 1)]));
    assert_eq!(d(decide(vec![when(cond(EACH, Cmp::More, 4))], vec![gives(v("X"), 1)], vec![]), &input), Signals::of(&[(v("X"), 2)]), "how many passed");
    assert_eq!(d(decide(vec![when(cond(ANYTHING, Cmp::More, 6))], vec![copies(ANYTHING)], vec![]), &input), Signals::of(&[(c, 9)]));
    assert_eq!(d(decide(vec![when(cond(EVERYTHING, Cmp::More, 0))], vec![gives(EVERYTHING, 1)], vec![]), &input), Signals::of(&[(a, 1), (b, 1), (c, 1)]));
}

#[test]
fn selectors_sort_count_and_look_up() {
    let (a, b, c) = (v("A"), v("B"), v("C"));
    let input = [(a, 5), (b, 1), (c, 9)];
    let s = |x: Selector, i: &[(Sig, i32)]| makes("selector-combinator", Part::Selector(x), i, &[]);
    assert_eq!(s(Selector::default(), &input), Signals::of(&[(c, 9)]), "the largest first");
    assert_eq!(s(Selector { rising: true, index: Value::Num(1), ..Default::default() }, &input), Signals::of(&[(a, 5)]));
    assert_eq!(s(Selector { index: Value::Sig(b), ..Default::default() }, &input), Signals::of(&[(a, 5)]));
    assert_eq!(s(Selector { cmp: Cmp::Less, index: Value::Num(2), ..Default::default() }, &input), Signals::of(&[(a, 5), (c, 9)]));
    assert_eq!(s(Selector { mode: Select::Count, count: Some(v("N")), ..Default::default() }, &input), Signals::of(&[(v("N"), 3)]));
    let g = flat();
    let (i, w) = (it(&g, "iron-plate"), it(&g, "water"));
    assert_eq!(s(Selector { mode: Select::Stack, ..Default::default() }, &[(i, 3), (w, 9), (a, 2)]), Signals::of(&[(i, 100)]));
    assert_eq!(s(Selector { mode: Select::Random, every: 5, ..Default::default() }, &input).0.len(), 1);
}

#[test]
fn a_random_selector_keeps_its_choice_for_the_set_time() {
    let mut g = powered();
    let (a, c, p) = (constant(&mut g, 97, 100, &[(v("A"), 1), (v("B"), 2), (v("C"), 3), (v("D"), 4)]), put(&mut g, "selector-combinator", 99, 100, 1), probe(&mut g, 99, 103));
    part(&mut g, c, Part::Selector(Selector { mode: Select::Random, every: 10, ..Default::default() }));
    red(&mut g, a, c); wire(&mut g, Hue::Red, (c, 1), (p, 0));
    run(&mut g, 5);
    let mut seen = std::collections::BTreeSet::new(); let mut last = g.signals(p); let mut since = 0; let mut spans = vec![];
    for _ in 0..600 { run(&mut g, 1); since += 1; let s = g.signals(p); assert_eq!(s.0.len(), 1); seen.insert(s.0[0].1); if s != last { spans.push(since); since = 0; last = s; } }
    assert_eq!(seen.len(), 4);
    assert!(spans[1..].iter().all(|n| n % 10 == 0), "{spans:?}");
}

#[test]
fn every_combinator_takes_one_tick() {
    let mut g = powered();
    let a = constant(&mut g, 97, 98, &[]);
    let c: Vec<u32> = (0..3).map(|k| { let c = put(&mut g, "arithmetic-combinator", 97, 100 + 2 * k, 2); part(&mut g, c, arith(Value::Sig(EACH), Sum::Plus, Value::Num(0), EACH)); c }).collect();
    let p = probe(&mut g, 99, 106);
    red(&mut g, a, c[0]); wire(&mut g, Hue::Red, (c[0], 1), (c[1], 0)); wire(&mut g, Hue::Red, (c[1], 1), (c[2], 0)); wire(&mut g, Hue::Red, (c[2], 1), (p, 0));
    run(&mut g, 10);
    tell(&mut g, a, &[(v("A"), 1)]);
    let mut n = 0; while g.signals(p).is_empty() { run(&mut g, 1); n += 1; assert!(n < 20); }
    // The constant one needs a tick to say it, and each of the three a tick to pass it on.
    assert_eq!(n, 4);
}

#[test]
fn a_combinator_without_power_says_nothing_and_a_constant_one_needs_none() {
    let mut g = flat();
    let (a, c, p) = (constant(&mut g, 97, 100, &[(v("A"), 1)]), put(&mut g, "arithmetic-combinator", 99, 100, 1), probe(&mut g, 99, 103));
    part(&mut g, c, arith(Value::Sig(EACH), Sum::Plus, Value::Num(0), EACH));
    red(&mut g, a, c); wire(&mut g, Hue::Red, (c, 1), (p, 0)); run(&mut g, 5);
    assert!(g.signals(p).is_empty() && g.signals(c).get(v("A")) == 1);
}

#[test]
fn memory_cell_clock_and_latch() {
    let mut g = powered();
    // A clock: a decider passes C on to itself while C < 30, and a constant combinator adds one a tick.
    let (one, d) = (constant(&mut g, 97, 98, &[(v("C"), 1)]), put(&mut g, "decider-combinator", 97, 100, 2));
    part(&mut g, d, decide(vec![when(cond(v("C"), Cmp::Less, 30))], vec![copies(v("C"))], vec![]));
    red(&mut g, one, d); wire(&mut g, Hue::Red, (d, 1), (d, 0));
    run(&mut g, 100);
    let mut v0 = vec![]; for _ in 0..60 { run(&mut g, 1); v0.push(g.signals(d).get(v("C"))); }
    assert_eq!((*v0.iter().min().unwrap(), *v0.iter().max().unwrap(), v0.iter().filter(|x| **x == 1).count()), (1, 30, 2), "{v0:?}");
    // A latch: set below 20, held until 90.
    let (level, l) = (constant(&mut g, 103, 98, &[(v("A"), 50)]), put(&mut g, "decider-combinator", 103, 100, 2));
    let s = v("S");
    let or = Clause { or: true, ..when(cond(s, Cmp::Equal, 1)) };
    part(&mut g, l, decide(vec![when(cond(v("A"), Cmp::Less, 20)), or, when(cond(v("A"), Cmp::Less, 90))], vec![gives(s, 1)], vec![]));
    red(&mut g, level, l); wire(&mut g, Hue::Green, (l, 1), (l, 0));
    let at = |g: &mut Game, n: i32| { tell(g, level, &[(v("A"), n)]); run(g, 5); g.signals(l).get(s) };
    at(&mut g, 95);
    assert_eq!([50, 10, 50, 89, 90, 50, 19, 60].map(|n| at(&mut g, n)), [0, 1, 1, 1, 0, 0, 1, 1]);
}

// ---- what buildings tell ----

#[test]
fn chests_tell_what_they_hold_and_how_much_is_free() {
    let mut g = flat();
    let (c, p) = (put(&mut g, "iron-chest", 100, 100, 0), probe(&mut g, 102, 100));
    fill(&mut g, c, "iron-plate", 250); fill(&mut g, c, "coal", 7);
    red(&mut g, c, p); run(&mut g, 1);
    assert_eq!(g.signals(p), Signals::of(&[(it(&g, "iron-plate"), 250), (it(&g, "coal"), 7)]), "read as soon as a wire is tied to it");
    change(&mut g, c, |c| { c.set(Op::Contents, false, None); c.set(Op::Empty, true, Some(v("E"))); }); run(&mut g, 1);
    assert_eq!(g.signals(p), Signals::of(&[(v("E"), 28)]));
}

#[test]
fn belts_tell_each_thing_once_or_all_that_lies_on_them() {
    let mut g = flat();
    let b: Vec<u32> = (0..8).map(|x| put(&mut g, "transport-belt", 100 + x, 100, 1)).collect();
    let p = probe(&mut g, 104, 102);
    red(&mut g, b[4], p); change(&mut g, b[4], |c| { c.set(Op::Contents, true, None); c.mode = 0; });
    let i = g.p.item("iron-plate"); let s = Sig::Item(i);
    run(&mut g, 1);
    for k in 0..3 { let e = g.s.world.get_mut(b[0]).unwrap(); e.tracks[0].lanes[0].insert(0, (i, 0)); g.s.world.version += 1; run(&mut g, 40); let _ = k; }
    // By now some have passed; count pulses from a fresh start.
    let mut g2 = flat();
    let b: Vec<u32> = (0..8).map(|x| put(&mut g2, "transport-belt", 100 + x, 100, 1)).collect();
    let p = probe(&mut g2, 104, 102);
    red(&mut g2, b[4], p); change(&mut g2, b[4], |c| { c.set(Op::Contents, true, None); c.mode = 0; });
    g2.s.world.get_mut(b[0]).unwrap().tracks[0].lanes[0] = vec![(i, 64), (i, 0)].into(); g2.s.world.version += 1;
    let mut n = vec![]; for _ in 0..400 { run(&mut g2, 1); n.push(g2.signals(p).get(s)); }
    assert_eq!((n.iter().sum::<i32>(), n.iter().filter(|x| **x > 0).count()), (2, 2), "one tick for each thing that comes on");
    // They come to rest on the last tile.
    change(&mut g2, b[4], |c| c.mode = 1); run(&mut g2, 1);
    assert_eq!(g2.signals(p).get(s), 0);
    change(&mut g2, b[4], |c| c.mode = 2); run(&mut g2, 1);
    assert_eq!(g2.signals(p).get(s), 2, "the whole belt");
    red(&mut g2, b[7], p); change(&mut g2, b[4], |c| c.set(Op::Contents, false, None)); change(&mut g2, b[7], |c| { c.set(Op::Contents, true, None); c.mode = 1; }); run(&mut g2, 1);
    assert_eq!(g2.signals(p).get(s), 2, "held");
}

#[test]
fn machines_tell_what_they_do() {
    let mut g = powered();
    let (m, p) = (put(&mut g, "assembling-machine-2", 95, 100, 0), probe(&mut g, 99, 103));
    g.set_recipe(m, Some(recipe(&g, "iron-gear-wheel"))); g.s.world.version += 1;
    red(&mut g, m, p); run(&mut g, 1);
    assert!(g.signals(p).is_empty(), "nothing until it is chosen");
    change(&mut g, m, |c| c.set(Op::Ingredients, true, None)); run(&mut g, 1);
    assert_eq!(g.signals(p), Signals::of(&[(it(&g, "iron-plate"), 2)]));
    change(&mut g, m, |c| { c.set(Op::Ingredients, false, None); c.set(Op::Finished, true, Some(v("F"))); c.set(Op::Working, true, Some(v("W"))); });
    fill(&mut g, m, "iron-plate", 6);
    let (mut f, mut w) = (0, 0); for _ in 0..200 { run(&mut g, 1); f += g.signals(p).get(v("F")); w += g.signals(p).get(v("W")); }
    // Half a second at speed 0.75 is 40 ticks, three times.
    assert_eq!(f, 3); assert!((117..=122).contains(&w), "{w}");
    change(&mut g, m, |c| { c.set(Op::Finished, false, None); c.set(Op::Working, false, None); c.set(Op::Contents, true, None); }); run(&mut g, 1);
    assert_eq!(g.signals(p), Signals::of(&[(it(&g, "iron-gear-wheel"), 3)]));
}

#[test]
fn tanks_accumulators_drills_and_labs_tell() {
    let mut g = powered();
    let p = probe(&mut g, 99, 103);
    let t = put(&mut g, "storage-tank", 95, 100, 0); red(&mut g, t, p); run(&mut g, 1);
    let s = g.layout.seg_of.get(&(t, 0)).unwrap(); let w = g.p.item("water"); g.layout.segs[s].fluid = Some(w); g.layout.segs[s].amount = 12_345_000; run(&mut g, 1);
    assert_eq!(g.signals(p).get(it(&g, "water")), 12345);
    change(&mut g, t, |c| { c.set(Op::Contents, false, None); c.set(Op::FluidHeat, true, Some(v("T"))); }); run(&mut g, 1);
    assert_eq!(g.signals(p), Signals::of(&[(v("T"), 15)]));
    let q = probe(&mut g, 107, 103);
    let a = put(&mut g, "accumulator", 104, 100, 0); red(&mut g, a, q); run(&mut g, 1);
    g.s.world.get_mut(a).unwrap().energy = 2_500_000; run(&mut g, 1);
    assert_eq!(g.signals(q).get(v("A")), 50);
    let iron = g.p.item("iron-ore");
    for y in 60..80 { for x in 60..90 { g.s.world.ore[World::ix(x, y).unwrap()] = Ore { item: iron, n: 10 }; } }
    let (d, r) = (put(&mut g, "electric-mining-drill", 62, 62, 0), probe(&mut g, 67, 63));
    red(&mut g, d, r); change(&mut g, d, |c| c.set(Op::Ore, true, None)); run(&mut g, 2);
    assert_eq!(g.signals(r).get(Sig::Item(iron)), 250, "five by five tiles");
    change(&mut g, d, |c| c.mode = 1); run(&mut g, 2);
    assert_eq!(g.signals(r).get(Sig::Item(iron)), 6000, "the whole patch");
}

#[test]
fn roboports_tell_the_network_and_its_robots() {
    let mut g = powered();
    let (r, c, p) = (put(&mut g, "roboport", 92, 98, 0), put(&mut g, "passive-provider-chest", 98, 104, 0), probe(&mut g, 97, 103));
    fill(&mut g, c, "iron-plate", 55); fill(&mut g, r, "logistic-robot", 5); fill(&mut g, r, "construction-robot", 3);
    red(&mut g, r, p); run(&mut g, 3);
    assert_eq!(g.signals(p).get(it(&g, "iron-plate")), 55);
    change(&mut g, r, |c| { for (o, s) in [(Op::FreeCarriers, "X"), (Op::Carriers, "Y"), (Op::Builders, "T"), (Op::Ports, "R")] { c.set(o, true, Some(v(s))); } }); run(&mut g, 1);
    assert_eq!(["X", "Y", "T", "R"].map(|s| g.signals(p).get(v(s))), [5, 5, 3, 1]);
    let k = put(&mut g, "requester-chest", 99, 98, 0); let coal = g.p.item("coal"); set(&mut g, k, |s| s.asks = vec![(coal, 20)]);
    change(&mut g, r, |c| { c.ops.clear(); c.set(Op::Contents, true, None); c.mode = 1; }); run(&mut g, 2);
    assert_eq!(g.signals(p), Signals::of(&[(Sig::Item(coal), 20)]), "requests not met");
}

// ---- what buildings heed ----

/// A chest, an inserter and a chest in a row, the inserter wired to a constant combinator.
fn arm(g: &mut Game, kind: &str) -> (u32, u32, u32, u32) {
    let (a, i, b, k) = (put(g, "iron-chest", 98, 97, 0), put(g, kind, 99, 97, 1), put(g, "iron-chest", 100, 97, 0), constant(g, 99, 95, &[]));
    red(g, i, k); (a, i, b, k)
}

#[test]
fn an_inserter_heeds_a_condition() {
    let mut g = powered();
    let (a, i, b, k) = arm(&mut g, "inserter");
    fill(&mut g, a, "iron-plate", 50);
    run(&mut g, 300);
    let n = holds(&g, b); assert!(n > 2, "a wire alone stops nothing");
    change(&mut g, i, |c| { c.enable = true; c.cond = cond(v("A"), Cmp::More, 5); }); run(&mut g, 300);
    assert!(holds(&g, b) <= n + 1); assert!(g.off(i)); assert_eq!(g.s.world.get(i).unwrap().status, Status::Disabled);
    let n = holds(&g, b); tell(&mut g, k, &[(v("A"), 6)]); run(&mut g, 300);
    assert!(holds(&g, b) > n + 2);
    // Without wires the condition says nothing.
    let e = [end(&g, i, 0), end(&g, k, 0)]; tell(&mut g, k, &[]); g.set_wire(e[0], e[1], Hue::Red, false); run(&mut g, 2);
    assert!(!g.off(i));
}

#[test]
fn inserters_take_filters_and_hand_size_from_signals() {
    let mut g = powered();
    let (a, i, b, k) = arm(&mut g, "bulk-inserter");
    fill(&mut g, a, "iron-plate", 100); fill(&mut g, a, "coal", 100);
    change(&mut g, i, |c| { c.set(Op::SetFilters, true, None); c.set(Op::SetHand, true, Some(v("S"))); });
    let (coal, s) = (it(&g, "coal"), v("S"));
    tell(&mut g, k, &[(coal, 1), (s, 3)]); run(&mut g, 200);
    let e = g.s.world.get(b).unwrap(); let n = holds(&g, b);
    assert!(n > 3 && n % 3 == 0 && e.slots.iter().all(|x| x.n == 0 || Sig::Item(x.item) == coal), "{n}");
    // Signals that say nothing let nothing through.
    tell(&mut g, k, &[]); run(&mut g, 60); let n = holds(&g, b); run(&mut g, 200);
    assert_eq!(holds(&g, b), n);
}

#[test]
fn an_inserter_tells_what_is_in_its_hand() {
    let mut g = powered();
    let (a, i, _, _) = arm(&mut g, "inserter");
    fill(&mut g, a, "iron-plate", 3); let s = it(&g, "iron-plate");
    change(&mut g, i, |c| { c.set(Op::Contents, true, None); c.mode = 0; });
    let mut n = 0; for _ in 0..400 { run(&mut g, 1); n += g.signals(i).get(s); }
    assert_eq!(n, 3, "each picked up once");
    fill(&mut g, a, "iron-plate", 1); change(&mut g, i, |c| c.mode = 1);
    let mut n = 0; for _ in 0..200 { run(&mut g, 1); n += g.signals(i).get(s); }
    assert!(n > 20, "for as long as it is held");
}

#[test]
fn an_assembler_takes_its_recipe_from_signals() {
    let mut g = powered();
    let (m, k) = (put(&mut g, "assembling-machine-2", 95, 100, 0), constant(&mut g, 99, 103, &[]));
    red(&mut g, m, k); change(&mut g, m, |c| c.set(Op::SetRecipe, true, None));
    let (gear, pipe) = (it(&g, "iron-gear-wheel"), it(&g, "pipe"));
    let now = |g: &Game| g.s.world.get(m).unwrap().recipe.map(|r| g.p.recipes[r as usize].id.clone());
    tell(&mut g, k, &[(gear, 1), (v("A"), 4)]); run(&mut g, 3);
    assert_eq!(now(&g).as_deref(), Some("iron-gear-wheel"));
    // What is under way is finished first.
    fill(&mut g, m, "iron-plate", 2); run(&mut g, 5); tell(&mut g, k, &[(pipe, 1)]); run(&mut g, 5);
    assert_eq!(now(&g).as_deref(), Some("iron-gear-wheel")); run(&mut g, 60);
    assert_eq!(now(&g).as_deref(), Some("pipe"));
    let made = g.s.world.get(m).unwrap(); assert!(made.out.iter().any(|s| Sig::Item(s.item) == gear && s.n == 1), "the gear waits to be taken out");
    tell(&mut g, k, &[]); run(&mut g, 3);
    assert_eq!(now(&g), None);
}

#[test]
fn belts_stop_and_start_and_splitters_take_sides() {
    let mut g = flat();
    let b: Vec<u32> = (0..6).map(|x| put(&mut g, "transport-belt", 100 + x, 100, 1)).collect();
    let k = constant(&mut g, 103, 102, &[]); red(&mut g, b[3], k);
    change(&mut g, b[3], |c| { c.enable = true; c.cond = cond(v("A"), Cmp::More, 0); });
    let i = g.p.item("coal"); g.s.world.get_mut(b[0]).unwrap().tracks[0].lanes[0] = vec![(i, 10)].into(); g.s.world.version += 1;
    run(&mut g, 300);
    let on = |g: &Game, n: u32| g.s.world.get(n).unwrap().tracks.iter().flat_map(|t| &t.lanes).map(|l| l.len()).sum::<usize>();
    assert_eq!((on(&g, b[2]), on(&g, b[3])), (1, 0), "nothing gets onto a belt that is switched off");
    tell(&mut g, k, &[(v("A"), 1)]); run(&mut g, 300);
    assert_eq!(on(&g, b[5]), 1);
    // A splitter's sides.
    let s = put(&mut g, "splitter", 110, 100, 1); let q = constant(&mut g, 110, 103, &[]); red(&mut g, s, q);
    change(&mut g, s, |c| { c.set(Op::OutSides, true, None); c.sides[2] = cond(v("L"), Cmp::More, 0); c.sides[3] = cond(v("R"), Cmp::More, 0); });
    for (n, side) in [("L", -1), ("R", 1), ("Z", 0)] { tell(&mut g, q, &[(v(n), 1)]); run(&mut g, 3); assert_eq!(g.s.world.get(s).unwrap().setup.prio[1], side, "{n}"); }
}

#[test]
fn a_chest_takes_requests_from_signals() {
    let mut g = powered();
    let (c, k) = (put(&mut g, "requester-chest", 98, 98, 0), constant(&mut g, 99, 95, &[])); red(&mut g, c, k);
    change(&mut g, c, |c| { c.set(Op::Contents, false, None); c.set(Op::SetRequests, true, None); });
    let (coal, iron) = (g.p.item("coal"), g.p.item("iron-plate"));
    tell(&mut g, k, &[(Sig::Item(coal), 40), (Sig::Item(iron), 7), (v("A"), 3)]); run(&mut g, 3);
    let asks = |g: &Game| { let mut a: Vec<_> = g.s.world.get(c).unwrap().setup.wanted().iter().map(|a| (a.item, a.min)).collect(); a.sort(); a };
    let mut b = vec![(coal, 40), (iron, 7)]; b.sort();
    assert_eq!(asks(&g), b);
    // They come on top of those set by hand, which stay when the wire goes.
    g.adjust(c, |s| s.asks = vec![(iron, 100)]); run(&mut g, 3);
    let mut b = vec![(coal, 40), (iron, 107)]; b.sort(); assert_eq!(asks(&g), b);
    let e = g.s.world.get(c).unwrap(); assert_eq!(g.settings(e).setup.asks, vec![(iron, 100)], "copies carry only what was set by hand"); assert!(g.settings(e).setup.told.is_none());
    g.s.world.remove(k); run(&mut g, 3); assert_eq!(asks(&g), vec![(iron, 100)]);
}

#[test]
fn what_signals_choose_goes_when_the_wire_goes() {
    let mut g = powered();
    let (_, i, _, k) = arm(&mut g, "bulk-inserter");
    let (coal, iron) = (g.p.item("coal"), g.p.item("iron-plate"));
    g.adjust(i, |s| { s.filters = vec![iron]; s.hand = 5; });
    change(&mut g, i, |c| { c.set(Op::SetFilters, true, None); c.set(Op::SetHand, true, Some(v("S"))); });
    tell(&mut g, k, &[(Sig::Item(coal), 1), (v("S"), 3)]); run(&mut g, 3);
    let now = |g: &Game| { let s = &g.s.world.get(i).unwrap().setup; (s.filters.clone(), s.hand) };
    assert_eq!(now(&g), (vec![coal], 3));
    // Switching one of them off gives back what was set by hand, and a game that was saved meanwhile still knows it.
    change(&mut g, i, |c| c.set(Op::SetHand, false, None)); run(&mut g, 3); assert_eq!(now(&g), (vec![coal], 5));
    let s = serde_json::to_string(&g.s.world.get(i).unwrap().setup).unwrap(); let back: millwright::world::Setup = serde_json::from_str(&s).unwrap(); assert_eq!(back.by_hand().filters, vec![iron]);
    g.s.world.remove(k); run(&mut g, 3); assert_eq!(now(&g), (vec![iron], 5)); assert!(g.s.world.get(i).unwrap().setup.told.is_none());
}

#[test]
fn conditions_on_the_logistic_network_need_no_wire() {
    let mut g = powered();
    let (_, i, _, _) = arm(&mut g, "inserter");
    put(&mut g, "roboport", 90, 98, 0); let c = put(&mut g, "passive-provider-chest", 98, 104, 0);
    let s = it(&g, "iron-plate");
    change(&mut g, i, |c| { c.robots = true; c.stock = cond(s, Cmp::Less, 10); }); run(&mut g, 3);
    assert!(!g.off(i)); fill(&mut g, c, "iron-plate", 10); run(&mut g, 3); assert!(g.off(i));
}

#[test]
fn a_power_switch_joins_two_networks_when_told() {
    let mut g = flat();
    let (a, b, s) = (put(&mut g, "medium-electric-pole", 100, 100, 0), put(&mut g, "medium-electric-pole", 120, 100, 0), put(&mut g, "power-switch", 109, 100, 0));
    wire(&mut g, Hue::Copper, (a, 0), (s, 0)); wire(&mut g, Hue::Copper, (s, 1), (b, 0));
    // Nine tiles is as far as they reach: set the poles nearer if this fails.
    run(&mut g, 1);
    let same = |g: &Game| g.layout.net[a as usize] == g.layout.net[b as usize];
    assert!(!same(&g), "off, as it is built");
    part(&mut g, s, Part::Switch { on: true }); run(&mut g, 2); assert!(same(&g));
    let k = constant(&mut g, 110, 104, &[]); red(&mut g, s, k);
    change(&mut g, s, |c| { c.enable = true; c.cond = cond(v("A"), Cmp::Less, 10); }); run(&mut g, 2); assert!(same(&g));
    tell(&mut g, k, &[(v("A"), 10)]); run(&mut g, 2); assert!(!same(&g));
}

#[test]
fn lamps_shine_when_told_and_in_the_color_told() {
    let mut g = powered();
    let (l, k) = (put(&mut g, "small-lamp", 98, 98, 0), constant(&mut g, 99, 95, &[]));
    run(&mut g, 2); let lit = |g: &Game| g.lit(g.s.world.get(l).unwrap());
    assert!(!lit(&g), "not by day");
    red(&mut g, l, k); change(&mut g, l, |c| { c.enable = true; c.cond = cond(v("A"), Cmp::More, 0); }); tell(&mut g, k, &[(v("A"), 1), (v("green"), 1), (v("blue"), 5)]); run(&mut g, 2);
    assert!(lit(&g)); assert_eq!(g.s.world.get(l).unwrap().status, Status::Working);
    let color = |g: &Game| g.lamp_color(g.s.world.get(l).unwrap());
    assert_eq!(color(&g), [255, 255, 191]);
    change(&mut g, l, |c| if let Part::Lamp(x) = &mut c.part { x.colors = true; }); run(&mut g, 1);
    assert_eq!(color(&g), HUES[1].1, "green comes before blue");
    change(&mut g, l, |c| if let Part::Lamp(x) = &mut c.part { x.way = Colors::Parts; }); tell(&mut g, k, &[(v("A"), 1), (v("red"), 999), (v("blue"), 70)]); run(&mut g, 2);
    assert_eq!(color(&g), [255, 0, 70]);
    change(&mut g, l, |c| if let Part::Lamp(x) = &mut c.part { x.way = Colors::Packed; }); tell(&mut g, k, &[(v("A"), 1), (v("white"), 0x102030)]); run(&mut g, 2);
    assert_eq!(color(&g), [0x10, 0x20, 0x30]);
    tell(&mut g, k, &[]); run(&mut g, 2); assert!(!lit(&g));
}

#[test]
fn speakers_play_and_raise_alerts() {
    let mut g = powered();
    let (s, k) = (put(&mut g, "programmable-speaker", 98, 98, 0), constant(&mut g, 99, 95, &[])); red(&mut g, s, k);
    change(&mut g, s, |c| { c.cond = cond(v("A"), Cmp::More, 0); if let Part::Speaker(x) = &mut c.part { x.alert = true; x.text = "Out of coal".into(); } }); run(&mut g, 5);
    assert!(g.speaker_alerts().is_empty());
    tell(&mut g, k, &[(v("A"), 1)]); run(&mut g, 5);
    assert_eq!(g.speaker_alerts().iter().map(|a| a.2.as_str()).collect::<Vec<_>>(), ["Out of coal"]);
    let notes = |g: &mut Game| { let mut n = std::collections::BTreeSet::new(); for _ in 0..120 { run(g, 1); n.insert(g.s.circuits.sounding[&s].1); } n.len() };
    let one = notes(&mut g); change(&mut g, s, |c| if let Part::Speaker(x) = &mut c.part { x.polyphony = true; }); let many = notes(&mut g);
    assert!((4..=5).contains(&one) && (20..=21).contains(&many), "{one} {many}");
}

#[test]
fn a_display_panel_shows_the_first_message_that_fits() {
    let mut g = flat();
    let (d, k) = (put(&mut g, "display-panel", 98, 98, 0), constant(&mut g, 99, 95, &[])); red(&mut g, d, k);
    let (coal, iron) = (it(&g, "coal"), it(&g, "iron-plate"));
    let m = |c, i, t: &str| Message { cond: c, icon: Some(i), text: t.into() };
    part(&mut g, d, Part::Panel(Panel { list: vec![m(cond(coal, Cmp::Less, 5), coal, "coal is short"), m(cond(ANYTHING, Cmp::More, 50), ANYTHING, "plenty")], ..Default::default() }));
    let show = |g: &Game| g.shown(g.s.world.get(d).unwrap());
    run(&mut g, 2); assert_eq!(show(&g), Some((Some(coal), "coal is short".into())));
    tell(&mut g, k, &[(coal, 6)]); run(&mut g, 2); assert_eq!(show(&g), None);
    tell(&mut g, k, &[(coal, 6), (iron, 60)]); run(&mut g, 2); assert_eq!(show(&g), Some((Some(iron), "plenty".into())));
}

#[test]
fn gates_open_when_told_and_tell_who_comes() {
    let mut g = flat();
    let (w, a, _b) = (put(&mut g, "stone-wall", 99, 100, 0), put(&mut g, "gate", 100, 100, 0), put(&mut g, "gate", 101, 100, 0));
    let k = constant(&mut g, 99, 96, &[]); red(&mut g, w, k);
    let phase = |g: &Game| g.s.world.get(a).unwrap().phase;
    let to = |g: &mut Game, x: i32, y: i32| { g.s.player.x = x * T + T / 2; g.s.player.y = y * T + T / 2; };
    change(&mut g, w, |c| c.set(Op::Player, true, Some(v("G"))));
    to(&mut g, 100, 120); run(&mut g, 30); assert_eq!((phase(&g), g.signals(w).get(v("G"))), (0, 0));
    to(&mut g, 100, 102); run(&mut g, 30); assert_eq!((phase(&g), g.signals(w).get(v("G"))), (16, 1));
    // With a condition of its own it opens for that alone.
    change(&mut g, w, |c| { c.enable = true; c.cond = cond(v("A"), Cmp::More, 0); }); run(&mut g, 30); assert_eq!((phase(&g), g.signals(w).get(v("G"))), (0, 1));
    tell(&mut g, k, &[(v("A"), 1)]); to(&mut g, 100, 120); run(&mut g, 30); assert_eq!(phase(&g), 16);
}

#[test]
fn a_mine_goes_off_when_told() {
    let mut g = flat();
    let (m, k) = (put(&mut g, "land-mine", 100, 100, 0), constant(&mut g, 104, 100, &[])); red(&mut g, m, k);
    change(&mut g, m, |c| { c.enable = true; c.cond = cond(v("A"), Cmp::More, 0); }); run(&mut g, 200);
    assert!(g.s.world.get(m).is_some());
    tell(&mut g, k, &[(v("A"), 1)]); run(&mut g, 3); assert!(g.s.world.at(100, 100).is_none());
}

#[test]
fn turrets_tell_their_ammunition_and_can_be_switched_off() {
    let mut g = flat();
    let (t, k) = (put(&mut g, "gun-turret", 100, 100, 0), constant(&mut g, 104, 100, &[])); red(&mut g, t, k);
    fill(&mut g, t, "firearm-magazine", 7);
    change(&mut g, t, |c| { c.set(Op::Ammo, true, None); c.enable = true; c.cond = cond(v("A"), Cmp::Equal, 0); }); run(&mut g, 2);
    assert_eq!(g.signals(t).get(it(&g, "firearm-magazine")), 7); assert_ne!(g.s.world.get(t).unwrap().status, Status::Disabled);
    tell(&mut g, k, &[(v("A"), 1)]); run(&mut g, 2); assert_eq!(g.s.world.get(t).unwrap().status, Status::Disabled);
}

#[test]
fn a_reactor_tells_its_heat_and_fuel() {
    let mut g = flat();
    let (r, p) = (put(&mut g, "nuclear-reactor", 100, 100, 0), probe(&mut g, 107, 102)); red(&mut g, r, p);
    fill(&mut g, r, "uranium-fuel-cell", 5);
    change(&mut g, r, |c| { c.set(Op::Heat, true, Some(v("T"))); c.set(Op::Fuel, true, None); }); run(&mut g, 600);
    let e = g.s.world.get(r).unwrap();
    assert!(g.signals(p).get(v("T")) > 15); assert_eq!((g.signals(p).get(v("T")) as i64, g.signals(p).get(it(&g, "uranium-fuel-cell"))), (g.degrees(e), 5));
}

#[test]
fn a_lab_tells_the_cost_and_chooses_the_research() {
    let mut g = powered();
    // As at the start of a game but for what the test needs.
    for d in g.s.research.done.iter_mut() { *d = true; }
    let t = |g: &Game, s: &str| g.p.techs.iter().position(|t| t.id == s).unwrap();
    let (a, b) = (t(&g, "logistics"), t(&g, "lamp")); g.s.research.done[a] = false; g.s.research.done[b] = false; g.s.research.current = Some(a);
    let (l, k) = (put(&mut g, "lab", 95, 98, 0), constant(&mut g, 99, 95, &[])); red(&mut g, l, k);
    change(&mut g, l, |c| c.set(Op::Cost, true, None)); run(&mut g, 2);
    assert_eq!(g.signals(l).get(it(&g, "automation-science-pack")) as i64, g.cost(a));
    change(&mut g, l, |c| { c.set(Op::Cost, false, None); c.set(Op::SetResearch, true, None); c.tech = Some(b as u16); c.cond = cond(v("A"), Cmp::More, 0); });
    tell(&mut g, k, &[(v("A"), 1)]); run(&mut g, 2); g.queue_tick();
    assert_eq!(g.s.research.current, Some(b)); assert!(g.research_ruled());
}

// ---- keeping wires ----

#[test]
fn a_saved_game_goes_on_exactly_as_it_would_have() {
    let mut s = Session::new(include_str!("../data/base.json"), 1).unwrap(); clear(&mut s.g);
    let g = &mut s.g;
    put(g, "substation", 100, 100, 0); for k in 0..4 { put(g, "solar-panel", 102 + k * 3, 106, 0); }
    let (one, d) = (constant(g, 97, 98, &[(v("C"), 1)]), put(g, "decider-combinator", 97, 100, 2));
    part(g, d, decide(vec![when(cond(v("C"), Cmp::Less, 30))], vec![copies(v("C"))], vec![]));
    red(g, one, d); wire(g, Hue::Red, (d, 1), (d, 0));
    s.run(47);
    let mut t = Session::load(&s.save()).unwrap();
    for _ in 0..40 { s.run(1); t.run(1); assert_eq!(s.g.signals(d), t.g.signals(d)); }
    assert!(s.g.signals(d).get(v("C")) > 0);
}

// ---- by mouse and keyboard ----

/// A player at (100, 100) on empty powered ground with some things to build.
fn hands() -> Session {
    let mut s = Session::new(include_str!("../data/base.json"), 1).unwrap();
    s.g = powered();
    let g = &mut s.g;
    g.s.player.x = 98 * T; g.s.player.y = 98 * T;
    g.s.player.inv.resize(120, Stack::default());
    let p = g.p.clone();
    for (i, n) in [("iron-plate", 200), ("fast-inserter", 10), ("inserter", 10), ("small-electric-pole", 20), ("small-lamp", 10), ("arithmetic-combinator", 5), ("iron-chest", 5), ("constant-combinator", 5)] { g.s.player.add(&p, p.item(i), n); }
    g.refresh();
    s
}
fn key(s: &mut Session, k: &str) {
    let mut parts: Vec<&str> = k.split('+').collect();
    let last = parts.pop().unwrap();
    for m in &parts { s.event(&Event::KeyDown { key: m.to_string() }); }
    s.event(&Event::KeyDown { key: last.into() }); s.run(2); s.event(&Event::KeyUp { key: last.into() });
    for m in &parts { s.event(&Event::KeyUp { key: m.to_string() }); }
}
fn text(s: &mut Session, t: &str) { for c in t.chars() { let k = if c == ' ' { "space".into() } else if c.is_uppercase() { format!("shift+{}", c.to_lowercase()) } else { c.to_string() }; key(s, &k); } }
fn mouse(s: &mut Session, mods: &[&str], b: &str, (x, y): (i32, i32)) {
    s.event(&Event::Move { x, y, ticks: 2 });
    for m in mods { s.event(&Event::KeyDown { key: m.to_string() }); }
    s.event(&Event::Down { button: b.into() }); s.run(1); s.event(&Event::Up { button: b.into() }); s.run(1);
    for m in mods { s.event(&Event::KeyUp { key: m.to_string() }); }
}
/// The middle of a tile on the screen.
fn on(s: &Session, x: i32, y: i32) -> (i32, i32) { s.ui.to_screen(&s.g, x * T + T / 2, y * T + T / 2) }
fn click(s: &mut Session, x: i32, y: i32) { let q = on(s, x, y); mouse(s, &[], "left", q); }
/// Press a part of the open window.
fn tap(s: &mut Session, d: Do) { tap_with(s, d, "left") }
fn tap_with(s: &mut Session, d: Do, b: &str) {
    let r = s.ui.scene(&s.g).iter().rev().find_map(|e| match e {
        Elem::Slot { r, act, .. } | Elem::Button { r, act, .. } | Elem::Tab { r, act, .. } | Elem::Glyph { r, act, .. } if *act == Act::Circuit(d) => Some(*r),
        Elem::Circuit(b) => b.target().filter(|t| t.1 == Act::Circuit(d)).map(|t| t.0), _ => None }).unwrap_or_else(|| panic!("nothing to press for {d:?}"));
    mouse(s, &[], b, (r.x + r.w / 2, r.y + r.h / 2));
}
/// Choose a signal for a slot by searching for its name.
fn choose(s: &mut Session, at: Spot, name: &str, k: Sig) { tap(s, Do::Spot(at)); key(s, "ctrl+f"); text(s, name); tap(s, Do::Sig(k)); }
fn number(s: &mut Session, at: Spot, n: &str) { tap(s, Do::Spot(at)); text(s, n); key(s, "enter"); }
fn set_of(s: &Session, id: u32) -> Circuit { s.g.circuit(s.g.s.world.get(id).unwrap()) }
fn tied(s: &Session, a: u32, b: u32, hue: Hue) -> bool { s.g.s.world.get(a).unwrap().cables.iter().any(|c| c.to == b && c.hue == hue) }

#[test]
fn wires_are_strung_with_alt_r_and_the_same_again_takes_them_off() {
    let mut s = hands();
    let (c, l, m) = (put(&mut s.g, "iron-chest", 96, 95, 0), put(&mut s.g, "small-lamp", 100, 95, 0), put(&mut s.g, "small-lamp", 100, 97, 0));
    let far = put(&mut s.g, "small-lamp", 90, 102, 0);
    key(&mut s, "alt+r");
    // From one thing to the next: the wire goes on from the last one clicked.
    click(&mut s, 96, 95); click(&mut s, 100, 95); click(&mut s, 100, 97);
    assert!(tied(&s, c, l, Hue::Red) && tied(&s, l, m, Hue::Red) && !tied(&s, c, m, Hue::Red));
    // Too far: nothing happens, and it is said.
    click(&mut s, 90, 102);
    assert!(!tied(&s, m, far, Hue::Red) && s.g.s.world.get(far).unwrap().cables.is_empty());
    // The same two again take the wire off.  Ctrl+Z puts it back.
    click(&mut s, 100, 95);
    assert!(!tied(&s, l, m, Hue::Red));
    key(&mut s, "ctrl+z");
    assert!(tied(&s, l, m, Hue::Red));
    // Green beside red.
    key(&mut s, "q"); key(&mut s, "alt+g");
    click(&mut s, 96, 95); click(&mut s, 100, 95);
    assert!(tied(&s, c, l, Hue::Red) && tied(&s, c, l, Hue::Green));
    // With Q the hand is a hand again.
    key(&mut s, "q"); click(&mut s, 100, 97);
    assert_eq!(s.ui.open, Open::Entity(m));
}
#[test]
fn each_half_of_a_combinator_has_its_own_terminal() {
    let mut s = hands();
    // It faces east: its left half takes in and its right half gives out.
    let a = put(&mut s.g, "arithmetic-combinator", 98, 95, 1);
    let (l, r) = (put(&mut s.g, "small-lamp", 95, 95, 0), put(&mut s.g, "small-lamp", 102, 95, 0));
    key(&mut s, "alt+r"); click(&mut s, 95, 95); click(&mut s, 98, 95);
    key(&mut s, "q"); key(&mut s, "alt+r"); click(&mut s, 102, 95); click(&mut s, 99, 95);
    let c = &s.g.s.world.get(a).unwrap().cables;
    assert!(c.iter().any(|c| c.to == l && c.from == 0) && c.iter().any(|c| c.to == r && c.from == 1));
}
#[test]
fn a_lamp_is_set_in_its_window() {
    let mut s = hands();
    let (c, l) = (put(&mut s.g, "iron-chest", 96, 95, 0), put(&mut s.g, "small-lamp", 100, 95, 0));
    let plate = it(&s.g, "iron-plate");
    key(&mut s, "alt+r"); click(&mut s, 96, 95); click(&mut s, 100, 95); key(&mut s, "q");
    click(&mut s, 100, 95);
    tap(&mut s, Do::Enable);
    choose(&mut s, Spot::Left(At::Main), "iron plate", plate);
    tap(&mut s, Do::Open(Menu::Cmp(At::Main))); tap(&mut s, Do::Choose(Menu::Cmp(At::Main), Cmp::ALL.iter().position(|x| *x == Cmp::AtLeast).unwrap() as u8));
    number(&mut s, Spot::Right(At::Main), "1k");
    tap(&mut s, Do::Always);
    let k = set_of(&s, l);
    assert!(k.enable && k.cond == Cond::new(plate, Cmp::AtLeast, Value::Num(1000)));
    key(&mut s, "e");
    assert_eq!(s.ui.open, Open::None);
    fill(&mut s.g, c, "iron-plate", 999); s.run(5);
    assert!(!s.g.lit(s.g.s.world.get(l).unwrap()));
    fill(&mut s.g, c, "iron-plate", 1); s.run(5);
    assert!(s.g.lit(s.g.s.world.get(l).unwrap()));
    // Undo goes back one setting at a time.
    key(&mut s, "ctrl+z"); key(&mut s, "ctrl+z");
    assert_ne!(set_of(&s, l).cond.right, Value::Num(1000));
}
#[test]
fn combinators_are_set_in_their_windows() {
    let mut s = hands();
    let (k, a, d, l) = (put(&mut s.g, "constant-combinator", 92, 95, 0), put(&mut s.g, "arithmetic-combinator", 95, 95, 1), put(&mut s.g, "decider-combinator", 99, 95, 1), put(&mut s.g, "small-electric-pole", 103, 95, 0));
    key(&mut s, "alt+r");
    click(&mut s, 92, 95); click(&mut s, 95, 95); key(&mut s, "q"); key(&mut s, "alt+r");
    click(&mut s, 96, 95); click(&mut s, 99, 95); key(&mut s, "q"); key(&mut s, "alt+r");
    click(&mut s, 100, 95); click(&mut s, 103, 95); key(&mut s, "q");
    // A constant one: 7 A and 5 iron plates.
    click(&mut s, 92, 95);
    choose(&mut s, Spot::Const(0, 0), "signal a", v("A")); text(&mut s, "7"); key(&mut s, "enter");
    let plate = it(&s.g, "iron-plate");
    choose(&mut s, Spot::Const(0, 1), "iron plate", plate); text(&mut s, "5"); key(&mut s, "enter");
    key(&mut s, "e");
    // Each times 3.
    click(&mut s, 95, 95);
    choose(&mut s, Spot::A, "each", v("each"));
    number(&mut s, Spot::B, "3");
    choose(&mut s, Spot::Out, "each", v("each"));
    key(&mut s, "e");
    // If A is more than 20 and iron plates more than 20, or iron plates are 15: A with its count and one B.
    click(&mut s, 99, 95);
    choose(&mut s, Spot::Left(At::Clause(0)), "signal a", v("A")); number(&mut s, Spot::Right(At::Clause(0)), "20");
    tap(&mut s, Do::AddClause(false));
    choose(&mut s, Spot::Left(At::Clause(1)), "iron plate", plate); number(&mut s, Spot::Right(At::Clause(1)), "20");
    choose(&mut s, Spot::Send(false, 0), "signal a", v("A"));
    s.run(5);
    assert_eq!(s.g.signals(l), Signals::default());
    tap(&mut s, Do::AddClause(true));
    choose(&mut s, Spot::Left(At::Clause(2)), "iron plate", plate); tap(&mut s, Do::Open(Menu::Cmp(At::Clause(2)))); tap(&mut s, Do::Choose(Menu::Cmp(At::Clause(2)), Cmp::ALL.iter().position(|x| *x == Cmp::Equal).unwrap() as u8)); number(&mut s, Spot::Right(At::Clause(2)), "15");
    tap(&mut s, Do::AddSend(false));
    choose(&mut s, Spot::Send(false, 1), "signal b", v("B")); tap(&mut s, Do::Count(false, 1));
    key(&mut s, "e"); s.run(5);
    let out = s.g.signals(l);
    assert_eq!((out.get(v("A")), out.get(v("B")), out.get(plate)), (21, 1, 0));
    // The constant one is switched off in its window.
    click(&mut s, 92, 95); tap(&mut s, Do::Power); s.run(5);
    assert_eq!(s.g.signals(l), Signals::default());
    let _ = (k, a, d);
}
#[test]
fn a_speaker_a_panel_and_a_switch_are_set_in_their_windows() {
    let mut s = hands();
    let (k, sp, pa) = (constant(&mut s.g, 95, 95, &[(v("A"), 1)]), put(&mut s.g, "programmable-speaker", 98, 95, 0), put(&mut s.g, "display-panel", 101, 95, 0));
    red(&mut s.g, k, sp); red(&mut s.g, sp, pa); s.run(2);
    click(&mut s, 98, 95);
    choose(&mut s, Spot::Left(At::Main), "signal a", v("A"));
    tap(&mut s, Do::Alert);
    let q = s.ui.scene(&s.g).iter().find_map(|e| match e { Elem::Field { r, field: millwright::ui::Field::Circuit(Text::Alert), .. } => Some((r.x + 20, r.y + 8)), _ => None }).unwrap();
    mouse(&mut s, &[], "left", q); text(&mut s, "Out of coal"); key(&mut s, "enter"); s.run(3);
    assert_eq!(s.g.speaker_alerts().iter().map(|a| a.2.clone()).collect::<Vec<_>>(), ["Out of coal"]);
    key(&mut s, "escape");
    click(&mut s, 101, 95);
    let coal = it(&s.g, "coal"); tap(&mut s, Do::AddMsg);
    choose(&mut s, Spot::MsgIcon(0), "coal", coal); choose(&mut s, Spot::Left(At::Msg(0)), "signal a", v("A"));
    s.run(2);
    assert_eq!(s.g.shown(s.g.s.world.get(pa).unwrap()).map(|x| x.0), Some(Some(it(&s.g, "coal"))));
    key(&mut s, "escape");
    // A power switch: copper to each side, then on and off by its button.
    let far = put(&mut s.g, "small-electric-pole", 96, 90, 0); let lamp = put(&mut s.g, "small-lamp", 95, 89, 0);
    let near = put(&mut s.g, "small-electric-pole", 103, 94, 0);
    for id in [far, near] { for o in std::mem::take(&mut s.g.s.world.get_mut(id).unwrap().wires) { s.g.s.world.get_mut(o).unwrap().wires.retain(|x| *x != id); } }
    let sw = put(&mut s.g, "power-switch", 99, 90, 0); s.g.s.world.version += 1; s.g.refresh();
    change(&mut s.g, lamp, |c| if let Part::Lamp(l) = &mut c.part { l.always = true; });
    key(&mut s, "alt+c"); click(&mut s, 96, 90); let q = s.ui.to_screen(&s.g, 99 * T + T / 2, 91 * T); mouse(&mut s, &[], "left", q);
    key(&mut s, "q"); key(&mut s, "alt+c"); click(&mut s, 103, 94); let q = s.ui.to_screen(&s.g, 100 * T + T / 2, 91 * T); mouse(&mut s, &[], "left", q); 
    key(&mut s, "q"); key(&mut s, "alt+c"); click(&mut s, 103, 94); click(&mut s, 100, 100);
    key(&mut s, "q"); s.run(3);
    let sub = s.g.s.world.at(100, 100).unwrap().id;
    let powered = |s: &Session| s.g.layout.net[lamp as usize] == s.g.layout.net[sub as usize];
    assert_eq!(s.g.layout.net[near as usize], s.g.layout.net[sub as usize]);
    assert!(!powered(&s), "the switch starts off");
    let q = s.ui.to_screen(&s.g, 100 * T, 91 * T); mouse(&mut s, &[], "left", q);
    assert_eq!(s.ui.open, Open::Entity(sw));
    tap(&mut s, Do::Power); s.run(3);
    assert!(powered(&s));
}
#[test]
fn a_logistic_condition_is_set_on_the_second_page() {
    let mut s = hands();
    let i = put(&mut s.g, "inserter", 97, 95, 0);
    click(&mut s, 97, 95);
    // The button in the title bar opens the page beside the window.
    let r = s.ui.scene(&s.g).iter().find_map(|e| match e { Elem::Glyph { r, act, .. } if *act == Act::Circuit(Do::Page(2)) => Some(*r), _ => None }).unwrap();
    mouse(&mut s, &[], "left", (r.x + 8, r.y + 8));
    tap(&mut s, Do::Robots);
    let plate = it(&s.g, "iron-plate");
    choose(&mut s, Spot::Left(At::Stock), "iron plate", plate); number(&mut s, Spot::Right(At::Stock), "-4");
    let k = set_of(&s, i);
    assert!(k.robots && k.stock == Cond::new(plate, Cmp::More, Value::Num(-4)));
}
#[test]
fn settings_and_wires_travel_with_copies_and_upgrades() {
    let mut s = hands();
    let (c, i, l) = (put(&mut s.g, "iron-chest", 96, 95, 0), put(&mut s.g, "inserter", 97, 95, 1), put(&mut s.g, "small-lamp", 98, 97, 0));
    red(&mut s.g, c, i); wire(&mut s.g, Hue::Green, (i, 0), (l, 0));
    change(&mut s.g, i, |k| { k.enable = true; k.cond = cond(v("A"), Cmp::Less, 3); });
    let other = put(&mut s.g, "inserter", 100, 95, 1);
    s.run(2);
    // Shift and the right button copy, shift and the left button paste.
    let (q, r) = (on(&s, 97, 95), on(&s, 100, 95));
    mouse(&mut s, &["shift"], "right", q); mouse(&mut s, &["shift"], "left", r);
    assert_eq!(set_of(&s, other).cond, cond(v("A"), Cmp::Less, 3));
    // A faster one put on top keeps the wires and the condition.
    let f = s.g.p.item("fast-inserter"); s.g.grab(f); click(&mut s, 97, 95); key(&mut s, "q");
    let now = s.g.s.world.at(97, 95).unwrap().clone();
    assert_eq!(s.g.p.ents[now.p as usize].id, "fast-inserter");
    assert!(tied(&s, now.id, c, Hue::Red) && tied(&s, now.id, l, Hue::Green) && tied(&s, c, now.id, Hue::Red));
    assert_eq!(set_of(&s, now.id).cond, cond(v("A"), Cmp::Less, 3));
    // Copied and pasted as ghosts, then built: the copies are tied to each other, not to what they were copied from.
    key(&mut s, "ctrl+c");
    let (a, b) = (on(&s, 96, 95), on(&s, 98, 97));
    s.event(&Event::Move { x: a.0, y: a.1, ticks: 2 }); s.event(&Event::Down { button: "left".into() }); s.run(1); s.event(&Event::Move { x: b.0, y: b.1, ticks: 6 }); s.run(1); s.event(&Event::Up { button: "left".into() }); s.run(1);
    click(&mut s, 97, 102); key(&mut s, "q");
    let ghosts: Vec<(i32, i32)> = s.g.s.player.plans.ghosts.values().map(|g| (g.x, g.y)).collect();
    assert_eq!(ghosts.len(), 3);
    for (x, y) in ghosts { let what = s.g.s.player.plans.ghost_at(x, y).unwrap().1.p; let k = s.g.p.items.iter().position(|i| i.place == Some(what)).unwrap() as Id; s.g.grab(k); click(&mut s, x, y); key(&mut s, "q"); }
    let at = |s: &Session, dx: i32, dy: i32| s.g.s.world.at(96 + dx, 95 + dy).unwrap().id;
    let (dx, dy) = (0, 6);
    let (c2, i2, l2) = (at(&s, dx, dy), at(&s, dx + 1, dy), at(&s, dx + 2, dy + 2));
    assert!(tied(&s, c2, i2, Hue::Red) && tied(&s, i2, l2, Hue::Green) && !tied(&s, c2, now.id, Hue::Red));
    assert_eq!(set_of(&s, i2).cond, cond(v("A"), Cmp::Less, 3));
}
#[test]
fn shift_click_strips_a_pole() {
    let mut s = hands();
    let poles: Vec<u32> = (0..3).map(|k| put(&mut s.g, "small-electric-pole", 94 + k * 4, 94, 0)).collect();
    red(&mut s.g, poles[0], poles[1]); red(&mut s.g, poles[1], poles[2]); s.run(1);
    let q = on(&s, 98, 94);
    // First the copper goes, then the rest.
    mouse(&mut s, &["shift"], "left", q);
    assert!(s.g.s.world.get(poles[1]).unwrap().wires.is_empty() && tied(&s, poles[0], poles[1], Hue::Red));
    mouse(&mut s, &["shift"], "left", q);
    assert!(s.g.s.world.get(poles[1]).unwrap().cables.is_empty());
    key(&mut s, "ctrl+z"); key(&mut s, "ctrl+z");
    assert!(tied(&s, poles[0], poles[1], Hue::Red) && !s.g.s.world.get(poles[1]).unwrap().wires.is_empty());
}
#[test]
fn every_circuit_window_draws_and_fits_the_screen() {
    let mut s = hands();
    let p = s.g.p.clone();
    let k = constant(&mut s.g, 95, 92, &[(v("A"), 1), (v("red"), 2)]);
    for e in p.ents.iter().filter(|e| !e.kind.wild() && !rows(&p, p.ent(&e.id)).is_empty() || heeds(e.kind).is_some() || matches!(e.kind, Kind::Combinator | Kind::Panel | Kind::Pole)) {
        let id = put(&mut s.g, &e.id, 97, 88, 0);
        if s.g.s.world.get(id).is_none() { continue; }
        wire(&mut s.g, Hue::Red, (k, 0), (id, 0)); s.run(1);
        s.ui.open = Open::Entity(id);
        for page in [0, 1, 2] {
            s.ui.more.circuit.page = page;
            for x in s.ui.scene(&s.g) { if let Elem::Panel { r, title } = x { assert!(r.x >= 0 && r.y >= 0 && r.x + r.w <= 1280 && r.y + r.h <= 720, "{}: {title} {r:?}", e.id); } }
            s.frame();
        }
        s.ui.open = Open::None; s.g.s.world.remove(id); s.g.s.world.version += 1; s.g.refresh();
    }
}
#[test]
fn a_named_group_of_constants_is_shared_with_requests() {
    let mut s = hands();
    let (a, b, c) = (put(&mut s.g, "constant-combinator", 94, 95, 0), put(&mut s.g, "constant-combinator", 97, 95, 0), put(&mut s.g, "requester-chest", 100, 95, 0));
    let (plate, coal) = (it(&s.g, "iron-plate"), it(&s.g, "coal"));
    s.g.edit_sections(c, |l| l.push(millwright::personal::Section { times: 1000, name: "Train".into(), on: true, asks: vec![millwright::personal::Ask { item: plate.item().unwrap(), min: 50, max: Some(80) }] }));
    let group = |s: &Session, id: u32| match set_of(s, id).part { Part::Constant { groups, .. } => groups[0].clone(), _ => unreachable!() };
    // Typing a name that is in use brings what it holds.
    for x in [94, 97] {
        click(&mut s, x, 95);
        let q = s.ui.scene(&s.g).iter().find_map(|e| match e { Elem::Field { r, field: millwright::ui::Field::Circuit(Text::Group(0)), .. } => Some((r.x + 20, r.y + 8)), _ => None }).unwrap();
        mouse(&mut s, &[], "left", q); text(&mut s, "Train"); key(&mut s, "enter"); key(&mut s, "escape");
        assert_eq!(s.ui.open, Open::None);
    }
    assert_eq!((group(&s, a).name, group(&s, a).rows), ("Train".into(), vec![Some((plate, 50))]));
    // A signal added in one is in the other, and what is an item is asked for, without a most.
    click(&mut s, 94, 95);
    choose(&mut s, Spot::Const(0, 1), "coal", coal); text(&mut s, "20"); key(&mut s, "enter");
    choose(&mut s, Spot::Const(0, 2), "signal a", v("A")); text(&mut s, "3"); key(&mut s, "enter");
    assert_eq!(group(&s, b).rows, vec![Some((plate, 50)), Some((coal, 20)), Some((v("A"), 3))]);
    let asks = s.g.sections(c)[1].asks.clone();
    assert_eq!(asks.iter().map(|a| (Sig::Item(a.item), a.min, a.max)).collect::<Vec<_>>(), [(plate, 50, Some(80)), (coal, 20, None)]);
    // And back: less asked for, less told. The letter stays.
    s.g.edit_sections(c, |l| { l[1].asks.remove(1); });
    assert_eq!(group(&s, a).rows, vec![Some((plate, 50)), Some((v("A"), 3))]);
}
#[test]
fn a_mined_pole_leaves_its_neighbours_joined_and_a_destroyed_one_does_not() {
    for mined in [true, false] {
        let mut s = hands();
        let poles: Vec<u32> = [92, 95, 98].iter().map(|x| { let p = s.g.p.clone(); s.g.s.world.place_raw(&p, p.ent("small-electric-pole"), *x, 94, 0) }).collect();
        red(&mut s.g, poles[0], poles[1]); red(&mut s.g, poles[1], poles[2]); s.run(2);
        if mined {
            let (x, y) = on(&s, 95, 94);
            s.event(&Event::Move { x, y, ticks: 2 }); s.event(&Event::Down { button: "right".into() }); s.run(60); s.event(&Event::Up { button: "right".into() });
        } else { s.g.hurt_entity(poles[1], millwright::combat::Harm::Physical, 1_000_000_000); s.run(2); }
        assert!(s.g.s.world.at(95, 94).is_none());
        assert_eq!(tied(&s, poles[0], poles[2], Hue::Red), mined);
    }
}
#[test]
fn pumps_boilers_guns_and_silos_tell_and_heed() {
    let mut g = powered();
    let k = constant(&mut g, 100, 96, &[(v("A"), 1)]);
    // A pump takes its filter from a signal and stops when told; so do a boiler, an offshore pump, an exchanger and a gun.
    let water = it(&g, "water");
    let m = put(&mut g, "pump", 97, 99, 0); red(&mut g, k, m);
    change(&mut g, m, |c| c.set(Op::SetFilter, true, None)); tell(&mut g, k, &[(v("A"), 1), (water, 5)]); run(&mut g, 2);
    assert_eq!(g.s.world.get(m).unwrap().setup.filters, vec![water.item().unwrap()]);
    for (e, x, y) in [("pump", 97, 103), ("offshore-pump", 95, 96), ("boiler", 102, 92), ("heat-exchanger", 98, 92), ("artillery-turret", 104, 95)] {
        let id = put(&mut g, e, x, y, 0); red(&mut g, k, id);
        change(&mut g, id, |c| { c.enable = true; c.cond = cond(v("A"), Cmp::More, 1); }); tell(&mut g, k, &[(v("A"), 1)]); run(&mut g, 2);
        assert!(g.off(id), "{e}"); tell(&mut g, k, &[(v("A"), 2)]); run(&mut g, 2); assert!(!g.off(id), "{e}");
    }
    // What they tell.
    let read = |g: &mut Game, e: &str, x: i32, y: i32, op: Op, s: Option<Sig>| { let id = put(g, e, x, y, 0); let q = probe(g, x - 1, y); red(g, id, q); change(g, id, |c| c.set(op, true, s)); (id, q) };
    let (b, q) = read(&mut g, "boiler", 60, 60, Op::Fuel, None); fill(&mut g, b, "coal", 5); run(&mut g, 2); assert_eq!(g.signals(q).get(it(&g, "coal")), 5);
    let (b, q) = read(&mut g, "artillery-turret", 60, 70, Op::Ammo, None); fill(&mut g, b, "artillery-shell", 7); run(&mut g, 2); assert_eq!(g.signals(q).get(it(&g, "artillery-shell")), 7);
    let (b, q) = read(&mut g, "rocket-silo", 60, 80, Op::Contents, None); fill(&mut g, b, "rocket-fuel", 9); run(&mut g, 2); assert_eq!(g.signals(q).get(it(&g, "rocket-fuel")), 9);
    let (_, q) = read(&mut g, "heat-pipe", 60, 95, Op::Heat, Some(v("T"))); run(&mut g, 2); assert_eq!(g.signals(q).get(v("T")), 15);
}

// ---- Differences found by a second reading ----

fn drag(s: &mut Session, mods: &[&str], a: (i32, i32), b: (i32, i32)) {
    let (a, b) = (on(s, a.0, a.1), on(s, b.0, b.1));
    for m in mods { s.event(&Event::KeyDown { key: m.to_string() }); }
    s.event(&Event::Move { x: a.0, y: a.1, ticks: 2 }); s.event(&Event::Down { button: "left".into() }); s.run(1);
    s.event(&Event::Move { x: b.0, y: b.1, ticks: 40 }); s.run(1); s.event(&Event::Up { button: "left".into() }); s.run(1);
    for m in mods { s.event(&Event::KeyUp { key: m.to_string() }); }
}
fn joined(s: &Session, a: (i32, i32), b: (i32, i32)) -> bool { let id = |q: (i32, i32)| s.g.s.world.at(q.0, q.1).map(|e| e.id); let (Some(a), Some(b)) = (id(a), id(b)) else { return false }; s.g.s.world.get(a).unwrap().wires.contains(&b) }
/// Build every planned pole by hand.
fn build_poles(s: &mut Session) {
    let at: Vec<(i32, i32)> = s.g.s.player.plans.ghosts.values().map(|g| (g.x, g.y)).collect();
    let k = s.g.p.item("small-electric-pole"); s.g.grab(k);
    for q in at { click(s, q.0, q.1); }
    key(s, "q");
}

#[test]
fn each_with_each_pairs_a_signal_with_its_namesake() {
    let (a, b, c) = (v("A"), v("B"), v("C"));
    let (r, g) = (Wires { red: true, green: false }, Wires { red: false, green: true });
    let work = |sum, out| makes("arithmetic-combinator", Part::Arith(Arith { a: Value::Sig(EACH), a_from: r, sum, b: Value::Sig(EACH), b_from: g, out: Some(out) }), &[(a, 50), (b, 7)], &[(a, 3), (c, 4)]);
    assert_eq!(work(Sum::Plus, EACH), Signals::of(&[(a, 53), (b, 7), (c, 4)]));
    assert_eq!(work(Sum::Minus, EACH), Signals::of(&[(a, 47), (b, 7), (c, -4)]));
    assert_eq!(work(Sum::Times, EACH), Signals::of(&[(a, 150)]));
    assert_eq!(work(Sum::Plus, v("X")), Signals::of(&[(v("X"), 64)]));
}
#[test]
fn dragging_poles_strings_red_and_green_too() {
    let mut s = hands();
    let (a, c) = (put(&mut s.g, "small-electric-pole", 90, 94, 0), put(&mut s.g, "iron-chest", 90, 92, 0));
    red(&mut s.g, a, c); s.run(1);
    let k = s.g.p.item("small-electric-pole"); s.g.grab(k);
    drag(&mut s, &[], (90, 94), (106, 94)); key(&mut s, "q");
    let mut line: Vec<u32> = s.g.s.world.iter().filter(|e| e.p == s.g.p.ent("small-electric-pole") && e.y == 94).map(|e| e.id).collect();
    line.sort_by_key(|i| s.g.s.world.get(*i).unwrap().x);
    assert!(line.len() >= 3 && line[0] == a);
    for w in line.windows(2) { assert!(tied(&s, w[0], w[1], Hue::Red) && !tied(&s, w[0], w[1], Hue::Green) && s.g.s.world.get(w[0]).unwrap().wires.contains(&w[1])); }
    // A pole set down by itself takes no red wire, though it is as near.
    s.g.grab(k); click(&mut s, 94, 97); key(&mut s, "q");
    let one = s.g.s.world.at(94, 97).unwrap(); assert!(one.cables.is_empty() && !one.wires.is_empty());
}
#[test]
fn dragged_plans_of_poles_carry_the_wires_along() {
    let mut s = hands();
    let (a, c) = (put(&mut s.g, "small-electric-pole", 90, 94, 0), put(&mut s.g, "iron-chest", 90, 92, 0));
    wire(&mut s.g, Hue::Green, (a, 0), (c, 0)); s.run(1);
    let k = s.g.p.item("small-electric-pole"); s.g.grab(k);
    drag(&mut s, &["shift"], (94, 94), (99, 94)); key(&mut s, "q");
    let n = s.g.s.player.plans.ghosts.len(); assert!(n >= 2, "{n}");
    // The first was not dragged from the one that stands; but copper joins them all.
    build_poles(&mut s);
    let mut line: Vec<u32> = s.g.s.world.iter().filter(|e| e.p == s.g.p.ent("small-electric-pole") && e.y == 94).map(|e| e.id).collect();
    line.sort_by_key(|i| s.g.s.world.get(*i).unwrap().x);
    for w in line.windows(2) { assert!(s.g.s.world.get(w[0]).unwrap().wires.contains(&w[1])); }
}
#[test]
fn a_print_keeps_copper_as_it_was() {
    let mut s = hands();
    // Three poles in a row, the last cut off from the others.
    for x in [92, 95, 98] { put(&mut s.g, "small-electric-pole", x, 94, 0); }
    s.g.set_wire((95, 94, 0), (98, 94, 0), Hue::Copper, false); s.run(1);
    assert!(joined(&s, (92, 94), (95, 94)) && !joined(&s, (95, 94), (98, 94)));
    key(&mut s, "ctrl+c"); drag(&mut s, &[], (92, 94), (98, 94));
    let text = s.g.held_print().map(|p| s.g.export_print(p));
    click(&mut s, 95, 102); key(&mut s, "q");
    assert_eq!(s.g.s.player.plans.ghosts.len(), 3);
    build_poles(&mut s);
    assert!(joined(&s, (92, 102), (95, 102)) && !joined(&s, (95, 102), (98, 102)));
    // The same through a blueprint string, which lists the wires as the real game does.
    let id = s.g.import(&text.unwrap(), None).unwrap();
    let Some(millwright::sheets::What::Print(p)) = s.g.s.player.plans.shelf.get(&id).map(|s| s.what.clone()) else { panic!() };
    s.g.place_print(&p, 92, 105, 0, "Planned"); s.run(1);
    build_poles(&mut s);
    assert!(joined(&s, (92, 105), (95, 105)) && !joined(&s, (95, 105), (98, 105)));
    // Poles outside the print are joined as ever: the row above is in reach.
    assert!(joined(&s, (92, 102), (92, 105)));
}
#[test]
fn a_pole_put_in_place_of_another_keeps_its_copper() {
    let mut s = hands();
    // The last is out of reach of a small pole and within that of a medium one.
    for x in [92, 95, 98] { put(&mut s.g, "small-electric-pole", x, 94, 0); }
    put(&mut s.g, "medium-electric-pole", 95, 86, 0);
    s.g.set_wire((95, 94, 0), (98, 94, 0), Hue::Copper, false);
    assert!(!joined(&s, (95, 94), (95, 86)));
    let k = s.g.p.item("medium-electric-pole"); { let p = s.g.p.clone(); s.g.s.player.add(&p, k, 5); } s.g.grab(k); click(&mut s, 95, 94); key(&mut s, "q");
    assert_eq!(s.g.p.ents[s.g.s.world.at(95, 94).unwrap().p as usize].id, "medium-electric-pole");
    assert!(joined(&s, (92, 94), (95, 94)) && !joined(&s, (95, 94), (98, 94)) && joined(&s, (95, 94), (95, 86)));
}
#[test]
fn the_electric_window_tells_what_is_made_and_held() {
    let mut s = hands();
    let pole = s.g.s.world.at(100, 100).unwrap().id;
    let texts = |s: &Session| s.ui.scene(&s.g).iter().filter_map(|e| if let Elem::Label { text, .. } = e { Some(text.clone()) } else { None }).collect::<Vec<String>>();
    s.ui.show(Open::Power(pole)); s.run(10);
    assert!(!texts(&s).iter().any(|t| t == "Accumulator charge"), "no accumulators, no third column");
    let a = put(&mut s.g, "accumulator", 104, 100, 0); s.g.s.world.tick = 60 * 60; s.run(30);
    // Nothing uses power, so all that the panels give goes into the accumulator.
    let e = s.g.s.world.get(a).unwrap().clone();
    let net = s.g.layout.net[pole as usize];
    assert!(e.prog < 0 && s.g.s.power[net as usize].0 == 0);
    assert_eq!(s.g.made_now(net), -e.prog);
    let t = texts(&s);
    let watts = millwright::windows::watts(-e.prog);
    assert!(t.iter().any(|x| x.starts_with(&format!("{watts} of "))), "{t:?}");
    assert_eq!(t.iter().filter(|x| *x == "Accumulator charge").count(), 2, "a bar and a graph");
    let charge = millwright::windows::joules(e.energy);
    assert!(t.iter().any(|x| *x == format!("{charge} of 5 MJ")), "{charge} {t:?}");
    let list = s.g.s.player.history.held.values().next().unwrap().totals(0);
    assert_eq!(list.len(), 1); assert!(list[0].1 > 0);
    assert!(s.ui.facts(&s.g, s.g.s.world.get(pole).unwrap(), true).iter().any(|f| f.starts_with(&format!("Production {watts} of "))));
}

#[test]
fn number_boxes_take_sums() {
    use millwright::circuit_view::{number, sum};
    for (t, n) in [("60*5", 300), ("3*7+7k", 7021), ("(2+3)*4", 20), ("7/2", 3), ("-7/2", -3), ("1.5k", 1500), ("2^10", 1024), ("2*-3", -6), ("10-4-3", 3), ("60*", 60), ("", 0), ("1/0", 0), ("9g", i32::MAX), ("0.1*30", 3), ("1/3*3", 1)] { assert_eq!(number(t), n, "{t}"); }
    assert_eq!(sum("1.5", 1000), Some(1500));
    // Typed in a window with the keys as they are.
    let mut s = hands();
    let l = put(&mut s.g, "small-lamp", 100, 95, 0); let c = put(&mut s.g, "iron-chest", 96, 95, 0); red(&mut s.g, l, c); s.run(1);
    click(&mut s, 100, 95); tap(&mut s, Do::Enable);
    tap(&mut s, Do::Spot(Spot::Right(At::Main)));
    for k in ["6", "0", "shift+8", "shift+9", "2", "shift+=", "3", "shift+0", "k", "enter"] { key(&mut s, k); }
    assert_eq!(set_of(&s, l).cond.right, Value::Num(300_000));
}
#[test]
fn sums_and_multipliers_of_requests() {
    let mut s = hands();
    let c = put(&mut s.g, "requester-chest", 96, 95, 0); let plate = s.g.p.item("iron-plate"); let gear = s.g.p.item("iron-gear-wheel");
    let ask = |item, min| millwright::personal::Ask { item, min, max: None };
    s.g.edit_sections(c, |l| { l.push(millwright::personal::Section { name: "Build".into(), on: true, asks: vec![ask(plate, 40), ask(gear, 3)], times: 1000 }); l.push(millwright::personal::Section { name: "Less".into(), on: true, asks: vec![ask(plate, 30)], times: -1000 }); });
    s.run(1); click(&mut s, 96, 95);
    let find = |s: &Session, f: millwright::ui::Field| s.ui.scene(&s.g).iter().find_map(|e| match e { Elem::Field { r, field, .. } if *field == f => Some((r.x + r.w / 2, r.y + r.h / 2)), _ => None }).unwrap();
    let q = find(&s, millwright::ui::Field::Times(1)); mouse(&mut s, &[], "left", q);
    for k in ["2", ".", "5", "enter"] { key(&mut s, k); }
    let want = |s: &Session| { let mut v: Vec<(Id, u32)> = s.g.s.world.get(c).unwrap().setup.wanted().iter().map(|a| (a.item, a.min)).collect(); v.sort(); v };
    let mut now = vec![(plate, 70), (gear, 7)]; now.sort();
    assert_eq!(want(&s), now, "2.5 times 40 less 30; 2.5 times 3 cut off");
    // What two groups of one name hold is the same, the multiplier is each one's own.
    let d = put(&mut s.g, "requester-chest", 99, 95, 0);
    s.g.edit_sections(d, |l| l.push(millwright::personal::Section { name: "Build".into(), on: true, asks: vec![ask(plate, 50)], times: 1000 }));
    assert_eq!(s.g.sections(c)[1].asks, vec![ask(plate, 50)]);
    assert_eq!((s.g.sections(c)[1].times, s.g.sections(d)[1].times), (2500, 1000));
}
#[test]
fn a_group_of_constants_has_a_multiplier_and_holds_a_signal_once() {
    let mut s = hands();
    let (a, b) = (v("A"), v("B"));
    let c = constant(&mut s.g, 98, 95, &[(a, 5), (b, i32::MAX)]); let p = put(&mut s.g, "small-lamp", 100, 95, 0); red(&mut s.g, c, p); s.run(1);
    click(&mut s, 98, 95);
    let q = s.ui.scene(&s.g).iter().find_map(|e| match e { Elem::Field { r, field, .. } if *field == millwright::ui::Field::Circuit(Text::Times(0)) => Some((r.x + 10, r.y + 10)), _ => None }).unwrap();
    mouse(&mut s, &[], "left", q); text(&mut s, "-2"); key(&mut s, "enter"); s.run(3);
    assert_eq!(s.g.signals(p), Signals::of(&[(a, -10), (b, 2)]), "values wrap around");
    // B is there already: a second one is refused.
    choose(&mut s, Spot::Const(0, 2), "signal b", b); key(&mut s, "enter");
    assert!(s.g.messages.iter().any(|m| m.0.contains("already in this group")));
    let Part::Constant { groups, .. } = set_of(&s, c).part else { panic!() };
    assert_eq!(groups[0].rows.iter().flatten().count(), 2);
}
#[test]
fn guns_tell_of_the_open_magazine_and_flamethrowers_of_their_oil() {
    let mut g = powered();
    let (t, q) = (put(&mut g, "gun-turret", 100, 97, 0), probe(&mut g, 104, 97)); red(&mut g, t, q);
    let m = g.p.item("firearm-magazine");
    { let e = g.s.world.get_mut(t).unwrap(); e.slots[0] = Stack::new(m, 4); e.held = Stack::new(m, 7); }
    change(&mut g, t, |c| c.set(Op::Ammo, true, None)); run(&mut g, 2);
    assert_eq!(g.signals(q), Signals::of(&[(Sig::Item(m), 5)]));
    let (f, tank, q) = (put(&mut g, "flamethrower-turret", 100, 90, 0), put(&mut g, "storage-tank", 102, 90, 0), probe(&mut g, 106, 93));
    let _ = tank; red(&mut g, f, q); change(&mut g, f, |c| c.set(Op::Ammo, true, None)); run(&mut g, 1);
    let oil = g.p.item("crude-oil"); let s = g.layout.seg_of.get(&(f, 0)).unwrap(); g.layout.segs[s].fluid = Some(oil); g.layout.segs[s].amount = g.layout.segs[s].cap / 2; run(&mut g, 2);
    assert_eq!(g.signals(q).get(Sig::Item(oil)), 50);
}
#[test]
fn both_kinds_of_condition_are_in_one_window() {
    let mut s = hands();
    let (i, c) = (put(&mut s.g, "inserter", 98, 95, 1), put(&mut s.g, "iron-chest", 96, 95, 0)); red(&mut s.g, i, c); s.run(1);
    click(&mut s, 98, 95);
    let r = s.ui.scene(&s.g).iter().find_map(|e| match e { Elem::Glyph { r, act, .. } if *act == Act::Circuit(Do::Page(1)) => Some(*r), _ => None }).unwrap();
    mouse(&mut s, &[], "left", (r.x + 5, r.y + 5));
    tap(&mut s, Do::Enable); tap(&mut s, Do::Robots);
    number(&mut s, Spot::Right(At::Main), "4"); number(&mut s, Spot::Right(At::Stock), "9");
    let k = set_of(&s, i);
    assert!(k.enable && k.robots && k.cond.right == Value::Num(4) && k.stock.right == Value::Num(9));
}
#[test]
fn a_panel_has_pictures_and_several_lines() {
    let mut s = hands();
    let p = put(&mut s.g, "display-panel", 98, 95, 0); s.run(1);
    click(&mut s, 98, 95);
    let q = s.ui.scene(&s.g).iter().find_map(|e| match e { Elem::Field { r, field, .. } if *field == millwright::ui::Field::Circuit(Text::Panel) => Some((r.x + 10, r.y + 10)), _ => None }).unwrap();
    mouse(&mut s, &[], "left", q); text(&mut s, "low: "); key(&mut s, "escape");
    let plate = it(&s.g, "iron-plate"); tap(&mut s, Do::Spot(Spot::Into(None))); tap(&mut s, Do::Tab(2)); key(&mut s, "ctrl+f"); text(&mut s, "iron plate"); tap(&mut s, Do::Sig(plate));
    mouse(&mut s, &[], "left", q); key(&mut s, "enter"); text(&mut s, "second"); key(&mut s, "escape");
    let Part::Panel(l) = set_of(&s, p).part else { panic!() };
    assert_eq!(l.text, "low: [item=iron-plate]\nsecond");
}
#[test]
fn a_steam_engine_tells_what_it_makes_and_could_make() {
    let mut g = powered();
    let e = put(&mut g, "steam-engine", 105, 90, 0); put(&mut g, "small-electric-pole", 104, 95, 0); run(&mut g, 1);
    let s = g.layout.seg_of.get(&(e, 0)).unwrap(); let steam = g.p.steam;
    { let q = &mut g.layout.segs[s]; q.fluid = Some(steam); q.amount = q.cap; q.hot = q.cap * millwright::heat::STEAM_J; }
    let ui = millwright::ui::Ui::new(1280, 720);
    let f = ui.facts(&g, g.s.world.get(e).unwrap(), true);
    assert!(f.contains(&"Performance 0 kW".to_string()) && f.contains(&"Available performance 900 kW".to_string()), "{f:?}");
}

#[test]
fn signals_say_what_a_turret_aims_at() {
    let mut g = powered();
    let (t, k) = (put(&mut g, "gun-turret", 100, 97, 0), constant(&mut g, 104, 97, &[])); red(&mut g, t, k);
    fill(&mut g, t, "firearm-magazine", 10);
    change(&mut g, t, |c| { c.set(Op::SetTargets, true, None); c.set(Op::OnlyTargets, true, None); c.sides[0] = cond(v("A"), Cmp::More, 0); });
    let list = |g: &Game| { let s = &g.s.world.get(t).unwrap().setup; (s.targets.iter().map(|q| q.id(&g.p).to_string()).collect::<Vec<_>>(), s.only_targets) };
    // The largest first, equal ones as listed; what is no enemy or below one does not count.
    let plate = it(&g, "iron-plate");
    tell(&mut g, k, &[(v("small-biter"), 2), (v("big-spitter"), 7), (v("medium-biter"), 2), (v("small-worm"), 9), (v("biter-spawner"), 1), (v("big-biter"), -3), (plate, 50)]); run(&mut g, 2);
    assert_eq!(list(&g), (["small-worm", "big-spitter", "small-biter", "medium-biter", "biter-spawner"].map(String::from).to_vec(), false));
    // It shoots at the one the signals name, though another is nearer.
    let stand = |g: &mut Game, id: &str, x: i32| { let u = g.p.combat.units.iter().position(|u| u.id == id).unwrap() as u8; let h = g.hatch(u, x, 97, 0); let l = g.s.combat.units.last_mut().unwrap(); l.stunned = u64::MAX; l.health = 1 << 40; h };
    let (near, far) = (stand(&mut g, "small-biter", 107), stand(&mut g, "medium-biter", 112));
    let hurt = |g: &Game, id: u32| (1i64 << 40) - g.s.combat.unit(id).unwrap().health as i64;
    tell(&mut g, k, &[(v("medium-biter"), 1)]); run(&mut g, 120);
    assert!(hurt(&g, far) > 0 && hurt(&g, near) == 0);
    // With nothing of its list there and everything else ignored, it holds its fire.
    tell(&mut g, k, &[(v("big-biter"), 1), (v("A"), 1)]); run(&mut g, 30);
    assert_eq!(list(&g), (vec!["big-biter".to_string()], true));
    let was = (hurt(&g, near), hurt(&g, far)); run(&mut g, 120);
    assert_eq!((hurt(&g, near), hurt(&g, far)), was);
    tell(&mut g, k, &[]); run(&mut g, 120);
    assert_eq!(list(&g), (vec![], false)); assert!(hurt(&g, near) > was.0);
    assert!(rows(&g.p, g.p.ent("artillery-turret")).iter().all(|r| r.op == Op::Ammo));
}
#[test]
fn a_switch_that_opens_leaves_no_trace_of_the_network_it_joined() {
    // A lamp in the reach of two poles, which a switch joins and parts again.
    let mut g = flat();
    let (a, b) = (put(&mut g, "small-electric-pole", 100, 100, 0), put(&mut g, "small-electric-pole", 104, 100, 0));
    for q in [a, b] { g.s.world.get_mut(q).unwrap().wires.clear(); }
    let s = put(&mut g, "power-switch", 101, 103, 0); let l = put(&mut g, "small-lamp", 102, 100, 0);
    wire(&mut g, Hue::Copper, (a, 0), (s, 0)); wire(&mut g, Hue::Copper, (b, 0), (s, 1)); run(&mut g, 1);
    assert_eq!(g.layout.nets_of(l).len(), 2);
    for on in [true, false, true] {
        part(&mut g, s, Part::Switch { on }); run(&mut g, 2);
        assert_eq!((g.layout.nets, g.layout.nets_of(l).len()), if on { (1, 1) } else { (2, 2) });
    }
}

#[test]
fn what_a_wire_has_switched_off_says_so_and_what_does_not_fit_is_not_pasted() {
    let mut g = powered();
    let (b, m, l, k) = (put(&mut g, "transport-belt", 98, 98, 1), put(&mut g, "pump", 101, 96, 1), put(&mut g, "small-lamp", 104, 98, 0), constant(&mut g, 99, 95, &[]));
    red(&mut g, b, k); red(&mut g, m, k);
    for id in [b, m] { change(&mut g, id, |c| { c.enable = true; c.cond = cond(v("A"), Cmp::More, 0); }); }
    run(&mut g, 2); for id in [b, m] { assert_eq!(g.status_text(g.s.world.get(id).unwrap()), Status::Disabled.text()); }
    let s = g.settings(g.s.world.get(m).unwrap()); let pump = g.p.ent("pump");
    assert!(g.paste_settings(l, pump, &s) && !g.paste_settings(b, pump, &s), "lamps share conditions with pumps, belts do not");
    assert!(g.s.world.get(l).unwrap().setup.circuit.as_ref().unwrap().enable);
    // Marked for removal, a combinator falls silent.
    let a = put(&mut g, "arithmetic-combinator", 98, 101, 0); part(&mut g, a, arith(Value::Num(2), Sum::Times, Value::Num(3), v("B")));
    let q = probe(&mut g, 97, 103); wire(&mut g, Hue::Red, (a, 1), (q, 0)); run(&mut g, 3); assert_eq!(g.signals(q).get(v("B")), 6);
    g.mark_one(a); run(&mut g, 3); assert_eq!(g.signals(q).get(v("B")), 0);
}
