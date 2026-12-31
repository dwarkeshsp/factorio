//! Alerts: signs beside the shortcut bar for what goes wrong anywhere, gone again some seconds after the last time it happened.
//!
//! Anything can raise one with `Game::alarm(x, y, kind)`, in world units, as often as it likes: the same spot counts once.
//! Speakers raise their own with `Game::notice`.
use crate::circuits::Sig;
use crate::gfx::*;
use crate::hud::*;
use crate::plans::{tile, untile};
use crate::sim::Game;
use crate::view::Sprites;
use crate::ui::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Alarm { Destroyed, Attacked, NoAmmo, Firing, NoMaterial, NoBuilders, NoRepair, NoStorage, NoBerth, NoFuel, NoPath, Overlong, Custom }
/// Every kind: what it is called in the settings, what it says of one place, what of several, and how many seconds it lasts.
pub const KINDS: [(Alarm, &str, &str, &str, u64); 13] = [
    (Alarm::Destroyed, "Building destroyed", "A building was destroyed", "{} buildings were destroyed", 30),
    (Alarm::Attacked, "Building under attack", "A building is under attack", "{} buildings are under attack", 10),
    (Alarm::NoAmmo, "Turret out of ammunition", "A turret is out of ammunition", "{} turrets are out of ammunition", 10),
    (Alarm::Firing, "Turret fighting", "A turret is fighting enemies", "{} turrets are fighting enemies", 5),
    (Alarm::NoMaterial, "Missing building material", "A plan is missing its material", "{} plans are missing their material", 10),
    (Alarm::NoBuilders, "Missing construction robots", "A plan has no construction robot to see to it", "{} plans have no construction robots to see to them", 10),
    (Alarm::NoRepair, "Missing repair packs", "A damaged building waits for a repair pack", "{} damaged buildings wait for repair packs", 10),
    (Alarm::NoStorage, "Storage full", "Robots have nowhere to put things: they need a storage chest with room", "Robots have nowhere to put things: they need a storage chest with room", 5),
    (Alarm::NoBerth, "Roboport full", "A robot finds no room in a roboport", "{} robots find no room in a roboport", 5),
    (Alarm::NoFuel, "Train out of fuel", "A train is out of fuel", "{} trains are out of fuel", 5),
    (Alarm::NoPath, "Train without a way", "A train has no way to its stop", "{} trains have no way to their stops", 5),
    (Alarm::Overlong, "Pipeline too long", "A pipeline is too long to flow", "{} pipelines are too long to flow", 10),
    (Alarm::Custom, "Speakers", "", "", 10),
];
/// So many places of a kind are kept at most.
const MOST: usize = 200;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    /// For each kind the tiles it was seen at, and when last.
    at: BTreeMap<u8, BTreeMap<u32, u64>>,
    /// What speakers say, by their tile, with the picture they show.
    said: BTreeMap<u32, (Option<Sig>, String)>,
    /// Kinds that do not show, a bit each.
    pub off: u32,
}
/// Turrets that fight are not worth a sign unless it is asked for.
impl Default for Alerts { fn default() -> Alerts { Alerts { at: Default::default(), said: Default::default(), off: 1 << Alarm::Firing as u32 } } }
impl Alerts {
    pub fn count(&self, a: Alarm) -> usize { self.at.get(&(a as u8)).map_or(0, |m| m.len()) }
    /// The places of a kind, in tiles, the latest first.
    pub fn places(&self, a: Alarm) -> Vec<(i32, i32)> { let mut v: Vec<(u64, u32)> = self.at.get(&(a as u8)).into_iter().flatten().map(|(k, t)| (*t, *k)).collect(); v.sort_by_key(|q| (std::cmp::Reverse(q.0), q.1)); v.into_iter().map(|q| untile(q.1)).collect() }
    /// What speakers say, each message once with all the places it comes from.
    pub fn spoken(&self) -> Vec<((Option<Sig>, String), Vec<(i32, i32)>)> {
        let mut v: Vec<((Option<Sig>, String), Vec<(i32, i32)>)> = vec![];
        for (k, q) in &self.said { match v.iter_mut().find(|x| x.0 == *q) { Some(x) => x.1.push(untile(*k)), None => v.push((q.clone(), vec![untile(*k)])) } }
        v
    }
    pub fn shows(&self, a: Alarm) -> bool { self.off >> a as u8 & 1 == 0 }
}

impl Game {
    /// Note trouble at a point of the world.
    pub fn alarm(&mut self, x: i32, y: i32, a: Alarm) {
        let (x, y) = (x.div_euclid(T), y.div_euclid(T));
        if World::ix(x, y).is_none() { return; }
        let t = self.s.world.tick;
        let m = self.s.alerts.at.entry(a as u8).or_default();
        if m.len() < MOST || m.contains_key(&tile(x, y)) { m.insert(tile(x, y), t); }
    }
    /// What a speaker says, with a picture beside it.
    pub fn notice(&mut self, x: i32, y: i32, icon: Option<Sig>, text: &str) { self.alarm(x, y, Alarm::Custom); let k = (x.div_euclid(T), y.div_euclid(T)); if World::ix(k.0, k.1).is_some() { self.s.alerts.said.insert(tile(k.0, k.1), (icon, text.chars().take(120).collect())); } }
    pub fn alerts_tick(&mut self) {
        let t = self.s.world.tick;
        if t % 30 != 0 { return; }
        for (id, icon, text, _) in self.speaker_alerts() { if let Some((x, y)) = self.s.world.get(id).map(|e| e.mid()) { self.notice(x, y, icon, &text); } }
        let l = &mut self.s.alerts;
        for (a, _, _, _, s) in KINDS { if let Some(m) = l.at.get_mut(&(a as u8)) { m.retain(|_, q| t < *q + s * 60); } }
        l.at.retain(|_, m| !m.is_empty());
        let c = l.at.get(&(Alarm::Custom as u8));
        l.said.retain(|k, _| c.map_or(false, |m| m.contains_key(k)));
        // Pipelines that are too long.
        if t % 300 == 0 { let v: Vec<(i32, i32)> = self.layout.segs.iter().filter(|s| s.long).map(|s| ((s.span[0] + s.span[2]) * T / 2, (s.span[1] + s.span[3]) * T / 2)).collect(); for (x, y) in v { self.alarm(x, y, Alarm::Overlong); } }
    }
}

const S: i32 = 40;
impl Ui {
    /// The signs that are up now: a speaker's stand for themselves.
    fn signs(&self, g: &Game) -> Vec<(Alarm, usize)> { let l = &g.s.alerts; KINDS.iter().filter(|k| l.shows(k.0)).flat_map(|k| { let n = if k.0 == Alarm::Custom { l.spoken().len().min(7) } else { (l.count(k.0) > 0) as usize }; (0..n).map(move |i| (k.0, i)) }).collect() }
    /// The row of signs above the gun rack, and the window to choose which show.
    pub fn alert_row(&self, g: &Game, v: &mut Vec<Elem>) {
        let list = self.signs(g);
        let (x, y) = (self.w - 8, self.h - 2 * (S + 2) - 60);
        for (k, (a, i)) in list.iter().enumerate() { v.push(Elem::Area { r: R::new(x - (k as i32 % 7 + 1) * (S + 2), y - k as i32 / 7 * (S + 2), S, S), act: Act::Alert(*a, *i) }); }
        if self.more.alerts {
            let (x, y) = (self.w - 530, 6);
            v.push(Elem::Panel { r: R::new(x, y, 310, 60 + KINDS.len() as i32 * 27), title: "Alerts to show".into() });
            v.push(Elem::Button { r: R::new(x + 278, y + 6, 22, 22), text: "x".into(), act: Act::Do(Glyph::Alerts), on: true });
            for (k, q) in KINDS.iter().enumerate() { v.push(Elem::Tab { r: R::new(x + 12, y + 44 + k as i32 * 27, 286, 25), text: format!("{}: {}", q.1, if g.s.alerts.shows(q.0) { "on" } else { "off" }), act: Act::AlertOn(q.0), on: g.s.alerts.shows(q.0) }); }
        }
    }
    /// A click on a sign goes to look at its place, and with each further click at the next. The right button hides that kind.
    pub fn alert_click(&mut self, g: &mut Game, a: Alarm, i: usize, right: bool) {
        if right { g.s.alerts.off |= 1 << a as u8; g.say(format!("No longer shown: {}. The bell under the small map brings it back", KINDS[a as usize].1.to_lowercase())); return; }
        let l = places(g, a, i);
        if l.is_empty() { return; }
        let k = self.more.next_alert % l.len(); self.more.next_alert += 1;
        self.look_at(g, l[k].0 * T + T / 2, l[k].1 * T + T / 2);
    }
    /// The sign the pointer is on.
    fn pointed(&self, g: &Game) -> Option<(Alarm, usize)> { let mut v = vec![]; self.alert_row(g, &mut v); v.iter().find_map(|e| match e { Elem::Area { r, act: Act::Alert(a, i) } if r.has(self.mouse) => Some((*a, *i)), _ => None }) }
}

/// Where the trouble is that a sign stands for.
fn places(g: &Game, a: Alarm, i: usize) -> Vec<(i32, i32)> { if a == Alarm::Custom { g.s.alerts.spoken().into_iter().nth(i).map_or(vec![], |q| q.1) } else { g.s.alerts.places(a) } }

/// One sign, `s` pixels wide.
pub fn sign(cv: &mut Canvas, sp: &mut Sprites, g: &Game, a: Alarm, i: usize, x: i32, y: i32, s: i32) {
    let u = s as f32; let (fx, fy) = (x as f32, y as f32);
    let red = matches!(a, Alarm::Destroyed | Alarm::Attacked | Alarm::NoAmmo | Alarm::Firing);
    let c = if red { rgb(0xd23a2c) } else { rgb(0xd9a52f) };
    // A triangle of light, with a picture of what it is about.
    let at = |a: f32, b: f32| (fx + a * u, fy + b * u);
    for (w, c) in [(0.16, rgb(0x14100f)), (0.08, c)] { let p = [at(0.5, 0.08), at(0.94, 0.88), at(0.06, 0.88), at(0.5, 0.08)]; for q in p.windows(2) { cv.line(q[0].0, q[0].1, q[1].0, q[1].1, w * u, c); } }
    for k in 0..(s * 7 / 10) { let half = k * 5 / 9; cv.rect(x + s / 2 - half, y + s * 2 / 10 + k, half * 2, 1, [30, 20, 16, 235]); }
    let mut l = |p: &[(f32, f32)], c: C| for q in p.windows(2) { let (m, n) = (at(q[0].0, q[0].1), at(q[1].0, q[1].1)); cv.line(m.0, m.1, n.0, n.1, 0.07 * u, c); };
    let w = rgb(0xf2eee6);
    match a {
        Alarm::Destroyed => { l(&[(0.36, 0.5), (0.64, 0.78)], w); l(&[(0.64, 0.5), (0.36, 0.78)], w); }
        Alarm::Attacked => { l(&[(0.5, 0.36), (0.5, 0.62)], w); l(&[(0.5, 0.74), (0.5, 0.77)], w); }
        Alarm::NoAmmo => for k in [0.38, 0.5, 0.62] { l(&[(k, 0.56), (k, 0.78)], rgb(0xffd75a)); },
        Alarm::Firing => { l(&[(0.34, 0.7), (0.56, 0.7)], w); l(&[(0.6, 0.7), (0.74, 0.62)], rgb(0xffb040)); l(&[(0.6, 0.7), (0.74, 0.78)], rgb(0xffb040)); }
        Alarm::NoMaterial => l(&[(0.36, 0.54), (0.64, 0.54), (0.64, 0.78), (0.36, 0.78), (0.36, 0.54)], rgb(0x7cc4ff)),
        Alarm::NoBuilders | Alarm::NoBerth => { l(&[(0.34, 0.56), (0.66, 0.78)], w); l(&[(0.66, 0.56), (0.34, 0.78)], w); l(&[(0.45, 0.67), (0.55, 0.67)], if a == Alarm::NoBerth { rgb(0xf0786a) } else { rgb(0xffd75a) }); }
        Alarm::NoRepair => { l(&[(0.5, 0.5), (0.5, 0.8)], rgb(0x7fd98f)); l(&[(0.35, 0.65), (0.65, 0.65)], rgb(0x7fd98f)); }
        Alarm::NoStorage => { l(&[(0.34, 0.6), (0.34, 0.78), (0.66, 0.78), (0.66, 0.6)], w); l(&[(0.5, 0.44), (0.5, 0.66)], rgb(0xf0786a)); }
        Alarm::NoFuel => l(&[(0.5, 0.44), (0.4, 0.62), (0.42, 0.78), (0.58, 0.78), (0.6, 0.62), (0.5, 0.44)], rgb(0xffb040)),
        Alarm::NoPath => { l(&[(0.4, 0.5), (0.34, 0.8)], w); l(&[(0.6, 0.5), (0.66, 0.8)], w); l(&[(0.38, 0.64), (0.62, 0.64)], rgb(0xf0786a)); }
        Alarm::Overlong => { l(&[(0.28, 0.68), (0.72, 0.68)], rgb(0x7cc4ff)); l(&[(0.5, 0.56), (0.5, 0.8)], rgb(0xf0786a)); }
        Alarm::Custom => if let Some(q) = g.s.alerts.spoken().into_iter().nth(i).and_then(|q| q.0 .0) { let k = s * 4 / 10; crate::circuit_draw::sign(cv, sp, &g.p, q, x + (s - k) / 2, y + s * 45 / 100, k); } else { l(&[(0.4, 0.6), (0.5, 0.6), (0.6, 0.5), (0.6, 0.8), (0.5, 0.7), (0.4, 0.7), (0.4, 0.6)], w); },
    }
}

/// Draw a sign of the row, with how many places it stands for.
pub fn back(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui, r: &R, a: Alarm, i: usize) {
    cv.rect(r.x, r.y, r.w, r.h, if r.has(ui.mouse) { rgb(0x3b464f) } else { [30, 36, 42, 235] }); cv.frame(r.x, r.y, r.w, r.h, 1, EDGE);
    if a != Alarm::Destroyed || g.s.world.tick / 20 % 3 > 0 { sign(cv, sp, g, a, i, r.x + 2, r.y, r.w - 4); }
    let n = places(g, a, i).len();
    if n > 1 { let t = n.to_string(); let w = cv.text_width(&t, 12, true); cv.text_o(r.x + r.w - w - 3, r.y + r.h - 17, &t, 12, TEXT); }
}

/// Over everything: the words of the sign under the pointer, and arrows at the edges of the screen towards its places.
pub fn point(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let Some((a, i)) = ui.pointed(g) else { return };
    let l = places(g, a, i);
    let k = &KINDS[a as usize];
    let mut t = if a == Alarm::Custom { g.s.alerts.spoken().into_iter().nth(i).map(|q| q.0 .1).filter(|t| !t.is_empty()).unwrap_or("A speaker raises an alert".into()) } else if l.len() == 1 { k.2.to_string() } else { k.3.replace("{}", &l.len().to_string()) };
    t += ".  Click: go and look.  Right-click: stop showing these";
    for q in l.iter().take(40) {
        let (x, y) = ui.to_screen(g, q.0 * T + T / 2, q.1 * T + T / 2);
        if (0..ui.w).contains(&x) && (0..ui.h).contains(&y) { cv.frame(x - 16, y - 16, 32, 32, 2, rgb(0xffd75a)); continue; }
        // Where the line from the middle to the place leaves the screen.
        let (dx, dy) = ((x - ui.w / 2) as f32, (y - ui.h / 2) as f32);
        let f = ((ui.w / 2 - 26) as f32 / dx.abs().max(1.0)).min((ui.h / 2 - 26) as f32 / dy.abs().max(1.0));
        let (ex, ey, d) = (ui.w as f32 / 2.0 + dx * f, ui.h as f32 / 2.0 + dy * f, (dx * dx + dy * dy).sqrt());
        let (ux, uy) = (dx / d * 14.0, dy / d * 14.0);
        for (w, c) in [(8.0, rgb(0x14100f)), (4.0, rgb(0xffd75a))] { cv.line(ex - ux, ey - uy, ex + ux, ey + uy, w, c); for s in [-1.0, 1.0] { cv.line(ex + ux, ey + uy, ex + ux * 0.2 - uy * 0.6 * s, ey + uy * 0.2 + ux * 0.6 * s, w, c); } }
    }
    let _ = sp;
    let w = cv.text_width(&t, 12, true) + 16; let (x, y) = (ui.w - w - 8, ui.mouse.1 - 44);
    cv.rect(x - 1, y - 1, w + 2, 26, ACCENT); cv.rect(x, y, w, 24, rgb(0x1b2025)); cv.text(x + 8, y + 3, &t, 12, true, TEXT);
}

/// Dots for the maps: those of the sign under the pointer are large.
pub fn dots(g: &Game, ui: Option<&Ui>) -> Vec<((i32, i32), C, i32)> {
    let big = ui.and_then(|u| u.pointed(g)).map(|q| q.0);
    if big.is_none() && g.s.world.tick / 20 % 2 == 1 { return vec![]; }
    KINDS.iter().filter(|k| g.s.alerts.shows(k.0) && (k.0 != Alarm::Custom || big == Some(k.0))).flat_map(|k| g.s.alerts.places(k.0).into_iter().map(|q| (q, if matches!(k.0, Alarm::Destroyed | Alarm::Attacked | Alarm::Firing) { rgb(0xff3020) } else { rgb(0xffc832) }, if big == Some(k.0) { 13 } else { 7 })).collect::<Vec<_>>()).collect()
}
