//! Test worlds beyond an empty map: factories that are already standing, and shifts that arrive while the game runs.
//! Both come from a JSON plan given at the start. The plan is saved with the game, so a saved or replayed game
//! meets the same shifts at the same ticks.
use crate::gfx::{a, rgb, Canvas};
use crate::proto::*;
use crate::session::Session;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// One step in preparing the world before play begins.
#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
enum Step {
    /// Remove everything in a rectangle: water, ore, trees and buildings.
    Clear { x: i32, y: i32, w: i32, h: i32 },
    Water { x: i32, y: i32, w: i32, h: i32 },
    Ore { item: String, x: i32, y: i32, w: i32, h: i32, n: u32 },
    Place { id: String, x: i32, y: i32, #[serde(default)] dir: u8, #[serde(default)] recipe: Option<String>, #[serde(default)] fill: BTreeMap<String, u32>, #[serde(default)] exit: bool },
    /// Finish technologies; an empty list means all of them.
    Research { ids: Vec<String> },
    /// Put these in the research queue, in this order, however many they are; those that must wait for something to be made are left out.
    Queue { ids: Vec<String> },
    Select { tech: String },
    /// Replace what the character carries.
    Carry { items: BTreeMap<String, u32> },
    Stand { x: i32, y: i32 },
    /// Put the land around a tile on the map.
    Chart { x: i32, y: i32 },
    /// What lies in the dead body at this tile goes into steel chests beside it, and the body is gone: nobody who takes over should have to look for one.
    Unpack { x: i32, y: i32 },
    /// Let the factory run.
    Run { ticks: u32 },
    /// Forget what was made so far, so that scores count only what happens in play.
    ResetStats,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "snake_case")]
pub enum When { Tick(u64), MachineMade { item: String, n: u64 }, Tech(String) }

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    /// Change the rules: {"recipes": {"copper-cable": {"products": {"copper-cable": 3}}}}. Each entry replaces those fields of the object with that id.
    Rules { patch: Value },
    /// The most heavily mined field of this ore is nearly spent: every tile under a drill keeps `leave` pieces.
    Exhaust { item: String, leave: u32 },
    /// One working inserter, chosen by the seed, now faces the other way.
    Turn,
    /// One belt tile with items on it, chosen by the seed, is gone.
    Gap,
    /// The power pole that the coal drills hang on is gone. With them the boilers go out, and with the boilers everything.
    Unplug,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Shift {
    pub name: String, pub when: When,
    /// Ticks to wait once `when` has come true.
    #[serde(default)] pub after: u64,
    pub change: Change,
    /// Shown on the screen when it happens. Without it the player is told nothing.
    #[serde(default)] pub say: Option<String>,
    #[serde(default)] pub due: Option<u64>, #[serde(default)] pub done: Option<u64>,
    /// When the player first touched mouse or keyboard after it. A player who only waits has not had the chance to read.
    #[serde(default)] pub seen: Option<u64>,
    /// What was touched, for the harness.
    #[serde(default)] pub touched: Option<Value>,
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Plan { setup: Vec<Step>, shifts: Vec<Shift>, enemies: bool,
    /// The saved game that is taken over, for whoever starts the game: the file holds it, not the plan.
    #[allow(dead_code)] from: Option<String> }

/// How long a notice stays on the screen, from the player's first input after it.
const NOTICE: u64 = 3 * 3600;
const EVERY: u64 = 30;

fn id_of(g: &Game, s: &str) -> Result<Id, String> { g.p.find_item(s).ok_or(format!("no item {s}")) }

pub fn begin(s: &mut Session, text: &str) -> Result<(), String> { lay_out(s, text, false) }
/// A plan for a game that somebody else played up to now. What was made in it so far does not count, and nobody begins it dead.
pub fn take_over(s: &mut Session, text: &str) -> Result<(), String> { forget(&mut s.g); lay_out(s, text, true)?; if s.g.s.player.down.is_some() { s.g.rise(); s.g.messages.clear(); } Ok(()) }

fn lay_out(s: &mut Session, text: &str, lived_in: bool) -> Result<(), String> {
    let plan: Plan = serde_json::from_str(text).map_err(|e| format!("plan: {e}"))?;
    // Nothing attacks while the past is played out, nor afterwards unless the plan asks for it.
    s.g.s.combat.calm = true;
    // Where nothing will ever attack there are no nests either: a player who sees one plans around it.
    if !plan.enemies { crate::combat::no_nests(&mut s.g.s.world, &s.g.p); let corpses = std::mem::take(&mut s.g.s.combat.corpses); let fresh = crate::combat::Combat::new(&s.g.p, &s.g.s.world); s.g.s.combat = crate::combat::Combat { calm: true, corpses, ..fresh }; s.g.s.world.version += 1; }
    for step in plan.setup { prepare(s, step)?; }
    s.g.s.combat.calm = !plan.enemies;
    if plan.enemies && !lived_in { crate::combat::make_room(&mut s.g.s.world, &s.g.p); s.g.s.world.version += 1; }
    // A shift that names something the rules lack would otherwise wait silently for ever.
    for x in &plan.shifts {
        match &x.when { When::MachineMade { item, .. } => { id_of(&s.g, item)?; } When::Tech(t) => { tech(&s.g, t)?; } When::Tick(_) => {} }
        match &x.change { Change::Exhaust { item, .. } => { id_of(&s.g, item)?; } Change::Rules { patch } => { patched(&s.rules, patch)?; } _ => {} }
    }
    s.shifts = plan.shifts;
    Ok(())
}
fn forget(g: &mut Game) {
    let n = g.p.items.len();
    g.s.stats = crate::sim::Stats { machine_made: vec![0; n], machine_used: vec![0; n], hand_made: vec![0; n], hand_mined: vec![0; n], science_used: vec![0; n], ..Default::default() };
    let c = &mut g.s.combat;
    c.kills.clear(); c.lost.clear(); c.felled.clear(); c.smoked.clear(); c.soaked.clear(); c.deaths = 0; c.attacks = 0; c.made_total = 0;
    g.messages.clear(); g.news.clear(); g.gains.clear();
}
fn tech(g: &Game, id: &str) -> Result<usize, String> { g.p.techs.iter().position(|t| t.id == id).ok_or(format!("no technology {id}")) }

fn prepare(s: &mut Session, step: Step) -> Result<(), String> {
    let g = &mut s.g;
    let p = g.p.clone();
    let tiles = |x: i32, y: i32, w: i32, h: i32| (y..y + h).flat_map(move |b| (x..x + w).map(move |a| (a, b))).filter_map(|(a, b)| World::ix(a, b).map(|i| (i, a, b)));
    match step {
        Step::Clear { x, y, w, h } => for (i, a, b) in tiles(x, y, w, h) {
            g.s.world.water[i] = false; g.s.world.ore[i] = Ore::default();
            let e = g.s.world.id_at(a, b); if e != 0 { g.s.world.remove(e); }
        },
        Step::Water { x, y, w, h } => for (i, ..) in tiles(x, y, w, h) { g.s.world.water[i] = true; },
        Step::Ore { item, x, y, w, h, n } => { let item = id_of(g, &item)?; for (i, ..) in tiles(x, y, w, h) { g.s.world.ore[i] = Ore { item, n }; } }
        Step::Place { id, x, y, dir, recipe, fill, exit } => {
            let e = p.ents.iter().position(|e| e.id == id).ok_or(format!("no entity {id}"))? as Id;
            if let Some(why) = g.s.world.blocked(&p, e, x, y, dir) { return Err(format!("{id} at ({x}, {y}): {why}")); }
            let n = g.s.world.place_raw(&p, e, x, y, dir);
            g.s.world.get_mut(n).unwrap().entrance = !exit;
            if p.ents[e as usize].kind == Kind::Pole { g.s.world.wire_up(&p, n); }
            if let Some(r) = recipe {
                let k = p.recipes.iter().position(|x| x.id == r).filter(|k| p.makes(e, *k)).ok_or(format!("{id} cannot make {r}"))?;
                g.set_recipe(n, Some(k));
            }
            for (k, c) in fill { let item = id_of(g, &k)?; if g.insert(n, item, c, true) < c { return Err(format!("{c} {k} do not fit in {id} at ({x}, {y})")); } }
        }
        Step::Research { ids } => {
            let list = if ids.is_empty() { (0..p.techs.len()).collect() } else { ids.iter().map(|t| tech(g, t)).collect::<Result<Vec<_>, _>>()? };
            for t in list { if !g.s.research.done[t] { g.finish_tech(t); } }
        }
        Step::Queue { ids } => for id in ids { let t = tech(g, &id)?; let q = &g.s.player.plans.queue; let ready = p.techs[t].prereqs.iter().all(|k| g.s.research.done[*k] || q.contains(k)); if ready && !g.s.research.done[t] && p.techs[t].trigger.is_none() { g.s.player.plans.queue.push(t); } },
        Step::Select { tech: t } => { let t = tech(g, &t)?; if !g.can_research(t) { return Err(format!("{} cannot be researched yet", p.techs[t].id)); } g.s.research.current = Some(t); }
        Step::Carry { items } => {
            for s in g.s.player.inv.iter_mut() { *s = Stack::default(); }
            for (k, n) in items { let i = id_of(g, &k)?; if g.s.player.add(&p, i, n) < n { return Err(format!("{n} {k} cannot be carried")); } }
        }
        Step::Stand { x, y } => { g.s.player.x = x * T + T / 2; g.s.player.y = y * T + T / 2; g.s.world.start = (x, y); g.s.world.chart(x, y); }
        Step::Chart { x, y } => g.s.world.chart(x, y),
        Step::Unpack { x, y } => {
            let k = g.s.combat.corpses.iter().position(|c| (c.x / T - x).abs() < 2 && (c.y / T - y).abs() < 2).ok_or(format!("no body at ({x}, {y})"))?;
            let mut items = g.s.combat.corpses.remove(k).items;
            items.retain(|s| s.n > 0);
            items.sort_by_key(|s| s.item);
            let chest = p.ents.iter().position(|e| e.id == "steel-chest").ok_or("no steel chest")? as Id;
            let mut spots: Vec<(i32, i32)> = (-8..=8).flat_map(|b| (-8..=8).map(move |a| (x + a, y + b))).collect();
            spots.sort_by_key(|(a, b)| ((a - x).pow(2) + (b - y).pow(2), *b, *a));
            for (a, b) in spots {
                if items.is_empty() { break; }
                if g.s.world.blocked(&p, chest, a, b, 0).is_some() || g.s.player.plans.ghost_at(a, b).is_some() { continue; }
                let n = g.s.world.place_raw(&p, chest, a, b, 0);
                for s in items.iter_mut() { s.n -= g.insert(n, s.item, s.n, true); }
                items.retain(|s| s.n > 0);
            }
            if !items.is_empty() { return Err(format!("no room for chests around ({x}, {y})")); }
        }
        Step::Run { ticks } => for _ in 0..ticks { g.tick(); },
        Step::ResetStats => { forget(g); g.s.world.tick = 0; }
    }
    Ok(())
}

/// The rules with a patch laid over them. Lists of objects are matched by their `id`.
pub fn patched(rules: &str, patch: &Value) -> Result<String, String> {
    let mut v: Value = serde_json::from_str(rules).map_err(|e| e.to_string())?;
    for (list, changes) in patch.as_object().ok_or("a patch is an object")? {
        let target = v.get_mut(list).ok_or(format!("the rules have no {list}"))?;
        for (id, fields) in changes.as_object().ok_or("a patch names objects by id")? {
            let x = if target.is_array() { target.as_array_mut().unwrap().iter_mut().find(|x| x["id"] == id.as_str()) } else { target.get_mut(id) }.ok_or(format!("no {id} in {list}"))?;
            for (k, f) in fields.as_object().ok_or("changes are fields and values")? { x[k] = f.clone(); }
        }
    }
    let text = v.to_string();
    Protos::parse(&text)?;
    Ok(text)
}

/// Swap the rules under a running game. Machines keep what the changed recipe still uses; the rest, and any craft under way, is scrapped.
fn swap_rules(s: &mut Session, patch: &Value) -> Result<(), String> {
    let text = patched(&s.rules, patch)?;
    let new = Protos::parse(&text)?;
    let old = s.g.p.clone();
    let same = |a: &Recipe, b: &Recipe| a.solid == b.solid && a.made == b.made && a.fluid_in == b.fluid_in && a.fluid_out == b.fluid_out;
    let hit: Vec<(u32, usize)> = s.g.s.world.iter().filter(|e| old.ents[e.p as usize].kind == Kind::Assembler).filter_map(|e| e.recipe.map(|r| (e.id, r as usize))).filter(|(_, r)| !same(&old.recipes[*r], &new.recipes[*r])).collect();
    let mut had = vec![];
    for (id, r) in &hit { let e = s.g.s.world.get(*id).unwrap(); had.push((*id, *r, e.slots.clone(), e.out.clone())); s.g.set_recipe(*id, None); }
    s.g.p = std::rc::Rc::new(new);
    s.g.s.world.version += 1;
    let p = s.g.p.clone();
    for (id, r, slots, out) in had {
        s.g.set_recipe(id, Some(r));
        let e = s.g.s.world.get_mut(id).unwrap();
        for (new, old, list) in [(&mut e.slots, &slots, &p.recipes[r].solid), (&mut e.out, &out, &p.recipes[r].made)] {
            for (i, (it, _)) in list.iter().enumerate() { if let Some(x) = old.iter().find(|x| x.n > 0 && x.item == *it) { new[i] = *x; } }
        }
    }
    s.g.s.world.version += 1;
    s.g.refresh();
    s.rules = text;
    Ok(())
}

/// Called after every tick of play.
pub fn step(s: &mut Session) {
    let now = s.now();
    if now % EVERY != 0 || s.shifts.iter().all(|x| x.done.is_some()) { return; }
    for k in 0..s.shifts.len() {
        if s.shifts[k].done.is_some() { continue; }
        let g = &s.g;
        if s.shifts[k].due.is_none() {
            let met = match &s.shifts[k].when {
                When::Tick(t) => now >= *t,
                When::MachineMade { item, n } => g.p.find_item(item).map_or(false, |i| g.s.stats.machine_made[i as usize] >= *n),
                When::Tech(t) => tech(g, t).map_or(false, |t| g.s.research.done[t]),
            };
            if met { s.shifts[k].due = Some(now + s.shifts[k].after); }
        }
        if s.shifts[k].due.map_or(true, |d| now < d) { continue; }
        let salt = k as i32;
        // A change with nothing to act on yet, such as a fault in a factory with no inserters, waits until there is.
        if let Some(touched) = apply(s, &s.shifts[k].change.clone(), salt) { let x = &mut s.shifts[k]; x.done = Some(now); x.touched = Some(touched); }
    }
}

fn apply(s: &mut Session, c: &Change, salt: i32) -> Option<Value> {
    if let Change::Rules { patch } = c { swap_rules(s, patch).ok()?; return Some(patch.clone()); }
    let g = &mut s.g;
    let p = g.p.clone();
    let kind = |e: &Ent| p.ents[e.p as usize].kind;
    let pick = |mut v: Vec<u32>| -> Option<u32> { v.sort(); if v.is_empty() { None } else { Some(v[hash(g.s.world.seed ^ 991, salt, 0) as usize % v.len()]) } };
    let far = |e: &Ent| g.dist_ent(e) > 40 * T;
    match c {
        Change::Rules { .. } => unreachable!(),
        Change::Exhaust { item, leave } => {
            let item = p.find_item(item)?;
            let mut hit = vec![];
            let mut drills = 0;
            for e in g.s.world.iter().filter(|e| kind(e) == Kind::Drill) {
                let (x, y, n) = g.drill_area(e.p, e.x, e.y);
                let under: Vec<usize> = (0..n * n).filter_map(|k| World::ix(x + k % n, y + k / n)).filter(|i| g.s.world.ore[*i].n > 0 && g.s.world.ore[*i].item == item).collect();
                if !under.is_empty() { drills += 1; hit.extend(under); }
            }
            if drills == 0 { return None; }
            for i in hit { let o = &mut g.s.world.ore[i]; o.n = o.n.min(*leave); }
            Some(serde_json::json!({ "drills": drills }))
        }
        // Faults land where the player is not looking, so that only a look at the factory, or at what it makes, finds them.
        Change::Turn => {
            let id = pick(g.s.world.iter().filter(|e| kind(e) == Kind::Inserter && e.status == Status::Working && far(e)).map(|e| e.id).collect())?;
            let e = g.s.world.get_mut(id)?;
            e.dir = (e.dir + 2) % 4;
            let at = serde_json::json!({ "inserter": id, "x": e.x, "y": e.y });
            g.s.world.version += 1;
            Some(at)
        }
        Change::Gap => {
            let id = pick(g.s.world.iter().filter(|e| kind(e) == Kind::Belt && e.tracks[0].lanes.iter().any(|l| !l.is_empty()) && far(e)).map(|e| e.id).collect())?;
            let e = g.s.world.remove(id)?;
            Some(serde_json::json!({ "belt": id, "x": e.x, "y": e.y }))
        }
        Change::Unplug => {
            let coal = p.find_item("coal")?;
            // Which machines each pole reaches, and of those which dig coal and which make power.
            let mut reach: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
            let (mut digs, mut feeds) = (BTreeSet::new(), BTreeSet::new());
            for e in g.s.world.iter().filter(|e| kind(e) == Kind::Pole) {
                let q = &p.ents[e.p as usize];
                let (x0, y0) = ((e.cx2() - q.supply).div_euclid(2), (e.cy2() - q.supply).div_euclid(2));
                let near: BTreeSet<u32> = (0..q.supply * q.supply).map(|k| g.s.world.id_at(x0 + k % q.supply, y0 + k / q.supply)).filter(|i| *i != 0).collect();
                for m in near.iter().filter_map(|i| g.s.world.get(*i)) { match kind(m) {
                    Kind::Engine | Kind::Turbine => { feeds.insert(e.id); }
                    Kind::Drill => { let (x, y, n) = g.drill_area(m.p, m.x, m.y); if (0..n * n).filter_map(|k| World::ix(x + k % n, y + k / n)).any(|i| g.s.world.ore[i].n > 0 && g.s.world.ore[i].item == coal) { digs.insert(m.id); } }
                    _ => {}
                } }
                reach.insert(e.id, near.into_iter().filter(|i| kind(g.s.world.get(*i).unwrap()) != Kind::Pole).collect());
            }
            // The machines that still have power without a pole.
            let lit = |gone: u32| -> BTreeSet<u32> {
                let mut todo: Vec<u32> = feeds.iter().copied().filter(|i| *i != gone).collect();
                let mut on: BTreeSet<u32> = todo.iter().copied().collect();
                while let Some(i) = todo.pop() { for k in &g.s.world.get(i).unwrap().wires { if *k != gone && on.insert(*k) { todo.push(*k); } } }
                on.iter().flat_map(|i| &reach[i]).copied().collect()
            };
            let all = lit(0);
            // The one that darkens the most coal drills, and of those the one that darkens the least else, so that the mine goes first.
            let cost: Vec<(u32, (usize, std::cmp::Reverse<usize>))> = reach.keys().copied().filter(|i| far(g.s.world.get(*i).unwrap())).map(|i| { let on = lit(i); let dark = || all.iter().filter(|m| !on.contains(m)); (i, (dark().filter(|m| digs.contains(m)).count(), std::cmp::Reverse(dark().count()))) }).collect();
            let worst = cost.iter().map(|x| x.1).max().filter(|w| w.0 > 0)?;
            let id = pick(cost.iter().filter(|x| x.1 == worst).map(|x| x.0).collect())?;
            let e = g.s.world.remove(id)?;
            Some(serde_json::json!({ "pole": id, "x": e.x, "y": e.y, "drills": worst.0, "machines": worst.1.0 }))
        }
    }
}

/// Notices of announced shifts, drawn over the game for some minutes.
pub fn notices(cv: &mut Canvas, shifts: &[Shift], now: u64) {
    let mut y = 12;
    for x in shifts.iter().filter(|x| x.done.is_some() && x.seen.map_or(true, |d| now < d + NOTICE)) {
        let Some(say) = &x.say else { continue };
        let mut lines: Vec<String> = vec![String::new()];
        for w in say.split(' ') {
            let longer = format!("{}{}{}", lines.last().unwrap(), if lines.last().unwrap().is_empty() { "" } else { " " }, w);
            if cv.text_width(&longer, 15, false) > 516 { lines.push(w.to_string()); } else { *lines.last_mut().unwrap() = longer; }
        }
        let h = 40 + lines.len() as i32 * 21;
        cv.rect(358, y, 564, h, rgb(0x12161a)); cv.rect(360, y + 2, 560, h - 4, a(rgb(0x262c33), 245)); cv.rect(360, y + 2, 5, h - 4, rgb(0xffb03a));
        cv.text(380, y + 9, "Notice", 15, true, rgb(0xffb03a));
        for (i, l) in lines.iter().enumerate() { cv.text(380, y + 31 + i as i32 * 21, l, 15, false, rgb(0xf2f4f0)); }
        y += h + 8;
    }
}

/// Every machine's state in one line each, for diagnosis after a game. A player never sees it.
pub fn census(s: &Session) -> Value {
    let (g, p) = (&s.g, &s.g.p);
    let machine = |k: Kind| matches!(k, Kind::Inserter | Kind::Pump | Kind::Boiler | Kind::Engine | Kind::Turbine | Kind::Reactor | Kind::Exchanger | Kind::Drill | Kind::Pumpjack | Kind::Furnace | Kind::Assembler | Kind::Lab | Kind::Silo);
    let rows: Vec<Value> = g.s.world.iter().filter(|e| machine(p.ents[e.p as usize].kind)).map(|e| serde_json::json!([e.id, p.ents[e.p as usize].id, e.x, e.y, format!("{:?}", e.status), e.recipe.map(|r| p.recipes[r as usize].id.clone())])).collect();
    serde_json::json!({ "tick": s.now(), "machines": rows, "messages": g.messages, "power": g.s.power, "at": g.s.player.tile(), "window": format!("{:?}", s.ui.open),
        "carried": g.stock().iter().sum::<i64>() })
}
