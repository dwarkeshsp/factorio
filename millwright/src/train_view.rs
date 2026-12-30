//! Drawing the railway: tracks, trains, and the windows that belong to them.
use crate::art::INK;
use crate::gfx::*;
use crate::proto::{Id, Kind};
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
    let say = |cv: &mut Canvas, t: &str, c: C| { let tw = cv.text_width(t, 12, true); let (x, y) = ((ui.mouse.0 - tw / 2).clamp(8, (ui.w - tw - 8).max(8)), (ui.mouse.1 - 30).max(6)); cv.rect(x - 5, y - 2, tw + 10, 20, [18, 22, 26, 215]); cv.text(x, y, t, 12, true, c); };
    if g.s.player.rail.from.is_none() {
        if let Some(j) = g.track_end() { say(cv, "Click to lay track on from here", TEXT); arrow(cv, g, ui, j, good); return; }
        let ((s, x, y), why) = g.single_track();
        if let Some(t) = why { say(cv, t, rgb(0xff9a8c)); }
        let q = at(x, y); piece(cv, sp, s, q, z, 200, Some(if why.is_some() && !ghosts { bad } else if ghosts { rgb(0x6fb7ff) } else { good }));
        return;
    }
    let Some(l) = g.laying(over, ghosts) else { return };
    let from = g.s.player.rail.from.unwrap();
    if l.end == from { say(cv, "The tracks find no way there", rgb(0xff9a8c)); arrow(cv, g, ui, from, bad); return; }
    let short = !ghosts && l.cost > held;
    let mut used = 0;
    for (s, x, y) in &l.pieces { used += shape(*s).cost; let q = at(*x, *y); if q.0 > ui.w || q.1 > ui.h || q.0 < -8 * z || q.1 < -8 * z { continue; } piece(cv, sp, *s, q, z, 200, Some(if ghosts { rgb(0x6fb7ff) } else if used > held { bad } else { good })); }
    arrow(cv, g, ui, l.end, if l.joined { rgb(0xffd75a) } else { good });
    say(cv, &if ghosts { format!("Plan {} rails", l.cost) } else if short { format!("Takes {} rails, you have {held}", l.cost) } else { format!("{} rails.  Q stops", l.cost) }, if short { rgb(0xffd75a) } else { TEXT });
}

// ---- windows and maps ----

/// Words with pictures among them, cut off where the box ends.
pub fn rich(cv: &mut Canvas, sp: &mut Sprites, p: &crate::proto::Protos, r: R, size: u8, bold: bool, text: &str, c: C) {
    use crate::circuits::{Sig, VIRTUAL};
    use crate::train_ui::Bit;
    let (mut x, end) = (r.x, r.x + r.w);
    let k = size as i32 + 6;
    for b in crate::train_ui::bits(p, text) { match b {
        Bit::Text(t) => {
            if x + cv.text_width(&t, size, bold) <= end { x += cv.text(x, r.y, &t, size, bold, c); continue; }
            let mut s = String::new();
            for ch in t.chars() { s.push(ch); if x + cv.text_width(&s, size, bold) + 9 > end { s.pop(); break; } }
            cv.text(x, r.y, &(s + "…"), size, bold, c); return;
        }
        Bit::Sign(Sig::Item(i)) => { if x + k > end { return; } let s = sp.icon(p, i, k); cv.blit(&s, x, r.y - 1); x += k + 1; }
        Bit::Sign(Sig::Virt(v)) => {
            let t = crate::train_ui::short_sign(v);
            // Colors are shown as such.
            let own = match VIRTUAL[v as usize].0 { "red" => Some(rgb(0xd8443a)), "green" => Some(rgb(0x4fb35a)), "blue" => Some(rgb(0x4a86d8)), "yellow" => Some(rgb(0xe0c23c)), "pink" => Some(rgb(0xd860b0)), "cyan" => Some(rgb(0x4fc0c8)), "white" => Some(rgb(0xe6e6e6)), "grey" => Some(rgb(0x8d9399)), "black" => Some(rgb(0x1a1c1e)), _ => None };
            let s = if t.chars().count() > 2 { 8 } else { size };
            let w = if own.is_some() { k } else { (cv.text_width(t, s, true) + 4).max(k) };
            if x + w > end + 4 { return; }
            cv.rect(x, r.y - 1, w, k, rgb(0x14181b)); cv.rect(x + 1, r.y, w - 2, k - 2, own.unwrap_or(rgb(0x5a4a78)));
            if own.is_none() { let tw = cv.text_width(t, s, true); cv.text(x + (w - tw) / 2, r.y + (k - s as i32 - 5) / 2, t, s, true, rgb(0xffffff)); }
            x += w + 1;
        }
    } }
}
/// Tracks, trains and stops on a map: `at` gives the point of the screen for a point of the world, and `z` how big a tile is there.
pub fn on_map(cv: &mut Canvas, g: &Game, at: &dyn Fn(i32, i32) -> (i32, i32), z: i32, names: bool, mine: Option<u32>) {
    let w = &g.s.world;
    if w.rail_tiles.is_empty() { return; }
    let (cx0, cy0, cx1, cy1) = cv.clip;
    let out = |p: (i32, i32), m: i32| p.0 < cx0 - m || p.1 < cy0 - m || p.0 > cx1 + m || p.1 > cy1 + m;
    let line = |cv: &mut Canvas, id: u32, wide: f32, c: C| {
        let Some(a) = g.net.at.get(&id) else { return };
        let q = shape(a.0);
        let e = end_of(a.0, a.1, a.2, false); if out(at(e.0 * T, e.1 * T), 8 * z) { return; }
        let n = if q.straight { 1 } else { 4 };
        let pt = |k: usize| { let l = q.line[PARTS * k / n]; at(a.1 * T + (l.0 as i64 * T as i64 / 65536) as i32, a.2 * T + (l.1 as i64 * T as i64 / 65536) as i32) };
        for k in 0..n { let (p0, p1) = (pt(k), pt(k + 1)); cv.line(p0.0 as f32, p0.1 as f32, p1.0 as f32, p1.1 as f32, wide, c); }
    };
    let wide = (z as f32 * 0.8).max(1.5);
    for id in g.net.at.keys() { line(cv, *id, wide, rgb(0xb9c0c6)); }
    if let Some(t) = mine.and_then(|i| g.train(i)) { for r in &t.route { line(cv, r.0, wide + 1.0, rgb(0xffd75a)); } }
    for (id, v) in &g.yard.spots { let c = if Some(*id) == mine { rgb(0xffffff) } else { rgb(0xf08a4a) }; for s in v { let (a, b) = (at(s.a.0, s.a.1), at(s.b.0, s.b.1)); if !out(a, 60) { cv.line(a.0 as f32, a.1 as f32, b.0 as f32, b.1 as f32, wide + 2.0, INK); cv.line(a.0 as f32, a.1 as f32, b.0 as f32, b.1 as f32, wide + 1.0, c); } } }
    for (id, h) in g.stops() {
        let e = w.get(id).unwrap(); let p = at(e.x * T + T, e.y * T + T); if out(p, 160) { continue; }
        let k = (z * 2).clamp(4, 14); let c = h.color.unwrap_or(crate::trains::PAINT);
        cv.rect(p.0 - k / 2 - 1, p.1 - k / 2 - 1, k + 2, k + 2, INK); cv.rect(p.0 - k / 2, p.1 - k / 2, k, k, [c[0], c[1], c[2], 255]);
        if names { let t: String = crate::train_ui::bits(&g.p, &h.name).iter().map(|b| match b { crate::train_ui::Bit::Text(t) => t.clone(), crate::train_ui::Bit::Sign(s) => format!("[{}]", s.name(&g.p)) }).collect(); let tw = cv.text_width(&t, 11, true); cv.text_o(p.0 - tw / 2, p.1 + k / 2 + 1, &t, 11, TEXT); }
    }
}
/// The map beside a locomotive's schedule.
pub fn window_map(cv: &mut Canvas, g: &Game, ui: &Ui, r: R) {
    let Some(c) = ui.rail_map_middle(g) else { return };
    let z = ui.more.rail.zoom_now();
    let was = cv.clip;
    cv.clip = (r.x, r.y, r.x + r.w, r.y + r.h);
    for y in 0..r.h { let mut last = ((i32::MIN, 0), INK); for x in 0..r.w { let t = ((c.0 + (x - r.w / 2) * T / z).div_euclid(T), (c.1 + (y - r.h / 2) * T / z).div_euclid(T)); if t != last.0 { last = (t, crate::view::map_color(g, t.0, t.1)); } cv.dot(r.x + x, r.y + y, last.1); } }
    let at = |x: i32, y: i32| (r.x + r.w / 2 + ((x - c.0) * z).div_euclid(T), r.y + r.h / 2 + ((y - c.1) * z).div_euclid(T));
    let mine = if let Open::Coach(id) = ui.open { g.car_at(id).map(|x| x.0.id) } else { None };
    on_map(cv, g, &at, z, z >= 2, mine);
    cv.clip = was;
}

// ---- trains, stops and signals in the world ----

/// The ways cars are drawn facing, clockwise from north: 64 of them, with the headings that tracks have among them.
fn ways() -> &'static [(f32, f32); 64] {
    static W: std::sync::OnceLock<[(f32, f32); 64]> = std::sync::OnceLock::new();
    W.get_or_init(|| std::array::from_fn(|k| {
        let head = |h: usize| { let v = [(0.0f32, 1.0f32), (1.0, 2.0), (1.0, 1.0), (2.0, 1.0)][h % 4]; v.0.atan2(v.1) + (h / 4) as f32 * std::f32::consts::FRAC_PI_2 };
        let a = head(k / 4) + (head(k / 4 + 1) - head(k / 4)) * (k % 4) as f32 / 4.0;
        (a.sin(), -a.cos())
    }))
}
fn way(dir: (i64, i64)) -> usize { let d = (dir.0 as f32, dir.1 as f32); (0..64).max_by(|a, b| { let f = |k: usize| ways()[k].0 * d.0 + ways()[k].1 * d.1; f(*a).total_cmp(&f(*b)) }).unwrap() }
/// Give what is painted orange another color, keeping its light and shade.
fn repaint(s: &mut Sprite, c: [u8; 3]) {
    for p in s.px.iter_mut() {
        let (r, g, b) = (p[0] as f32, p[1] as f32, p[2] as f32);
        if p[3] == 0 || r < 40.0 || r < g * 1.75 || r < b * 1.9 { continue; }
        let k = r / 234.0; let shine = (g - k * 60.0).max(0.0) * 0.8;
        for i in 0..3 { p[i] = (c[i] as f32 * k + shine).min(255.0) as u8; }
    }
}
/// A picture in a color, with its middle at the point it is put at. A plain bar stands in for one that is not baked.
fn painted(sp: &mut Sprites, key: &str, side: f32, scale: f32, look: usize, c: [u8; 3], z: i32) -> Rc<(Sprite, crate::pack::Shade)> {
    let id = (key.to_string(), c, z);
    if let Some(s) = sp.cars.get(&id) { return s.clone(); }
    let mut s = crate::pack::load(key, (z as f32 / scale).round() as i32).unwrap_or_else(|| {
        let n = side as i32 * z; let mut v = Paint::new(n, n); let d = ways()[look]; let (m, l) = (n as f32 / 2.0, 2.3 * z as f32);
        if side > 3.0 { v.line(m - d.0 * l, m - d.1 * l, m + d.0 * l, m + d.1 * l, 1.8 * z as f32, [70, 70, 68, 255], false); v.line(m, m, m + d.0 * l, m + d.1 * l, z as f32, [234, 60, 12, 255], false); }
        (v.done(0, 0), crate::pack::Shade { w: 0, h: 0, ox: 0, oy: 0, px: vec![] })
    });
    let h = (side * z as f32 / 2.0) as i32;
    s.0.ox -= h; s.0.oy -= h; s.1.ox -= h; s.1.oy -= h;
    if c != crate::trains::PAINT { repaint(&mut s.0, c); }
    let s = Rc::new(s);
    sp.cars.insert(id, s.clone());
    s
}
fn car_pic(sp: &mut Sprites, id: &str, dir: (i64, i64), c: Option<[u8; 3]>, z: i32) -> Rc<(Sprite, crate::pack::Shade)> {
    let k = way(dir);
    painted(sp, &format!("{id}/{}/0", if id == "locomotive" { k } else { k % 32 }), 7.0, 0.6, k, c.unwrap_or(crate::trains::PAINT), z)
}
/// The picture of a stop in its color; its corner is where the stop's is.
pub fn stop_pic(sp: &mut Sprites, e: &Ent, z: i32) -> Rc<(Sprite, crate::pack::Shade)> {
    painted(sp, &format!("train-stop/{}/0", e.dir), 0.0, 1.0, 0, e.setup.stop.as_ref().and_then(|h| h.color).unwrap_or(crate::trains::PAINT), z)
}
/// Every car on the screen, as something that stands among the buildings: how far down the map, its picture, and where that goes.
pub fn cars(sp: &mut Sprites, g: &Game, ui: &Ui) -> Vec<(i32, crate::view::Pic, i32, i32)> {
    let z = ui.scale();
    let mut out = vec![];
    for (id, v) in &g.yard.spots { let Some(t) = g.train(*id) else { continue }; for (s, c) in v.iter().zip(&t.cars) {
        let q = ui.to_screen(g, s.x, s.y);
        if q.0 < -5 * z || q.1 < -5 * z || q.0 > ui.w + 5 * z || q.1 > ui.h + 5 * z { continue; }
        let dir = if c.back { (-s.dir.0, -s.dir.1) } else { s.dir };
        let name = g.p.items[c.item as usize].id.clone();
        out.push((s.y, car_pic(sp, &name, dir, c.color, z), q.0, q.1));
        if name == "artillery-wagon" { let k = (c.barrel.phase as usize + 16) % 64 / 2; out.push((s.y + 1, painted(sp, &format!("wagon-gun/{k}/0"), 7.0, 0.6, k * 2, crate::trains::PAINT, z), q.0, q.1)); }
    } }
    out
}
/// Planned cars, with tile (0, 0) at a point. `look` gives each its strength and tint.
pub fn planned(cv: &mut Canvas, sp: &mut Sprites, p: &crate::proto::Protos, list: &[crate::train_plans::CoachPlan], x0: i32, y0: i32, z: i32, alpha: u32, tint: Option<C>) {
    for c in list { let s = car_pic(sp, &p.items[c.set.item as usize].id, c.dir(), c.set.color, z); cv.blit_a(&s.0, x0 + c.x * z / T, y0 + c.y * z / T, alpha, tint); }
}
/// Everything planned for trains: ghosts of cars, crosses on those to be taken away, and what a planning tool has hold of.
pub fn plans(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui, drag: Option<(crate::plans::Tool, bool, (i32, i32), (i32, i32), C)>) {
    let tr = &g.s.trains;
    let z = ui.scale();
    let (tx, ty) = g.s.player.tile(); let o = ui.to_screen(g, tx * T, ty * T);
    let list: Vec<_> = tr.plans.values().map(|c| c.moved(-tx * T, -ty * T)).filter(|c| { let q = (o.0 + c.x * z / T, o.1 + c.y * z / T); q.0 > -5 * z && q.1 > -5 * z && q.0 < ui.w + 5 * z && q.1 < ui.h + 5 * z }).collect();
    planned(cv, sp, &g.p, &list, o.0, o.1, z, 135, Some(rgb(0x6fb7ff)));
    for s in tr.marked.iter().filter_map(|i| g.spot_of(*i)) { let q = ui.to_screen(g, s.x, s.y); let (x, y, k) = (q.0 as f32, q.1 as f32, z as f32 * 1.1); for (w, c) in [(0.42, INK), (0.22, rgb(0xf0453a))] { for m in [k, -k] { cv.line(x - k, y - m, x + k, y + m, w * z as f32, c); } } }
    let Some((t, other, a, b, c)) = drag else { return };
    let (cars, ghosts) = g.chosen_coaches(t, other, a, b);
    for s in cars.iter().filter_map(|i| g.spot_of(*i)) { outline(cv, g, ui, s, c, 2.0); }
    for q in ghosts.iter().map(|i| &tr.plans[i]) { let d = q.dir(); let e = |k: i64| ((q.x as i64 + d.0 * k * T as i64 / 65536) as i32, (q.y as i64 + d.1 * k * T as i64 / 65536) as i32); outline(cv, g, ui, &crate::trains::Spot { id: 0, x: q.x, y: q.y, a: e(3), b: e(-3), dir: d }, c, 2.0); }
}
/// Light that locomotives throw ahead of them.
pub fn beams(g: &Game, ui: &Ui, out: &mut Vec<(f32, f32, f32, f32)>) {
    let u = ui.scale() as f32;
    for (id, v) in &g.yard.spots { let Some(t) = g.train(*id) else { continue }; for (s, c) in v.iter().zip(&t.cars) {
        if crate::trains::car_kind(&g.p, c.item) != Some(crate::trains::CarKind::Loco) { continue; }
        let f = if c.back { -1.0 } else { 1.0 } / 65536.0; let q = ui.to_screen(g, s.x, s.y);
        for (far, r, k) in [(4.5, 3.0, 0.5), (8.0, 4.5, 0.4)] { out.push((q.0 as f32 + s.dir.0 as f32 * f * far * u, q.1 as f32 + s.dir.1 as f32 * f * far * u, r * u, k)); }
    } }
}
/// A box around a car.
fn outline(cv: &mut Canvas, g: &Game, ui: &Ui, s: &crate::trains::Spot, c: C, w: f32) {
    let d = (s.dir.0 as f32 / 65536.0 * T as f32, s.dir.1 as f32 / 65536.0 * T as f32);
    let at = |f: f32, r: f32| { let q = ui.to_screen(g, s.x + (d.0 * f - d.1 * r) as i32, s.y + (d.1 * f + d.0 * r) as i32); (q.0 as f32, q.1 as f32) };
    let v = [at(3.0, -1.0), at(3.0, 1.0), at(-3.0, 1.0), at(-3.0, -1.0), at(3.0, -1.0)];
    for k in v.windows(2) { cv.line(k[0].0, k[0].1, k[1].0, k[1].1, w, c); }
}
/// Lamps, smoke, names and whatever else is drawn over the world, after dark falls on it.
pub fn above(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let (w, z, p) = (&g.s.world, ui.scale(), &*g.p);
    let u = z as f32;
    let (a0, b0) = (ui.to_world(g, (0, 0)), ui.to_world(g, (ui.w, ui.h)));
    let list: Vec<&Ent> = w.within(a0.0.div_euclid(T) - 3, a0.1.div_euclid(T) - 3, b0.0.div_euclid(T) + 3, b0.1.div_euclid(T) + 3).into_iter().filter(|e| p.ents[e.p as usize].kind.rail() && w.is_charted(e.x, e.y)).collect();
    let glow = |cv: &mut Canvas, x: f32, y: f32, r: f32, c: C| { for (k, a) in [(2.6, 26), (1.8, 55)] { cv.line(x, y, x + 0.01, y, r * k * u, a_(c, a)); } cv.line(x, y, x + 0.01, y, r * u, c); cv.line(x - 0.2 * r * u, y - 0.2 * r * u, x, y - 0.2 * r * u, r * 0.35 * u, [255, 255, 255, 170]); };
    for e in &list {
        let c = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2); let c = (c.0 as f32, c.1 as f32);
        match p.ents[e.p as usize].kind {
            Kind::Signal | Kind::ChainSignal => {
                use crate::dispatch::Light::*;
                let col = match g.light(e.id) { Green => rgb(0x35e06a), Yellow => rgb(0xffd02e), Red => rgb(0xff3a2c), Blue => rgb(0x3d9bff), Broken => if w.tick / 30 % 2 == 0 { rgb(0xff3a2c) } else { rgb(0x4a2a28) } };
                let d = unit(back(e.dir)); let d = (d.0 as f32 / T as f32, d.1 as f32 / T as f32);
                glow(cv, c.0 + d.0 * 0.2 * u, c.1 + d.1 * 0.2 * u - 0.88 * crate::art::RISE * u, 0.3, col);
            }
            Kind::TrainStop => {
                use crate::dispatch::Lamps::*;
                let t = w.tick / 24 % 2 == 0;
                let on = match g.lamps(e.id) { Free => [true, true], Coming => [t, !t], Here => [t, t], Closed => [false, false], Broken => [w.tick / 12 % 2 == 0; 2] };
                for (k, on) in on.into_iter().enumerate() {
                    let v = crate::rails::turn((-88, if k == 0 { -14 } else { 14 }), e.dir);
                    let q = (c.0 + v.0 as f32 / 100.0 * u, c.1 + v.1 as f32 / 100.0 * u - 1.3 * crate::art::RISE * u);
                    if on { glow(cv, q.0, q.1, 0.18, rgb(0xff4a34)); } else { cv.line(q.0, q.1, q.0 + 0.01, q.1, 0.16 * u, rgb(0x3c1f1c)); }
                }
                if ui.alt && z >= 12 { if let Some(h) = &e.setup.stop { let wide = name_width(cv, p, &h.name, 12); let (x, y) = (c.0 as i32 - wide / 2, (c.1 + 1.0 * u) as i32); cv.rect(x - 4, y - 1, wide + 8, 19, [18, 22, 26, 190]); rich(cv, sp, p, R::new(x, y, wide + 4, 18), 12, true, &h.name, TEXT); } }
            }
            _ => {}
        }
    }
    for (id, v) in &g.yard.spots { let Some(t) = g.train(*id) else { continue }; for (s, c) in v.iter().zip(&t.cars) {
        let q = ui.to_screen(g, s.x, s.y);
        if q.0 < -9 * z || q.1 < -9 * z || q.0 > ui.w + 9 * z || q.1 > ui.h + 9 * z { continue; }
        let loco = crate::trains::car_kind(p, c.item) == Some(crate::trains::CarKind::Loco);
        // Smoke hangs where it left the stacks.
        if loco && t.speed > 0 { let f = if c.back { 0.4 } else { -0.4 }; let v = t.speed as f32 / FX as f32; for k in 0..6 {
            let age = ((w.tick + k * 9 + c.id as u64 * 5) % 54) as f32; let back = f - v * age;
            let (x, y) = (q.0 as f32 + s.dir.0 as f32 / 65536.0 * back * u + age * 0.006 * u, q.1 as f32 + s.dir.1 as f32 / 65536.0 * back * u - (1.6 + age * 0.03) * crate::art::RISE * u);
            cv.line(x, y, x + 0.01, y, (0.25 + age * 0.014) * u, [70, 68, 66, (90.0 * (1.0 - age / 54.0)) as u8]);
        } }
        if !ui.alt || z < 12 { continue; }
        // The most plentiful things in a wagon.
        let mut m = std::collections::BTreeMap::new(); for s in c.slots.iter().filter(|s| s.n > 0) { *m.entry(s.item).or_insert(0) += s.n; } if c.fl.1 > 0 { m.insert(c.fl.0, 1); }
        let mut m: Vec<(Id, u32)> = m.into_iter().collect(); m.sort_by_key(|x| std::cmp::Reverse(x.1)); m.truncate(4);
        let k = z * 3 / 4; let wide = m.len() as i32 * k; let up = (1.4 * crate::art::RISE * u) as i32;
        for (i, x) in m.iter().enumerate() { let (px, py) = (q.0 - wide / 2 + i as i32 * k, q.1 - up - k / 2); cv.rect(px, py, k, k, [20, 24, 28, 170]); let s = sp.icon(p, x.0, k - 2); cv.blit(&s, px + 1, py + 1); }
        if loco && c.energy == 0 && c.fuel.iter().all(|s| s.n == 0) && w.tick / 30 % 2 == 0 { let n = (z * 3 / 4).max(12); let (x, y) = (q.0 - n / 2, q.1 - up - n / 2); let f = n as f32; cv.rect(x - 2, y - 2, n + 4, n + 4, INK); cv.rect(x, y, n, n, rgb(0xd0453c)); for (a, b, t) in [(0.3, 0.72, 0.3), (0.14, 0.3, 0.12)] { cv.line(x as f32 + 0.5 * f, y as f32 + a * f, x as f32 + 0.5 * f, y as f32 + b * f, t * f, rgb(0xffffff)); } }
    } }
    let over = g.s.player.aim_world && g.s.player.down.is_none();
    let held = g.ghost().map(|e| (p.ents[e.0 as usize].kind, e));
    if over {
        // Blocks in colors of their own while a signal is in the hand.
        if let Some((Kind::Signal | Kind::ChainSignal, _)) = held {
            const HUES: [u32; 6] = [0x4fd0ff, 0xff9a3c, 0x7be06a, 0xf06ad0, 0xffe04a, 0x9a8cff];
            for i in within(g, a0.0.div_euclid(T) - 1, a0.1.div_euclid(T) - 1, b0.0.div_euclid(T) + 1, b0.1.div_euclid(T) + 1) { if let (Some(b), Some(a)) = (g.net.block.get(&i), g.net.at.get(&i)) {
                let q = shape(a.0); let n = if q.straight { 1 } else { 6 };
                let pt = |k: usize| { let l = q.line[PARTS * k / n]; let s = ui.to_screen(g, a.1 * T + (l.0 as i64 * T as i64 / 65536) as i32, a.2 * T + (l.1 as i64 * T as i64 / 65536) as i32); (s.0 as f32, s.1 as f32) };
                for k in 0..n { let (x, y) = (pt(k), pt(k + 1)); cv.line(x.0, x.1, y.0, y.1, 0.22 * u, a_(rgb(HUES[b % 6]), 190)); }
            } }
            let a = g.s.player.aim;
            for q in g.signal_places(a.0, a.1, 6) { let s = ui.to_screen(g, q.0 * T + T / 2, q.1 * T + T / 2); let k = (z / 4).max(3); cv.rect(s.0 - k / 2 - 1, s.1 - k / 2 - 1, k + 2, k + 2, INK); cv.rect(s.0 - k / 2, s.1 - k / 2, k, k, rgb(0xe8e2d0)); }
        }
        // Where the cars of a train would stand at a stop.
        let stop = match held { Some((Kind::TrainStop, e)) => Some((e.1, e.2, e.3)), Some(_) => None, None => w.get(g.entity_under(g.s.player.aim.0, g.s.player.aim.1)).filter(|e| p.ents[e.p as usize].kind == Kind::TrainStop).map(|e| (e.x, e.y, e.dir)) };
        if let Some(s) = stop { for (k, s) in g.stands_at(s, 7).iter().enumerate() { outline(cv, g, ui, s, if k == 0 { rgb(0xffb04a) } else { rgb(0xb8c4cc) }, 2.0); } }
        if held.is_none() && g.car_in_hand().is_none() && g.track_in_hand().is_none() { if let Some(id) = g.coach_under(g.s.player.aim.0, g.s.player.aim.1) { if let Some(s) = g.yard.spots.values().flatten().find(|s| s.id == id) { outline(cv, g, ui, s, if g.car_near(id) { rgb(0xffe27a) } else { rgb(0xff7a6a) }, 2.0); } } }
    }
    if let Some((t, _)) = g.helm().and_then(|c| g.car_at(c)).filter(|_| !ui.afar()) {
        let s = format!("{}.  Enter: {}", g.train_status(t), if g.s.trains.pilot.is_some() { "back to yourself" } else { "get out" });
        let tw = cv.text_width(&s, 12, true); let (x, y) = ((ui.w - tw) / 2, ui.h - 124);
        cv.rect(x - 8, y - 4, tw + 16, 25, [18, 22, 26, 215]); cv.text(x, y, &s, 12, true, TEXT);
    }
}
fn name_width(cv: &mut Canvas, p: &crate::proto::Protos, name: &str, size: u8) -> i32 { crate::train_ui::bits(p, name).iter().map(|b| match b { crate::train_ui::Bit::Text(t) => cv.text_width(t, size, true), crate::train_ui::Bit::Sign(crate::circuits::Sig::Virt(v)) => cv.text_width(crate::train_ui::short_sign(*v), 8, true).max(size as i32 + 2) + 5, _ => size as i32 + 7 }).sum() }
/// What rolling stock in the hand would do here.
pub fn hand_car(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let mut say = |t: &str, c: C| { let tw = cv.text_width(t, 12, true); let (x, y) = ((ui.mouse.0 - tw / 2).clamp(8, (ui.w - tw - 8).max(8)), (ui.mouse.1 - 34).max(6)); cv.rect(x - 5, y - 2, tw + 10, 20, [18, 22, 26, 215]); cv.text(x, y, t, 12, true, c); };
    let Some(b) = g.car_place() else { say("Point at a track", rgb(0xff9a8c)); return };
    match b.wrong { Some(t) => say(t, rgb(0xff9a8c)), None => say(if b.join.is_some() { "Couples to this train.  R turns it round" } else { "R turns it round" }, TEXT) }
    let dir = if b.back { (-b.spot.dir.0, -b.spot.dir.1) } else { b.spot.dir };
    let q = ui.to_screen(g, b.spot.x, b.spot.y);
    let s = car_pic(sp, &g.p.items[b.item as usize].id, dir, None, ui.scale());
    let c = if b.wrong.is_some() { rgb(0xff3a2a) } else { rgb(0x58f08a) };
    cv.blit_a(&s.0, q.0, q.1, 190, Some(c)); outline(cv, g, ui, &b.spot, c, 2.0);
    // An arrow for the front.
    let d = (dir.0 as f32 / 65536.0, dir.1 as f32 / 65536.0); let u = ui.scale() as f32; let t = (q.0 as f32 + d.0 * 3.9 * u, q.1 as f32 + d.1 * 3.9 * u);
    for (w, c) in [((u * 0.26).max(4.0), INK), ((u * 0.14).max(2.0), rgb(0xffd75a))] { for s in [-1.0, 1.0] { cv.line(t.0, t.1, t.0 - (d.0 - s * d.1) * u * 0.4, t.1 - (d.1 + s * d.0) * u * 0.4, w, c); } }
}
