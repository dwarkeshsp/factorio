//! A hand on the mouse and keyboard, shared by tests.
#![allow(dead_code)]
use millwright::{plans::Ghost, session::*, sim::*, ui::*, world::*, proto::Id};

/// An empty flat field with everything researched and a full inventory.
pub fn field() -> Session {
    let mut s = Session::new(include_str!("../../data/base.json"), 1).unwrap();
    let g = &mut s.g;
    let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version;
    g.s.world.ents = vec![None]; g.s.world.free.clear(); g.s.world.built.clear(); g.s.world.grid = vec![0; n]; g.s.world.water = vec![false; n]; g.s.world.ore = vec![Ore::default(); n]; g.s.world.version = v + 1;
    g.s.combat.nests.clear(); g.s.combat.worms.clear(); g.s.combat.units.clear();
    for c in &mut g.s.world.charted { *c = true; }
    for t in 0..g.p.techs.len() { if g.p.techs[t].grow.is_none() { g.finish_tech(t); } }
    g.s.robots.speed_pct = 0; g.s.robots.cargo = 0;
    g.s.player.inv.resize(200, Stack::default());
    for (i, n) in [("transport-belt", 200), ("underground-belt", 10), ("inserter", 50), ("assembling-machine-1", 20), ("assembling-machine-2", 5), ("iron-chest", 20), ("small-electric-pole", 50), ("iron-plate", 300), ("coal", 100), ("stone-furnace", 10), ("copper-plate", 100), ("concrete", 200), ("landfill", 50)] { give(g, i, n); }
    s
}
pub fn give(g: &mut Game, item: &str, n: u32) { let p = g.p.clone(); g.s.player.add(&p, p.item(item), n); }
pub fn key(s: &mut Session, k: &str) {
    let mut parts: Vec<&str> = k.split('+').collect();
    let last = parts.pop().unwrap();
    for m in &parts { s.event(&Event::KeyDown { key: m.to_string() }); }
    s.event(&Event::KeyDown { key: last.into() }); s.run(2); s.event(&Event::KeyUp { key: last.into() });
    for m in &parts { s.event(&Event::KeyUp { key: m.to_string() }); }
}
pub fn word(s: &mut Session, t: &str) { for k in t.chars() { key(s, &if k == ' ' { "space".to_string() } else { k.to_string() }); } }
/// The middle of a tile, counted from the character's, on the screen.
pub fn px(s: &Session, x: i32, y: i32) -> (i32, i32) { let (tx, ty) = s.g.s.player.tile(); s.ui.to_screen(&s.g, (tx + x) * T + T / 2, (ty + y) * T + T / 2) }
pub fn drag(s: &mut Session, mods: &[&str], b: &str, path: &[(i32, i32)]) {
    let at: Vec<_> = path.iter().map(|q| px(s, q.0, q.1)).collect();
    s.event(&Event::Move { x: at[0].0, y: at[0].1, ticks: 2 });
    for m in mods { s.event(&Event::KeyDown { key: m.to_string() }); }
    s.event(&Event::Down { button: b.into() }); s.run(1);
    for q in &at[1..] { s.event(&Event::Move { x: q.0, y: q.1, ticks: 6 }); }
    s.run(1); s.event(&Event::Up { button: b.into() }); s.run(1);
    for m in mods { s.event(&Event::KeyUp { key: m.to_string() }); }
}
pub fn click(s: &mut Session, mods: &[&str], b: &str, x: i32, y: i32) { drag(s, mods, b, &[(x, y)]) }
/// Click a part of the interface. It has to be where the mouse really hits it.
pub fn press_with(s: &mut Session, mods: &[&str], b: &str, f: impl Fn(Act) -> bool) {
    let sc = s.ui.scene(&s.g);
    let r = sc.iter().filter_map(|e| e.target()).find(|(_, a)| f(*a)).unwrap_or_else(|| panic!("not on the screen")).0;
    let at = (r.x + r.w / 2, r.y + r.h / 2);
    assert!(s.ui.hit(&sc, at).map_or(false, |a| f(a)), "covered by {:?}", s.ui.hit(&sc, at));
    s.event(&Event::Move { x: at.0, y: at.1, ticks: 1 });
    for m in mods { s.event(&Event::KeyDown { key: m.to_string() }); }
    s.event(&Event::Down { button: b.into() }); s.run(1); s.event(&Event::Up { button: b.into() }); s.run(1);
    for m in mods { s.event(&Event::KeyUp { key: m.to_string() }); }
}
pub fn press(s: &mut Session, f: impl Fn(Act) -> bool, right: bool) { press_with(s, &[], if right { "right" } else { "left" }, f) }
/// Find an item in the item selection window by its name, and choose it.
pub fn choose(s: &mut Session, i: Id) { let n = s.g.p.items[i as usize].name.to_lowercase(); key(s, "ctrl+f"); word(s, &n); press(s, |a| a == Act::Choose(i), false); }
pub fn hold(s: &mut Session, item: &str) { let i = s.g.p.item(item); s.g.grab(i); }
pub fn put(s: &mut Session, id: &str, x: i32, y: i32, dir: u8) -> u32 { let p = s.g.p.clone(); let (tx, ty) = s.g.s.player.tile(); let e = s.g.s.world.place_raw(&p, p.ent(id), tx + x, ty + y, dir); s.g.refresh(); e }
pub fn power(s: &mut Session, port: u32) { s.g.s.world.get_mut(port).unwrap().energy = 100_000_000; }
pub fn held(s: &Session, e: u32, i: Id) -> u32 { s.g.s.world.get(e).unwrap().slots.iter().filter(|k| k.n > 0 && k.item == i).map(|k| k.n).sum() }
pub fn at(s: &Session, x: i32, y: i32) -> Option<&Ent> { let (tx, ty) = s.g.s.player.tile(); s.g.s.world.at(tx + x, ty + y) }
pub fn name(s: &Session, x: i32, y: i32) -> String { at(s, x, y).map_or(String::new(), |e| s.g.p.ents[e.p as usize].id.clone()) }
pub fn ghost(s: &Session, x: i32, y: i32) -> Option<Ghost> { let (tx, ty) = s.g.s.player.tile(); s.g.s.player.plans.ghost_at(tx + x, ty + y).map(|g| g.1.clone()) }
/// Write what is on the screen to a file, when asked to by the environment.
pub fn show(s: &mut Session, name: &str) { if let Ok(d) = std::env::var("FRAMES") { let px = s.frame().to_vec(); std::fs::write(format!("{d}/{name}.rgba"), px).unwrap(); } }
