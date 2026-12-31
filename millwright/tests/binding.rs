//! Controls put on other keys, in the settings.
mod common;
use common::*;
use millwright::{binding::*, menu::*, plans::Tool, session::*, ui::*};

fn open(s: &mut Session) { key(s, "escape"); for o in [Open::Settings, Open::Keys] { press(s, |a| a == Act::Menu(Menu::Go(o)), false); } }
fn of(name: &str) -> usize { CONTROLS.iter().position(|c| c.0 == name).unwrap() }
fn put_on(s: &mut Session, name: &str, k: &str) { let i = of(name); while !s.ui.scene(&s.g).iter().filter_map(|e| e.target()).any(|t| t.1 == Act::Menu(Menu::Key(i))) { s.event(&Event::Scroll { up: false }); } press(s, |a| a == Act::Menu(Menu::Key(i)), false); key(s, k); }

#[test]
fn a_control_moves_to_another_key_and_leaves_its_own() {
    let mut s = field();
    open(&mut s); show(&mut s, "keys");
    put_on(&mut s, "Technologies", "j"); put_on(&mut s, "New blueprint", "ctrl+shift+n"); show(&mut s, "keys2");
    key(&mut s, "escape");
    key(&mut s, "t"); assert_eq!(s.ui.open, Open::None);
    key(&mut s, "j"); assert_eq!(s.ui.open, Open::Tech); key(&mut s, "j");
    key(&mut s, "alt+b"); assert!(s.g.s.player.tool == Tool::None && s.ui.alt, "and Alt with it does not switch the labels");
    key(&mut s, "ctrl+shift+n"); assert_ne!(s.g.s.player.tool, Tool::None);
    assert!(!s.ui.ctrl && !s.ui.shift && !s.ui.alt_down);
    key(&mut s, "q");
    // A usual key can be put back, or all of them at once.
    open(&mut s); press(&mut s, |a| a == Act::Menu(Menu::Usual), false); key(&mut s, "escape");
    key(&mut s, "t"); assert_eq!(s.ui.open, Open::Tech);
}
#[test]
fn walking_on_other_keys_starts_and_stops_with_them() {
    let mut s = field();
    open(&mut s); put_on(&mut s, "Walk right", "l"); key(&mut s, "escape");
    let x = s.g.s.player.x;
    s.event(&Event::KeyDown { key: "l".into() }); s.run(30); let far = s.g.s.player.x; assert!(far > x && s.ui.open == Open::None);
    s.event(&Event::KeyUp { key: "l".into() }); s.run(5); let stop = s.g.s.player.x; s.run(30); assert_eq!(s.g.s.player.x, stop);
    s.event(&Event::KeyDown { key: "shift".into() }); s.event(&Event::KeyDown { key: "l".into() }); s.run(30); assert!(s.g.s.player.x > stop, "with Shift down too");
    s.event(&Event::KeyUp { key: "l".into() }); s.event(&Event::KeyUp { key: "shift".into() });
    s.event(&Event::KeyDown { key: "d".into() }); let now = s.g.s.player.x; s.run(30); assert_eq!(s.g.s.player.x, now);
}
#[test]
fn a_control_can_have_no_key_and_typing_goes_by_the_letters() {
    let mut s = field();
    open(&mut s); press(&mut s, |a| a == Act::Menu(Menu::Key(of("Walk up"))), true); put_on(&mut s, "Production", "u"); key(&mut s, "escape");
    let y = s.g.s.player.y; s.event(&Event::KeyDown { key: "w".into() }); s.run(30); s.event(&Event::KeyUp { key: "w".into() }); assert_eq!(s.g.s.player.y, y);
    key(&mut s, "u"); assert_eq!(s.ui.open, Open::Stats);
    key(&mut s, "ctrl+f"); word(&mut s, "pump w"); assert_eq!(s.ui.search, "pump w");
}
#[test]
fn keys_go_along_into_another_game_and_a_save() {
    let mut s = field(); s.allow(Host { saves: true, worlds: true, pause: true });
    open(&mut s); put_on(&mut s, "Map", "n");
    key(&mut s, "escape"); key(&mut s, "escape"); press(&mut s, |a| a == Act::Menu(Menu::New), false); press(&mut s, |a| a == Act::Menu(Menu::Start), false);
    key(&mut s, "n"); assert!(s.ui.more.chart);
    let mut t = Session::load(&s.save()).unwrap(); key(&mut t, "n"); assert!(!t.ui.more.chart);
}
#[test]
fn f9_goes_back_to_the_usual_zoom_and_alt_y_takes_the_discharge_remote() {
    let mut s = field(); let z = s.ui.zoom;
    for _ in 0..3 { s.event(&Event::Scroll { up: false }); } assert_ne!(s.ui.zoom, z);
    key(&mut s, "f9"); assert_eq!(s.ui.zoom, z); key(&mut s, "shift+f9"); assert!(s.ui.zoom > z); key(&mut s, "f9");
    s.g.messages.clear(); key(&mut s, "alt+y"); assert_eq!(s.g.s.player.tool, Tool::Zap);
}
