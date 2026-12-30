//! Looking at and planning in places the character is not at.
mod common;
use common::*;
use millwright::{session::*, ui::*, world::*};

fn go(s: &mut Session, x: i32, y: i32) { let t = s.g.s.player.tile(); s.ui.more.far = Some(((t.0 + x) * T + T / 2, (t.1 + y) * T + T / 2)); }
fn wheel(s: &mut Session, up: bool, n: u32) { for _ in 0..n { s.event(&Event::Scroll { up }); } }

#[test]
fn the_map_turns_into_the_world_and_back() {
    let mut s = field();
    put(&mut s, "assembling-machine-2", 60, 0, 0);
    let start = s.g.s.player.x;
    key(&mut s, "m"); assert!(s.ui.more.chart);
    // Walking keys move the view, not the character.
    s.event(&Event::KeyDown { key: "d".into() }); s.run(40); s.event(&Event::KeyUp { key: "d".into() }); s.run(5);
    assert!(s.ui.centre(&s.g).0 > start + 20 * T && s.g.s.player.x == start);
    go(&mut s, 60, 0); s.event(&Event::Move { x: 640, y: 360, ticks: 1 });
    show(&mut s, "map");
    wheel(&mut s, true, 12); assert!(!s.ui.more.chart && s.ui.afar());
    show(&mut s, "far");
    click(&mut s, &[], "left", 61, 1);
    assert!(matches!(s.ui.open, Open::Entity(_)), "a machine in sight opens from afar");
    show(&mut s, "far-window");
    key(&mut s, "e"); assert!(s.ui.afar());
    wheel(&mut s, false, 12); assert!(s.ui.more.chart);
    key(&mut s, "m"); assert!(!s.ui.afar() && s.ui.open == Open::None);
    s.event(&Event::KeyDown { key: "d".into() }); s.run(10); s.event(&Event::KeyUp { key: "d".into() });
    assert!(s.g.s.player.x > start);
}

#[test]
fn from_afar_the_hand_plans_and_the_right_button_marks() {
    let mut s = field();
    put(&mut s, "iron-chest", 70, 5, 0);
    hold(&mut s, "transport-belt"); let n = s.g.s.player.hand.n;
    key(&mut s, "m"); go(&mut s, 70, 0); wheel(&mut s, true, 9); go(&mut s, 70, 0);
    s.g.s.player.hand_dir = 1;
    drag(&mut s, &[], "left", &[(66, 0), (74, 0)]);
    assert_eq!((s.g.s.player.plans.ghosts.len(), s.g.s.player.hand.n), (9, n));
    key(&mut s, "q");
    drag(&mut s, &[], "right", &[(66, 0), (68, 0)]);
    assert_eq!(s.g.s.player.plans.ghosts.len(), 6);
    click(&mut s, &[], "right", 70, 5);
    assert_eq!(s.g.s.player.plans.decon.len(), 1);
    show(&mut s, "far-plans");
    // Nothing moves from afar.
    key(&mut s, "ctrl+z"); assert!(s.g.s.player.plans.decon.is_empty());
    click(&mut s, &["ctrl"], "left", 70, 5); assert!(s.g.messages.iter().any(|m| m.0.contains("from afar")));
}

#[test]
fn blueprints_and_planners_work_on_the_map_itself() {
    let mut s = field();
    for x in 0..4 { put(&mut s, "iron-chest", x - 5, 3, 0); }
    drag(&mut s, &["ctrl", "c"], "left", &[(-5, 3), (-2, 3)]);
    key(&mut s, "m"); go(&mut s, 40, 0); s.ui.map_zoom = 6;
    click(&mut s, &[], "left", 40, 5);
    assert_eq!((s.g.s.player.plans.ghosts.len(), s.ui.more.chart), (4, true));
    show(&mut s, "map-plans");
    key(&mut s, "q"); key(&mut s, "alt+d"); assert!(s.ui.more.chart, "the planner is taken without leaving the map");
    drag(&mut s, &[], "left", &[(35, 2), (45, 8)]);
    assert!(s.g.s.player.plans.ghosts.is_empty());
}

#[test]
fn what_no_radar_sees_shows_as_the_map_has_it() {
    let mut s = field();
    let e = put(&mut s, "iron-chest", 300, 0, 0);
    key(&mut s, "m"); go(&mut s, 300, 0); wheel(&mut s, true, 10); go(&mut s, 300, 0);
    click(&mut s, &[], "left", 300, 0); assert_eq!(s.ui.open, Open::None);
    assert!(!s.ui.touch(&s.g, e)); show(&mut s, "far-fog");
}
