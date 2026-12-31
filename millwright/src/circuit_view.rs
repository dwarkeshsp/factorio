//! The windows of circuit networks: a building's connection, the combinators, lamp, speaker, display panel and power switch, and the
//! window in which a signal is chosen. How it all looks is in `circuit_draw`.
use crate::circuits::*;
use crate::gfx::*;
use crate::plans::Tool;
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// Which condition of a building.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum At { Main, Stock, Side(u8), Clause(u8), Msg(u8) }
/// A place in the settings that holds a signal, or a signal or a number.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Spot { Left(At), Right(At), Of(Op), A, B, Out, Send(bool, u8), Const(u8, u8), Index, Count, Time(u8), Part(u8), Packed, Volume, Alert, Icon, MsgIcon(u8), /** A picture to put into the text of a panel: its own, or that of a message. */ Into(Option<u8>) }
/// A list that drops down from a button.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Menu { Cmp(At), Sum, Index, Way, Instrument, Note }
/// A text box in one of these windows.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Text { /** The number in the signal window. */ Num, Note, Group(u8), /** The multiplier of a group. */ Times(u8), Alert, Panel, Msg(u8), Send(bool, u8), Every, Level(u8), Volume }
impl Text {
    pub fn number(&self) -> bool { matches!(self, Text::Num | Text::Send(..) | Text::Every | Text::Level(_) | Text::Volume | Text::Times(_)) }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Do {
    /** The page beside the window: circuit network or robots. */ Page(u8), Enable, Robots, Op(Op), Mode(u8), Open(Menu), Choose(Menu, u8), Spot(Spot), Sig(Sig), Tab(u8), Set, Wire(Spot, Hue),
    AddClause(bool), DropClause(u8), Join(u8), AddSend(bool), DropSend(bool, u8), Count(bool, u8), Power, GroupOn(u8), AddGroup, DropGroup(u8), Way(u8), Rising, Always, Colors, Poly, Pitch, Stop, Alert, OnMap, Scope(u8),
    /** A slider: which, where it begins and how wide it is. */ Slide(u8, i16, i16), AddMsg, DropMsg(u8), MsgUp(u8), Tech,
}
/// What these windows remember while they are open.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct View { pub page: u8, pub want: Option<Spot>, pub chosen: Option<Sig>, pub num: String, pub text: String, pub menu: Option<Menu>, pub top: u8, pub signals: bool, /** Of the signals, those of creatures and the land. */ pub land: bool }

/// What only these windows are made of.
pub enum Bit {
    /** A slot for a signal: with a number beside it, or a number alone. */ Sign { r: R, sig: Option<Sig>, n: Option<i32>, act: Act, mark: bool },
    Check { r: R, text: String, act: Act, on: bool },
    /** One of the two wires an operand is read from. */ Lead { r: R, hue: Hue, on: bool, act: Act },
    Slider { r: R, k: i32, act: Act, c: C },
    Swatch { r: R, c: C },
}
impl Bit { pub fn target(&self) -> Option<(R, Act)> { match self { Bit::Sign { r, act, .. } | Bit::Check { r, act, .. } | Bit::Lead { r, act, .. } | Bit::Slider { r, act, .. } => Some((*r, *act)), _ => None } } }

const RED: Hue = Hue::Red;
const GREEN: Hue = Hue::Green;

/// Has it a window made for its circuit settings?
pub fn own_window(k: Kind) -> bool { matches!(k, Kind::Lamp | Kind::Combinator | Kind::Switch | Kind::Speaker | Kind::Panel) }
/// Does a click open the window of this building only for its circuit settings? Belts and the like open once they are wired, others always.
pub fn opens(g: &Game, id: u32) -> bool { g.s.world.get(id).map_or(false, |e| { let k = g.p.ents[e.p as usize].kind; own_window(k) || matches!(k, Kind::Pump | Kind::Mine) || (wirable(k) && k != Kind::Pole && g.wired(id)) }) }

// ---- reading and changing settings by place ----

impl Circuit {
    pub fn at(&self, a: At) -> Option<Cond> {
        Some(match (a, &self.part) { (At::Main, _) => self.cond, (At::Stock, _) => self.stock, (At::Side(k), _) => self.sides[k as usize % 4], (At::Clause(k), Part::Decide(d)) => d.when.get(k as usize)?.cond, (At::Msg(k), Part::Panel(l)) => l.list.get(k as usize)?.cond, _ => return None })
    }
    fn at_mut(&mut self, a: At) -> Option<&mut Cond> {
        Some(match (a, &mut self.part) { (At::Main, _) => &mut self.cond, (At::Stock, _) => &mut self.stock, (At::Side(k), _) => &mut self.sides[k as usize % 4], (At::Clause(k), Part::Decide(d)) => &mut d.when.get_mut(k as usize)?.cond, (At::Msg(k), Part::Panel(l)) => &mut l.list.get_mut(k as usize)?.cond, _ => return None })
    }
    pub fn value(&self, s: Spot) -> Option<Value> {
        let v = |x: Option<Sig>| x.map(Value::Sig);
        match (s, &self.part) {
            (Spot::Left(a), _) => v(self.at(a)?.left), (Spot::Right(a), _) => Some(self.at(a)?.right), (Spot::Of(o), _) => v(self.sig(o)),
            (Spot::A, Part::Arith(a)) => Some(a.a), (Spot::B, Part::Arith(a)) => Some(a.b), (Spot::Out, Part::Arith(a)) => v(a.out),
            (Spot::Send(o, k), Part::Decide(d)) => v(if o { &d.other } else { &d.then }.get(k as usize)?.sig),
            (Spot::Const(g, k), Part::Constant { groups, .. }) => v(groups.get(g as usize)?.rows.get(k as usize).copied().flatten().map(|x| x.0)),
            (Spot::Index, Part::Selector(x)) => Some(x.index), (Spot::Count, Part::Selector(x)) => v(x.count), (Spot::Time(k), Part::Selector(x)) => v(x.time[k as usize]),
            (Spot::Part(k), Part::Lamp(l)) => v(l.parts[k as usize]), (Spot::Packed, Part::Lamp(l)) => v(l.packed),
            (Spot::Volume, Part::Speaker(k)) => v(k.volume_sig), (Spot::Alert, Part::Speaker(k)) => v(k.icon),
            (Spot::Icon, Part::Panel(l)) => v(l.icon), (Spot::MsgIcon(k), Part::Panel(l)) => v(l.list.get(k as usize)?.icon),
            _ => None,
        }
    }
    pub fn put(&mut self, s: Spot, to: Option<Value>) {
        let sig = match to { Some(Value::Sig(x)) => Some(x), _ => None };
        let val = to.unwrap_or_default();
        match s { Spot::Left(a) => { if let Some(c) = self.at_mut(a) { c.left = sig; } return; } Spot::Right(a) => { if let Some(c) = self.at_mut(a) { c.right = val; } return; } Spot::Of(o) => { if let Some(x) = self.ops.iter_mut().find(|x| x.0 == o) { x.1 = sig; } return; } _ => {} }
        match (s, &mut self.part) {
            (Spot::A, Part::Arith(a)) => a.a = val, (Spot::B, Part::Arith(a)) => a.b = val, (Spot::Out, Part::Arith(a)) => a.out = sig,
            (Spot::Send(o, k), Part::Decide(d)) => if let Some(x) = if o { &mut d.other } else { &mut d.then }.get_mut(k as usize) { x.sig = sig; },
            (Spot::Const(g, k), Part::Constant { groups, .. }) => if let Some(x) = groups.get_mut(g as usize) { let k = k as usize; if x.rows.len() <= k { x.rows.resize(k + 1, None); } x.rows[k] = sig.map(|s| (s, x.rows[k].map_or(1, |r| r.1))); while x.rows.last() == Some(&None) { x.rows.pop(); } },
            (Spot::Index, Part::Selector(x)) => x.index = val, (Spot::Count, Part::Selector(x)) => x.count = sig, (Spot::Time(k), Part::Selector(x)) => x.time[k as usize] = sig,
            (Spot::Part(k), Part::Lamp(l)) => l.parts[k as usize] = sig, (Spot::Packed, Part::Lamp(l)) => l.packed = sig,
            (Spot::Volume, Part::Speaker(k)) => k.volume_sig = sig, (Spot::Alert, Part::Speaker(k)) => k.icon = sig,
            (Spot::Icon, Part::Panel(l)) => l.icon = sig, (Spot::MsgIcon(k), Part::Panel(l)) => if let Some(m) = l.list.get_mut(k as usize) { m.icon = sig; },
            _ => {}
        }
        // An operation without Each has nothing to send as Each.
        if let Part::Arith(a) = &mut self.part { if a.out == Some(EACH) && a.a != Value::Sig(EACH) && a.b != Value::Sig(EACH) { a.out = None; } }
    }
    /// The wires an operand is read from.
    fn wires(&mut self, s: Spot) -> Option<&mut Wires> {
        Some(match (s, &mut self.part) {
            (Spot::A, Part::Arith(a)) => &mut a.a_from, (Spot::B, Part::Arith(a)) => &mut a.b_from,
            (Spot::Left(At::Clause(k)), Part::Decide(d)) => &mut d.when.get_mut(k as usize)?.left_from, (Spot::Right(At::Clause(k)), Part::Decide(d)) => &mut d.when.get_mut(k as usize)?.right_from,
            (Spot::Send(o, k), Part::Decide(d)) => &mut if *&o { &mut d.other } else { &mut d.then }.get_mut(k as usize)?.from,
            _ => return None,
        })
    }
    /// Which of Everything, Anything and Each can stand here.
    fn logic(&self, s: Spot) -> Vec<Sig> {
        match (s, &self.part) {
            (Spot::Left(At::Clause(_)), _) => vec![EVERYTHING, ANYTHING, EACH], (Spot::Left(_), _) => vec![EVERYTHING, ANYTHING], (Spot::A | Spot::B, _) => vec![EACH],
            (Spot::Out, Part::Arith(a)) if a.a == Value::Sig(EACH) || a.b == Value::Sig(EACH) => vec![EACH],
            (Spot::Send(..), Part::Decide(d)) => if d.each() { vec![EACH, ANYTHING] } else { vec![EVERYTHING, ANYTHING] }, (Spot::MsgIcon(_), _) => vec![ANYTHING], _ => vec![],
        }
    }
}
impl Spot { /// Can a number stand here instead of a signal?
    fn number(&self) -> bool { matches!(self, Spot::Right(_) | Spot::A | Spot::B | Spot::Index) } }

/// The names of what a speaker plays.
pub fn note_name(i: usize, n: usize) -> String {
    match i {
        0 => ["Alarm 1", "Alarm 2", "Buzzer 1", "Buzzer 2", "Buzzer 3", "Siren"][n % 6].into(), 1 => ["Achievement", "New objective", "Research done", "Construction done", "Crafting done"][n % 5].into(),
        2 => ["Kick 1", "Kick 2", "Snare 1", "Snare 2", "Snare 3", "Hat 1", "Hat 2", "Fx", "High Q", "Percussion 1", "Percussion 2", "Crash", "Reverse cymbal", "Clap", "Shaker", "Cowbell", "Triangle"][n % 17].into(),
        _ => { let k = n + 5; format!("{}{}", ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][k % 12], k / 12 + if i == 4 { 2 } else { 3 }) }
    }
}

/// A window being put together. What drops down comes last, over everything else.
struct Sheet<'a> { v: &'a mut Vec<Elem>, view: &'a View, field: Option<Field>, all: bool, drop: Option<(R, Menu, Vec<String>, usize)> }
impl Sheet<'_> {
    fn label(&mut self, x: i32, y: i32, c: C, t: impl Into<String>) { self.v.push(Elem::Label { x, y, size: 12, bold: false, text: t.into(), c }); }
    fn head(&mut self, x: i32, y: i32, t: &str) { self.v.push(Elem::Label { x, y, size: 13, bold: true, text: t.into(), c: TEXT }); }
    fn rule(&mut self, x: i32, y: i32, w: i32) { self.v.push(Elem::Line { x0: x, y0: y, x1: x + w, y1: y, c: rgb(0x3a444e) }); }
    fn check(&mut self, x: i32, y: i32, w: i32, t: &str, d: Do, on: bool) { self.v.push(Elem::Circuit(Bit::Check { r: R::new(x, y, w, 24), text: t.into(), act: Act::Circuit(d), on })); }
    fn button(&mut self, x: i32, y: i32, w: i32, t: &str, d: Do) { self.v.push(Elem::Button { r: R::new(x, y, w, 26), text: t.into(), act: Act::Circuit(d), on: true }); }
    fn tab(&mut self, x: i32, y: i32, w: i32, t: &str, d: Do, on: bool) { self.v.push(Elem::Tab { r: R::new(x, y, w, 26), text: t.into(), act: Act::Circuit(d), on }); }
    fn spot(&mut self, c: &Circuit, x: i32, y: i32, s: Spot) {
        let (sig, n) = match c.value(s) { Some(Value::Sig(k)) => (Some(k), None), Some(Value::Num(n)) => (None, Some(n)), None => (None, None) };
        let n = if let (Spot::Const(g, k), Part::Constant { groups, .. }) = (s, &c.part) { groups.get(g as usize).and_then(|g| g.rows.get(k as usize).copied().flatten()).map(|x| x.1) } else { n };
        self.v.push(Elem::Circuit(Bit::Sign { r: R::new(x, y, S, S), sig, n, act: Act::Circuit(Do::Spot(s)), mark: self.view.want == Some(s) }));
    }
    fn leads(&mut self, x: i32, y: i32, s: Spot, w: Wires) { for (k, hue, on) in [(0, RED, w.red), (1, GREEN, w.green)] { self.v.push(Elem::Circuit(Bit::Lead { r: R::new(x, y + k * 21, 19, 19), hue, on, act: Act::Circuit(Do::Wire(s, hue)) })); } }
    fn menu(&mut self, x: i32, y: i32, w: i32, m: Menu, list: Vec<String>, on: usize) {
        let r = R::new(x, y, w, 26);
        self.v.push(Elem::Tab { r, text: format!("{} ▾", list.get(on).map_or("", |s| s.as_str())), act: Act::Circuit(Do::Open(m)), on: self.view.menu == Some(m) });
        if self.view.menu == Some(m) { self.drop = Some((r, m, list, on)); }
    }
    fn cond(&mut self, c: &Circuit, x: i32, y: i32, a: At) {
        let k = c.at(a).unwrap_or_default();
        self.spot(c, x, y, Spot::Left(a));
        self.menu(x + S + 6, y + 7, 52, Menu::Cmp(a), Cmp::ALL.iter().map(|c| c.sign().to_string()).collect(), Cmp::ALL.iter().position(|q| *q == k.cmp).unwrap());
        self.spot(c, x + S + 64, y, Spot::Right(a));
    }
    fn text(&mut self, x: i32, y: i32, w: i32, t: Text, now: &str, hint: &'static str) {
        let on = self.field == Some(Field::Circuit(t));
        let mut s = if !on { now.to_string() } else if t == Text::Num { self.view.num.clone() } else { self.view.text.clone() };
        s = s.replace('\n', " ¶ ");
        // The end of what is being typed stays in sight.
        let most = (w / 8).max(4) as usize; let n = s.chars().count();
        if n > most { s = if on { s.chars().skip(n - most).collect() } else { s.chars().take(most - 1).collect::<String>() + "…" }; }
        self.v.push(Elem::Field { r: R::new(x, y, w, 26), text: s, hint, field: Field::Circuit(t), on, all: self.all });
    }
    /// The signals on a wire, the most telling first.
    fn strip(&mut self, g: &Game, x: i32, y: i32, w: i32, rows: i32, s: &Signals, c: C) {
        self.v.push(Elem::Box { r: R::new(x, y, w, rows * 34 + 6), c: rgb(0x1b2025) }); self.v.push(Elem::Box { r: R::new(x, y, 4, rows * 34 + 6), c });
        let across = (w - 10) / 34;
        for (k, (s, n)) in s.listed(&g.p).into_iter().take((across * rows) as usize).enumerate() { let k = k as i32; self.v.push(Elem::Circuit(Bit::Sign { r: R::new(x + 8 + k % across * 34, y + 4 + k / across * 34, 32, 32), sig: Some(s), n: Some(n), act: Act::Panel, mark: false })); }
    }
    fn finish(self) {
        let Some((r, m, list, on)) = self.drop else { return };
        // Twelve to a column.
        let (n, w) = (list.len() as i32, r.w.max(if list.iter().any(|t| t.len() > 9) { 150 } else { 52 }));
        let (cols, h) = ((n + 11) / 12, n.min(12) * 27 + 4);
        let y = (r.y + 28).min(self.v.iter().find_map(|e| if let Elem::Panel { r, .. } = e { Some(r.y + r.h - h) } else { None }).unwrap_or(9999).max(r.y + 28 - h / 2));
        let b = R::new(r.x, y, cols * (w + 2) + 4, h);
        self.v.push(Elem::Area { r: b, act: Act::Panel }); self.v.push(Elem::Box { r: b, c: rgb(0x12161a) });
        for (k, t) in list.into_iter().enumerate() { let i = k as i32; self.v.push(Elem::Tab { r: R::new(b.x + 3 + i / 12 * (w + 2), b.y + 3 + i % 12 * 27, w, 26), text: t, act: Act::Circuit(Do::Choose(m, k as u8)), on: k == on }); }
    }
}
fn hue_color(h: Hue) -> C { match h { Hue::Red => rgb(0xe8473c), Hue::Green => rgb(0x46c85a), Hue::Copper => rgb(0xd08848) } }

impl Ui {
    fn sheet<'a>(&'a self, v: &'a mut Vec<Elem>) -> Sheet<'a> { Sheet { v, view: &self.more.circuit, field: self.field, all: self.all, drop: None } }

    /// The window of a building that is all about circuits. True if it has one.
    pub fn circuit_window(&self, g: &Game, id: u32, v: &mut Vec<Elem>) -> bool {
        let Some(e) = g.s.world.get(id) else { return false };
        let c = g.circuit(e);
        match &c.part {
            Part::Constant { .. } => self.constant(g, e, &c, v), Part::Arith(_) => self.arithmetic(g, e, &c, v), Part::Decide(_) => self.decider(g, e, &c, v), Part::Selector(_) => self.selector(g, e, &c, v),
            Part::Lamp(_) | Part::Speaker(_) | Part::Panel(_) | Part::Switch { .. } => { let (x, y) = self.place(868, 440); self.connection(g, id, x, y, v); self.device(g, e, &c, x + 436, y, v); v.push(close(x + 864, y)); }
            Part::None => return false,
        }
        true
    }
    /// The two buttons at the top right of a building's window that show its connections instead of the inventory.
    pub fn connect_buttons(&self, g: &Game, id: u32, right: i32, y: i32, v: &mut Vec<Elem>) {
        let Some(e) = g.s.world.get(id) else { return };
        let k = g.p.ents[e.p as usize].kind;
        if !wirable(k) { return; }
        let page = self.more.circuit.page;
        v.push(Elem::Glyph { r: R::new(right - 62, y + 4, 28, 26), g: Glyph::Circuit, act: Act::Circuit(Do::Page(1)), on: page > 0, tip: "Circuit network" });
        if heeds_robots(k) { v.push(Elem::Glyph { r: R::new(right - 92, y + 4, 28, 26), g: Glyph::Robots, act: Act::Circuit(Do::Page(2)), on: page > 0, tip: "Logistic network" }); }
    }

    /// How a building is connected: what it does with the signals on its wires, or with what robots have in stock.
    pub fn connection(&self, g: &Game, id: u32, x: i32, y: i32, v: &mut Vec<Elem>) {
        let Some(e) = g.s.world.get(id) else { return };
        let (k, c) = (g.p.ents[e.p as usize].kind, g.circuit(e));
        // Conditions on what robots have in stock stand below those on the wires.
        let robots = heeds_robots(k);
        let h = if robots { 590.min(self.h - 92 - y) } else { 480 };
        panel(v, R::new(x, y, 432, h), if robots { "Circuit and logistic network" } else { "Circuit network" });
        let mut b = self.sheet(v);
        let lx = x + 14;
        let mut ly = y + 44;
        let stock = |b: &mut Sheet, y: i32| {
            b.rule(lx, y, 404); b.head(lx, y + 6, "Logistic network");
            match g.stock_at(e) { Some(s) => b.label(lx + 150, y + 7, SOFT, if s.0.len() == 1 { "robots hold one kind of thing".into() } else { format!("robots hold {} kinds of things", s.0.len()) }), None => b.label(lx + 150, y + 7, BAD, "not in reach of one") }
            b.check(lx, y + 27, 200, heeds(k).unwrap_or("Enable if"), Do::Robots, c.robots);
            if c.robots { b.cond(&c, lx + 28, y + 53, At::Stock); }
        };
        let Some(at) = g.layout.web.at.get(&id) else {
            b.label(lx, ly, BAD, "Not connected"); ly += 22;
            for t in ["Tie a red or a green wire to it: Alt+R or Alt+G takes one in", "hand, then click this and what it should be joined to."] { b.label(lx, ly, SOFT, self.more.bound.hint(t)); ly += 18; }
            if robots { stock(&mut b, ly + 10); }
            b.finish(); return;
        };
        let nets: Vec<String> = [(0, "red"), (1, "green")].iter().filter(|n| at[n.0] >= 0).map(|n| format!("{} network {}", n.1, at[n.0] + 1)).collect();
        b.label(lx, ly, GOOD, format!("Connected to {}", nets.join(" and "))); ly += 24;
        if let Some(t) = heeds(k).filter(|_| k != Kind::Lab && (k != Kind::Chest || g.p.ents[e.p as usize].role.is_some())) {
            if k == Kind::Speaker { b.head(lx, ly + 3, "Play if"); } else { b.check(lx, ly, 220, t, Do::Enable, c.enable); }
            ly += 28;
            if c.enable { b.cond(&c, lx + 28, ly, At::Main); ly += 48; }
        }
        for r in rows(&g.p, e.p) {
            if matches!(r.op, Op::Crafting | Op::Fuel) && k != Kind::Boiler && k != Kind::Reactor && !c.has(Op::Contents) { continue; }
            if r.op == Op::Fuel && !g.p.ents[e.p as usize].burner && k != Kind::Reactor { continue; }
            let deep = matches!(r.op, Op::Crafting | Op::Fuel) && k != Kind::Boiler && k != Kind::Reactor;
            let on = c.has(r.op);
            let tall = on && r.sig.is_some();
            b.check(lx + if deep { 28 } else { 0 }, ly + if tall { 8 } else { 0 }, 300, r.text, Do::Op(r.op), on);
            if tall { b.spot(&c, lx + 340, ly, Spot::Of(r.op)); }
            ly += if tall { 44 } else { 28 };
            if !on { continue; }
            match r.op {
                Op::InSides | Op::OutSides => { let n = if r.op == Op::InSides { 0 } else { 2 }; for (i, t) in ["Left if", "Right if"].iter().enumerate() { let cx = lx + 28 + i as i32 * 192; b.label(cx, ly + 12, SOFT, *t); b.cond(&c, cx + 46, ly, At::Side(n + i as u8)); } ly += 48; }
                Op::OnlyTargets => { b.cond(&c, lx + 28, ly, At::Side(0)); ly += 48; }
                Op::SetResearch => {
                    b.cond(&c, lx + 28, ly, At::Main);
                    b.button(lx + 200, ly - 4, 190, "Choose the current one", Do::Tech);
                    b.label(lx + 200, ly + 26, TEXT, c.tech.map_or("No technology chosen".into(), |t| g.p.techs[t as usize].name.clone())); ly += 50;
                }
                _ => {}
            }
            if let Some((_, list)) = modes(&g.p, e.p).filter(|m| m.0 == r.op) { let w = 384 / list.len() as i32; for (i, t) in list.iter().enumerate() { b.tab(lx + 28 + i as i32 * (w + 2) - 8, ly, w, t, Do::Mode(i as u8), c.mode == i as u8); } ly += 34; }
        }
        if robots { stock(&mut b, ly + 2); ly += if c.robots { 98 } else { 56 }; }
        // What is on the wires.
        let (r, n) = g.on_wires(id, 0);
        let mut sy = (y + h - 10 - 40 * ((at[0] >= 0) as i32 + (at[1] >= 0) as i32)).max(ly + 4);
        for (s, i, h) in [(r, 0, RED), (n, 1, GREEN)] { if at[i] >= 0 { b.strip(g, lx, sy, 404, 1, s, hue_color(h)); sy += 42; } }
        b.finish();
    }

    /// The settings that only lamps, speakers, display panels and power switches have.
    fn device(&self, g: &Game, e: &Ent, c: &Circuit, x: i32, y: i32, v: &mut Vec<Elem>) {
        let q = &g.p.ents[e.p as usize];
        let wired = g.wired(e.id);
        panel(v, R::new(x, y, 432, 480), &q.name);
        let mut b = self.sheet(v);
        let lx = x + 14;
        b.v.push(Elem::Portrait { r: R::new(lx, y + 44, 80, 80), id: e.id });
        b.head(lx + 94, y + 46, &if q.kind == Kind::Switch { (if e.active { "On: both sides are one network" } else { "Off" }).to_string() } else { g.status_text(e) });
        let mut ly = y + 136;
        match &c.part {
            Part::Switch { on } => {
                let told = wired && c.enable || c.robots;
                if told { b.label(lx, ly, SOFT, "A condition decides"); } else { b.tab(lx, ly, 100, "Off", Do::Power, !on); b.tab(lx + 104, ly, 100, "On", Do::Power, *on); }
                ly += 40; for t in ["Joins the electric networks tied to its two sides.", "Tie copper wires to its left and right half: Alt+C."] { b.label(lx, ly, SOFT, self.more.bound.hint(t)); ly += 18; }
            }
            Part::Lamp(l) => {
                b.check(lx, ly, 200, "Always on", Do::Always, l.always); ly += 34;
                b.head(lx, ly, "Color"); b.v.push(Elem::Circuit(Bit::Swatch { r: R::new(lx + 60, ly - 2, 60, 22), c: [l.color[0], l.color[1], l.color[2], 255] })); ly += 28;
                for (k, t) in ["Red", "Green", "Blue"].iter().enumerate() {
                    b.label(lx, ly + 4, SOFT, *t);
                    let mut c = rgb(0x30373e); c[k] = 230;
                    b.v.push(Elem::Circuit(Bit::Slider { r: R::new(lx + 60, ly, 260, 24), k: l.color[k] as i32 * 1000 / 255, act: Act::Circuit(Do::Slide(k as u8, (lx + 60) as i16, 260)), c }));
                    b.text(lx + 334, ly - 1, 56, Text::Level(k as u8), &l.color[k].to_string(), ""); ly += 32;
                }
                b.rule(lx, ly + 4, 404); ly += 14;
                if !wired { b.label(lx, ly, SOFT, "Wired, it can also take its color from signals."); }
                else {
                    b.check(lx, ly, 300, "Take the color from signals", Do::Colors, l.colors); ly += 32;
                    if l.colors {
                        b.menu(lx + 28, ly, 220, Menu::Way, vec!["First color signal".into(), "Red, green, blue parts".into(), "One packed number".into()], l.way as usize); ly += 36;
                        match l.way { Colors::Mapping => b.label(lx + 28, ly, SOFT, "Red, green, blue, yellow, magenta, cyan, white, grey, black"), Colors::Parts => for k in 0..3 { b.spot(c, lx + 28 + k * 46, ly, Spot::Part(k as u8)); }, Colors::Packed => { b.spot(c, lx + 28, ly, Spot::Packed); b.label(lx + 78, ly + 12, SOFT, "65536 x red + 256 x green + blue"); } }
                    }
                }
            }
            Part::Speaker(k) => {
                b.label(lx, ly + 4, SOFT, "Volume");
                b.v.push(Elem::Circuit(Bit::Slider { r: R::new(lx + 60, ly, 200, 24), k: k.volume * 10, act: Act::Circuit(Do::Slide(3, (lx + 60) as i16, 200)), c: ACCENT }));
                b.text(lx + 272, ly - 1, 50, Text::Volume, &k.volume.to_string(), ""); b.label(lx + 326, ly + 4, SOFT, "% or"); b.spot(c, lx + 360, ly - 8, Spot::Volume); ly += 38;
                for (i, t) in ["Heard nearby", "On all the land", "Everywhere"].iter().enumerate() { b.tab(lx + i as i32 * 134, ly, 132, t, Do::Scope(i as u8), k.scope == i as u8); } ly += 34;
                b.check(lx, ly, 200, "Polyphony", Do::Poly, k.polyphony); b.check(lx + 204, ly, 200, "Signal value is the pitch", Do::Pitch, k.pitch); ly += 28;
                b.check(lx, ly, 320, "Stop the last sound when a new one starts", Do::Stop, k.stop); ly += 34;
                let i = k.instrument as usize % INSTRUMENTS.len();
                b.menu(lx, ly, 190, Menu::Instrument, INSTRUMENTS.iter().map(|x| x.0.to_string()).collect(), i);
                if !k.pitch { b.menu(lx + 198, ly, 206, Menu::Note, (0..INSTRUMENTS[i].1).map(|n| note_name(i, n)).collect(), k.note as usize); } ly += 38;
                b.rule(lx, ly - 4, 404); ly += 6;
                b.check(lx, ly, 200, "Show an alert", Do::Alert, k.alert);
                if k.alert { b.check(lx + 204, ly, 200, "Show it on the map", Do::OnMap, k.on_map); ly += 32; b.spot(c, lx, ly, Spot::Alert); b.text(lx + 50, ly + 7, 354, Text::Alert, &k.text, "Message"); }
            }
            Part::Panel(l) => {
                b.check(lx, ly, 200, "Always show the text", Do::Always, l.always); b.check(lx + 204, ly, 200, "Show it on the map", Do::OnMap, l.on_map); ly += 32;
                b.rule(lx, ly, 404); ly += 10;
                if !wired { b.spot(c, lx, ly, Spot::Icon); b.text(lx + 50, ly + 7, 296, Text::Panel, &l.text, "Text (Enter: new line)"); b.button(lx + 350, ly + 7, 54, "+ Icon", Do::Spot(Spot::Into(None))); ly += 56; b.label(lx, ly, SOFT, "Wired, it shows the first of several messages whose condition holds."); }
                else {
                    let top = (b.view.top as usize).min(l.list.len().saturating_sub(1));
                    for (k, m) in l.list.iter().enumerate().skip(top).take(2) {
                        let i = k as u8;
                        b.spot(c, lx, ly, Spot::MsgIcon(i)); b.text(lx + 50, ly + 7, 296, Text::Msg(i), &m.text, "Text (Enter: new line)"); b.button(lx + 350, ly + 7, 54, "+ Icon", Do::Spot(Spot::Into(Some(i)))); ly += 48;
                        b.label(lx, ly + 12, SOFT, "Shown if"); b.cond(c, lx + 60, ly, At::Msg(i));
                        if k > 0 { b.button(lx + 250, ly + 7, 70, "Up", Do::MsgUp(i)); } b.button(lx + 330, ly + 7, 74, "Remove", Do::DropMsg(i)); ly += 50;
                        b.rule(lx, ly, 404); ly += 8;
                    }
                    let n = l.list.len();
                    if n < MESSAGES { b.button(lx, y + 444, 130, "Add a message", Do::AddMsg); }
                    b.label(lx + 142, y + 449, SOFT, if n > 2 { format!("{} to {} of {n}.  Scroll for the others", top + 1, (top + 2).min(n)) } else { format!("{n} message{}: the first that fits is shown", if n == 1 { "" } else { "s" }) });
                }
            }
            _ => {}
        }
        b.finish();
    }

    /// What comes in and goes out, and the note, which every combinator's window ends with.
    fn ends(&self, g: &Game, e: &Ent, c: &Circuit, x: i32, mut y: i32, w: i32, b: &mut Sheet) {
        let at = g.layout.web.at.get(&e.id).copied().unwrap_or([-1; 4]);
        for (t, o) in [("Input", 0usize), ("Output", 2)] {
            if o == 2 && !two_sided(&g.p, e.p) { break; }
            let xx = x + if o == 2 { w / 2 + 4 } else { 0 };
            let name: Vec<String> = [(o, "red"), (o + 1, "green")].iter().filter(|n| at[n.0] >= 0).map(|n| format!("{} {}", n.1, at[n.0] + 1)).collect();
            b.label(xx, y, SOFT, format!("{t}: {}", if name.is_empty() { "no wire".into() } else { format!("network {}", name.join(", ")) }));
            if o == 0 { let (r, n) = g.on_wires(e.id, 0); b.strip(g, xx, y + 20, w / 2 - 4, 1, r, hue_color(RED)); b.strip(g, xx, y + 62, w / 2 - 4, 1, n, hue_color(GREEN)); }
            else { let none = Signals::default(); b.strip(g, xx, y + 20, w / 2 - 4, 2, g.s.circuits.sent.get(&e.id).unwrap_or(&none), ACCENT); }
        }
        y += 108;
        b.text(x, y, w, Text::Note, &c.note, "Note, shown when the pointer is on it");
    }
    fn combinator_top(&self, g: &Game, e: &Ent, w: i32, h: i32, v: &mut Vec<Elem>) -> (i32, i32) {
        let (x, y) = self.place(w, h);
        panel(v, R::new(x, y, w, h), &g.p.ents[e.p as usize].name);
        v.push(close(x + w - 4, y));
        v.push(Elem::Portrait { r: R::new(x + 14, y + 44, 72, 72), id: e.id });
        v.push(Elem::Label { x: x + 100, y: y + 46, size: 13, bold: true, text: g.status_text(e), c: TEXT });
        (x + 14, y + 44)
    }
    fn arithmetic(&self, g: &Game, e: &Ent, c: &Circuit, v: &mut Vec<Elem>) {
        let Part::Arith(a) = &c.part else { return };
        let (x, y) = self.combinator_top(g, e, 520, 420, v);
        let mut b = self.sheet(v);
        b.head(x, y + 88, "Operation");
        b.spot(c, x, y + 112, Spot::A); b.leads(x + 44, y + 112, Spot::A, a.a_from);
        b.menu(x + 78, y + 119, 70, Menu::Sum, Sum::ALL.iter().map(|s| s.sign().to_string()).collect(), Sum::ALL.iter().position(|s| *s == a.sum).unwrap());
        b.spot(c, x + 160, y + 112, Spot::B); b.leads(x + 204, y + 112, Spot::B, a.b_from);
        b.head(x + 300, y + 88, "Output"); b.spot(c, x + 300, y + 112, Spot::Out);
        b.label(x, y + 164, SOFT, "Left: what is read, and from which wires.  Right-click empties a slot.");
        b.rule(x, y + 190, 492);
        self.ends(g, e, c, x, y + 198, 492, &mut b);
        b.finish();
    }
    fn decider(&self, g: &Game, e: &Ent, c: &Circuit, v: &mut Vec<Elem>) {
        let Part::Decide(d) = &c.part else { return };
        let (x, y) = self.combinator_top(g, e, 868, 560, v);
        let mut b = self.sheet(v);
        let top = b.view.top as usize;
        b.head(x + 100, y + 30, "Conditions"); b.head(x + 440, y + 30, "Outputs");
        let mut ly = y + 80;
        // Five conditions and six outputs fit; the wheel brings up the others.
        let from = top.min(d.when.len().saturating_sub(5));
        for (k, w) in d.when.iter().enumerate().skip(from).take(5) {
            let i = k as u8;
            if k > 0 { b.tab(x, ly + 7, 44, if w.or { "OR" } else { "AND" }, Do::Join(i), w.or); }
            b.spot(c, x + 52, ly, Spot::Left(At::Clause(i))); b.leads(x + 96, ly, Spot::Left(At::Clause(i)), w.left_from);
            b.menu(x + 124, ly + 7, 52, Menu::Cmp(At::Clause(i)), Cmp::ALL.iter().map(|c| c.sign().to_string()).collect(), Cmp::ALL.iter().position(|q| *q == w.cond.cmp).unwrap());
            b.spot(c, x + 184, ly, Spot::Right(At::Clause(i))); if matches!(w.cond.right, Value::Sig(_)) { b.leads(x + 228, ly, Spot::Right(At::Clause(i)), w.right_from); }
            if d.when.len() > 1 { b.button(x + 262, ly + 7, 26, "x", Do::DropClause(i)); }
            // Is this one met now? With Each it depends on the signal.
            if w.cond.left != Some(EACH) { let (r, n) = g.on_wires(e.id, 0); let s = |f: Wires| match (f.red, f.green) { (true, true) => r.plus(n), (true, _) => r.clone(), (_, true) => n.clone(), _ => Signals::default() }; b.v.push(Elem::Box { r: R::new(x + 296, ly + 15, 10, 10), c: if w.cond.test_on(&s(w.left_from), &s(w.right_from), None) { GOOD } else { rgb(0x59636c) } }); }
            ly += 46;
        }
        if d.when.len() > 5 { b.label(x + 220, ly + 10, SOFT, format!("{} to {} of {}: scroll", from + 1, from + 5, d.when.len())); }
        b.button(x, ly + 4, 100, "+ AND", Do::AddClause(false)); b.button(x + 106, ly + 4, 100, "+ OR", Do::AddClause(true));
        let ox = x + 440;
        let mut ly = y + 52;
        let lines: Vec<(bool, usize, &Send)> = d.then.iter().enumerate().map(|(k, s)| (false, k, s)).chain(d.other.iter().enumerate().map(|(k, s)| (true, k, s))).collect();
        let from = top.min(lines.len().saturating_sub(5));
        let mut last = None;
        for (o, k, s) in lines.iter().skip(from).take(5).copied() {
            let i = k as u8;
            if last != Some(o) { b.label(ox, ly, if o { rgb(0xffb04a) } else { GOOD }, if o { "Otherwise" } else { "When met" }); ly += 20; last = Some(o); }
            b.spot(c, ox, ly, Spot::Send(o, i));
            b.tab(ox + 50, ly - 1, 104, "Input value", Do::Count(o, i), s.count); b.leads(ox + 160, ly, Spot::Send(o, i), s.from);
            b.tab(ox + 188, ly - 1, 84, "Constant", Do::Count(o, i), !s.count); if !s.count { b.text(ox + 276, ly - 1, 84, Text::Send(o, i), &s.value.to_string(), "1"); }
            b.button(ox + 372, ly - 1, 26, "x", Do::DropSend(o, i));
            ly += 46;
        }
        b.button(ox, ly + 4, 120, "+ Output", Do::AddSend(false)); b.button(ox + 126, ly + 4, 150, "+ Output otherwise", Do::AddSend(true));
        if lines.len() > 5 { b.label(ox + 284, ly + 10, SOFT, format!("{} to {} of {}", from + 1, from + 5, lines.len())); }
        b.rule(x, y + 366, 840);
        self.ends(g, e, c, x, y + 372, 840, &mut b);
        b.finish();
    }
    fn selector(&self, g: &Game, e: &Ent, c: &Circuit, v: &mut Vec<Elem>) {
        let Part::Selector(s) = &c.part else { return };
        let (x, y) = self.combinator_top(g, e, 520, 460, v);
        let mut b = self.sheet(v);
        for (i, (m, t)) in Select::ALL.iter().enumerate() { b.tab(x + (i as i32 % 3) * 164, y + 86 + i as i32 / 3 * 30, 162, t, Do::Way(i as u8), s.mode == *m); }
        let ly = y + 158;
        match s.mode {
            Select::Input => {
                b.label(x, ly + 5, SOFT, "Sort the inputs"); b.tab(x + 104, ly, 120, "Descending", Do::Rising, !s.rising); b.tab(x + 226, ly, 120, "Ascending", Do::Rising, s.rising);
                b.label(x, ly + 48, SOFT, "Pass those whose place is"); b.menu(x + 170, ly + 43, 52, Menu::Index, Cmp::ALL.iter().map(|c| c.sign().to_string()).collect(), Cmp::ALL.iter().position(|q| *q == s.cmp).unwrap()); b.spot(c, x + 230, ly + 36, Spot::Index); b.label(x + 280, ly + 48, SOFT, "(the first is 0)");
            }
            Select::Count => { b.label(x, ly + 12, SOFT, "Number of different signals, sent as"); b.spot(c, x + 230, ly, Spot::Count); }
            Select::Random => { b.label(x, ly + 5, SOFT, "One of the inputs, chosen anew every"); b.text(x + 240, ly, 70, Text::Every, &s.every.to_string(), "1"); b.label(x + 318, ly + 5, SOFT, "ticks (60 a second)"); }
            Select::Stack => b.label(x, ly + 5, SOFT, "How many of each item in the input fit in one slot"),
            Select::Time => for (k, t) in ["Ticks since the start", "Ticks of this day", "Ticks in a day"].iter().enumerate() { let xx = x + k as i32 * 164; b.label(xx, ly - 2, SOFT, *t); b.spot(c, xx, ly + 18, Spot::Time(k as u8)); },
        }
        b.rule(x, y + 240, 492);
        self.ends(g, e, c, x, y + 248, 492, &mut b);
        b.finish();
    }
    fn constant(&self, g: &Game, e: &Ent, c: &Circuit, v: &mut Vec<Elem>) {
        let Part::Constant { on, groups } = &c.part else { return };
        let (x, y) = self.combinator_top(g, e, 446, 560, v);
        let mut b = self.sheet(v);
        b.label(x + 86, y + 28, SOFT, "Output"); b.tab(x + 140, y + 22, 60, "Off", Do::Power, !on); b.tab(x + 202, y + 22, 60, "On", Do::Power, *on);
        let at = g.layout.web.at.get(&e.id).copied().unwrap_or([-1; 4]);
        let name: Vec<String> = [(0, "red"), (1, "green")].iter().filter(|n| at[n.0] >= 0).map(|n| format!("{} network {}", n.1, at[n.0] + 1)).collect();
        b.label(x + 86, y + 54, if name.is_empty() { BAD } else { GOOD }, if name.is_empty() { "Not connected".into() } else { format!("Connected to {}", name.join(" and ")) });
        let mut ly = y + 88;
        let top = (b.view.top as usize).min(groups.len() - 1.min(groups.len()));
        for (k, s) in groups.iter().enumerate().skip(top) {
            // A free slot is always left to fill.
            let rows = ((s.rows.len() as i32 + 10) / 10).clamp(1, 8);
            if ly + 30 + rows * (S + 1) > y + 430 && k > top { break; }
            b.check(x, ly, 24, "", Do::GroupOn(k as u8), s.on); b.text(x + 30, ly - 1, 212, Text::Group(k as u8), &s.name, "Name of this group"); b.label(x + 249, ly + 4, SOFT, "×"); b.text(x + 262, ly - 1, 66, Text::Times(k as u8), &crate::personal::times_text(s.times), "1");
            if groups.len() > 1 { b.button(x + 336, ly - 1, 74, "Remove", Do::DropGroup(k as u8)); }
            ly += 30;
            for i in 0..rows * 10 { b.spot(c, x + i % 10 * (S + 1), ly + i / 10 * (S + 1), Spot::Const(k as u8, i as u8)); }
            ly += rows * (S + 1) + 10;
        }
        b.button(x, y + 442, 140, "Add a group", Do::AddGroup);
        if groups.len() > 1 { b.label(x + 152, y + 447, SOFT, format!("{} groups.  Scroll to move through them", groups.len())); }
        b.text(x, y + 476, 410, Text::Note, &c.note, "Note, shown when the pointer is on it");
        b.finish();
    }

    /// The window in which a signal is chosen, or a number set.
    pub fn signals(&self, g: &Game, v: &mut Vec<Elem>) {
        let (Some(want), Open::Entity(id)) = (self.more.circuit.want, self.open) else { return };
        let Some(e) = g.s.world.get(id) else { return };
        let c = g.circuit(e);
        let p = &g.p;
        let fixed = matches!(want, Spot::Const(..));
        let nums = want.number() || fixed;
        let h = 474 + if nums { 46 } else { 0 };
        let (x, y) = ((self.w - 446) / 2, (self.h - 100 - h).max(8) / 2);
        v.push(Elem::Area { r: R::new(0, 0, self.w, self.h), act: Act::Panel });
        v.push(Elem::Panel { r: R::new(x, y, 446, h), title: if nums { "Select a signal or set a number" } else { "Select a signal" }.into() });
        v.push(close(x + 442, y));
        let words = self.search.to_lowercase();
        let mut b = self.sheet(v);
        let tabs = TABS.len();
        let on = if b.view.signals { tabs } else { self.tab };
        let land = b.view.land;
        for k in 0..=tabs + 1 { let w = if k < 3 { 67 } else { 55 }; b.tab(x + 11 + k as i32 * 56 + (k as i32).min(3) * 12, y + 40, w, if k == tabs { "Signals" } else if k > tabs { "World" } else { ["Logistics", "Machines", "Products", "Combat", "Fluids"][k] }, Do::Tab(k as u8), words.is_empty() && k == on + (on == tabs && land) as usize); }
        b.v.push(Elem::Field { r: R::new(x + 11, y + 72, 200, 24), text: self.search.clone(), hint: "Search (Ctrl+F)", field: Field::Search, on: self.field == Some(Field::Search), all: self.all });
        let now = if fixed { b.view.chosen } else { match c.value(want) { Some(Value::Sig(s)) => Some(s), _ => None } };
        if let Some(s) = now { b.label(x + 224, y + 76, SOFT, format!("Now: {}", s.name(p))); }
        let logic = c.logic(want);
        // There are many signals: their page has smaller slots.
        let (size, across) = if on == tabs && !land && words.is_empty() { (27, 15) } else { (S, 10) };
        let slot = |b: &mut Sheet, s: Sig, xx: i32, yy: i32| b.v.push(Elem::Circuit(Bit::Sign { r: R::new(xx, yy, size, size), sig: Some(s), n: None, act: Act::Circuit(Do::Sig(s)), mark: now == Some(s) }));
        let (mut col, mut yy, mut last) = (0, y + 104, None);
        let mut list: Vec<(u32, Sig)> = vec![];
        let hit = |s: Sig| words.is_empty() || s.name(p).to_lowercase().contains(&words);
        if on == tabs || !words.is_empty() { for k in 0..VIRTUAL.len() { let s = Sig::Virt(k as u8); if VIRTUAL[k].0.ends_with("-parameter") || s.logic() && !logic.contains(&s) || words.is_empty() && of_land(k as u8) != land { continue; } if hit(s) { list.push((if s.logic() { 0 } else if k < 13 { 1 } else if k < 39 { 2 } else if k < 48 { 3 } else { 4 }, s)); } } }
        if on < tabs || !words.is_empty() { let mut m: Vec<(u32, u16, Sig)> = (0..p.raw_items).filter(|i| if words.is_empty() { p.items[*i].tab == TABS[on].0 } else { true }).map(|i| (shelf(p, i as Id), p.order[i], Sig::Item(i as Id))).filter(|x| hit(x.2)).collect(); m.sort_by_key(|x| (x.0, x.1)); list.splice(0..0, m.into_iter().map(|x| (x.0 + 10, x.2))); }
        for (row, s) in list {
            if col == across || (words.is_empty() && last.is_some() && last != Some(row)) { col = 0; yy += size + 1; }
            if yy + size > y + 470 { break; }
            slot(&mut b, s, x + 14 + col * (size + 1), yy); col += 1; last = Some(row);
        }
        if last.is_none() { b.label(x + 14, yy + 4, SOFT, "Nothing by that name"); }
        if nums {
            let yy = y + h - 38;
            b.label(x + 14, yy + 5, SOFT, if fixed { "Value" } else { "Or a number" });
            b.text(x + 100, yy, 170, Text::Num, &b.view.num.clone(), "0");
            b.button(x + 340, yy, 92, "Set", Do::Set);
        }
        b.finish();
    }

    // ---- what clicks and keys do ----

    /// Change the circuit settings of the open building.
    fn reset(&mut self, g: &mut Game, f: impl FnOnce(&mut Circuit)) {
        let Open::Entity(id) = self.open else { return };
        let Some(e) = g.s.world.get(id) else { return };
        let mut c = g.circuit(e);
        let was = c.part.clone();
        f(&mut c);
        // Groups of one name hold the same wherever they are.
        let shared: Vec<Group> = match (&was, &c.part) { (Part::Constant { groups: a, .. }, Part::Constant { groups: b, .. }) if a.len() == b.len() => b.iter().zip(a).filter(|(b, a)| !b.name.is_empty() && b.rows != a.rows).map(|x| x.0.clone()).collect(), _ => vec![] };
        g.adjust(id, |s| s.circuit = Some(Box::new(c)));
        g.circuits_changed(id);
        for s in shared { g.share_group(&s); }
    }
    /// The name of a group was typed: one that is in use brings what it holds along.
    pub fn name_group(&mut self, g: &mut Game, k: u8) {
        let name = self.more.circuit.text.trim().to_string();
        let known = g.group_rows(&name);
        self.reset(g, |c| if let Part::Constant { groups, .. } = &mut c.part { if let Some(s) = groups.get_mut(k as usize) { if s.name != name { s.name = name; if let Some(r) = known { s.rows = r; } } } });
    }
    pub fn circuit_press(&mut self, g: &mut Game, d: Do, right: bool) {
        let Open::Entity(id) = self.open else { return };
        let Some(e) = g.s.world.get(id) else { return };
        let (p, ep) = (g.p.clone(), e.p);
        let menu = self.more.circuit.menu.take();
        match d {
            Do::Page(k) => { let own = own_window(p.ents[ep as usize].kind); let v = &mut self.more.circuit; v.page = if v.page > 0 && !own { 0 } else { k }; }
            Do::Open(m) => if menu != Some(m) { self.more.circuit.menu = Some(m); },
            Do::Choose(m, k) => self.reset(g, |c| { let k = k as usize; match (m, &mut c.part) {
                (Menu::Cmp(a), _) => if let Some(x) = c.at_mut(a) { x.cmp = Cmp::ALL[k]; }, (Menu::Sum, Part::Arith(a)) => a.sum = Sum::ALL[k], (Menu::Index, Part::Selector(s)) => s.cmp = Cmp::ALL[k],
                (Menu::Way, Part::Lamp(l)) => l.way = [Colors::Mapping, Colors::Parts, Colors::Packed][k % 3], (Menu::Instrument, Part::Speaker(s)) => { s.instrument = k as u8; s.note = 0; } (Menu::Note, Part::Speaker(s)) => s.note = k as u8, _ => {} } }),
            Do::Spot(s) => {
                if right { self.reset(g, |c| c.put(s, None)); return; }
                // Something in the hand is meant to go in.
                if let (Some(i), false) = (g.s.player.hand.get(), matches!(s, Spot::Into(_))) { if self.twice(g, s, Sig::Item(i)) { return; } self.reset(g, |c| c.put(s, Some(Value::Sig(Sig::Item(i))))); return; }
                let c = g.circuit(e);
                let (now, n) = match c.value(s) { Some(Value::Sig(k)) => (Some(k), None), Some(Value::Num(n)) => (None, Some(n)), None => (None, None) };
                let n = if let (Spot::Const(a, k), Part::Constant { groups, .. }) = (s, &c.part) { Some(groups.get(a as usize).and_then(|x| x.rows.get(k as usize).copied().flatten()).map_or(1, |x| x.1)) } else { n };
                let v = &mut self.more.circuit;
                v.want = Some(s); v.chosen = now; v.num = n.map_or(String::new(), |n| n.to_string());
                match now { Some(Sig::Virt(k)) => { v.signals = true; v.land = of_land(k); } Some(Sig::Item(i)) => { v.signals = false; self.tab = TABS.iter().position(|t| t.0 == p.items[i as usize].tab).unwrap_or(0); } None => {} }
                self.search.clear();
                if s.number() || (matches!(s, Spot::Const(..)) && now.is_some()) { self.field = Some(Field::Circuit(Text::Num)); self.all = !self.more.circuit.num.is_empty(); } else { self.field = None; }
            }
            Do::Sig(k) => { let Some(s) = self.more.circuit.want else { return };
                if let Spot::Into(m) = s {
                    let t = crate::train_ui::token(&p, k);
                    self.reset(g, |c| if let Part::Panel(l) = &mut c.part { let to = match m { None => &mut l.text, Some(k) => match l.list.get_mut(k as usize) { Some(m) => &mut m.text, None => return } }; if to.len() + t.len() <= LETTERS { *to += &t; } });
                    self.circuit_close(); return;
                }
                if self.twice(g, s, k) { return; }
                if matches!(s, Spot::Const(..)) { self.more.circuit.chosen = Some(k); self.field = Some(Field::Circuit(Text::Num)); self.all = true; if right { self.circuit_press(g, Do::Set, false); } return; }
                self.reset(g, |c| c.put(s, Some(Value::Sig(k)))); self.circuit_close(); }
            Do::Tab(k) => { self.search.clear(); if self.field == Some(Field::Search) { self.field = None; } let n = TABS.len(); self.more.circuit.signals = k as usize >= n; self.more.circuit.land = k as usize > n; if (k as usize) < n { self.tab = k as usize; } }
            Do::Set => {
                let (Some(s), n, k) = (self.more.circuit.want, number(&self.more.circuit.num), self.more.circuit.chosen) else { return };
                if let Spot::Const(a, i) = s { let Some(k) = k else { g.say("Choose a signal first"); return }; if self.twice(g, s, k) { return; } self.reset(g, |c| { c.put(s, Some(Value::Sig(k))); if let Part::Constant { groups, .. } = &mut c.part { if let Some(Some(r)) = groups.get_mut(a as usize).and_then(|x| x.rows.get_mut(i as usize)) { r.1 = n; } } }); }
                else { self.reset(g, |c| c.put(s, Some(Value::Num(n)))); }
                self.circuit_close();
            }
            Do::Tech => { let t = g.s.research.current; if t.is_none() { g.say("Choose a technology to research first, then press this"); return; } self.reset(g, |c| c.tech = t.map(|t| t as u16)); }
            Do::AddMsg | Do::AddGroup | Do::AddClause(_) | Do::AddSend(_) => {
                self.reset(g, |c| match (d, &mut c.part) {
                    (Do::AddMsg, Part::Panel(l)) => if l.list.len() < MESSAGES { l.list.push(Message::default()); }, (Do::AddGroup, Part::Constant { groups, .. }) => if groups.len() < 100 { groups.push(Group::default()); },
                    (Do::AddClause(or), Part::Decide(x)) => if x.when.len() < 250 { x.when.push(Clause { or, ..Default::default() }); }, (Do::AddSend(o), Part::Decide(x)) => { let l = if o { &mut x.other } else { &mut x.then }; if l.len() < 250 { l.push(crate::circuits::Send::default()); } } _ => {} });
                // Bring the new one into view.
                if let Some(e) = g.s.world.get(id) { self.more.circuit.top = match &g.circuit(e).part { Part::Panel(l) => l.list.len().saturating_sub(2), Part::Constant { groups, .. } => if groups.len() > 3 { groups.len() - 3 } else { 0 }, Part::Decide(x) => if matches!(d, Do::AddSend(_)) { (x.then.len() + x.other.len()).saturating_sub(5) } else { x.when.len().saturating_sub(5) }, _ => 0 }.min(250) as u8; }
            }
            _ => { let mouse = self.mouse.0; let r = rows(&p, ep); self.reset(g, |c| match d {
                Do::Enable => c.enable = !c.enable, Do::Robots => c.robots = !c.robots,
                Do::Op(o) => { let on = !c.has(o); let s = r.iter().find(|x| x.op == o).and_then(|x| x.sig).map(Sig::virt); c.set(o, on, s); }
                Do::Mode(k) => c.mode = k,
                Do::Wire(s, h) => if let Some(w) = c.wires(s) { if h == RED { w.red ^= true; } else { w.green ^= true; } },
                d => match (d, &mut c.part) {
                    (Do::DropClause(k), Part::Decide(x)) => if x.when.len() > 1 && (k as usize) < x.when.len() { x.when.remove(k as usize); x.when[0].or = false; },
                    (Do::Join(k), Part::Decide(x)) => if let Some(x) = x.when.get_mut(k as usize) { x.or ^= true; },
                    (Do::DropSend(o, k), Part::Decide(x)) => { let l = if o { &mut x.other } else { &mut x.then }; if (k as usize) < l.len() { l.remove(k as usize); } }
                    (Do::Count(o, k), Part::Decide(x)) => if let Some(x) = if o { &mut x.other } else { &mut x.then }.get_mut(k as usize) { x.count ^= true; },
                    (Do::Power, Part::Constant { on, .. } | Part::Switch { on }) => *on ^= true,
                    (Do::GroupOn(k), Part::Constant { groups, .. }) => if let Some(x) = groups.get_mut(k as usize) { x.on ^= true; }, (Do::DropGroup(k), Part::Constant { groups, .. }) => if groups.len() > 1 && (k as usize) < groups.len() { groups.remove(k as usize); },
                    (Do::Way(k), Part::Selector(s)) => s.mode = Select::ALL[k as usize % 5].0, (Do::Rising, Part::Selector(s)) => s.rising ^= true,
                    (Do::Always, Part::Lamp(l)) => l.always ^= true, (Do::Colors, Part::Lamp(l)) => l.colors ^= true, (Do::Always, Part::Panel(l)) => l.always ^= true, (Do::OnMap, Part::Panel(l)) => l.on_map ^= true,
                    (Do::Poly, Part::Speaker(k)) => k.polyphony ^= true, (Do::Pitch, Part::Speaker(k)) => k.pitch ^= true, (Do::Stop, Part::Speaker(k)) => k.stop ^= true, (Do::Alert, Part::Speaker(k)) => k.alert ^= true, (Do::OnMap, Part::Speaker(k)) => k.on_map ^= true, (Do::Scope(n), Part::Speaker(k)) => k.scope = n,
                    (Do::Slide(k, x, w), Part::Lamp(l)) => l.color[k as usize % 3] = ((mouse - x as i32) * 255 / (w as i32 - 1)).clamp(0, 255) as u8, (Do::Slide(_, x, w), Part::Speaker(k)) => k.volume = ((mouse - x as i32) * 100 / (w as i32 - 1)).clamp(0, 100),
                    (Do::DropMsg(k), Part::Panel(l)) => if (k as usize) < l.list.len() { l.list.remove(k as usize); }, (Do::MsgUp(k), Part::Panel(l)) => if k > 0 && (k as usize) < l.list.len() { l.list.swap(k as usize, k as usize - 1); },
                    _ => {}
                },
            }); }
        }
    }
    /// A group of constants holds each signal once: say so if this one is already there.
    fn twice(&self, g: &mut Game, s: Spot, k: Sig) -> bool {
        let (Spot::Const(a, i), Open::Entity(id)) = (s, self.open) else { return false };
        let Some(e) = g.s.world.get(id) else { return false };
        let there = matches!(&g.circuit(e).part, Part::Constant { groups, .. } if groups.get(a as usize).map_or(false, |x| x.rows.iter().enumerate().any(|(j, r)| j != i as usize && r.map_or(false, |r| r.0 == k))));
        if there { let n = k.name(&g.p); g.say(format!("{n} is already in this group")); }
        there
    }
    /// Shut the window in which a signal is chosen.
    pub fn circuit_close(&mut self) { self.more.circuit.want = None; self.more.circuit.menu = None; self.search.clear(); self.field = None; self.all = false; }
    /// Begin typing in one of the text boxes.
    pub fn circuit_focus(&mut self, g: &Game, t: Text) {
        let Open::Entity(id) = self.open else { return };
        let Some(e) = g.s.world.get(id) else { return };
        let c = g.circuit(e);
        self.more.circuit.menu = None;
        self.field = Some(Field::Circuit(t));
        if t == Text::Num { self.all = !self.more.circuit.num.is_empty(); return; }
        self.more.circuit.text = match (t, &c.part) {
            (Text::Note, _) => c.note.clone(), (Text::Group(k), Part::Constant { groups, .. }) => groups.get(k as usize).map_or(String::new(), |g| g.name.clone()),
            (Text::Alert, Part::Speaker(s)) => s.text.clone(), (Text::Panel, Part::Panel(l)) => l.text.clone(), (Text::Msg(k), Part::Panel(l)) => l.list.get(k as usize).map_or(String::new(), |m| m.text.clone()),
            (Text::Send(o, k), Part::Decide(d)) => if o { &d.other } else { &d.then }.get(k as usize).map_or(String::new(), |s| s.value.to_string()),
            (Text::Every, Part::Selector(s)) => s.every.to_string(), (Text::Level(k), Part::Lamp(l)) => l.color[k as usize].to_string(), (Text::Volume, Part::Speaker(s)) => s.volume.to_string(), (Text::Times(k), Part::Constant { groups, .. }) => groups.get(k as usize).map_or(String::new(), |g| crate::personal::times_text(g.times)), _ => String::new(),
        };
        self.all = t.number() && !self.more.circuit.text.is_empty();
    }
    /// What has been typed so far takes effect at once.
    pub fn circuit_typed(&mut self, g: &mut Game) {
        let Some(Field::Circuit(t)) = self.field else { return };
        if matches!(t, Text::Num | Text::Group(_)) { return; }
        let s = self.more.circuit.text.clone();
        let n = number(&s);
        self.reset(g, |c| match (t, &mut c.part) {
            (Text::Note, _) => c.note = s,
            (Text::Alert, Part::Speaker(k)) => k.text = s, (Text::Panel, Part::Panel(l)) => l.text = s, (Text::Msg(k), Part::Panel(l)) => if let Some(m) = l.list.get_mut(k as usize) { m.text = s; },
            (Text::Send(o, k), Part::Decide(d)) => if let Some(x) = if o { &mut d.other } else { &mut d.then }.get_mut(k as usize) { x.value = n; },
            (Text::Every, Part::Selector(x)) => x.every = n.max(1), (Text::Level(k), Part::Lamp(l)) => l.color[k as usize] = n.clamp(0, 255) as u8, (Text::Volume, Part::Speaker(k)) => k.volume = n.clamp(0, 100),
            (Text::Times(k), Part::Constant { groups, .. }) => if let Some(x) = groups.get_mut(k as usize) { x.times = sum(&s, 1000).map_or(1000, |n| n.clamp(-1_000_000_000, 1_000_000_000) as i32); }, _ => {}
        });
    }
    pub fn circuit_scroll(&mut self, g: &Game, by: i32) -> bool {
        let Open::Entity(id) = self.open else { return false };
        let Some(e) = g.s.world.get(id) else { return false };
        let most = match &g.circuit(e).part { Part::Panel(l) => l.list.len().saturating_sub(2), Part::Constant { groups, .. } => groups.len().saturating_sub(1), Part::Decide(x) => x.when.len().max(x.then.len() + x.other.len()).saturating_sub(5), _ => return false } as i32;
        self.more.circuit.menu = None;
        self.more.circuit.top = (self.more.circuit.top as i32 + by).clamp(0, most.min(250)) as u8;
        true
    }
    /// The button or key for a wire: takes it in hand, or puts it away.
    pub fn take_wire(&mut self, g: &mut Game, hue: Hue) {
        g.s.circuits.anchor = None;
        if hue != Hue::Copper && !g.has_circuits() { g.say("Red and green wires come with the technology Circuit network"); return; }
        if g.s.player.tool == Tool::Wire(hue) { g.s.player.tool = Tool::None; return; }
        self.show(Open::None);
        g.put_hand_away(); self.select = None;
        if g.s.player.hand.n == 0 { g.s.player.tool = Tool::Wire(hue); }
    }
}
impl Game { /// Are red and green wires known yet?
    pub fn has_circuits(&self) -> bool { self.p.techs.iter().position(|t| t.id == "circuit-network").map_or(true, |t| self.s.research.done[t]) } }
/// A number as typed, or a sum such as 60*5: with + - * / ^ and brackets. The letters k, M and G stand for thousands, millions and billions.
pub fn number(s: &str) -> i32 { sum(s, 1).unwrap_or(0).clamp(i32::MIN as i64, i32::MAX as i64) as i32 }
/// What a sum comes to, times `scale`, cut off to a whole number. None if there is nothing to work out. A sign left hanging at the end is passed over.
pub fn sum(s: &str, scale: i64) -> Option<i64> {
    // Fractions are kept as such, so that nothing depends on how a machine rounds.
    type F = (i128, i128);
    fn tidy(a: Option<i128>, b: Option<i128>) -> Option<F> {
        let (a, b) = (a?, b?); if b == 0 { return None; }
        let (mut x, mut y) = (a.unsigned_abs(), b.unsigned_abs()); while y > 0 { (x, y) = (y, x % y); }
        let g = x.max(1) as i128 * b.signum(); Some((a / g, b / g))
    }
    fn suffix(c: &[char], i: &mut usize) -> i128 { let k = match c.get(*i) { Some('k' | 'K') => 1000, Some('m' | 'M') => 1_000_000, Some('g' | 'G') => 1_000_000_000, _ => return 1 }; *i += 1; k }
    fn atom(c: &[char], i: &mut usize, deep: usize) -> Option<F> {
        if deep > 20 { return None; }
        match c.get(*i)? {
            '-' => { *i += 1; let a = power(c, i, deep + 1)?; Some((-a.0, a.1)) } '+' => { *i += 1; power(c, i, deep + 1) }
            '(' => { *i += 1; let a = all(c, i, deep + 1)?; if c.get(*i) == Some(&')') { *i += 1; } let k = suffix(c, i); tidy(a.0.checked_mul(k), Some(a.1)) }
            _ => {
                let from = *i; let (mut n, mut d, mut dot) = (0i128, 1i128, false);
                while let Some(ch) = c.get(*i) { if *ch == '.' && !dot { dot = true; } else if let Some(k) = ch.to_digit(10) { if n > 1 << 90 { return None; } n = n * 10 + k as i128; if dot { d *= 10; } } else { break; } *i += 1; }
                if *i == from { return None; }
                let k = suffix(c, i);
                tidy(n.checked_mul(k), Some(d))
            }
        }
    }
    fn power(c: &[char], i: &mut usize, deep: usize) -> Option<F> {
        let a = atom(c, i, deep)?;
        if c.get(*i) != Some(&'^') { return Some(a); }
        let at = *i; *i += 1;
        let Some(b) = power(c, i, deep + 1) else { *i = at + 1; return Some(a) };
        if b.1 != 1 || b.0.abs() > 64 { return None; }
        let n = b.0.unsigned_abs() as u32; let (x, y) = (a.0.checked_pow(n), a.1.checked_pow(n));
        if b.0 < 0 { tidy(y, x) } else { tidy(x, y) }
    }
    fn terms(c: &[char], i: &mut usize, deep: usize) -> Option<F> {
        let mut a = power(c, i, deep)?;
        while let Some(o @ ('*' | '/')) = c.get(*i) { *i += 1; let Some(b) = power(c, i, deep) else { break }; a = if *o == '*' { tidy(a.0.checked_mul(b.0), a.1.checked_mul(b.1))? } else { tidy(a.0.checked_mul(b.1), a.1.checked_mul(b.0))? }; }
        Some(a)
    }
    fn all(c: &[char], i: &mut usize, deep: usize) -> Option<F> {
        let mut a = terms(c, i, deep)?;
        while let Some(o @ ('+' | '-')) = c.get(*i) { *i += 1; let Some(b) = terms(c, i, deep) else { break }; let k = if *o == '+' { 1 } else { -1 }; a = tidy(a.0.checked_mul(b.1).and_then(|x| x.checked_add(k * b.0.checked_mul(a.1)?)), a.1.checked_mul(b.1))?; }
        Some(a)
    }
    let c: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    let a = all(&c, &mut 0, 0)?;
    Some((a.0.checked_mul(scale as i128)? / a.1).clamp(i64::MIN as i128, i64::MAX as i128) as i64)
}
