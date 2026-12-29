//! How fast large factories run: copies of an inherited factory side by side. `cargo run --release --example speed`
use millwright::{session::Session, world::*};
use std::time::Instant;

/// Copies everything in the square around the start `n` by `n` times.
fn tile(s: &mut Session, n: i32) {
    let w = &mut s.g.s.world;
    let old: Vec<Ent> = w.built.iter().filter_map(|i| w.get(*i).cloned()).collect();
    let (x0, y0) = (old.iter().map(|e| e.x).min().unwrap() - 8, old.iter().map(|e| e.y).min().unwrap() - 8);
    let k = (old.iter().map(|e| e.x + e.w).max().unwrap() - x0).max(old.iter().map(|e| e.y + e.h).max().unwrap() - y0) + 8;
    let ground: Vec<_> = (0..k * k).map(|i| World::ix(x0 + i % k, y0 + i / k).map_or((Ore::default(), false), |j| (w.ore[j], w.water[j]))).collect();
    for e in w.ents.iter_mut() { *e = None; }
    w.grid.fill(0); w.built.clear(); w.free.clear(); w.ents.truncate(1);
    for c in 0..n * n {
        let (ox, oy) = (c % n * k, c / n * k);
        assert!(n * k <= SIZE, "the copies do not fit");
        for (i, g) in ground.iter().enumerate() { let j = World::ix(ox + i as i32 % k, oy + i as i32 / k).unwrap(); w.ore[j] = g.0; w.water[j] = g.1; }
        let at = w.ents.len() as u32;
        let new = |id: u32| old.binary_search_by_key(&id, |e| e.id).map_or(0, |i| at + i as u32);
        let copies: Vec<Ent> = old.iter().map(|e| Ent { id: new(e.id), x: e.x - x0 + ox, y: e.y - y0 + oy, pair: 0, wires: e.wires.iter().map(|i| new(*i)).collect(), ..e.clone() }).collect();
        for e in copies {
            for y in e.y..e.y + e.h { for x in e.x..e.x + e.w { w.grid[(y * SIZE + x) as usize] = e.id; } }
            w.built.push(e.id); w.ents.push(Some(e));
        }
    }
    w.version += 1;
    s.g.layout = Default::default();
}

fn main() {
    let plan = std::fs::read_to_string("data/plans/green-1.json").unwrap();
    for n in [1, 3, 5] {
        let mut s = Session::planned(include_str!("../data/base.json"), 1, &plan).unwrap();
        s.g.refresh();
        // Settle what the pipes hold before copying.
        s.g.s.world.version += 1; s.g.refresh();
        if n > 1 { tile(&mut s, n); }
        s.run(600);
        let t = Instant::now(); let ticks = 20_000 / (n * n) as u64;
        s.run(ticks as u32);
        let run = t.elapsed().as_secs_f64();
        let t = Instant::now(); for _ in 0..5 { s.g.s.world.version += 1; s.g.refresh(); }
        if n == 3 { if let Some(f) = std::env::args().nth(1) { std::fs::write(f, s.save()).unwrap(); } }
        println!("{} parts: {:.0} ticks a second, {:.1} ms to rebuild, made {}", s.g.s.world.built.len(), ticks as f64 / run, t.elapsed().as_secs_f64() * 200.0, s.g.s.stats.machine_made.iter().sum::<u64>());
    }
}
