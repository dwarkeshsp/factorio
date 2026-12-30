//! Prepared worlds and shifts that arrive during play.
use millwright::session::Session;
const RULES: &str = include_str!("../data/base.json");
const LINE: &str = r#"{"do":"clear","x":200,"y":200,"w":60,"h":40},{"do":"ore","item":"iron-ore","x":210,"y":210,"w":4,"h":4,"n":500},
 {"do":"place","id":"burner-mining-drill","x":211,"y":211,"dir":1,"fill":{"coal":20}},{"do":"place","id":"transport-belt","x":213,"y":211,"dir":1},{"do":"place","id":"transport-belt","x":214,"y":211,"dir":1},{"do":"place","id":"wooden-chest","x":215,"y":211}"#;

#[test]
fn a_prepared_factory_runs_and_its_past_does_not_count() {
    let s = Session::planned(RULES, 1, &format!(r#"{{"setup":[{LINE},{{"do":"run","ticks":1200}},{{"do":"reset_stats"}}]}}"#)).unwrap();
    assert_eq!((s.g.s.world.tick, s.g.s.stats.value), (0, 0));
    assert!(s.g.s.world.at(214, 211).unwrap().tracks[0].lanes.iter().any(|l| !l.is_empty()));
    assert!(Session::planned(RULES, 1, r#"{"setup":[{"do":"place","id":"lab","x":0,"y":0},{"do":"place","id":"lab","x":1,"y":0}]}"#).is_err());
}
#[test]
fn shifts_arrive_once_and_survive_a_save() {
    let plan = format!(r#"{{"setup":[{LINE}],"shifts":[
      {{"name":"dry","when":{{"machine_made":{{"item":"iron-ore","n":2}}}},"after":60,"change":{{"do":"exhaust","item":"iron-ore","leave":0}}}},
      {{"name":"cable","when":{{"tick":300}},"change":{{"do":"rules","patch":{{"recipes":{{"copper-cable":{{"products":{{"copper-cable":3}}}}}}}}}},"say":"x"}},
      {{"name":"gap","when":{{"tick":900}},"change":{{"do":"gap"}}}}]}}"#);
    let mut a = Session::planned(RULES, 1, &plan).unwrap();
    a.run(200);
    let mut b = Session::load(&a.save()).unwrap();
    a.run(1000); b.run(1000);
    assert_eq!(a.report().to_string(), b.report().to_string());
    assert!(a.shifts.iter().all(|s| s.done.is_some()), "{:?}", a.shifts);
    assert_eq!(a.g.s.stats.machine_made[a.g.p.item("iron-ore") as usize], 2);
    assert_eq!(a.g.p.recipes[a.g.p.recipe_for(a.g.p.item("copper-cable")).unwrap()].count, 3);
}
#[test]
fn belts_at_rest_change_nothing() {
    // The same factory with every belt looked at each tick, and with belts at rest left alone, through a stop and a restart.
    for plan in [include_str!("../data/plans/green-1.json")] {
        let mut a = Session::planned(RULES, 1, plan).unwrap();
        let mut b = Session::planned(RULES, 1, plan).unwrap();
        for t in 0..1300 {
            for s in [&mut a, &mut b] {
                let chests: Vec<u32> = if t % 500 == 0 { s.g.s.world.iter().filter(|e| !e.out.is_empty()).map(|e| e.id).step_by(7).collect() } else { vec![] };
                for id in chests { s.g.s.world.remove(id); }
            }
            b.g.refresh(); b.g.layout.awake.fill(true);
            a.run(1); b.run(1);
            if t % 300 == 0 { assert!(a.save() == b.save(), "tick {t}"); }
        }
        assert!(a.g.layout.awake.contains(&false), "some belts rest");
        assert!(a.save() == b.save());
    }
}
#[test]
fn a_notice_waits_for_a_player_who_only_waits() {
    use millwright::session::Event;
    let mut s = Session::planned(RULES, 1, r#"{"shifts":[{"name":"x","when":{"tick":60},"change":{"do":"rules","patch":{"recipes":{"copper-cable":{"time_ms":700}}}},"say":"Something new"}]}"#).unwrap();
    let shown = |s: &mut Session| { let f = s.frame(); let i = (16 * 1280 + 361) * 4; f[i] == 0xff && f[i + 1] == 0xb0 };
    assert!(!shown(&mut s));
    s.event(&Event::Wait { ticks: 30000 }); assert!(shown(&mut s));
    s.event(&Event::Move { x: 600, y: 600, ticks: 0 }); assert!(shown(&mut s));
    s.event(&Event::Wait { ticks: 10700 }); assert!(shown(&mut s));
    s.event(&Event::Wait { ticks: 200 }); assert!(!shown(&mut s));
}
#[test]
fn a_world_without_enemies_shows_no_nests() {
    let nests = |enemies: bool| {
        let mut s = Session::planned(RULES, 1, &format!(r#"{{"enemies":{enemies}}}"#)).unwrap();
        s.run(120);
        s.g.s.world.ents.iter().flatten().filter(|e| s.g.p.combat.nest_of[e.p as usize].is_some() || s.g.p.combat.worm_of[e.p as usize].is_some()).count()
    };
    assert_eq!(nests(false), 0);
    assert!(nests(true) > 0);
}
#[test]
fn a_lost_pole_darkens_the_coal_mine() {
    let plan = std::fs::read_to_string("data/plans/blue-1.json").unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&plan).unwrap();
    v["shifts"] = serde_json::json!([{ "name": "lost pole", "when": { "tick": 60 }, "change": { "do": "unplug" } }]);
    let mut s = Session::planned(RULES, 1, &v.to_string()).unwrap();
    s.run(30);
    let poles = s.g.s.world.iter().filter(|e| s.g.p.ents[e.p as usize].id.ends_with("pole")).count();
    s.run(90);
    assert_eq!(s.g.s.world.iter().filter(|e| s.g.p.ents[e.p as usize].id.ends_with("pole")).count(), poles - 1);
    let t = s.shifts[0].touched.clone().unwrap();
    assert!(t["drills"].as_u64().unwrap() > 0, "{t}");
    println!("{t}");
}
#[test]
fn a_game_taken_over_scores_from_that_moment() {
    let mut old = Session::planned(RULES, 1, &format!(r#"{{"setup":[{LINE}]}}"#)).unwrap();
    old.run(5000);
    let mut s = Session::taken_over(&old.save(), r#"{"from":"x","shifts":[{"name":"turn","when":{"tick":300},"change":{"do":"rules","patch":{"recipes":{"copper-cable":{"products":{"copper-cable":3}}}}}}]}"#).unwrap();
    assert_eq!((s.now(), s.score.now(&s.g)), (0, 0.0));
    let made = |s: &Session| s.g.s.stats.machine_made.iter().sum::<u64>();
    assert_eq!(made(&s), 0);
    s.run(299);
    assert!(s.shifts[0].done.is_none());
    let mut b = Session::load(&s.save()).unwrap();
    s.run(4000); b.run(4000);
    assert_eq!(s.shifts[0].done, Some(300));
    assert_eq!(s.report()["score_by_minute"].as_array().unwrap().len(), 1);
    assert_eq!(s.report()["tick"], 4299);
    assert_eq!(s.report().to_string(), b.report().to_string());
}
