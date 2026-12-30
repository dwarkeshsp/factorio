//! Drawing the railway: tracks, trains, and the windows that belong to them.
use crate::art::INK;
use crate::gfx::*;
use crate::rails::*;
use crate::sim::Game;
use crate::ui::*;
use crate::view::Sprites;
use crate::world::*;
use std::rc::Rc;

/// Layers of a track, the lowest first, so that tracks which cross look like one.
const LAYERS: u8 = 3;

/// Lines with round ends, painted over each other into a picture of their own.
struct Paint { w: i32, h: i32, px: Vec<[f32; 4]> }
impl Paint {
    fn new(w: i32, h: i32) -> Paint { Paint { w, h, px: vec![[0.0; 4]; (w * h) as usize] } }
    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, c: C, flat: bool) {
        let r = width / 2.0 + 1.0;
        let (dx, dy) = (x1 - x0, y1 - y0);
        let l2 = (dx * dx + dy * dy).max(0.0001);
        for y in ((y0.min(y1) - r) as i32).max(0)..((y0.max(y1) + r) as i32 + 1).min(self.h) { for x in ((x0.min(x1) - r) as i32).max(0)..((x0.max(x1) + r) as i32 + 1).min(self.w) {
            let (px, py) = (x as f32 + 0.5 - x0, y as f32 + 0.5 - y0);
            let s = (px * dx + py * dy) / l2;
            let t = s.clamp(0.0, 1.0);
            let (qx, qy) = (px - t * dx, py - t * dy);
            let mut k = (width / 2.0 + 0.5 - (qx * qx + qy * qy).sqrt()).clamp(0.0, 1.0);
            // A flat end stops at the end point.
            if flat { let l = l2.sqrt(); k = k.min((s * l + 0.5).clamp(0.0, 1.0)).min(((1.0 - s) * l + 0.5).clamp(0.0, 1.0)); }
            if k > 0.0 { self.dab(x, y, c, k); }
        } }
    }
    fn dab(&mut self, x: i32, y: i32, c: C, k: f32) {
        let d = &mut self.px[(y * self.w + x) as usize];
        let sa = c[3] as f32 / 255.0 * k; let out = sa + d[3] * (1.0 - sa);
        for i in 0..3 { d[i] = (c[i] as f32 * sa + d[i] * d[3] * (1.0 - sa)) / out.max(0.0001); }
        d[3] = out;
    }
    fn done(self, ox: i32, oy: i32) -> Sprite { Sprite { w: self.w, h: self.h, ox, oy, px: self.px.iter().map(|p| [p[0] as u8, p[1] as u8, p[2] as u8, (p[3] * 255.0 + 0.5) as u8]).collect() } }
}

/// One layer of a piece of track: the bed of gravel, the sleepers, or the rails.
fn layer(s: u8, part: u8, z: i32) -> Sprite {
    let (q, u) = (shape(s), z as f32);
    let m = z / 2 + 2;
    let mut v = Paint::new(q.w * z + 2 * m, q.h * z + 2 * m);
    let at = |d: f32, side: f32| {
        // A point along the piece, 0 to 1, and off to its right.
        let k = (d * PARTS as f32).clamp(0.0, PARTS as f32 - 0.001); let i = k as usize; let f = k - i as f32;
        let p = |j: usize| (q.line[j].0 as f32 / 65536.0, q.line[j].1 as f32 / 65536.0);
        let (a, b) = (p(i), p(i + 1)); let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dy * dy).sqrt();
        ((a.0 + dx * f - dy / l * side) * u + m as f32, (a.1 + dy * f + dx / l * side) * u + m as f32)
    };
    let len = q.len as f32 / FX as f32;
    let run = |v: &mut Paint, side: f32, width: f32, c: C| for i in 0..PARTS { let (a, b) = (at(i as f32 / PARTS as f32, side), at((i + 1) as f32 / PARTS as f32, side)); v.line(a.0, a.1, b.0, b.1, width * u, c, i > 0 && i + 1 < PARTS && false); };
    match part {
        0 => {
            run(&mut v, 0.0, 1.62, [92, 86, 78, 120]);
            run(&mut v, 0.0, 1.42, [104, 98, 90, 255]);
            // Stones, darker and lighter.
            if z >= 12 { for k in 0..(len * 46.0) as i32 {
                let h = hash(91, k, s as i32);
                let p = at((h % 1000) as f32 / 1000.0, ((h >> 10) % 1000) as f32 / 1000.0 * 1.56 - 0.78);
                let c = [[70u8, 65, 59, 255], [134, 128, 119, 255], [118, 109, 97, 255], [84, 79, 73, 255]][(h >> 21) as usize % 4];
                let r = (0.07 + ((h >> 24) % 8) as f32 * 0.008) * u; v.line(p.0, p.1, p.0 + r * 0.5, p.1 + 0.1, r, c, false);
            } }
        }
        1 => {
            let n = (len / 0.5).round().max(1.0) as i32;
            for i in 0..n {
                let d = (i as f32 + 0.5) / n as f32; let h = hash(17, i, s as i32);
                let (a, b) = (at(d, -0.8), at(d, 0.8));
                v.line(a.0, a.1 + 0.05 * u, b.0, b.1 + 0.05 * u, 0.25 * u, [38, 29, 22, 200], true);
                let c = mix(rgb(0x6b4a31), rgb(0x855f41), (h % 100) as i32);
                v.line(a.0, a.1, b.0, b.1, 0.21 * u, c, true);
                if z >= 24 { let (a, b) = (at(d, -0.74), at(d, 0.74)); v.line(a.0, a.1 - 0.05 * u, b.0, b.1 - 0.05 * u, 0.04 * u, a_(mix(c, rgb(0xffffff), 22), 150), true); }
            }
        }
        _ => for side in [-0.5, 0.5] {
            run(&mut v, side, 0.2, [36, 32, 30, 230]);
            run(&mut v, side, 0.13, rgb(0x7c7f83));
            run(&mut v, side - 0.015, 0.05, rgb(0xc9ced3));
        },
    }
    v.done(-m, -m)
}
fn a_(c: C, k: u8) -> C { [c[0], c[1], c[2], k] }
fn sprite(sp: &mut Sprites, s: u8, part: u8, z: i32) -> Rc<Sprite> { sp.rails.entry((s, part, z)).or_insert_with(|| Rc::new(layer(s, part, z))).clone() }

/// A single piece with its corner at a point of the screen, as ghosts and blueprints show it.
pub fn piece(cv: &mut Canvas, sp: &mut Sprites, s: u8, at: (i32, i32), z: i32, alpha: u32, tint: Option<C>) {
    for part in 1..LAYERS { let q = sprite(sp, s, part, z); cv.blit_a(&q, at.0, at.1, alpha, tint); }
}
/// Every track on the screen.
pub fn tracks(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let (w, z) = (&g.s.world, ui.scale());
    if w.rail_tiles.is_empty() { return; }
    let (a0, b0) = (ui.to_world(g, (0, 0)), ui.to_world(g, (ui.w, ui.h)));
    let ids = within(g, a0.0.div_euclid(T) - 1, a0.1.div_euclid(T) - 1, b0.0.div_euclid(T) + 1, b0.1.div_euclid(T) + 1);
    let list: Vec<&Ent> = ids.iter().map(|i| w.get(*i).unwrap()).filter(|e| w.is_charted(e.x, e.y)).collect();
    for part in 0..LAYERS { for e in &list { let (sx, sy) = ui.to_screen(g, e.x * T, e.y * T); let q = sprite(sp, e.dir, part, z); cv.blit(&q, sx, sy); } }
    // A buffer where a track ends.
    for e in &list { for k in [false, true] {
        let j = end_of(e.dir, e.x, e.y, k);
        if g.net.ends.contains_key(&(j.0, j.1, back(j.2))) { continue; }
        let (d, u) = (unit(j.2), z as f32 / T as f32);
        let p = ui.to_screen(g, j.0 * T - d.0 / 5, j.1 * T - d.1 / 5);
        let (nx, ny) = (-d.1 as f32 * u, d.0 as f32 * u);
        for (l, t, c) in [(0.74, 0.3, INK), (0.7, 0.2, rgb(0x8c2f26))] { cv.line(p.0 as f32 - nx * l, p.1 as f32 - ny * l, p.0 as f32 + nx * l, p.1 as f32 + ny * l, t * z as f32, c); }
        for s in [-0.42, 0.0, 0.42] { cv.line(p.0 as f32 + nx * (s - 0.08), p.1 as f32 + ny * (s - 0.08), p.0 as f32 + nx * (s + 0.08), p.1 as f32 + ny * (s + 0.08), 0.13 * z as f32, rgb(0xe3ddd0)); }
    } }
}
/// Tracks touching a box of tiles, in order.
pub fn within(g: &Game, x0: i32, y0: i32, x1: i32, y1: i32) -> std::collections::BTreeSet<u32> {
    let mut out = std::collections::BTreeSet::new();
    let (x0, x1) = (x0.max(0), x1.min(SIZE - 1));
    if x0 > x1 { return out; }
    for y in y0.max(0)..=y1.min(SIZE - 1) { for (_, v) in g.s.world.rail_tiles.range((y * SIZE + x0) as u32..=(y * SIZE + x1) as u32) { out.extend(v); } }
    out
}

/// An arrow head at a joint, for the way the planner goes on from there.
fn arrow(cv: &mut Canvas, g: &Game, ui: &Ui, j: Joint, c: C) {
    let d = unit(j.2);
    let u = ui.scale() as f32;
    let (vx, vy) = (d.0 as f32 / T as f32, d.1 as f32 / T as f32);
    let p = ui.to_screen(g, j.0 * T, j.1 * T);
    let tip = (p.0 as f32 + vx * u * 0.9, p.1 as f32 + vy * u * 0.9);
    for (w, c) in [((u * 0.34).max(5.0), INK), ((u * 0.2).max(3.0), c)] {
        cv.line(p.0 as f32 - vx * u * 0.2, p.1 as f32 - vy * u * 0.2, tip.0, tip.1, w, c);
        for s in [-1.0, 1.0] { cv.line(tip.0, tip.1, tip.0 - (vx - s * vy) * u * 0.42, tip.1 - (vy + s * vx) * u * 0.42, w, c); }
    }
}
/// What track in the hand would do here.
pub fn hand(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let z = ui.scale();
    let (over, ghosts) = g.rail_mode(ui.shift, ui.ctrl);
    let at = |x: i32, y: i32| ui.to_screen(g, x * T, y * T);
    let (good, bad) = (rgb(0x58f08a), rgb(0xff3a2a));
    let held = g.track_in_hand().map_or(0, |t| g.s.player.count(t.0) + g.s.player.hand.n);
    let mut say = |t: &str, c: C| { let tw = cv.text_width(t, 12, true); let (x, y) = ((ui.mouse.0 - tw / 2).clamp(8, (ui.w - tw - 8).max(8)), (ui.mouse.1 - 30).max(6)); cv.rect(x - 5, y - 2, tw + 10, 20, [18, 22, 26, 215]); cv.text(x, y, t, 12, true, c); };
    if g.s.player.rail.from.is_none() {
        if let Some(j) = g.track_end() { say("Click to lay track on from here", TEXT); arrow(cv, g, ui, j, good); return; }
        let ((s, x, y), why) = g.single_track();
        if let Some(t) = why { say(t, rgb(0xff9a8c)); }
        let q = at(x, y); piece(cv, sp, s, q, z, 200, Some(if why.is_some() && !ghosts { bad } else if ghosts { rgb(0x6fb7ff) } else { good }));
        return;
    }
    let Some(l) = g.laying(over, ghosts) else { return };
    let from = g.s.player.rail.from.unwrap();
    if l.end == from { say("The tracks find no way there", rgb(0xff9a8c)); arrow(cv, g, ui, from, bad); return; }
    let short = !ghosts && l.cost > held;
    say(&if ghosts { format!("Plan {} rails", l.cost) } else if short { format!("Takes {} rails, you have {held}", l.cost) } else { format!("{} rails.  Q stops", l.cost) }, if short { rgb(0xffd75a) } else { TEXT });
    let mut used = 0;
    for (s, x, y) in &l.pieces { used += shape(*s).cost; let q = at(*x, *y); if q.0 > ui.w || q.1 > ui.h || q.0 < -8 * z || q.1 < -8 * z { continue; } piece(cv, sp, *s, q, z, 200, Some(if ghosts { rgb(0x6fb7ff) } else if used > held { bad } else { good })); }
    arrow(cv, g, ui, l.end, if l.joined { rgb(0xffd75a) } else { good });
}
