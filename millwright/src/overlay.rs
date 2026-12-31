//! Plans drawn over the world: ghosts, marks, what a planning tool has hold of, and a blueprint in the hand.
use crate::art;
use crate::gfx::*;
use crate::plans::*;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::view::Sprites;
use crate::world::*;

const GHOST: C = rgb(0x6fb7ff);

/// Fish as shadows under the water, with a red cross on those that are to be caught.
pub fn fish(cv: &mut Canvas, g: &Game, at: &dyn Fn(i32, i32) -> (i32, i32), z: i32, area: (i32, i32, i32, i32)) {
    let f = g.fish();
    let (i, j) = (f.partition_point(|h| h.1 < area.1 - 2), f.partition_point(|h| h.1 <= area.3 + 2));
    for h in f[i..j].iter().filter(|h| (area.0 - 2..=area.2 + 2).contains(&h.0)) {
        let (x, y, right) = g.swims(*h);
        let (s, u) = (at(x, y), z as f32); let (x, y, d) = (s.0 as f32, s.1 as f32, if right { u } else { -u });
        let wag = (((g.s.world.tick / 4 + h.0 as u64) % 6) as f32 - 2.5) * 0.03 * u;
        let c = [10, 30, 42, 150];
        cv.line(x - 0.22 * d, y, x + 0.22 * d, y, 0.26 * u, c); cv.line(x + 0.2 * d, y, x + 0.42 * d, y, 0.12 * u, c);
        for k in [-1.0, 1.0] { cv.line(x - 0.34 * d, y, x - 0.58 * d, y + wag + k * 0.14 * u, 0.08 * u, c); }
        cv.line(x - 0.05 * d, y - 0.06 * u, x + 0.2 * d, y - 0.06 * u, 0.05 * u, [150, 190, 190, 70]);
        if g.s.player.plans.fish.contains_key(&crate::plans::tile(h.0, h.1)) { let k = 0.3 * u; for q in [k, -k] { cv.line(x - k, y - q, x + k, y + q, 0.12 * u, rgb(0xf0453a)); } }
    }
}

/// Draw planned floors: a pane of the floor's colour with its picture on it.
pub fn floors(cv: &mut Canvas, sp: &mut Sprites, p: &Protos, list: &[(i32, i32, Id)], x0: i32, y0: i32, z: i32, alpha: u32, tint: Option<C>) {
    for (x, y, i) in list {
        let q = p.items[*i as usize].color; let c = tint.unwrap_or([q[0], q[1], q[2], 255]);
        let (sx, sy) = (x0 + x * z, y0 + y * z);
        cv.rect(sx, sy, z, z, a(c, (alpha * 120 / 255) as u8)); cv.frame(sx, sy, z, z, 1, a(c, (alpha * 200 / 255) as u8));
        if z >= 16 { let k = z / 2; let s = sp.icon(p, *i, k); cv.blit_a(&s, sx + (z - k) / 2, sy + (z - k) / 2, alpha, tint); }
    }
}

/// Draw planned things with tile (0, 0) at a point. `look` gives each its strength and tint.
pub fn parts(cv: &mut Canvas, sp: &mut Sprites, p: &Protos, list: &[Ghost], x0: i32, y0: i32, z: i32, look: &dyn Fn(usize) -> (u32, Option<C>)) {
    let belt = |k: Kind| matches!(k, Kind::Belt | Kind::Underground | Kind::Splitter);
    let pipes: std::collections::BTreeSet<(i32, i32)> = list.iter().filter(|g| matches!(p.ents[g.p as usize].kind, Kind::Pipe | Kind::PipeGround)).map(|g| (g.x, g.y)).collect();
    let mut order: Vec<usize> = (0..list.len()).collect();
    order.sort_by_key(|i| { let g = &list[*i]; let k = p.ents[g.p as usize].kind; (k != Kind::Rail, k != Kind::Belt, g.y + World::dims(p, g.p, g.dir).1, g.x) });
    for i in order {
        let g = &list[i];
        let q = &p.ents[g.p as usize];
        let (alpha, tint) = look(i);
        let n = g.set.setup.nudge;
        let (sx, sy) = (x0 + g.x * z + n.0 as i32 * z / T, y0 + g.y * z + n.1 as i32 * z / T);
        let (w, h) = World::dims(p, g.p, g.dir);
        if q.kind == Kind::Rail { crate::train_view::piece(cv, sp, g.dir, (sx, sy), z, alpha, tint); continue; }
        if belt(q.kind) {
            let part = if q.kind == Kind::Underground { if g.entrance { 1 } else { 2 } } else { 0 };
            for ty in 0..h { for tx in 0..w { let s = sp.belt(g.dir, None, 0, art::tier(q.speed), part, z); cv.blit_a(&s, sx + tx * z, sy + ty * z, alpha, tint); } }
        }
        if q.kind != Kind::Belt {
            let pose = if q.kind == Kind::Pipe { (0..4).filter(|d| pipes.contains(&(g.x + DX[*d], g.y + DY[*d]))).map(|d| 1 << d).sum() } else { g.dir };
            let s = sp.entity(p, g.p, pose, 0, if q.kind == Kind::Underground { g.entrance } else { false }, z);
            cv.blit_a(&s.0, sx, sy, alpha, tint);
        }
        if q.kind == Kind::Inserter { let (dx, dy) = (DX[g.dir as usize] as f32, DY[g.dir as usize] as f32); let u = z as f32; let c = (sx as f32 + u / 2.0, sy as f32 + u / 2.0); cv.line(c.0, c.1 - 0.25 * u, c.0 + dx * 0.7 * u, c.1 + dy * 0.7 * u - 0.2 * u, 0.12 * u, a(tint.unwrap_or(art::inserter_color(&q.id)), alpha as u8)); }
        if let Some(r) = g.set.recipe { let k = (w * z * 2 / 5).max(8); let s = sp.recipe(p, r as usize, k); cv.blit_a(&s, sx + (w * z - k) / 2, sy + (h * z - k) / 2, alpha, None); }
        if z >= 16 { modules(cv, sp, p, &g.mods, g.mods.len(), 0, (sx, sy, w * z, h * z), z, alpha); }
    }
}

/// A row of modules along the bottom of a machine that has `slots` of them, from the slot `at` on.
fn modules(cv: &mut Canvas, sp: &mut Sprites, p: &Protos, list: &[Id], slots: usize, at: usize, r: (i32, i32, i32, i32), z: i32, alpha: u32) {
    let k = z * 7 / 16;
    for (i, m) in list.iter().enumerate() { let x = r.0 + r.2 / 2 + ((i + at) as i32 * 2 - slots as i32) * (k + 2) / 2; let y = r.1 + r.3 - k - 2; cv.rect(x - 1, y - 1, k + 2, k + 2, [20, 24, 28, (alpha * 190 / 255) as u8]); let s = sp.icon(p, *m, k); cv.blit_a(&s, x, y, alpha, None); }
}

/// With details shown: filters on inserters, the preferred sides of splitters, and the modules in machines.
fn details(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let (p, z) = (&*g.p, ui.scale());
    if !ui.alt || z < 16 { return; }
    let (a0, b0) = (ui.to_world(g, (0, 0)), ui.to_world(g, (ui.w, ui.h)));
    for e in g.s.world.within(a0.0.div_euclid(T) - 3, a0.1.div_euclid(T) - 3, b0.0.div_euclid(T) + 3, b0.1.div_euclid(T) + 3) {
        let (sx, sy) = ui.to_screen(g, e.x * T, e.y * T);
        let k = z * 7 / 16;
        let held: Vec<Id> = e.mods.iter().filter(|m| m.n > 0).map(|m| m.item).collect();
        let r = (sx, sy, e.w * z, e.h * z);
        modules(cv, sp, p, &held, e.mods.len(), 0, r, z, 255);
        // Those it still waits for are faint.
        modules(cv, sp, p, &g.lacks(e.id), e.mods.len(), held.len(), r, z, 110);
        if e.setup.plain() { continue; }
        let c = (sx + e.w * z / 2, sy + e.h * z / 2);
        // What a chest asks for, up to four things.
        for (n, i) in e.setup.wanted().iter().map(|a| &a.item).take(4).enumerate() { let k = z * 3 / 8; let (x, y) = (sx + z / 2 + (n as i32 % 2 * 2 - 1) * k / 2 - k / 2, sy + z / 2 + (n as i32 / 2 * 2 - 1) * k / 2 - k / 2); cv.rect(x, y, k, k, [20, 24, 28, 190]); let s = sp.icon(p, *i, k); cv.blit(&s, x, y); }
        if let Some(i) = e.setup.filters.first() { cv.rect(c.0 - k / 2 - 1, c.1 - k / 2 - 1, k + 2, k + 2, [20, 24, 28, 190]); let s = sp.icon(p, *i, k); cv.blit(&s, c.0 - k / 2, c.1 - k / 2); if e.setup.except { cv.line((c.0 - k / 2) as f32, (c.1 + k / 2) as f32, (c.0 + k / 2) as f32, (c.1 - k / 2) as f32, 2.0, rgb(0xf0453a)); } }
        // An arrowhead on the side a splitter prefers, at the back for input and the front for output.
        if p.ents[e.p as usize].kind == Kind::Splitter { for (io, m) in e.setup.prio.iter().enumerate().filter(|m| *m.1 != 0) {
            let d = e.dir as usize; let (f, l) = ((DX[d] as f32, DY[d] as f32), (DX[(d + 3) % 4] as f32, DY[(d + 3) % 4] as f32));
            let u = z as f32; let (side, along) = (-0.5 * *m as f32, if io == 0 { -0.28 } else { 0.28 });
            let at = |s: f32, a: f32| (c.0 as f32 + (l.0 * s + f.0 * a) * u, c.1 as f32 + (l.1 * s + f.1 * a) * u);
            let (tip, a1, a2) = (at(side, along + 0.13), at(side - 0.16, along - 0.07), at(side + 0.16, along - 0.07));
            for (w, col) in [(0.13, rgb(0x14100f)), (0.07, rgb(0xffd75a))] { cv.line(a1.0, a1.1, tip.0, tip.1, w * u, col); cv.line(a2.0, a2.1, tip.0, tip.1, w * u, col); }
        } }
    }
}

pub fn plans(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    let (p, z) = (&*g.p, ui.scale());
    details(cv, sp, g, ui);
    let l = &g.s.player.plans;
    let at = |x: i32, y: i32| ui.to_screen(g, x * T, y * T);
    let seen = |x: i32, y: i32| { let (sx, sy) = at(x, y); sx > -6 * z && sy > -6 * z && sx < ui.w + 6 * z && sy < ui.h + 6 * z };
    let o = at(0, 0);
    // The corner of the world is far off screen, so parts are drawn from the tile at the screen's middle.
    let c = g.s.player.tile();
    let _ = o;
    let cs = at(c.0, c.1);
    let near: Vec<Ghost> = l.ghosts.values().filter(|q| seen(q.x, q.y)).map(|q| q.moved(-c.0, -c.1)).collect();
    let tiles: Vec<(i32, i32, Id)> = l.floors.iter().map(|(t, i)| { let q = untile(*t); (q.0, q.1, *i) }).filter(|q| seen(q.0, q.1)).map(|q| (q.0 - c.0, q.1 - c.1, q.2)).collect();
    floors(cv, sp, p, &tiles, cs.0, cs.1, z, 150, Some(GHOST));
    for (list, col) in [(&l.lifts, rgb(0xf0453a)), (&l.litter, rgb(0xf0905a))] { for t in list { let q = untile(*t); if !seen(q.0, q.1) { continue; } let m = at(q.0, q.1); let k = z as f32; let (x, y) = (m.0 as f32, m.1 as f32); cv.line(x + 0.25 * k, y + 0.25 * k, x + 0.75 * k, y + 0.75 * k, 0.1 * k, col); cv.line(x + 0.75 * k, y + 0.25 * k, x + 0.25 * k, y + 0.75 * k, 0.1 * k, col); } }
    parts(cv, sp, p, &near, cs.0, cs.1, z, &|_| (135, Some(GHOST)));
    let cars: Vec<crate::motorpool::CarPlan> = g.s.garage.ghosts.values().map(|q| q.moved(-c.0, -c.1)).collect();
    crate::vehicle_view::planned(cv, sp, p, &cars, cs.0, cs.1, z, &|_| (135, Some(GHOST)));
    let cross = |cv: &mut Canvas, id: u32, c: C| { let Some(e) = g.s.world.get(id) else { return }; if !seen(e.x, e.y) { return; } let m = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2); let k = (e.w.min(e.h) * z) as f32 * 0.3; let (x, y) = (m.0 as f32, m.1 as f32); for (cc, w) in [(rgb(0x14100f), 0.5), (c, 0.26)] { cv.line(x - k, y - k, x + k, y + k, w * k, cc); cv.line(x + k, y - k, x - k, y + k, w * k, cc); } };
    for id in l.decon.keys() { cross(cv, *id, rgb(0xf0453a)); }
    let arrow = |cv: &mut Canvas, id: u32, c: C| { let Some(e) = g.s.world.get(id) else { return }; if !seen(e.x, e.y) { return; } let m = ui.to_screen(g, e.cx2() * T / 2, e.cy2() * T / 2); let k = (e.w.min(e.h) * z) as f32 * 0.3; let (x, y) = (m.0 as f32, m.1 as f32); for (cc, w) in [(rgb(0x14100f), 0.5), (c, 0.26)] { cv.line(x, y + k, x, y - k, w * k, cc); cv.line(x - 0.7 * k, y - 0.25 * k, x, y - k, w * k, cc); cv.line(x + 0.7 * k, y - 0.25 * k, x, y - k, w * k, cc); } };
    for id in l.upgrade.keys() { arrow(cv, *id, rgb(0xffd75a)); }
    let mut tool = g.tool();
    if ui.select.is_none() { crate::train_view::plans(cv, sp, g, ui, None); }
    let aim = (g.s.player.aim.0.div_euclid(T), g.s.player.aim.1.div_euclid(T));
    // A drag with a planning tool: its frame, and everything it would act on.
    if let Some((from, right)) = ui.select {
        if tool == Tool::Upgrade && right { tool = Tool::Downgrade; }
        let other = other_way(tool, right, ui.shift, ui.ctrl);
        let color = match tool { Tool::Decon if !other => rgb(0xf0453a), Tool::Copy | Tool::NewPrint => rgb(0x6fd08c), Tool::Cut => rgb(0xf0905a), Tool::Upgrade if !other => rgb(0xffd75a), _ => GHOST };
        let (a0, b0) = ((from.0.min(aim.0), from.1.min(aim.1)), (from.0.max(aim.0) + 1, from.1.max(aim.1) + 1));
        let (s0, s1) = (at(a0.0, a0.1), at(b0.0, b0.1));
        cv.rect(s0.0, s0.1, s1.0 - s0.0, s1.1 - s0.1, a(color, 26)); cv.frame(s0.0, s0.1, s1.0 - s0.0, s1.1 - s0.1, 2, color);
        let (ids, gs) = g.chosen(tool, other, from, aim);
        for i in &ids { let e = g.s.world.get(*i).unwrap(); let q = at(e.x, e.y); cv.rect(q.0 + 1, q.1 + 1, e.w * z - 2, e.h * z - 2, a(color, 60)); cv.frame(q.0 + 1, q.1 + 1, e.w * z - 2, e.h * z - 2, 2, color); }
        for i in &gs { let e = &l.ghosts[i]; let d = World::dims(p, e.p, e.dir); let q = at(e.x, e.y); cv.frame(q.0 + 1, q.1 + 1, d.0 * z - 2, d.1 * z - 2, 2, color); }
        let (fl, ly) = g.chosen_tiles(tool, other, from, aim, !ids.is_empty() || !gs.is_empty());
        let fi = if tool == Tool::Decon { g.fish_in(other, from, aim) } else { vec![] };
        for t in &fi { let q = g.swims(untile(*t)); let q = at(q.0.div_euclid(T), q.1.div_euclid(T)); cv.frame(q.0, q.1, z, z, 2, color); }
        for t in fl.iter().chain(&ly) { let q = at(t.0, t.1); cv.rect(q.0 + 1, q.1 + 1, z - 2, z - 2, a(color, 70)); }
        crate::train_view::plans(cv, sp, g, ui, Some((tool, other, from, aim, color)));
        let coaches = g.chosen_coaches(tool, other, from, aim);
        let n = ids.len() + gs.len() + fl.len() + ly.len() + fi.len() + coaches.0.len() + coaches.1.len() + crate::vehicle_view::chosen(cv, g, ui, tool, other, from, aim, color);
        cv.text_o(s0.0.max(6), (s0.1 - 20).max(6), &format!("{} by {}: {n} thing{}", b0.0 - a0.0, b0.1 - a0.1, if n == 1 { "" } else { "s" }), 12, color);
    }
    // A blueprint in the hand: green where it fits, blue where it stands already, yellow for a tree to clear, red where it cannot go.
    if let (Some(pr), true) = (g.held_print(), g.s.player.aim_world) {
        let (x, y) = match ui.sweep { Some(Sweep::Stamp { first, .. }) => g.next_corner(pr, first), _ => g.print_corner(pr) };
        let looks: Vec<C> = pr.parts.iter().map(|q| match g.fit_plan(&q.moved(x, y), (ui.shift && ui.ctrl) as u8 * 2) { Fit::Free => rgb(0x58f08a), Fit::Same => rgb(0x58a0ff), Fit::Swap => rgb(0xffd75a), Fit::Wild | Fit::Fill if ui.shift => rgb(0xffd75a), Fit::Turn | Fit::Blocked if ui.shift && ui.ctrl => rgb(0xffa03a), _ => rgb(0xff3a2a) }).collect();
        let s = at(x, y);
        for t in &pr.tiles { let c = match g.fit_floor(t.2, t.0 + x, t.1 + y) { Fit::Same => rgb(0x58a0ff), Fit::Blocked => rgb(0xff3a2a), _ => rgb(0x58f08a) }; floors(cv, sp, p, &[*t], s.0, s.1, z, 170, Some(c)); }
        if let Some(q) = pr.grid { cv.frame(s.0 - q.ox * z, s.1 - q.oy * z, q.w * z, q.h * z, 1, rgb(0xffd75a)); }
        parts(cv, sp, p, &pr.parts, s.0, s.1, z, &|i| (190, Some(looks[i])));
        crate::train_view::planned(cv, sp, p, &pr.coaches, s.0, s.1, z, 190, Some(rgb(0x58f08a)));
        crate::vehicle_view::planned(cv, sp, p, &pr.cars, s.0, s.1, z, &|i| (190, Some(match g.fit_car(&pr.cars[i].moved(x, y)) { Fit::Free => rgb(0x58f08a), Fit::Same => rgb(0x58a0ff), Fit::Wild if ui.shift => rgb(0xffd75a), Fit::Blocked if ui.shift && ui.ctrl => rgb(0xffa03a), _ => rgb(0xff3a2a) })));
        for (q, c) in pr.parts.iter().zip(&looks) { let d = World::dims(p, q.p, q.dir); cv.frame(s.0 + q.x * z, s.1 + q.y * z, d.0 * z, d.1 * z, 1, a(*c, 170)); }
    }
}
