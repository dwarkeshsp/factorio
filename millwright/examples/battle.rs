//! Pictures of fighting, for looking at: each scene is written as raw RGB(A) to DIR/N.raw.
//!     cargo run --release --example battle -- DIR
use millwright::{combat::*, creatures::*, session::*, sim::Game, world::*};
fn put(g: &mut Game, e: &str, x: i32, y: i32, d: u8) -> u32 { let p = g.p.clone(); let (w, h) = World::dims(&p, p.ent(e), d); for (a, b) in (0..w).flat_map(|a| (0..h).map(move |b| (a, b))) { let o = g.s.world.id_at(x + a, y + b); if o != 0 { g.s.world.remove(o); } } g.s.world.place_raw(&p, p.ent(e), x, y, d) }
fn raid(g: &mut Game, id: &str, n: i32, x: i32, y: i32, at: u32) { let k = g.p.combat.units.iter().position(|u| u.id == id).unwrap() as u8; for i in 0..n { g.hatch(k, x + i % 5 * 2, y + i / 5 * 2, 0); let u = g.s.combat.units.last_mut().unwrap(); if at > 0 { u.mode = Mode::Hunt; u.target = Target::Ent(at); } } }
fn shot(s: &mut Session, dir: &str, n: &str) { std::fs::write(format!("{dir}/{n}.raw"), s.frame()).unwrap(); }
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let mut s = Session::new(include_str!("../data/base.json"), 3).unwrap();
    s.event(&Event::Wait { ticks: 30 });
    shot(&mut s, &dir, "start");
    let (cx, cy) = s.g.s.world.start;
    let (g, mag) = (&mut s.g, 0); let _ = mag;
    let m = g.p.item("firearm-magazine");
    let mut t = 0;
    for y in -3..=3 { put(g, "stone-wall", cx + 6, cy + y * 1, 0); }
    for y in [-3, 0, 2] { t = put(g, "gun-turret", cx + 3, cy + y, 0); g.insert(t, m, 10, true); }
    let f = put(g, "stone-furnace", cx - 2, cy - 4, 0); g.s.world.hurt.insert(f, 90_000);
    g.s.combat.reached_at = Some(0);
    raid(g, "small-biter", 6, cx + 13, cy - 3, t); raid(g, "medium-biter", 5, cx + 15, cy + 1, t); raid(g, "small-spitter", 4, cx + 14, cy + 4, t);
    s.event(&Event::Wait { ticks: 110 });
    shot(&mut s, &dir, "fight");
    s.event(&Event::Wait { ticks: 240 });
    shot(&mut s, &dir, "after");
    let g = &mut s.g; g.s.combat.units.clear();
    for (i, k) in ["small-biter", "medium-biter", "big-biter", "behemoth-biter", "small-spitter", "medium-spitter", "big-spitter", "behemoth-spitter"].iter().enumerate() { raid(g, k, 1, cx - 8 + i as i32 % 4 * 4, cy - 6 + i as i32 / 4 * 3, 0); g.s.combat.units.last_mut().unwrap().face = i as u8; }
    for (i, k) in ["small-worm", "medium-worm", "big-worm", "behemoth-worm"].iter().enumerate() { let w = put(g, k, cx - 9 + i as i32 * 5, cy + 5, 0); g.s.world.get_mut(w).unwrap().status = Status::Working; g.s.combat.worms.push(w); g.s.world.get_mut(w).unwrap().phase = i as i32 * 2; }
    for (i, k) in ["biter-spawner", "spitter-spawner"].iter().enumerate() { let n = put(g, k, cx - 14 + i as i32 * 21, cy - 2, 0); g.s.world.get_mut(n).unwrap().status = Status::Working; g.s.combat.nests.push(n); }
    shot(&mut s, &dir, "zoo");
    s.event(&Event::Wait { ticks: 100 });
    shot(&mut s, &dir, "zoo2");
    s.g.hurt_player(Harm::Physical, 999_000);
    s.event(&Event::Wait { ticks: 200 });
    shot(&mut s, &dir, "dead");
    // Where the nearest nests are, from the map.
    let g = &mut s.g; g.s.player.down = None; g.s.player.harm = 0; for k in 0..g.s.world.charted.len() { g.s.world.charted[k] = true; } for (i, a) in g.s.combat.areas.iter_mut().enumerate() { let (x, y) = (i as i32 % CHUNKS - cx / 32, i as i32 / CHUNKS - cy / 32); a.smog = (400 - 60 * (x * x + y * y) as i64).max(0) * UNIT; }
    s.event(&Event::KeyDown { key: "m".into() }); s.event(&Event::Wait { ticks: 5 });
    shot(&mut s, &dir, "map");
}
