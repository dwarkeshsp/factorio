//! What a building, a train and a blueprint are set to, in the words of the real game's blueprint strings, both ways.
//!
//! Field by field after the official description of blueprints (lua-api.factorio.com, version 2.0). `settings_out` writes, `settings_in` reads.
//! Whatever does not come back the same goes along whole under a key of our own, which the real game passes over.
use crate::circuits::*;
use crate::circuits::Value as Side;
use crate::dispatch::{Halt, Interrupt, Order, Place, Plan, Term, What};
use crate::personal::{Ask, Section};
use crate::proto::*;
use crate::train_plans::{CarSet, CoachPlan};
use crate::world::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// What a string held that has no place here, by name, and how often.
pub type Lost = BTreeMap<String, u32>;
pub fn lose(l: &mut Lost, what: impl Into<String>) { *l.entry(what.into().chars().take(60).collect()).or_insert(0) += 1; }
/// The same in words, the commonest first.
pub fn lost_text(l: &Lost) -> String {
    let mut v: Vec<(&String, &u32)> = l.iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    let mut t: Vec<String> = v.iter().take(6).map(|(n, k)| if **k > 1 { format!("{n} ({k} times)") } else { n.to_string() }).collect();
    if v.len() > 6 { t.push(if v.len() == 7 { "1 more kind of thing".into() } else { format!("{} more kinds of things", v.len() - 6) }); }
    t.join(", ")
}

// ---- signals ----

/// Virtual signals whose names in strings are not simply "signal-" and ours.
const NAMES: &[(&str, &str)] = &[
    (",", "signal-comma"), (".", "signal-letter-dot"), ("!", "signal-exclamation-mark"), ("?", "signal-question-mark"), (":", "signal-colon"), ("/", "signal-slash"), ("'", "signal-apostrophe"), ("\"", "signal-quotation-mark"), ("&", "signal-ampersand"), ("^", "signal-circumflex-accent"), ("#", "signal-number-sign"), ("%", "signal-percent"),
    ("+", "signal-plus"), ("-", "signal-minus"), ("*", "signal-multiplication"), ("÷", "signal-division"), ("=", "signal-equal"), ("≠", "signal-not-equal"), ("<", "signal-less-than"), (">", "signal-greater-than"), ("≤", "signal-less-than-or-equal-to"), ("≥", "signal-greater-than-or-equal-to"),
    ("(", "signal-left-parenthesis"), (")", "signal-right-parenthesis"), ("[", "signal-left-square-bracket"), ("]", "signal-right-square-bracket"),
    ("vertical", "shape-vertical"), ("horizontal", "shape-horizontal"), ("diagonal", "shape-diagonal"), ("diagonal-2", "shape-diagonal-2"), ("cross", "shape-cross"), ("diagonal-cross", "shape-diagonal-cross"), ("circle", "shape-circle"),
    ("curve", "shape-curve"), ("curve-2", "shape-curve-2"), ("curve-3", "shape-curve-3"), ("curve-4", "shape-curve-4"), ("corner", "shape-corner"), ("corner-2", "shape-corner-2"), ("corner-3", "shape-corner-3"), ("corner-4", "shape-corner-4"),
    ("t-junction", "shape-t"), ("t-junction-2", "shape-t-2"), ("t-junction-3", "shape-t-3"), ("t-junction-4", "shape-t-4"),
    ("up", "up-arrow"), ("up-right", "up-right-arrow"), ("right", "right-arrow"), ("down-right", "down-right-arrow"), ("down", "down-arrow"), ("down-left", "down-left-arrow"), ("left", "left-arrow"), ("up-left", "up-left-arrow"),
    ("left-right", "signal-left-right-arrow"), ("up-down", "signal-up-down-arrow"), ("clockwise", "signal-clockwise-circle-arrow"), ("anticlockwise", "signal-anticlockwise-circle-arrow"),
    ("battery-half", "signal-battery-mid-level"), ("cold", "signal-thermometer-blue"), ("hot", "signal-thermometer-red"), ("stack", "signal-stack-size"), ("trash", "signal-trash-bin"), ("flask", "signal-science-pack"), ("flag", "signal-white-flag"),
];
/// Other names that mean the same.
const ALSO: &[(&str, &str)] = &[("signal-dot", "."), ("signal-rightwards-leftwards-arrow", "left-right"), ("signal-upwards-downwards-arrow", "up-down"), ("signal-snowflake", "cold")];
/// What is no signal of its own there but the picture of a thing on the map.
const THINGS: &[(&str, &str)] = &[("small-worm", "small-worm-turret"), ("medium-worm", "medium-worm-turret"), ("big-worm", "big-worm-turret"), ("behemoth-worm", "behemoth-worm-turret"), ("tree", "tree-01"), ("dead-tree", "dead-grey-trunk"), ("rock", "big-rock"), ("huge-rock", "huge-rock"), ("cliff", "cliff")];
fn number(id: &str) -> Option<u8> { VIRTUAL.iter().position(|x| x.0 == id).map(|i| i as u8) }
/// The kind of signal and its name for one that is no item.
fn real(v: u8) -> (&'static str, String) {
    let id = VIRTUAL.get(v as usize).map_or("unknown", |x| x.0);
    if id == "nauvis" { return ("space-location", id.into()); }
    if of_land(v) { return ("entity", THINGS.iter().find(|t| t.0 == id).map_or(id, |t| t.1).into()); }
    ("virtual", NAMES.iter().find(|n| n.0 == id).map_or_else(|| format!("signal-{id}"), |n| n.1.into()))
}
/// The signal of this kind and name.
pub fn known(p: &Protos, kind: &str, n: &str) -> Option<Sig> {
    let virt = || NAMES.iter().find(|x| x.1 == n).or(None).map(|x| x.0).or(ALSO.iter().find(|x| x.0 == n).map(|x| x.1)).or(n.strip_prefix("signal-")).and_then(number).filter(|v| !of_land(*v));
    let thing = || THINGS.iter().find(|t| t.1 == n).map(|t| t.0).or(if n.starts_with("tree-") { Some("tree") } else if n.starts_with("dead-") || n.starts_with("dry-") { Some("dead-tree") } else { Some(n) }).and_then(number).filter(|v| of_land(*v));
    match kind { "virtual" => virt().map(Sig::Virt), "entity" | "space-location" => thing().map(Sig::Virt).or_else(|| p.find_item(n).map(Sig::Item)), _ => p.find_item(n).map(Sig::Item) }
}
pub fn sig_out(p: &Protos, s: Sig) -> Value {
    match s {
        Sig::Item(i) => { let t = &p.items[i as usize]; if t.fluid { json!({ "type": "fluid", "name": t.id }) } else { json!({ "name": t.id }) } }
        Sig::Virt(v) => { let (k, n) = real(v); json!({ "type": k, "name": n }) }
    }
}
pub fn sig_in(p: &Protos, v: &Value, lost: &mut Lost) -> Option<Sig> {
    let n = v["name"].as_str()?;
    quality(v, lost);
    let s = known(p, v["type"].as_str().unwrap_or("item"), n);
    if s.is_none() { lose(lost, n); }
    s
}
/// There is only one quality here.
pub fn quality(v: &Value, lost: &mut Lost) { for q in ["quality", "recipe_quality"].iter().filter_map(|k| v[*k].as_str()).filter(|q| !matches!(*q, "normal" | "quality-unknown")) { lose(lost, format!("{q} quality")); } }
/// Pictures within a text, from our names to those of strings or back.
fn retext(p: &Protos, t: &str, out: bool) -> String {
    let (mut s, mut rest) = (String::new(), t);
    while let Some(a) = rest.find('[') {
        s.push_str(&rest[..a]); rest = &rest[a..];
        // A name may itself be a closing bracket.
        let from = if rest.starts_with("[virtual-signal=]") { 17 } else { 0 };
        let Some(end) = rest[from..].find(']').map(|k| k + from) else { break };
        let (k, n) = rest[1..end].split_once('=').unwrap_or(("", ""));
        let to = match (k, out) {
            ("virtual-signal", true) => number(n).or(n.strip_prefix("signal-").and_then(number)).map(|v| { let r = real(v); format!("[{}={}]", if r.0 == "virtual" { "virtual-signal" } else { r.0 }, r.1) }),
            ("virtual-signal", false) => known(p, "virtual", n).map(|s| crate::train_ui::token(p, s)),
            ("entity", false) => match known(p, k, n) { Some(s @ Sig::Virt(_)) => Some(crate::train_ui::token(p, s)), _ => None },
            _ => None,
        };
        match to { Some(x) => { s.push_str(&x); rest = &rest[end + 1..]; } None => { s.push('['); rest = &rest[1..]; } }
    }
    s.push_str(rest);
    s
}
fn text_in(p: &Protos, v: &Value, most: usize) -> String { retext(p, v.as_str().unwrap_or(""), false).chars().take(most).collect() }

// ---- conditions ----

fn whole(v: &Value) -> i32 { v.as_i64().or(v.as_f64().map(|n| n as i64)).unwrap_or(0) as i32 }
fn cmp_in(v: &Value) -> Cmp { match v.as_str().unwrap_or("<") { ">" => Cmp::More, "=" | "==" => Cmp::Equal, "≥" | ">=" => Cmp::AtLeast, "≤" | "<=" => Cmp::AtMost, "≠" | "!=" => Cmp::Not, _ => Cmp::Less } }
fn cond_out(p: &Protos, c: &Cond) -> Value {
    let mut v = json!({ "comparator": c.cmp.sign() });
    if let Some(s) = c.left { v["first_signal"] = sig_out(p, s); }
    match c.right { Side::Sig(s) => v["second_signal"] = sig_out(p, s), Side::Num(n) => v["constant"] = json!(n) }
    v
}
fn cond_in(p: &Protos, v: &Value, lost: &mut Lost) -> Cond {
    if v["first_signal"].is_null() && v["second_signal"].is_null() && v["comparator"].is_null() && v["constant"].is_null() { return Cond::default(); }
    Cond { left: sig_in(p, &v["first_signal"], lost), cmp: cmp_in(&v["comparator"]), right: sig_in(p, &v["second_signal"], lost).map_or_else(|| Side::Num(whole(&v["constant"])), Side::Sig) }
}
fn wires_out(v: &mut Value, key: &str, w: Wires) { if w != Wires::default() { v[key] = json!({ "red": w.red, "green": w.green }); } }
fn wires_in(v: &Value) -> Wires { Wires { red: v["red"].as_bool() != Some(false), green: v["green"].as_bool() != Some(false) } }

// ---- lists of items ----

fn filter(p: &Protos, k: usize, i: Id) -> Value { json!({ "index": k + 1, "name": p.items[i as usize].id, "quality": "normal", "comparator": "=" }) }
/// The items of a list of filters with the places they have in it, from nought.
fn filters_in(p: &Protos, v: &Value, lost: &mut Lost) -> Vec<(usize, Id)> {
    let mut l: Vec<(usize, Id)> = v.as_array().into_iter().flatten().enumerate().filter_map(|(k, f)| {
        let n = f["name"].as_str().or(f.as_str())?;
        quality(f, lost);
        let i = p.find_item(n); if i.is_none() { lose(lost, n); }
        Some((f["index"].as_u64().map_or(k, |n| (n.max(1) - 1).min(999) as usize), i?))
    }).collect();
    l.sort(); l
}
fn section(p: &Protos, k: usize, s: &Section) -> Value {
    let mut v = head(k, &s.name, s.on, s.times);
    v["filters"] = json!(s.asks.iter().enumerate().map(|(n, a)| { let mut q = filter(p, n, a.item); q["count"] = json!(a.min); if let Some(m) = a.max { q["max_count"] = json!(m); } q }).collect::<Vec<_>>());
    v
}
fn head(k: usize, name: &str, on: bool, times: i32) -> Value {
    let mut v = json!({ "index": k + 1 });
    if !name.is_empty() { v["group"] = json!(name); }
    if !on { v["active"] = json!(false); }
    if times != 1000 { v["multiplier"] = json!(times as f64 / 1000.0); }
    v
}
fn head_in(s: &Value) -> (String, bool, i32) { (s["group"].as_str().unwrap_or("").chars().take(60).collect(), s["active"].as_bool() != Some(false), s["multiplier"].as_f64().map_or(1000, |n| (n * 1000.0).round().clamp(-1e9, 1e9) as i32)) }
fn sections_in(p: &Protos, v: &Value, lost: &mut Lost) -> Vec<Section> {
    const MOST: u64 = 1_000_000_000;
    let ask = |f: &Value, lost: &mut Lost| -> Option<Ask> {
        let n = f["name"].as_str()?;
        quality(f, lost);
        let i = p.find_item(n); if i.is_none() { lose(lost, n); }
        Some(Ask { item: i?, min: f["count"].as_f64().unwrap_or(0.0).clamp(0.0, MOST as f64) as u32, max: f["max_count"].as_u64().map(|n| n.min(MOST) as u32) })
    };
    // Version 1 had one list, straight in it.
    if let Some(l) = v.as_array() { let asks: Vec<Ask> = l.iter().filter_map(|f| ask(f, lost)).collect(); return if asks.is_empty() { vec![] } else { vec![Section { asks, ..Section::new() }] }; }
    v["sections"].as_array().into_iter().flatten().take(100).map(|s| { let (name, on, times) = head_in(s); Section { name, on, times, asks: s["filters"].as_array().into_iter().flatten().take(1000).filter_map(|f| ask(f, lost)).collect() } }).collect()
}

fn color_out(c: [u8; 3]) -> Value { let n = |k: usize| c[k] as f64 / 255.0; json!({ "r": n(0), "g": n(1), "b": n(2), "a": 1 }) }
fn color_in(v: &Value) -> Option<[u8; 3]> {
    if !v.is_object() { return None; }
    let n = |k: &str| v[k].as_f64().unwrap_or(0.0).clamp(0.0, 255.0);
    let k = if ["r", "g", "b"].iter().any(|c| n(c) > 1.0) { 1.0 } else { 255.0 };
    Some([(n("r") * k).round() as u8, (n("g") * k).round() as u8, (n("b") * k).round() as u8])
}
fn put(v: &mut Value, more: Vec<(&str, Value)>) { for (k, x) in more { v[k] = x; } }

// ---- buildings ----

/// The switches of circuit settings that are a yes or no with at most a signal, by the names the real game has for them.
fn switches(k: Kind, chest: bool) -> &'static [(Op, &'static str, &'static str)] {
    use Op::*;
    match k {
        Kind::Belt => &[(Contents, "circuit_read_hand_contents", "")],
        Kind::Splitter => &[(InSides, "set_input_side", ""), (OutSides, "set_output_side", ""), (SetFilter, "set_filter", "")],
        Kind::Inserter => &[(SetFilters, "circuit_set_filters", ""), (Contents, "circuit_read_hand_contents", ""), (SetHand, "circuit_set_stack_size", "stack_control_input_signal")],
        Kind::Assembler => &[(SetRecipe, "set_recipe", ""), (Contents, "read_contents", ""), (Crafting, "include_in_crafting", ""), (Fuel, "include_fuel", ""), (Ingredients, "read_ingredients", ""), (Finished, "read_recipe_finished", "recipe_finished_signal"), (Working, "read_working", "working_signal")],
        Kind::Furnace => &[(Contents, "read_contents", ""), (Crafting, "include_in_crafting", ""), (Fuel, "include_fuel", ""), (Ingredients, "read_ingredients", ""), (Finished, "read_recipe_finished", "recipe_finished_signal"), (Working, "read_working", "working_signal")],
        Kind::Chest | Kind::Pad if chest => &[(Contents, "read_contents", ""), (Empty, "read_empty_slots", "empty_slots_signal"), (SetRequests, "set_requests", "")],
        Kind::Chest | Kind::Pad => &[(Contents, "read_contents", ""), (Empty, "read_empty_slots", "empty_slots_signal")],
        Kind::Pipe | Kind::PipeGround | Kind::Tank => &[(Contents, "read_contents", ""), (FluidHeat, "read_temperature", "temperature_signal")],
        Kind::Mover => &[(SetFilter, "set_filter", "")],
        Kind::Boiler => &[(Fuel, "read_fuel", "")],
        Kind::Reactor => &[(Fuel, "read_fuel", ""), (Heat, "read_temperature", "temperature_signal")],
        Kind::HeatPipe => &[(Heat, "read_temperature", "temperature_signal")],
        Kind::Drill | Kind::Pumpjack => &[(Ore, "circuit_read_resources", "")],
        Kind::Lab => &[(SetResearch, "set_research", ""), (Contents, "read_contents", ""), (Cost, "read_research_cost", ""), (Level, "read_technology_level", "technology_level_signal")],
        Kind::Turret | Kind::Laser | Kind::Flame => &[(SetTargets, "set_priority_list", ""), (OnlyTargets, "set_ignore_unlisted_targets", ""), (Ammo, "read_ammo", "")],
        Kind::Artillery => &[(Ammo, "read_ammo", "")],
        Kind::Accumulator => &[(Charge, "read_charge", "output_signal")],
        Kind::Wall => &[(Player, "circuit_read_sensor", "output_signal")],
        Kind::TrainStop => &[(SendTrain, "send_to_train", ""), (TrainLoad, "read_from_train", ""), (TrainId, "read_stopped_train", "train_stopped_signal"), (TrainCount, "read_trains_count", "trains_count_signal"), (SetLimit, "set_trains_limit", "trains_limit_signal"), (SetPriority, "set_priority", "priority_signal")],
        _ => &[],
    }
}
/// Several signals that one switch turns on together.
fn sets(k: Kind) -> Option<(&'static str, &'static [(Op, &'static str)])> {
    use Op::*;
    Some(match k {
        Kind::Roboport => ("read_robot_stats", &[(FreeCarriers, "available_logistic_output_signal"), (Carriers, "total_logistic_output_signal"), (FreeBuilders, "available_construction_output_signal"), (Builders, "total_construction_output_signal"), (Ports, "roboport_count_output_signal")]),
        Kind::Signal => ("circuit_read_signal", &[(Red, "red_output_signal"), (Yellow, "orange_output_signal"), (Green, "green_output_signal")]),
        Kind::ChainSignal => ("circuit_read_signal", &[(Red, "red_output_signal"), (Yellow, "orange_output_signal"), (Green, "green_output_signal"), (Blue, "blue_output_signal")]),
        _ => return None,
    })
}
/// What the condition that switches a building is turned on by.
fn enabler(k: Kind) -> &'static str { match k { Kind::Signal => "circuit_close_signal", Kind::Wall => "circuit_open_gate", Kind::Chest => "circuit_condition_enabled", _ => "circuit_enabled" } }
const SIDES: [&str; 4] = ["input_left_condition", "input_right_condition", "output_left_condition", "output_right_condition"];
const SCOPES: [&str; 3] = ["local", "surface", "global"];
fn rest_name(s: Select) -> &'static str { match s { Select::Input => "select", Select::Count => "count", Select::Random => "random", Select::Stack => "stack-size", Select::Time => "time" } }

fn circuit_out(p: &Protos, e: Id, c: &Circuit, v: &mut Value) {
    let q = &p.ents[e as usize];
    let k = q.kind;
    let mut b = json!({});
    match &c.part {
        Part::Arith(a) => {
            let mut m = json!({ "operation": a.sum.sign() });
            for (n, s, w) in [("first", a.a, a.a_from), ("second", a.b, a.b_from)] { match s { Side::Sig(s) => m[format!("{n}_signal")] = sig_out(p, s), Side::Num(x) => m[format!("{n}_constant")] = json!(x) } wires_out(&mut m, &format!("{n}_signal_networks"), w); }
            if let Some(s) = a.out { m["output_signal"] = sig_out(p, s); }
            b["arithmetic_conditions"] = m;
        }
        Part::Decide(d) => {
            let send = |l: &Vec<Send>| l.iter().map(|s| { let mut m = json!({ "copy_count_from_input": s.count }); if let Some(x) = s.sig { m["signal"] = sig_out(p, x); } if s.value != 1 { m["constant"] = json!(s.value); } wires_out(&mut m, "networks", s.from); m }).collect::<Vec<_>>();
            let when: Vec<Value> = d.when.iter().map(|w| { let mut m = cond_out(p, &w.cond); m["compare_type"] = json!(if w.or { "or" } else { "and" }); wires_out(&mut m, "first_signal_networks", w.left_from); wires_out(&mut m, "second_signal_networks", w.right_from); m }).collect();
            b["decider_conditions"] = json!({ "conditions": when, "outputs": send(&d.then) });
            if !d.other.is_empty() { b["decider_conditions"]["else_outputs"] = json!(send(&d.other)); }
        }
        Part::Constant { on, groups } => {
            if !on { b["is_on"] = json!(false); }
            b["sections"] = json!({ "sections": groups.iter().enumerate().map(|(k, g)| { let mut s = head(k, &g.name, g.on, g.times); s["filters"] = json!(g.rows.iter().enumerate().filter_map(|(n, r)| { let (x, count) = (*r)?; let mut m = sig_out(p, x); put(&mut m, vec![("index", json!(n + 1)), ("quality", json!("normal")), ("comparator", json!("=")), ("count", json!(count))]); Some(m) }).collect::<Vec<_>>()); s }).collect::<Vec<_>>() });
        }
        Part::Selector(s) => {
            b["operation"] = json!(rest_name(s.mode));
            match s.mode {
                Select::Input => { b["select_max"] = json!(!s.rising); if s.cmp != Cmp::Equal { b["index_comparator"] = json!(s.cmp.sign()); } match s.index { Side::Sig(x) => b["index_signal"] = sig_out(p, x), Side::Num(n) => b["index_constant"] = json!(n) } }
                Select::Count => if let Some(x) = s.count { b["count_signal"] = sig_out(p, x); },
                Select::Random => b["random_update_interval"] = json!(s.every),
                Select::Stack => {}
                Select::Time => for (n, x) in ["game_tick_signal", "day_tick_signal", "day_length_signal"].iter().zip(s.time) { if let Some(x) = x { b[*n] = sig_out(p, x); } },
            }
        }
        Part::Lamp(l) => {
            if l.color != Lamp::default().color { v["color"] = color_out(l.color); }
            if l.always { v["always_on"] = json!(true); }
            if l.colors { b["use_colors"] = json!(true); }
            if l.way != Colors::Mapping { b["color_mode"] = json!(l.way as u8); }
            for (n, x) in [("red_signal", l.parts[0]), ("green_signal", l.parts[1]), ("blue_signal", l.parts[2]), ("rgb_signal", l.packed)] { if let Some(x) = x { b[n] = sig_out(p, x); } }
        }
        Part::Speaker(s) => {
            v["parameters"] = json!({ "playback_volume": s.volume as f64 / 100.0, "playback_mode": SCOPES[s.scope as usize % 3], "allow_polyphony": s.polyphony, "volume_controlled_by_signal": s.volume_sig.is_some() });
            if let Some(x) = s.volume_sig { v["parameters"]["volume_signal_id"] = sig_out(p, x); }
            v["alert_parameters"] = json!({ "show_alert": s.alert, "show_on_map": s.on_map, "alert_message": retext(p, &s.text, true) });
            if let Some(x) = s.icon { v["alert_parameters"]["icon_signal_id"] = sig_out(p, x); }
            b["circuit_parameters"] = json!({ "signal_value_is_pitch": s.pitch, "stop_playing_sounds": s.stop, "instrument_id": s.instrument, "note_id": s.note });
        }
        Part::Panel(l) => {
            if !l.text.is_empty() { v["text"] = json!(retext(p, &l.text, true)); }
            if let Some(x) = l.icon { v["icon"] = sig_out(p, x); }
            if l.always { v["always_show"] = json!(true); }
            if l.on_map { v["show_in_chart"] = json!(true); }
            if !l.list.is_empty() { b["parameters"] = json!(l.list.iter().map(|m| { let mut x = json!({ "condition": cond_out(p, &m.cond), "text": retext(p, &m.text, true) }); if let Some(i) = m.icon { x["icon"] = sig_out(p, i); } x }).collect::<Vec<_>>()); }
        }
        Part::Switch { on } => v["switch_state"] = json!(on),
        Part::None => {}
    }
    if !c.note.is_empty() { v["player_description"] = json!(retext(p, &c.note, true)); }
    let fresh = Circuit::fresh(p, e);
    let asks = q.role.map_or(false, |r| r.asks());
    for (op, key, sig) in switches(k, asks) {
        // What it would do anyway need not be said.
        if c.has(*op) || fresh.has(*op) { b[*key] = json!(c.has(*op)); }
        if let Some(s) = c.sig(*op).filter(|_| !sig.is_empty()) { b[*sig] = sig_out(p, s); }
    }
    if let Some((key, l)) = sets(k) { let on = l.iter().any(|o| c.has(o.0)); if on || l.iter().any(|o| fresh.has(o.0)) { b[key] = json!(on); } for (op, n) in l { if let Some(s) = c.sig(*op) { b[*n] = sig_out(p, s); } } }
    let read = c.has(Op::Contents);
    match k {
        Kind::Belt => b["circuit_contents_read_mode"] = json!(c.mode),
        Kind::Inserter if read || c.mode != 1 => b["circuit_hand_read_mode"] = json!(1 - c.mode.min(1)),
        Kind::Drill => b["circuit_resource_read_mode"] = json!(c.mode),
        Kind::Roboport => b["read_items_mode"] = json!(if read { 1 + c.mode } else { 0 }),
        Kind::Silo => b["read_items_mode"] = json!(read as u8),
        Kind::Pipe | Kind::PipeGround | Kind::Tank => b["circuit_mode_of_operation"] = json!(if read { 1 + c.mode } else { 0 }),
        Kind::Chest if asks => b["circuit_mode_of_operation"] = json!(if c.has(Op::SetRequests) { 1 } else if read { 0 } else { 2 }),
        Kind::Assembler | Kind::Furnace if read && !c.has(Op::Crafting) => b["include_in_crafting"] = json!(false),
        Kind::Splitter => for (n, x) in SIDES.iter().zip(&c.sides) { if *x != Cond::default() { b[*n] = cond_out(p, x); } },
        _ => {}
    }
    if k.guard() && c.sides[0] != Cond::default() { b["ignore_unlisted_targets_condition"] = cond_out(p, &c.sides[0]); }
    if k == Kind::Lab {
        if let Some(t) = c.tech.and_then(|t| p.techs.get(t as usize)) { b["conditions"] = json!([{ "condition": cond_out(p, &c.cond), "name": t.id }]); }
    } else if heeds(k).is_some() {
        if c.enable && k != Kind::Speaker { b[enabler(k)] = json!(true); }
        if c.cond != Cond::default() { b["circuit_condition"] = cond_out(p, &c.cond); }
        if c.robots { b["connect_to_logistic_network"] = json!(true); }
        if c.stock != Cond::default() { b["logistic_condition"] = cond_out(p, &c.stock); }
    }
    v["control_behavior"] = b;
}
fn circuit_in(p: &Protos, id: Id, v: &Value, lost: &mut Lost) -> Option<Circuit> {
    let q = &p.ents[id as usize];
    let k = q.kind;
    let b = &v["control_behavior"];
    let mut c = Circuit::fresh(p, id);
    let sig = |v: &Value, lost: &mut Lost| sig_in(p, v, lost);
    if b.is_null() && matches!(c.part, Part::None) { return None; }
    let text = |v: &Value, n: usize| text_in(p, v, n);
    c.note = text(&v["player_description"], 1000);
    let on = |v: &Value, k: &str| v[k].as_bool() == Some(true);
    match &mut c.part {
        Part::Arith(a) => {
            let m = &b["arithmetic_conditions"];
            let mut side = |n: &str| sig_in(p, &m[format!("{n}_signal")], lost).map_or_else(|| Side::Num(whole(&m[format!("{n}_constant")])), Side::Sig);
            (a.a, a.b) = (side("first"), side("second"));
            (a.a_from, a.b_from) = (wires_in(&m["first_signal_networks"]), wires_in(&m["second_signal_networks"]));
            a.sum = Sum::ALL.into_iter().find(|s| Some(s.sign()) == m["operation"].as_str().map(|s| s.to_uppercase()).as_deref()).unwrap_or_default();
            a.out = sig(&m["output_signal"], lost);
        }
        Part::Decide(d) if b["decider_conditions"].is_object() => {
            let m = &b["decider_conditions"];
            let mut send = |v: &Value| v.as_array().into_iter().flatten().take(100).map(|s| Send { sig: sig_in(p, &s["signal"], lost), count: s["copy_count_from_input"].as_bool() != Some(false), from: wires_in(&s["networks"]), value: if s["constant"].is_null() { 1 } else { whole(&s["constant"]) } }).collect::<Vec<_>>();
            (d.then, d.other) = (send(&m["outputs"]), send(&m["else_outputs"]));
            d.when = m["conditions"].as_array().into_iter().flatten().take(100).enumerate().map(|(n, w)| Clause { cond: cond_in(p, w, lost), left_from: wires_in(&w["first_signal_networks"]), right_from: wires_in(&w["second_signal_networks"]), or: n > 0 && w["compare_type"].as_str() != Some("and") }).collect();
            // Version 1 had a single comparison and a single output, straight in it.
            if m["conditions"].is_null() && !m["comparator"].is_null() { d.when = vec![Clause { cond: cond_in(p, m, lost), ..Clause::default() }]; d.then = vec![Send { sig: sig(&m["output_signal"], lost), count: m["copy_count_from_input"].as_bool() != Some(false), ..Send::default() }]; }
        }
        Part::Constant { on, groups } => {
            *on = b["is_on"].as_bool() != Some(false);
            let mut rows = |l: &Value| { let mut r: Vec<Option<(Sig, i32)>> = vec![]; for (n, f) in l.as_array().into_iter().flatten().take(1000).enumerate() { let s = if f["signal"].is_object() { &f["signal"] } else { f }; if let Some(s) = sig_in(p, s, lost) { let at = f["index"].as_u64().map_or(n, |k| (k.max(1) - 1).min(999) as usize); if r.len() <= at { r.resize(at + 1, None); } r[at] = Some((s, whole(&f["count"]))); } } r };
            if let Some(l) = b["sections"]["sections"].as_array() { *groups = l.iter().take(100).map(|s| { let (name, on, times) = head_in(s); Group { name, on, times, rows: rows(&s["filters"]) } }).collect(); if groups.is_empty() { groups.push(Group::default()); } }
            else if b["filters"].is_array() { groups[0].rows = rows(&b["filters"]); }
        }
        Part::Selector(s) => {
            match b["operation"].as_str().unwrap_or("select") { n => match Select::ALL.into_iter().find(|m| rest_name(m.0) == n) { Some(m) => s.mode = m.0, None => lose(lost, format!("the {n} mode of selector combinators")) } }
            s.rising = b["select_max"].as_bool() == Some(false);
            if !b["index_comparator"].is_null() { s.cmp = cmp_in(&b["index_comparator"]); }
            s.index = sig(&b["index_signal"], lost).map_or_else(|| Side::Num(whole(&b["index_constant"])), Side::Sig);
            s.count = sig(&b["count_signal"], lost);
            s.every = if s.mode == Select::Random { whole(&b["random_update_interval"]).max(0) } else { 1 };
            if s.mode == Select::Time { s.time = ["game_tick_signal", "day_tick_signal", "day_length_signal"].map(|n| sig(&b[n], lost)); }
        }
        Part::Lamp(l) => {
            if let Some(x) = color_in(&v["color"]) { l.color = x; }
            l.always = on(v, "always_on"); l.colors = on(b, "use_colors");
            l.way = match b["color_mode"].as_u64() { Some(1) => Colors::Parts, Some(2) => Colors::Packed, _ => Colors::Mapping };
            for (n, x) in ["red_signal", "green_signal", "blue_signal"].iter().zip(&mut l.parts) { if !b[*n].is_null() { *x = sig(&b[*n], lost); } }
            if !b["rgb_signal"].is_null() { l.packed = sig(&b["rgb_signal"], lost); }
        }
        Part::Speaker(s) => {
            let (m, a, x) = (&v["parameters"], &v["alert_parameters"], &b["circuit_parameters"]);
            if let Some(n) = m["playback_volume"].as_f64() { s.volume = (n * 100.0).round().clamp(0.0, 100.0) as i32; }
            s.scope = SCOPES.iter().position(|n| Some(*n) == m["playback_mode"].as_str()).unwrap_or(on(m, "playback_globally") as usize * 2) as u8;
            s.polyphony = on(m, "allow_polyphony");
            if on(m, "volume_controlled_by_signal") { s.volume_sig = sig(&m["volume_signal_id"], lost); }
            s.alert = on(a, "show_alert"); s.on_map = a["show_on_map"].as_bool() != Some(false); s.icon = sig(&a["icon_signal_id"], lost); s.text = text(&a["alert_message"], LETTERS);
            s.pitch = on(x, "signal_value_is_pitch"); s.stop = on(x, "stop_playing_sounds");
            s.instrument = (whole(&x["instrument_id"]).max(0) as usize).min(INSTRUMENTS.len() - 1) as u8;
            s.note = (whole(&x["note_id"]).max(0) as usize).min(INSTRUMENTS[s.instrument as usize].1 - 1) as u8;
        }
        Part::Panel(l) => {
            l.text = text(&v["text"], LETTERS); l.icon = sig(&v["icon"], lost); l.always = on(v, "always_show"); l.on_map = on(v, "show_in_chart");
            l.list = b["parameters"].as_array().into_iter().flatten().take(MESSAGES).map(|m| Message { cond: cond_in(p, &m["condition"], lost), icon: sig(&m["icon"], lost), text: text(&m["text"], LETTERS) }).collect();
        }
        Part::Switch { on } => *on = v["switch_state"].as_bool() == Some(true),
        _ => {}
    }
    let base = |op: Op| rows(p, id).iter().find(|r| r.op == op).and_then(|r| r.sig).map(Sig::virt);
    let had = c.clone();
    let asks = q.role.map_or(false, |r| r.asks());
    for (op, key, name) in switches(k, asks) {
        // Older strings have another word for some.
        let old = match *key { "include_fuel" => "read_fuel", "read_fuel" => "read_burner_fuel", _ => "" };
        let is = b[*key].as_bool().or(b[old].as_bool()).unwrap_or(had.has(*op));
        let s = if name.is_empty() { None } else if b[*name].is_null() { base(*op) } else { sig(&b[*name], lost) };
        c.set(*op, is, s);
    }
    if let Some((key, l)) = sets(k) { for (op, n) in l { let is = b[key].as_bool().unwrap_or(had.has(*op)); let s = if b[*n].is_null() { base(*op) } else { sig(&b[*n], lost) }; c.set(*op, is, s); } }
    let mode = |key: &str| b[key].as_u64();
    let way = |n: Option<u64>, c: &mut Circuit| if let Some(n) = n { c.set(Op::Contents, n > 0, None); c.mode = (n > 1) as u8; };
    match k {
        Kind::Belt => c.mode = mode("circuit_contents_read_mode").unwrap_or(0).min(2) as u8,
        Kind::Inserter => c.mode = (mode("circuit_hand_read_mode") != Some(1)) as u8,
        Kind::Drill => c.mode = (mode("circuit_resource_read_mode") == Some(1)) as u8,
        Kind::Roboport => way(mode("read_items_mode"), &mut c),
        Kind::Silo => { let m = mode("read_items_mode"); if m == Some(2) { lose(lost, "orbital requests read from a rocket silo"); } c.set(Op::Contents, m == Some(1) || m.is_none(), None); }
        Kind::Pipe | Kind::PipeGround | Kind::Tank => way(mode("circuit_mode_of_operation"), &mut c),
        Kind::Chest if asks && b["read_contents"].is_null() && b["set_requests"].is_null() => { let m = mode("circuit_mode_of_operation").unwrap_or(0); c.set(Op::Contents, m == 0, None); c.set(Op::SetRequests, m == 1, None); }
        Kind::Pad if b["read_contents"].is_null() => if let Some(m) = mode("circuit_mode_of_operation") { c.set(Op::Contents, m == 1, None); if m == 2 { lose(lost, "requests of a landing pad set by circuits"); } },
        // Left out, what is being made counts as contents.
        Kind::Assembler | Kind::Furnace => if c.has(Op::Contents) && b["include_in_crafting"].is_null() { c.set(Op::Crafting, true, None); },
        Kind::Splitter => for (n, x) in SIDES.iter().zip(&mut c.sides) { *x = cond_in(p, &b[*n], lost); },
        _ => {}
    }
    if k.guard() { c.sides[0] = cond_in(p, &b["ignore_unlisted_targets_condition"], lost); }
    if k == Kind::Lab {
        let l = b["conditions"].as_array().map_or(0, |l| l.len());
        if l > 1 { lose(lost, "all but the first of a lab's conditions"); }
        let m = &b["conditions"][0];
        c.cond = cond_in(p, &m["condition"], lost);
        c.tech = m["name"].as_str().and_then(|n| { let t = p.techs.iter().position(|t| t.id == n); if t.is_none() { lose(lost, n); } t }).map(|t| t as u16);
    } else if heeds(k).is_some() {
        c.enable = k == Kind::Speaker || on(b, enabler(k)) || on(b, "circuit_enable_disable") || (k == Kind::Chest && on(b, "circuit_enabled"));
        c.cond = cond_in(p, &b["circuit_condition"], lost);
        c.robots = on(b, "connect_to_logistic_network"); c.stock = cond_in(p, &b["logistic_condition"], lost);
    }
    Some(c)
}

/// Not what a chest's first requests can be, which have no name and no switch here.
fn special(s: &Section) -> bool { !s.name.is_empty() || !s.on || s.times != 1000 }
/// A chest's groups of requests, without the first if it is only there because we always have one.
fn sections(s: &Setup) -> Vec<Section> { let mut l = s.sections(); if l[0].asks.is_empty() && l.get(1).map_or(false, special) { l.remove(0); } l }
/// The settings of a building as fields of its entry in a string.
pub fn settings_out(p: &Protos, e: Id, s: &Setup, v: &mut Value) {
    let q = &p.ents[e as usize];
    let list = |l: &[Id]| json!(l.iter().enumerate().map(|(k, i)| filter(p, k, *i)).collect::<Vec<_>>());
    match q.kind {
        Kind::Inserter => {
            if !s.filters.is_empty() { v["filters"] = list(&s.filters); }
            if !s.filters.is_empty() || s.except { v["use_filters"] = json!(true); }
            if s.except { v["filter_mode"] = json!("blacklist"); }
            if s.hand > 0 { v["override_stack_size"] = json!(s.hand); }
        }
        Kind::Mover => if let Some(i) = s.filters.first() { v["fluid_filter"] = json!(p.items[*i as usize].id); },
        Kind::Splitter => {
            for (k, n) in ["input_priority", "output_priority"].iter().enumerate() { if s.prio[k] != 0 { v[*n] = json!(if s.prio[k] < 0 { "left" } else { "right" }); } }
            if let Some(i) = s.filters.first() { v["filter"] = json!({ "name": p.items[*i as usize].id, "quality": "normal", "comparator": "=" }); }
        }
        Kind::Chest | Kind::Pad => {
            if let Some(n) = s.limit { v["bar"] = json!(n); }
            if q.role == Some(Role::Storage) { if !s.filters.is_empty() { v["request_filters"] = json!({ "sections": [{ "index": 1, "filters": list(&s.filters) }] }); } }
            else {
                if !s.filters.is_empty() { v["filters"] = list(&s.filters); }
                if s.asks_any() || !s.groups.is_empty() || s.from_buffers || s.trash {
                    v["request_filters"] = json!({ "sections": sections(s).iter().enumerate().map(|(k, x)| section(p, k, x)).collect::<Vec<_>>() });
                    if s.from_buffers { v["request_filters"]["request_from_buffers"] = json!(true); }
                    if s.trash { v["request_filters"]["trash_not_requested"] = json!(true); }
                }
            }
        }
        Kind::Roboport => if s.berths != [0, 0] || !s.berth_name.is_empty() {
            let robots = ["logistic-robot", "construction-robot"].iter().zip(s.berths).filter(|r| r.1 > 0).filter_map(|r| Some(Ask { item: p.find_item(r.0)?, min: r.1 as u32, max: None })).collect();
            v["request_filters"] = json!({ "sections": [section(p, 0, &Section { name: s.berth_name.clone(), asks: robots, ..Section::new() })] });
        },
        Kind::Silo => if s.auto { v["launch_to_orbit_automatically"] = json!(true); },
        Kind::TrainStop => if let Some(h) = &s.stop {
            v["station"] = json!(retext(p, &h.name, true));
            if let Some(n) = h.limit { v["manual_trains_limit"] = json!(n); }
            if h.priority != 50 { v["priority"] = json!(h.priority); }
            if let Some(c) = h.color { v["color"] = color_out(c); }
        },
        _ => {}
    }
    if !s.targets.is_empty() { v["priority-list"] = json!(s.targets.iter().enumerate().map(|(k, q)| json!({ "index": k + 1, "name": match q { crate::aims::Prey::Worm(_) => format!("{}-turret", q.id(p)), _ => q.id(p).to_string() } })).collect::<Vec<_>>()); }
    if s.only_targets { v["ignore-unprioritised"] = json!(true); }
    if let Some(c) = &s.circuit { circuit_out(p, e, c, v); }
}
/// The same read back. What cannot be kept is added to `lost`.
pub fn settings_in(p: &Protos, e: Id, v: &Value, lost: &mut Lost) -> Setup {
    let q = &p.ents[e as usize];
    let mut s = Setup::default();
    let ids = |v: &Value, lost: &mut Lost| filters_in(p, v, lost).into_iter().map(|f| f.1).collect::<Vec<Id>>();
    match q.kind {
        Kind::Inserter => {
            // The list of a filter that is switched off is of no use to us.
            if v["use_filters"].as_bool() != Some(false) { s.filters = ids(&v["filters"], lost); s.except = v["filter_mode"].as_str() == Some("blacklist"); }
            s.hand = v["override_stack_size"].as_u64().unwrap_or(0).min(255) as u8;
        }
        Kind::Mover => s.filters = ids(&json!([v["fluid_filter"]]), lost),
        Kind::Splitter => {
            for (k, t) in ["input_priority", "output_priority"].iter().enumerate() { s.prio[k] = match v[*t].as_str() { Some("left") => -1, Some("right") => 1, _ => 0 }; }
            s.filters = ids(&json!([v["filter"]]), lost);
        }
        Kind::Chest | Kind::Pad => {
            if let Some(n) = v["bar"].as_u64() { s.limit = Some(n.min(60000) as u16); }
            let r = &v["request_filters"];
            if q.role == Some(Role::Storage) { s.filters = sections_in(p, r, lost).iter().flat_map(|x| &x.asks).map(|a| a.item).take(1).collect(); }
            else {
                s.filters = ids(&v["filters"], lost);
                let l = sections_in(p, r, lost);
                if l.first().map_or(false, special) { s.groups = l; } else if !l.is_empty() { s.set_sections(l); }
                s.from_buffers = r["request_from_buffers"].as_bool().or(v["request_from_buffers"].as_bool()) == Some(true);
                s.trash = r["trash_not_requested"].as_bool() == Some(true);
            }
        }
        Kind::Roboport => for x in sections_in(p, &v["request_filters"], lost) {
            if s.berth_name.is_empty() { s.berth_name = x.name.clone(); }
            for a in &x.asks { match p.items[a.item as usize].id.as_str() { "logistic-robot" => s.berths[0] = a.min.min(65535) as u16, "construction-robot" => s.berths[1] = a.min.min(65535) as u16, n => lose(lost, format!("{n} asked for by a roboport")) } }
        },
        Kind::Silo => s.auto = v["launch_to_orbit_automatically"].as_bool().or(v["auto_launch"].as_bool()) == Some(true),
        Kind::TrainStop => if v["station"].is_string() || !v["manual_trains_limit"].is_null() || !v["priority"].is_null() || v["color"].is_object() {
            s.stop = Some(Box::new(Halt { name: text_in(p, &v["station"], 200), limit: v["manual_trains_limit"].as_u64().map(|n| n.min(u32::MAX as u64) as u32), priority: v["priority"].as_u64().map_or(50, |n| n.min(255) as u8), color: color_in(&v["color"]) }));
        },
        _ => {}
    }
    for f in v["priority-list"].as_array().into_iter().flatten() { if let Some(n) = f["name"].as_str() { match crate::aims::Prey::find(p, n) { Some(q) => if !s.targets.contains(&q) { s.targets.push(q); }, None => lose(lost, n) } } }
    s.only_targets = v["ignore-unprioritised"].as_bool() == Some(true);
    s.circuit = circuit_in(p, e, v, lost).map(Box::new);
    s
}

// ---- track ----

/// The pieces of track: the real game's name and direction for each, the number of its shape here, and how far the corner lies from its middle.
/// Worked out from about 750 blueprints made in version 2: with these places nearly every end of a rail in them meets another.
const PIECES: [(&str, u8, u8, i32, i32); 24] = [
    ("straight-rail", 0, 1, -1, -1), ("straight-rail", 2, 7, -2, -2), ("straight-rail", 4, 13, -1, -1), ("straight-rail", 6, 19, -2, -2),
    ("curved-rail-a", 0, 0, -2, -4), ("curved-rail-a", 2, 2, -1, -4), ("curved-rail-a", 4, 12, -2, -2), ("curved-rail-a", 6, 14, -2, -1), ("curved-rail-a", 8, 23, -1, -2), ("curved-rail-a", 10, 3, -2, -2), ("curved-rail-a", 12, 11, -4, -1), ("curved-rail-a", 14, 15, -4, -2),
    ("curved-rail-b", 0, 20, -3, -3), ("curved-rail-b", 2, 5, -2, -3), ("curved-rail-b", 4, 9, -3, -3), ("curved-rail-b", 6, 17, -3, -2), ("curved-rail-b", 8, 21, -2, -3), ("curved-rail-b", 10, 6, -3, -3), ("curved-rail-b", 12, 8, -3, -2), ("curved-rail-b", 14, 18, -3, -3),
    ("half-diagonal-rail", 0, 22, -2, -3), ("half-diagonal-rail", 2, 4, -2, -3), ("half-diagonal-rail", 4, 10, -3, -2), ("half-diagonal-rail", 6, 16, -3, -2),
];
/// The name, direction and middle of a piece of track with this shape and corner.
pub fn rail_out(shape: u8, x: i32, y: i32) -> (&'static str, u8, i32, i32) { let r = PIECES.iter().find(|r| r.2 == shape).unwrap_or(&PIECES[0]); (r.0, r.1, x - r.3, y - r.4) }
/// The shape and corner of a piece of track, if it is one.
pub fn rail_in(name: &str, dir: u8, x: i32, y: i32) -> Option<(u8, i32, i32)> {
    let dir = if matches!(name, "straight-rail" | "half-diagonal-rail") { dir % 8 } else { dir % 16 };
    PIECES.iter().find(|r| r.0 == name && r.1 == dir).map(|r| (r.2, x + r.3, y + r.4))
}

/// How far from ours, in tiles, a signal of the real game stands beside track that runs neither straight nor at half a right angle.
/// There it can stand a little before the end of a piece of track or a little after it, which is the other place, and here only between those.
pub fn signal_shift(h: u8, other: bool) -> (i32, i32) { let d = match (h % 4, other) { (1, false) => (0, -1), (1, true) => (-1, 1), (3, false) => (-1, 0), (3, true) => (1, -1), _ => return (0, 0) }; crate::rails::turn(d, h / 4) }

// ---- trains ----

fn terms_out(p: &Protos, l: &[Term]) -> Value {
    json!(l.iter().map(|t| {
        let mut v = json!({ "compare_type": if t.or { "or" } else { "and" } });
        let (n, more): (&str, Vec<(&str, Value)>) = match &t.what {
            What::Time(n) => ("time", vec![("ticks", json!(*n as u64 * 60))]), What::Idle(n) => ("inactivity", vec![("ticks", json!(*n as u64 * 60))]),
            What::Full => ("full", vec![]), What::Empty => ("empty", vec![]), What::Cargo => ("not_empty", vec![]),
            What::Items(c) => ("item_count", vec![("condition", cond_out(p, c))]), What::Fluid(c) => ("fluid_count", vec![("condition", cond_out(p, c))]), What::Circuit(c) => ("circuit", vec![("condition", cond_out(p, c))]),
            What::AnyFuel(c) => ("fuel_item_count_any", vec![("condition", cond_out(p, c))]), What::AllFuel(c) => ("fuel_item_count_all", vec![("condition", cond_out(p, c))]),
            What::FullFuel => ("fuel_full", vec![]), What::Rider => ("passenger_present", vec![]), What::NoRider => ("passenger_not_present", vec![]), What::Stuck => ("destination_full_or_no_path", vec![]),
            What::StopFull(n) => ("specific_destination_full", vec![("station", json!(retext(p, n, true)))]), What::StopFree(n) => ("specific_destination_not_full", vec![("station", json!(retext(p, n, true)))]),
            What::At(n) => ("at_station", vec![("station", json!(retext(p, n, true)))]), What::NotAt(n) => ("not_at_station", vec![("station", json!(retext(p, n, true)))]),
        };
        v["type"] = json!(n); put(&mut v, more); v
    }).collect::<Vec<_>>())
}
fn terms_in(p: &Protos, v: &Value, lost: &mut Lost) -> Vec<Term> {
    v.as_array().into_iter().flatten().take(100).filter_map(|t| {
        let secs = || (t["ticks"].as_u64().unwrap_or(0).min(u32::MAX as u64) as u32).div_ceil(60);
        let mut cond = || cond_in(p, &t["condition"], lost);
        let at = || text_in(p, &t["station"], 200);
        let what = match t["type"].as_str()? {
            "time" => What::Time(secs()), "inactivity" => What::Idle(secs()), "full" => What::Full, "empty" => What::Empty, "not_empty" => What::Cargo,
            "item_count" => What::Items(cond()), "fluid_count" => What::Fluid(cond()), "circuit" => What::Circuit(cond()), "fuel_item_count_any" => What::AnyFuel(cond()), "fuel_item_count_all" => What::AllFuel(cond()),
            "fuel_full" => What::FullFuel, "passenger_present" => What::Rider, "passenger_not_present" => What::NoRider, "destination_full_or_no_path" => What::Stuck,
            "specific_destination_full" => What::StopFull(at()), "specific_destination_not_full" => What::StopFree(at()), "at_station" => What::At(at()), "not_at_station" => What::NotAt(at()),
            n => { lose(lost, format!("the condition \"{}\" of a schedule", n.replace('_', " "))); return None; }
        };
        Some(Term { or: t["compare_type"].as_str() == Some("or"), what })
    }).collect()
}
/// Stops by name; places on the track mean nothing anywhere else.
fn orders_out(p: &Protos, l: &[Order]) -> Value { json!(l.iter().filter_map(|o| if let Place::Named(n) = &o.to { Some(json!({ "station": retext(p, n, true), "wait_conditions": terms_out(p, &o.waits) })) } else { None }).collect::<Vec<_>>()) }
fn orders_in(p: &Protos, v: &Value, lost: &mut Lost) -> Vec<Order> { v.as_array().into_iter().flatten().filter(|o| o["temporary"].as_bool() != Some(true) && o["created_by_interrupt"].as_bool() != Some(true)).take(200).filter_map(|o| { o["station"].as_str()?; Some(Order { to: Place::Named(text_in(p, &o["station"], 200)), waits: terms_in(p, &o["wait_conditions"], lost) }) }).collect() }
pub fn schedule_out(p: &Protos, plan: &Plan, group: &Option<String>, all: &BTreeMap<String, Interrupt>) -> Value {
    let mut v = json!({ "records": orders_out(p, &plan.orders) });
    if let Some(g) = group { v["group"] = json!(g); }
    let l: Vec<Value> = plan.interrupts.iter().map(|n| { let i = all.get(n).cloned().unwrap_or_default(); json!({ "name": n, "conditions": terms_out(p, &i.when), "targets": orders_out(p, &i.orders), "inside_interrupt": i.inside }) }).collect();
    if !l.is_empty() { v["interrupts"] = json!(l); }
    v
}
pub fn schedule_in(p: &Protos, v: &Value, all: &mut BTreeMap<String, Interrupt>, lost: &mut Lost) -> (Plan, Option<String>) {
    let mut plan = Plan { orders: orders_in(p, &v["records"], lost), interrupts: vec![] };
    for i in v["interrupts"].as_array().into_iter().flatten().take(100) {
        let Some(n) = i["name"].as_str().map(|n| n.chars().take(60).collect::<String>()) else { continue };
        all.insert(n.clone(), Interrupt { when: terms_in(p, &i["conditions"], lost), orders: orders_in(p, &i["targets"], lost), inside: i["inside_interrupt"].as_bool() == Some(true) });
        if !plan.interrupts.contains(&n) { plan.interrupts.push(n); }
    }
    (plan, v["group"].as_str().filter(|g| !g.is_empty()).map(|g| g.chars().take(60).collect()))
}
/// A car of a train without its schedule, which stands with the blueprint.
pub fn coach_out(p: &Protos, c: &CoachPlan, k: usize) -> Value {
    let name = |i: Id| p.items[i as usize].id.clone();
    let mut v = json!({ "entity_number": k, "name": name(c.set.item), "position": { "x": c.x as f64 / T as f64, "y": c.y as f64 / T as f64 }, "orientation": ((c.way + 16) % 64) as f64 / 64.0 });
    if let Some(x) = c.set.color { v["color"] = color_out(x); }
    v["copy_color_from_train_stop"] = json!(!c.set.painted);
    let l: Vec<Value> = c.set.sieve.iter().enumerate().filter_map(|(k, i)| Some(filter(p, k, (*i)?))).collect();
    if !l.is_empty() || c.set.limit.is_some() { let mut m = json!({}); if !l.is_empty() { m["filters"] = json!(l); } if let Some(n) = c.set.limit { m["bar"] = json!(n); } v["inventory"] = m; }
    if c.set.held { v["artillery_auto_targeting"] = json!(false); }
    // The fuel stands stack by stack.
    let mut at = 0;
    let fuel: Vec<Value> = c.fuel.iter().map(|(i, n)| { let mut left = *n; let mut l = vec![]; while left > 0 { let k = left.min(p.stack(*i).max(1)); l.push(json!({ "inventory": 1, "stack": at, "count": k })); at += 1; left -= k; } json!({ "id": { "name": name(*i) }, "items": { "in_inventory": l } }) }).collect();
    if !fuel.is_empty() { v["items"] = json!(fuel); }
    v
}
pub fn coach_in(p: &Protos, item: Id, v: &Value, lost: &mut Lost) -> CoachPlan {
    let kind = crate::trains::car_kind(p, item);
    let mut set = CarSet { item, color: color_in(&v["color"]), ..CarSet::default() };
    set.painted = !v["copy_color_from_train_stop"].as_bool().unwrap_or(set.color.is_none());
    let b = &v["inventory"];
    let l = filters_in(p, &b["filters"], lost);
    if let Some(n) = l.iter().map(|f| f.0 + 1).max() { set.sieve = vec![None; n.min(200)]; for (k, i) in l { if let Some(x) = set.sieve.get_mut(k) { *x = Some(i); } } }
    // A cargo wagon has as many as it has slots.
    set.sieve.resize(if kind == Some(crate::trains::CarKind::Cargo) { p.items[item as usize].vehicle.as_ref().map_or(0, |v| v.slots) } else { 0 }, None);
    set.limit = b["bar"].as_u64().map(|n| n.min(1000) as u16);
    set.held = kind == Some(crate::trains::CarKind::Gun) && v["artillery_auto_targeting"].as_bool() == Some(false);
    let mut fuel: Vec<(Id, u32)> = vec![];
    for x in v["items"].as_array().into_iter().flatten() {
        let Some(n) = x["id"]["name"].as_str() else { continue };
        let k: u64 = x["items"]["in_inventory"].as_array().into_iter().flatten().map(|s| s["count"].as_u64().unwrap_or(1).min(1000)).sum();
        match p.find_item(n) { Some(i) if kind == Some(crate::trains::CarKind::Loco) && p.items[i as usize].fuel_j > 0 => fuel.push((i, k.min(100_000) as u32)), _ => lose(lost, format!("{n} in a train")) }
    }
    if v["grid"].as_array().map_or(false, |g| !g.is_empty()) { lose(lost, "equipment of a train"); }
    CoachPlan { set, fuel, ..CoachPlan::default() }
}

// ---- modules and what else is put in ----

/// The number of the inventory that holds a building's modules.
pub fn module_inventory(k: Kind) -> u64 { match k { Kind::Beacon => 1, Kind::Drill | Kind::Pumpjack => 2, Kind::Lab => 3, _ => 4 } }
/// The modules a building is to be given, and nothing else that a string would have put into it.
pub fn modules_in(p: &Protos, e: Id, v: &Value, lost: &mut Lost) -> Vec<Id> {
    let mut at: Vec<(u64, Id)> = vec![];
    let mut one = |n: &str, places: Vec<u64>, lost: &mut Lost| match p.find_item(n) { Some(i) if p.items[i as usize].module.is_some() => at.extend(places.into_iter().map(|k| (k, i))), Some(_) => lose(lost, format!("{n} to be put into a building")), None => lose(lost, n) };
    match v {
        Value::Array(l) => for x in l { if let Some(n) = x["id"]["name"].as_str() { quality(&x["id"], lost); one(n, x["items"]["in_inventory"].as_array().into_iter().flatten().enumerate().map(|(k, s)| s["stack"].as_u64().unwrap_or(k as u64)).collect(), lost); } },
        Value::Object(m) => for (n, k) in m { one(n, vec![99; k.as_u64().unwrap_or(0).min(8) as usize], lost); },
        _ => {}
    }
    at.sort_by_key(|x| x.0);
    let mut l: Vec<Id> = at.into_iter().map(|x| x.1).collect();
    l.truncate(p.ents[e as usize].modules);
    l
}

/// Which cars of a plan hang together: for each the one ahead of it and the one behind, by their numbers in the list. Told so, only those of one train.
pub fn couplings(l: &[CoachPlan], told: bool) -> Vec<[Option<usize>; 2]> {
    l.iter().enumerate().map(|(k, c)| {
        let (dx, dy) = c.dir();
        // Cars stand seven tiles apart, a little less round a bend.
        let mut near = [None; 2];
        let mut best = [i64::MAX; 2];
        for (n, o) in l.iter().enumerate() { if n != k && (!told || o.train == c.train) {
            let (x, y) = ((o.x - c.x) as i64, (o.y - c.y) as i64);
            let (far, side) = (x * x + y * y, ((x * dx + y * dy) < 0) as usize);
            let t = T as i64;
            if far >= 25 * t * t && far * 4 <= 225 * t * t && far < best[side] { (best[side], near[side]) = (far, Some(n)); }
        } }
        near
    }).collect()
}
