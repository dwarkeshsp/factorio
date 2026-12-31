//! A yard to try weapons in, by hand: writes a save.
use millwright::{session::*, world::*};
const C: i32 = SIZE / 2;
fn main() {
    let mut s = Session::new(include_str!("../data/base.json"), 1).unwrap();
    let g = &mut s.g; let p = g.p.clone(); let n = (SIZE * SIZE) as usize;
    let v = g.s.world.version; let w = &mut g.s.world;
    w.ents = vec![None]; w.built.clear(); w.free.clear(); w.hurt.clear(); w.grid = vec![0; n]; w.water = vec![false; n]; w.ore = vec![Ore::default(); n]; w.version = v + 1; w.charted = vec![true; w.charted.len()];
    g.s.combat = millwright::combat::Combat::new(&g.p, &g.s.world); g.s.combat.expand_at = u64::MAX;
    g.s.player.x = C * T + T / 2; g.s.player.y = C * T + T / 2;
    for t in 0..p.techs.len() { g.finish_tech(t); }
    let mut put = |e: &str, x: i32, y: i32, d: u8| { let id = g.s.world.place_raw(&p, p.ent(e), C + x, C + y, d); g.s.world.get_mut(id).unwrap().status = Status::Idle; id };
    for x in -8..=8 { if (x as i32).abs() > 1 { put("stone-wall", x, -6, 0); } } put("gate", -1, -6, 0); put("gate", 0, -6, 0); put("gate", 1, -6, 0);
    for y in -5..=5 { if (y as i32).abs() > 1 { put("stone-wall", -8, y, 0); } } put("gate", -8, -1, 1); put("gate", -8, 0, 1); put("gate", -8, 1, 1);
    for (x, y) in [(3, -3), (5, -3), (7, -3)] { put("land-mine", x, y, 0); }
    put("artillery-turret", 4, 3, 0); put("gun-turret", 8, 3, 0); put("steel-chest", -4, 3, 0);
    for y in -14..-9 { for x in 6..14 { if (x * 7 + y * 3) % 3 != 0 { put("tree", x, y, 0); } } }
    let mut nests = vec![];
    for (x, y) in [(-18, -14), (-24, 6), (60, 0)] { let id = put("biter-spawner", x, y, 0); nests.push(id); }
    for id in nests { g.s.combat.nests.push(id); g.s.world.get_mut(id).unwrap().prog = 1 << 40; }
    for (k, x, y) in [("medium-biter", -14, -12), ("big-biter", -16, -10), ("small-biter", -12, -13), ("behemoth-biter", -20, 2), ("big-spitter", 20, -8)] { let i = g.p.combat.units.iter().position(|u| u.id == k).unwrap() as u8; let id = g.s.combat.nests[0]; g.hatch(i, C + x, C + y, id); g.s.combat.units.last_mut().unwrap().stunned = 60 * 3600; }
    for (k, w) in [1u8, 2, 3, 5].into_iter().enumerate() { g.s.combat.ruin((C - 6 + 3 * k as i32) * T, (C + 6) * T, w); }
    for k in 0..4 { g.s.combat.lie((C - 5 + 2 * k as i32) * T, (C - 3) * T, 0, millwright::combat::Show::Body { unit: k as u8, face: 2 }); }
    let pl = &mut g.s.player; pl.inv = vec![Stack::default(); 120];
    for (i, k) in [("pistol", 1), ("submachine-gun", 1), ("shotgun", 1), ("combat-shotgun", 1), ("rocket-launcher", 1), ("flamethrower", 1), ("firearm-magazine", 200), ("uranium-rounds-magazine", 200), ("piercing-shotgun-shell", 200), ("rocket", 100), ("explosive-rocket", 100), ("atomic-bomb", 10), ("flamethrower-ammo", 100), ("grenade", 100), ("cluster-grenade", 100), ("poison-capsule", 100), ("slowdown-capsule", 100), ("defender-capsule", 100), ("distractor-capsule", 100), ("destroyer-capsule", 100), ("land-mine", 100), ("gate", 50), ("stone-wall", 100), ("artillery-shell", 1), ("artillery-shell", 1), ("artillery-shell", 1), ("artillery-shell", 1), ("artillery-turret", 10), ("repair-pack", 100), ("power-armor-mk2", 1), ("cliff-explosives", 20), ("raw-fish", 100)] { pl.add(&p, p.item(i), k); }
    std::fs::write(std::env::args().nth(1).unwrap(), s.save()).unwrap();
}
