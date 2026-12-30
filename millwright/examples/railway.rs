//! A flat field with the railway researched and parts for it carried, to play with by hand: `cargo run --release --example railway DIR`, then
//! `python -m millwright.hand DIR '[...]'`.
use millwright::{session::Session, world::*};

fn main() {
    let dir = std::env::args().nth(1).expect("a directory");
    let mut s = Session::new(include_str!("../data/base.json"), 1).unwrap();
    let g = &mut s.g;
    let n = (SIZE * SIZE) as usize;
    g.s.world.ents = vec![None]; g.s.world.free.clear(); g.s.world.built.clear(); g.s.world.grid = vec![0; n]; g.s.world.water = vec![false; n]; g.s.world.ore = vec![Ore::default(); n]; g.s.world.version += 1;
    g.s.combat.nests.clear(); g.s.combat.worms.clear(); g.s.combat.units.clear();
    for c in &mut g.s.world.charted { *c = true; }
    for t in 0..g.p.techs.len() { g.finish_tech(t); }
    let p = g.p.clone();
    for i in g.s.player.inv.iter_mut() { *i = Stack::default(); }
    for (i, n) in [("rail", 1000), ("locomotive", 5), ("cargo-wagon", 10), ("fluid-wagon", 5), ("artillery-wagon", 2), ("train-stop", 10), ("rail-signal", 50), ("rail-chain-signal", 50), ("coal", 200), ("iron-plate", 400), ("fast-inserter", 50), ("steel-chest", 20), ("solid-fuel", 50), ("gate", 20), ("stone-wall", 50), ("pump", 4), ("storage-tank", 2), ("pipe", 100), ("medium-electric-pole", 20), ("solar-panel", 20), ("roboport", 2), ("construction-robot", 50)] { let i = p.item(i); g.s.player.add(&p, i, n); }
    for (k, i) in ["rail", "locomotive", "cargo-wagon", "fluid-wagon", "train-stop", "rail-signal", "rail-chain-signal", "coal", "fast-inserter", "steel-chest", "artillery-wagon", "iron-plate", "gate", "pump", "storage-tank", "pipe", "medium-electric-pole", "solar-panel", "solid-fuel"].iter().enumerate() { g.s.player.quick[k] = Some(millwright::player::Link::Item(p.item(i))); }
    g.refresh();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(format!("{dir}/save.json"), s.save()).unwrap();
}
