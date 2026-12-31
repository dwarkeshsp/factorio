//! How long a minute of game takes on a prepared factory, at peace and under attack.
//!     cargo run --release --example speed -- data/plans/blue-1.json MINUTES
use millwright::{combat::*, proto::*, session::*};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let plan = std::fs::read_to_string(&a[0]).unwrap();
    let mins: u32 = a[1].parse().unwrap();
    let t = std::time::Instant::now();
    let base = Session::planned(include_str!("../data/base.json"), 1, &plan).map(|mut s| { println!("prepared in {:.1}s: {} parts, {} nests", t.elapsed().as_secs_f32(), s.g.s.world.built.len(), s.g.s.combat.nests.len()); s.save() }).unwrap();
    for (name, calm, creatures) in [("at peace", true, 0), ("enemies", false, 0), ("1000 creatures", false, 1000)] {
        let mut s = Session::load(&base).unwrap();
        s.g.s.combat.calm = calm;
        // Attacks as strong as they come, but nothing falls: health is put back all the time.
        if !calm { make_room(&mut s.g.s.world, &s.g.p); s.g.s.world.version += 1; for a in s.g.s.combat.areas.iter_mut() { a.smog = 100 * UNIT; } }
        let c = s.g.s.world.start; let n = s.g.p.combat.units.len();
        for i in 0..creatures { if let Some((x, y)) = s.g.free_spot(c.0, c.1, 100, 200) { s.g.hatch((i % n) as u8, x, y, 0); } }
        let v = s.g.s.world.built.iter().filter(|i| s.g.p.ents[s.g.s.world.get(**i).unwrap().p as usize].kind == Kind::Turret).count();
        for _ in 0..mins { let t = std::time::Instant::now(); for _ in 0..3600 { s.tick(); if s.g.s.world.tick % 60 == 0 { s.g.s.world.hurt.clear(); } } println!("{name}: {:.2}s for a minute, {} creatures, {} parts left, {v} turrets", t.elapsed().as_secs_f32(), s.g.s.combat.units.len(), s.g.s.world.built.len()); }
    }
}
