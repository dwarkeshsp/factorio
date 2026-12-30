//! A small yard for trying circuit networks by hand: power, a chest, belts, and one of everything that belongs to them.
//!     cargo run --release --example circuits -- DIR     then     python -m millwright.hand DIR '[...]'
use millwright::{circuits::*, proto::*, session::*, world::*};
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let mut s = Session::new(include_str!("../data/base.json"), 1).unwrap();
    let g = &mut s.g;
    let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version;
    g.s.world.ents = vec![None]; g.s.world.free.clear(); g.s.world.built.clear(); g.s.world.grid = vec![0; n]; g.s.world.water = vec![false; n]; g.s.world.ore = vec![Ore::default(); n]; g.s.world.version = v + 1;
    for t in 0..g.p.techs.len() { g.finish_tech(t); }
    g.s.player.inv.resize(80, Stack::default());
    let p = g.p.clone();
    for (i, n) in [("transport-belt", 200), ("inserter", 50), ("iron-chest", 20), ("medium-electric-pole", 50), ("iron-plate", 300), ("copper-plate", 100), ("small-lamp", 20), ("arithmetic-combinator", 10), ("decider-combinator", 10), ("selector-combinator", 10), ("constant-combinator", 10), ("power-switch", 5), ("programmable-speaker", 5), ("display-panel", 5), ("assembling-machine-2", 5), ("storage-tank", 3), ("accumulator", 5), ("stone-wall", 50), ("gate", 5)] { g.s.player.add(&p, p.item(i), n); }
    let (cx, cy) = g.s.player.tile();
    let mut put = |e: &str, x: i32, y: i32, d: u8| { let id = g.s.world.place_raw(&p, p.ent(e), cx + x, cy + y, d); if p.ents[p.ent(e) as usize].kind == Kind::Pole { g.s.world.wire_up(&p, id); } id };
    put("substation", 0, -4, 0);
    for k in 0..5 { put("solar-panel", -8 + k * 3, -9, 0); }
    put("accumulator", 4, -6, 0); put("accumulator", 7, -6, 0);
    let c = put("iron-chest", -7, 2, 0);
    put("inserter", -6, 2, 1);
    for k in 0..5 { put("transport-belt", -5 + k, 2, 1); }
    put("small-lamp", -7, -2, 0); put("small-lamp", -5, -2, 0); put("constant-combinator", -7, 0, 0);
    put("arithmetic-combinator", 3, -2, 1); put("decider-combinator", 6, -2, 1); put("selector-combinator", 3, 0, 1);
    put("programmable-speaker", 6, 0, 0); put("display-panel", 8, 0, 0); put("power-switch", 3, 3, 0); put("assembling-machine-2", -3, 4, 0);
    let (t, k) = (put("gun-turret", -9, -3, 0), put("constant-combinator", -9, 0, 0));
    let i = p.item("iron-plate"); g.insert(c, i, 250, true);
    // A turret whose list comes from signals.
    let mut set = |id: u32, f: &dyn Fn(&mut Circuit)| { let mut c = g.circuit(g.s.world.get(id).unwrap()); f(&mut c); g.s.world.get_mut(id).unwrap().setup.circuit = Some(Box::new(c)); g.circuits_changed(id); };
    let v = Sig::virt;
    set(k, &|c| c.part = Part::Constant { on: true, groups: vec![Group { rows: vec![Some((v("medium-worm"), 9)), Some((v("big-spitter"), 5)), Some((v("small-biter"), 1))], ..Default::default() }] });
    set(t, &|c| { c.set(Op::SetTargets, true, None); c.set(Op::OnlyTargets, true, None); });
    let i = p.item("firearm-magazine"); g.insert(t, i, 10, true);
    g.set_wire((cx - 9, cy - 3, 0), (cx - 9, cy, 0), Hue::Red, true);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(format!("{dir}/save.json"), s.save()).unwrap();
}
