//! Blueprint strings in the real game's format: nothing is lost on the way out and back, and strings as the real game writes them are read.
mod common;
use common::*;
use millwright::circuits::*;
use millwright::circuits::Value as Side;
use millwright::dispatch::{Halt, Interrupt, Order, Place, Plan, Term, What};
use millwright::personal::{Ask, Section};
use millwright::plans::*;
use millwright::proto::*;
use millwright::sheets::{pack, unpack};
use millwright::sim::Game;
use millwright::train_plans::{CarSet, CoachPlan};
use millwright::world::*;
use serde_json::{json, Value};

fn game() -> Game { field().g }
fn ghost(g: &Game, id: &str, x: i32, y: i32, setup: Setup) -> Ghost { Ghost { p: g.p.ent(id), x, y, dir: 0, entrance: true, set: Settings { recipe: None, setup }, mods: vec![], flip: false, ties: vec![], strung: false } }
fn print(parts: Vec<Ghost>, g: &Game) -> Print { let mut d = Print { parts, ..Default::default() }; d.square(&g.p); d }
/// Out into a string and back, with the fields of the string.
fn trip(g: &mut Game, d: &Print) -> (Print, Value) { let t = g.export_print(d); let v = unpack(&t).unwrap(); let (i, lost) = g.read_in(&t, None).unwrap(); assert!(lost.is_empty(), "{lost:?}"); let millwright::sheets::What::Print(p) = &g.s.player.plans.shelf[&i].what else { panic!() }; (p.clone(), v["blueprint"].clone()) }
/// Read entities written as the real game writes them; what comes out, and what was not known.
fn read(g: &mut Game, ents: Value, more: Value) -> (Print, millwright::strings::Lost) {
    let mut l = ents; for (k, e) in l.as_array_mut().unwrap().iter_mut().enumerate() { if e["entity_number"].is_null() { e["entity_number"] = json!(k + 1); } if e["position"].is_null() { e["position"] = json!({ "x": 10 * k, "y": 0 }); } }
    let mut b = json!({ "item": "blueprint", "version": 562949958402048u64, "entities": l });
    for (k, x) in more.as_object().into_iter().flatten() { b[k] = x.clone(); }
    let (i, lost) = g.read_in(&pack(&json!({ "blueprint": b })), None).unwrap();
    let millwright::sheets::What::Print(p) = &g.s.player.plans.shelf[&i].what else { panic!() };
    (p.clone(), lost)
}
fn setup(g: &mut Game, e: Value) -> Setup { let (p, lost) = read(g, json!([e]), json!({})); assert!(lost.is_empty(), "{lost:?}"); p.parts[0].set.setup.clone() }
fn virt(s: &str) -> Sig { Sig::virt(s) }
fn sign(n: &str) -> Value { json!({ "type": "virtual", "name": format!("signal-{n}") }) }

/// Every way a building's circuit settings can stand that its window allows.
fn circuits(p: &Protos, e: Id) -> Vec<Circuit> {
    let k = p.ents[e as usize].kind;
    let base = Circuit::fresh(p, e);
    let iron = Sig::Item(p.item("iron-plate"));
    let mut v = vec![base.clone()];
    let mut add = |f: &dyn Fn(&mut Circuit)| { let mut c = base.clone(); f(&mut c); v.push(c); };
    for r in rows(p, e) { add(&|c| { let on = !c.has(r.op); c.set(r.op, on, r.sig.map(Sig::virt)); }); if r.sig.is_some() { add(&|c| c.set(r.op, true, Some(iron))); } }
    add(&|c| for r in rows(p, e) { c.set(r.op, true, r.sig.map(Sig::virt)); });
    if let Some((op, l)) = modes(p, e) { for m in 0..l.len() { add(&|c| { c.set(op, true, None); c.mode = m as u8; }); } }
    if heeds(k).is_some() && k != Kind::Lab {
        for cmp in Cmp::ALL { add(&|c| { c.enable = true; c.cond = Cond::new(iron, cmp, Side::Num(-7)); }); }
        add(&|c| { c.enable = true; c.cond = Cond::new(ANYTHING, Cmp::Less, Side::Sig(virt("A"))); });
        add(&|c| c.cond = Cond { left: None, cmp: Cmp::Equal, right: Side::Num(4) });
        if heeds_robots(k) { add(&|c| { c.robots = true; c.stock = Cond::new(iron, Cmp::AtLeast, Side::Num(100)); }); }
    }
    if k == Kind::Lab { let t = p.techs.iter().position(|t| t.id == "automation").unwrap() as u16; add(&|c| { c.set(Op::SetResearch, true, None); c.tech = Some(t); c.cond = Cond::new(virt("R"), Cmp::More, Side::Num(0)); }); }
    if k == Kind::Splitter { add(&|c| { c.set(Op::InSides, true, None); for (n, s) in c.sides.iter_mut().enumerate() { *s = Cond::new(virt("S"), Cmp::Equal, Side::Num(n as i32)); } }); }
    if k.guard() && k != Kind::Artillery { add(&|c| { c.set(Op::OnlyTargets, true, None); c.sides[0] = Cond::new(virt("T"), Cmp::More, Side::Num(2)); }); }
    let red = Wires { red: true, green: false }; let green = Wires { red: false, green: true }; let none = Wires { red: false, green: false };
    match &base.part {
        Part::Arith(_) => { for sum in Sum::ALL { add(&|c| c.part = Part::Arith(Arith { a: Side::Sig(EACH), a_from: red, sum, b: Side::Num(-3), b_from: none, out: Some(EACH) })); } add(&|c| { c.note = "Counts [virtual-signal=red] plates".into(); c.part = Part::Arith(Arith { a: Side::Num(5), b: Side::Sig(iron), b_from: green, out: Some(virt("Z")), ..Arith::default() }); }); }
        Part::Decide(_) => add(&|c| c.part = Part::Decide(Decide {
            when: vec![Clause { cond: Cond::new(EACH, Cmp::Less, Side::Num(0)), left_from: green, right_from: red, or: false }, Clause { cond: Cond::new(virt("A"), Cmp::Not, Side::Sig(iron)), or: false, ..Clause::default() }, Clause { cond: Cond::new(iron, Cmp::AtMost, Side::Num(9)), or: true, ..Clause::default() }],
            then: vec![Send { sig: Some(EACH), count: true, from: red, value: 1 }, Send { sig: Some(virt("check")), count: false, from: Wires::default(), value: -20 }], other: vec![Send { sig: Some(virt("deny")), count: false, ..Send::default() }] })),
        Part::Constant { .. } => { add(&|c| c.part = Part::Constant { on: false, groups: vec![Group { rows: vec![Some((iron, 5)), None, Some((virt("≥"), -80))], ..Group::default() }, Group { name: "Mall".into(), on: false, times: 2500, rows: vec![Some((Sig::Item(p.item("water")), 1)), Some((virt("small-biter"), 3)), Some((virt("big-worm"), 3))] }] }); }
        Part::Selector(_) => for (mode, _) in Select::ALL { add(&|c| c.part = Part::Selector(match mode { Select::Input => Selector { rising: true, cmp: Cmp::Less, index: Side::Sig(virt("I")), ..Selector::default() }, Select::Count => Selector { mode, count: Some(virt("N")), ..Selector::default() }, Select::Random => Selector { mode, every: 30, ..Selector::default() }, _ => Selector { mode, ..Selector::default() } })); },
        Part::Lamp(_) => for way in [Colors::Mapping, Colors::Parts, Colors::Packed] { add(&|c| c.part = Part::Lamp(Lamp { color: [10, 200, 77], always: true, colors: true, way, parts: [Some(iron), Some(virt("green")), Some(virt("B"))], packed: Some(virt("white")) })); },
        Part::Speaker(_) => add(&|c| c.part = Part::Speaker(Speaker { volume: 35, volume_sig: Some(virt("V")), scope: 1, polyphony: true, pitch: true, instrument: 3, note: 40, stop: true, alert: true, on_map: false, icon: Some(virt("alert")), text: "Out of [item=iron-plate]".into() })),
        Part::Panel(_) => add(&|c| c.part = Part::Panel(Panel { icon: Some(virt("up")), text: "Go [virtual-signal=up]".into(), always: true, on_map: true, list: vec![Message { cond: Cond::new(iron, Cmp::More, Side::Num(3)), icon: Some(iron), text: "Plenty".into() }, Message { cond: Cond::default(), icon: None, text: String::new() }] })),
        Part::Switch { .. } => add(&|c| c.part = Part::Switch { on: true }),
        Part::None => {}
    }
    v
}

#[test]
fn circuit_settings_of_every_building_come_back() {
    let mut g = game();
    let p = g.p.clone();
    let mut kinds = 0;
    for e in 0..p.ents.len() as Id {
        let q = &p.ents[e as usize];
        if q.item.is_none() || !wirable(q.kind) || matches!(q.kind, Kind::Pole | Kind::Radar) { continue; }
        kinds += 1;
        for c in circuits(&p, e) {
            let d = print(vec![ghost(&g, &q.id, 0, 0, Setup { circuit: Some(Box::new(c.clone())), ..Setup::default() })], &g);
            let (back, v) = trip(&mut g, &d);
            assert_eq!(back.parts[0].set, d.parts[0].set, "{}: {}", q.id, v["entities"][0]);
            // Only these have no words for it in the real game.
            let own = !v["entities"][0]["millwright"].is_null();
            let odd = match &c.part { Part::Constant { .. } | Part::Selector(_) | Part::Lamp(_) => false, _ => sets_apart(q.kind, &c) };
            assert_eq!(own, odd, "{} needs words of our own: {:?} {}", q.id, c, v["entities"][0]);
        }
    }
    assert!(kinds > 45, "{kinds}");
}
/// The real game switches the lights of a rail signal, and the counts of a roboport, on and off together.
fn sets_apart(k: Kind, c: &Circuit) -> bool {
    let l: &[Op] = match k { Kind::Signal => &[Op::Red, Op::Yellow, Op::Green], Kind::ChainSignal => &[Op::Red, Op::Yellow, Op::Green, Op::Blue], Kind::Roboport => &[Op::FreeCarriers, Op::Carriers, Op::FreeBuilders, Op::Builders, Op::Ports], _ => return false };
    let n = l.iter().filter(|o| c.has(**o)).count(); n > 0 && n < l.len()
}

#[test]
fn what_is_set_on_a_building_comes_back() {
    let mut g = game();
    let i = |n: &str| g.p.item(n);
    let (iron, coal, water) = (i("iron-plate"), i("coal"), i("water"));
    let s = Setup::default;
    let section = |name: &str, on, times, asks| Section { name: String::from(name), on, times, asks };
    let ask = |item, min, max| Ask { item, min, max };
    let l: Vec<(&str, Setup)> = vec![
        ("fast-inserter", Setup { filters: vec![iron, coal], hand: 3, ..s() }), ("inserter", Setup { filters: vec![coal], except: true, ..s() }), ("bulk-inserter", Setup { except: true, hand: 12, ..s() }),
        ("splitter", Setup { filters: vec![iron], prio: [-1, 1], ..s() }), ("express-splitter", Setup { prio: [1, 0], ..s() }),
        ("pump", Setup { filters: vec![water], ..s() }),
        ("steel-chest", Setup { limit: Some(12), ..s() }), ("iron-chest", Setup { limit: Some(0), ..s() }), ("storage-chest", Setup { filters: vec![coal], limit: Some(4), ..s() }),
        ("requester-chest", Setup { asks: vec![(iron, 200)], from_buffers: true, trash: true, limit: Some(9), ..s() }),
        ("requester-chest", Setup { asks: vec![(iron, 200), (coal, 5)], caps: vec![(coal, 50)], groups: vec![section("Mall", true, 2000, vec![ask(iron, 10, None)]), section("", false, 1000, vec![ask(coal, 1, Some(3))])], ..s() }),
        ("buffer-chest", Setup { groups: vec![section("Named first", true, 1000, vec![ask(coal, 40, None)])], ..s() }),
        ("requester-chest", Setup { groups: vec![section("", true, 1000, vec![ask(coal, 40, None)])], ..s() }),
        ("cargo-landing-pad", Setup { asks: vec![(coal, 70)], limit: Some(30), ..s() }),
        ("roboport", Setup { berths: [50, 0], ..s() }), ("roboport", Setup { berths: [7, 20], berth_name: "Outposts".into(), ..s() }), ("roboport", Setup { berth_name: "None yet".into(), ..s() }),
        ("rocket-silo", Setup { auto: true, ..s() }),
        ("gun-turret", Setup { targets: ["medium-worm", "small-biter", "biter-spawner"].iter().map(|n| millwright::aims::Prey::find(&g.p, n).unwrap()).collect(), only_targets: true, ..s() }),
        ("train-stop", Setup { stop: Some(Box::new(Halt { name: "[virtual-signal=up]Iron [item=iron-ore]".into(), limit: Some(2), priority: 80, color: Some([200, 30, 7]) })), ..s() }),
        ("train-stop", Setup { stop: Some(Box::new(Halt { name: "Plain".into(), limit: None, priority: 50, color: None })), ..s() }),
    ];
    for (id, set) in l {
        let d = print(vec![ghost(&g, id, 0, 0, set)], &g);
        let (back, v) = trip(&mut g, &d);
        assert_eq!(back.parts, d.parts, "{id}: {v}");
        assert!(v["entities"][0]["millwright"].is_null(), "{id}: {v}");
    }
}

#[test]
fn every_signal_has_its_name_in_strings() {
    let p = Protos::base();
    let mut seen = std::collections::BTreeSet::new();
    for s in (0..VIRTUAL.len() as u8).map(Sig::Virt).chain((0..p.raw_items as Id).map(Sig::Item)) {
        let v = millwright::strings::sig_out(&p, s);
        assert!(seen.insert(v.to_string()), "{v} stands for two");
        let mut lost = Default::default();
        assert_eq!(millwright::strings::sig_in(&p, &v, &mut lost), Some(s), "{v}");
    }
    let name = |s: &str| millwright::strings::sig_out(&p, virt(s))["name"].as_str().unwrap().to_string();
    assert_eq!([name("A"), name("up"), name("."), name("cross"), name("hot"), name("small-worm")], ["signal-A", "up-arrow", "signal-letter-dot", "shape-cross", "signal-thermometer-red", "small-worm-turret"].map(String::from));
}

#[test]
fn track_of_every_shape_lies_as_in_the_real_game() {
    let mut g = game();
    let n = millwright::rails::shapes().len() as u8;
    assert_eq!(n, 24);
    let mut names = std::collections::BTreeSet::new();
    for k in 0..n {
        let mut r = ghost(&g, "rail", 0, 0, Setup::default()); r.dir = k;
        let o = millwright::rails::shape(k).odd;
        let d = print(vec![r], &g);
        let (back, v) = trip(&mut g, &d);
        assert_eq!(back.parts, d.parts, "shape {k}: {v}");
        let e = &v["entities"][0];
        assert!(e["millwright-lie"].is_null());
        let (x, y) = (e["position"]["x"].as_i64().unwrap(), e["position"]["y"].as_i64().unwrap());
        // Straight track lies on odd places, slanted on even ones.
        if e["name"] == "straight-rail" { let odd = (e["direction"].as_u64().unwrap_or(0) % 4 == 0) as i64; assert_eq!((x.rem_euclid(2), y.rem_euclid(2)), (odd, odd), "{e} {o:?}"); }
        names.insert((e["name"].to_string(), e["direction"].as_u64().unwrap_or(0)));
    }
    assert_eq!(names.len(), 24);
    // A quarter circle as the real game writes it: each piece joins the next.
    let l = [("straight-rail", 0, 1, 11), ("curved-rail-a", 0, 1, 6), ("curved-rail-b", 0, 4, 1), ("curved-rail-b", 10, 9, -4), ("curved-rail-a", 10, 14, -7), ("straight-rail", 4, 19, -7)];
    let (d, lost) = read(&mut g, json!(l.iter().map(|r| json!({ "name": r.0, "direction": r.1, "position": { "x": r.2, "y": r.3 } })).collect::<Vec<_>>()), json!({}));
    assert!(lost.is_empty() && d.parts.len() == 6);
}

#[test]
fn signals_beside_track_face_and_stand_as_in_the_real_game() {
    let mut g = game();
    for id in ["rail-signal", "rail-chain-signal"] { for h in 0..16u8 {
        let mut s = ghost(&g, id, 5, 5, Setup::default()); s.dir = h;
        let mut r = ghost(&g, "rail", 0, 0, Setup::default()); r.dir = 1;
        let d = print(vec![r, s], &g);
        let (back, v) = trip(&mut g, &d);
        assert_eq!(back.parts, d.parts, "heading {h}: {v}");
        assert_eq!(v["entities"][1]["direction"].as_u64().unwrap_or(0), (h as u64 + 8) % 16);
    } }
    // Strings from before this game knew the real names.
    let (d, _) = read(&mut g, json!([{ "name": "rail", "millwright-lie": 9, "position": { "x": 3, "y": 2 } }, { "name": "rail-signal", "millwright-lie": 5, "position": { "x": 20.5, "y": 0.5 } }]), json!({}));
    assert_eq!((d.parts.iter().map(|p| p.dir).collect::<Vec<_>>()).iter().sum::<u8>(), 14);
}

/// Two trains, with a group, interrupts, fuel, paint, filters and a limit.
fn trains(g: &Game) -> Print {
    let i = |n: &str| g.p.item(n);
    let iron = Sig::Item(i("iron-plate"));
    let t = |or, what| Term { or, what };
    let plan = Plan { orders: vec![
        Order { to: Place::Named("[item=iron-ore] Load".into()), waits: vec![t(false, What::Full), t(true, What::Idle(5)), t(false, What::Circuit(Cond::new(virt("check"), Cmp::More, Side::Num(0))))] },
        Order { to: Place::Named("Drop".into()), waits: vec![t(false, What::Items(Cond::new(iron, Cmp::Less, Side::Num(1)))), t(true, What::Time(30)), t(true, What::Fluid(Cond::new(Sig::Item(i("water")), Cmp::AtLeast, Side::Num(9)))), t(true, What::Rider), t(true, What::NoRider), t(true, What::Cargo), t(true, What::Empty)] }],
        interrupts: vec!["Fuel".into()] };
    let mut sieve = vec![None; 40]; sieve[2] = Some(i("coal"));
    let car = |item: &str, y: i32, train, set: CarSet| CoachPlan { x: 256, y: y * 256, way: 48, set: CarSet { item: i(item), ..set }, fuel: vec![], train };
    let mut l = vec![
        car("locomotive", 4, 1, CarSet { color: Some([20, 40, 60]), painted: true, plan: plan.clone(), group: Some("Iron".into()), ..Default::default() }),
        car("cargo-wagon", 11, 1, CarSet { sieve, limit: Some(20), ..Default::default() }),
        car("fluid-wagon", 18, 1, CarSet::default()), car("artillery-wagon", 25, 1, CarSet { held: true, ..Default::default() }),
        car("locomotive", 40, 2, CarSet::default()),
    ];
    l[0].fuel = vec![(i("coal"), 120), (i("solid-fuel"), 3)];
    let fuel = Interrupt { inside: true, when: vec![t(false, What::AllFuel(Cond::new(Sig::Item(i("coal")), Cmp::Less, Side::Num(10)))), t(false, What::NotAt("Drop".into())), t(true, What::AnyFuel(Cond::new(virt("fuel-parameter"), Cmp::Equal, Side::Num(0)))), t(true, What::Stuck), t(true, What::StopFull("Drop".into())), t(true, What::StopFree("Drop".into())), t(true, What::At("Drop".into()))], orders: vec![Order { to: Place::Named("Coal".into()), waits: vec![t(false, What::FullFuel)] }] };
    let mut d = Print { coaches: l, interrupts: [("Fuel".to_string(), fuel)].into(), ..Default::default() };
    d.square(&g.p); d
}
#[test]
fn trains_come_back_with_schedules_groups_and_interrupts() {
    let mut g = game();
    let d = trains(&g);
    let (back, v) = trip(&mut g, &d);
    assert_eq!(back.coaches, d.coaches, "{v}");
    assert_eq!(back.interrupts, d.interrupts);
    assert!(v["entities"].as_array().unwrap().iter().all(|e| e["millwright"].is_null()), "{v}");
    assert_eq!(v["schedules"][0]["locomotives"], json!([1]));
    assert_eq!(v["schedules"][0]["schedule"]["group"], "Iron");
    assert_eq!(v["stock_connections"][1], json!({ "stock": 2, "front": 1, "back": 3 }));
}
#[test]
fn interrupts_of_a_blueprint_are_known_once_it_is_placed() {
    let mut g = game();
    let d = trains(&g);
    assert!(g.s.trains.interrupts.is_empty());
    g.place_coaches(&d, 0, 0, 0, &mut vec![]);
    assert!(g.s.trains.interrupts["Fuel"].inside);
}

#[test]
fn modules_lie_in_the_right_inventory() {
    let mut g = game();
    let m = g.p.item("speed-module");
    for (id, inv) in [("assembling-machine-3", 4), ("beacon", 1), ("lab", 3), ("electric-mining-drill", 2), ("electric-furnace", 4)] {
        let mut b = ghost(&g, id, 0, 0, Setup::default()); b.mods = vec![m, m];
        let d = print(vec![b], &g);
        let (back, v) = trip(&mut g, &d);
        assert_eq!(back.parts, d.parts);
        assert_eq!(v["entities"][0]["items"][0]["items"]["in_inventory"][1], json!({ "inventory": inv, "stack": 1 }));
    }
}

#[test]
fn an_offshore_pump_stands_and_faces_as_in_the_real_game() {
    let mut g = game();
    // Out of a real blueprint: a pump that faces west, and the pipe east of it.
    let (d, _) = read(&mut g, json!([{ "name": "offshore-pump", "direction": 12, "position": { "x": -47.5, "y": -7.5 } }, { "name": "pipe", "position": { "x": -46.5, "y": -7.5 } }]), json!({}));
    let (a, b) = (&d.parts[0], &d.parts[1]);
    let o = pump_outlet(a.x, a.y, a.dir);
    assert_eq!((o.0 + DX[a.dir as usize], o.1 + DY[a.dir as usize]), (b.x, b.y));
    for dir in 0..4 { let mut a = ghost(&g, "offshore-pump", 0, 0, Setup::default()); a.dir = dir; let d = print(vec![a], &g); assert_eq!(trip(&mut g, &d).0.parts, d.parts); }
}

#[test]
fn a_cell_of_a_grid_and_where_the_print_lies_in_it_come_back() {
    let mut g = game();
    for fixed in [false, true] {
        let mut d = print(vec![ghost(&g, "steel-chest", 0, 0, Setup::default())], &g);
        d.grid = Some(Grid { w: 32, h: 20, ox: 3, oy: 5, fixed, dx: if fixed { 7 } else { 0 }, dy: 0 });
        let (back, v) = trip(&mut g, &d);
        assert_eq!(back.grid, d.grid);
        assert_eq!(v["entities"][0]["position"], json!({ "x": 3.5, "y": 5.5 }));
    }
}

#[test]
fn signals_can_be_the_pictures_on_a_sheet() {
    let mut g = game();
    let mut d = print(vec![ghost(&g, "steel-chest", 0, 0, Setup::default())], &g);
    d.icons = vec![virt("A"), Sig::Item(g.p.item("water")), virt("right")];
    let (back, v) = trip(&mut g, &d);
    assert_eq!(back.icons, d.icons);
    assert_eq!(v["icons"][2], json!({ "signal": { "type": "virtual", "name": "right-arrow" }, "index": 3 }));
    // Saves from before had numbers of items.
    let mut old = json!(d); old["icons"] = json!([3, 4]);
    assert_eq!(serde_json::from_value::<Print>(old).unwrap().icons, vec![Sig::Item(3), Sig::Item(4)]);
}

// ---- as the real game writes them ----

#[test]
fn a_real_inserter_splitter_and_pump() {
    let mut g = game();
    let i = |n: &str| Protos::base().item(n);
    let f = |k: u32, n: &str| json!({ "index": k, "name": n, "quality": "normal", "comparator": "=" });
    let s = setup(&mut g, json!({ "name": "fast-inserter", "direction": 4, "use_filters": true, "filter_mode": "blacklist", "override_stack_size": 2, "filters": [f(3, "coal"), f(1, "iron-plate")],
        "control_behavior": { "circuit_enabled": true, "circuit_condition": { "first_signal": sign("A"), "constant": 5, "comparator": "≥" }, "circuit_read_hand_contents": true, "circuit_hand_read_mode": 1, "circuit_set_stack_size": true, "stack_control_input_signal": sign("S") } }));
    assert_eq!((s.filters, s.except, s.hand), (vec![i("iron-plate"), i("coal")], true, 2));
    let c = s.circuit.unwrap();
    assert!(c.enable && c.has(Op::Contents) && c.mode == 0 && c.sig(Op::SetHand) == Some(virt("S")) && !c.has(Op::SetFilters));
    assert_eq!(c.cond, Cond::new(virt("A"), Cmp::AtLeast, Side::Num(5)));
    // Left out, the hand is held and not told once.
    assert_eq!(setup(&mut g, json!({ "name": "inserter", "control_behavior": { "circuit_read_hand_contents": true } })).circuit.unwrap().mode, 1);
    assert!(setup(&mut g, json!({ "name": "inserter", "use_filters": false, "filters": [f(1, "coal")] })).filters.is_empty());
    let s = setup(&mut g, json!({ "name": "fast-splitter", "input_priority": "left", "output_priority": "right", "filter": { "name": "coal", "quality": "normal", "comparator": "=" } }));
    assert_eq!((s.prio, s.filters), ([-1, 1], vec![i("coal")]));
    assert_eq!(setup(&mut g, json!({ "name": "splitter", "output_priority": "left", "filter": "coal" })).filters, vec![i("coal")], "as version 1 had it");
    assert_eq!(setup(&mut g, json!({ "name": "pump", "fluid_filter": "crude-oil" })).filters, vec![i("crude-oil")]);
}
#[test]
fn real_chests_with_groups_of_requests() {
    let mut g = game();
    let i = |n: &str| Protos::base().item(n);
    let q = |k: u32, n: &str, c: u32| json!({ "index": k, "name": n, "quality": "normal", "comparator": "=", "count": c });
    let s = setup(&mut g, json!({ "name": "requester-chest", "bar": 10, "request_filters": { "sections": [{ "index": 1, "filters": [q(1, "iron-plate", 100), { "index": 2, "name": "coal", "quality": "normal", "comparator": "=", "count": 5, "max_count": 50 }] }, { "index": 2, "group": "Mall", "active": false, "multiplier": 2.5, "filters": [q(1, "stone", 7)] }], "request_from_buffers": true, "trash_not_requested": true } }));
    assert_eq!((s.limit, s.from_buffers, s.trash), (Some(10), true, true));
    assert_eq!((s.asks, s.caps), (vec![(i("iron-plate"), 100), (i("coal"), 5)], vec![(i("coal"), 50)]));
    assert_eq!(s.groups, vec![Section { name: "Mall".into(), on: false, times: 2500, asks: vec![Ask { item: i("stone"), min: 7, max: None }] }]);
    assert_eq!(setup(&mut g, json!({ "name": "storage-chest", "request_filters": { "sections": [{ "index": 1, "filters": [q(1, "coal", 0)] }] } })).filters, vec![i("coal")]);
    assert_eq!(setup(&mut g, json!({ "name": "roboport", "request_filters": { "sections": [{ "index": 1, "group": "Ports", "filters": [q(1, "construction-robot", 25)] }] } })).berths, [0, 25]);
    let c = setup(&mut g, json!({ "name": "requester-chest", "control_behavior": { "circuit_mode_of_operation": 1, "circuit_condition_enabled": true, "circuit_condition": { "first_signal": { "name": "coal" }, "constant": 1, "comparator": "<" } } })).circuit.unwrap();
    assert!(c.has(Op::SetRequests) && !c.has(Op::Contents) && c.enable);
    let c = setup(&mut g, json!({ "name": "buffer-chest", "control_behavior": { "read_contents": false, "set_requests": true } })).circuit.unwrap();
    assert!(c.has(Op::SetRequests) && !c.has(Op::Contents));
}
#[test]
fn real_combinators() {
    let mut g = game();
    let part = |g: &mut Game, name: &str, b: Value| setup(g, json!({ "name": name, "player_description": "Why", "control_behavior": b })).circuit.unwrap();
    let c = part(&mut g, "arithmetic-combinator", json!({ "arithmetic_conditions": { "first_signal": sign("each"), "second_constant": -1, "operation": "AND", "output_signal": sign("A"), "first_signal_networks": { "red": true, "green": false } } }));
    assert_eq!(c.note, "Why");
    let Part::Arith(a) = c.part else { panic!() };
    assert_eq!((a.a, a.sum, a.b, a.out, a.a_from, a.b_from), (Side::Sig(EACH), Sum::And, Side::Num(-1), Some(virt("A")), Wires { red: true, green: false }, Wires::default()));
    let Part::Arith(a) = part(&mut g, "arithmetic-combinator", json!({ "arithmetic_conditions": { "first_signal": sign("A"), "second_constant": 2, "output_signal": sign("A") } })).part else { panic!() };
    assert_eq!(a.sum, Sum::Times, "left out because it is the usual one");
    let Part::Decide(d) = part(&mut g, "decider-combinator", json!({ "decider_conditions": { "conditions": [{ "first_signal": { "name": "coal" }, "constant": 10 }, { "first_signal": sign("B"), "comparator": ">", "compare_type": "and" }, { "first_signal": sign("C"), "constant": 1, "comparator": "≠" }], "outputs": [{ "signal": sign("check"), "copy_count_from_input": false }, { "signal": sign("everything"), "networks": { "red": false } }] } })).part else { panic!() };
    assert_eq!(d.when.iter().map(|w| (w.or, w.cond.cmp)).collect::<Vec<_>>(), [(false, Cmp::Less), (false, Cmp::More), (true, Cmp::Not)]);
    assert_eq!((d.then[0].count, d.then[0].value, d.then[1].count, d.then[1].from), (false, 1, true, Wires { red: false, green: true }));
    let f = |k: u32, s: Value, n: i32| { let mut s = s; s["index"] = json!(k); s["quality"] = json!("normal"); s["comparator"] = json!("="); s["count"] = json!(n); s };
    let Part::Constant { on, groups } = part(&mut g, "constant-combinator", json!({ "is_on": false, "sections": { "sections": [{ "index": 1, "filters": [f(1, sign("letter-dot"), 4), f(3, json!({ "type": "fluid", "name": "water" }), -2)] }, { "index": 2, "group": "Set", "filters": [] }] } })).part else { panic!() };
    assert!(!on && groups.len() == 2 && groups[1].name == "Set");
    assert_eq!(groups[0].rows, vec![Some((virt("."), 4)), None, Some((Sig::Item(Protos::base().item("water")), -2))]);
    let Part::Selector(s) = part(&mut g, "selector-combinator", json!({ "operation": "select", "select_max": false, "index_signal": sign("I") })).part else { panic!() };
    assert!(s.rising && s.index == Side::Sig(virt("I")));
    let Part::Selector(s) = part(&mut g, "selector-combinator", json!({ "operation": "random", "random_update_interval": 60 })).part else { panic!() };
    assert_eq!((s.mode, s.every), (Select::Random, 60));
}
#[test]
fn real_lamps_speakers_panels_and_switches() {
    let mut g = game();
    let c = setup(&mut g, json!({ "name": "small-lamp", "color": { "r": 1, "g": 0.5, "b": 0, "a": 1 }, "always_on": true, "control_behavior": { "use_colors": true, "color_mode": 2, "rgb_signal": sign("C") } })).circuit.unwrap();
    let Part::Lamp(l) = &c.part else { panic!() };
    assert!(l.color == [255, 128, 0] && l.always && l.colors && l.way == Colors::Packed && l.packed == Some(virt("C")) && !c.enable);
    let c = setup(&mut g, json!({ "name": "programmable-speaker", "parameters": { "playback_volume": 0.5, "playback_mode": "global", "allow_polyphony": true, "volume_controlled_by_signal": false }, "alert_parameters": { "show_alert": true, "show_on_map": true, "icon_signal_id": sign("alert"), "alert_message": "Out of [virtual-signal=up-arrow]" }, "control_behavior": { "circuit_condition": { "first_signal": { "name": "coal" }, "constant": 5, "comparator": "<" }, "circuit_parameters": { "signal_value_is_pitch": true, "stop_playing_sounds": false, "instrument_id": 3, "note_id": 12 } } })).circuit.unwrap();
    let Part::Speaker(s) = &c.part else { panic!() };
    assert!(c.enable && s.volume == 50 && s.scope == 2 && s.polyphony && s.alert && s.pitch && s.instrument == 3 && s.note == 12 && s.icon == Some(virt("alert")));
    assert_eq!(s.text, "Out of [virtual-signal=up]");
    let c = setup(&mut g, json!({ "name": "display-panel", "text": "Coal", "icon": { "name": "coal" }, "always_show": true, "show_in_chart": true, "control_behavior": { "parameters": [{ "condition": { "first_signal": sign("A"), "constant": 0, "comparator": ">" }, "icon": sign("check"), "text": "Good" }] } })).circuit.unwrap();
    let Part::Panel(l) = &c.part else { panic!() };
    assert!(l.text == "Coal" && l.always && l.on_map && l.list.len() == 1 && l.list[0].text == "Good" && l.list[0].icon == Some(virt("check")));
    assert_eq!(setup(&mut g, json!({ "name": "power-switch", "switch_state": true, "control_behavior": { "circuit_enabled": true, "circuit_condition": { "first_signal": sign("P"), "comparator": ">" } } })).circuit.unwrap().part, Part::Switch { on: true });
}
#[test]
fn real_circuit_settings_of_machines_and_the_rest() {
    let mut g = game();
    let mut c = |e: &str, b: Value| *setup(&mut g, json!({ "name": e, "control_behavior": b })).circuit.unwrap();
    let x = c("assembling-machine-2", json!({ "set_recipe": true, "read_contents": true, "read_recipe_finished": true, "recipe_finished_signal": sign("F"), "read_working": true, "working_signal": { "name": "coal" }, "connect_to_logistic_network": true, "logistic_condition": { "first_signal": { "name": "coal" }, "constant": 100, "comparator": "<" } }));
    assert!(x.has(Op::SetRecipe) && x.has(Op::Contents) && x.has(Op::Crafting) && x.sig(Op::Finished) == Some(virt("F")) && x.robots && x.stock.cmp == Cmp::Less && !x.enable);
    assert!(!c("steel-furnace", json!({ "read_contents": true, "include_in_crafting": false })).has(Op::Crafting));
    let x = c("transport-belt", json!({ "circuit_enabled": true, "circuit_condition": { "first_signal": sign("A"), "constant": 1, "comparator": "=" }, "circuit_read_hand_contents": true, "circuit_contents_read_mode": 2 }));
    assert!(x.enable && x.has(Op::Contents) && x.mode == 2);
    let x = c("electric-mining-drill", json!({ "circuit_read_resources": true, "circuit_resource_read_mode": 1 }));
    assert!(x.has(Op::Ore) && x.mode == 1);
    let x = c("train-stop", json!({ "read_from_train": true, "read_stopped_train": true, "train_stopped_signal": sign("T"), "set_trains_limit": true, "trains_limit_signal": sign("L"), "read_trains_count": true, "trains_count_signal": sign("C") }));
    assert!(x.has(Op::SendTrain) && x.has(Op::TrainLoad) && x.sig(Op::TrainId) == Some(virt("T")) && x.sig(Op::SetLimit) == Some(virt("L")) && !x.has(Op::SetPriority));
    let x = c("rail-signal", json!({ "circuit_close_signal": true, "circuit_read_signal": false, "circuit_condition": { "first_signal": sign("A"), "constant": 0, "comparator": ">" } }));
    assert!(x.enable && !x.has(Op::Red));
    let x = c("rail-chain-signal", json!({ "circuit_read_signal": true, "red_output_signal": sign("red"), "orange_output_signal": sign("yellow"), "green_output_signal": sign("green"), "blue_output_signal": sign("X") }));
    assert!(x.sig(Op::Yellow) == Some(virt("yellow")) && x.sig(Op::Blue) == Some(virt("X")));
    let x = c("roboport", json!({ "read_items_mode": 2, "read_robot_stats": true }));
    assert!(x.has(Op::Contents) && x.mode == 1 && x.sig(Op::FreeCarriers) == Some(virt("X")));
    assert!(!c("roboport", json!({ "read_items_mode": 0 })).has(Op::Contents));
    let x = c("stone-wall", json!({ "circuit_open_gate": true, "circuit_condition": { "first_signal": sign("A"), "comparator": ">" }, "circuit_read_sensor": true, "output_signal": sign("G") }));
    assert!(x.enable && x.sig(Op::Player) == Some(virt("G")));
    let x = c("gun-turret", json!({ "set_priority_list": true, "set_ignore_unlisted_targets": true, "ignore_unlisted_targets_condition": { "first_signal": sign("A"), "constant": 3, "comparator": "=" }, "read_ammo": true }));
    assert!(x.has(Op::SetTargets) && x.has(Op::OnlyTargets) && x.has(Op::Ammo) && x.sides[0] == Cond::new(virt("A"), Cmp::Equal, Side::Num(3)));
    assert_eq!(c("accumulator", json!({ "output_signal": sign("A") })).sig(Op::Charge), Some(virt("A")));
    let x = c("nuclear-reactor", json!({ "read_fuel": true, "read_temperature": true, "temperature_signal": sign("T") }));
    assert!(x.has(Op::Fuel) && x.sig(Op::Heat) == Some(virt("T")));
    assert!(c("storage-tank", json!({})).has(Op::Contents) && !c("storage-tank", json!({ "read_contents": false })).has(Op::Contents));
    let x = c("splitter", json!({ "set_input_side": true, "input_left_condition": { "first_signal": sign("L"), "comparator": ">" }, "set_filter": true }));
    assert!(x.has(Op::InSides) && x.has(Op::SetFilter) && x.sides[0].left == Some(virt("L")) && x.sides[1] == Cond::default());
}
#[test]
fn a_real_train_with_its_station() {
    let mut g = game();
    let stop = |k: u32, n: &str| json!({ "station": n, "wait_conditions": [{ "type": "inactivity", "compare_type": "or", "ticks": 300 * k }, { "type": "circuit", "compare_type": "and", "condition": { "first_signal": sign("check"), "constant": 0, "comparator": ">" } }] });
    let (d, lost) = read(&mut g, json!([
        { "name": "straight-rail", "position": { "x": 1, "y": 1 } }, { "name": "train-stop", "position": { "x": 4, "y": 0 }, "station": "[virtual-signal=signal-pink][item=coal] Up", "color": { "r": 1, "g": 0, "b": 0, "a": 0.5 }, "manual_trains_limit": 3, "priority": 60 },
        { "name": "locomotive", "position": { "x": 1, "y": 4 }, "orientation": 0, "color": { "r": 0, "g": 0, "b": 1, "a": 0.5 }, "copy_color_from_train_stop": false, "enable_logistics_while_moving": true, "items": [{ "id": { "name": "coal" }, "items": { "in_inventory": [{ "inventory": 1, "stack": 0, "count": 50 }, { "inventory": 1, "stack": 1, "count": 50 }] } }] },
        { "name": "cargo-wagon", "position": { "x": 1, "y": 11 }, "orientation": 0, "inventory": { "filters": [{ "index": 2, "name": "coal", "quality": "normal", "comparator": "=" }], "bar": 5 } }]),
        json!({ "stock_connections": [{ "stock": 3, "back": 4 }, { "stock": 4, "front": 3 }], "schedules": [{ "locomotives": [3], "schedule": { "group": "Coal", "records": [stop(1, "A"), stop(2, "[virtual-signal=signal-pink][item=coal] Up")], "interrupts": [{ "name": "Refuel", "inside_interrupt": true, "conditions": [{ "type": "fuel_item_count_all", "compare_type": "and", "condition": { "first_signal": { "name": "coal" }, "constant": 5, "comparator": "<" } }], "targets": [{ "station": "Fuel", "wait_conditions": [{ "type": "fuel_full", "compare_type": "and" }] }] }] } }] }));
    assert!(lost.is_empty(), "{lost:?}");
    let h = d.parts.iter().find_map(|p| p.set.setup.stop.clone()).unwrap();
    assert_eq!((h.name.as_str(), h.limit, h.priority, h.color), ("[virtual-signal=pink][item=coal] Up", Some(3), 60, Some([255, 0, 0])));
    let (l, w) = (&d.coaches[0], &d.coaches[1]);
    assert_eq!((l.set.color, l.set.painted, l.fuel.clone(), l.train == w.train), (Some([0, 0, 255]), true, vec![(g.p.item("coal"), 100)], true));
    assert_eq!((w.set.sieve[1], w.set.limit), (Some(g.p.item("coal")), Some(5)));
    assert_eq!(l.set.group.as_deref(), Some("Coal"));
    assert_eq!(l.set.plan.orders[1].to, Place::Named(h.name), "the order and the stop still have the same name");
    assert_eq!(l.set.plan.orders[1].waits[0].what, What::Idle(10));
    assert_eq!(l.set.plan.interrupts, ["Refuel"]);
    assert_eq!(d.interrupts["Refuel"].orders[0].waits[0].what, What::FullFuel);
}
#[test]
fn what_is_not_known_here_is_named() {
    let mut g = game();
    let (d, lost) = read(&mut g, json!([
        { "name": "steel-chest" }, { "name": "turbo-transport-belt" }, { "name": "turbo-transport-belt" }, { "name": "elevated-straight-rail" },
        { "name": "assembling-machine-3", "quality": "legendary", "recipe": "tungsten-plate", "items": [{ "id": { "name": "quality-module" }, "items": { "in_inventory": [{ "inventory": 4, "stack": 0 }] } }] },
        { "name": "fast-inserter", "use_filters": true, "filters": [{ "index": 1, "name": "holmium-ore" }, { "index": 2, "name": "coal" }] },
        { "name": "constant-combinator", "control_behavior": { "sections": { "sections": [{ "index": 1, "filters": [{ "index": 1, "type": "virtual", "name": "signal-any-quality", "count": 1 }] }] } } }]), json!({}));
    assert_eq!(d.parts.len(), 4);
    let has = |n: &str| lost.get(n).copied().unwrap_or(0);
    assert_eq!((has("turbo-transport-belt"), has("elevated-straight-rail"), has("legendary quality"), has("the recipe tungsten-plate"), has("quality-module"), has("holmium-ore"), has("signal-any-quality")), (2, 1, 1, 1, 1, 1, 1), "{lost:?}");
    assert_eq!(d.parts.iter().flat_map(|p| p.set.setup.filters.clone()).collect::<Vec<_>>(), vec![g.p.item("coal")], "the rest stays");
    let t = millwright::strings::lost_text(&lost);
    assert!(t.starts_with("turbo-transport-belt (2 times)") && t.contains("1 more kind"), "{t}");
    let e = g.read_in(&pack(&json!({ "blueprint": { "version": 562949958402048u64, "entities": [{ "name": "foundry", "position": { "x": 0, "y": 0 } }] } })), None).unwrap_err();
    assert!(e.contains("foundry"), "{e}");
}
