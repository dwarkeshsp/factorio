//! Keys of the player's own choosing: each control can be put on another key, with or without Ctrl, Shift and Alt, or on none.
//! What is pressed is turned into the key the control usually has before anything else sees it.
use crate::menu::Menu;
use crate::sim::Game;
use crate::ui::*;
use crate::windows::*;
use serde::{Deserialize, Serialize};

/// Everything that can be put on another key, with its usual one. Only ever add to the end: preferences refer to them by number.
pub const CONTROLS: [(&str, &str); 64] = [
    ("Walk up", "w"), ("Walk left", "a"), ("Walk down", "s"), ("Walk right", "d"),
    ("Inventory; yes to a window", "e"), ("Empty the hand, or pick a like one", "q"), ("Turn", "r"), ("Turn the other way", "shift+r"), ("Flip sideways", "h"), ("Flip top to bottom", "v"),
    ("Pick up from the ground", "f"), ("Drop one", "z"), ("Get in or out", "enter"), ("Shoot the nearest", "space"), ("Shoot the one pointed at", "shift+space"), ("Next gun", "c"), ("Couple a train", "j"), ("Uncouple a car", "k"),
    ("Technologies", "t"), ("Production", "p"), ("Blueprint library", "b"), ("Map", "m"), ("Trains", "o"), ("Logistic networks", "l"), ("Character requests", "f1"), ("Character abilities", "f2"), ("Crafting", "f3"),
    ("Swap the quickbars", "x"), ("Quickbar 1", "1"), ("Quickbar 2", "2"), ("Quickbar 3", "3"), ("Quickbar 4", "4"), ("Quickbar 5", "5"), ("Quickbar 6", "6"), ("Quickbar 7", "7"), ("Quickbar 8", "8"), ("Quickbar 9", "9"), ("Quickbar 10", "0"),
    ("Copy", "ctrl+c"), ("Cut", "ctrl+x"), ("Paste", "ctrl+v"), ("Undo", "ctrl+z"), ("Redo", "ctrl+y"), ("Search", "ctrl+f"),
    ("New blueprint", "alt+b"), ("Deconstruction planner", "alt+d"), ("Upgrade planner", "alt+u"), ("Copper wire", "alt+c"), ("Red wire", "alt+r"), ("Green wire", "alt+g"), ("Artillery remote", "alt+t"), ("Spidertron remote", "alt+a"),
    ("Exoskeletons on and off", "alt+e"), ("Personal roboports on and off", "alt+f"), ("Personal logistics on and off", "alt+l"), ("Window before", "alt+left"), ("Window after", "alt+right"),
    ("Smaller floor brush", "-"), ("Larger floor brush", "="), ("View up", "up"), ("View down", "down"), ("View left", "left"), ("View right", "right"), ("Discharge remote", "alt+y"),
];
/// Rows of the list on screen, in two columns.
const ROWS: usize = 13;
const SHIFT: u8 = 1; const CTRL: u8 = 2; const ALT: u8 = 4;

/// The player's own keys. An empty one means none.
#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Bound { pub own: Vec<(u8, String)>, /** Keys now down that stand for others. */ #[serde(skip)] pub down: Vec<(String, String)>, /** The control that waits for its key. */ #[serde(skip)] pub asks: Option<usize> }
impl Bound {
    pub fn key(&self, i: usize) -> &str { self.own.iter().find(|o| o.0 as usize == i).map_or(CONTROLS[i].1, |o| &o.1) }
    /// A line that names keys as they usually are, with the player's own in their place.
    pub fn hint(&self, t: &str) -> String { self.reword(t, false) }
    /// The same for a line of nothing but keys.
    pub fn named(&self, t: &str) -> String { self.reword(t, true) }
    fn reword(&self, t: &str, keys: bool) -> String {
        if self.own.is_empty() { return t.into(); }
        let words: Vec<&str> = t.split(' ').collect();
        let bare = |k: usize| words.get(k).map_or("", |w| w.trim_matches(|c| matches!(c, '(' | ')' | ':' | ',' | '.')));
        words.iter().enumerate().map(|(k, w)| {
            let (b, next) = (bare(k), bare(k + 1));
            // "A" and the like are words too, unless they stand among other keys.
            let is = match b { "" | "I" => false, "A" => keys || matches!(next, "S" | "and"), "Enter" => keys || next.starts_with("get"), "Space" => keys || next == "shoots", "-" | "=" => keys, "0" | "1" => t == "1 to 0", _ => b.contains('+') || b.len() == 1 && b.as_bytes()[0].is_ascii_uppercase() || matches!(b, "F1" | "F2" | "F3") };
            match CONTROLS.iter().position(|c| is && (written(c.1).eq_ignore_ascii_case(b) || c.1 == b)) { Some(i) if self.key(i) != CONTROLS[i].1 => { let to = self.key(i); w.replacen(b, &if to.is_empty() { "(no key)".into() } else { written(to) }, 1) } _ => w.to_string() }
        }).collect::<Vec<_>>().join(" ")
    }
    fn set(&mut self, i: usize, k: String) { self.own.retain(|o| o.0 as usize != i); if k != CONTROLS[i].1 { self.own.push((i as u8, k)); } }
    /// What a key stands for with Shift, Ctrl and Alt as they are: the usual one and what goes with it, or nothing.
    fn meant(&self, k: &str, mods: u8) -> Option<(String, u8)> {
        let whole = join(mods, k);
        if let Some(o) = self.own.iter().find(|o| o.1 == whole) { let (m, k) = split(CONTROLS[o.0 as usize].1); return Some((k.into(), m)); }
        // A key alone goes on working with Shift or Ctrl held, as the usual ones do: walking while Shift is down.
        let known = CONTROLS.iter().any(|c| c.1 == whole);
        if mods != 0 && !known { if let Some(o) = self.own.iter().find(|o| o.1 == k && !CONTROLS[o.0 as usize].1.contains('+')) { return Some((CONTROLS[o.0 as usize].1.into(), mods)); } }
        // The usual key of a control that has gone elsewhere does nothing, unless it does something else with these.
        let gone = |t: &str| self.own.iter().any(|o| CONTROLS[o.0 as usize].1 == t);
        if gone(&whole) || mods != 0 && !known && gone(k) { return None; }
        Some((k.into(), mods))
    }
}
fn join(m: u8, k: &str) -> String { format!("{}{}{}{k}", if m & CTRL > 0 { "ctrl+" } else { "" }, if m & SHIFT > 0 { "shift+" } else { "" }, if m & ALT > 0 { "alt+" } else { "" }) }
fn split(t: &str) -> (u8, &str) { let mut t = t; let mut m = 0; loop { if let Some(r) = t.strip_prefix("ctrl+") { m |= CTRL; t = r; } else if let Some(r) = t.strip_prefix("shift+") { m |= SHIFT; t = r; } else if let Some(r) = t.strip_prefix("alt+") { m |= ALT; t = r; } else { return (m, t); } } }
/// A key as it is written on it.
pub fn written(t: &str) -> String {
    if t.is_empty() { return "none".into(); }
    let (m, k) = split(t);
    let mut c = k.chars(); let k = match k { "space" => "Space".into(), "-" => "Minus".into(), "=" => "Equals".into(), _ => c.next().map_or(String::new(), |a| a.to_uppercase().collect::<String>() + c.as_str()) };
    format!("{}{}{}{k}", if m & CTRL > 0 { "Ctrl+" } else { "" }, if m & SHIFT > 0 { "Shift+" } else { "" }, if m & ALT > 0 { "Alt+" } else { "" })
}

impl Ui {
    fn mods(&self) -> u8 { self.shift as u8 * SHIFT | self.ctrl as u8 * CTRL | self.alt_down as u8 * ALT }
    fn with(&mut self, m: u8) { (self.shift, self.ctrl, self.alt_down) = (m & SHIFT > 0, m & CTRL > 0, m & ALT > 0); }
    pub fn key_down(&mut self, g: &mut Game, k: &str) {
        let held = matches!(k, "shift" | "ctrl" | "alt");
        if !held { if let Some(i) = self.more.bound.asks.take() {
            if self.open == Open::Keys { if self.alt_down { self.alt_used = true; } if k != "escape" { let t = join(self.mods(), k); self.more.bound.set(i, t); } return; }
        } }
        // Typing, Escape and the list of keys itself always go by what is written on the keys.
        if held || k == "escape" || self.field.is_some() || self.more.bound.own.is_empty() { return self.key_pressed(g, k); }
        let was = self.mods();
        let Some((to, m)) = self.more.bound.meant(k, was) else { if self.alt_down { self.alt_used = true; } return };
        if to == k && m == was { return self.key_pressed(g, k); }
        self.more.bound.down.push((k.into(), to.clone()));
        self.with(m);
        self.key_pressed(g, &to);
        self.with(was);
        if self.alt_down { self.alt_used = true; }
    }
    pub fn key_up(&mut self, g: &mut Game, k: &str) {
        let d = &mut self.more.bound.down;
        match d.iter().position(|d| d.0 == k) { Some(i) => { let to = d.remove(i).1; self.key_released(g, &to); } None => self.key_released(g, k) }
    }
    /// The window that puts controls on other keys.
    pub fn keys(&self, v: &mut Vec<Elem>) {
        let (w, h) = (720, 520);
        let (x, y) = self.place(w, h);
        panel(v, R::new(x, y, w, h), "Keys");
        v.push(close(x + w - 4, y));
        label(v, x + 16, y + 42, 12, false, SOFT, "Click a key, then press the new one, with Ctrl, Shift or Alt if you like. Right-click: no key.");
        let b = &self.more.bound;
        let from = self.key_row();
        for (i, c) in CONTROLS.iter().enumerate().skip(from * 2).take(ROWS * 2) {
            let (cx, cy) = (x + 16 + (i % 2) as i32 * 350, y + 66 + ((i / 2 - from) as i32) * 31);
            let k = b.key(i);
            let twice = !k.is_empty() && (0..CONTROLS.len()).any(|j| j != i && b.key(j) == k);
            label(v, cx, cy + 5, 12, false, if twice { BAD } else { TEXT }, c.0);
            v.push(Elem::Tab { r: R::new(cx + 220, cy, 116, 27), text: if b.asks == Some(i) { "Press a key".into() } else { written(k) }, act: Act::Menu(Menu::Key(i)), on: b.asks == Some(i) || k != c.1 });
        }
        v.push(Elem::Button { r: R::new(x + 16, y + h - 42, 120, 30), text: "Back".into(), act: Act::Menu(Menu::Go(Open::Settings)), on: true });
        v.push(Elem::Button { r: R::new(x + 146, y + h - 42, 160, 30), text: "All as usual".into(), act: Act::Menu(Menu::Usual), on: !b.own.is_empty() });
        label(v, x + 330, y + h - 35, 12, false, SOFT, "Red: on the same key as another.  Wheel: more");
    }
    fn key_row(&self) -> usize { self.rows[0].clamp(0, ((CONTROLS.len() + 1) / 2 - ROWS) as i32) as usize }
    pub fn key_scroll(&mut self, by: i32) { self.rows[0] = self.key_row() as i32 + by; self.rows[0] = self.key_row() as i32; }
    pub fn key_press(&mut self, i: usize, right: bool) { if right { self.more.bound.asks = None; self.more.bound.set(i, String::new()); } else { self.more.bound.asks = Some(i); } }
}
