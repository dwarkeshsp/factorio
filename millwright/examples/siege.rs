//! How attacks grow over a long game: a base that smokes as a typical one of its age does, ringed with turrets, and what comes for it.
//!     cargo run --release --example siege -- SEED HOURS UNITS_A_MINUTE_PER_HOUR TURRETS_PER_HOUR
use millwright::{combat::*, creatures::*, proto::*, sim::*, world::*};
fn main() {
    let a: Vec<i64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let (seed, hours, grow, guns) = (a[0] as u64, a[1] as u64, a[2], a[3]);
    let mut g = Game::new(Protos::base(), seed);
    let p = g.p.clone();
    let (cx, cy) = g.s.world.start;
    let shells = p.item("firearm-magazine"); let better = p.item("piercing-rounds-magazine");
    let put = |g: &mut Game, e: &str, x: i32, y: i32| if g.s.world.blocked(&p, p.ent(e), x, y, 0).is_none() { g.s.world.place_raw(&p, p.ent(e), x, y, 0) } else { 0 };
    let (mut first, mut most) = (None, 0);
    let clock = std::time::Instant::now();
    let (mut spent, mut lost, mut fights) = (0u64, 0u64, 0u32);
    for m in 0..hours * 60 {
        // Every minute: put back what fell, one more ring place filled when due, magazines topped up.
        for k in 0..64 { put(&mut g, "stone-furnace", cx - 24 + k % 8 * 6, cy - 24 + k / 8 * 6); }
        let n = 4 + guns * m as i64 / 60;
        for k in 0..n { let t = k as f64 / n as f64 * std::f64::consts::TAU; put(&mut g, "gun-turret", cx + (t.cos() * 34.0) as i32, cy + (t.sin() * 34.0) as i32); }
        let ids: Vec<u32> = g.s.world.iter().filter(|e| p.ents[e.p as usize].kind == Kind::Turret).map(|e| e.id).collect();
        for id in ids { let i = if m < 240 { shells } else { better }; let e = g.s.world.get_mut(id).unwrap(); if e.slots[0].item != i { e.slots[0].n = 0; } let k = 10 - e.slots[0].n.min(10); e.slots[0] = Stack::new(i, 10); spent += k as u64; }
        g.s.world.hurt.retain(|_, _| false);
        for _ in 0..3600 {
            if g.s.world.tick % 64 == 0 { let k = (cy / 32 * (SIZE / 32) + cx / 32) as usize; let put = grow * (m as i64 + 1) / 60 * UNIT * 64 / 3600; g.s.combat.areas[k].smog += put; g.s.combat.evo[1] += put * 9 / 10; }
            g.tick();
        }
        if first.is_none() && g.s.combat.attacks > 0 { first = Some(m); }
        most = most.max(g.s.combat.units.len());
        if (m + 1) % 60 == 0 {
            let c = &g.s.combat; let reach = c.areas.iter().filter(|a| a.smog > 0).count();
            let fell = c.lost.values().sum::<u64>();
            if std::env::var("WHY").is_ok() { let mut modes: std::collections::BTreeMap<String, usize> = Default::default(); for u in &c.units { *modes.entry(format!("{:?}{}", u.mode, if u.nest == 0 && u.group == 0 { "-stray" } else { "" })).or_insert(0) += 1; } println!("   {modes:?}"); }
            println!("h{:2} smoke {:4}/min evo {:.2} attacks {:3} kills {:5} smoky chunks {:3} creatures {:4} (most {most}) nests {:3} turrets {n:3} magazines {spent:5} lost {:3} died {} | {:.1}s", (m + 1) / 60, grow * (m as i64 + 1) / 60, c.evolution() as f64 / 1000.0, c.attacks - fights, c.kills.values().sum::<u64>(), reach, c.units.len(), c.nests.len(), fell - lost, c.deaths, clock.elapsed().as_secs_f32());
            lost = fell; spent = 0; fights = c.attacks;
        }
    }
    let _ = Mode::Rest;
    println!("first attack at minute {first:?}");
}
