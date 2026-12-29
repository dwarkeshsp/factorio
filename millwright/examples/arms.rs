//! Pictures of armor, laser and flamethrower turrets at work: each scene is written as raw RGB(A) to DIR/N.raw.
//!     cargo run --release --example arms -- DIR
use millwright::{creatures::*, session::*, sim::Game, world::*};
fn put(g: &mut Game, e: &str, x: i32, y: i32, d: u8) -> u32 {
    let p = g.p.clone(); let (w, h) = World::dims(&p, p.ent(e), d);
    for b in 0..h { for a in 0..w { let o = g.s.world.id_at(x + a, y + b); if o != 0 { g.s.world.remove(o); } } }
    g.s.world.place_raw(&p, p.ent(e), x, y, d)
}
fn raid(g: &mut Game, id: &str, n: i32, x: i32, y: i32, at: u32) { let k = g.p.combat.units.iter().position(|u| u.id == id).unwrap() as u8; for i in 0..n { g.hatch(k, x + i % 5, y + i / 5, 0); let u = g.s.combat.units.last_mut().unwrap(); u.mode = Mode::Hunt; u.target = Target::Ent(at); } }
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let mut s = Session::new(include_str!("../data/base.json"), 3).unwrap();
    let shot = |s: &mut Session, n: &str| std::fs::write(format!("{dir}/{n}.raw"), s.frame()).unwrap();
    s.event(&Event::Wait { ticks: 30 });
    let (cx, cy) = s.g.s.world.start;
    let g = &mut s.g;
    let p = g.p.clone();
    put(g, "substation", cx - 1, cy - 4, 0);
    for i in 0..4 { let a = put(g, "accumulator", cx - 4 - 2 * i, cy - 4, 0); g.s.world.get_mut(a).unwrap().energy = 5_000_000; }
    for y in -5..=6 { put(g, "stone-wall", cx + 9, cy + y, 0); }
    let mut t = 0;
    for y in [-5, -2, 5] { t = put(g, "laser-turret", cx + 5, cy + y, 0); }
    let f = put(g, "flamethrower-turret", cx + 4, cy, 1);
    let k = put(g, "storage-tank", cx + 1, cy + 4, 0);
    for y in 2..4 { put(g, "pipe", cx + 4, cy + y, 0); } put(g, "pipe", cx + 4, cy + 4, 0); put(g, "pipe", cx + 4, cy + 5, 0); put(g, "pipe", cx + 4, cy + 6, 0);
    g.s.world.get_mut(k).unwrap().fl[0] = (p.item("crude-oil"), 20_000_000); g.s.world.version += 1;
    for (i, d) in [0u8, 2, 3].iter().enumerate() { put(g, "flamethrower-turret", cx - 12 + i as i32 * 4, cy + 4, *d); }
    for (i, a) in ["heavy-armor", "shotgun", "shotgun-shell", "laser-turret", "flamethrower-turret", "light-armor"].iter().enumerate() { let i2 = p.item(a); if i < 2 { g.equip(i2, 1); } g.s.player.add(&p, i2, 1); }
    s.event(&Event::Wait { ticks: 60 });
    let g = &mut s.g;
    raid(g, "medium-biter", 10, cx + 25, cy - 2, f); raid(g, "big-biter", 3, cx + 26, cy + 2, t);
    for i in 0..6 { s.event(&Event::Wait { ticks: 35 }); shot(&mut s, &format!("fight{i}")); }
    s.g.s.player.aim_world = true;
    let at = |x: i32, y: i32| (W / 2 + x * 32, H / 2 + y * 32);
    let (x, y) = at(5, 1); s.event(&Event::Move { x, y, ticks: 0 }); s.event(&Event::Wait { ticks: 2 }); shot(&mut s, "hover");
    s.event(&Event::KeyDown { key: "e".into() }); s.event(&Event::Wait { ticks: 2 }); shot(&mut s, "bag");
}
