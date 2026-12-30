//! The shortcut bar: what is on it, and the list that hides buttons and orders them.
mod common;
use common::*;
use millwright::{session::*, strip::*, ui::*};

fn bar(s: &Session) -> Vec<Glyph> { s.ui.scene(&s.g).iter().filter_map(|e| e.target()).filter_map(|t| match t.1 { Act::Do(g) if t.0.y > 480 && t.0.x > 850 => Some(g), _ => None }).collect() }
fn at(s: &Session, a: Strip) -> (i32, i32) { let r = s.ui.scene(&s.g).iter().filter_map(|e| e.target()).find(|t| t.1 == Act::Strip(a)).unwrap_or_else(|| panic!("no {a:?}")).0; (r.x + r.w / 2, r.y + r.h / 2) }
fn mv(s: &mut Session, p: (i32, i32)) { s.event(&Event::Move { x: p.0, y: p.1, ticks: 1 }); }
fn point(s: &mut Session, a: Strip) { let p = at(s, a); mv(s, p); s.event(&Event::Down { button: "left".into() }); s.run(1); s.event(&Event::Up { button: "left".into() }); s.run(1); }

#[test]
fn eleven_buttons_at_first_and_the_rest_with_their_research() {
    let mut s = field();
    for t in ["circuit-network", "logistic-robotics", "artillery"] { let k = s.g.p.techs.iter().position(|x| x.id == t).unwrap(); s.g.s.research.done[k] = false; }
    let few = bar(&s);
    assert_eq!(few[..11], STRIP[..11].iter().map(|x| x.0).collect::<Vec<_>>()[..]);
    assert!(!few.contains(&Glyph::RedWire) && !few.contains(&Glyph::Logi) && !few.contains(&Glyph::Artillery));
    s.g.s.research.done.iter_mut().for_each(|x| *x = true);
    let many = bar(&s);
    for g in [Glyph::CopperWire, Glyph::RedWire, Glyph::GreenWire, Glyph::Logi, Glyph::Artillery] { assert!(many.contains(&g), "{g:?}"); }
    show(&mut s, "strip");
}
#[test]
fn buttons_are_hidden_and_dragged_to_another_place() {
    let mut s = field();
    s.g.s.research.done.iter_mut().for_each(|x| *x = true);
    point(&mut s, Strip::List);
    show(&mut s, "strip-list");
    // Off with the sixth, paste.
    point(&mut s, Strip::Show(5));
    assert!(!bar(&s).contains(&Glyph::Paste));
    // The blueprint button, eighth, dragged to the top by its ridges.
    let (a, b) = (at(&s, Strip::Grab(7)), at(&s, Strip::Grab(0)));
    mv(&mut s, a); s.event(&Event::Down { button: "left".into() }); s.run(1); mv(&mut s, b); show(&mut s, "strip-drag"); s.event(&Event::Up { button: "left".into() }); s.run(1);
    mv(&mut s, a);
    assert_eq!(bar(&s)[..3], [Glyph::Print, Glyph::Info, Glyph::Undo]);
    // Kept in a saved game.
    let mut t = Session::load(&s.save()).unwrap();
    assert_eq!(bar(&t), bar(&s));
    point(&mut t, Strip::Usual);
    assert_eq!(bar(&t)[..6], STRIP[..6].iter().map(|x| x.0).collect::<Vec<_>>()[..]);
    key(&mut t, "escape");
    assert!(!t.ui.more.strip_open && t.ui.open == Open::None);
}
#[test]
fn new_buttons_do_their_work() {
    let mut s = field();
    s.g.s.research.done.iter_mut().for_each(|x| *x = true);
    let (on, books) = (s.g.s.player.logi.on, s.g.s.player.plans.shelf.len());
    for g in [Glyph::Logi, Glyph::Import, Glyph::Book] {
        let r = s.ui.scene(&s.g).iter().filter_map(|e| e.target()).find(|t| t.1 == Act::Do(g)).unwrap().0;
        mv(&mut s, (r.x + 9, r.y + 9)); s.event(&Event::Down { button: "left".into() }); s.run(1); s.event(&Event::Up { button: "left".into() }); s.run(1);
        match g { Glyph::Logi => assert_ne!(s.g.s.player.logi.on, on), Glyph::Import => assert_eq!(s.ui.open, Open::Strings), _ => assert!(s.ui.open == Open::Library && s.g.s.player.plans.shelf.len() == books + 1) }
    }
}
#[test]
fn the_list_of_controls_fits_on_its_three_pages() {
    let mut s = field();
    s.ui.show(Open::Help);
    for k in 0..3 { s.ui.more.help = k; show(&mut s, &format!("help{k}")); for e in s.ui.scene(&s.g) { if let Elem::Label { x, y, text, .. } = e { if y > 60 && y < 630 && x == 516 { assert!(text.len() < 95, "{text}"); } } } }
}
