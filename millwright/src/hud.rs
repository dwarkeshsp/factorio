//! Drawing the interface: windows, slots, tooltips, the panel that describes what the pointer is over, and the pointer.
use crate::gfx::*;
use crate::layout::is_belt;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::view::Sprites;
use crate::world::*;

pub const PANEL: C = rgb(0x262c33);
pub const PANEL_HI: C = rgb(0x323a43);
pub const EDGE: C = rgb(0x12161a);
pub const SLOT: C = rgb(0x3d4650);

pub fn short(n: u64) -> String { if n >= 10_000_000 { format!("{}M", n / 1_000_000) } else if n >= 10_000 { format!("{}k", n / 1000) } else if n >= 1000 { format!("{}.{}k", n / 1000, n % 1000 / 100) } else { n.to_string() } }

pub fn interface(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui, scene: &[Elem]) {
    let p = &*g.p;
    // Research box and quickbar backs.
    for e in scene { if let Elem::Area { r, act } = e { if *act == Act::OpenTech || (*act == Act::Panel && r.y > 300) { cv.rect(r.x, r.y, r.w, r.h, a(PANEL, 235)); cv.frame(r.x, r.y, r.w, r.h, 1, EDGE); } } }
    for e in scene { crate::combat_view::backs(cv, g, e); }
    hover_panel(cv, sp, g, ui);
    for (i, m) in g.messages.iter().rev().filter(|m| g.s.world.tick - m.1 < 300).take(5).enumerate() { cv.text_o(12, ui.h - 84 - i as i32 * 20, &m.0, 13, rgb(0xffe9b0)); }
    for e in scene {
        match e {
            Elem::Panel { r, title } => { cv.rect(r.x - 2, r.y - 2, r.w + 4, r.h + 4, EDGE); cv.rect(r.x, r.y, r.w, r.h, PANEL); cv.rect(r.x, r.y, r.w, 32, PANEL_HI); cv.rect(r.x, r.y + 32, r.w, 2, ACCENT); cv.text(r.x + 12, r.y + 7, title, 14, true, TEXT); }
            Elem::Label { x, y, size, bold, text, c } => { cv.text(*x, *y, text, *size, *bold, *c); }
            Elem::Slot { r, item, n, dim, mark, act } => {
                let hot = r.has(ui.mouse) && *act != Act::Panel;
                cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if hot { rgb(0x5a6a76) } else if *mark { rgb(0x2f6f68) } else { SLOT });
                if let Some(i) = item { let k = r.w - 8; let s = sp.icon(p, *i, k); cv.blit_a(&s, r.x + 4, r.y + 3, if *dim { 90 } else { 255 }, None); }
                if *n > 0 && item.is_some() { let t = short(*n as u64); let tw = cv.text_width(&t, 11, true); cv.text_o(r.x + r.w - tw - 3, r.y + r.h - 16, &t, 11, TEXT); }
            }
            Elem::Bar { r, k, c } => { cv.rect(r.x - 1, r.y - 1, r.w + 2, r.h + 2, EDGE); cv.rect(r.x, r.y, r.w, r.h, rgb(0x1a1f24)); cv.rect(r.x, r.y, r.w * k.clamp(&0, &100) / 100, r.h, *c); }
            Elem::Button { r, text, on, .. } => { let hot = r.has(ui.mouse); cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if !on { rgb(0x39424b) } else if hot { rgb(0x4fd0bd) } else { rgb(0x2b8a7d) }); let tw = cv.text_width(text, 12, true); cv.text(r.x + (r.w - tw) / 2, r.y + (r.h - 17) / 2, text, 12, true, TEXT); }
            Elem::Line { x0, y0, x1, y1, c } => { cv.line(*x0 as f32, *y0 as f32, *x1 as f32, *y1 as f32, 2.0, *c); }
            Elem::TechCard { r, t, sel } => {
                let tech = &p.techs[*t];
                let c = if g.s.research.done[*t] { rgb(0x2c5a43) } else if g.can_research(*t) || (tech.trigger.is_some() && tech.prereqs.iter().all(|q| g.s.research.done[*q])) { rgb(0x5a512c) } else { rgb(0x4a2f33) };
                cv.rect(r.x - 2, r.y - 2, r.w + 4, r.h + 4, if *sel { ACCENT } else { EDGE }); cv.rect(r.x, r.y, r.w, r.h, if r.has(ui.mouse) { mix(c, TEXT, 15) } else { c });
                let ic = tech.unlocks.first().map(|r| p.recipes[*r].item).or(tech.packs.last().copied());
                if let Some(i) = ic { let s = sp.icon(p, i, 34); cv.blit(&s, r.x + 6, r.y + 30); }
                // Names that do not fit on one line go onto two.
                let (mut a0, mut b0) = (String::new(), String::new());
                for word in tech.name.split(' ') { if b0.is_empty() && cv.text_width(&format!("{a0} {word}"), 11, true) < r.w - 12 { if !a0.is_empty() { a0.push(' '); } a0 += word; } else { if !b0.is_empty() { b0.push(' '); } b0 += word; } }
                cv.text(r.x + 6, r.y + 2, &a0, 11, true, TEXT); cv.text(r.x + 6, r.y + 15, &b0, 11, true, TEXT);
                let st = if g.s.research.done[*t] { "Researched" } else if g.s.research.current == Some(*t) { "In progress" } else if tech.trigger.is_some() { "Make items" } else if g.can_research(*t) { "Available" } else { "Locked" };
                cv.text(r.x + 48, r.y + 48, st, 11, false, SOFT);
            }
            Elem::Area { .. } => {}
        }
    }
    // Tooltip for the slot under the pointer.
    let tip = scene.iter().rev().find_map(|e| match e { Elem::Slot { r, item: Some(i), act, .. } if r.has(ui.mouse) => Some((*i, *act)), _ => None });
    if let Some((i, act)) = tip { tooltip(cv, sp, g, ui, i, act); }
    // The pointer, with what is in the hand beside it.
    let (mx, my) = ui.mouse;
    if let Some(i) = g.s.player.hand.get() { let s = sp.icon(p, i, 28); cv.blit(&s, mx + 12, my + 12); let t = g.s.player.hand.n.to_string(); cv.text_o(mx + 30, my + 28, &t, 12, TEXT); }
    for (c, o) in [(EDGE, 1), (rgb(0xffffff), 0)] { for k in 0..14 { let len = if k < 11 { k * 7 / 10 + 1 } else { (13 - k).max(1) }; cv.rect(mx - o, my + k - o, len + 2 * o, 1 + 2 * o, c); } }
}

fn tooltip(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui, item: Id, act: Act) {
    let p = &*g.p;
    let it = &p.items[item as usize];
    let recipe = match act { Act::Recipe(r) | Act::Pick(r) => Some(r), Act::Panel | Act::Quick(_) => p.recipe_for(item), _ => None };
    let mut lines: Vec<(Option<Id>, String, C)> = vec![];
    if let Some(r) = recipe {
        let rec = &p.recipes[r];
        lines.push((None, format!("Takes {}.{} s{}", rec.ticks / 60, rec.ticks % 60 / 6, if rec.count > 1 { format!(", makes {}", rec.count) } else { String::new() }), SOFT));
        let have = g.stock();
        for (i, n) in &rec.ingr { let h = have[*i as usize]; lines.push((Some(*i), format!("{} x {}   (have {})", n, p.items[*i as usize].name, h), if h >= *n as i64 || p.fluid(*i) { TEXT } else { BAD })); }
        if rec.smelt { lines.push((None, "Smelted in a furnace".into(), SOFT)); }
    }
    if let Some(r) = recipe { let rec = &p.recipes[r]; if rec.products.len() > 1 { for (i, n) in &rec.products { lines.push((Some(*i), format!("makes {} {}", n, p.items[*i as usize].name.to_lowercase()), TEXT)); } } }
    if let Some(m) = it.module { for (n, t) in [(m.speed, "speed"), (m.power, "energy use"), (m.productivity, "productivity")] { if n != 0 { lines.push((None, format!("{}{}% {}", if n > 0 { "+" } else { "" }, n, t), TEXT)); } } }
    if let Some(a) = p.combat.ammo_of[item as usize] { lines.push((None, format!("{} shots of {} damage", a.shots, a.damage / 1000), SOFT)); }
    if let Some(a) = p.combat.gun_of[item as usize] { lines.push((None, format!("Range {}, {} shots a second", a.range, a.per_second), SOFT)); }
    if Some(item) == p.combat.grenade_item { let q = &p.combat.grenade; lines.push((None, format!("Hold it and click to throw, up to {} tiles", q.range), SOFT)); lines.push((None, format!("{} damage to everything within {}.{} tiles", q.damage / 1000, q.radius_x100 / 100, q.radius_x100 % 100 / 10), SOFT)); }
    if Some(item) == p.combat.repair_item { lines.push((None, "Hold left click on a damaged building to mend it".into(), SOFT)); }
    if it.fuel_j > 0 { lines.push((None, format!("Fuel: {} MJ", it.fuel_j / 1_000_000), SOFT)); }
    if let Some(e) = it.place {
        let q = &p.ents[e as usize];
        lines.push((None, format!("Builds a {} by {} building", q.w, q.h), SOFT));
        let t = match q.kind {
            Kind::Drill => format!("Mines {}.{:02} ore a second from a {} by {} area", q.speed_pm / 1000, q.speed_pm % 1000 / 10, q.area, q.area), Kind::Inserter => format!("Moves {}.{:02} items a second, {} tile reach", 60 / q.cycle, 6000 / q.cycle % 100, q.range),
            Kind::Furnace | Kind::Assembler => format!("Crafting speed {}.{:02}", q.speed_pm / 1000, q.speed_pm % 1000 / 10), Kind::Belt | Kind::Splitter => format!("Carries {} items a second", q.speed * 15 / 8), Kind::Underground => format!("Runs up to {} tiles", q.range),
            Kind::Chest => format!("Holds {} stacks", q.slots), Kind::Pole => format!("Powers a {} by {} area, wire reach {}.{}", q.supply, q.supply, q.wire_x10 / 10, q.wire_x10 % 10), Kind::Engine => "Turns steam into 900 kW of electricity".into(),
            Kind::Boiler => "Burns fuel to turn water into steam for two engines".into(), Kind::Pump => "Stands on a shore and pumps water".into(), Kind::Lab => "Uses science packs to research".into(), Kind::PipeGround => format!("Runs up to {} tiles underground", q.range), Kind::Tank => "Holds 25,000 units of a fluid".into(), Kind::Mover => "Pushes 1,200 units a second one way".into(), Kind::Solar => "Makes 60 kW in full sun".into(), Kind::Accumulator => "Stores 5 MJ for the night".into(), Kind::Pumpjack => "Stands on an oil well".into(),
            Kind::Beacon => format!("Shares its modules with machines in a {} by {} area", q.area, q.area), Kind::Silo => "Builds and launches a rocket".into(), Kind::Radar => "Maps the land around it".into(), Kind::Lamp => "Lights up at night".into(), Kind::Wall => "Holds enemies up".into(), Kind::Turret => format!("Shoots enemies within {} tiles, using magazines", p.combat.turret.range), _ => String::new(),
        };
        if !t.is_empty() { lines.push((None, t, SOFT)); }
        if q.power > 0 && !matches!(q.kind, Kind::Engine | Kind::Solar | Kind::Accumulator) { lines.push((None, format!("Uses {} kW {}", q.power * 60 / 1000, if q.burner { "of fuel" } else { "of electricity" }), SOFT)); }
    }
    let tw = lines.iter().map(|l| cv.text_width(&l.1, 12, false) + if l.0.is_some() { 26 } else { 0 }).max().unwrap_or(0).max(cv.text_width(&it.name, 14, true)) + 24;
    let th = 34 + lines.len() as i32 * 22;
    let (x, y) = (if ui.mouse.0 + 20 + tw > ui.w { ui.mouse.0 - tw - 12 } else { ui.mouse.0 + 20 }.max(4), (ui.mouse.1 + 14).min(ui.h - th - 4));
    cv.rect(x - 2, y - 2, tw + 4, th + 4, ACCENT); cv.rect(x, y, tw, th, rgb(0x1b2025));
    cv.text(x + 12, y + 6, &it.name, 14, true, TEXT);
    for (k, (ic, t, c)) in lines.iter().enumerate() { let yy = y + 30 + k as i32 * 22; let mut xx = x + 12; if let Some(i) = ic { let s = sp.icon(p, *i, 20); cv.blit(&s, xx, yy); xx += 26; } cv.text(xx, yy + 1, t, 12, false, *c); }
}

/// The panel at the right that describes what the pointer is over.
fn hover_panel(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    if !g.s.player.aim_world || ui.open == Open::Map { return; }
    let p = &*g.p;
    let (wx, wy) = g.s.player.aim;
    let (tx, ty) = (wx.div_euclid(T), wy.div_euclid(T));
    let mut lines: Vec<(Option<Id>, String, C)> = vec![];
    let title;
    if !g.s.world.is_charted(tx, ty) { return; }
    if let Some((t, l)) = crate::combat_view::describe(g, wx, wy) { title = t; lines = l; }
    else if let Some(e) = g.s.world.get(g.entity_under(wx, wy)) {
        let q = &p.ents[e.p as usize];
        title = q.name.clone();
        if !matches!(q.kind, Kind::Tree | Kind::Rock | Kind::Chest | Kind::Pole | Kind::Pipe | Kind::PipeGround | Kind::Tank | Kind::Wall | Kind::Nest | Kind::Worm) && !is_belt(q.kind) { lines.push((None, e.status.text().into(), if e.status.bad() { BAD } else if e.status == Status::Working { GOOD } else { SOFT })); }
        if let Some(r) = e.recipe { if q.kind == Kind::Assembler { let r = &p.recipes[r as usize]; lines.push((Some(r.item), format!("Makes {}", r.name.to_lowercase()), TEXT)); } }
        let mut held: Vec<(Id, u32)> = vec![];
        for s in e.slots.iter().chain(&e.out) { if s.n > 0 { match held.iter_mut().find(|h| h.0 == s.item) { Some(h) => h.1 += s.n, None => held.push((s.item, s.n)) } } }
        for t in &e.tracks { for l in &t.lanes { for i in l { match held.iter_mut().find(|h| h.0 == i.0) { Some(h) => h.1 += 1, None => held.push((i.0, 1)) } } } }
        for (i, n) in held.iter().take(8) { lines.push((Some(*i), format!("{} {}", n, p.items[*i as usize].name.to_lowercase()), TEXT)); }
        if q.burner { lines.push(match e.fuel.get() { Some(i) => (Some(i), format!("{} as fuel", e.fuel.n), TEXT), None => (None, "No fuel in stock".into(), SOFT) }); }
        for f in ui.facts(g, e) { lines.push((None, f, SOFT)); }
        for (i, n) in &q.drops { lines.push((Some(*i), format!("Gives {} {}", n, p.items[*i as usize].name.to_lowercase()), TEXT)); }
    } else {
        let Some(i) = World::ix(tx, ty) else { return };
        let o = g.s.world.ore[i];
        if o.n == 0 { return; }
        title = p.items[o.item as usize].name.clone();
        lines.push((Some(o.item), if o.item == p.crude { format!("Yield {}%. Needs a pumpjack", o.n / 300) } else { format!("{} in this tile", o.n) }, TEXT));
    }
    let (x, y, w, h) = (ui.w - 214, 270, 206, 32 + lines.len() as i32 * 21);
    cv.rect(x, y, w, h, a(PANEL, 235)); cv.frame(x, y, w, h, 1, EDGE);
    cv.text(x + 10, y + 5, &title, 13, true, TEXT);
    for (k, (ic, t, c)) in lines.iter().enumerate() { let yy = y + 28 + k as i32 * 21; let mut xx = x + 10; if let Some(i) = ic { let s = sp.icon(p, *i, 18); cv.blit(&s, xx, yy); xx += 23; } cv.text(xx, yy, t, 11, false, *c); }
}
