//! Seeing and planning from afar: the map, and the world close up at a place the character is not at.
use crate::gfx::*;
use crate::plans::*;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::world::*;

/// Areas this many tiles across are in sight or not as a whole.
const AREA: i32 = 32;
/// Pixels to a tile on the map at most; closer up the world itself is shown.
pub const CHART: i32 = 10;
/// The first of `ZOOMS` that is closer than the map.
const NEAR: usize = 2;

impl Game {
    /// Places with sight around them, in tiles: the character, working radars and roboports.
    pub fn eyes(&self) -> Vec<(i32, i32, i32)> {
        let q = self.s.player.tile();
        let mut v = vec![(q.0, q.1, 96)];
        v.extend(self.guns.1.iter().filter_map(|i| self.s.world.get(*i)).filter(|e| self.p.ents[e.p as usize].kind == Kind::Radar && e.status == Status::Working).map(|e| (e.x + 1, e.y + 1, 112)));
        v.extend(self.s.garage.cars.iter().map(|c| (c.x.div_euclid(T), c.y.div_euclid(T), 96)));
        v.extend(self.yard.spots.values().filter_map(|s| s.first()).map(|s| (s.x.div_euclid(T), s.y.div_euclid(T), 48)));
        v.extend(self.layout.robots.ports.iter().map(|o| (o.cx / 2, o.cy / 2, 48)));
        v
    }
}
/// Can this place be seen as it is now, not only as the map remembers it?
pub fn seen(eyes: &[(i32, i32, i32)], x: i32, y: i32) -> bool {
    let (x, y) = (x.div_euclid(AREA) * AREA + AREA / 2, y.div_euclid(AREA) * AREA + AREA / 2);
    eyes.iter().any(|e| (e.0 - x).abs() <= e.2 && (e.1 - y).abs() <= e.2)
}

impl Ui {
    /// The point of the world in the middle of the screen.
    pub fn centre(&self, g: &Game) -> (i32, i32) { self.more.far.unwrap_or_else(|| g.eye()) }
    /// Looking at a place from afar, on the map or close up.
    pub fn afar(&self) -> bool { self.more.far.is_some() }
    /// Can this be opened, set and turned: within reach, or from afar where it can be seen.
    pub fn touch(&self, g: &Game, id: u32) -> bool { if !self.afar() { return g.in_reach(id); } g.s.world.get(id).map_or(false, |e| seen(&g.eyes(), e.x, e.y)) }
    /// Go and look at a place, as it is if it can be seen, else on the map.
    pub fn look_at(&mut self, g: &Game, x: i32, y: i32) {
        if seen(&g.eyes(), x.div_euclid(T), y.div_euclid(T)) { self.zoom = self.zoom.max(NEAR + 1); self.more.chart = false; } else { self.more.chart = true; self.map_zoom = CHART / 2; }
        self.show(Open::None);
        self.more.far = Some((x, y));
    }
    /// Open the map, or leave it and any place looked at from afar.
    pub fn toggle_map(&mut self, g: &Game) { let on = self.afar(); self.show(Open::None); self.more.chart = !on; self.more.far = if on { None } else { Some((g.s.player.x, g.s.player.y)) }; }
    /// Move the view by pixels.
    pub fn pan_view(&mut self, dx: i32, dy: i32) { let z = self.scale(); if let Some(c) = &mut self.more.far { *c = ((c.0 - dx * T / z).clamp(0, SIZE * T), (c.1 - dy * T / z).clamp(0, SIZE * T)); } }
    /// Zoom while looking from afar, about the spot under the mouse. The map turns into the world itself when close enough.
    pub fn zoom_afar(&mut self, g: &Game, up: bool) {
        let (at, chart) = (self.to_world(g, self.mouse), self.more.chart);
        if chart { if up && self.map_zoom == CHART { self.more.chart = false; self.zoom = NEAR; } else { self.map_zoom = (self.map_zoom + if up { 1 } else { -1 }).clamp(1, CHART); } }
        else if !up && self.zoom <= NEAR { self.more.chart = true; self.map_zoom = CHART; }
        else { self.zoom = if up { (self.zoom + 1).min(ZOOMS.len() - 1) } else { self.zoom - 1 }; }
        let now = self.to_world(g, self.mouse);
        if let Some(c) = &mut self.more.far { *c = ((c.0 + at.0 - now.0).clamp(0, SIZE * T), (c.1 + at.1 - now.1).clamp(0, SIZE * T)); }
    }
    /// Is there something in the hand that works on the map?
    pub fn plans_on_map(&self, g: &Game) -> bool { g.s.player.tool != Tool::None || g.track_in_hand().is_some() || g.ghost().is_some() || g.paver().is_some() }
    /// A click on the world from afar, with nothing in the hand that was dealt with before. Only plans, marks and settings change from here.
    pub fn click_afar(&mut self, g: &mut Game, right: bool) {
        let (ax, ay) = g.s.player.aim;
        let id = g.entity_under(ax, ay);
        if right { self.sweep = Some(Sweep::Mark { last: 0 }); self.mark_afar(g); return; }
        let kind = g.s.world.get(id).map(|e| g.p.ents[e.p as usize].kind);
        if self.ctrl && kind.is_some() { g.say("Things can't be moved from afar"); return; }
        if id != 0 && !self.touch(g, id) { g.say("Nothing here can see this place: it takes a radar"); return; }
        if kind == Some(Kind::Pole) { self.show(Open::Power(id)); } else if kind.map_or(false, |k| openable(k) || holds_fluid(k)) { self.show(Open::Entity(id)); } else { self.panning = Some(self.mouse); }
    }
    /// Things don't move from afar, so nothing that would hand some to the character works there.
    pub fn held_back(&self, g: &mut Game, id: u32) -> bool {
        if !self.afar() || g.in_reach(id) { return false; }
        let full = g.s.world.get(id).map_or(false, |e| e.slots.iter().chain(&e.out).any(|s| s.n > 0));
        if full { g.say("There are things in it: the recipe can only be changed from close by"); }
        full
    }
    /// From afar the right button takes plans away and marks what stands there for removal.
    pub fn mark_afar(&mut self, g: &mut Game) {
        let t = (g.s.player.aim.0.div_euclid(T), g.s.player.aim.1.div_euclid(T));
        if g.s.player.plans.ghost_at(t.0, t.1).is_some() || matches!(g.s.player.plans.wish(t.0, t.1), Wish::Lay(_)) { g.unplan(t.0, t.1); return; }
        let id = g.s.world.id_at(t.0, t.1);
        let Some(Sweep::Mark { last }) = self.sweep else { return };
        if id != 0 && id != last { self.sweep = Some(Sweep::Mark { last: id }); g.mark_one(id); }
    }
}

/// What the map shows of plans, marks and the tool in the hand.
pub fn chart(cv: &mut Canvas, g: &Game, ui: &Ui) {
    let z = ui.map_zoom;
    let l = &g.s.player.plans;
    let at = |x: i32, y: i32| ui.to_screen(g, x * T, y * T);
    let part = |cv: &mut Canvas, p: Id, x: i32, y: i32, dir: u8, c: C| { let (w, h) = World::dims(&g.p, p, dir); let q = at(x, y); cv.rect(q.0, q.1, w * z, h * z, c); };
    for (t, _) in &l.floors { let q = untile(*t); let q = at(q.0, q.1); cv.rect(q.0, q.1, z, z, [110, 160, 220, 130]); }
    for o in l.ghosts.values() { part(cv, o.p, o.x, o.y, o.dir, [111, 183, 255, 210]); }
    for id in l.decon.keys() { if let Some(e) = g.s.world.get(*id) { let q = at(e.x, e.y); cv.frame(q.0 - 1, q.1 - 1, e.w * z + 2, e.h * z + 2, 1, rgb(0xf0453a)); } }
    for id in l.upgrade.keys() { if let Some(e) = g.s.world.get(*id) { let q = at(e.x, e.y); cv.frame(q.0 - 1, q.1 - 1, e.w * z + 2, e.h * z + 2, 1, rgb(0x58f08a)); } }
    let a = (g.s.player.aim.0.div_euclid(T), g.s.player.aim.1.div_euclid(T));
    let fit = |f: Fit| match f { Fit::Free | Fit::Swap => [88, 240, 138, 200], Fit::Same => [88, 160, 255, 200], Fit::Wild | Fit::Fill | Fit::Turn if ui.shift => [255, 215, 90, 200], _ => [255, 58, 42, 200] };
    if let Some((from, _)) = ui.select { let (p, q) = (at(from.0.min(a.0), from.1.min(a.1)), at(from.0.max(a.0) + 1, from.1.max(a.1) + 1)); cv.frame(p.0, p.1, q.0 - p.0, q.1 - p.1, 2, rgb(0xffd75a)); }
    else if let Some(pr) = g.held_print() {
        let (x, y) = match ui.sweep { Some(Sweep::Stamp { first, .. }) => g.next_corner(pr, first), _ => g.print_corner(pr) };
        for t in &pr.tiles { let q = at(t.0 + x, t.1 + y); cv.rect(q.0, q.1, z, z, [110, 160, 220, 130]); }
        for o in &pr.parts { let o = Ghost { x: o.x + x, y: o.y + y, ..o.clone() }; part(cv, o.p, o.x, o.y, o.dir, fit(g.fit(&o))); }
    } else if let Some((e, x, y, d)) = g.ghost() { part(cv, e, x, y, d, [88, 240, 138, 200]); }
}

/// From afar, places out of sight are drawn as the map remembers them.
pub fn fog(cv: &mut Canvas, g: &Game, ui: &Ui) {
    if !ui.afar() { return; }
    let eyes = g.eyes();
    let z = ui.scale();
    let (a, b) = (ui.to_world(g, (0, 0)), ui.to_world(g, (ui.w, ui.h)));
    for cy in (a.1.div_euclid(T) / AREA)..=(b.1.div_euclid(T) / AREA) { for cx in (a.0.div_euclid(T) / AREA)..=(b.0.div_euclid(T) / AREA) {
        if seen(&eyes, cx * AREA, cy * AREA) { continue; }
        for y in cy * AREA..(cy + 1) * AREA { for x in cx * AREA..(cx + 1) * AREA { let q = ui.to_screen(g, x * T, y * T); if q.0 < ui.w && q.1 < ui.h && q.0 + z > 0 && q.1 + z > 0 { cv.rect(q.0, q.1, z, z, crate::view::map_color(g, x, y)); } } }
    } }
}
