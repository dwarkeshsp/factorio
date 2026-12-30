//! A small nuclear power station with cliffs and a pond with fish, to look at: `cargo run --release --example atom -- OUT.json [night]`.
use millwright::{proto::*, session::Session, ui, world::*};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut s = Session::new(include_str!("../data/base.json"), 1).unwrap();
    let g = &mut s.g; let p = g.p.clone(); let (cx, cy) = g.s.world.start;
    for t in 0..p.techs.len() { if p.techs[t].id != "rocket-silo" { g.finish_tech(t); } }
    let ids: Vec<u32> = g.s.world.within(cx - 40, cy - 30, cx + 40, cy + 30).iter().map(|e| e.id).collect(); for i in ids { g.s.world.remove(i); }
    for y in cy - 25..cy + 25 { for x in cx - 35..cx + 35 { let i = World::ix(x, y).unwrap(); g.s.world.water[i] = (12..26).contains(&(x - cx)) && (3..14).contains(&(y - cy)); g.s.world.ore[i] = Ore::default(); } }
    let put = |g: &mut millwright::sim::Game, e: &str, x: i32, y: i32, d: u8| { let id = g.s.world.place_raw(&p, p.ent(e), cx + x, cy + y, d); if p.ents[p.ent(e) as usize].kind == Kind::Pole { g.s.world.wire_up(&p, id); } id };
    let r = [put(g, "nuclear-reactor", -14, 0, 0), put(g, "nuclear-reactor", -9, 0, 0)];
    for id in r { let k = p.item("uranium-fuel-cell"); g.insert(id, k, 20, true); g.s.world.get_mut(id).unwrap().heat = 7_800_000_000; }
    let warm = |g: &mut millwright::sim::Game, id: u32, t: i64| g.s.world.get_mut(id).unwrap().heat = t * 1_000_000;
    for x in -4..11 { let h = put(g, "heat-pipe", x, 0, 0); warm(g, h, 740 - (x + 4) as i64 * 14); }
    for y in 1..4 { let h = put(g, "heat-pipe", 1, y, 0); warm(g, h, 40); }
    let mut ex = vec![]; for k in 0..4 { let e = put(g, "heat-exchanger", -2 + 3 * k, -2, 0); warm(g, e, 600); ex.push(e); put(g, "steam-turbine", -2 + 3 * k, -8, 0); }
    for x in -2..10 { put(g, "pipe", x, -3, 0); } put(g, "steam-turbine", 12, -6, 1); put(g, "steam-turbine", 12, -10, 3);
    for (x, y) in [(-3, -5), (11, -7)] { put(g, "substation", x, y - 0, 0); }
    let c = put(g, "centrifuge", 3, 6, 0); ui::set_recipe(g, c, p.recipe("uranium-processing")); g.insert(c, p.item("uranium-ore"), 40, true); put(g, "medium-electric-pole", 6, 7, 0);
    for y in 7..12 { for x in -14..-6 { let i = World::ix(cx + x, cy + y).unwrap(); g.s.world.ore[i] = Ore { item: p.item("uranium-ore"), n: 200 + ((x * y).unsigned_abs() * 9) }; } }
    let d = put(g, "electric-mining-drill", -12, 8, 0); put(g, "pipe", -9, 9, 0); put(g, "pipe", -8, 9, 0); put(g, "medium-electric-pole", -9, 7, 0);
    for q in [(-20, -8), (-18, -8), (-16, -8), (-14, -8), (-12, -8), (-12, -10), (-10, -10), (-20, -6), (-20, -4), (-20, -2), (-8, -10), (14, -2), (16, -2), (18, -2), (18, -4), (18, -6), (20, -6)] { put(g, "cliff", q.0, q.1, 0); }
    for q in [(9, 5), (10, 9), (-1, 9)] { put(g, "tree", q.0, q.1, 0); }
    for q in [(9, 2), (10, 2), (11, 2)] { let _ = q; }
    g.refresh();
    let fill = |g: &mut millwright::sim::Game, id: u32, b: usize, i: &str| if let Some(s) = g.layout.seg_of.get(&(id, b)) { let q = &mut g.layout.segs[s]; q.fluid = Some(p.item(i)); q.amount = q.cap; };
    for e in &ex { fill(g, *e, 0, "water"); } fill(g, d, 0, "sulfuric-acid");
    g.s.terrain.fish = Some(vec![(cx + 15, cy + 6), (cx + 21, cy + 7), (cx + 18, cy + 9), (cx + 22, cy + 11)]);
    g.s.player.x = (cx + 1) * T; g.s.player.y = (cy + 5) * T;
    g.s.player.hand = Stack::new(p.item("raw-fish"), 5);
    if a.len() > 2 { g.s.world.tick = 7 * 3600 - 3600; }
    s.run(90);
    std::fs::write(&a[1], s.save()).unwrap();
}
