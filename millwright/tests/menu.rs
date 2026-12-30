//! The menu, saved games, new worlds and preferences.
mod common;
use common::*;
use millwright::menu::*;
use millwright::session::{Event, Session};
use millwright::terms::*;
use millwright::ui::*;
use millwright::world::*;

const ALL: Host = Host { saves: true, worlds: true, pause: true };
fn mv(s: &mut Session, p: (i32, i32)) { s.event(&Event::Move { x: p.0, y: p.1, ticks: 1 }); }
fn point(s: &mut Session, p: (i32, i32)) { mv(s, p); s.event(&Event::Down { button: "left".into() }); s.run(1); s.event(&Event::Up { button: "left".into() }); s.run(1); }
fn at(s: &Session, m: Menu) -> (i32, i32) { let l = s.ui.scene(&s.g); let r = l.iter().filter_map(|e| e.target()).find(|t| t.1 == Act::Menu(m)).unwrap_or_else(|| panic!("no {m:?} in {:?}", s.ui.open)).0; (r.x + r.w / 2, r.y + r.h / 2) }
fn press(s: &mut Session, m: Menu) { let p = at(s, m); point(s, p); }
fn typed(s: &mut Session, t: &str) { for c in t.chars() { key(s, &if c == ' ' { "space".to_string() } else { c.to_string() }); } }

#[test]
fn escape_opens_the_menu_and_a_plain_game_offers_no_saves() {
    let mut s = field();
    key(&mut s, "escape");
    assert_eq!(s.ui.open, Open::Menu);
    let l = s.ui.scene(&s.g);
    assert!(!l.iter().filter_map(|e| e.target()).any(|t| matches!(t.1, Act::Menu(Menu::New | Menu::Go(Open::Files(_))))));
    // Nobody allowed the clock to stop.
    let t = s.now(); s.run(60); assert_eq!(s.now(), t + 60);
    press(&mut s, Menu::Go(Open::Help)); assert_eq!(s.ui.open, Open::Help);
    key(&mut s, "escape"); assert_eq!(s.ui.open, Open::None);
}
#[test]
fn a_game_is_saved_and_loaded_from_the_menu() {
    let mut s = field(); s.allow(ALL);
    let (tx, ty) = s.g.s.player.tile();
    put(&mut s, "steel-chest", 4, 4, 0);
    s.run(300);
    key(&mut s, "escape");
    let t = s.now(); s.run(600); assert_eq!(s.now(), t, "the menu stops the clock");
    press(&mut s, Menu::Go(Open::Files(true)));
    let f = s.ui.scene(&s.g).iter().filter_map(|e| e.target()).find(|t| t.1 == Act::Focus(Field::File)).unwrap().0;
    point(&mut s, (f.x + 5, f.y + 5)); typed(&mut s, "two chests"); key(&mut s, "enter");
    show(&mut s, "save");
    press(&mut s, Menu::Save);
    assert_eq!((s.ui.open, s.slots.len(), s.slots[0].name.as_str()), (Open::None, 1, "two chests"));
    put(&mut s, "steel-chest", 6, 4, 0); s.run(100);
    key(&mut s, "escape"); show(&mut s, "menu"); press(&mut s, Menu::Go(Open::Files(false))); show(&mut s, "load"); press(&mut s, Menu::File(0));
    assert_eq!(s.now(), t + 2);
    let chest = s.g.p.ent("steel-chest");
    assert!(s.g.s.world.at(tx + 4, ty + 4).map_or(false, |e| e.p == chest));
    assert!(s.g.s.world.at(tx + 6, ty + 4).is_none());
    assert_eq!((s.ui.open, s.slots.len()), (Open::None, 1));
    // Two clicks throw a save away.
    key(&mut s, "escape"); press(&mut s, Menu::Go(Open::Files(false))); press(&mut s, Menu::Drop(0)); assert_eq!(s.slots.len(), 1); press(&mut s, Menu::Drop(0)); assert_eq!(s.slots.len(), 0);
}
#[test]
fn a_loaded_game_goes_on_exactly_as_the_saved_one() {
    let mut s = field(); s.allow(ALL); s.run(50);
    s.keep("a", false); s.run(500); let a = s.save();
    s.event(&Event::Wait { ticks: 1 });
    key(&mut s, "escape"); press(&mut s, Menu::Go(Open::Files(false))); press(&mut s, Menu::File(0)); s.run(498);
    let state = |t: &str| serde_json::from_str::<serde_json::Value>(t).unwrap()["state"]["world"].to_string();
    assert!(state(&a) == state(&s.save()));
}
#[test]
fn saves_are_made_by_themselves_and_only_three_are_kept() {
    let mut s = field(); s.allow(ALL); s.run(36_000 * 4 + 10);
    let mut n: Vec<&str> = s.slots.iter().map(|x| x.name.as_str()).collect(); n.sort();
    assert_eq!(n, ["Autosave 1", "Autosave 2", "Autosave 3"]);
}
#[test]
fn a_new_world_is_made_in_its_window() {
    let mut s = field(); s.allow(ALL);
    key(&mut s, "escape"); press(&mut s, Menu::New);
    let first = s.ui.more.glimpse.clone().expect("a picture at once");
    show(&mut s, "world");
    let f = s.ui.scene(&s.g).iter().filter_map(|e| e.target()).find(|t| t.1 == Act::Focus(Field::Seed)).unwrap().0;
    point(&mut s, (f.x + 5, f.y + 5)); typed(&mut s, "77"); key(&mut s, "enter");
    assert!(s.ui.more.glimpse.as_ref().unwrap().runs != first.runs);
    press(&mut s, Menu::Preset(5)); show(&mut s, "world_rail");
    press(&mut s, Menu::Page(2)); show(&mut s, "world_enemies");
    press(&mut s, Menu::Switch(place("enemies.peaceful").unwrap()));
    press(&mut s, Menu::Page(1)); press(&mut s, Menu::Term(place("map.type").unwrap(), 2)); press(&mut s, Menu::Whole(true)); show(&mut s, "world_terrain");
    // The wheel moves a slider.
    let k = place("trees.coverage").unwrap(); let p = at(&s, Menu::Term(k, 3)); mv(&mut s, p); s.event(&Event::Scroll { up: true }); assert_eq!(s.ui.more.making.as_ref().unwrap().terms.0[k], 133);
    press(&mut s, Menu::Page(3)); show(&mut s, "world_more"); press(&mut s, Menu::Start);
    let t = &s.g.p.terms;
    assert_eq!((s.g.s.world.seed, s.now(), t.get("iron-ore.size"), t.get("enemies.peaceful"), t.get("map.type")), (77, 2, 300, 1, 2));
    assert!(s.g.p.combat.peace && !s.g.p.combat.settle);
    // The world remembers what it was made with.
    let text = s.save(); let b = Session::load(&text).unwrap(); assert_eq!(b.g.p.terms, s.g.p.terms);
}
#[test]
fn settings_change_the_world_the_way_they_say() {
    let base = include_str!("../data/base.json");
    let made = |set: &[(&str, u32)]| { let mut t = Terms::default(); for (k, v) in set { t.set(k, *v); } let p = millwright::proto::Protos::parse(&millwright::session::with_terms(base, &t)).unwrap(); let w = World::generate(&p, 5); (p, w) };
    let ore = |x: &(millwright::proto::Protos, World), id: &str| { let i = x.0.item(id); let v: Vec<u64> = x.1.ore.iter().filter(|o| o.n > 0 && o.item == i).map(|o| o.n as u64).collect(); (v.len() as u64, v.iter().sum::<u64>()) };
    let count = |x: &(millwright::proto::Protos, World), k: millwright::proto::Kind| x.1.ents.iter().flatten().filter(|e| x.0.ents[e.p as usize].kind == k).count();
    let wet = |x: &(millwright::proto::Protos, World)| x.1.water.iter().filter(|w| **w).count();
    use millwright::proto::Kind;
    let usual = made(&[]);
    let near = |a: u64, b: u64, pct: u64| assert!(a * 100 > b * (100 - pct) && a * 100 < b * (100 + pct), "{a} is not near {b}");
    let rich = made(&[("iron-ore.richness", 200)]); assert_eq!(ore(&rich, "iron-ore").0, ore(&usual, "iron-ore").0); near(ore(&rich, "iron-ore").1, 2 * ore(&usual, "iron-ore").1, 4);
    let wide = made(&[("copper-ore.size", 200)]); near(ore(&wide, "copper-ore").0, 2 * ore(&usual, "copper-ore").0, 12);
    let many = made(&[("coal.frequency", 200)]); near(ore(&many, "coal").0, 2 * ore(&usual, "coal").0, 20);
    let few = made(&[("stone.frequency", 33)]); assert!(ore(&few, "stone").0 * 2 < ore(&usual, "stone").0);
    assert_eq!(ore(&made(&[("uranium-ore.frequency", 0)]), "uranium-ore").0, 0);
    let oil = made(&[("crude-oil.richness", 300), ("crude-oil.size", 200)]); assert!(ore(&oil, "crude-oil").0 > ore(&usual, "crude-oil").0);
    let lakes: Vec<usize> = [17, 50, 100, 200, 600].iter().map(|v| wet(&made(&[("water.coverage", *v)]))).collect(); assert!(lakes.windows(2).all(|w| w[0] < w[1]), "{lakes:?}");
    let dry = wet(&made(&[("water.coverage", 0)])); assert!(dry > 500 && dry < 3000, "only the lake at the start: {dry}");
    let trees: Vec<usize> = [0, 25, 100, 400].iter().map(|v| count(&made(&[("trees.coverage", *v)]), Kind::Tree)).collect(); assert!(trees[0] == 0 && trees.windows(2).all(|w| w[0] < w[1]), "{trees:?}");
    let cliffs: Vec<usize> = [0, 50, 100, 300].iter().map(|v| count(&made(&[("cliffs.frequency", *v)]), Kind::Cliff)).collect(); assert!(cliffs[0] == 0 && cliffs.windows(2).all(|w| w[0] < w[1]), "{cliffs:?}");
    let nests = |x: &(millwright::proto::Protos, World)| count(x, Kind::Nest);
    assert!(nests(&made(&[("bases.frequency", 200)])) > nests(&usual) * 3 / 2); assert!(nests(&made(&[("bases.size", 200)])) > nests(&usual) * 3 / 2); assert_eq!(nests(&made(&[("bases.frequency", 0)])), 0);
    let far = made(&[("start.size", 300)]); let c = SIZE / 2; let least = far.1.ents.iter().flatten().filter(|e| far.0.ents[e.p as usize].kind == Kind::Nest).map(|e| isqrt(((e.x - c).pow(2) + (e.y - c).pow(2)) as i64)).min().unwrap(); assert!(least >= 450, "{least}");
    // A strip, and an island, have water all round.
    let strip = made(&[("map.height", 128)]); assert!((0..SIZE).all(|x| strip.1.is_water(x, c - 65) && strip.1.is_water(x, c + 64)) && !strip.1.is_water(c, c - 60));
    let island = made(&[("map.type", 2)]); assert!((0..SIZE).all(|x| island.1.is_water(x, c - 600)));
    let dear = made(&[("research.price", 4)]); let t = dear.0.techs.iter().position(|t| t.id == "logistics").unwrap(); assert_eq!(dear.0.techs[t].cost(0), 4 * usual.0.techs[t].cost(0));
}
#[test]
fn every_preset_stands_and_wrong_settings_are_refused() {
    for k in 0..PRESETS.len() {
        let t = Terms::preset(k); assert_eq!(t.which(), Some(k));
        let text = serde_json::to_string(&t).unwrap(); assert_eq!(serde_json::from_str::<Terms>(&text).unwrap(), t);
        let mut s = Session::new(&millwright::session::with_terms(include_str!("../data/base.json"), &t), 9).unwrap(); s.run(120);
        let (x, y) = s.g.s.player.tile(); assert!(!s.g.s.world.is_water(x, y), "{}", PRESETS[k].0);
    }
    assert!(serde_json::from_str::<Terms>("{\"iron.size\": 5}").is_err());
}
#[test]
fn up_to_four_quickbars_are_on_screen() {
    let mut s = field();
    key(&mut s, "escape"); press(&mut s, Menu::Go(Open::Settings)); press(&mut s, Menu::Rows(4)); show(&mut s, "settings");
    assert_eq!((0..4).map(|i| s.ui.shown_bar(i)).collect::<Vec<_>>(), [0, 1, 2, 3]);
    key(&mut s, "escape"); key(&mut s, "x");
    assert_eq!((0..4).map(|i| s.ui.shown_bar(i)).collect::<Vec<_>>(), [1, 2, 3, 0]);
    show(&mut s, "four_bars");
    let slots = |s: &Session| s.ui.scene(&s.g).iter().filter_map(|e| e.target()).filter(|t| matches!(t.1, Act::Quick(_))).count();
    assert_eq!(slots(&s), 40);
    key(&mut s, "escape"); press(&mut s, Menu::Go(Open::Settings)); press(&mut s, Menu::Rows(1)); assert_eq!(slots(&s), 10);
    press(&mut s, Menu::Opt(0)); key(&mut s, "escape"); show(&mut s, "one_bar");
    assert!(!s.ui.scene(&s.g).iter().filter_map(|e| e.target()).any(|t| t.1 == Act::Small));
}
