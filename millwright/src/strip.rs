//! The shortcut bar, right of the quickbar: which buttons it has, their order, and the list where both are chosen.
use crate::circuits::Hue;
use crate::plans::Tool;
use crate::sim::Game;
use crate::ui::*;
use crate::windows::*;

/// Every button there is, in the usual order.
pub const STRIP: [(Glyph, &str); 20] = [(Glyph::Info, "Show what machines make  Alt"), (Glyph::Undo, "Undo  Ctrl+Z"), (Glyph::Redo, "Redo  Ctrl+Y"), (Glyph::Copy, "Copy an area  Ctrl+C"), (Glyph::Cut, "Cut an area  Ctrl+X"), (Glyph::Paste, "Paste  Ctrl+V"),
    (Glyph::Import, "Import a string"), (Glyph::Print, "New blueprint  Alt+B"), (Glyph::Book, "New blueprint book"), (Glyph::Decon, "Mark for removal  Alt+D  (right-click: settings)"), (Glyph::Upgrade, "Mark for upgrade  Alt+U  (right-click: settings)"),
    (Glyph::CopperWire, "Copper wire  Alt+C"), (Glyph::RedWire, "Red wire  Alt+R"), (Glyph::GreenWire, "Green wire  Alt+G"), (Glyph::Legs, "Exoskeletons on or off  Alt+E"), (Glyph::Port, "Personal roboport on or off  Alt+F"), (Glyph::Logi, "Personal logistics on or off  Alt+L"),
    (Glyph::Spider, "Spidertron remote  Alt+A"), (Glyph::Zap, "Discharge defense remote  Alt+Y"), (Glyph::Artillery, "Artillery targeting remote  Alt+T")];
/// Buttons side by side.
pub const WIDE: i32 = 5;
/// What a click on the bar's own parts does: open or close the list, show or hide a button, take a row to move it, and put all back.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Strip { List, Show(usize), Grab(usize), Usual }

impl Ui {
    /// The buttons in the player's order, each with whether it is to be shown.
    pub fn strip(&self) -> Vec<(usize, bool)> {
        let mut v: Vec<(usize, bool)> = vec![];
        for &(k, on) in &self.more.strip { if (k as usize) < STRIP.len() && !v.iter().any(|x| x.0 == k as usize) { v.push((k as usize, on)); } }
        for k in 0..STRIP.len() { if !v.iter().any(|x| x.0 == k) { v.push((k, true)); } }
        v
    }
    /// Can the player use it yet, and is it on now?
    fn strip_state(&self, g: &Game, k: Glyph) -> (bool, bool) {
        let (t, l, w) = (g.s.player.tool, &g.s.player.plans, g.has_circuits());
        let gear = |k: Glyph| self.vehicle_buttons(g).into_iter().find(|b| b.0 == k).map_or((false, false), |b| (true, b.1));
        match k {
            Glyph::Info => (true, self.alt), Glyph::Undo => (true, !l.undo.is_empty()), Glyph::Redo => (true, !l.redo.is_empty()),
            Glyph::Copy => (true, t == Tool::Copy), Glyph::Cut => (true, t == Tool::Cut), Glyph::Paste => (true, t == Tool::Paste), Glyph::Print => (true, t == Tool::NewPrint),
            Glyph::Decon => (true, t == Tool::Decon), Glyph::Upgrade => (true, t == Tool::Upgrade), Glyph::Import => (true, self.open == Open::Strings),
            Glyph::CopperWire => (w, t == Tool::Wire(Hue::Copper)), Glyph::RedWire => (w, t == Tool::Wire(Hue::Red)), Glyph::GreenWire => (w, t == Tool::Wire(Hue::Green)),
            Glyph::Logi => (g.has_logistics(), g.s.player.logi.on), Glyph::Artillery => (g.has_artillery(), t == Tool::Artillery),
            Glyph::Legs | Glyph::Port | Glyph::Spider | Glyph::Zap => gear(k), _ => (true, false),
        }
    }
    fn strip_shown(&self, g: &Game) -> Vec<(usize, bool)> { self.strip().into_iter().filter(|x| x.1).filter_map(|(k, _)| { let (can, on) = self.strip_state(g, STRIP[k].0); can.then_some((k, on)) }).collect() }
    /// The top of the bar, which grows upwards.
    pub fn strip_top(&self, g: &Game) -> i32 { let n = (self.strip_shown(g).len() as i32 + WIDE - 1) / WIDE; self.h - n.max(2) * (S + 2) - 6 }
    pub fn draw_strip(&self, g: &Game, v: &mut Vec<Elem>) {
        let (x, y) = (self.w / 2 + 5 * (S + 2) + 14, self.strip_top(g));
        v.push(Elem::Area { r: R::new(x - 4, y - 6, WIDE * (S + 2) + 20, self.h - y + 6), act: Act::Panel });
        for (i, (k, on)) in self.strip_shown(g).into_iter().enumerate() {
            let i = i as i32;
            v.push(Elem::Glyph { r: R::new(x + i % WIDE * (S + 2), y + i / WIDE * (S + 2), S, S), g: STRIP[k].0, act: Act::Do(STRIP[k].0), on, tip: STRIP[k].1 });
        }
        let r = R::new(x + WIDE * (S + 2), y, 14, S);
        v.push(Elem::Tab { r, text: String::new(), act: Act::Strip(Strip::List), on: self.more.strip_open });
        for k in 0..3 { v.push(Elem::Box { r: R::new(r.x + 5, r.y + 9 + k * 9, 4, 4), c: [232, 236, 239, 255] }); }
    }
    /// Where the list of buttons is, and how high a row is.
    fn strip_box(&self) -> (R, i32) { let h = STRIP.len() as i32 * 23 + 40; (R::new(self.w / 2 + 5 * (S + 2) - 340, (self.h - self.quickbars() as i32 * (S + 2) - 16 - h).max(6), 340, h), 23) }
    /// The list, drawn above everything else.
    pub fn strip_list(&self, g: &Game, v: &mut Vec<Elem>) {
        if !self.more.strip_open { return; }
        let (r, dy) = self.strip_box();
        v.push(Elem::Area { r, act: Act::Panel }); v.push(Elem::Box { r, c: [28, 33, 38, 250] });
        label(v, r.x + 12, r.y + 9, 13, true, TEXT, "Shortcut bar");
        v.push(Elem::Tab { r: R::new(r.x + r.w - 152, r.y + 6, 110, 24), text: "Usual order".into(), act: Act::Strip(Strip::Usual), on: false });
        v.push(Elem::Tab { r: R::new(r.x + r.w - 34, r.y + 6, 26, 24), text: "X".into(), act: Act::Strip(Strip::List), on: false });
        for (i, (k, on)) in self.strip().into_iter().enumerate() {
            let y = r.y + 36 + i as i32 * dy;
            if self.more.strip_grab == Some(i) { v.push(Elem::Box { r: R::new(r.x + 4, y - 1, r.w - 8, dy), c: [47, 111, 104, 255] }); }
            v.push(Elem::Tab { r: R::new(r.x + 8, y, 38, 21), text: if on { "Yes" } else { "No" }.into(), act: Act::Strip(Strip::Show(i)), on });
            v.push(Elem::Glyph { r: R::new(r.x + 50, y, 21, 21), g: STRIP[k].0, act: Act::Strip(Strip::Show(i)), on: false, tip: STRIP[k].1 });
            let name = STRIP[k].1.split("  ").next().unwrap();
            label(v, r.x + 80, y + 3, 12, false, if self.strip_state(g, STRIP[k].0).0 { TEXT } else { SOFT }, name);
            let grip = R::new(r.x + r.w - 44, y, 34, 21);
            v.push(Elem::Area { r: grip, act: Act::Strip(Strip::Grab(i)) });
            for n in 0..4 { v.push(Elem::Box { r: R::new(grip.x + 3, grip.y + 4 + n * 4 - 1, 28, 2), c: [116, 130, 139, 255] }); }
        }
    }
    pub fn strip_press(&mut self, a: Strip) {
        let keep = |ui: &mut Ui, v: Vec<(usize, bool)>| ui.more.strip = v.into_iter().map(|(k, on)| (k as u8, on)).collect();
        match a {
            Strip::List => self.more.strip_open = !self.more.strip_open,
            Strip::Show(i) => { let mut v = self.strip(); if let Some(x) = v.get_mut(i) { x.1 = !x.1; } keep(self, v); }
            Strip::Grab(i) => self.more.strip_grab = Some(i),
            Strip::Usual => self.more.strip.clear(),
        }
    }
    /// A row held at its ridges follows the pointer.
    pub fn strip_drag(&mut self) {
        let Some(from) = self.more.strip_grab else { return };
        let (r, dy) = self.strip_box();
        let mut v = self.strip();
        let to = ((self.mouse.1 - r.y - 36).div_euclid(dy)).clamp(0, v.len() as i32 - 1) as usize;
        if to == from || from >= v.len() { return; }
        let x = v.remove(from); v.insert(to, x);
        self.more.strip = v.into_iter().map(|(k, on)| (k as u8, on)).collect(); self.more.strip_grab = Some(to);
    }
}
