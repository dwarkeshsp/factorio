//! What someone starting from nothing and building no defence would meet: when smog first reaches a nest, when the first attack
//! sets out and how big it is, and what is lost. The base stands on the starting fields and smokes evenly more each minute.
//!     cargo run --release --example fresh -- SEED MINUTES SMOKE_AFTER_AN_HOUR
use millwright::{combat::*, proto::*, sim::*, world::*};
fn main() {
    let a: Vec<i64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let (seed, minutes, grow) = (a[0] as u64, a[1], a[2]);
    let mut g = Game::new(Protos::base(), seed);
    let p = g.p.clone();
    let (cx, cy) = g.s.world.start;
    // Furnaces around the start, more of them as time goes on; the player is not there to die.
    let spot = |k: i32| (cx - 40 + k % 9 * 10, cy - 40 + k / 9 * 10);
    g.s.player.down = Some(u64::MAX);
    let (mut fed, mut first_loss, mut seen) = (None, None, std::collections::BTreeMap::new());
    let mut built = 0;
    let mut lost_by = vec![];
    for m in 0..minutes {
        while built < (m as i32 + 5).min(81) { let (x, y) = spot(built); if g.s.world.blocked(&p, p.ent("stone-furnace"), x, y, 0).is_none() { g.s.world.place_raw(&p, p.ent("stone-furnace"), x, y, 0); } built += 1; }
        for _ in 0..3600 {
            if g.s.world.tick % 64 == 0 { let put = grow * (m + 1) * UNIT * 64 / 3600 / 60; let n = 4; for (dx, dy) in [(-20, -20), (20, -20), (-20, 20), (20, 20)] { g.s.combat.areas[((cy + dy) / 32 * (SIZE / 32) + (cx + dx) / 32) as usize].smog += put / n; } g.s.combat.evo[1] += put * 9 / 10; }
            g.tick();
            let c = &g.s.combat;
            for q in c.groups.iter().filter(|q| q.marching && !q.settle) { seen.entry(q.id).or_insert_with(|| (g.s.world.tick / 3600, c.units.iter().filter(|u| u.group == q.id).count())); }
        }
        if fed.is_none() && g.s.combat.nests.iter().any(|i| g.s.world.get(*i).map_or(false, |e| e.energy > 0)) { fed = Some(m); }
        let l: u64 = g.s.combat.lost.values().sum(); lost_by.push(l);
        if first_loss.is_none() && l > 0 { first_loss = Some(m); }
    }
    let mut waves: Vec<_> = seen.values().collect(); waves.sort();
    let at = |m: i64| lost_by.get(m as usize).or(lost_by.last()).unwrap();
    let f = first_loss.unwrap_or(minutes - 1);
    println!("seed {seed} smoke {grow}/h: smog at a nest {fed:?}, first loss {first_loss:?}, lost 10/30/60 min later {}/{}/{}, attacks (minute, size) {:?}", at(f + 10), at(f + 30), at(f + 60), &waves[..waves.len().min(8)]);
}
