use millwright::{layout, proto::*, session::Session, ui, world::*};
fn main() {
    let mut s = Session::new(&std::fs::read_to_string("/tmp/play/rich.json").unwrap(), 1).unwrap();
    let g = &mut s.g; let p = g.p.clone(); let (cx, cy) = g.s.world.start;
    for t in 0..p.techs.len() { if p.techs[t].id != "rocket-silo" { g.finish_tech(t); } }
    let ids: Vec<u32> = g.s.world.within(cx - 40, cy - 30, cx + 40, cy + 30).iter().map(|e| e.id).collect(); for i in ids { g.s.world.remove(i); }
    for y in cy - 25..cy + 25 { for x in cx - 35..cx + 35 { let i = World::ix(x, y).unwrap(); g.s.world.water[i] = false; g.s.world.ore[i] = Ore::default(); } }
    let mut put = |g: &mut millwright::sim::Game, e: &str, x: i32, y: i32, d: u8| { let id = g.s.world.place_raw(&p, p.ent(e), cx + x, cy + y, d); if p.ents[p.ent(e) as usize].kind == Kind::Pole { g.s.world.wire_up(&p, id); } id };
    for (x, y) in [(-15, 6), (-9, 7), (-14, 0), (-8, 1)] { let i = World::ix(cx + x, cy + y).unwrap(); g.s.world.ore[i] = Ore { item: p.crude, n: 300 * (60 + 40 * (x + 16) as u32) }; }
    put(g, "pumpjack", -16, 5, 1); put(g, "pumpjack", -10, 6, 1);
    // Refinery facing north, pipe from the jacks along y=5..9
    let r = put(g, "oil-refinery", -4, 1, 0); ui::set_recipe(g, r, p.recipe("advanced-oil-processing"));
    for x in -13..=-1 { if x == -10 || x == -9 || x == -8 { continue; } put(g, "pipe", x, if x < -10 { 5 } else { 6 }, 0); }
    for (k, x) in [-4, -2, 0].iter().enumerate() { for y in -3..=0 { put(g, "pipe", *x, y, 0); } put(g, "storage-tank", x - 0 - [2, 1, 0][k] + 0, -6 - 0, 0); if k < 2 { } }
    let c = put(g, "chemical-plant", 6, 0, 0); ui::set_recipe(g, c, p.recipe("plastic-bar")); g.insert(c, p.item("coal"), 50, true); for x in 1..=6 { put(g, "pipe", x, -1, 0); }
    g.refresh(); let i = p.item("petroleum-gas"); if let Some(s) = g.layout.seg_of.get(&(c, 0)) { let q = &mut g.layout.segs[s]; q.fluid = Some(i); q.amount = q.cap / 3; }
    let a = put(g, "assembling-machine-3", 6, 4, 0); ui::set_recipe(g, a, p.recipe("processing-unit")); let sp = p.item("productivity-module"); g.insert(a, sp, 4, true);
    put(g, "beacon", 10, 4, 0); put(g, "beacon", 10, 0, 0); let l = put(g, "lab", 10, -4, 0); let _ = l;
    put(g, "substation", 4, 3, 0); put(g, "substation", -7, 3, 0); put(g, "substation", 14, 3, 0);
    for k in 0..4 { put(g, "solar-panel", -8 + k * 3, 9, 0); put(g, "accumulator", 5 + k * 2, 8, 0); } for k in 0..4 { put(g, "small-lamp", -9 + k * 5, 8, 0); }
    put(g, "radar", 14, 6, 0); for k in 0..3 { put(g, "stone-wall", 3 + k, 11, 0); } put(g, "gun-turret", 14, -3, 0);
    let silo = put(g, "rocket-silo", 18, -6, 0); g.s.world.get_mut(silo).unwrap().phase = 100;
    let silo2 = put(g, "rocket-silo", 18, 5, 0); let _ = silo2;
    for id in g.s.world.built.clone() { let e = g.s.world.get_mut(id).unwrap(); if p.ents[e.p as usize].kind == Kind::Accumulator { e.energy = 4_000_000; } }
    put(g, "cargo-landing-pad", 20, 16, 0);
    for (k, e) in ["oil-refinery", "chemical-plant", "pumpjack"].iter().enumerate() { for f in 0..2 { let id = put(g, e, -20 + k as i32 * 7, 13 + f * 7, 1); g.s.world.get_mut(id).unwrap().flip = f == 1; } }
    for (k, d) in [0u8, 1, 2, 3].iter().enumerate() { let id = put(g, "assembling-machine-2", 0 + (k as i32 % 2) * 5, 14 + (k as i32 / 2) * 5, *d); ui::set_recipe(g, id, p.recipe("express-transport-belt")); }
    for (k, i) in ["stone-brick", "concrete", "refined-concrete"].iter().enumerate() { for y in 13..22 { for x in 0..5 { g.s.world.floor.insert((cx + 10 + k as i32 * 3 + x.min(2), cy + y), p.item(i)); } } }
    g.s.player.x = (cx + 2) * T; g.s.player.y = (cy + 8) * T - 100;
    let _ = layout::NONE;
    s.run(200);
    let a: Vec<String> = std::env::args().collect(); std::fs::write(&a[1], s.save()).unwrap();
}
