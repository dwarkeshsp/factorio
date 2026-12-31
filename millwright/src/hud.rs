//! Drawing the interface: windows, slots, tooltips, the panel that describes what the pointer is over, and the pointer.
use crate::gfx::*;
use crate::layout::is_belt;
use crate::pedia::Topic;
use crate::proto::*;
use crate::robots::Task;
use crate::sim::Game;
use crate::ui::*;
use crate::view::Sprites;
use crate::windows::art_of;
use crate::world::*;

pub const PANEL: C = rgb(0x262c33);
pub const PANEL_HI: C = rgb(0x323a43);
pub const EDGE: C = rgb(0x12161a);
pub const SLOT: C = rgb(0x3d4650);

pub fn short(n: u64) -> String { if n >= 10_000_000 { format!("{}M", n / 1_000_000) } else if n >= 10_000 { format!("{}k", n / 1000) } else if n >= 1000 { format!("{}.{}k", n / 1000, n % 1000 / 100) } else { n.to_string() } }

pub fn interface(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui, scene: &[Elem]) {
    let p = &*g.p;
    // Research box and quickbar backs.
    for e in scene { if let Elem::Area { r, act } = e { if *act == Act::OpenTech || (*act == Act::Panel && r.y > 530 && r.h < 190) { cv.rect(r.x, r.y, r.w, r.h, a(PANEL, 235)); cv.frame(r.x, r.y, r.w, r.h, 1, EDGE); } } }
    crate::keys::draw(cv, sp, g, ui);
    for e in scene { crate::combat_view::backs(cv, g, e); if let Elem::Area { r, act: Act::Alert(a, i) } = e { crate::alerts::back(cv, sp, g, ui, r, *a, *i); } }
    hover_panel(cv, sp, g, ui);
    for e in scene {
        match e {
            Elem::Panel { r, title } => { cv.rect(r.x - 2, r.y - 2, r.w + 4, r.h + 4, EDGE); cv.rect(r.x, r.y, r.w, r.h, PANEL); cv.rect(r.x, r.y, r.w, 32, PANEL_HI); cv.rect(r.x, r.y + 32, r.w, 2, ACCENT); cv.text(r.x + 12, r.y + 7, title, 14, true, TEXT); }
            Elem::Label { x, y, size, bold, text, c } => { cv.text(*x, *y, text, *size, *bold, *c); }
            Elem::Slot { r, item, n, dim, mark, act } => {
                let hot = r.has(ui.mouse) && *act != Act::Panel;
                cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if hot { rgb(0x5a6a76) } else if *mark { rgb(0x2f6f68) } else { SLOT });
                if let Some(i) = item { let k = r.w - 8; let s = match act { Act::Recipe(q) | Act::Pick(q) | Act::Look(q) => sp.recipe(p, *q, k), _ => sp.icon(p, *i, k) }; cv.blit_a(&s, r.x + 4, r.y + 3, if *dim { 90 } else { 255 }, None); }
                if *n > 0 && item.is_some() { let t = short(*n as u64); let tw = cv.text_width(&t, 11, true); cv.rect(r.x + r.w - tw - 5, r.y + r.h - 14, tw + 4, 13, [14, 18, 21, 165]); cv.text_o(r.x + r.w - tw - 3, r.y + r.h - 16, &t, 11, TEXT); }
            }
            Elem::Bar { r, k, c } => { cv.rect(r.x - 1, r.y - 1, r.w + 2, r.h + 2, EDGE); cv.rect(r.x, r.y, r.w, r.h, rgb(0x1a1f24)); cv.rect(r.x, r.y, r.w * k.clamp(&0, &100) / 100, r.h, *c); }
            Elem::Button { r, text, on, .. } => { let hot = r.has(ui.mouse); cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if !on { rgb(0x39424b) } else if hot { rgb(0x4fd0bd) } else { rgb(0x2b8a7d) }); let tw = cv.text_width(text, 12, true); cv.text(r.x + (r.w - tw) / 2, r.y + (r.h - 17) / 2, text, 12, true, if *on { TEXT } else { rgb(0x7f8a94) }); }
            Elem::Line { x0, y0, x1, y1, c } => { cv.line(*x0 as f32, *y0 as f32, *x1 as f32, *y1 as f32, 2.0, *c); }
            Elem::TechCard { r, t, sel } => {
                let tech = &p.techs[*t];
                let c = if g.s.research.done[*t] { rgb(0x2c5a43) } else if g.can_research(*t) || g.can_queue(*t) || (tech.trigger.is_some() && tech.prereqs.iter().all(|q| g.s.research.done[*q])) { rgb(0x5a512c) } else { rgb(0x4a2f33) };
                cv.rect(r.x - 2, r.y - 2, r.w + 4, r.h + 4, if *sel { ACCENT } else { EDGE }); cv.rect(r.x, r.y, r.w, r.h, if r.has(ui.mouse) { mix(c, TEXT, 15) } else { c });
                let ic = art_of(p, *t);
                if let Some(i) = ic { let s = sp.icon(p, i, 34); cv.blit(&s, r.x + 6, r.y + 30); }
                // Names that do not fit on one line go onto two.
                let (mut a0, mut b0) = (String::new(), String::new());
                for word in g.tech_name(*t).split(' ') { if b0.is_empty() && cv.text_width(&format!("{a0} {word}"), 11, true) < r.w - 12 { if !a0.is_empty() { a0.push(' '); } a0 += word; } else { if !b0.is_empty() { b0.push(' '); } b0 += word; } }
                cv.text(r.x + 6, r.y + 2, &a0, 11, true, TEXT); cv.text(r.x + 6, r.y + 15, &b0, 11, true, TEXT);
                let st = if g.s.research.done[*t] { "Researched" } else if g.s.research.current == Some(*t) { "In progress" } else if g.s.player.plans.queue.contains(t) { "Queued" } else if tech.trigger.is_some() { "Make items" } else if g.can_research(*t) { "Available" } else if g.can_queue(*t) { "After the queue" } else { "Locked" };
                cv.text(r.x + 48, r.y + 32, st, 11, false, SOFT);
                if tech.grow.is_some() { let t = format!("{} - \u{221e}", tech.level.unwrap_or(1)); cv.text_o(r.x + 5, r.y + 55, &t, 11, TEXT); }
                let step = (102 / tech.packs.len().max(1) as i32).min(18);
                for (k, i) in tech.packs.iter().enumerate() { let s = sp.icon(p, *i, 18); cv.blit(&s, r.x + 48 + k as i32 * step, r.y + 50); }
            }
            Elem::Area { .. } => {}
            Elem::Glimpse { r } => crate::menu::glimpse(cv, ui, r),
            Elem::Circuit(b) => crate::circuit_draw::bit(cv, sp, p, b, ui.mouse),

            Elem::Box { r, c } => cv.rect(r.x, r.y, r.w, r.h, *c),
            Elem::Piece { r, item, .. } => {
                cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if r.has(ui.mouse) { rgb(0x5a6a76) } else { SLOT });
                if let Some(s) = crate::pack::load(&format!("gear/{}", p.items[*item as usize].id), 40) { cv.blit(&s.0, r.x, r.y); } else { let k = r.w.min(r.h) - 8; let s = sp.icon(p, *item, k); cv.blit(&s, r.x + (r.w - k) / 2, r.y + (r.h - k) / 2); }
            }
            Elem::Prey { r, prey, .. } => {
                cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if r.has(ui.mouse) { rgb(0x5a6a76) } else { SLOT });
                if let Some(s) = prey.and_then(|q| sp.prey(p, q, r.w - 6)) { cv.blit(&s, r.x + 3, r.y + 3); }
            }
            Elem::Icon { r, item } => { let s = sp.icon(p, *item, r.w.min(r.h)); cv.blit(&s, r.x, r.y); }
            Elem::Portrait { r, id } => {
                cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, rgb(0x4b4437));
                let Some(e) = g.s.world.get(*id) else { continue };
                let on = matches!(e.status, Status::Working | Status::LowPower);
                let mut z = ((r.w - 16) / e.w).min((r.h - 24) / e.h).min(56);
                // What stands taller than its ground is drawn smaller, so that its top is seen too.
                let up = loop { let s = sp.entity(p, e.p, if p.ents[e.p as usize].kind == Kind::Pipe { 0 } else { e.dir }, 0, on, z); let (top, low) = (s.0.oy.min(0), (s.0.oy + s.0.h).max(e.h * z)); if low - top <= r.h - 8 || z <= 10 { break (low + top - e.h * z) / 2; } z -= 1; };
                let (sx, sy) = (r.x + (r.w - e.w * z) / 2, (r.y + (r.h - e.h * z) / 2 - up).max(r.y));
                cv.clip = (r.x + 1, r.y + 1, r.x + r.w - 1, r.y + r.h - 1);
                let q = &p.ents[e.p as usize];
                if on && !matches!(q.kind, Kind::Splitter | Kind::Inserter) { let s = sp.entity(p, e.p, e.dir, (g.s.world.tick / 2 % 16) as u8, true, z); cv.blit(&s.0, sx, sy); }
                else { crate::overlay::parts(cv, sp, p, &[crate::plans::Ghost { x: 0, y: 0, set: Default::default(), mods: vec![], ..g.as_ghost(e) }], sx, sy, z, &|_| (255, None)); }
                cv.clip = (0, 0, cv.w, cv.h);
            }
            Elem::Rich { r, size, bold, text, c } => crate::train_view::rich(cv, sp, p, *r, *size, *bold, text, *c),
            Elem::RailMap { r } => crate::train_view::window_map(cv, g, ui, *r),
            Elem::Clip(c) => cv.clip = c.map_or((0, 0, cv.w, cv.h), |c| (c.x, c.y, c.x + c.w, c.y + c.h)),
            Elem::Tab { r, text, on, .. } => { let hot = r.has(ui.mouse); cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if *on { rgb(0x2f6f68) } else if hot { rgb(0x4a5660) } else { rgb(0x343d46) }); let tw = cv.text_width(text, 12, true); cv.text(r.x + (r.w - tw) / 2, r.y + (r.h - 17) / 2, text, 12, true, if *on { TEXT } else { SOFT }); }
            Elem::Field { r, text, hint, on, all, .. } => {
                // Of a long text the end is shown while it is typed, and the beginning otherwise.
                let mut text = text.as_str();
                while text.len() > 1 && cv.text_width(text, 12, false) > r.w - 14 { let k = text.chars().count() * (r.w - 14) as usize / cv.text_width(text, 12, false).max(1) as usize; let n = text.chars().count(); let k = k.clamp(1, n - 1); text = if *on && !*all { let (i, _) = text.char_indices().nth(n - k).unwrap(); &text[i..] } else { let (i, _) = text.char_indices().nth(k).unwrap(); &text[..i] }; }
                cv.rect(r.x, r.y, r.w, r.h, if *on { ACCENT } else { EDGE }); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, rgb(0x15191d));
                if *on && *all { let tw = cv.text_width(text, 12, false); cv.rect(r.x + 5, r.y + 4, tw + 4, r.h - 8, rgb(0x2b6f9d)); }
                let w = if text.is_empty() && !*on { cv.text(r.x + 7, r.y + (r.h - 17) / 2, &if hint.starts_with("Search") { ui.more.bound.hint(hint) } else { hint.to_string() }, 12, false, rgb(0x74828b)); 0 } else { cv.text(r.x + 7, r.y + (r.h - 17) / 2, text, 12, false, TEXT) };
                if *on { cv.rect(r.x + 8 + w, r.y + 5, 1, r.h - 10, TEXT); }
            }
            Elem::Glyph { r, g: k, on, .. } => {
                let hot = r.has(ui.mouse);
                cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if *on { rgb(0x2f6f68) } else if hot { rgb(0x5a6a76) } else { SLOT });
                glyph(cv, *k, r.x + r.w / 2, r.y + r.h / 2, r.w.min(r.h) as f32 * 0.72);
            }
            Elem::Paper { r, icons, mark, what, .. } => {
                let hot = r.has(ui.mouse);
                cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, if *mark { rgb(0x2f8f86) } else { let c = rgb([0x2a5f91, 0x8a3a34, 0x2f7a45, 0x5a4a86][*what as usize % 4]); if hot { mix(c, TEXT, 22) } else { c } });
                if *what == 3 { cv.rect(r.x + 1, r.y + 1, (r.w / 10).max(3), r.h - 2, [20, 24, 28, 120]); }
                if icons.is_empty() && *what > 0 { glyph(cv, [Glyph::Print, Glyph::Decon, Glyph::Upgrade, Glyph::Library][*what as usize % 4], r.x + r.w / 2, r.y + r.h / 2, r.w as f32 * 0.6); }
                for k in 1..4 { let d = r.w * k / 4; cv.rect(r.x + d, r.y + 1, 1, r.h - 2, [255, 255, 255, 28]); cv.rect(r.x + 1, r.y + d, r.w - 2, 1, [255, 255, 255, 28]); }
                let n = if icons.len() < 2 { 1 } else { 2 }; let k = (r.w - 6) / n;
                // In a small slot the paper has to show round a single thing.
                let less = if n == 1 && r.w < 50 { k / 4 } else { 0 };
                for (j, i) in icons.iter().take(4).enumerate() { crate::circuit_draw::sign(cv, sp, p, *i, r.x + 4 + less / 2 + j as i32 % n * k, r.y + 4 + less / 2 + j as i32 / n * k, k - 2 - less); }
            }
            Elem::Plan { r, print } => {
                cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, rgb(0x234b70));
                let z = ((r.w - 20) / print.w.max(1)).min((r.h - 20) / print.h.max(1)).clamp(2, 48);
                let (x0, y0) = (r.x + (r.w - print.w * z) / 2, r.y + (r.h - print.h * z) / 2);
                cv.clip = (r.x + 1, r.y + 1, r.x + r.w - 1, r.y + r.h - 1);
                for i in 0..=print.w { cv.rect(x0 + i * z, y0, 1, print.h * z, [255, 255, 255, 18]); } for j in 0..=print.h { cv.rect(x0, y0 + j * z, print.w * z, 1, [255, 255, 255, 18]); }
                crate::overlay::floors(cv, sp, p, &print.tiles, x0, y0, z, 255, None);
                crate::overlay::parts(cv, sp, p, &print.parts, x0, y0, z, &|_| (255, None));
                crate::train_view::planned(cv, sp, p, &print.coaches, x0, y0, z, 255, None);
                crate::vehicle_view::planned(cv, sp, p, &print.cars, x0, y0, z, &|_| (255, None));
                if let Some(q) = print.grid { cv.frame(x0 - q.ox * z, y0 - q.oy * z, q.w * z, q.h * z, 2, rgb(0xffd75a)); }
                cv.clip = (0, 0, cv.w, cv.h);
            }
            Elem::Graph { r, lines, top, unit } => {
                cv.rect(r.x, r.y, r.w, r.h, EDGE); cv.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2, rgb(0x15191d));
                for k in 1..4 { cv.rect(r.x + 1, r.y + r.h * k / 4, r.w - 2, 1, rgb(0x2a323a)); }
                let (w, h) = ((r.w - 8) as f32, (r.h - 26) as f32);
                for (c, pts) in lines.iter().rev() {
                    let n = pts.len(); let at = |k: usize| (r.x as f32 + 4.0 + w * (crate::history::POINTS - n + k) as f32 / (crate::history::POINTS - 1) as f32, r.y as f32 + 20.0 + h * (1.0 - pts[k] as f32 / (*top).max(1) as f32));
                    for k in 1..n { let (a0, b0) = (at(k - 1), at(k)); cv.line(a0.0, a0.1, b0.0, b0.1, 2.0, *c); }
                }
                if *top > 0 { cv.text_o(r.x + 6, r.y + 3, unit, 11, SOFT); }
            }
        }
    }
    // With a window open, messages stand beside it on dark strips of their own, folded to the room there is; only where there is next to none do they lie over it.
    let free = scene.iter().filter_map(|e| match e { Elem::Panel { r, .. } if r.y + r.h > ui.h - 240 => Some(r.x), _ => None }).min().unwrap_or(ui.w);
    let mut low = ui.h - 112;
    // News is at the top left already, unless a window covers it.
    let news: Vec<&str> = if ui.open == Open::None && ui.more.finding.is_none() { g.news.iter().rev().filter(|m| g.s.world.tick - m.1 < 3600).take(6).map(|m| m.0.as_str()).collect() } else { vec![] };
    // Windows as wide as the screen show the latest in their title bar.
    let wide = matches!(ui.open, Open::Tech | Open::Pedia(_));
    if let Some(m) = g.messages.last().filter(|m| wide && g.s.world.tick - m.1 < 600) { let x = 180; cv.rect(x, 14, ui.w - x - 70, 28, PANEL_HI); let t = fold(cv, &m.0, 12, true, ui.w - x - 90).swap_remove(0); cv.text(x + 6, 20, &t, 12, true, rgb(0xffe9b0)); }
    for (i, m) in g.messages.iter().rev().filter(|m| g.s.world.tick - m.1 < 600 && !wide && ui.open != Open::World && !news.contains(&m.0.as_str())).take(6).enumerate() {
        if ui.open == Open::None { cv.text_o(12, ui.h - 112 - i as i32 * 22, &m.0, 13, rgb(0xffe9b0)); continue; }
        for t in if free >= 170 { fold(cv, &m.0, 13, true, free - 22) } else { vec![m.0.clone()] }.into_iter().rev() {
            if low < 60 { break; }
            let tw = cv.text_width(&t, 13, true); cv.rect(6, low - 2, tw + 14, 21, [18, 22, 26, 235]);
            cv.text_o(12, low, &t, 13, rgb(0xffe9b0));
            low -= 22;
        }
    }
    if ui.open == Open::None { crate::circuit_draw::alerts(cv, sp, g, ui); }
    // News stays for a minute under the top left corner, for whoever was not looking.
    let below = 34 + 30 * scene.iter().filter(|e| matches!(e, Elem::Area { act: Act::Alarm, .. })).count() as i32;
    if ui.open == Open::None && ui.more.finding.is_none() { for (i, m) in g.news.iter().rev().filter(|m| g.s.world.tick - m.1 < 3600).take(6).enumerate() { cv.text_o(12, below + i as i32 * 22, &m.0, 13, rgb(0x9fe8b8)); } }
    // What was just mined or made by hand rises beside the character, with how many are carried now.
    if ui.open == Open::None && !ui.afar() { let have = g.stock(); for (i, x) in g.gains.iter().rev().filter(|x| g.s.world.tick - x.2 < 600).take(5).enumerate() { let s = sp.icon(p, x.0, 18); let y = ui.h / 2 - 64 - i as i32 * 21; cv.blit(&s, ui.w / 2 + 26, y); cv.text_o(ui.w / 2 + 48, y, &format!("+{} {} ({})", x.1, p.items[x.0 as usize].name.to_lowercase(), have[x.0 as usize]), 12, rgb(0xffffff)); } }
    // Tooltip for the slot under the pointer, unless a window that takes the whole screen lies over it.
    let over = scene.iter().rposition(|e| matches!(e, Elem::Area { r, act: Act::Panel } if r.w == ui.w)).unwrap_or(0);
    let scene = &scene[over..];
    let tip = scene.iter().rev().find_map(|e| match e { Elem::Slot { r, item: Some(i), act, .. } if r.has(ui.mouse) => Some((*i, *act)), Elem::Piece { r, item, act, .. } if r.has(ui.mouse) && g.s.player.hand.n == 0 => Some((*item, *act)), _ => None });
    let word = scene.iter().rev().find_map(|e| match e { Elem::Glyph { r, tip, .. } if r.has(ui.mouse) => Some(ui.more.bound.hint(tip)), Elem::Paper { r, name, .. } | Elem::Prey { r, name, .. } if r.has(ui.mouse) => Some(name.clone()), Elem::Circuit(b) if b.target().map_or(false, |t| t.0.has(ui.mouse)) => crate::circuit_draw::tip(p, b), _ => None }).filter(|t| !t.is_empty());
    if let Some((t, more)) = word.as_ref().and_then(|t| t.split_once('\n')) {
        let mut l = fold(cv, &more.replace('\n', " "), 12, false, 300); l.truncate(9); l.insert(0, t.to_string());
        let tw = l.iter().enumerate().map(|(k, t)| cv.text_width(t, 12, k == 0)).max().unwrap_or(0) + 16; let th = l.len() as i32 * 18 + 8;
        let (x, y) = ((ui.mouse.0 + 16).min(ui.w - tw - 4), (ui.mouse.1 - th - 4).max(4));
        cv.rect(x - 1, y - 1, tw + 2, th + 2, ACCENT); cv.rect(x, y, tw, th, rgb(0x1b2025));
        for (k, t) in l.iter().enumerate() { cv.text(x + 8, y + 3 + k as i32 * 18, t, 12, k == 0, if k == 0 { TEXT } else { SOFT }); }
    } else if let Some(t) = word { let tw = cv.text_width(&t, 12, true) + 16; let (x, y) = ((ui.mouse.0 + 16).min(ui.w - tw - 4), (ui.mouse.1 - 30).max(4)); cv.rect(x - 1, y - 1, tw + 2, 26, ACCENT); cv.rect(x, y, tw, 24, rgb(0x1b2025)); cv.text(x + 8, y + 3, &t, 12, true, TEXT); }
    if let Some((i, act)) = tip { tooltip(cv, sp, g, ui, i, act); }
    crate::alerts::point(cv, sp, g, ui);
    // The pointer, with what is in the hand beside it.
    let (mx, my) = ui.mouse;
    if let Some(i) = g.s.player.hand.get().filter(|i| p.paper(*i).is_none()) { let s = sp.icon(p, i, 28); cv.blit(&s, mx + 12, my + 12); let t = g.s.player.hand.n.to_string(); cv.text_o(mx + 30, my + 28, &t, 12, TEXT); }
    match g.tool() {
        crate::plans::Tool::None => {}
        crate::plans::Tool::Ghost(i) => { let s = sp.icon(p, i, 28); cv.blit_a(&s, mx + 12, my + 12, 150, Some(rgb(0x6fb7ff))); }
        t => { use crate::plans::Tool::*; let k = match t { Copy => Glyph::Copy, Cut => Glyph::Cut, Paste => Glyph::Paste, Decon => Glyph::Decon, Upgrade | Downgrade => Glyph::Upgrade, Wire(crate::circuits::Hue::Red) => Glyph::RedWire, Wire(crate::circuits::Hue::Green) => Glyph::GreenWire, Wire(_) => Glyph::CopperWire, Artillery => Glyph::Artillery, Spider => Glyph::Spider, Zap => Glyph::Zap, _ => Glyph::Print }; cv.rect(mx + 12, my + 12, 26, 26, [20, 24, 28, 210]); glyph(cv, k, mx + 25, my + 25, 22.0); if t == Artillery { let n = g.guns_for(g.s.player.aim.0, g.s.player.aim.1); let t = format!("{n} in range"); let most = ui.w - cv.text_width(&t, 13, true) - 6; let (x, y) = if mx + 44 > most { (most, my + 42) } else { (mx + 44, my + 18) }; cv.text_o(x, y, &t, 13, if n > 0 { rgb(0xffe0a0) } else { rgb(0xff8a7a) }); } }
    }
    for (c, o) in [(EDGE, 1), (rgb(0xffffff), 0)] { for k in 0..14 { let len = if k < 11 { k * 7 / 10 + 1 } else { (13 - k).max(1) }; cv.rect(mx - o, my + k - o, len + 2 * o, 1 + 2 * o, c); } }
}

/// The drawings on shortcut buttons, `s` pixels across, around a point.
fn glyph(cv: &mut Canvas, g: Glyph, x: i32, y: i32, s: f32) {
    let (x, y) = (x as f32, y as f32);
    let w = (s / 11.0).max(1.6);
    let white = rgb(0xe8ecef); let (blue, red, green, gold) = (rgb(0x7cc4ff), rgb(0xf0786a), rgb(0x7fd98f), rgb(0xffd75a));
    let mut l = |pts: &[(f32, f32)], c: C| for k in pts.windows(2) { cv.line(x + k[0].0 * s, y + k[0].1 * s, x + k[1].0 * s, y + k[1].1 * s, w, c); };
    let sheet = |l: &mut dyn FnMut(&[(f32, f32)], C), dx: f32, dy: f32, c: C| l(&[(dx - 0.2, dy - 0.28), (dx + 0.2, dy - 0.28), (dx + 0.2, dy + 0.28), (dx - 0.2, dy + 0.28), (dx - 0.2, dy - 0.28)], c);
    match g {
        Glyph::RedWire | Glyph::GreenWire | Glyph::CopperWire | Glyph::Circuit | Glyph::Robots => crate::circuit_draw::glyph(cv, g, x, y, s),
        Glyph::Import => { sheet(&mut l, 0.12, 0.0, white); l(&[(-0.44, 0.0), (0.12, 0.0)], green); l(&[(-0.06, -0.16), (0.12, 0.0), (-0.06, 0.16)], green); }
        Glyph::Book => { l(&[(-0.3, -0.38), (0.3, -0.38), (0.3, 0.38), (-0.3, 0.38), (-0.3, -0.38)], blue); l(&[(-0.16, -0.38), (-0.16, 0.38)], blue); l(&[(0.08, -0.14), (0.08, 0.14)], white); l(&[(-0.06, 0.0), (0.22, 0.0)], white); }
        Glyph::Logi => { l(&[(-0.34, 0.0), (0.34, 0.0), (0.34, 0.38), (-0.34, 0.38), (-0.34, 0.0)], gold); l(&[(-0.1, 0.0), (-0.1, 0.12), (0.1, 0.12), (0.1, 0.0)], gold); l(&[(0.0, -0.42), (0.0, -0.12)], blue); l(&[(-0.13, -0.25), (0.0, -0.11), (0.13, -0.25)], blue); }
        Glyph::Undo | Glyph::Redo => { let m = if g == Glyph::Undo { 1.0 } else { -1.0 }; l(&[(-0.4 * m, -0.12), (0.15 * m, -0.12), (0.36 * m, 0.0), (0.36 * m, 0.2), (0.15 * m, 0.32), (-0.2 * m, 0.32)], white); l(&[(-0.18 * m, -0.34), (-0.4 * m, -0.12), (-0.18 * m, 0.1)], white); }
        Glyph::Legs => { l(&[(-0.12, -0.4), (-0.12, 0.0), (-0.24, 0.36), (-0.38, 0.36)], white); l(&[(0.12, -0.4), (0.16, 0.0), (0.12, 0.36), (0.32, 0.36)], white); l(&[(-0.2, 0.0), (-0.06, 0.0)], gold); l(&[(0.08, 0.0), (0.24, 0.0)], gold); }
        Glyph::Port => { l(&[(-0.36, 0.34), (-0.36, 0.0), (0.36, 0.0), (0.36, 0.34), (-0.36, 0.34)], white); l(&[(-0.16, 0.18), (0.16, 0.18)], gold); l(&[(0.0, -0.1), (0.0, -0.38)], blue); l(&[(-0.14, -0.24), (0.0, -0.4), (0.14, -0.24)], blue); }
        Glyph::Spider => { l(&[(-0.14, -0.06), (0.14, -0.06), (0.14, 0.12), (-0.14, 0.12), (-0.14, -0.06)], gold); for m in [-1.0f32, 1.0] { l(&[(0.14 * m, -0.04), (0.3 * m, -0.34), (0.42 * m, 0.06)], white); l(&[(0.14 * m, 0.1), (0.28 * m, -0.04), (0.36 * m, 0.38)], white); } }
        Glyph::Zap => { l(&[(0.12, -0.42), (-0.16, 0.04), (0.1, 0.0), (-0.12, 0.42)], blue); l(&[(-0.36, -0.2), (-0.42, 0.0), (-0.36, 0.2)], white); l(&[(0.36, -0.2), (0.42, 0.0), (0.36, 0.2)], white); }
        Glyph::Artillery => { l(&[(0.0, -0.42), (0.0, 0.42)], red); l(&[(-0.42, 0.0), (0.42, 0.0)], red); l(&[(-0.3, 0.0), (-0.21, -0.21), (0.0, -0.3), (0.21, -0.21), (0.3, 0.0), (0.21, 0.21), (0.0, 0.3), (-0.21, 0.21), (-0.3, 0.0)], white); }
        Glyph::Copy => { sheet(&mut l, -0.12, -0.1, white); sheet(&mut l, 0.14, 0.12, blue); }
        Glyph::Cut => { l(&[(-0.28, -0.4), (0.16, 0.24)], white); l(&[(0.28, -0.4), (-0.16, 0.24)], white); for m in [-1.0f32, 1.0] { l(&[(0.12 * m, 0.24), (0.3 * m, 0.18), (0.34 * m, 0.36), (0.18 * m, 0.42), (0.12 * m, 0.24)], red); } }
        Glyph::Paste => { l(&[(-0.32, -0.32), (0.32, -0.32), (0.32, 0.4), (-0.32, 0.4), (-0.32, -0.32)], white); l(&[(-0.14, -0.4), (0.14, -0.4)], gold); l(&[(-0.16, -0.05), (0.16, -0.05)], blue); l(&[(-0.16, 0.15), (0.16, 0.15)], blue); }
        Glyph::Info => { l(&[(-0.4, 0.0), (-0.2, -0.22), (0.2, -0.22), (0.4, 0.0), (0.2, 0.22), (-0.2, 0.22), (-0.4, 0.0)], white); l(&[(-0.03, 0.0), (0.03, 0.0)], gold); l(&[(0.0, -0.05), (0.0, 0.05)], gold); }
        Glyph::Print => { l(&[(-0.4, -0.34), (0.4, -0.34), (0.4, 0.34), (-0.4, 0.34), (-0.4, -0.34)], blue); l(&[(-0.2, 0.12), (-0.2, -0.12), (0.05, -0.12), (0.05, 0.12), (-0.2, 0.12)], white); l(&[(0.05, 0.0), (0.24, 0.0)], white); }
        Glyph::Decon => { l(&[(-0.36, -0.36), (0.36, -0.36), (0.36, 0.36), (-0.36, 0.36), (-0.36, -0.36)], red); l(&[(-0.18, -0.18), (0.18, 0.18)], red); l(&[(0.18, -0.18), (-0.18, 0.18)], red); }
        Glyph::Upgrade => { l(&[(-0.36, -0.36), (0.36, -0.36), (0.36, 0.36), (-0.36, 0.36), (-0.36, -0.36)], green); l(&[(0.0, 0.22), (0.0, -0.2)], green); l(&[(-0.17, -0.03), (0.0, -0.22), (0.17, -0.03)], green); }
        Glyph::Library => { l(&[(0.0, -0.22), (-0.38, -0.32), (-0.38, 0.26), (0.0, 0.36), (0.38, 0.26), (0.38, -0.32), (0.0, -0.22), (0.0, 0.36)], blue); }
        Glyph::Tech => { l(&[(-0.12, -0.4), (-0.12, -0.1), (-0.34, 0.34), (0.34, 0.34), (0.12, -0.1), (0.12, -0.4)], white); l(&[(-0.2, -0.4), (0.2, -0.4)], white); l(&[(-0.2, 0.18), (0.2, 0.18)], red); }
        Glyph::Stats => { l(&[(-0.4, -0.36), (-0.4, 0.36), (0.42, 0.36)], white); l(&[(-0.28, 0.2), (-0.08, -0.06), (0.1, 0.08), (0.36, -0.28)], gold); }
        Glyph::Map => { l(&[(-0.42, -0.24), (-0.14, -0.36), (0.14, -0.24), (0.42, -0.36), (0.42, 0.24), (0.14, 0.36), (-0.14, 0.24), (-0.42, 0.36), (-0.42, -0.24)], white); l(&[(-0.14, -0.36), (-0.14, 0.24)], green); l(&[(0.14, -0.24), (0.14, 0.36)], green); }
        Glyph::Help => { l(&[(-0.18, -0.2), (-0.12, -0.36), (0.12, -0.36), (0.2, -0.2), (0.12, -0.06), (0.0, 0.02), (0.0, 0.14)], white); l(&[(0.0, 0.3), (0.0, 0.34)], white); }
        Glyph::Alerts => { l(&[(-0.34, 0.22), (-0.24, 0.08), (-0.22, -0.16), (0.0, -0.36), (0.22, -0.16), (0.24, 0.08), (0.34, 0.22), (-0.34, 0.22)], gold); l(&[(-0.08, 0.36), (0.08, 0.36)], gold); }
        Glyph::Trash => { l(&[(-0.24, -0.2), (-0.18, 0.38), (0.18, 0.38), (0.24, -0.2)], red); l(&[(-0.34, -0.24), (0.34, -0.24)], red); }
    }
}

/// What there is to say about an item, or about the recipe a slot stands for, line by line.
pub fn about(g: &Game, item: Id, act: Act) -> Vec<(Option<Id>, String, C)> {
    let p = &*g.p;
    let it = &p.items[item as usize];
    let recipe = match act { Act::Recipe(r) | Act::Pick(r) | Act::Look(r) | Act::Pedia(Topic::Recipe(r)) => Some(r), Act::Panel | Act::Quick(_) | Act::Choose(_) => p.recipe_for(item), _ => None };
    let mut lines: Vec<(Option<Id>, String, C)> = vec![];
    if act == Act::Followers { for (k, h) in p.combat.helpers.iter().enumerate().filter(|h| h.1.follows) { let n = g.s.combat.helpers.iter().filter(|q| q.kind as usize == k).count(); if n > 0 { lines.push((None, format!("{n} x {}", h.name), TEXT)); } } lines.push((None, format!("{} of {} robots", g.followers(), g.most_followers()), SOFT)); }
    if let Act::Inv(i) = act { if let Some(s) = g.s.player.inv.get(i).filter(|s| s.n > 0 && s.hurt > 0 && p.shots(s.item) > 0) { let most = p.shots(s.item); lines.push((None, format!("The first has {} of {most} shots left", most - s.fired(most)), rgb(0xe0b030))); } }
    if let Act::Inv(i) = act { if let (Some(s), Some(e)) = (g.s.player.inv.get(i).filter(|s| s.hurt > 0), it.place) { let most = p.combat.hp[e as usize] / 1000; lines.push((None, format!("Damaged: health {} of {most}", most - (s.hurt as i64 + 999) / 1000), rgb(0xe0b030))); } }
    if let Some(r) = recipe {
        let rec = &p.recipes[r];
        lines.push((None, format!("Takes {}.{} s{}", rec.ticks / 60, rec.ticks % 60 / 6, if rec.count > 1 && rec.products.len() < 2 { format!(", makes {}", rec.count) } else { String::new() }), SOFT));
        let have = g.stock();
        let can = matches!(act, Act::Recipe(_) | Act::Quick(_)) && g.craftable(r, 1) > 0;
        for (i, n) in &rec.ingr { let h = have[*i as usize]; let enough = h >= *n as i64 || p.fluid(*i); if p.fluid(*i) { lines.push((Some(*i), format!("{} x {}", n, p.items[*i as usize].name), TEXT)); continue; } lines.push((Some(*i), format!("{} x {}   (have {}{})", n, p.items[*i as usize].name, h, if !enough && can { ", the rest is made first" } else { "" }), if enough { TEXT } else if can { rgb(0xffb45a) } else { BAD })); }
        if rec.smelt { lines.push((None, "Smelted in a furnace".into(), SOFT)); }
    }
    if let Some(r) = recipe { let rec = &p.recipes[r]; if rec.products.len() > 1 || !rec.chances.is_empty() { for (i, n) in &rec.products { let c = rec.made.iter().position(|m| m.0 == *i).and_then(|k| rec.chances.get(k)).filter(|c| **c < 10_000); lines.push((Some(*i), format!("makes {} {}{}", n, p.items[*i as usize].name.to_lowercase(), c.map_or(String::new(), |c| format!(" in {}% of runs", crate::pedia::hundredths(*c)))), TEXT)); } } }
    if let (Some(r), Act::Recipe(_) | Act::Pick(_) | Act::Look(_) | Act::Quick(_)) = (recipe, act) {
        let rec = &p.recipes[r];
        let (all, t) = crate::standin::raw(p, r);
        if all.len() != rec.ingr.len() || all.iter().any(|q| !rec.ingr.contains(&(q.0, (q.1 / 1000) as u32))) {
            let n = |k: i64| if k % 1000 == 0 { (k / 1000).to_string() } else { format!("{}.{}", k / 1000, k % 1000 / 100) };
            let mut line = String::new();
            for (i, k) in &all { let w = format!("{} {}", n(*k), p.items[*i as usize].name.to_lowercase()); if !line.is_empty() && line.len() + w.len() > 46 { lines.push((None, std::mem::take(&mut line) + ",", SOFT)); } line = if !line.is_empty() { line + ", " + &w } else if lines.last().map_or(false, |l| l.1.starts_with("In all: ") || l.1.starts_with("   ")) { format!("   {w}") } else { format!("In all: {w}") }; }
            lines.push((None, format!("{line}; {} s", n(t / 60)), SOFT));
        }
        let by: Vec<String> = p.ents.iter().enumerate().filter(|(e, b)| b.item.is_some() && p.makes(*e as Id, r)).map(|(_, b)| b.name.to_lowercase()).collect();
        if !rec.hand && !by.is_empty() { lines.push((None, format!("Made in: {}", by.join(", ")), SOFT)); }
    }
    if let Some(m) = it.module { for (n, t) in [(m.speed, "speed"), (m.power, "energy use"), (m.productivity, "productivity"), (m.pollution, "pollution")] { if n != 0 { lines.push((None, format!("{}{}% {}", if n > 0 { "+" } else { "" }, n, t), TEXT)); } } }
    if it.module.map_or(false, |m| m.productivity > 0) { lines.push((None, "Only for intermediate products, and not in beacons".into(), SOFT)); }
    for t in crate::vehicle_view::about(g, item) { lines.push((None, t, SOFT)); }
    if act != Act::Followers { for t in crate::ordnance_view::about(g, item) { lines.push((None, t, SOFT)); } }
    if let Some(a) = p.combat.armor_of[item as usize] { for (k, n) in ["physical", "explosion", "acid", "fire", "laser", "impact", "electric", "poison"].iter().enumerate() { let (flat, pct) = a.0[k]; if flat + pct > 0 { lines.push((None, if flat > 0 { format!("{n}: {} less, then {pct}% less", flat / 1000) } else { format!("{n}: {pct}% less") }, SOFT)); } } }
    if it.id == "raw-fish" { lines.push((None, "Right-click to eat it and heal 80; with five in hand, a right-click on water sets a fish free".into(), SOFT)); }
    if Some(item) == p.combat.repair_item { lines.push((None, "Hold left click on a damaged building to mend it".into(), SOFT)); }
    if let Some(q) = it.robot {
        lines.push((None, if q.builds { "Builds plans, removes, upgrades and repairs" } else { "Carries things between logistic chests" }.into(), SOFT));
        let v = q.speed * 600 / 65536 * (100 + g.s.robots.speed_pct) / 100;
        lines.push((None, format!("Flies {}.{} tiles a second and carries {}", v / 10, v % 10, g.robot_cargo()), SOFT)); lines.push((None, "Put it in a roboport to set it to work".into(), SOFT));
    }
    if it.fuel_j > 0 { lines.push((None, format!("Fuel: {} MJ", it.fuel_j / 1_000_000), SOFT)); }
    if let Some(e) = it.place {
        let q = &p.ents[e as usize];
        lines.push((None, format!("Builds a {} by {} building", q.w, q.h), SOFT));
        let t = match q.kind {
            Kind::Drill => format!("Mines {}.{:02} ore a second from a {} by {} area", q.speed_pm / 1000, q.speed_pm % 1000 / 10, q.area, q.area), Kind::Inserter => format!("Moves {}.{:02} items a second, {} tile reach", 60 / q.cycle, 6000 / q.cycle % 100, q.range),
            Kind::Furnace | Kind::Assembler => format!("Crafting speed {}.{:02}", q.speed_pm / 1000, q.speed_pm % 1000 / 10), Kind::Belt | Kind::Splitter => format!("Carries {} items a second", q.speed * 15 / 8), Kind::Underground => format!("Runs up to {} tiles", q.range),
            Kind::Chest => match q.role { Some(r) => format!("Holds {} stacks. {}", q.slots, crate::robot_view::about(r)), None => format!("Holds {} stacks", q.slots) }, Kind::Roboport => format!("Robots carry within {} by {} tiles of it and build within {} by {}", q.supply, q.supply, q.area, q.area), Kind::Pole => format!("Powers a {} by {} area, wire reach {}.{}", q.supply, q.supply, q.wire_x10 / 10, q.wire_x10 % 10), Kind::Engine => "Turns steam into 900 kW of electricity".into(), Kind::Turbine => "Turns steam of 500 °C into 5.82 MW of electricity, and cooler steam into less".into(), Kind::Reactor => "Burns uranium fuel cells to make heat, up to 1,000 °C. Gives twice as much with another running reactor right beside it".into(), Kind::HeatPipe => "Carries heat from reactors to heat exchangers. Can be walked over".into(), Kind::Exchanger => "Turns water into steam of 500 °C, once it is that hot itself".into(),
            Kind::Boiler => "Burns fuel to turn water into steam for two engines".into(), Kind::Pump => "Stands on a shore and pumps water".into(), Kind::Lab => "Uses science packs to research".into(), Kind::PipeGround => format!("Runs up to {} tiles underground", q.range), Kind::Tank => "Holds 25,000 units of a fluid".into(), Kind::Mover => "Pushes 1,200 units a second one way".into(), Kind::Solar => "Makes 60 kW in full sun".into(), Kind::Accumulator => "Stores 5 MJ for the night".into(), Kind::Pumpjack => "Stands on an oil well".into(),
            Kind::Beacon => format!("Shares its modules with machines in a {} by {} area", q.area, q.area), Kind::Silo => "Builds and launches a rocket".into(), Kind::Laser => format!("Shoots enemies {} tiles away, on electricity alone", p.combat.laser.range), Kind::Flame => format!("Sets fire to enemies {} to {} tiles ahead of it. Needs crude, heavy or light oil by pipe", p.combat.flame.near, p.combat.flame.range), Kind::Pad => "Receives what rockets send back. Only one can stand".into(), Kind::Radar => "Maps the land around it".into(), Kind::Lamp => "Lights up at night".into(), Kind::Wall => "Holds enemies up".into(), Kind::Turret => format!("Shoots enemies within {} tiles, using magazines", p.combat.turret.range), _ => String::new(),
        };
        if !t.is_empty() { lines.push((None, t, SOFT)); }
        if q.power > 0 && !q.turns_steam() && !matches!(q.kind, Kind::Solar | Kind::Accumulator) { lines.push((None, format!("Uses {} {}", crate::windows::watts(q.power * 60), if q.burner || q.kind == Kind::Reactor { "of fuel" } else if q.kind == Kind::Exchanger { "of heat" } else { "of electricity" }), SOFT)); }
    }
    lines
}
fn tooltip(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui, item: Id, act: Act) {
    let p = &*g.p;
    let lines: Vec<_> = about(g, item, act).into_iter().map(|l| (l.0, ui.more.bound.hint(&l.1), l.2)).collect();
    // A recipe goes by its own name: there may be several for one product.
    let name = match act { Act::Recipe(r) | Act::Pick(r) | Act::Look(r) | Act::Pedia(Topic::Recipe(r)) => p.recipes[r].name.clone(), Act::Pedia(Topic::Tech(t)) => g.tech_name(t), Act::Followers => "Following you".into(), _ => p.items[item as usize].name.clone() };
    let name = &name;
    let tw = lines.iter().map(|l| cv.text_width(&l.1, 12, false) + if l.0.is_some() { 26 } else { 0 }).max().unwrap_or(0).max(cv.text_width(name, 14, true)) + 24;
    let th = 34 + lines.len() as i32 * 22;
    // Clear of what the hand holds, which is drawn beside the pointer.
    let off = if g.s.player.hand.n > 0 || g.tool() != crate::plans::Tool::None { 46 } else { 20 };
    let (x, y) = (if ui.mouse.0 + off + tw > ui.w { ui.mouse.0 - tw - 12 } else { ui.mouse.0 + off }.max(4), (ui.mouse.1 + 14).min(ui.h - th - 4));
    cv.rect(x - 2, y - 2, tw + 4, th + 4, ACCENT); cv.rect(x, y, tw, th, rgb(0x1b2025));
    cv.text(x + 12, y + 6, name, 14, true, TEXT);
    for (k, (ic, t, c)) in lines.iter().enumerate() { let yy = y + 30 + k as i32 * 22; let mut xx = x + 12; if let Some(i) = ic { let s = sp.icon(p, *i, 20); cv.blit(&s, xx, yy); xx += 26; } cv.text(xx, yy + 1, t, 12, false, *c); }
}

/// The word for a direction.
pub fn heading(d: u8) -> &'static str { ["north", "east", "south", "west"][d as usize % 4] }

/// Whether nothing on a belt is moving. Someone watching sees it at once, but a still picture can't show it.
fn stands(g: &Game, e: &Ent) -> bool { e.tracks.len() == 1 && e.tracks[0].lanes.iter().any(|l| !l.is_empty()) && g.layout.link_ix.get(&(e.id, 0)).map_or(false, |i| !g.layout.awake[i]) }

/// The panel at the right that describes what the pointer is over.
fn hover_panel(cv: &mut Canvas, sp: &mut Sprites, g: &Game, ui: &Ui) {
    if !g.s.player.aim_world || ui.more.chart { return; }
    let p = &*g.p;
    let (wx, wy) = g.s.player.aim;
    let (tx, ty) = (wx.div_euclid(T), wy.div_euclid(T));
    let mut lines: Vec<(Option<Id>, String, C)> = vec![];
    let title;
    if !g.s.world.is_charted(tx, ty) { return; }
    if let Some((t, l)) = crate::combat_view::describe(g, wx, wy) { title = t; lines = l; }
    else if let (0, Some((_, o))) = (g.entity_under(wx, wy), g.s.player.plans.ghost_at(tx, ty)) {
        title = format!("Ghost: {}", p.ents[o.p as usize].name.to_lowercase());
        lines.push((p.ents[o.p as usize].item, "Build it here to fill in".into(), SOFT));
        if is_belt(p.ents[o.p as usize].kind) { lines.push((None, format!("Runs {}", heading(o.dir)), SOFT)); }
        { let (w, h) = World::dims(p, o.p, o.dir); let k = g.s.player.plans.ghost_at(tx, ty).unwrap().0; if let Some(t) = g.robots_say(2 * o.x + w, 2 * o.y + h, p.ents[o.p as usize].item, &[Task::Build(k)]) { lines.push((None, t, TEXT)); } }
        if let Some(r) = o.set.recipe { let r = &p.recipes[r as usize]; lines.push((Some(r.item), format!("Set to {}", r.name.to_lowercase()), TEXT)); }
        if !o.mods.is_empty() { lines.push((Some(o.mods[0]), format!("With {}", g.modules_text(&o.mods)), TEXT)); }
    } else if let Some(c) = g.coach_under(wx, wy) { (title, lines) = g.car_lines(c); for l in &mut lines { l.1 = ui.more.bound.hint(&l.1); }
    } else if let Some(e) = g.s.world.get(g.entity_under(wx, wy)) {
        let q = &p.ents[e.p as usize];
        title = q.name.clone();
        if q.kind.wild() && !matches!(q.kind, Kind::Nest | Kind::Worm) { if q.kind == Kind::Cliff { lines.push((None, "Can't be crossed, mined or built on".into(), SOFT)); lines.push((None, "Cliff explosives blow it away".into(), SOFT)); } else { let t = q.mine_ticks * 100_000 / (p.character.mining_speed_pm * g.s.player.mining_pct / 100).max(1) / 6; lines.push((None, format!("Takes {}.{} s to mine by hand", t / 100 / 10, t / 100 % 10), SOFT)); if !g.in_reach(e.id) { lines.push((None, "Too far away to reach".into(), BAD)); } } }
        if g.s.player.plans.decon.contains_key(&e.id) { lines.push((None, "Marked for removal".into(), BAD)); if let Some(t) = g.robots_say(e.cx2(), e.cy2(), None, &[Task::Remove(e.id)]) { lines.push((None, t, TEXT)); } }
        if let Some(m) = g.s.player.plans.upgrade.get(&e.id) { lines.push((p.ents[m.3 as usize].item, "Marked for upgrade".into(), rgb(0xffd75a))); if let Some(t) = g.robots_say(e.cx2(), e.cy2(), p.ents[m.3 as usize].item, &[Task::Upgrade(e.id)]) { lines.push((None, t, TEXT)); } }
        lines.extend(g.rail_lines(e));
        if !matches!(q.kind, Kind::Rail | Kind::TrainStop | Kind::Signal | Kind::ChainSignal | Kind::Tree | Kind::Rock | Kind::Cliff | Kind::HeatPipe | Kind::Chest | Kind::Pole | Kind::Pipe | Kind::PipeGround | Kind::Tank | Kind::Wall | Kind::Nest | Kind::Worm) && !is_belt(q.kind) { lines.push((None, g.status_text(e), if e.status.bad() { BAD } else if e.status == Status::Working { GOOD } else { SOFT })); }
        if let Some(t) = g.starved(e) { lines.push((None, t, rgb(0xffd75a))); }
        if matches!(q.kind, Kind::Underground | Kind::PipeGround) && e.pair == 0 { lines.push((None, "Its other end is missing".into(), BAD)); }
        if let Some(r) = e.recipe { if q.kind == Kind::Assembler { let r = &p.recipes[r as usize]; lines.push((Some(r.item), r.name.clone(), TEXT)); } }
        let mut held: Vec<(Id, u32)> = vec![];
        for s in e.slots.iter().chain(&e.out) { if s.n > 0 { match held.iter_mut().find(|h| h.0 == s.item) { Some(h) => h.1 += s.n, None => held.push((s.item, s.n)) } } }
        for t in &e.tracks { for l in &t.lanes { for i in l { match held.iter_mut().find(|h| h.0 == i.0) { Some(h) => h.1 += 1, None => held.push((i.0, 1)) } } } }
        for (i, n) in held.iter().take(8) { lines.push((Some(*i), format!("{} {}", n, p.items[*i as usize].name.to_lowercase()), TEXT)); }
        if stands(g, e) { lines.push((None, "Nothing on it is moving".into(), rgb(0xffd75a))); }
        if q.burner || q.kind == Kind::Reactor { lines.push(match e.fuel.get() { Some(i) => (Some(i), format!("{} as fuel", e.fuel.n), TEXT), None => (None, "No fuel in stock".into(), SOFT) }); }
        for f in ui.facts(g, e, true) { lines.push((None, f, SOFT)); }
        crate::circuit_draw::told(g, e, &mut lines);
        for (i, n) in &q.drops { lines.push((Some(*i), format!("Gives {} {}", if q.more > 0 { format!("{n} to {}", n + q.more) } else { n.to_string() }, p.items[*i as usize].name.to_lowercase()), TEXT)); }
    } else if let Some((e, x, y, _)) = g.ghost().filter(|e| p.ents[e.0 as usize].kind == Kind::Drill) {
        title = format!("{} here", p.ents[e as usize].name);
        let sum = g.ore_under(e, x, y);
        if sum.is_empty() { lines.push((None, "No ore in its area".into(), BAD)); }
        for (i, n) in sum { lines.push((Some(i), format!("{n} {}", p.items[i as usize].name.to_lowercase()), TEXT)); }
    } else {
        let Some(i) = World::ix(tx, ty) else { return };
        let o = g.s.world.ore[i];
        if o.n == 0 { return; }
        title = p.items[o.item as usize].name.clone();
        lines.push((Some(o.item), if o.item == p.crude { format!("Yield {}%. Needs a pumpjack", o.n / 300) } else { format!("{} in this tile", o.n) }, TEXT));
    }
    // Whatever is too long for the panel goes on below.
    let head = fold(cv, &title, 13, true, 186);
    let rows: Vec<(Option<Id>, bool, String, C)> = lines.into_iter().flat_map(|(ic, t, c)| fold(cv, &t, 11, false, if ic.is_some() { 168 } else { 190 }).into_iter().enumerate().map(move |(k, t)| (ic.filter(|_| k == 0), ic.is_some(), t, c))).collect();
    let top = 9 + head.len() as i32 * 19;
    // What does not fit above the shortcut bar and the guns goes into further columns to the left.
    let (y, w) = (300, 206);
    let most = ((ui.strip_top(g).min(ui.h - 100) - 8 - y - top - 4) / 21).max(4) as usize;
    let cols = rows.len().div_ceil(most).max(1) as i32;
    let (x, h) = (ui.w - 8 - w * cols, top + 4 + rows.len().min(most) as i32 * 21);
    let w = w * cols;
    cv.rect(x, y, w, h, a(PANEL, 235)); cv.frame(x, y, w, h, 1, EDGE);
    for (k, t) in head.iter().enumerate() { cv.text(x + 10, y + 5 + k as i32 * 19, t, 13, true, TEXT); }
    for (k, (ic, indent, t, c)) in rows.iter().enumerate() { let (x, yy) = (x + (k / most) as i32 * 206, y + top + (k % most) as i32 * 21); if let Some(i) = ic { let s = sp.icon(p, *i, 18); cv.blit(&s, x + 10, yy); } cv.text(x + if *indent { 33 } else { 10 }, yy, t, 11, false, *c); }
}
/// Text broken into lines no wider than `w` pixels.
fn fold(cv: &mut Canvas, t: &str, size: u8, bold: bool, w: i32) -> Vec<String> {
    let mut out = vec![String::new()];
    for word in t.split(' ') {
        let last = out.last_mut().unwrap();
        let longer = if last.is_empty() { word.to_string() } else { format!("{last} {word}") };
        if !last.is_empty() && cv.text_width(&longer, size, bold) > w { out.push(word.into()); } else { *last = longer; }
    }
    out
}
