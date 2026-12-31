//! What the player can open and click. A `Scene` lists everything on the screen above the world;
//! the same list is drawn and used to work out what a click hit, so the two cannot disagree.
use crate::gfx::*;

use crate::plans::*;
use crate::sheets::*;
use crate::player::Link;
use crate::layout::mirrored;
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};

pub const ZOOMS: [i32; 8] = [6, 8, 12, 16, 24, 32, 48, 64];

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Open { None, Character, Entity(u32), Tech, Map, Stats, Help, Power(u32), Library, Draft, Planner(bool), Victory, Strings, Answers, /** The logistic networks, a tag on the map, and all about a thing. */ Nets, Tag(u32), Pedia(crate::pedia::Topic), Car(u32), /** The body lying at a spot. */ Body(i32, i32), /** A locomotive or wagon. */ Coach(u32), Trains, /** An equipment grid. */ Grid(crate::equipment::GridOf), /** The menu, the saved games (to save or to load), preferences, and the making of a new world. */ Menu, Files(bool), Settings, World, /** Other keys for the controls. */ Keys }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SlotRef { Slot(usize), Out(usize), Fuel, Mod(usize) }
/// What the item selection window is choosing for.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Pick { Quick(usize), From(usize), To(usize), Only(usize), Set(usize), Ask, /** The one thing a slot of the inventory is kept for, and the picture on a tag. */ Slot(usize), Tag, Trunk(usize), /** An enemy for a turret's list. */ Prey(usize), /** The machine a pair of modules is for. */ Host(usize) }
/// The text box being typed in.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Field { Search, Name, Amount, Most, Group(usize), /** The multiplier of a group. */ Times(usize), /** The name of a sheet of the library, a string, and the boxes of a blueprint that asks. */ Title(usize), /** The description of a sheet. */ About, Text, ParamName(usize), ParamVar(usize), ParamRule(usize), Answer(usize), Rail(crate::train_ui::Box_), Circuit(crate::circuit_view::Text), /** The name of a save, and the number of a new map. */ File, Seed, /** The name of a roboport's requests. */ Berth, /** The settings of a map as text. */ Exchange }
/// Buttons that carry a drawing: the shortcut bar and the row under the small map.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Glyph { Import, Book, Logi, RedWire, GreenWire, CopperWire, Circuit, Robots, Legs, Port, Spider, Zap, Alerts, Artillery, Undo, Redo, Copy, Cut, Paste, Info, Print, Decon, Upgrade, Library, Tech, Stats, Map, Help, Trash }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Strip(crate::strip::Strip), HelpPage(u8), Panel, Title, Close, Inv(usize), Ent(SlotRef), Recipe(usize), Pick(usize), ClearRecipe, Tech(usize), StartResearch(usize), Unqueue(usize), Quick(usize), Job(usize), OpenTech, MapArea, /** The small map. */ Small, TechArea,
    Bar(usize), SetBar(usize, usize), Do(Glyph), Tab(usize), Span(usize), Focus(Field), Choose(Id), Only(Id), AllLines, Take(usize), SaveDraft, DropDraft, UpgradeDraft, DraftIcon(usize), Rule(usize, bool), /** The machine a pair of modules is for, and how many at most go in each. */ Host(usize), Most(usize, i8), Filter(usize), Wild, Look(usize), Launch, Auto, Rack, Alarm, Armor, /** A stack in the open body, the robots that follow, and pollution on the map. */ Body(usize), Followers, Gun(usize), Ammo(usize), TechBar(bool), ListBar(usize),
    /// Settings of the open machine: a filter slot, filter meaning, preferred side, chest limit, and hand size.
    Sieve(usize), Aim(usize), AimOnly, Prey(crate::aims::Prey), Except(bool), Side(usize, i8), Limit, Hand(i8),
    /// Empty the pipes the open thing is part of.
    Flush,
    /// A chest's requests: a slot, more or fewer, and the two switches.
    Ask(usize, usize), AskMore(i32), Buffers, Rid,
    Own(crate::personal::Own), Lib(crate::library::Lib), Circuit(crate::circuit_view::Do), /** A sign that something is wrong, and the switch for its kind. */ Alert(crate::alerts::Alarm, usize), AlertOn(crate::alerts::Alarm),
    /// Anything in the windows of trains and stops.
    Rail(crate::train_ui::Rail),
    /// Something in the window of a vehicle or of an equipment grid.
    Car(crate::vehicle_view::Part),
    /// The shelves of a window with more on them than fits, and how many rows they can be scrolled.
    Shelf(i32),
    /// More or fewer idle robots for a roboport to keep: those that carry, or those that build.
    Berth(usize, i32),
    Pin(usize), Layer(usize), TagIcon, TagGone, Net(usize), NetShow, /** A line of what a search of the map found; the text of a tag is done. */ Find(usize), TagDone, Pedia(crate::pedia::Topic), PediaTree(usize), Menu(crate::menu::Menu),
}
pub enum Elem {
    Circuit(crate::circuit_view::Bit),
    Panel { r: R, title: String },
    Label { x: i32, y: i32, size: u8, bold: bool, text: String, c: C },
    Slot { r: R, item: Option<Id>, n: u32, act: Act, dim: bool, mark: bool },
    Bar { r: R, k: i32, c: C },
    Button { r: R, text: String, act: Act, on: bool },
    Tab { r: R, text: String, act: Act, on: bool },
    Glyph { r: R, g: Glyph, act: Act, on: bool, tip: &'static str },
    /// A blueprint as a slot shows it: up to four of its things on blue paper.
    Paper { r: R, icons: Vec<crate::circuits::Sig>, act: Act, name: String, mark: bool, what: u8 },
    /// A blueprint laid out in full, scaled to fit.
    Plan { r: R, print: Print },
    Field { r: R, text: String, hint: &'static str, field: Field, on: bool, all: bool },
    Graph { r: R, lines: Vec<(C, Vec<i64>)>, top: i64, unit: String },
    Icon { r: R, item: Id },
    /// A slot with a kind of enemy.
    Prey { r: R, prey: Option<crate::aims::Prey>, name: String, act: Act },
    /// The world being made, seen from above.
    Glimpse { r: R },
    /// Equipment lying in a grid, over all the cells it takes up.
    Piece { r: R, item: Id, act: Act, n: u32 },
    /// A live picture of a machine.
    Portrait { r: R, id: u32 },
    Box { r: R, c: C },
    /// Words with pictures of items and signals among them, cut off at the right side.
    Rich { r: R, size: u8, bold: bool, text: String, c: C },
    /// The map in a train's window.
    RailMap { r: R },
    TechCard { r: R, t: usize, sel: bool },
    Line { x0: i32, y0: i32, x1: i32, y1: i32, c: C },
    Area { r: R, act: Act },
    /// What follows shows, and can be clicked, only inside this rectangle.
    Clip(Option<R>),
}
impl Elem {
    pub fn target(&self) -> Option<(R, Act)> {
        match self {
            Elem::Circuit(b) => b.target(),
            Elem::Prey { r, act, .. } | Elem::Slot { r, act, .. } | Elem::Button { r, act, .. } | Elem::Area { r, act } | Elem::Tab { r, act, .. } | Elem::Glyph { r, act, .. } | Elem::Paper { r, act, .. } | Elem::Piece { r, act, .. } => Some((*r, *act)),
            Elem::TechCard { r, t, .. } => Some((*r, Act::Tech(*t))), Elem::Field { r, field, .. } => Some((*r, Act::Focus(*field))),
            Elem::Panel { r, .. } => Some((*r, Act::Panel)), _ => None,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct R { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
impl R { pub const fn new(x: i32, y: i32, w: i32, h: i32) -> R { R { x, y, w, h } } pub fn has(&self, p: (i32, i32)) -> bool { p.0 >= self.x && p.1 >= self.y && p.0 < self.x + self.w && p.1 < self.y + self.h } }

/// A drag that does the same thing to every building the pointer passes over.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Sweep { Give { half: bool, last: u32, /** What is being handed out, if that is how the drag began. */ item: Option<Id> }, Paste { last: u32 }, /** From afar: marks what the pointer passes over for removal. */ Mark { last: u32 }, /** Blueprints side by side, with this much force. */ Stamp { first: (i32, i32), last: (i32, i32), force: u8 }, /** Shift or Ctrl held over the slots of a window: every stack passed over goes to the other side. */ Slots { right: bool, last: (u8, usize) } }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mouse { Left, Right, Middle }

/// What came to the interface later.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct More {
    /// The shortcut bar as the player ordered it, by number in `strip::STRIP`; empty as usual. Its list, and the row held there.
    pub strip: Vec<(u8, bool)>, pub strip_open: bool, pub strip_grab: Option<usize>, /** The first save in sight, and the map of one as text. */ pub file_row: usize, pub bound: crate::binding::Bound, pub map_text: String, /** The filter of a slot that was copied. */ pub sieve: Option<Id>, /** The page of the list of controls. */ pub help: u8,
    /// The page of the character window: crafting, logistics, abilities.
    pub page: u8,
    /// The place in a turret's list that is being dragged.
    #[serde(skip)] pub aim: Option<usize>,
    /// The vehicle whose window shows its logistics instead of its trunk.
    pub car_page: Option<u32>,
    /// The group of requests the chosen request is in, and the group for which the list of names is open.
    pub section: usize, pub names: Option<usize>,
    pub rail: crate::train_ui::RailUi,
    pub circuit: crate::circuit_view::View,
    /// The book that is open in the library, the planner that is open, and the sheet that a second click throws away.
    /// The middle of the view while looking from afar, in world units.
    pub far: Option<(i32, i32)>, /** What a search of the map found, while its box is open. */ pub finding: Option<Vec<crate::finder::Found>>, /** The text of a description. */ pub about: String, /** A tag that was only just made. */ pub new_tag: Option<u32>, /** The map instead of the world itself. */ pub chart: bool, /** The switches for alerts are shown; the place the next click on an alert goes to. */ pub alerts: bool, pub next_alert: usize, pub keys: [bool; 4],
    /// Windows that were open before, and those gone back from; the tag being dragged and from where; the network shown; and how far the small map is zoomed in (-1: out).
    /** The card of a technology that was clicked last, and when. */ pub tapped: Option<(usize, u64)>, pub trail: Vec<Open>, pub ahead: Vec<Open>, pub dragged: Option<(u32, (i32, i32))>, pub net: Option<usize>, pub small: i32, /** The plan whose window is open. */ pub ghost: Option<u32>, /** Layers of the map switched away from how they start, a bit each. */ pub layers_off: u32, /** Rows the shelves of a window are scrolled down. */ pub shelf: i32,
    /// The menu: what the host allows, the names and playing times of the saved games, the name for the next one, and the world being made with its picture.
    pub host: crate::menu::Host, pub files: Vec<(String, u64)>, pub file: String, pub making: Option<crate::menu::Making>, pub glimpse: Option<crate::menu::Glimpse>, #[serde(skip)] pub order: Option<crate::menu::Order>,
    /// Preferences: quickbars on screen (0: the usual two), two more of them, and switches that are not as usual.
    pub rows: u8, pub bars: [usize; 2], pub options: u32,
    pub folder: Option<usize>, pub planner: Option<usize>, pub sure: Option<usize>,
    /// Left out of the blueprint being set up; its questions are shown instead of its parts.
    pub no_tiles: bool, pub no_mods: bool, pub no_cars: bool, pub params: bool,
    /// The string in the window for them, what was last copied from a text box, and the blueprint waiting for answers.
    pub text: String, pub clipboard: String, pub asking: Option<crate::library::Asking>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Ui {
    pub w: i32, pub h: i32, pub open: Open, pub mouse: (i32, i32), pub shift: bool, pub ctrl: bool, pub zoom: usize,
    /// Whether machines show what they make, and whether the Alt key is down and has been used as part of a combination.
    pub alt: bool, pub alt_down: bool, pub alt_used: bool,
    pub tech: usize, pub tech_pan: (i32, i32), pub map_zoom: i32, pub panning: Option<(i32, i32)>,
    pub pick: Option<Pick>, pub field: Option<Field>, pub search: String, pub tab: usize,
    /// Production window: which list, which span of time, and the lines picked out.
    pub stat_tab: usize, pub span: usize, pub only: Vec<Id>,
    /// How far windows have been dragged from the middle, and where the drag was last.
    pub off: (i32, i32), pub moving: Option<(i32, i32)>,
    /// The two quickbars on screen, top first, and which of them is being changed.
    pub bars: [usize; 2], pub bar_menu: Option<usize>,
    /// Where a planning tool's drag began, in tiles, and whether with the right button.
    pub select: Option<((i32, i32), bool)>, pub sweep: Option<Sweep>,
    /// The blueprint in the blueprint window, and its place in the library if it has one.
    pub draft: Option<Print>, pub draft_of: Option<usize>,
    /// The next click on a chest's slot says where machines stop filling it.
    pub limiting: bool,
    /// How far the two lists of a graph window are scrolled, in rows.
    #[serde(default, deserialize_with = "three")] pub rows: [i32; 3],
    /// When the first rocket went up, in ticks; the victory window follows a little later.
    #[serde(default)] pub won: u64,
    /// The request of a chest whose number is being changed.
    #[serde(default)] pub asking: Option<usize>,
    #[serde(default)] pub more: More,
    /// Everything in the text box is selected, so the next letter replaces it.
    #[serde(default)] pub all: bool,
    /// The technology window's scroll bar being dragged: down, or across.
    pub bar: Option<bool>,
    /// The technology card the button went down on, and where: a drag from there moves the tree, a click chooses the card.
    pub card: Option<(usize, (i32, i32))>,
}

pub const TEXT: C = rgb(0xe8ecef);
pub const SOFT: C = rgb(0x9fb0b8);
pub const GOOD: C = rgb(0x6fd08c);
pub const BAD: C = rgb(0xf0786a);
pub const ACCENT: C = rgb(0x3bb8a6);
pub const S: i32 = 40;

/// Tabs of the crafting window, in order.
pub const TABS: [(&str, &str); 5] = [("logistics", "Logistics"), ("production", "Production"), ("intermediate", "Products"), ("combat", "Combat"), ("fluid", "Fluids")];
/// A bar along the foot of a slot whose buildings are damaged.
pub fn worn(g: &Game, v: &mut Vec<Elem>, r: R, s: &Stack) {
    if s.n == 0 || s.hurt == 0 { return; }
    let most = g.p.shots(s.item);
    let k = if most > 0 { if s.fired(most) == 0 { return; } (most - s.fired(most)) as i64 * 1000 / most as i64 } else { let Some(e) = g.p.items[s.item as usize].place else { return }; let most = g.p.combat.hp[e as usize].max(1); (most - s.hurt as i64).max(0) * 1000 / most };
    v.push(Elem::Box { r: R::new(r.x + 3, r.y + r.h - 5, r.w - 6, 3), c: rgb(0x14110f) });
    v.push(Elem::Box { r: R::new(r.x + 3, r.y + r.h - 5, ((r.w - 6) as i64 * k / 1000).max(1) as i32, 3), c: if k > 600 { rgb(0x4fc25a) } else if k > 300 { rgb(0xe0b030) } else { rgb(0xe04838) } });
}
/// The graph windows once had two lists.
fn three<'a, D: serde::Deserializer<'a>>(d: D) -> Result<[i32; 3], D::Error> { let mut v: Vec<i32> = serde::Deserialize::deserialize(d)?; v.resize(3, 0); Ok([v[0], v[1], v[2]]) }
pub fn openable(k: Kind) -> bool { matches!(k, Kind::Chest | Kind::Pad | Kind::Furnace | Kind::Assembler | Kind::Lab | Kind::Boiler | Kind::Drill | Kind::Inserter | Kind::Engine | Kind::Tank | Kind::Pumpjack | Kind::Solar | Kind::Accumulator | Kind::Beacon | Kind::Silo | Kind::Mover | Kind::Radar | Kind::Splitter | Kind::Laser | Kind::Flame | Kind::Turret | Kind::Artillery | Kind::Roboport | Kind::Reactor | Kind::Exchanger | Kind::Turbine | Kind::TrainStop) }

/// Pipes and tanks: their window can empty them. With something to build in hand, a click on a pipe goes on building.
pub fn holds_fluid(k: Kind) -> bool { matches!(k, Kind::Pipe | Kind::PipeGround | Kind::Tank) }

/// Whether a drag with a planning tool takes its marks off again.
pub fn other_way(t: Tool, right: bool, shift: bool, ctrl: bool) -> bool { match t { Tool::Decon => shift && !ctrl, Tool::Upgrade | Tool::Downgrade => shift, Tool::NewPrint => false, _ => shift || right } }

impl Ui {
    pub fn new(w: i32, h: i32) -> Ui {
        Ui { w, h, open: Open::None, mouse: (w / 2, h / 2), shift: false, ctrl: false, zoom: 5, alt: true, alt_down: false, alt_used: false, tech: 0, tech_pan: (0, 0), map_zoom: 3, panning: None,
            pick: None, field: None, search: String::new(), tab: 0, stat_tab: 0, span: 1, only: vec![], off: (0, 0), moving: None, bars: [0, 1], bar_menu: None, select: None, sweep: None, draft: None, draft_of: None, limiting: false, rows: [0; 3], won: 0, asking: None, more: Default::default(), all: false, bar: None, card: None }
    }
    pub fn scale(&self) -> i32 { if self.more.chart { self.map_zoom } else { ZOOMS[self.zoom] } }
    pub fn to_world(&self, g: &Game, m: (i32, i32)) -> (i32, i32) { let (z, c) = (self.scale(), self.centre(g)); (c.0 + (m.0 - self.w / 2) * T / z, c.1 + (m.1 - self.h / 2) * T / z) }
    pub fn to_screen(&self, g: &Game, x: i32, y: i32) -> (i32, i32) { let (z, c) = (self.scale(), self.centre(g)); (self.w / 2 + ((x - c.0) * z).div_euclid(T), self.h / 2 + ((y - c.1) * z).div_euclid(T)) }

    // ---- what is on the screen ----

    pub fn scene(&self, g: &Game) -> Vec<Elem> { let mut v = self.list(g, true); self.show_papers(g, &mut v); v }
    /// Everything on the screen. Without `full`, numbers that take long to work out are left at zero: enough to know what a click hits.
    fn list(&self, g: &Game, full: bool) -> Vec<Elem> {
        let mut v = vec![];
        let (w, h) = (self.w, self.h);
        if self.more.chart { v.push(Elem::Area { r: R::new(0, 0, w, h), act: Act::MapArea }); }
        if self.afar() && self.open == Open::None { v.push(Elem::Label { x: 12, y: 8, size: 13, bold: true, text: self.more.bound.hint(if self.more.chart { "Map.  Drag or W A S D: move.  Wheel in: the world itself.  Planning tools work here too.  M or E: back" } else { "Seen from afar: you can plan, mark and change settings.  W A S D: move.  Wheel out: map.  M: back" }), c: rgb(0xffe9b0) }); }
        self.bottom(g, &mut v);
        self.corner(g, &mut v);
        self.finder(&mut v);
        let (ax, ay) = self.place(868, 440);
        crate::combat_view::scene(g, self, &mut v);
        match self.open {
            Open::None | Open::Map => {}
            Open::Character => { self.inventory(g, ax, ay, &mut v, "Character"); self.person(g, ax + 436, ay, full, &mut v); v.push(close(ax + 864, ay)); }
            Open::Entity(id) => if g.s.world.get(id).is_some() && !self.circuit_window(g, id, &mut v) { if self.more.circuit.page > 0 { self.connection(g, id, ax, ay, &mut v); } else { self.inventory(g, ax, ay, &mut v, "Inventory"); } self.entity(g, id, ax + 436, ay, &mut v); self.connect_buttons(g, id, ax + 864, ay, &mut v); v.push(close(ax + 864, ay)); },
            Open::Car(id) => { self.inventory(g, ax, ay, &mut v, "Inventory"); self.vehicle(g, id, ax + 436, ay, &mut v); v.push(close(ax + 864, ay)); }
            Open::Grid(of) => { self.inventory(g, ax, ay, &mut v, "Inventory"); self.grid(g, of, ax + 436, ay, &mut v); v.push(close(ax + 864, ay)); }
            Open::Menu => self.menu(g, &mut v), Open::Files(s) => self.files(s, &mut v), Open::Settings => self.settings(&mut v), Open::Keys => self.keys(&mut v), Open::World => self.making(g, &mut v),
            Open::Tech => self.techs(g, &mut v),
            Open::Stats => self.stats(g, &mut v), Open::Power(id) => self.power(g, id, &mut v),
            Open::Body(bx, by) => { self.inventory(g, ax, ay, &mut v, "Inventory"); crate::combat_view::body(g, (bx, by), ax + 436, ay, &mut v); v.push(close(ax + 864, ay)); }
            Open::Help => self.help(&mut v), Open::Victory => self.victory(g, &mut v), Open::Library => self.library(g, &mut v), Open::Draft => self.drafting(g, &mut v), Open::Planner(up) => self.planner(g, up, &mut v), Open::Strings => self.strings(&mut v), Open::Answers => self.answers(g, &mut v), Open::Nets => self.networks(g, &mut v), Open::Tag(i) => self.tag_window(g, i, &mut v), Open::Pedia(t) => self.pedia(g, t, &mut v),
            Open::Coach(id) => if g.coach(id).is_some() { let (ax, ay) = self.place(868, crate::train_ui::HEIGHT); if self.more.rail.map { self.map_panel(ax, ay, &mut v); } else { self.inventory(g, ax, ay, &mut v, "Inventory"); } self.car_window(g, id, ax + 436, ay, &mut v); v.push(close(ax + 864, ay)); },
            Open::Trains => self.trains_window(g, &mut v),
        }
        self.rail_menu(g, &mut v);
        if let Some(Pick::Prey(_)) = self.pick { self.prey_picker(g, &mut v); } else if self.pick.is_some() { self.picker(g, &mut v); }
        self.signals(g, &mut v);
        self.strip_list(g, &mut v);
        v
    }
    /// Where a window of this size stands: in the middle, or wherever its title bar has been dragged to.
    /// It keeps clear of the small map and research box on the right.
    pub fn place(&self, w: i32, h: i32) -> (i32, i32) { ((((self.w - w) / 2).max(330).min(self.w - 222 - w) + self.off.0).clamp(80 - w, self.w - 80), ((self.h - 100 - h) / 2 + self.off.1).clamp(0, self.h - 140)) }

    fn inventory(&self, g: &Game, x: i32, y: i32, v: &mut Vec<Elem>, title: &str) {
        let inv = &g.s.player.inv;
        let rows = (inv.len() as i32 + 9) / 10;
        panel(v, R::new(x, y, 432, 54 + rows * (S + 1)), title);
        for (i, s) in inv.iter().enumerate() { let only = g.s.player.notes.only.get(&i).copied(); v.push(Elem::Slot { r: R::new(x + 11 + (i as i32 % 10) * (S + 1), y + 40 + (i as i32 / 10) * (S + 1), S, S), item: s.get().or(g.s.player.hand.get().filter(|_| g.s.player.kept == Some(i))).or(only), n: s.n, act: Act::Inv(i), dim: s.n == 0, mark: only.is_some() }); worn(g, v, R::new(x + 11 + (i as i32 % 10) * (S + 1), y + 40 + (i as i32 / 10) * (S + 1), S, S), s); }
    }

    /// Tabs and a search box, then the recipes of the open tab a family to a row. While searching, all tabs together.
    fn recipes(&self, g: &Game, x: i32, y: i32, v: &mut Vec<Elem>, act: fn(usize) -> Act, counts: bool, fits: &dyn Fn(usize) -> bool) {
        let list: Vec<(Id, usize)> = (0..g.p.recipes.len()).filter(|r| g.s.research.enabled[*r] && fits(*r)).map(|r| (g.p.recipes[r].item, r)).collect();
        self.shelves(g, x, y, 306, v, list, &|r| g.p.recipes[r].name.clone(), &mut |i, k, r, v| {
            let n = if counts { g.craftable(k, 10_000) } else { 0 };
            v.push(Elem::Slot { r, item: Some(i), n: n * g.p.recipes[k].count, act: act(k), dim: counts && n == 0, mark: false });
        });
    }
    /// What a search would have found, were it researched.
    fn locked_name(&self, g: &Game, words: &str) -> Option<String> { g.p.recipes.iter().enumerate().find(|(k, r)| !g.s.research.enabled[*k] && r.name.to_lowercase().contains(words)).map(|(_, r)| r.name.clone()) }
    /// Lay things out on the tabbed shelves that the crafting, recipe and item selection windows share. Each is an item, for its picture and place, and a number of the caller's.
    /// What doesn't fit in `room` pixels is scrolled to.
    /// Turn the shelves of all things to the one this lies on.
    pub fn shelf_of(&mut self, g: &Game, i: Id) {
        let p = &g.p; let i = p.base_of(i);
        if i as usize >= p.raw_items { return; }
        let tab_of = |i: Id| TABS.iter().position(|t| t.0 == p.items[i as usize].tab).unwrap_or(2);
        self.tab = tab_of(i);
        let mut list: Vec<Id> = (0..p.raw_items as Id).filter(|k| tab_of(*k) == self.tab).collect();
        list.sort_by_key(|k| (shelf(p, *k), *k));
        let (mut col, mut row, mut last) = (0, 0, None);
        for k in list { let s = shelf(p, k); if col == 10 || last.map_or(false, |l| l != s) { col = 0; row += 1; } last = Some(s); col += 1; if k == i { break; } }
        self.more.shelf = (row - 3).max(0);
    }
    pub fn shelves(&self, g: &Game, x: i32, y: i32, room: i32, v: &mut Vec<Elem>, mut list: Vec<(Id, usize)>, name: &dyn Fn(usize) -> String, slot: &mut dyn FnMut(Id, usize, R, &mut Vec<Elem>)) {
        let searching = !self.search.is_empty();
        let tab_of = |i: Id| TABS.iter().position(|t| t.0 == g.p.items[i as usize].tab).unwrap_or(2);
        let used: Vec<usize> = (0..TABS.len()).filter(|k| list.iter().any(|x| tab_of(x.0) == *k)).collect();
        // A tab with nothing on it is not shown; the first one with something stands in for it.
        let tab = if used.contains(&self.tab) { self.tab } else { used.first().copied().unwrap_or(0) };
        for (j, k) in used.iter().enumerate() { v.push(Elem::Tab { r: R::new(x + j as i32 * 82, y, 80, 28), text: TABS[*k].1.into(), act: Act::Tab(*k), on: !searching && *k == tab }); }
        v.push(Elem::Field { r: R::new(x, y + 34, 200, 24), text: self.search.clone(), hint: "Search (Ctrl+F)", field: Field::Search, on: self.field == Some(Field::Search), all: self.all });
        let words = self.search.to_lowercase();
        let (mut col, mut yy, mut last) = (0, y + 66, None);
        let mut slots: Vec<(Id, usize, R)> = vec![];
        list.sort_by_key(|x| (tab_of(x.0), shelf(&g.p, x.0), x.0, x.1));
        for (i, k) in list.into_iter().filter(|x| if searching { name(x.1).to_lowercase().contains(&words) } else { tab_of(x.0) == tab }) {
            let row = shelf(&g.p, i);
            if col == 10 || (last.is_some() && last != Some(row) && !searching) { col = 0; yy += S + 1; }
            slots.push((i, k, R::new(x + col * (S + 1), yy, S, S)));
            last = Some(row); col += 1;
        }
        let most = ((yy + S - (y + 66) - room + S) / (S + 1)).max(0);
        let up = self.more.shelf.min(most) * (S + 1);
        let all = R::new(x - 2, y + 65, 10 * (S + 1) + 14, room + 1);
        if most > 0 {
            v.push(Elem::Area { r: all, act: Act::Shelf(most) });
            let (h, n) = (room * room / (room + most * (S + 1)), room);
            v.push(Elem::Box { r: R::new(x + 10 * (S + 1) + 2, y + 66, 7, n), c: rgb(0x1a1f24) });
            v.push(Elem::Box { r: R::new(x + 10 * (S + 1) + 2, y + 66 + (n - h) * self.more.shelf.min(most) / most, 7, h), c: ACCENT });
            v.push(Elem::Clip(Some(all)));
        }
        for (i, k, r) in slots { let r = R::new(r.x, r.y - up, S, S); if r.y + S > all.y && r.y < all.y + all.h { slot(i, k, r, v); } }
        if most > 0 { v.push(Elem::Clip(None)); }
        if last.is_none() { v.push(Elem::Label { x, y: yy + 4, size: 12, bold: false, text: if searching { self.locked_name(g, &words).map_or("Nothing by that name".into(), |t| format!("{t} is not researched yet")) } else { "Nothing here yet".into() }, c: SOFT }); }
    }
    pub fn crafting(&self, g: &Game, x: i32, y: i32, full: bool, v: &mut Vec<Elem>) {
        panel(v, R::new(x, y, 432, 440), "Crafting");
        self.recipes(g, x + 11, y + 40, v, Act::Recipe, full, &|r| g.p.recipes[r].hand);
        v.push(Elem::Label { x: x + 11, y: y + 416, size: 11, bold: false, text: "Click: craft 1.  Right-click: 5.  Shift+click: all.".into(), c: SOFT });
    }

    fn entity(&self, g: &Game, id: u32, x: i32, y: i32, v: &mut Vec<Elem>) {
        let p = &g.p;
        let e = g.s.world.get(id).unwrap();
        let q = &p.ents[e.p as usize];
        let slot = |v: &mut Vec<Elem>, x: i32, y: i32, s: &Stack, hint: Option<Id>, r: SlotRef| { v.push(Elem::Slot { r: R::new(x, y, S, S), item: s.get().or(hint), n: s.n, act: Act::Ent(r), dim: s.n == 0, mark: false }); worn(g, v, R::new(x, y, S, S), s); };
        let label = |v: &mut Vec<Elem>, x: i32, y: i32, t: &str| v.push(Elem::Label { x, y, size: 12, bold: false, text: t.into(), c: SOFT });
        if q.kind == Kind::Assembler && e.recipe.is_none() {
            panel(v, R::new(x, y, 432, 440), &q.name);
            self.recipes(g, x + 11, y + 40, v, Act::Pick, false, &|r| p.makes(e.p, r));
            label(v, x + 11, y + 416, "Choose what this machine makes");
            return;
        }
        if matches!(q.kind, Kind::Chest | Kind::Pad) {
            let n = e.slots.len();
            let h = 40 + (n as i32 + 9) / 10 * (S + 1);
            let mut below = vec![];
            let more = self.logistic(g, e, x, y + h + 46, &mut below);
            panel(v, R::new(x, y, 432, h + 46 + more), &q.name);
            v.append(&mut below);
            let open = e.setup.open(n);
            for (i, s) in e.slots.iter().enumerate() { let r = R::new(x + 11 + (i as i32 % 10) * (S + 1), y + 40 + (i as i32 / 10) * (S + 1), S, S); slot(v, r.x, r.y, s, None, SlotRef::Slot(i)); if i >= open { v.push(Elem::Box { r: R::new(r.x + 1, r.y + 1, S - 2, S - 2), c: [200, 50, 40, 90] }); } }
            if q.kind == Kind::Pad { label(v, x + 14, y + h + 14, "What rockets send back lands here.  Inserters can take it out"); return; }
            v.push(Elem::Glyph { r: R::new(x + 11, y + h + 5, 34, 34), g: Glyph::Decon, act: Act::Limit, on: self.limiting, tip: "Limit the slots machines may fill" });
            label(v, x + 54, y + h + 14, &if self.limiting { "Click the first slot to close to machines.  Here again: no limit".to_string() } else if open < n { format!("Machines fill only the first {open} slots.  Right-click: no limit") } else { "Machines may fill every slot".to_string() });
            return;
        }
        // The rest is put together first, so that the window can be as tall as it needs.
        let mut c: Vec<Elem> = vec![];
        let lx = x + 14;
        c.push(Elem::Portrait { r: R::new(lx, y + 44, 104, 104), id });
        let on_belt = q.kind == Kind::Splitter;
        c.push(Elem::Box { r: R::new(lx + 118, y + 49, 9, 9), c: if e.status.bad() || e.status == Status::Marked { BAD } else if on_belt || (q.kind == Kind::TrainStop && g.net.stop_at.contains_key(&id) && !g.off(id)) || e.status == Status::Working || matches!(q.kind, Kind::Pipe | Kind::PipeGround) || (q.kind == Kind::Tank && crate::layout::joined(&g.s.world, p, e, 0)) { GOOD } else { rgb(0xd9a52f) } });
        let said = if id == crate::standin::STANDIN { "Only planned so far".into() } else if on_belt { "Working".into() } else if matches!(q.kind, Kind::Pipe | Kind::PipeGround) { "All the pipes joined here hold".into() } else { g.status_text(e) };
        let mut fy = y + 44;
        for t in crate::windows::wrap(&said, 36) { c.push(Elem::Label { x: lx + 134, y: fy, size: 13, bold: true, text: t, c: TEXT }); fy += 17; }
        fy += 7;
        for t in self.facts(g, e, false) { label(&mut c, lx + 118, fy, &t); fy += 18; }
        let mut ly = (y + 160).max(fy + 8);
        let rule = |c: &mut Vec<Elem>, ly: &mut i32| { c.push(Elem::Line { x0: x + 12, y0: *ly, x1: x + 420, y1: *ly, c: rgb(0x3a444e) }); *ly += 10; };
        match q.kind {
            Kind::Furnace | Kind::Assembler | Kind::Silo => {
                rule(&mut c, &mut ly);
                let rec = e.recipe.map(|r| &p.recipes[r as usize]);
                let fixed = q.kind != Kind::Furnace;
                c.push(Elem::Label { x: lx, y: ly + 4, size: 13, bold: true, text: rec.filter(|_| fixed || e.active).map_or("Smelts whatever is put in".into(), |r| r.name.clone()), c: TEXT });
                if q.kind == Kind::Assembler { c.push(Elem::Button { r: R::new(x + 296, ly, 124, 26), text: "Change recipe".into(), act: Act::ClearRecipe, on: true }); }
                ly += 34;
                // Things in slots first, then fluids as slots that show what is in the machine.
                let fluid = |v: &mut Vec<Elem>, x: i32, b: usize| { let (f, n) = e.fl[b]; v.push(Elem::Slot { r: R::new(x, ly, S, S), item: Some(f), n: (n / 1000) as u32, act: Act::Panel, dim: n < 1000, mark: false }); v.push(Elem::Box { r: R::new(x + 2, ly + S - 3, S - 4, 2), c: rgb(0x6fc7ff) }); };
                let mut ax = lx;
                for (i, s) in e.slots.iter().enumerate().take(e.slots.len() - (q.kind == Kind::Silo) as usize) { let hint = if fixed { rec.and_then(|r| r.solid.get(i).map(|k| k.0)) } else { None }; slot(&mut c, ax, ly, s, hint, SlotRef::Slot(i)); ax += S + 2; }
                let ins = if q.kind == Kind::Assembler { rec.map_or(0, |r| r.fluid_in.len()) } else { 0 };
                for b in 0..ins { fluid(&mut c, ax, b); ax += S + 2; }
                let mut outs: Vec<(usize, Option<Id>)> = vec![];
                for (i, s) in e.out.iter().enumerate() { let hint = if q.kind == Kind::Assembler { rec.and_then(|r| r.made.get(i).map(|k| k.0)) } else { None }; if s.n > 0 || hint.is_some() || q.kind == Kind::Furnace { outs.push((i, hint)); } }
                let fl_out = if q.kind == Kind::Assembler { ins..e.fl.len() } else { 0..0 };
                let ox = x + 420 - (outs.len() + fl_out.len()) as i32 * (S + 2) + 2;
                let need = rec.map_or(1, |r| r.ticks * 1000).max(1);
                c.push(Elem::Bar { r: R::new(ax + 10, ly + 14, (ox - ax - 22).max(20), 12), k: if e.active { (e.prog * 100 / need) as i32 } else { 0 }, c: ACCENT });
                // How near the next free product is, once modules give any.
                if g.fx(id).productivity > 0 || e.bonus > 0 { c.push(Elem::Bar { r: R::new(ax + 10, ly + 30, (ox - ax - 22).max(20), 7), k: (e.bonus / 100) as i32, c: rgb(0xb56be0) }); }
                let mut ax = ox;
                for (i, hint) in outs { slot(&mut c, ax, ly, &e.out[i], hint, SlotRef::Out(i)); ax += S + 2; }
                let mut below = 0;
                for b in fl_out {
                    fluid(&mut c, ax, b);
                    // The product that has nowhere to go stops the others too: mark it.
                    let full = rec.and_then(|r| r.fluid_out.get(b - ins)).map_or(false, |x| e.fl[b].1 > x.2 as i64 * 1000);
                    if full { c.push(Elem::Label { x: ax + 6, y: ly + S + 2, size: 11, bold: true, text: "Full".into(), c: BAD }); below = 12; }
                    ax += S + 2;
                }
                ly += 54 + below;
                if q.kind == Kind::Silo {
                    let ready = e.phase >= Game::PARTS;
                    // Two lines while a rocket stands ready: it goes on using up parts for the next, which is easily missed.
                    if ready { label(&mut c, lx, ly - 6, "Ready to launch. Also building"); }
                    label(&mut c, lx, ly + if ready { 10 } else { 0 }, &if ready { format!("the next rocket: {} of {}", e.phase - Game::PARTS, Game::PARTS) } else { format!("Rocket parts: {} of {}", e.phase, Game::PARTS) });
                    c.push(Elem::Bar { r: R::new(lx, ly + if ready { 30 } else { 22 }, 210, 12), k: if e.phase == 2 * Game::PARTS { 100 } else { e.phase % Game::PARTS * 100 / Game::PARTS }, c: ACCENT });
                    let why = g.no_launch(id);
                    let i = e.slots.len() - 1;
                    label(&mut c, lx + 226, ly - 6, "Carries"); slot(&mut c, lx + 226, ly + 10, &e.slots[i], p.find_item("satellite"), SlotRef::Slot(i));
                    c.push(Elem::Button { r: R::new(x + 300, ly + 14, 120, 30), text: "Launch".into(), act: Act::Launch, on: why.is_none() });
                    ly += 60;
                    if let (true, Some(why)) = (ready, why) { label(&mut c, lx, ly, why); ly += 20; }
                    c.push(Elem::Tab { r: R::new(lx, ly, 250, 26), text: if e.setup.auto { "Launches by itself: on" } else { "Launches by itself: off" }.into(), act: Act::Auto, on: e.setup.auto });
                    ly += 34;
                }
            }
            Kind::Lab => { rule(&mut c, &mut ly); label(&mut c, lx, ly, "Science packs"); for (i, k) in p.packs.iter().enumerate() { slot(&mut c, lx + i as i32 * (S + 2), ly + 20, &e.slots[i], Some(*k), SlotRef::Slot(i)); } ly += 72; }
            Kind::Inserter => {
                rule(&mut c, &mut ly);
                label(&mut c, lx, ly + 4, "Filter");
                for (k, (t, on)) in [("Move only these", false), ("Move all but these", true)].into_iter().enumerate() { c.push(Elem::Tab { r: R::new(lx + 60 + k as i32 * 148, ly, 144, 26), text: t.into(), act: Act::Except(on), on: e.setup.except == on }); }
                for k in 0..5 { c.push(Elem::Slot { r: R::new(lx + 60 + k as i32 * (S + 2), ly + 34, S, S), item: e.setup.filters.get(k).copied(), n: 0, act: Act::Sieve(k), dim: false, mark: false }); }
                if e.setup.filters.is_empty() { label(&mut c, lx + 280, ly + 46, "Nothing set: it"); label(&mut c, lx + 280, ly + 60, "moves anything"); }
                ly += 88;
                let most = g.hand_size(q);
                if most > 1 { label(&mut c, lx, ly + 5, "Carries at most"); c.push(Elem::Button { r: R::new(lx + 110, ly, 28, 26), text: "-".into(), act: Act::Hand(-1), on: true }); c.push(Elem::Label { x: lx + 150, y: ly + 4, size: 13, bold: true, text: format!("{} of {most}", if e.setup.hand == 0 { most } else { (e.setup.hand as u32).min(most) }), c: TEXT }); c.push(Elem::Button { r: R::new(lx + 214, ly, 28, 26), text: "+".into(), act: Act::Hand(1), on: true }); ly += 40; }
            }
            Kind::Splitter => {
                rule(&mut c, &mut ly);
                for (io, t) in ["Input priority", "Output priority"].iter().enumerate() { label(&mut c, lx, ly + 5, t); for (k, (n, to)) in [("Left", -1i8), ("None", 0), ("Right", 1)].into_iter().enumerate() { c.push(Elem::Tab { r: R::new(lx + 116 + k as i32 * 86, ly, 84, 26), text: n.into(), act: Act::Side(io, to), on: e.setup.prio[io] == to }); } ly += 34; }
                label(&mut c, lx, ly + 12, "Filter");
                c.push(Elem::Slot { r: R::new(lx + 116, ly, S, S), item: e.setup.filters.first().copied(), n: 0, act: Act::Sieve(0), dim: false, mark: false });
                label(&mut c, lx + 166, ly + 4, "Goes only to the preferred output,"); label(&mut c, lx + 166, ly + 20, "and everything else to the other");
                ly += 54;
            }
            Kind::TrainStop => { rule(&mut c, &mut ly); ly = self.stop_window(g, e, x, ly, &mut c); }
            Kind::Roboport => { rule(&mut c, &mut ly); ly = self.roboport(g, e, x, ly, &mut c); }
            Kind::Artillery => {
                rule(&mut c, &mut ly); label(&mut c, lx, ly + 12, "Shells"); slot(&mut c, lx + 90, ly, &e.slots[0], None, SlotRef::Slot(0)); ly += 54;
                // The switch is kept the other way round, so that a new turret looks for targets.
                c.push(Elem::Tab { r: R::new(lx, ly, 250, 26), text: if e.setup.auto { "Finds targets by itself: off" } else { "Finds targets by itself: on" }.into(), act: Act::Auto, on: !e.setup.auto }); ly += 36;
            }
            Kind::Turret => { rule(&mut c, &mut ly); label(&mut c, lx, ly + 12, "Ammunition"); slot(&mut c, lx + 90, ly, &e.slots[0], None, SlotRef::Slot(0)); ly += 54; }
            _ => {}
        }
        if crate::aims::chooses(q.kind) { rule(&mut c, &mut ly); ly = self.aims_window(g, e, lx, ly, &mut c); }
        if holds_fluid(q.kind) {
            let some = g.layout.seg_of.get(&(id, 0)).map_or(false, |s| g.layout.segs[s].amount > 0);
            rule(&mut c, &mut ly);
            c.push(Elem::Button { r: R::new(lx, ly, 100, 28), text: "Flush".into(), act: Act::Flush, on: some });
            label(&mut c, lx + 114, ly - 1, "Empties every pipe and tank joined here."); label(&mut c, lx + 114, ly + 15, "The fluid is lost");
            ly += 40;
        }
        if q.burner || q.modules > 0 { rule(&mut c, &mut ly); }
        if q.modules > 0 { label(&mut c, lx, ly + 12, "Modules"); let mut lacks = g.lacks(id).into_iter(); for i in 0..e.mods.len() { let hint = if e.mods[i].n == 0 { lacks.next() } else { None }; slot(&mut c, lx + 70 + i as i32 * (S + 2), ly, &e.mods[i], hint, SlotRef::Mod(i)); }
            if e.mods.iter().all(|m| m.n == 0) { let at = lx + 78 + e.mods.len() as i32 * (S + 2); label(&mut c, at, ly + 4, "Shift+click a module"); label(&mut c, at, ly + 20, "to put it in"); }
            ly += 50; }
        if q.burner || q.kind == Kind::Reactor { label(&mut c, lx, ly + 12, "Fuel"); slot(&mut c, lx + 70, ly, &e.fuel, None, SlotRef::Fuel); let k = if e.energy_max > 0 { (e.energy * 100 / e.energy_max) as i32 } else { 0 }; c.push(Elem::Bar { r: R::new(lx + 122, ly + 14, 284, 12), k, c: rgb(0xf2a03d) }); ly += 50; }
        if q.kind == Kind::Reactor { label(&mut c, lx, ly + 12, "Used cells"); slot(&mut c, lx + 70, ly, &e.out[0], p.find_item("depleted-uranium-fuel-cell"), SlotRef::Out(0)); ly += 50; }
        panel(v, R::new(x, y, 432, ly - y + 4), &q.name);
        v.append(&mut c);
    }

    /// Lines of numbers about an entity, for its window and the hover panel.
    /// The window shows settings and fluids its own way, so they come only with `all`.
    pub fn facts(&self, g: &Game, e: &Ent, all: bool) -> Vec<String> {
        let q = &g.p.ents[e.p as usize];
        let mut f = vec![];
        g.order_text(e, &mut f);
        let kw = crate::windows::watts;
        let net = g.layout.net.get(e.id as usize).copied().unwrap_or(-1);
        match q.kind {
            Kind::Drill => {
                let sum = g.ore_under(e.p, e.x, e.y);
                let slow = !sum.is_empty() && sum.iter().all(|x| x.0 == g.p.uranium);
                for (i, n) in sum { f.push(format!("{}: {} left", g.p.items[i as usize].name, n)); }
                let fx = g.fx(e.id);
                // Uranium takes twice as long as the other ores.
                let v = q.speed_pm * (100 + fx.speed) * (100 + fx.productivity + g.s.research.drill_productivity_pct) / if slow { 20_000 } else { 10_000 };
                f.push(format!("Mines {}.{:02} a second", v / 1000, v % 1000 / 10));
            }
            Kind::Engine | Kind::Turbine => { f.push(format!("Performance {}", kw(e.prog))); f.push(format!("Available performance {}", kw(g.could_make(e)))); if g.could_make(e) < q.power * 60 { f.push(format!("At most {}", kw(q.power * 60))); } }
            Kind::Pole if net >= 0 => { let (need, can) = g.s.power.get(net as usize).copied().unwrap_or((0, 0)); f.push(format!("Demand {}", kw(need))); f.push(format!("Production {} of {}", kw(g.made_now(net)), kw(can))); }
            Kind::Pipe | Kind::PipeGround | Kind::Pump | Kind::Boiler | Kind::Exchanger | Kind::Tank | Kind::Flame => for b in 0..e.fl.len() { if let Some(s) = g.layout.seg_of.get(&(e.id, b)) {
                let s = &g.layout.segs[s];
                // A tank tells its own share, everything else the whole network it is part of.
                let k = if q.kind == Kind::Tank { q.fluid * 1000 } else { s.cap };
                f.push(match s.fluid { Some(i) if s.amount > 0 => format!("{} {} of {}{}", g.p.items[i as usize].name, s.amount * k / s.cap / 1000, k / 1000, if i == g.p.steam { format!(", {} °C", crate::heat::steam_degrees(s.warmth())) } else { String::new() }), _ if matches!(q.kind, Kind::Boiler | Kind::Exchanger) => if b == 0 { "Water: none" } else { "Steam: none" }.into(), _ => "Empty".into() });
            } },
            Kind::Pumpjack => f.push(format!("Yield {}%: {}.{} a second", g.well(e), g.well(e) * q.rate / 100, g.well(e) * q.rate / 10 % 10)),
            Kind::Solar => f.push(format!("Output {} of {}", kw(e.prog), kw(q.power * 60))),
            Kind::Accumulator => { f.push(format!("Holds {}.{} of {} MJ", e.energy / 1_000_000, e.energy % 1_000_000 / 100_000, q.store / 1_000_000)); if e.prog != 0 { f.push(format!("{} {}", if e.prog > 0 { "Giving" } else { "Charging" }, kw(e.prog.abs()))); } }
            Kind::Assembler if all => if let Some(r) = e.recipe { let r = &g.p.recipes[r as usize]; for (i, x) in r.fluid_in.iter().map(|x| x.1).chain(r.fluid_out.iter().map(|x| x.1)).enumerate() { f.push(format!("{}: {}", g.p.items[x as usize].name, e.fl[i].1 / 1000)); } },
            Kind::Inserter if all && !e.setup.filters.is_empty() => { let names: Vec<_> = e.setup.filters.iter().map(|i| g.p.items[*i as usize].name.to_lowercase()).collect(); f.push(if e.setup.except { "Leaves alone:" } else { "Moves only:" }.into()); f.extend(names); }
            Kind::Splitter if all => {
                for (io, t) in ["Prefers input", "Prefers output"].iter().enumerate() { if e.setup.prio[io] != 0 { f.push(format!("{t} {}", if e.setup.prio[io] < 0 { "left" } else { "right" })); } }
                if let Some(i) = e.setup.filters.first() { f.push(format!("Filter: {}", g.p.items[*i as usize].name.to_lowercase())); }
            }
            k if all && crate::aims::chooses(k) => {
                let names: Vec<_> = e.setup.targets.iter().map(|t| t.name(&g.p).to_lowercase()).collect();
                if !names.is_empty() { f.push(if e.setup.only_targets { "Aims only at:" } else { "Aims first at:" }.into()); f.extend(names); } else if e.setup.only_targets { f.push("Aims at nothing: its list is empty".into()); }
            }
            Kind::Chest if all => if let Some(k) = e.setup.limit { f.push(format!("Machines fill {k} slots")); },
            _ => {}
        }
        if e.status == Status::WrongFluid { if let Some((want, out, got)) = crate::layout::clash(&g.s.world, &g.p, &g.layout, e) {
            let n = |i: Id| g.p.items[i as usize].name.to_lowercase();
            f.push(format!("{} {}, but the", if out { "Gives" } else { "Needs" }, n(want))); f.push(format!("pipe there holds {}.", n(got))); f.push("Click the pipe to empty it".into());
        } }
        if q.kind == Kind::Silo && all { if e.phase >= Game::PARTS { f.push("A rocket is ready".into()); } f.push(format!("Rocket parts: {} of {}", if e.phase >= Game::PARTS { e.phase - Game::PARTS } else { e.phase }, Game::PARTS)); }
        if crate::heat::hot(q.kind) { f.push(format!("Temperature {} °C", g.degrees(e))); }
        if q.kind == Kind::Reactor {
            let n = g.neighbours(e.id);
            f.push(format!("Gives {} of heat", kw(if e.active { q.power * 60 * (1 + n) } else { 0 })));
            if n > 0 { f.push(format!("+{}% from {n} neighbor{}", n * 100, if n == 1 { "" } else { "s" })); }
        }
        if let (Kind::Turbine | Kind::Engine, Some(s)) = (q.kind, g.layout.seg_of.get(&(e.id, 0))) { let s = &g.layout.segs[s]; if s.fluid == Some(g.p.steam) && s.amount > 0 { f.push(format!("Steam of {} °C", crate::heat::steam_degrees(s.warmth()))); } }
        if q.kind == Kind::Drill && !e.fl.is_empty() { if let Some(s) = g.layout.seg_of.get(&(e.id, 0)) { let s = &g.layout.segs[s]; f.push(format!("Sulfuric acid {} of {}", if s.fluid == Some(g.p.acid) { s.amount / 1000 } else { 0 }, s.cap / 1000)); } }
        let lacks = g.lacks(e.id);
        if !lacks.is_empty() { f.push(format!("Needs {}", g.modules_text(&lacks))); }
        let fx = g.fx(e.id);
        if let (true, Some(r)) = (matches!(q.kind, Kind::Assembler | Kind::Furnace | Kind::Silo) && !all, e.recipe) {
            let r = &g.p.recipes[r as usize]; let speed = (q.speed_pm * (100 + fx.speed) / 100).max(1);
            let t = r.ticks * 100_000 / 60 / speed; f.push(format!("One craft takes {}.{:02} s", t / 100, t % 100));
        }
        if q.kind == Kind::Inserter { f.push(format!("Moves {}.{:02} a second", 60 * g.hand_size(q) as i32 / q.cycle, 6000 * g.hand_size(q) as i32 / q.cycle % 100)); }
        if matches!(q.kind, Kind::Belt | Kind::Underground | Kind::Splitter) { f.push(format!("Runs {}, {} a second", crate::hud::heading(e.dir), q.speed * 15 / 8)); }
        for (n, t) in [(fx.speed, "speed"), (fx.power, "energy"), (fx.productivity, "productivity"), (fx.pollution, "pollution")] { if n != 0 { f.push(format!("{}{}% {}", if n > 0 { "+" } else { "" }, n, t)); } }
        if q.kind == Kind::Beacon {
            // As the layout works it out: one and a half times its modules, and less for a machine that several beacons reach.
            let (k, mut sum) = ((q.area - q.w) / 2, (0, 0));
            for m in e.mods.iter().filter(|m| m.n > 0) { if let Some(m) = g.p.items[m.item as usize].module { sum.0 += m.speed; sum.1 += m.power; } }
            let n = g.s.world.within(e.x - k, e.y - k, e.x + e.w + k - 1, e.y + e.h + k - 1).iter().filter(|o| { let o = &g.p.ents[o.p as usize]; o.modules > 0 && o.kind != Kind::Beacon }).count();
            let words: Vec<String> = [(sum.0, "speed"), (sum.1, "energy")].iter().filter(|x| x.0 != 0).map(|(n, t)| format!("{:+}% {t}", n * 3 / 2)).collect();
            f.push(if words.is_empty() { "Passes on nothing: no modules".into() } else { format!("Passes on {}", words.join(", ")) });
            f.push(format!("Reaches {n} machine{}", if n == 1 { "" } else { "s" }));
        }
        if q.kind == Kind::Beacon { f.push(format!("Uses {}", kw(q.drain * 60))); }
        if q.power > 0 && !q.turns_steam() && !matches!(q.kind, Kind::Solar | Kind::Accumulator) { f.push(format!("Uses {}{}", kw(q.power * (100 + fx.power) / 100 * 60), if q.burner || q.kind == Kind::Reactor { " of fuel" } else if q.kind == Kind::Exchanger { " of heat" } else { "" })); }
        crate::robot_view::facts(g, e, all, &mut f);
        crate::combat_view::facts(g, e, &mut f);
        f
    }

    pub fn hit(&self, sc: &[Elem], m: (i32, i32)) -> Option<Act> {
        let (mut clip, mut out) = (None, None);
        for e in sc {
            if let Elem::Clip(c) = e { clip = *c; }
            if clip.map_or(true, |c: R| c.has(m)) { if let Some((r, act)) = e.target() { if r.has(m) { out = Some(act); } } }
        }
        out
    }
    pub fn under(&self, g: &Game) -> Option<Act> { self.hit(&self.list(g, false), self.mouse) }

    // ---- input ----

    /// Point the character's aim at what is under the mouse. Called before every tick, since the view moves with the character.
    pub fn aim(&mut self, g: &mut Game) {
        let over = self.under(g).map_or(false, |a| a != Act::MapArea);
        g.s.player.afar = self.afar(); g.s.garage.by_heading = self.option(crate::menu::HEADING);
        g.s.player.plans.twist = match self.select { Some((_, right)) if g.tool() == Tool::Decon => right as u8 | ((self.shift && self.ctrl) as u8) << 1, _ => 0 };
        let a = self.to_world(g, self.mouse);
        let busy = g.s.player.left || self.sweep.is_some();
        // A fast drag is filled in half a tile at a time so that rows have no gaps.
        if busy && !over && g.s.player.aim_world {
            let o = g.s.player.aim;
            let n = ((a.0 - o.0).abs().max((a.1 - o.1).abs()) / (T / 2)).min(200);
            for i in 1..n { g.s.player.aim = (o.0 + (a.0 - o.0) * i / n, o.1 + (a.1 - o.1) * i / n); if g.s.player.left && g.ghost().is_some() { g.drag_build(); } self.sweeping(g); }
        }
        g.s.player.aim = a;
        g.s.player.aim_world = !over;
        if !over { self.sweeping(g); }
    }
    fn sweeping(&mut self, g: &mut Game) {
        let Some(w) = self.sweep else { return };
        if let Sweep::Stamp { first, last, force } = w {
            let Some(pr) = g.held_print().cloned() else { self.sweep = None; return };
            let c = g.next_corner(&pr, first);
            if c != last { self.sweep = Some(Sweep::Stamp { first, last: c, force }); g.place_print(&pr, c.0, c.1, force, "Planned"); }
            return;
        }
        if let Sweep::Slots { .. } = w { return; }
        if let Sweep::Mark { .. } = w { self.mark_afar(g); return; }
        let id = g.entity_under(g.s.player.aim.0, g.s.player.aim.1);
        let (Sweep::Give { last, .. } | Sweep::Paste { last }) = w else { return };
        if id == last { return; }
        self.sweep = Some(match w { Sweep::Give { half, item, .. } => Sweep::Give { half, last: id, item }, _ => Sweep::Paste { last: id } });
        if id == 0 || !self.touch(g, id) { return; }
        let kind = g.p.ents[g.s.world.get(id).unwrap().p as usize].kind;
        match w {
            Sweep::Give { half, item, .. } => if openable(kind) && kind != Kind::Splitter && (item.is_none() || g.s.player.hand.get() == item) { self.quick_transfer(g, id, half); },
            _ => if let Some(c) = g.s.player.copied.clone() { let _ = g.paste_settings(id, c.0, &c.1); },
        }
    }

    /// Which slot this is, if stacks can be sent to the other side from it.
    fn sends(act: Act) -> Option<(u8, usize)> { match act { Act::Inv(i) => Some((0, i)), Act::Ent(SlotRef::Slot(i)) => Some((1, i)), Act::Ent(SlotRef::Out(i)) => Some((2, i)), Act::Own(crate::personal::Own::Trash(i)) => Some((3, i)), Act::Car(crate::vehicle_view::Part::Trunk(i)) => Some((4, i)), _ => None } }
    /// The button goes down on a slot with Shift or Ctrl: the slots passed over next follow it.
    fn slots_grab(&mut self, g: &mut Game, act: Act, b: Mouse) {
        if b == Mouse::Middle || !(self.shift || self.ctrl) || self.limiting || self.pick.is_some() || self.on_ghost() { return; }
        // The inventory keeps its order meanwhile, so that no stack slips past the pointer.
        if let Some(last) = Self::sends(act) { self.sweep = Some(Sweep::Slots { right: b == Mouse::Right, last }); g.s.player.still = true; }
    }
    fn slots_pass(&mut self, g: &mut Game, from: (i32, i32)) {
        let Some(Sweep::Slots { right, last }) = self.sweep else { return };
        if !(self.shift || self.ctrl) { return; }
        let (to, sc) = (self.mouse, self.list(g, false));
        let n = ((to.0 - from.0).abs().max((to.1 - from.1).abs()) / 12).max(1);
        let (mut last, mut hits) = (last, vec![]);
        for k in 1..=n {
            let m = (from.0 + (to.0 - from.0) * k / n, from.1 + (to.1 - from.1) * k / n);
            let Some((act, s)) = self.hit(&sc, m).and_then(|a| Some((a, Self::sends(a)?))) else { continue };
            if s != last { last = s; hits.push(act); }
        }
        self.sweep = Some(Sweep::Slots { right, last });
        // An empty slot would stand for everything there is.
        for act in hits { if self.list(g, false).iter().any(|e| matches!(e, Elem::Slot { act: a, n, dim: false, .. } if *a == act && *n > 0) || matches!(e, Elem::Paper { act: a, .. } if *a == act)) { self.press(g, act, if right { Mouse::Right } else { Mouse::Left }); } }
    }
    pub fn mouse_move(&mut self, g: &mut Game, x: i32, y: i32) {
        let was = self.mouse;
        self.mouse = (x.clamp(0, self.w - 1), y.clamp(0, self.h - 1));
        let by = |f: (i32, i32)| (self.mouse.0 - f.0, self.mouse.1 - f.1);
        if let Some(f) = self.moving { let d = by(f); self.off = (self.off.0 + d.0, self.off.1 + d.1); self.moving = Some(self.mouse); }
        if let Some(f) = self.more.rail.drag { let (d, z) = (by(f), self.more.rail.zoom_now()); self.more.rail.pan.0 += d.0 * T / z; self.more.rail.pan.1 += d.1 * T / z; self.more.rail.drag = Some(self.mouse); }
        if let Some(f) = self.panning {
            let d = by(f);
            if let (Open::Tech, Some(down)) = (self.open, self.bar) { self.move_bar(&g.p, down, d); } else if self.open == Open::Tech { self.move_tree(&g.p, d.0, d.1); } else { self.pan_view(d.0, d.1); }
            self.panning = Some(self.mouse);
        }
        self.strip_drag();
        self.aim(g);
        self.slots_pass(g, was);
    }
    /// How far the shelves under the pointer can be scrolled.
    fn shelf_here(&self, g: &Game) -> Option<i32> { if self.open == Open::None && self.pick.is_none() { return None; } self.list(g, false).iter().rev().filter_map(|e| e.target()).find_map(|(r, a)| match a { Act::Shelf(n) if r.has(self.mouse) => Some(n), _ => None }) }
    pub fn scroll(&mut self, g: &mut Game, up: bool) {
        let n = if up { 1 } else { -1 };
        if self.open == Open::World && self.slide(g, up) {}
        else if matches!(self.open, Open::Files(_)) { self.file_scroll(-n); }
        else if self.open == Open::Keys { self.key_scroll(-n); }
        else if let Some(most) = self.shelf_here(g) { self.more.shelf = (self.more.shelf.min(most) - n).clamp(0, most); }
        else if self.more.rail.menu.is_some() || (matches!(self.open, Open::Coach(_) | Open::Trains) && self.under(g).is_some()) { self.rail_scroll(g, -n); }
        else if matches!(self.open, Open::Entity(_)) && self.under(g).is_some() && self.circuit_scroll(g, -n) {}
        else if self.open == Open::Tech { if self.shift { self.move_tree(&g.p, n * 95, 0); } else { self.move_tree(&g.p, 0, n * 84); } }
        else if self.open == Open::Draft && self.more.params && self.pick.is_none() { self.param_scroll(g, -n); }
        else if self.open == Open::Answers { self.answer_scroll(-n); }
        else if self.open == Open::Library && self.pick.is_none() { let n0 = g.s.player.plans.sheets_in(self.more.folder).len() as i32; self.rows[0] = (self.rows[0] - n).clamp(0, ((n0 + 6) / 7 - 3).max(0)); }
        else if self.pick.is_none() && self.under(g).is_some() && match self.open { Open::Character => self.more.page == 1, Open::Car(_) => self.asker().is_some(), Open::Entity(id) => g.s.world.get(id).and_then(|e| g.p.ents[e.p as usize].role).map_or(false, |r| r.asks()), _ => false } { self.move_groups(g, -n); }
        else if self.shift && self.alt_down && self.under(g) == Some(Act::Small) { self.alt_used = true; self.more.small = (self.more.small + n).clamp(-1, 2); }
        else if matches!(self.open, Open::Pedia(_)) && self.pick.is_none() && self.under(g).is_some() { self.pedia_scroll(g, -n); }
        else if matches!(self.open, Open::Stats | Open::Power(_)) { let i = self.list_side(g); self.move_list(g, i, -n); }
        else if self.open != Open::None && self.under(g).is_some() && !matches!(self.under(g), Some(Act::MapArea | Act::Quick(_) | Act::Bar(_) | Act::Do(_) | Act::OpenTech)) {}
        else if self.shift && g.s.player.tool == Tool::Paste { let l = &mut g.s.player.plans; let k = l.clips.len(); if k > 0 { l.clip = (l.clip + if up { 1 } else { k - 1 }) % k; g.say(format!("Copy {} of {k}", g.s.player.plans.clip + 1)); } }
        else if self.shift && matches!(g.s.player.tool, Tool::Print(_)) { let Tool::Print(i) = g.s.player.tool else { return }; if g.s.player.plans.leaf(i, !up) { let t = g.held_sheet().map(|s| s.1.title()).unwrap_or_default(); g.say(t); } }
        else if self.afar() { self.zoom_afar(g, up); }
        else if up { self.zoom = (self.zoom + 1).min(ZOOMS.len() - 1); } else { self.zoom = self.zoom.saturating_sub(1); }
    }
    pub fn mouse_up(&mut self, g: &mut Game, b: Mouse) {
        if std::mem::take(&mut g.s.player.still) { g.s.player.sort(); }
        self.panning = None; self.bar = None; self.moving = None; self.more.rail.drag = None; self.more.strip_grab = None; self.tag_drop(g); self.aim_drop(g);
        if let Some((t, m)) = self.card.take() { if (m.0 - self.mouse.0).abs().max((m.1 - self.mouse.1).abs()) <= 4 { let now = g.s.world.tick; let twice = self.more.tapped.map_or(false, |x| x.0 == t && now < x.1 + 30); self.more.tapped = (!twice).then_some((t, now)); self.tech = t; if self.shift && self.ctrl { self.put_first(g, t); } else if self.shift || twice { self.enqueue(g, t); } } } self.sweep = None;
        let pl = &mut g.s.player;
        match b { Mouse::Right => { pl.right = false; pl.throwing = None; } Mouse::Left => { pl.left = false; pl.last_built = None; pl.line = None; pl.planning = None; } Mouse::Middle => {} }
        pl.same_press = false;
        let Some((from, right)) = self.select else { return };
        self.aim(g);
        if right != (b == Mouse::Right) || b == Mouse::Middle { return; }
        self.select = None;
        let mut t = g.tool();
        // The other button takes the upgrade planner's rules the other way round.
        if t == Tool::Upgrade && right { t = Tool::Downgrade; }
        let a = g.s.player.aim;
        if t == Tool::Spider { let r = if self.more.chart && from == (a.0.div_euclid(T), a.1.div_euclid(T)) { (8 * T / self.map_zoom).max(2 * T) } else { 0 }; g.pick_spiders((from.0 * T - r, from.1 * T - r), (a.0 + r, a.1 + r), self.shift); return; }
        let made = g.use_tool(t, other_way(t, right, self.shift, self.ctrl), from, (a.0.div_euclid(T), a.1.div_euclid(T)));
        if let Some(pr) = made {
            // With Shift the new blueprint is in the hand at once, without its window.
            if t == Tool::NewPrint && self.shift { let id = g.s.player.plans.file(crate::sheets::Sheet::new(crate::sheets::What::Print(pr), None)); g.s.player.tool = Tool::Print(id); }
            else if t == Tool::NewPrint || (t == Tool::Copy && self.shift) { g.s.player.tool = Tool::None; self.show(Open::Draft); self.more.no_tiles = !pr.parts.is_empty() || !pr.cars.is_empty() || !pr.coaches.is_empty(); self.draft = Some(pr); self.draft_of = None; self.more.about.clear(); }
            else { g.keep_clip(pr); g.s.player.tool = Tool::Paste; }
        }
    }

    pub fn mouse_down(&mut self, g: &mut Game, b: Mouse) {
        self.aim(g);
        g.s.player.same_press = false;
        let act = self.under(g);
        self.all = false;
        if self.field.map_or(false, |f| act != Some(Act::Focus(f))) { self.leave_field(g); }
        if self.more.names.is_some() && !matches!(act, Some(Act::Own(_))) { self.more.names = None; }
        if self.bar_menu.is_some() && !matches!(act, Some(Act::SetBar(..) | Act::Bar(_))) { self.bar_menu = None; }
        if self.alt_down && self.alt_click(g, act, b) { return; }
        if self.more.chart && act == Some(Act::MapArea) && !self.plans_on_map(g) && b != Mouse::Middle && self.tag_click(g, b == Mouse::Right) { return; }
        if let Some(act) = act.filter(|a| *a != Act::MapArea || !self.plans_on_map(g)) { self.slots_grab(g, act, b); self.press(g, act, b); return; }
        let right = b == Mouse::Right;
        if b == Mouse::Middle { return; }
        let (ax, ay) = g.s.player.aim;
        let force = if self.shift { 1 + self.ctrl as u8 } else { 0 };
        let tool = g.tool();
        if tool == Tool::Artillery { if right { g.s.player.tool = Tool::None; } else { g.call_fire(ax, ay); } return; }
        if let Tool::Wire(h) = tool { if right { g.s.circuits.anchor = None; } else { g.wire_click(h, self.afar()); } return; }
        if self.vehicle_click(g, right) { return; }
        if tool.selects() { if self.select.is_none() { self.select = Some(((ax.div_euclid(T), ay.div_euclid(T)), right)); } return; }
        if let (false, Some(pr)) = (right, g.held_print().cloned()) { let c = g.print_corner(&pr); if pr.params.is_empty() { self.sweep = Some(Sweep::Stamp { first: c, last: c, force }); } self.stamp(g, pr, c, force); return; }
        if matches!(tool, Tool::Print(_)) && !right { g.say("This book is empty"); return; }
        if !right && g.paver().is_some() && (force > 0 || self.afar() || matches!(tool, Tool::Ghost(_))) { g.s.player.left = true; g.s.player.planning = Some(force); g.plan_brush(); return; }
        if !right && g.track_in_hand().is_some() { g.rail_click(self.shift, self.ctrl || self.afar()); return; }
        if !right && g.car_in_hand().is_some() && !self.ctrl && !self.shift { if self.afar() { g.say("Things can't be placed from afar"); } else { g.place_coach(); } return; }
        if self.shift && !self.ctrl && g.copy_coach(right, self.afar()) { return; }
        if let Some(c) = g.coach_under(ax, ay) { if !right && g.ghost().is_none() && !self.shift { if self.ctrl { self.quick_car(g, c, false); } else if self.afar() || g.car_near(c) { self.show(Open::Coach(c)); } else { g.say("Too far away to open: walk closer"); } return; } if right && self.ctrl { self.quick_car(g, c, true); return; } }
        let id = g.entity_under(ax, ay);
        let reach = id != 0 && self.touch(g, id);
        let kind = g.s.world.get(id).map(|e| g.p.ents[e.p as usize].kind);
        let building = g.ghost().is_some();
        // A building already there is opened or emptied as with an empty hand, unless the ghost may take its place.
        let through = force == 0 && kind.map_or(false, openable) && (self.ctrl || g.ghost_problem().is_some());
        if building && !right && !through && (force > 0 || self.afar() || matches!(tool, Tool::Ghost(_))) { g.s.player.left = true; g.s.player.last_built = None; g.s.player.planning = Some(force); g.plan_at_aim(force); return; }
        if self.afar() && !self.shift { self.click_afar(g, right); return; }
        if self.ctrl && kind.map_or(true, |k| openable(k) && k != Kind::Splitter) {
            if id == 0 || reach { self.sweep = Some(Sweep::Give { half: right, last: id, item: g.s.player.hand.get() }); if id != 0 { self.quick_transfer(g, id, right); } else { g.say("Nothing there to put items in or take them from"); } } else { g.say("Too far away to reach"); }
            return;
        }
        if id != 0 && self.shift {
            if right { let e = g.s.world.get(id).unwrap(); if kind == Some(Kind::Assembler) || kind.map_or(false, can_set) { g.s.player.copied = Some((e.p, g.settings(e))); g.say("Settings copied"); } }
            else if kind == Some(Kind::Pole) { if reach { g.strip(id); } }
            else if let Some(c) = g.s.player.copied.clone() { self.sweep = Some(Sweep::Paste { last: id }); if reach { let done = g.paste_settings(id, c.0, &c.1); g.say(if done { "Settings pasted" } else { "The copied settings do not fit this building" }); } else { g.say("Too far away to reach"); } }
            return;
        }
        if g.hand_uses() == Some(right) { g.use_hand(); g.s.player.throwing = g.s.player.hand.get().filter(|_| right); return; }
        if right && !self.afar() && (id == 0 || kind.map_or(false, |k| matches!(k, Kind::Belt | Kind::Pole))) && g.robot_near(ax, ay + T).is_some() && g.catch_robot(ax, ay + T) { return; }
        if !right && !self.afar() && id == 0 && g.s.player.hand.get().map_or(false, |i| g.p.items[i as usize].robot.is_some()) { g.release_robot(ax, ay + T); return; }
        if right { if !g.minable(ax, ay) { g.say(if World::ix(ax.div_euclid(T), ay.div_euclid(T)).map_or(false, |i| g.s.world.ore[i].n > 0 && g.s.world.ore[i].item == g.p.uranium) { "Uranium ore can't be mined by hand: it takes an electric mining drill and sulfuric acid" } else { "Nothing to mine there" }); } g.s.player.right = true; return; }
        if let (Some(k), true) = (g.corpse_under(), g.s.player.hand.n == 0) { let c = &g.s.combat.corpses[k]; let at = (c.x, c.y); if g.dist_to(at.0, at.1) <= g.p.character.reach * T { self.show(Open::Body(at.0, at.1)); } else { g.say("Too far away to open: walk closer"); } return; }
        if id == 0 && !building && self.open_ghost(g, (ax.div_euclid(T), ay.div_euclid(T))) { return; }
        if g.paving().is_some() { g.s.player.left = true; g.drag_build(); return; }
        if building && g.upgrade_too_far() { g.say("Too far away to build: walk closer"); return; }
        if building && (id == 0 || g.ghost_problem().is_none() || !kind.map_or(false, openable)) { g.s.player.left = true; g.s.player.last_built = None; g.build(false); return; }
        if kind == Some(Kind::Pole) { if reach { self.show(Open::Power(id)); } else { g.say("Too far away to open: walk closer"); } return; }
        if id != 0 && kind.map_or(false, |k| openable(k) || holds_fluid(k)) || crate::circuit_view::opens(g, id) { if reach { self.show(Open::Entity(id)); } else { g.say("Too far away to open: walk closer"); } }
        else if g.hand_uses() == Some(true) { g.say("Right-click to use this"); }
    }
    /// Open a window, or close them all.
    pub fn show(&mut self, o: Open) { self.leave_tag(); self.remember(o); self.more.ahead.clear(); self.more.shelf = 0; self.open = o; self.pick = None; self.field = None; self.all = false; self.search.clear(); self.bar_menu = None; self.only.clear(); self.rows = [0; 3]; self.limiting = false; self.asking = None; self.more.names = None; self.more.section = 0; self.more.circuit = Default::default(); let map = self.more.rail.map && matches!(o, Open::Coach(_)); self.more.rail = crate::train_ui::RailUi { map, zoom: self.more.rail.zoom, ..Default::default() }; self.more.sure = None; self.more.params = false; self.more.no_tiles = false; self.more.no_mods = false; self.more.no_cars = false; if o != Open::Answers { self.more.asking = None; } if o != Open::World { self.more.making = None; self.more.glimpse = None; } }

    pub fn press(&mut self, g: &mut Game, act: Act, b: Mouse) {
        let right = b == Mouse::Right;
        if let (Mouse::Middle, Act::Rail(a)) = (b, act) { self.rail_press(g, a, b); return; }
        if let Act::Car(part) = act { self.car_press(g, part, b); return; }
        if b == Mouse::Middle { if let Act::Quick(i) = act { let k = self.shown_bar(i / 10) * 10 + i % 10; g.s.player.quick[k] = g.s.player.quick[k].is_none().then(|| g.s.player.hand.get().map(Link::Item)).flatten(); } if let Act::Inv(i) = act { self.keep_slot(g, i); } return; }
        let p = g.p.clone();
        match act {
            Act::Menu(crate::menu::Menu::Key(i)) => self.key_press(i, right), Act::Menu(m) => self.menu_press(g, m),
            Act::Strip(a) => self.strip_press(a),
            Act::HelpPage(k) => self.more.help = k,
            Act::Panel | Act::Look(_) | Act::Rack | Act::Alarm | Act::Followers => {}
            Act::Body(i) => if let Open::Body(x, y) = self.open { g.body_click((x, y), i, right, self.shift, self.ctrl); if g.body_at((x, y)).is_none() { self.show(Open::None); } },
            Act::Alert(a, i) => self.alert_click(g, a, i, right),
            Act::AlertOn(a) => g.s.alerts.off ^= 1 << a as u8,
            Act::Armor if right && g.s.garage.suit.w > 0 && g.s.player.armor.n > 0 => self.show(Open::Grid(crate::equipment::GridOf::Suit)),
            Act::Armor => g.armor_click(self.shift || self.ctrl),
            Act::Gun(i) | Act::Ammo(i) => g.rack_click(i, matches!(act, Act::Gun(_)), self.shift || self.ctrl),
            Act::Title => self.moving = Some(self.mouse),
            Act::Close if self.more.rail.menu.is_some() => self.shut_menu(),
            Act::Circuit(d) => self.circuit_press(g, d, right),
            Act::Focus(Field::Circuit(t)) => self.circuit_focus(g, t),
            Act::Close if matches!(self.open, Open::Tag(_)) && self.pick.is_none() => self.tag_done(g, false),
            Act::Close => if self.more.circuit.want.is_some() { self.circuit_close(); } else if self.pick.is_some() { self.pick = None; self.search.clear(); } else { self.show(Open::None); },
            Act::MapArea if (self.ctrl || self.shift) && g.helm().is_some() => { let t = g.helm().and_then(|c| g.car_at(c)).map(|x| x.0.id); let (x, y) = crate::view::map_tile(g, self, self.mouse); if let Some(t) = t { self.map_order(g, t, (x * T + T / 2, y * T + T / 2)); } }
            Act::MapArea if self.map_click(g, right) => {}
            Act::MapArea if !right && self.map_pick(g) => {}
            Act::Small => { let (x, y) = (self.small_tiles(self.mouse.0 - (self.w - 111)), self.small_tiles(self.mouse.1 - 109)); if !self.afar() { self.toggle_map(g); } self.more.far = Some((g.s.player.x + x * T, g.s.player.y + y * T)); }
            Act::MapArea | Act::TechArea => self.panning = Some(self.mouse),
            Act::TechBar(down) => { self.panning = Some(self.mouse); self.bar = Some(down); }
            Act::OpenTech => self.toggle(g, Open::Tech),
            Act::Tech(t) => { self.panning = Some(self.mouse); self.card = Some((t, self.mouse)); }
            Act::StartResearch(t) => self.enqueue(g, t),
            Act::Unqueue(t) => if right { g.dequeue(t); } else { self.tech = t; },
            Act::Recipe(r) => { let n = if self.shift { 5000 } else if right { 5 } else { 1 }; g.craft(r, n); }
            Act::Job(i) => { if self.shift { let Some(what) = g.s.player.jobs.get(i).map(|j| j.recipe) else { return }; let mut k = i; while g.s.player.jobs.get(k).map_or(false, |j| j.recipe == what) { g.cancel_job(k); if k == 0 { break; } k -= 1; } } else { for k in 0..if right { 5 } else { 1 } { if i >= k { g.cancel_job(i - k); } } } }
            Act::Quick(i) => {
                let k = self.shown_bar(i / 10) * 10 + i % 10;
                let held = match g.s.player.tool { Tool::None => g.s.player.hand.get().map(Link::Item), Tool::Ghost(i) => Some(Link::Item(i)), t => Some(Link::Tool(t)) };
                match (g.s.player.quick[k], held) {
                    (Some(l), _) => self.take(g, l, right),
                    (None, Some(Link::Tool(Tool::Spider))) if !g.s.garage.picked.is_empty() => { let n = g.store_remote(); g.s.player.quick[k] = Some(Link::Spiders(n)); }
                    (None, Some(l)) if !matches!(l, Link::Tool(Tool::Paste)) => g.s.player.quick[k] = Some(l),
                    (None, None) => { self.pick = Some(Pick::Quick(k)); self.search.clear(); }
                    _ => {}
                }
            }
            Act::Bar(i) => self.bar_menu = if self.bar_menu == Some(i) { None } else { Some(i) },
            Act::SetBar(i, k) => { self.set_bar(i, k); self.bar_menu = None; }
            Act::Do(k) => self.shortcut(g, k, right),
            Act::Tab(k) => { if self.open == Open::Stats { self.stat_tab = k; self.only.clear(); self.rows = [0; 3]; } else { self.tab = k; self.more.shelf = 0; self.search.clear(); } }
            Act::Span(k) => { self.span = k; self.rows = [0; 3]; }
            Act::ListBar(i) => self.jump_list(g, i),
            Act::Focus(Field::Name) if matches!(self.open, Open::Car(_)) => { if let Open::Car(id) = self.open { if let Some(c) = g.car(id) { self.search = c.name.clone(); } } self.field = Some(Field::Name); if right { self.search.clear(); } }
            Act::Focus(Field::Berth) => if let Open::Entity(id) = self.open { self.search = g.s.world.get(id).map_or(String::new(), |e| e.setup.berth_name.clone()); self.field = Some(Field::Berth); self.all = !self.search.is_empty(); },
            Act::Focus(Field::Exchange) => { self.search = self.exchange_text(); self.field = Some(Field::Exchange); self.all = true; }
            Act::Focus(f @ (Field::Seed | Field::File)) => { self.search = if f == Field::File { self.more.file.clone() } else { self.more.making.as_ref().map_or(String::new(), |m| m.seed.to_string()) }; self.field = Some(f); self.all = !self.search.is_empty(); }
            Act::Focus(Field::Amount) => if let Some(k) = self.asking { self.ask_click(g, self.more.section, k, false); },
            Act::Focus(Field::Most) => { let most = self.asker().zip(self.asking).and_then(|(w, k)| g.sections(w).get(self.more.section)?.asks.get(k)?.max); self.search = most.map_or(String::new(), |m| m.to_string()); self.field = Some(Field::Most); self.all = most.is_some(); }
            Act::Focus(Field::Group(k)) => { if self.field != Some(Field::Group(k)) { self.search = self.asker().and_then(|w| g.sections(w).get(k).map(|s| s.name.clone())).unwrap_or_default(); self.field = Some(Field::Group(k)); self.all = !self.search.is_empty(); } }
            Act::Focus(Field::Times(k)) => { if self.field != Some(Field::Times(k)) { self.leave_field(g); self.search = self.asker().and_then(|w| g.sections(w).get(k).map(|s| crate::personal::times_text(s.times))).unwrap_or_default(); self.field = Some(Field::Times(k)); self.all = true; } }
            Act::Rail(a) => self.rail_press(g, a, b),
            Act::Focus(Field::Rail(b)) => { self.rail_focus(g, b); if right { self.search.clear(); } }
            Act::Own(o) => self.own_press(g, o, right),
            Act::Focus(Field::About) => { if self.field != Some(Field::About) { if let Some(i) = self.opened() { self.more.about = g.s.player.plans.shelf.get(&i).map_or(String::new(), |s| s.notes.clone()); } } self.field = Some(Field::About); self.all = false; if right { self.more.about.clear(); self.typed(g); } }
            Act::Focus(f) if self.text_of(g, f).is_some() => { if self.field != Some(f) { self.search = self.text_of(g, f).unwrap(); self.all = !self.search.is_empty(); } self.field = Some(f); if right { self.search.clear(); self.typed(g); } }
            Act::Focus(f) => { self.field = Some(f); if right { self.text_mut().clear(); } }
            Act::Only(i) => if let Some(k) = self.only.iter().position(|x| *x == i) { self.only.remove(k); } else { self.only.push(i); },
            Act::AllLines => self.only.clear(),
            Act::Shelf(most) => { if let Some((r, _)) = self.scene(g).iter().filter_map(|e| e.target()).find(|t| matches!(t.1, Act::Shelf(_))) { if self.mouse.0 >= r.x + r.w - 13 { self.more.shelf = ((self.mouse.1 - r.y) * (most + 1) / r.h.max(1)).clamp(0, most); } } }
            Act::Find(k) => if let Some(f) = self.more.finding.as_ref().and_then(|l| l.get(k)).cloned() { let t = self.search.clone(); self.look_at(g, f.at.0, f.at.1); self.search = t; },
            Act::TagDone => self.tag_done(g, true),
            Act::Layer(k) => self.more.layers_off ^= 1 << k,
            Act::Pin(k) => self.pin_click(g, k, right),
            Act::TagIcon => if let Open::Tag(i) = self.open { if right { if let Some(t) = g.s.player.notes.tags.get_mut(&i) { t.icon = None; } } else { self.pick = Some(Pick::Tag); self.search.clear(); } },
            Act::TagGone => if let Open::Tag(i) = self.open { g.s.player.notes.tags.remove(&i); self.show(Open::None); },
            Act::Net(n) => self.more.net = Some(n), Act::NetShow => self.net_go(g),
            Act::Pedia(t) => self.pedia_press(g, t), Act::PediaTree(t) => { self.tech = t; self.show(Open::Tech); self.show_tech(&p); }
            Act::Choose(i) => { let e = p.items[i as usize].place; match self.pick {
                Some(Pick::Quick(k)) => g.s.player.quick[k] = Some(Link::Item(i)),
                Some(Pick::Only(k)) if k >= 100 => { let l = &mut g.decon_of(self.more.planner).tiles; if !l.contains(&i) { if k - 100 < l.len() { l[k - 100] = i; } else { l.push(i); } } }
                Some(Pick::Only(k)) if g.make(i).is_some() || crate::trains::car_kind(&g.p, i).is_some() => { let d = g.decon_of(self.more.planner); if !d.cars.contains(&i) { if let Some(c) = k.checked_sub(d.only.len()).and_then(|k| d.cars.get_mut(k)) { *c = i; } else { d.cars.push(i); } } }
                Some(Pick::Only(k)) => if let Some(e) = e { let l = &mut g.decon_of(self.more.planner).only; if k < l.len() { l[k] = e; } else { l.push(e); } },
                Some(Pick::From(k)) => {
                    let to = e.and_then(|e| better(&p, e)).and_then(|e| p.ents[e as usize].item);
                    let l = g.pairs_of(self.more.planner);
                    // Between modules the other half, the machine and the number stay.
                    let old = l.get(k).copied().filter(|r| r.modules(&p) && p.items[i as usize].module.is_some() && r.to != Some(i)).unwrap_or_default();
                    let new = crate::sheets::Rule { from: Some(i), to: to.or(old.to), ..old };
                    if k < l.len() { l[k] = new; } else { l.push(new); }
                }
                Some(Pick::To(k)) => { let l = g.pairs_of(self.more.planner); if let Some(r) = l.get_mut(k) { r.to = Some(i); } else { l.push(crate::sheets::Rule { to: Some(i), ..Default::default() }); } }
                Some(Pick::Host(k)) => { if let Some(r) = g.pairs_of(self.more.planner).get_mut(k) { r.only = e; } }
                Some(Pick::Set(k)) => if let Open::Entity(id) = self.open {
                    let one = g.s.world.get(id).map_or(false, |e| p.ents[e.p as usize].kind == Kind::Splitter);
                    g.adjust(id, |s| { if one && s.prio[1] == 0 { s.prio[1] = -1; } s.filters.retain(|x| *x != i); if k < s.filters.len() { s.filters[k] = i; } else { s.filters.push(i); } });
                },
                Some(Pick::Ask) => return self.ask_for(g, i),
                Some(Pick::Slot(k)) => { g.s.player.notes.only.insert(k, i); g.s.player.sort(); }
                Some(Pick::Tag) => if let Open::Tag(k) = self.open { if let Some(t) = g.s.player.notes.tags.get_mut(&k) { t.icon = Some(i); } },
                Some(Pick::Trunk(k)) => if let Open::Car(id) = self.open { if let Some(c) = g.car_mut(id) { c.kept.insert(k as u16, i); } },
                Some(Pick::Prey(_)) | None => {}
            } self.pick = None; self.search.clear(); }
            Act::Take(i) => self.sheet_click(g, i, right),
            Act::Lib(a) => self.lib_press(g, a, right),
            Act::SaveDraft => if let Some(mut d) = self.trimmed(&g.p) {
                self.draft = None;
                let l = &mut g.s.player.plans;
                if d.name.trim().is_empty() { d.name = format!("Blueprint {}", l.shelf.values().filter(|s| s.kind() == 0).count() + 1); }
                let i = match self.draft_of.filter(|i| l.shelf.contains_key(i)) { Some(i) => { l.shelf.get_mut(&i).unwrap().what = What::Print(d); i } None => l.file(Sheet::new(What::Print(d), None)) };
                if let Some(s) = l.shelf.get_mut(&i) { s.notes = self.more.about.trim().into(); }
                self.take(g, Link::Tool(Tool::Print(i)), false); self.show(Open::None);
            },
            Act::DropDraft => { if let Some(i) = self.draft_of { let gone = g.s.player.plans.throw(i); self.unpin(g, &gone); g.burn_papers(); } self.draft = None; self.show(Open::Library); }
            Act::UpgradeDraft => if let Some(d) = &mut self.draft { g.upgrade_print(d); },
            Act::Rule(k, to) => { let l = g.pairs_of(self.more.planner); if right { if to && l.get(k).map_or(false, |r| r.from.is_some()) { l[k].to = None; } else if k < l.len() { l.remove(k); } } else { self.pick = Some(if to { Pick::To(k) } else { Pick::From(k) }); self.search.clear(); } }
            Act::Host(k) => if right { if let Some(r) = g.pairs_of(self.more.planner).get_mut(k) { r.only = None; } } else { self.pick = Some(Pick::Host(k)); self.search.clear(); },
            Act::Most(k, d) => if let Some(r) = g.pairs_of(self.more.planner).get_mut(k) { r.most = (r.most as i8 + d).clamp(0, 4) as u8; },
            Act::Filter(k) => if right { let d = g.decon_of(self.more.planner); if k >= 100 { if k - 100 < d.tiles.len() { d.tiles.remove(k - 100); } } else if k < d.only.len() { d.only.remove(k); } else if k - d.only.len() < d.cars.len() { let n = d.only.len(); d.cars.remove(k - n); } } else { self.pick = Some(Pick::Only(k)); self.search.clear(); },
            Act::DraftIcon(k) => if right { if let Some(d) = &mut self.draft { if k < d.icons.len() { d.icons.remove(k); } } } else { self.open_menu(crate::train_ui::Menu::Picture(k)); },
            Act::Wild => g.decon_of(self.more.planner).wild ^= true,
            Act::Pick(r) => if let Open::Entity(id) = self.open { if self.held_back(g, id) { return; } set_recipe(g, id, r); self.search.clear(); self.field = None; self.all = false; },
            Act::Aim(k) => self.aim_press(g, k, right), Act::Prey(q) => self.prey_choose(g, q),
            Act::AimOnly => if let Open::Entity(id) = self.open { g.adjust(id, |s| s.only_targets = !s.only_targets); },
            Act::Sieve(k) => if let Open::Entity(id) = self.open {
                let held = g.s.player.hand.get();
                if right { g.adjust(id, |s| if k < s.filters.len() { s.filters.remove(k); }); } else { self.pick = Some(Pick::Set(k)); self.search.clear(); if let Some(i) = held { self.press(g, Act::Choose(i), b); } }
            },
            Act::Ask(k, i) => self.ask_click(g, k, i, right),
            Act::AskMore(n) => self.ask_more(g, n),
            Act::Buffers => if let Open::Entity(id) = self.open { g.adjust(id, |s| s.from_buffers = !s.from_buffers); },
            Act::Rid => if let Open::Entity(id) = self.open { g.adjust(id, |s| s.trash = !s.trash); },
            Act::Except(on) => if let Open::Entity(id) = self.open { g.adjust(id, |s| s.except = on); },
            Act::Side(io, to) => if let Open::Entity(id) = self.open { g.adjust(id, |s| { s.prio[io] = to; if io == 1 && to == 0 { s.filters.clear(); } }); },
            Act::Berth(k, d) => if let Open::Entity(id) = self.open { g.adjust(id, |s| s.berths[k] = (s.berths[k] as i32 + d).clamp(0, 350) as u16); g.share_berths(id); },
            Act::Hand(d) => if let Open::Entity(id) = self.open { let most = g.s.world.get(id).map_or(1, |e| g.hand_size(&p.ents[e.p as usize])) as i32; g.adjust(id, |s| { let now = if s.hand == 0 { most } else { s.hand as i32 }; let to = (now + d as i32).clamp(1, most); s.hand = if to == most { 0 } else { to as u8 }; }); },
            Act::Flush => if let Open::Entity(id) = self.open { g.flush(id); },
            Act::Limit => if let Open::Entity(id) = self.open { if self.limiting || right { g.adjust(id, |s| s.limit = None); self.limiting = false; } else { self.limiting = true; } },
            Act::Ent(SlotRef::Slot(i)) if self.limiting => if let Open::Entity(id) = self.open { g.adjust(id, |s| s.limit = Some(i as u16)); self.limiting = false; },
            Act::Auto => if let Open::Entity(id) = self.open { g.adjust(id, |s| s.auto = !s.auto); },
            Act::Launch => if let Open::Entity(id) = self.open { if g.launch(id) && g.s.stats.rockets == 1 { self.won = g.s.world.tick; self.show(Open::None); } },
            Act::ClearRecipe => if let Open::Entity(id) = self.open { if self.held_back(g, id) { return; } clear_recipe(g, id); },
            Act::Inv(i) if self.trash_in(g, i, right) => {}
            Act::Inv(i) if self.inventory_press(g, i, right) => {}
            Act::Inv(i) => {
                let s = g.s.player.inv.get(i).copied().unwrap_or_default();
                if let Some(now) = self.paper_click(g, s, right) { if now != s { g.s.player.stow(&p, now); } return; }
                g.s.player.tool = Tool::None;
                if let (Open::Coach(id), true) = (self.open, (s.n > 0 && self.shift) || self.ctrl) { self.give_car(g, id, s, right); return; }
                if let (Open::Entity(id), true) = (self.open, self.shift || self.ctrl) { if !g.in_reach(id) { g.say("Too far away to put things in"); return; } }
                // An empty slot stands for everything carried.
                if s.n == 0 && self.ctrl { if let Open::Entity(id) = self.open { for s in g.s.player.inv.clone() { if s.n > 0 { let k = g.hand_in(id, s.some(if right { (s.n + 1) / 2 } else { s.n })); g.s.player.take(s.item, k); } } } return; }
                if s.n > 0 && (self.shift || self.ctrl) {
                    if let Open::Entity(id) = self.open {
                        let n = if self.ctrl { g.s.player.count(s.item) } else { s.n };
                        let n = if right { (n + 1) / 2 } else { n };
                        let got = g.s.player.draw(s.item, n);
                        let k = g.hand_in(id, got);
                        if k < got.n { g.s.player.stow(&p, got.some(got.n - k)); }
                        if k == 0 { let why = g.why_not(id, s.item); g.say(why); }
                    } else { let k = g.arm(s.item, s.n); if k == 0 { if g.p.combat.gun_of[s.item as usize].is_some() { g.say("All three gun slots are full"); } else if let Some(a) = g.p.combat.ammo_of[s.item as usize] { let has = g.s.player.guns.iter().any(|w| w.get().and_then(|w| g.p.combat.gun_of[w as usize]).map_or(false, |w| w.fits == a.fits)); g.say(if has { "The gun for that is loaded already" } else { "You have no gun in a slot that takes that" }); } } }
                    return;
                }
                let h = g.s.player.hand;
                if h.n > 0 { if right { if g.s.player.stow(&p, h.some(1)) == 1 { g.s.player.hand.n -= 1; } } else { g.put_hand_away(); if s.n > 0 && s.item != h.item && g.s.player.hand.n == 0 { let at = g.s.player.inv.iter().position(|x| x.n > 0 && x.item == s.item).unwrap_or(i); g.s.player.pick_up(at, s.item, s.n); } } }
                else if s.n > 0 { let k = if right { (s.n + 1) / 2 } else { s.n }; g.s.player.pick_up(i, s.item, k); }
            }
            Act::Ent(r) => if let Open::Entity(id) = self.open { self.entity_slot(g, id, r, right); },
            Act::Car(_) => {}
        }
    }

    fn entity_slot(&mut self, g: &mut Game, id: u32, r: SlotRef, right: bool) {
        if self.on_ghost() { return self.ghost_slot(g, r); }
        let p = g.p.clone();
        if !g.in_reach(id) { if self.afar() && self.touch(g, id) { g.order_slot(id, r, right); } else { g.say("Too far away to reach"); } return; }
        if let SlotRef::Mod(i) = r {
            let here = g.s.world.get(id).map_or(Stack::default(), |e| e.mods[i]);
            let h = g.s.player.hand;
            if here.n > 0 && (h.n == 0 || self.shift || self.ctrl) { if self.shift || self.ctrl { if g.s.player.add(&p, here.item, 1) == 0 { return; } } else { g.s.player.hand = here; } g.s.world.get_mut(id).unwrap().mods[i] = Stack::default(); g.s.world.version += 1; }
            // One module for another: the old one comes into the hand if that is empty now, else into the inventory.
            else if h.n > 0 && here.n > 0 && here.item != h.item {
                g.s.world.get_mut(id).unwrap().mods[i] = Stack::default();
                if g.insert(id, h.item, 1, true) == 0 { g.s.world.get_mut(id).unwrap().mods[i] = here; g.say(format!("{} does not go in there", p.items[h.item as usize].name)); return; }
                g.s.player.hand.n -= 1; g.s.world.version += 1;
                if g.s.player.hand.n == 0 { g.s.player.hand = here; } else { g.hand_over(here); }
            }
            else if h.n > 0 && here.n == 0 { let k = g.insert(id, h.item, 1, true); g.s.player.hand.n -= k; if k == 0 { g.say(format!("{} does not go in there", p.items[h.item as usize].name)); } }
            return;
        }
        if let SlotRef::Slot(i) = r { if g.s.world.get(id).map_or(false, |e| matches!(p.ents[e.p as usize].kind, Kind::Chest | Kind::Pad)) {
            let here = g.s.world.get(id).unwrap().slots[i];
            if let Some(now) = self.paper_click(g, here, right) { g.s.world.get_mut(id).unwrap().slots[i] = now; return; }
        } }
        let Some(e) = g.s.world.get_mut(id) else { return };
        let s = match r { SlotRef::Slot(i) => &mut e.slots[i], SlotRef::Out(i) => &mut e.out[i], SlotRef::Fuel => &mut e.fuel, SlotRef::Mod(_) => return };
        let here = *s;
        g.s.player.tool = Tool::None;
        let some = |n: u32| if right { (n + 1) / 2 } else { n };
        if self.ctrl { for t in e.slots.iter_mut().chain(e.out.iter_mut()).chain([&mut e.fuel]) { if t.n > 0 && (here.n == 0 || t.item == here.item) { let k = g.s.player.stow(&p, t.some(some(t.n))); t.n -= k; } } return; }
        if here.n > 0 && self.shift { let k = g.s.player.stow(&p, here.some(some(here.n))); s.n -= k; return; }
        let h = g.s.player.hand;
        if h.n == 0 { if here.n > 0 { let k = if right { (here.n + 1) / 2 } else { here.n }; s.n -= k; g.s.player.hand = here.some(k); } return; }
        if matches!(r, SlotRef::Out(_)) { if here.n > 0 && here.item == h.item { let k = here.n.min(p.stack(h.item).saturating_sub(h.n)); s.n -= k; g.s.player.hand.n += k; } return; }
        let k = if right { 1 } else { h.n };
        let chest = matches!(p.ents[e.p as usize].kind, Kind::Chest | Kind::Pad);
        let done = if chest { if here.n == 0 || here.item == h.item { let k = k.min(p.stack(h.item) - here.n.min(p.stack(h.item))); s.pour(h, k); k } else { if !right { *s = h; g.s.player.hand = here; } return; } } else { g.insert_worn(id, h.some(k), true) };
        g.s.player.hand.n -= done;
        // Another ore or fuel changes places with what is there.
        if done == 0 && !right && here.n > 0 && here.item != h.item && matches!(r, SlotRef::Slot(_) | SlotRef::Fuel) {
            let put = |g: &mut Game, s: Stack| { let e = g.s.world.get_mut(id).unwrap(); match r { SlotRef::Slot(i) => e.slots[i] = s, _ => e.fuel = s } };
            put(g, Stack::default());
            let k = g.insert_worn(id, h, true);
            if k == h.n { g.s.player.hand = here; return; }
            put(g, here);
        }
        if done == 0 { let why = g.why_not(id, h.item); g.say(why); }
    }

    /// Ctrl+click on a building: hand over what is held, or take what is ready.
    fn quick_transfer(&mut self, g: &mut Game, id: u32, half: bool) {
        let p = g.p.clone();
        let h = g.s.player.hand;
        if h.n > 0 {
            let n = if half { (h.n + 1) / 2 } else { h.n };
            let k = g.hand_in(id, h.some(n));
            g.s.player.hand.n -= k;
            g.refill_hand(h.item);
            g.s.player.spent = (g.s.player.hand.n == 0).then_some((g.s.player.aim, g.s.world.tick));
            let (item, into) = (&p.items[h.item as usize].name, g.s.world.get(id).map_or("", |e| p.ents[e.p as usize].name.as_str()).to_lowercase());
            let left = g.s.player.hand.n + g.s.player.count(h.item);
            let line = if k > 0 { format!("Put {k} {} in the {into}, {left} left", item.to_lowercase()) } else { g.why_not(id, h.item) };
            g.say(line);
            return;
        }
        let e = g.s.world.get_mut(id).unwrap();
        let mut got: Vec<(Id, u32)> = vec![];
        for s in if e.out.is_empty() { e.slots.iter_mut() } else { e.out.iter_mut() } { if s.n > 0 { let n = if half { (s.n + 1) / 2 } else { s.n }; let k = g.s.player.stow(&p, s.some(n)); s.n -= k; if k > 0 { match got.iter_mut().find(|t| t.0 == s.item) { Some(t) => t.1 += k, None => got.push((s.item, k)) } } } }
        // What burns fuel and makes nothing to hold gives up its fuel instead, as a pair of coal drills feeding each other.
        let q = &p.ents[e.p as usize];
        if got.is_empty() && e.fuel.n > 0 && matches!(q.kind, Kind::Drill | Kind::Boiler | Kind::Inserter | Kind::Reactor) { let i = e.fuel.item; let n = if half { (e.fuel.n + 1) / 2 } else { e.fuel.n }; let k = g.s.player.add(&p, i, n); e.fuel.n -= k; if k > 0 { got.push((i, k)); } }
        if got.is_empty() {
            let n = q.name.to_lowercase();
            let some = if e.out.is_empty() { &e.slots } else { &e.out }.iter().any(|s| s.n > 0);
            g.say(if some { format!("Inventory is full: nothing taken from the {n}") } else { format!("Nothing to take from the {n}") }); return;
        }
        let have = g.stock();
        g.say(format!("Took {}", got.iter().map(|(i, k)| format!("{k} {} (now {})", p.items[*i as usize].name.to_lowercase(), have[*i as usize])).collect::<Vec<_>>().join(", ")));
    }

    /// Queue a technology, with whatever it still needs before it.
    fn enqueue(&mut self, g: &mut Game, t: usize) {
        let list = g.needed(t);
        if let Some(k) = list.iter().find(|k| g.p.techs[**k].trigger.is_some()) { let x = &g.p.techs[*k]; let (i, n) = x.trigger.unwrap(); g.say(format!("{} comes first: make {} {}", x.name, n, g.p.items[i as usize].name.to_lowercase())); return; }
        // What does not fit is left for later: the first of what has to come before it is queued.
        let room = 7usize.saturating_sub(g.s.player.plans.queue.len());
        if room == 0 { g.say("The research queue is full: it holds 7"); return; }
        if list.len() > room { let n = &g.tech_name(t); let m = format!("Queued the first {room} of {} on the way to {n}: the queue holds 7", list.len()); g.say(m); }
        g.s.player.plans.queue.extend(list.into_iter().take(room));
    }
    /// Research a technology next, after whatever it still needs. The rest of the queue moves back.
    fn put_first(&mut self, g: &mut Game, t: usize) {
        if g.research_ruled() { g.say("A lab on a circuit network chooses the research"); return; }
        let old = std::mem::take(&mut g.s.player.plans.queue);
        let mut q = g.needed(t);
        if q.is_empty() || q.iter().any(|k| g.p.techs[*k].trigger.is_some()) { g.s.player.plans.queue = old; self.enqueue(g, t); return; }
        let name = &g.tech_name(t);
        let mut m = if q.len() > 1 { format!("{name} comes first now, after the {} it needs", q.len() - 1) } else { format!("{name} comes first now") };
        q.extend(old.into_iter().filter(|k| !q.contains(k)).collect::<Vec<_>>());
        if q.len() > 7 { m += &format!(". The queue holds 7: {} dropped off its end", q.len() - 7); q.truncate(7); }
        g.say(m);
        g.s.research.current = q.first().copied();
        g.s.player.plans.queue = q;
    }
    fn toggle(&mut self, g: &Game, o: Open) { if o == Open::Tech { if let Some(t) = g.s.research.current { if self.open != o { self.tech = t; self.show_tech(&g.p); } } } let to = if self.open == o { Open::None } else { o }; self.show(to); }
    /// How many quickbars are on screen, and which of the ten each place shows.
    pub fn quickbars(&self) -> usize { if self.more.rows == 0 { 2 } else { self.more.rows as usize } }
    pub fn shown_bar(&self, i: usize) -> usize { if i < 2 { self.bars[i] } else { self.more.bars[i - 2] } }
    fn put_bar(&mut self, i: usize, k: usize) { if i < 2 { self.bars[i] = k; } else { self.more.bars[i - 2] = k; } }
    fn set_bar(&mut self, i: usize, k: usize) { let was = self.shown_bar(i); if let Some(j) = (0..self.quickbars()).find(|j| *j != i && self.shown_bar(*j) == k) { self.put_bar(j, was); } self.put_bar(i, k); }
    /// Show more or fewer quickbars; new ones are the first that are not on screen yet.
    pub fn set_quickbars(&mut self, n: usize) { for b in self.quickbars()..n { let k = (0..10).find(|k| (0..b).all(|j| self.shown_bar(j) != *k)).unwrap(); self.put_bar(b, k); } self.more.rows = n as u8; }
    /// Take what a quickbar slot stands for: the item, a ghost of it if there is none, or a planning tool.
    pub fn take(&mut self, g: &mut Game, l: Link, half: bool) {
        match l {
            Link::Item(i) if half && g.p.paper(i).map_or(false, |k| g.s.player.plans.shelf.contains_key(&k)) => { let k = g.p.paper(i).unwrap(); self.open_sheet(g, k); }
            Link::Item(i) => {
                let name = g.p.items[i as usize].name.to_lowercase();
                if g.s.player.count(i) == 0 && g.s.player.hand.get() != Some(i) {
                    if self.afar() || self.option(1) && { let k = &g.p.items[i as usize]; k.place.is_some() || k.floor > 0 || k.fills || k.vehicle.is_some() } { self.hold(g, Tool::Ghost(i)); } else { g.say(format!("You have no {name}")); }
                    return;
                }
                g.grab(i);
                if half && g.s.player.hand.n > 1 { let k = g.s.player.hand.n / 2; let some = g.s.player.hand.some(k); g.s.player.hand.n -= g.s.player.stow(&g.p.clone(), some); }
            }
            Link::Spiders(n) => { let v = g.remote(n); if v.is_empty() { g.say("The spidertrons of this remote are gone"); } self.hold(g, Tool::Spider); g.s.garage.picked = v; }
            Link::Tool(Tool::Print(i)) if half => self.open_sheet(g, i),
            Link::Tool(t) => if half { match t { Tool::Decon => self.planners(false), Tool::Upgrade => self.planners(true), _ => {} } } else { self.hold(g, t); },
        }
    }
    /// Empty the hand and carry a planning tool instead.
    pub fn hold(&mut self, g: &mut Game, t: Tool) { g.put_hand_away(); self.select = None; if g.s.player.hand.n == 0 { g.s.player.tool = t; } }
    pub fn shortcut(&mut self, g: &mut Game, k: Glyph, right: bool) {
        let tool = |ui: &mut Ui, g: &mut Game, t: Tool| { if g.s.player.tool == t { g.s.player.tool = Tool::None; } else { ui.show(Open::None); ui.hold(g, t); } };
        match k {
            Glyph::Import => self.lib_press(g, crate::library::Lib::Import, false), Glyph::Book => { self.show(Open::Library); self.lib_press(g, crate::library::Lib::NewBook, false); } Glyph::Logi => self.alt_key(g, "l"),
            Glyph::RedWire => self.take_wire(g, crate::circuits::Hue::Red), Glyph::GreenWire => self.take_wire(g, crate::circuits::Hue::Green), Glyph::CopperWire => self.take_wire(g, crate::circuits::Hue::Copper), Glyph::Circuit | Glyph::Robots => {}
            Glyph::Undo => g.undo(), Glyph::Redo => g.redo(), Glyph::Info => self.alt = !self.alt,
            Glyph::Copy => tool(self, g, Tool::Copy), Glyph::Cut => tool(self, g, Tool::Cut), Glyph::Print => tool(self, g, Tool::NewPrint),
            Glyph::Paste => if g.s.player.plans.clips.is_empty() { g.say("Nothing copied yet") } else { tool(self, g, Tool::Paste) },
            Glyph::Decon => if right { self.planners(false); } else { tool(self, g, Tool::Decon) }, Glyph::Upgrade => if right { self.planners(true); } else { tool(self, g, Tool::Upgrade) },
            Glyph::Library => self.toggle(g, Open::Library), Glyph::Tech => self.toggle(g, Open::Tech), Glyph::Stats => self.toggle(g, Open::Stats), Glyph::Map => self.toggle_map(g), Glyph::Help => self.toggle(g, Open::Help),
            Glyph::Alerts => self.more.alerts = !self.more.alerts,
            // The remote also works on the map, so that stays open.
            Glyph::Artillery => if g.has_artillery() { if g.s.player.tool == Tool::Artillery { g.s.player.tool = Tool::None; } else { self.show(Open::None); self.hold(g, Tool::Artillery); } } else { g.say("Artillery has to be researched first") },
            Glyph::Trash => {}
            Glyph::Legs | Glyph::Port | Glyph::Spider | Glyph::Zap => self.vehicle_shortcut(g, k),
        }
    }
    /// The planner of the shortcut bar.
    fn planners(&mut self, up: bool) { self.show(Open::Planner(up)); self.more.planner = None; }
    fn text_mut(&mut self) -> &mut String { match self.field { Some(Field::Circuit(crate::circuit_view::Text::Num)) => return &mut self.more.circuit.num, Some(Field::Circuit(_)) => return &mut self.more.circuit.text, _ => {} } if self.field == Some(Field::Text) { return &mut self.more.text; } if self.field == Some(Field::About) { return &mut self.more.about; } if self.field == Some(Field::Name) && !matches!(self.open, Open::Car(_)) { if let Some(d) = &mut self.draft { return &mut d.name; } } &mut self.search }

    pub fn key_released(&mut self, g: &mut Game, k: &str) {
        match k {
            "w" | "a" | "s" | "d" if std::mem::take(&mut self.more.keys[match k { "w" => 0, "d" => 1, "s" => 2, _ => 3 }]) => {}
            "w" => { g.s.player.keys[0] = false; g.let_go_of_brake(); } "d" => g.s.player.keys[1] = false, "s" => { g.s.player.keys[2] = false; g.let_go_of_brake(); } "a" => g.s.player.keys[3] = false, "f" => g.s.player.picking = false,
            "shift" => self.shift = false, "space" => g.s.player.trigger = None, "ctrl" => self.ctrl = false,
            "alt" => { self.alt_down = false; if !self.alt_used { self.alt = !self.alt; } }
            _ => {}
        }
    }
    pub fn key_pressed(&mut self, g: &mut Game, k: &str) {
        self.aim(g);
        match k { "shift" => { self.shift = true; return; } "ctrl" => { self.ctrl = true; return; } "alt" => { self.alt_down = true; self.alt_used = false; return; } _ => {} }
        g.s.player.same_press = false;
        // Anything but a digit ends the typing of a number and does what it always does.
        // Sums are typed in most boxes for numbers: digits, the signs of arithmetic, and k, M and G behind a number.
        let begun = !self.all && !self.text_mut().is_empty();
        let sums = { let c = if self.shift && k.len() == 1 { shifted(k) } else { k.to_string() }; k.len() == 1 && c.len() == 1 && (c.as_bytes()[0].is_ascii_digit() || "+-*/().^".contains(c.as_str()) || begun && matches!(k, "k" | "m" | "g")) };
        if let (Some(Field::Times(_)), false, false) = (self.field, self.ctrl, sums || matches!(k, "enter" | "escape" | "tab" | "backspace" | "delete")) { self.leave_field(g); }
        if matches!(self.field, Some(Field::Amount | Field::Most)) && sums {}
        else if matches!(self.field, Some(Field::Amount | Field::Most | Field::Seed)) && !self.ctrl && !matches!(k, "enter" | "escape" | "tab" | "backspace" | "delete") && !(k.len() == 1 && k.as_bytes()[0].is_ascii_digit()) { self.field = None; self.all = false; }
        let circuit = match self.field { Some(Field::Circuit(t)) => Some(t), _ => None };
        if circuit.map_or(false, |t| t.number()) && !self.ctrl && !matches!(k, "enter" | "escape" | "tab" | "backspace" | "delete") && !sums { self.field = None; self.all = false; }
        if self.field.is_some() && !self.ctrl && !self.alt_down {
            let most = if self.field == Some(Field::Text) { 2_000_000 } else if self.field == Some(Field::Exchange) { 4_000 } else if circuit.is_some() { crate::circuits::LETTERS } else if self.field == Some(Field::About) { 400 } else { 40 };
            match k {
                "enter" | "escape" if matches!(self.open, Open::Tag(_)) => { self.typed(g); self.tag_done(g, k == "enter"); return; }
                // Enter goes to the first thing found on the map.
                "enter" if self.more.finding.is_some() && self.afar() && self.open == Open::None => { if self.more.finding.as_ref().map_or(false, |l| !l.is_empty()) { self.press(g, Act::Find(0), Mouse::Left); } return; }
                "escape" if self.more.finding.is_some() && self.open == Open::None => { self.more.finding = None; self.field = None; self.search.clear(); return; }
                "enter" if circuit == Some(crate::circuit_view::Text::Num) => return self.circuit_press(g, crate::circuit_view::Do::Set, false),
                "escape" if circuit == Some(crate::circuit_view::Text::Num) => return self.circuit_close(),
                "enter" if self.naming() => { self.field = None; self.press(g, Act::Rail(crate::train_ui::Rail::Typed), Mouse::Left); return; }
                // The text of a display panel can have several lines.
                "enter" if matches!(circuit, Some(crate::circuit_view::Text::Panel | crate::circuit_view::Text::Msg(_))) => { if std::mem::take(&mut self.all) { self.text_mut().clear(); } let t = self.text_mut(); if t.len() < most { t.push('\n'); } }
                // In the window that saves, Enter is the button beside the name.
                "enter" if self.field == Some(Field::File) && self.open == Open::Files(true) => { self.leave_field(g); self.save_named(g); return; }
                "enter" | "escape" | "tab" => self.leave_field(g), "backspace" | "delete" => if std::mem::take(&mut self.all) { self.text_mut().clear(); } else { self.text_mut().pop(); },
                _ => { let c = match k { "space" => " ".to_string(), k if k.len() == 1 => if self.shift { shifted(k) } else { k.to_string() }, _ => return }; if self.digits_only(&c) { return; } let all = std::mem::take(&mut self.all); let t = self.text_mut(); if all { t.clear(); } if t.len() < most { *t += &c; } }
            }
            if let (Some(Field::Name), Open::Car(id)) = (self.field, self.open) { if let Some(c) = g.car_mut(id) { c.name = self.search.trim().into(); } }
            self.typed(g);
            self.circuit_typed(g);
            return;
        }
        if self.ctrl {
            match k {
                "enter" if matches!(self.field, Some(Field::Rail(_))) => { let Some(Field::Rail(b)) = self.field.take() else { return }; self.all = false; self.rail_typed(g, b, true); return; }
                "a" if self.field.is_some() => { self.all = !self.text_mut().is_empty(); return; }
                // In a text box these are about the text.
                "c" | "x" if self.field.is_some() => { let t = self.text_mut().clone(); if !t.is_empty() { self.more.clipboard = t; if k == "x" { self.text_mut().clear(); self.typed(g); self.circuit_typed(g); } g.say("Text copied"); } return; }
                "v" if self.field.is_some() => { let c = self.more.clipboard.clone(); let most = match self.field { Some(Field::Text) => 2_000_000, Some(Field::Exchange) => 4_000, Some(Field::About) => 400, Some(Field::Circuit(_)) => crate::circuits::LETTERS, _ => 40 }; if std::mem::take(&mut self.all) { self.text_mut().clear(); } let t = self.text_mut(); *t += &c; while t.len() > most { t.pop(); } self.typed(g); self.circuit_typed(g); return; }
                "c" => return self.shortcut(g, Glyph::Copy, false), "x" => return self.shortcut(g, Glyph::Cut, false), "v" => return self.shortcut(g, Glyph::Paste, false),
                "z" => return if self.shift { g.redo() } else { g.undo() }, "y" => return g.redo(),
                "f" => { if matches!(self.open, Open::Character | Open::Entity(_) | Open::Tech | Open::Stats) || self.pick.is_some() || self.more.rail.menu.is_some() || self.more.circuit.want.is_some() { self.field = Some(Field::Search); self.all = !self.search.is_empty(); } else if self.afar() && self.open == Open::None { self.more.finding = Some(vec![]); self.search.clear(); self.field = Some(Field::Search); self.all = false; } return; }
                _ => {}
            }
        }
        if self.alt_down {
            self.alt_used = true;
            self.alt_key(g, k);
            return;
        }
        if self.window_key(g, k) { return; }
        match k {
            "w" | "a" | "s" | "d" if self.afar() => self.more.keys[match k { "w" => 0, "d" => 1, "s" => 2, _ => 3 }] = true,
            "w" => g.s.player.keys[0] = true, "d" => g.s.player.keys[1] = true, "s" => g.s.player.keys[2] = true, "a" => g.s.player.keys[3] = true,
            "e" | "escape" if self.more.rail.menu.is_some() => self.shut_menu(),
            "e" | "escape" if self.more.circuit.want.is_some() || self.more.circuit.menu.is_some() => self.circuit_close(),
            "e" | "escape" if self.pick.is_some() => { self.pick = None; self.search.clear(); }
            "escape" if self.open == Open::None && !self.afar() && (g.s.garage.pilot.is_some() || g.s.trains.pilot.is_some()) => { g.s.garage.pilot = None; g.s.trains.pilot = None; }
            "enter" | "escape" if matches!(self.open, Open::Tag(_)) => self.tag_done(g, k == "enter"),
            // With a window open Enter says yes to it, as E does; the map stays where it is.
            "enter" if self.open != Open::None => { if !self.window_key(g, "e") { self.show(Open::None); } }
            "enter" => if !self.afar() { g.get_in(); },
            "e" if self.more.chart && self.open == Open::None => self.toggle_map(g),
            "e" => self.show(if self.open == Open::None { Open::Character } else { Open::None }),
            "escape" if self.more.finding.is_some() && self.open == Open::None => { self.more.finding = None; self.search.clear(); }
            "escape" => { if self.more.strip_open { self.more.strip_open = false; } else if self.select.is_some() { self.select = None; } else if self.afar() && self.open == Open::None { self.toggle_map(g); } else { self.show(if self.open == Open::None { Open::Menu } else { Open::None }); } }
            "t" => self.toggle(g, Open::Tech), "p" => self.toggle(g, Open::Stats), "b" => self.toggle(g, Open::Library),
            "up" | "down" | "left" | "right" | "pageup" | "pagedown" | "home" | "end" => {
                let (dx, dy): (i32, i32) = match k { "up" => (0, 1), "down" => (0, -1), "left" => (1, 0), "right" => (-1, 0), "pageup" => (0, 6), "pagedown" => (0, -6), "home" => (99, 99), _ => (0, -99) };
                if self.open == Open::Draft { self.nudge(-dx.signum(), -dy.signum()); return; }
                match self.open { Open::Stats | Open::Power(_) => { let i = self.list_side(g); self.move_list(g, i, -dy); } Open::Tech => self.move_tree(&g.p, dx * 95, dy * 84), _ => self.pan_view(dx * 60, dy * 60) }
            }
            "j" => { if !g.couple() { g.say("Point at a train, or ride in it, to couple it"); } }
            "k" => { if !g.uncouple() { g.say("Point at a locomotive or wagon, or ride in it, to uncouple it"); } }
            "o" => self.toggle(g, Open::Trains),
            "m" | "tab" => self.shortcut(g, Glyph::Map, false),
            "space" => g.s.player.trigger = Some(self.shift),
            "c" => g.next_gun(),
            "f" => { g.s.player.picking = true; g.pick_ground(); }
            "z" => g.drop_one(),
            "x" => { let n = self.quickbars(); let v: Vec<usize> = (0..n).map(|i| self.shown_bar((i + 1) % n)).collect(); for (i, k) in v.into_iter().enumerate() { self.put_bar(i, k); } }
            "h" | "v" => { let v = k == "v"; let p = g.p.clone(); if let Some(pr) = g.held_print_mut() { pr.flip(&p, v); } else if let Some(o) = g.ghost() { (g.s.player.hand_dir, g.s.player.hand_flip) = mirrored(&p, o.0, g.s.player.hand_dir, g.s.player.hand_flip, v); g.s.player.last_built = None; } else { self.turn(g, |e, d, f| mirrored(&p, e, d, f, v)); } }
            "-" | "=" if g.paver().is_some() => { let k = if k == "-" { -1 } else { 1 }; g.s.player.brush = (g.s.player.brush + k).clamp(-1, 3); }
            "q" => self.pipette(g),
            "r" => {
                let by = if self.shift { 3 } else { 1 };
                let p = g.p.clone();
                let back = self.shift;
                if let Some(pr) = g.held_print_mut() { pr.turn(&p, back); }
                else if g.turn_track(back) {}
                else if g.car_in_hand().is_some() { g.s.player.rail.turn ^= 1; }
                else if g.car_held().is_some() { g.s.player.hand_dir = (g.s.player.hand_dir + by) % 4; }
                else if g.ghost().is_some() { g.s.player.hand_dir = (g.s.player.hand_dir + by) % 4; g.turn_line(); }
                else if g.turn_coach() {}
                else if g.s.player.aim_world { let (x, y) = g.s.player.aim; let id = g.entity_under(x, y); if id != 0 && self.seen(g, id) { let back = self.shift; g.turning(id, |g| g.rotate_entity(id, back)); } else { self.turn(g, |_, d, f| ((d + by) % 4, f)); } }
            }
            d if d.len() == 1 && d.as_bytes()[0].is_ascii_digit() => {
                let i = ((d.as_bytes()[0] - b'0') as usize + 9) % 10;
                if self.shift { self.set_bar(0, i); return; }
                if let Some(l) = g.s.player.quick[self.shown_bar(if self.ctrl { 1.min(self.quickbars() - 1) } else { 0 }) * 10 + i] {
                    let held = match l { Link::Item(k) => g.s.player.hand.get() == Some(k) || g.s.player.tool == Tool::Ghost(k), Link::Tool(t) => g.s.player.tool == t, Link::Spiders(n) => g.s.player.tool == Tool::Spider && g.remote(n) == g.s.garage.picked };
                    if held { g.put_hand_away(); g.s.player.tool = Tool::None; } else { self.take(g, l, false); }
                }
            }
            _ => {}
        }
        // Closing windows when their entity is gone is handled on the next tick.
        self.aim(g);
    }
    /// Turn the ghost under the pointer, or flip the building there.
    fn turn(&mut self, g: &mut Game, f: impl Fn(Id, u8, bool) -> (u8, bool)) {
        if !g.s.player.aim_world { return; }
        let (x, y) = (g.s.player.aim.0.div_euclid(T), g.s.player.aim.1.div_euclid(T));
        let p = g.p.clone();
        if let Some((i, o)) = g.s.player.plans.ghost_at(x, y) { let q = &p.ents[o.p as usize]; if turns(q.kind) && q.w == q.h { let o = g.s.player.plans.ghosts.get_mut(&i).unwrap(); (o.dir, o.flip) = f(o.p, o.dir, o.flip); } return; }
        let id = g.s.world.id_at(x, y);
        let near = self.seen(g, id);
        g.turning(id, |g| if let Some(e) = g.s.world.get(id) { let to = f(e.p, e.dir, e.flip); if to != (e.dir, e.flip) && near { let was = e.dir; for _ in 0..3 { if g.s.world.get(id).unwrap().dir != to.0 { g.rotate_entity(id, false); } } let e = g.s.world.get_mut(id).unwrap(); if e.dir == to.0 && e.flip != to.1 { e.flip = to.1; g.s.world.version += 1; } else if e.dir != to.0 { e.dir = was; } } });
    }
    /// Q: put away what is carried, or take one like whatever is under the pointer.
    fn pipette(&mut self, g: &mut Game) {
        self.select = None;
        if g.s.player.rail.from.take().is_some() { return; }
        if g.s.player.hand.n > 0 || g.s.player.tool != Tool::None { g.put_hand_away(); g.s.player.tool = Tool::None; g.s.circuits.anchor = None; return; }
        if !g.s.player.aim_world {
            let sc = self.list(g, false);
            // Not what is worn or slung: a second suit from the inventory in the hand would only be in the way.
            let hit = sc.iter().rev().find_map(|e| match e { Elem::Slot { r, item: Some(i), act, .. } if r.has(self.mouse) && !matches!(act, Act::Armor | Act::Gun(_)) => Some(*i), _ => None });
            if let Some(i) = hit { self.take(g, Link::Item(i), false); }
            return;
        }
        if g.s.player.spent.take().map_or(false, |(a, t)| a == g.s.player.aim || g.s.world.tick < t + 120) { return; }
        let (ax, ay) = g.s.player.aim;
        let (x, y) = (ax.div_euclid(T), ay.div_euclid(T));
        if let Some(c) = g.car_under(ax, ay) { let i = g.car(c).unwrap().item; self.take(g, Link::Item(i), false); return; }
        let p = g.p.clone();
        if let Some(i) = g.coach_under(ax, ay).and_then(|c| g.coach(c)).map(|c| c.item) { self.take(g, Link::Item(i), false); return; }
        let from = g.s.world.get(g.entity_under(ax, ay)).map(|e| (e.p, e.dir, e.flip)).or(g.s.player.plans.ghost_at(x, y).map(|o| (o.1.p, o.1.dir, o.1.flip)));
        if let Some((e, d, f)) = from { if let Some(i) = p.ents[e as usize].item { if crate::plans::turns(p.ents[e as usize].kind) { if p.ents[e as usize].kind.rail() { g.s.player.rail.turn = d; } else { g.s.player.hand_dir = d; g.s.player.hand_flip = f; } } self.take(g, Link::Item(i), false); } return; }
        // Over ore: the best drill carried.
        if World::ix(x, y).map_or(false, |i| g.s.world.ore[i].n > 0) {
            let best = (0..p.items.len()).filter(|i| p.items[*i].place.map_or(false, |e| p.ents[e as usize].kind == Kind::Drill) && g.s.player.count(*i as Id) > 0).max_by_key(|i| p.ents[p.items[*i].place.unwrap() as usize].speed_pm);
            // Failing that a plan of the fastest known.
            let known = |i: usize| p.recipe_for(i as Id).map_or(false, |r| g.s.research.enabled[r]);
            let best = best.or_else(|| (0..p.items.len()).filter(|i| p.items[*i].place.map_or(false, |e| p.ents[e as usize].kind == Kind::Drill) && known(*i)).max_by_key(|i| p.ents[p.items[*i].place.unwrap() as usize].speed_pm));
            if let Some(i) = best { self.take(g, Link::Item(i as Id), false); }
        }
    }

    pub fn tidy(&mut self, g: &Game) {
        if let Open::Coach(id) = self.open { if g.coach(id).is_none() { self.show(Open::None); } }
        self.vehicle_tidy(g);
        // Also when a silo launched by itself.
        if self.won == 0 && g.s.stats.rockets > 0 { self.won = g.s.world.tick; }
        if self.won > 0 && g.s.world.tick == self.won + 300 { self.show(Open::Victory); }
        if self.more.ghost.is_some() && g.s.world.get(crate::standin::STANDIN).is_none() { self.more.ghost = None; }
        if let Open::Body(x, y) = self.open { if g.body_at((x, y)).is_none() || g.dist_to(x, y) > g.p.character.reach * T { self.show(Open::None); } }
        if let Open::Entity(id) | Open::Power(id) = self.open { if g.s.world.get(id).is_none() || !self.touch(g, id) { self.show(Open::None); } }
        if self.afar() { let k = self.more.keys; self.pan_view((k[3] as i32 - k[1] as i32) * 14, (k[0] as i32 - k[2] as i32) * 14); }
        // Back at the starting point after death, the view goes along.
        if g.s.player.down.is_some() && self.afar() { self.show(Open::None); self.more.far = None; self.more.chart = false; } }
}

impl Game {
    /// What a drill standing here can reach.
    pub fn ore_under(&self, e: Id, x: i32, y: i32) -> Vec<(Id, u64)> {
        let (ax, ay, a) = self.drill_area(e, x, y);
        let mut sum: Vec<(Id, u64)> = vec![];
        for y in ay..ay + a { for x in ax..ax + a { if let Some(i) = World::ix(x, y) { let o = self.s.world.ore[i]; if o.n > 0 && o.item != self.p.crude { match sum.iter_mut().find(|s| s.0 == o.item) { Some(s) => s.1 += o.n as u64, None => sum.push((o.item, o.n as u64)) } } } } }
        sum
    }
}

/// What a key gives with Shift held, on an ordinary keyboard.
fn shifted(k: &str) -> String { match k { "=" => "+", "-" => "_", "1" => "!", "2" => "@", "3" => "#", "4" => "$", "5" => "%", "6" => "^", "7" => "&", "8" => "*", "9" => "(", "0" => ")", ";" => ":", "'" => "\"", "," => "<", "." => ">", "/" => "?", "[" => "{", "]" => "}", "\\" => "|", "`" => "~", k => return k.to_uppercase() }.into() }
/// Families that share a shelf in the item windows.
pub fn shelf(p: &Protos, i: Id) -> u32 {
    let it = &p.items[i as usize];
    match it.place.map(|e| p.ents[e as usize].kind) {
        Some(Kind::Roboport) => 7, Some(Kind::Chest) if p.ents[it.place.unwrap() as usize].role.is_some() => 7, Some(Kind::Chest | Kind::Tank) => 0, Some(Kind::Belt | Kind::Underground | Kind::Splitter) => 1, Some(Kind::Inserter) => 2, Some(Kind::Pole) => 3, Some(Kind::Pipe | Kind::PipeGround | Kind::Mover) => 4, Some(Kind::Lamp) => 3,
        Some(Kind::Pump | Kind::Boiler | Kind::Engine | Kind::Reactor | Kind::HeatPipe | Kind::Exchanger | Kind::Turbine | Kind::Solar | Kind::Accumulator) => 10, Some(Kind::Drill | Kind::Pumpjack) => 11, Some(Kind::Furnace) => 12, Some(Kind::Assembler | Kind::Lab) => 13, Some(Kind::Beacon | Kind::Silo | Kind::Pad) => 14,
        Some(Kind::Wall | Kind::Turret | Kind::Laser | Kind::Flame | Kind::Radar) => 33, Some(_) => 16,
        None => match it.id.as_str() {
            _ if it.module.is_some() => 15, _ if it.robot.is_some() => 7,
            "wood" | "coal" | "stone" | "iron-ore" | "copper-ore" => 20, "solid-fuel" | "iron-plate" | "copper-plate" | "steel-plate" | "stone-brick" | "plastic-bar" | "sulfur" | "battery" => 21,
            "low-density-structure" | "rocket-fuel" | "rocket-part" | "satellite" => 23, s if s.ends_with("science-pack") => 24, s if s.ends_with("gun") || s == "pistol" => 30, s if s.ends_with("magazine") => 31, "grenade" => 32, "repair-pack" => 9,
            "concrete" | "refined-concrete" | "landfill" => 6, _ => 22,
        },
    }
}
pub fn panel(v: &mut Vec<Elem>, r: R, title: &str) { v.push(Elem::Panel { r, title: title.into() }); v.push(Elem::Area { r: R::new(r.x, r.y, r.w, 32), act: Act::Title }); }
pub fn close(right: i32, top: i32) -> Elem { Elem::Button { r: R::new(right - 30, top + 6, 24, 24), text: "x".into(), act: Act::Close, on: true } }

/// Choose what an assembler makes, handing back what it held.
pub fn set_recipe(g: &mut Game, id: u32, r: usize) { change_recipe(g, id, Some(r)); }
pub fn clear_recipe(g: &mut Game, id: u32) { change_recipe(g, id, None); }
fn change_recipe(g: &mut Game, id: u32, r: Option<usize>) { g.refresh(); for s in g.set_recipe(id, r) { g.hand_over(s); } g.refresh(); }
