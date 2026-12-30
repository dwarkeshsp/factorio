//! Alerts beside the shortcut bar, and what the statistics window counts.
mod common;
use common::*;
use millwright::{alerts::*, plans::*, session::*, ui::*, world::*};

fn sign(s: &mut Session, a: Alarm, right: bool) { press(s, |b| matches!(b, Act::Alert(k, _) if k == a), right) }

#[test]
fn plans_without_robots_or_material_raise_alerts_that_lead_there() {
    let mut s = field();
    let q = put(&mut s, "roboport", 6, 6, 0); power(&mut s, q);
    let (tx, ty) = s.g.s.player.tile();
    for x in 0..3 { let g = Ghost { p: s.g.p.ent("steel-chest"), x: tx + 20 + x, y: ty + 10, dir: 0, entrance: true, set: Settings::default(), mods: vec![], flip: false, ties: vec![], strung: false }; s.g.place_ghost(g, 0); }
    s.run(130);
    assert_eq!(s.g.s.alerts.count(Alarm::NoBuilders), 3);
    let robot = s.g.p.item("construction-robot"); s.g.insert(q, robot, 5, true);
    s.run(700);
    assert_eq!((s.g.s.alerts.count(Alarm::NoBuilders), s.g.s.alerts.count(Alarm::NoMaterial)), (0, 3));
    let r = s.ui.scene(&s.g).iter().filter_map(|e| e.target()).find(|t| matches!(t.1, Act::Alert(..))).unwrap().0;
    s.event(&Event::Move { x: r.x + 20, y: r.y + 20, ticks: 1 }); show(&mut s, "alert");
    sign(&mut s, Alarm::NoMaterial, false);
    assert!(s.ui.afar() && (s.ui.centre(&s.g).0 / T - tx - 21).abs() < 3);
    key(&mut s, "m");
    // Switched off with the right button, and on again with the bell.
    sign(&mut s, Alarm::NoMaterial, true);
    assert!(!s.ui.scene(&s.g).iter().any(|e| matches!(e.target(), Some((_, Act::Alert(..))))));
    press(&mut s, |a| a == Act::Do(Glyph::Alerts), false); show(&mut s, "alert-switches"); press(&mut s, |a| a == Act::AlertOn(Alarm::NoMaterial), false);
    assert!(s.g.s.alerts.shows(Alarm::NoMaterial));
}

#[test]
fn a_speakers_words_show_as_an_alert_for_ten_seconds() {
    let mut s = field();
    let (x, y) = (s.g.s.player.x + 40 * T, s.g.s.player.y);
    let coal = s.g.p.item("coal");
    s.g.notice(x, y, Some(coal), "Coal is running out");
    s.run(60); show(&mut s, "speaker"); assert_eq!(s.g.s.alerts.count(Alarm::Custom), 1);
    s.run(600); assert_eq!(s.g.s.alerts.count(Alarm::Custom), 0);
}

#[test]
fn statistics_have_pages_for_fluids_pollution_and_kills() {
    let mut s = field();
    s.g.s.combat.kills.insert("small-biter".into(), 3); s.g.s.combat.felled.insert("tree".into(), 2); s.g.s.combat.lost.insert("stone-wall".into(), 1);
    let e = s.g.p.ent("stone-furnace"); s.g.s.combat.smoked.insert(e, 5_000_000); s.g.s.combat.soaked.insert(millwright::combat::SOIL, 2_000_000);
    let steam = s.g.p.item("steam") as usize; s.g.s.stats.machine_made[steam] += 600;
    s.run(200);
    key(&mut s, "p");
    for (k, n) in [(1, "fluids"), (3, "pollution"), (4, "kills")] { press(&mut s, |a| a == Act::Tab(k), false); show(&mut s, &format!("stats-{n}")); }
    let h = &s.g.s.player.history;
    assert_eq!(h.killed.totals(1).iter().map(|q| q.1).collect::<Vec<_>>(), vec![3, 2]);
    assert_eq!((h.lost.totals(1).len(), h.smoked.totals(1)[0].1, h.soaked.totals(8)[0].1), (1, 5000, 2000));
}

#[test]
fn the_graph_over_the_whole_game_keeps_every_count() {
    let mut s = millwright::history::Series::default();
    for t in 1..=4000u64 { s.look(t * 3, &[(1, 1)]); }
    assert!(s.len(8) <= 100 && s.totals(8)[0].1 >= 4000 - (s.step(8) / 3) as i64, "{} {:?} {}", s.len(8), s.totals(8), s.step(8));
}
