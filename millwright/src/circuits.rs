//! Circuit networks: signals and conditions on them, the wires that carry them, combinators, and what every building tells and heeds.
//!
//! Other parts of the game need three things from here. `Cond::test` answers a condition for a set of signals. `Game::signals(id)`
//! gives the signals that reach a building over both its wires. `Game::off(id)` says whether a condition has switched it off.
use crate::proto::*;
use crate::sim::Game;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A channel of a circuit network: an item or fluid, or one of `VIRTUAL`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Sig { Item(Id), Virt(u8) }

/// Signals that stand for no item, by id and name. Only ever add to the end: saves refer to them by number.
pub const VIRTUAL: &[(&str, &str)] = &[
    ("everything", "Everything"), ("anything", "Anything"), ("each", "Each"),
    ("0", "Signal 0"), ("1", "Signal 1"), ("2", "Signal 2"), ("3", "Signal 3"), ("4", "Signal 4"), ("5", "Signal 5"), ("6", "Signal 6"), ("7", "Signal 7"), ("8", "Signal 8"), ("9", "Signal 9"),
    ("A", "Signal A"), ("B", "Signal B"), ("C", "Signal C"), ("D", "Signal D"), ("E", "Signal E"), ("F", "Signal F"), ("G", "Signal G"), ("H", "Signal H"), ("I", "Signal I"), ("J", "Signal J"), ("K", "Signal K"), ("L", "Signal L"), ("M", "Signal M"),
    ("N", "Signal N"), ("O", "Signal O"), ("P", "Signal P"), ("Q", "Signal Q"), ("R", "Signal R"), ("S", "Signal S"), ("T", "Signal T"), ("U", "Signal U"), ("V", "Signal V"), ("W", "Signal W"), ("X", "Signal X"), ("Y", "Signal Y"), ("Z", "Signal Z"),
    ("red", "Red"), ("green", "Green"), ("blue", "Blue"), ("yellow", "Yellow"), ("pink", "Magenta"), ("cyan", "Cyan"), ("white", "White"), ("grey", "Grey"), ("black", "Black"),
    (",", "Comma"), (".", "Dot"), ("!", "Exclamation mark"), ("?", "Question mark"), (":", "Colon"), ("/", "Slash"), ("'", "Apostrophe"), ("\"", "Quotation mark"), ("&", "Ampersand"), ("^", "Circumflex accent"), ("#", "Number sign"), ("%", "Percent"),
    ("+", "Plus"), ("-", "Minus"), ("*", "Multiplication"), ("÷", "Division"), ("=", "Equal"), ("≠", "Not equal"), ("<", "Less than"), (">", "Greater than"), ("≤", "Less than or equal to"), ("≥", "Greater than or equal to"),
    ("(", "Left parenthesis"), (")", "Right parenthesis"), ("[", "Left square bracket"), ("]", "Right square bracket"),
    ("check", "Check"), ("deny", "Deny"), ("no-entry", "No entry"), ("heart", "Heart"), ("alert", "Alert"), ("star", "Star"), ("info", "Info"),
    ("vertical", "Vertical line"), ("horizontal", "Horizontal line"), ("diagonal", "Diagonal line"), ("diagonal-2", "Other diagonal line"), ("cross", "Cross"), ("diagonal-cross", "Diagonal cross"), ("circle", "Circle"), ("square", "Square"), ("triangle", "Triangle"), ("diamond", "Diamond"),
    ("up", "Up arrow"), ("up-right", "Up right arrow"), ("right", "Right arrow"), ("down-right", "Down right arrow"), ("down", "Down arrow"), ("down-left", "Down left arrow"), ("left", "Left arrow"), ("up-left", "Up left arrow"),
    ("input", "Input"), ("output", "Output"), ("fuel", "Fuel"), ("lightning", "Lightning"), ("battery-low", "Battery low"), ("battery-half", "Battery half full"), ("battery-full", "Battery full"), ("radioactivity", "Radioactivity"), ("cold", "Low temperature"), ("hot", "High temperature"),
    ("stack", "Stack size"), ("trash", "Trash bin"), ("flask", "Science pack"), ("flag", "White flag"), ("lock", "Lock"), ("unlock", "Unlock"), ("skull", "Skull"), ("moon", "Moon"), ("sun", "Sun"), ("damage", "Damage"), ("clock", "Clock"),
    ("item-parameter", "Item parameter"), ("fuel-parameter", "Fuel parameter"), ("fluid-parameter", "Fluid parameter"), ("signal-parameter", "Signal parameter"),
    ("curve", "Curve"), ("curve-2", "Curve 2"), ("curve-3", "Curve 3"), ("curve-4", "Curve 4"), ("corner", "Corner"), ("corner-2", "Corner 2"), ("corner-3", "Corner 3"), ("corner-4", "Corner 4"), ("t-junction", "T junction"), ("t-junction-2", "T junction 2"), ("t-junction-3", "T junction 3"), ("t-junction-4", "T junction 4"),
    ("left-right", "Left right arrow"), ("up-down", "Up down arrow"), ("shuffle", "Shuffle arrow"), ("clockwise", "Clockwise circle arrow"), ("anticlockwise", "Anticlockwise circle arrow"),
    ("fire", "Fire"), ("explosion", "Explosion"), ("liquid", "Liquid"), ("recycle", "Recycle"), ("map-marker", "Map marker"), ("speed", "Speed"), ("weapon", "Weapon"), ("mining", "Mining"), ("hourglass", "Hourglass"), ("alarm", "Alarm"), ("ghost", "Ghost"),
    ("small-biter", "Small biter"), ("medium-biter", "Medium biter"), ("big-biter", "Big biter"), ("behemoth-biter", "Behemoth biter"), ("small-spitter", "Small spitter"), ("medium-spitter", "Medium spitter"), ("big-spitter", "Big spitter"), ("behemoth-spitter", "Behemoth spitter"),
    ("small-worm", "Small worm"), ("medium-worm", "Medium worm"), ("big-worm", "Big worm"), ("behemoth-worm", "Behemoth worm"), ("biter-spawner", "Biter nest"), ("spitter-spawner", "Spitter nest"),
    ("tree", "Tree"), ("dead-tree", "Dead tree"), ("rock", "Rock"), ("huge-rock", "Huge rock"), ("cliff", "Cliff"), ("nauvis", "Nauvis"),
];
/// Creatures and what grows and lies on the land have a page of their own in the lists.
pub fn of_land(v: u8) -> bool { VIRTUAL.iter().position(|x| x.0 == "small-biter").map_or(false, |k| v as usize >= k) }
pub const EVERYTHING: Sig = Sig::Virt(0);
pub const ANYTHING: Sig = Sig::Virt(1);
pub const EACH: Sig = Sig::Virt(2);

impl Sig {
    /// A virtual signal by its id, such as "A", "red" or "check".
    pub fn virt(id: &str) -> Sig { Sig::Virt(VIRTUAL.iter().position(|v| v.0 == id).unwrap_or_else(|| panic!("no signal {id}")) as u8) }
    /// Everything, Anything and Each, which stand for other signals and never travel on a wire.
    pub fn logic(&self) -> bool { matches!(self, Sig::Virt(0..=2)) }
    pub fn item(&self) -> Option<Id> { if let Sig::Item(i) = self { Some(*i) } else { None } }
    pub fn name(&self, p: &Protos) -> String { match self { Sig::Item(i) => p.items.get(*i as usize).map_or("?".into(), |t| t.name.clone()), Sig::Virt(v) => VIRTUAL.get(*v as usize).map_or("?", |v| v.1).into() } }
    /// The place of a signal in the game's lists: items as they stand in the item picker, then fluids, then virtual signals.
    pub fn rank(&self, p: &Protos) -> u32 { match self { Sig::Item(i) => p.order.get(*i as usize).map_or(u16::MAX, |r| *r) as u32, Sig::Virt(v) => 100_000 + *v as u32 } }
}

/// Values on the channels of a network, those that are not zero, in order of signal. They wrap around like any 32-bit number.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Signals(pub Vec<(Sig, i32)>);
impl Signals {
    pub fn of(list: &[(Sig, i32)]) -> Signals { let mut s = Signals::default(); for x in list { s.add(x.0, x.1); } s }
    pub fn get(&self, s: Sig) -> i32 { self.0.binary_search_by_key(&s, |x| x.0).map_or(0, |i| self.0[i].1) }
    pub fn add(&mut self, s: Sig, n: i32) {
        if n == 0 || s.logic() { return; }
        if self.0.last().map_or(true, |x| x.0 < s) { if self.0.capacity() == 0 { self.0.reserve(16); } self.0.push((s, n)); return; }
        match self.0.binary_search_by_key(&s, |x| x.0) {
            Ok(i) => { let v = self.0[i].1.wrapping_add(n); if v == 0 { self.0.remove(i); } else { self.0[i].1 = v; } }
            Err(i) => self.0.insert(i, (s, n)),
        }
    }
    pub fn merge(&mut self, o: &Signals) {
        if self.0.is_empty() { self.0.clone_from(&o.0); return; }
        // A few more are put in one by one, and a long list in one pass over both.
        if o.0.len() * 4 < self.0.len() { for x in &o.0 { self.add(x.0, x.1); } return; }
        let (a, b) = (std::mem::take(&mut self.0), &o.0);
        let mut v = Vec::with_capacity(a.len() + b.len());
        let (mut i, mut j) = (0, 0);
        while i < a.len() && j < b.len() {
            match a[i].0.cmp(&b[j].0) {
                std::cmp::Ordering::Less => { v.push(a[i]); i += 1; }
                std::cmp::Ordering::Greater => { v.push(b[j]); j += 1; }
                std::cmp::Ordering::Equal => { let n = a[i].1.wrapping_add(b[j].1); if n != 0 { v.push((a[i].0, n)); } i += 1; j += 1; }
            }
        }
        v.extend_from_slice(&a[i..]); v.extend_from_slice(&b[j..]);
        self.0 = v;
    }
    pub fn plus(&self, o: &Signals) -> Signals { let mut s = self.clone(); s.merge(o); s }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    /// The signals in the order of the game's lists.
    pub fn listed(&self, p: &Protos) -> Vec<(Sig, i32)> { let mut v = self.0.clone(); v.sort_by_key(|x| x.0.rank(p)); v }
}
/// Any number as a circuit network carries it.
pub fn wrap(n: i64) -> i32 { n as i32 }

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Cmp { #[default] More, Less, Equal, AtLeast, AtMost, Not }
impl Cmp {
    /// In the order of the game's drop-down list.
    pub const ALL: [Cmp; 6] = [Cmp::More, Cmp::Less, Cmp::Equal, Cmp::AtLeast, Cmp::AtMost, Cmp::Not];
    pub fn test(&self, a: i32, b: i32) -> bool { match self { Cmp::More => a > b, Cmp::Less => a < b, Cmp::Equal => a == b, Cmp::AtLeast => a >= b, Cmp::AtMost => a <= b, Cmp::Not => a != b } }
    pub fn sign(&self) -> &'static str { match self { Cmp::More => ">", Cmp::Less => "<", Cmp::Equal => "=", Cmp::AtLeast => "≥", Cmp::AtMost => "≤", Cmp::Not => "≠" } }
}

/// A signal or a number.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Value { Sig(Sig), Num(i32) }
impl Default for Value { fn default() -> Value { Value::Num(0) } }
impl Value {
    pub fn read(&self, s: &Signals) -> i32 { match self { Value::Sig(k) => s.get(*k), Value::Num(n) => *n } }
    pub fn text(&self, p: &Protos) -> String { match self { Value::Sig(s) => s.name(p), Value::Num(n) => n.to_string() } }
}

/// One condition: a signal compared with another signal or a number. Without a first signal it is never met.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub struct Cond { pub left: Option<Sig>, pub cmp: Cmp, pub right: Value }
impl Cond {
    pub fn new(left: Sig, cmp: Cmp, right: Value) -> Cond { Cond { left: Some(left), cmp, right } }
    /// Is it met by these signals? "Everything" must hold for every signal there is (and does when there are none), "Anything" for at
    /// least one. A signal on the right is not among those they look at.
    pub fn test(&self, s: &Signals) -> bool { self.test_on(s, s, None) }
    /// As `test`, with the two sides read from different wires and, for a combinator going through its inputs, what "Each" stands for now.
    pub fn test_on(&self, left: &Signals, right: &Signals, each: Option<Sig>) -> bool {
        let b = self.right.read(right);
        let mut others = left.0.iter().filter(|x| Value::Sig(x.0) != self.right);
        match self.left {
            None => false,
            Some(EVERYTHING) => others.all(|x| self.cmp.test(x.1, b)),
            Some(ANYTHING) => others.any(|x| self.cmp.test(x.1, b)),
            Some(EACH) => each.map_or(false, |k| self.cmp.test(left.get(k), b)),
            Some(k) => self.cmp.test(left.get(k), b),
        }
    }
    /// The first signal, in the order of the game's lists, that meets an "Anything" condition.
    pub fn first(&self, p: &Protos, left: &Signals, right: &Signals) -> Option<Sig> {
        let b = self.right.read(right);
        left.0.iter().filter(|x| Value::Sig(x.0) != self.right && self.cmp.test(x.1, b)).map(|x| x.0).min_by_key(|s| s.rank(p))
    }
    pub fn text(&self, p: &Protos) -> String { format!("{} {} {}", self.left.map_or("No signal".into(), |s| s.name(p)), self.cmp.sign(), self.right.text(p)) }
}

/// Items and fluids in the order in which the game lists them, which decides whose turn it is wherever a circuit picks "the first signal".
const ORDER: &str = "wooden-chest iron-chest steel-chest storage-tank transport-belt fast-transport-belt express-transport-belt underground-belt fast-underground-belt express-underground-belt splitter fast-splitter express-splitter \
burner-inserter inserter long-handed-inserter fast-inserter bulk-inserter small-electric-pole medium-electric-pole big-electric-pole substation pipe pipe-to-ground pump rail train-stop rail-signal rail-chain-signal locomotive cargo-wagon fluid-wagon artillery-wagon \
car tank spidertron logistic-robot construction-robot active-provider-chest passive-provider-chest storage-chest buffer-chest requester-chest roboport small-lamp arithmetic-combinator decider-combinator selector-combinator constant-combinator power-switch programmable-speaker display-panel \
stone-brick concrete hazard-concrete refined-concrete refined-hazard-concrete landfill cliff-explosives repair-pack boiler steam-engine solar-panel accumulator nuclear-reactor heat-pipe heat-exchanger steam-turbine burner-mining-drill electric-mining-drill offshore-pump pumpjack \
stone-furnace steel-furnace electric-furnace assembling-machine-1 assembling-machine-2 assembling-machine-3 oil-refinery chemical-plant centrifuge lab beacon speed-module speed-module-2 speed-module-3 efficiency-module efficiency-module-2 efficiency-module-3 productivity-module productivity-module-2 productivity-module-3 \
rocket-silo cargo-landing-pad satellite wood coal stone iron-ore copper-ore uranium-ore raw-fish iron-plate copper-plate steel-plate solid-fuel plastic-bar sulfur battery explosives water-barrel crude-oil-barrel petroleum-gas-barrel light-oil-barrel heavy-oil-barrel lubricant-barrel sulfuric-acid-barrel \
iron-gear-wheel iron-stick copper-cable barrel electronic-circuit advanced-circuit processing-unit engine-unit electric-engine-unit flying-robot-frame low-density-structure rocket-fuel rocket-part uranium-235 uranium-238 uranium-fuel-cell depleted-uranium-fuel-cell nuclear-fuel \
automation-science-pack logistic-science-pack military-science-pack chemical-science-pack production-science-pack utility-science-pack space-science-pack pistol submachine-gun shotgun combat-shotgun rocket-launcher flamethrower land-mine firearm-magazine piercing-rounds-magazine uranium-rounds-magazine shotgun-shell piercing-shotgun-shell \
cannon-shell explosive-cannon-shell uranium-cannon-shell explosive-uranium-cannon-shell artillery-shell flamethrower-ammo rocket explosive-rocket atomic-bomb grenade cluster-grenade poison-capsule slowdown-capsule defender-capsule distractor-capsule destroyer-capsule light-armor heavy-armor modular-armor power-armor power-armor-mk2 \
solar-panel-equipment fission-reactor-equipment battery-equipment battery-mk2-equipment belt-immunity-equipment exoskeleton-equipment personal-roboport-equipment personal-roboport-mk2-equipment night-vision-equipment energy-shield-equipment energy-shield-mk2-equipment personal-laser-defense-equipment discharge-defense-equipment \
stone-wall gate radar gun-turret laser-turret flamethrower-turret artillery-turret water steam crude-oil heavy-oil light-oil petroleum-gas lubricant sulfuric-acid";
/// The place of each item in that order. Items it does not know come after the others, fluids last.
pub fn order(items: &[Item]) -> Vec<u16> {
    let at: std::collections::HashMap<&str, usize> = ORDER.split_whitespace().enumerate().map(|(i, s)| (s, i)).collect();
    let mut v: Vec<(bool, usize, usize)> = items.iter().enumerate().map(|(i, t)| (t.fluid, at.get(t.id.as_str()).copied().unwrap_or(9999), i)).collect();
    v.sort();
    let mut o = vec![0; items.len()];
    for (r, x) in v.iter().enumerate() { o[x.2] = r as u16; }
    o
}


// ---- wires ----

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Hue { Red, Green, Copper }
/// One end of a wire: who is at the other end, and the terminals. A combinator's output is terminal 1; a power switch has copper
/// terminals 0 on its left and 1 on its right. Everything else has only terminal 0. Copper between two poles is not kept here but in `Ent::wires`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct Cable { pub hue: Hue, pub from: u8, pub to: u32, pub into: u8 }
/// A wire of something planned: it goes to whatever covers the tile `x`, `y`, counted like the place of the plan itself, or on the whole map if `fixed`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Tie { pub hue: Hue, pub from: u8, pub into: u8, pub x: i32, pub y: i32, #[serde(default, skip_serializing_if = "no")] pub fixed: bool }

/// How far a circuit wire reaches from most things, in tenths of a tile. Poles have a reach of their own.
pub const REACH: i32 = 90;
/// Can a red or green wire be tied to this?
pub fn wirable(k: Kind) -> bool {
    use Kind::*;
    matches!(k, Belt | Splitter | Inserter | Chest | Pad | Pole | Pipe | PipeGround | Tank | Mover | Pump | Boiler | Accumulator | Lamp | Drill | Pumpjack | Furnace | Assembler | Lab | Silo | Wall | Turret | Laser | Flame | Radar | Roboport | TrainStop | Signal | ChainSignal | Combinator | Switch | Speaker | Panel | Reactor | HeatPipe | Exchanger | Mine | Artillery)
}
/// Has it an input and an output of its own?
pub fn two_sided(p: &Protos, e: Id) -> bool { let q = &p.ents[e as usize]; q.kind == Kind::Combinator && q.h == 2 }
/// The terminal of an entity nearest a point in half tiles: the side of a combinator, or of a power switch for copper.
pub fn terminal(p: &Protos, e: &Ent, hue: Hue, hx: i32, hy: i32) -> u8 {
    let k = p.ents[e.p as usize].kind;
    if hue == Hue::Copper { return (k == Kind::Switch && hx > e.cx2()) as u8; }
    if !two_sided(p, e.p) { return 0; }
    ((hx - e.cx2()) * DX[e.dir as usize] + (hy - e.cy2()) * DY[e.dir as usize] > 0) as u8
}
/// How far a wire of this color reaches from it, in tenths of a tile, or None if it takes no such wire.
pub fn wire_reach(p: &Protos, e: Id, hue: Hue) -> Option<i32> {
    let q = &p.ents[e as usize];
    match (q.kind, hue) { (Kind::Pole, _) => Some(q.wire_x10), (Kind::Switch, Hue::Copper) => Some(q.wire_x10.max(REACH)), (_, Hue::Copper) => None, (k, _) => wirable(k).then_some(REACH) }
}

// ---- what can be set ----

/// Something a building may tell its networks or let them set. Each is on when it is in `Circuit::ops`, with the signal it uses if it has one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Op {
    Contents, Crafting, Fuel, Ingredients, Finished, Working, Empty, Charge, Heat, FluidHeat, Player, Ammo, Ore, Cost, Level,
    FreeCarriers, Carriers, FreeBuilders, Builders, Ports, Red, Yellow, Green, Blue, TrainLoad, TrainId, TrainCount,
    SetRecipe, SetFilters, SetHand, SetRequests, SetFilter, InSides, OutSides, SetResearch, SendTrain, SetLimit, SetPriority, SetTargets, OnlyTargets,
}
/// One line of a building's circuit settings: what it does, in words, the signal it starts with if it takes one, and whether it starts switched on.
pub struct Row { pub op: Op, pub text: &'static str, pub sig: Option<&'static str>, pub on: bool }
const fn row(op: Op, text: &'static str) -> Row { Row { op, text, sig: None, on: false } }
const fn with(op: Op, text: &'static str, sig: &'static str) -> Row { Row { op, text, sig: Some(sig), on: false } }
const fn start(r: Row) -> Row { Row { on: true, ..r } }
/// The circuit settings of each kind of building, besides the condition that switches it on and off.
pub fn rows(p: &Protos, e: Id) -> &'static [Row] {
    use Op::*;
    const CRAFT: &[Row] = &[row(SetRecipe, "Set recipe"), row(Contents, "Read contents"), row(Crafting, "Include what is being made"), row(Fuel, "Include fuel"), row(Ingredients, "Read ingredients"), with(Finished, "Read recipe finished", "F"), with(Working, "Read working", "W")];
    const SMELT: &[Row] = &[row(Contents, "Read contents"), row(Crafting, "Include what is being made"), row(Fuel, "Include fuel"), row(Ingredients, "Read ingredients"), with(Finished, "Read recipe finished", "F"), with(Working, "Read working", "W")];
    const CHEST: &[Row] = &[start(row(Contents, "Read contents")), with(Empty, "Read empty slots", "E")];
    const ASKS: &[Row] = &[start(row(Contents, "Read contents")), with(Empty, "Read empty slots", "E"), row(SetRequests, "Set requests")];
    const FLUID: &[Row] = &[start(row(Contents, "Read contents")), with(FluidHeat, "Read fluid temperature", "T")];
    const PORT: &[Row] = &[start(row(Contents, "Read the logistic network")), with(FreeCarriers, "Logistic robots free", "X"), with(Carriers, "Logistic robots in all", "Y"), with(FreeBuilders, "Construction robots free", "Z"), with(Builders, "Construction robots in all", "T"), with(Ports, "Roboports", "R")];
    const STOP: &[Row] = &[start(row(SendTrain, "Send to train")), row(TrainLoad, "Read train contents"), with(TrainId, "Read stopped train", "T"), with(TrainCount, "Read number of trains", "C"), with(SetLimit, "Set train limit", "L"), with(SetPriority, "Set priority", "P")];
    let q = &p.ents[e as usize];
    match q.kind {
        Kind::Belt => const { &[row(Contents, "Read belt contents")] },
        Kind::Splitter => const { &[row(InSides, "Set input side"), row(OutSides, "Set output side"), row(SetFilter, "Set filter")] },
        Kind::Inserter => const { &[row(SetFilters, "Set filters"), row(Contents, "Read hand contents"), with(SetHand, "Set stack size", "S")] },
        Kind::Assembler => CRAFT, Kind::Furnace => SMELT, Kind::Silo => const { &[row(Contents, "Read contents")] },
        Kind::Chest => if q.role.map_or(false, |r| r.asks()) { ASKS } else { CHEST }, Kind::Pad => CHEST,
        Kind::Pipe | Kind::PipeGround | Kind::Tank => FLUID,
        Kind::Mover => const { &[row(SetFilter, "Set filter")] },
        Kind::Boiler => const { &[row(Fuel, "Read fuel")] },
        Kind::Reactor => const { &[row(Fuel, "Read fuel"), with(Heat, "Read temperature", "T")] },
        Kind::HeatPipe => const { &[start(with(Heat, "Read temperature", "T"))] },
        Kind::Drill | Kind::Pumpjack => const { &[row(Ore, "Read expected resources")] },
        Kind::Lab => const { &[row(SetResearch, "Set research"), row(Contents, "Read contents"), row(Cost, "Read technology cost"), with(Level, "Read technology level", "L")] },
        Kind::Turret | Kind::Laser | Kind::Flame => const { &[row(SetTargets, "Set priority list"), row(OnlyTargets, "Ignore everything else if"), row(Ammo, "Read ammunition")] },
        Kind::Artillery => const { &[row(Ammo, "Read ammunition")] },
        Kind::Roboport => PORT,
        Kind::Accumulator => const { &[start(with(Charge, "Read charge", "A"))] },
        Kind::Wall => const { &[with(Player, "Read sensor", "G")] },
        Kind::Signal => const { &[start(with(Red, "Red", "red")), start(with(Yellow, "Yellow", "yellow")), start(with(Green, "Green", "green"))] },
        Kind::ChainSignal => const { &[start(with(Red, "Red", "red")), start(with(Yellow, "Yellow", "yellow")), start(with(Green, "Green", "green")), start(with(Blue, "Blue", "blue"))] },
        Kind::TrainStop => STOP,
        _ => &[],
    }
}
/// Ways to do something, one of which is chosen, and the line they belong to.
pub fn modes(p: &Protos, e: Id) -> Option<(Op, &'static [&'static str])> {
    Some(match p.ents[e as usize].kind {
        Kind::Belt => (Op::Contents, &["Pulse", "Hold", "Hold (all belts)"]),
        Kind::Inserter => (Op::Contents, &["Pulse", "Hold"]),
        Kind::Pipe | Kind::PipeGround | Kind::Tank => (Op::Contents, &["This one", "Whole pipeline"]),
        Kind::Drill => (Op::Ore, &["This drill", "Whole ore patch"]),
        Kind::Roboport => (Op::Contents, &["What it holds", "Requests not met"]),
        _ => return None,
    })
}
/// What a condition on this kind of building does, or None if it has none.
pub fn heeds(k: Kind) -> Option<&'static str> {
    use Kind::*;
    match k {
        Belt | Inserter | Assembler | Furnace | Chest | Mover | Pump | Boiler | Exchanger | Drill | Pumpjack | Turret | Laser | Flame | Artillery | Lamp | Speaker | TrainStop => Some("Enable if"),
        Switch => Some("Switch on if"), Wall => Some("Open gate if"), Mine => Some("Detonate if"), Lab => Some("Set research if"), Signal => Some("Close signal if"), _ => None,
    }
}
/// Can it be switched by what the logistic network around it holds?
pub fn heeds_robots(k: Kind) -> bool { use Kind::*; matches!(k, Belt | Inserter | Assembler | Furnace | Mover | Pump | Drill | Pumpjack | Turret | Laser | Flame | Artillery | Lamp | Switch | TrainStop | Mine) }

/// An operand of a combinator: which wires its signal is read from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Wires { pub red: bool, pub green: bool }
impl Default for Wires { fn default() -> Wires { Wires { red: true, green: true } } }
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Sum { #[default] Times, Divide, Plus, Minus, Modulo, Power, Left, Right, And, Or, Xor }
impl Sum {
    pub const ALL: [Sum; 11] = [Sum::Times, Sum::Divide, Sum::Plus, Sum::Minus, Sum::Modulo, Sum::Power, Sum::Left, Sum::Right, Sum::And, Sum::Or, Sum::Xor];
    pub fn sign(&self) -> &'static str { match self { Sum::Times => "*", Sum::Divide => "/", Sum::Plus => "+", Sum::Minus => "-", Sum::Modulo => "%", Sum::Power => "^", Sum::Left => "<<", Sum::Right => ">>", Sum::And => "AND", Sum::Or => "OR", Sum::Xor => "XOR" } }
    pub fn of(&self, a: i32, b: i32) -> i32 {
        match self {
            Sum::Times => a.wrapping_mul(b), Sum::Plus => a.wrapping_add(b), Sum::Minus => a.wrapping_sub(b),
            // Dividing by nothing gives nothing.
            Sum::Divide => if b == 0 { 0 } else { a.wrapping_div(b) }, Sum::Modulo => if b == 0 { 0 } else { a.wrapping_rem(b) },
            Sum::Power => if b >= 0 { a.wrapping_pow(b as u32) } else { match a { 1 => 1, -1 => if b % 2 == 0 { 1 } else { -1 }, _ => 0 } },
            Sum::Left => a.wrapping_shl(b as u32), Sum::Right => a.wrapping_shr(b as u32), Sum::And => a & b, Sum::Or => a | b, Sum::Xor => a ^ b,
        }
    }
}
#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
pub struct Arith { pub a: Value, pub a_from: Wires, pub sum: Sum, pub b: Value, pub b_from: Wires, pub out: Option<Sig> }
/// A line of a decider: `or` begins a new group, and it is enough that all the lines of one group are met.
#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
pub struct Clause { pub cond: Cond, pub left_from: Wires, pub right_from: Wires, pub or: bool }
/// Something a decider sends: a signal, with its value on the chosen wires or a fixed one.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Send { pub sig: Option<Sig>, pub count: bool, pub from: Wires, pub value: i32 }
impl Default for Send { fn default() -> Send { Send { sig: None, count: true, from: Wires::default(), value: 1 } } }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Decide { pub when: Vec<Clause>, pub then: Vec<Send>, pub other: Vec<Send> }
impl Default for Decide { fn default() -> Decide { Decide { when: vec![Clause::default()], then: vec![Send::default()], other: vec![] } } }
/// The signals of a constant combinator, in groups that can be named and switched off one by one.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Group { pub name: String, pub on: bool, pub rows: Vec<Option<(Sig, i32)>>, /** All its values are multiplied by this, in thousandths. */ #[serde(default = "crate::personal::once")] pub times: i32 }
impl Default for Group { fn default() -> Group { Group { name: String::new(), on: true, rows: vec![], times: 1000 } } }
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Select { #[default] Input, Count, Random, Stack, Time }
impl Select { pub const ALL: [(Select, &'static str); 5] = [(Select::Input, "Select input"), (Select::Count, "Count inputs"), (Select::Random, "Random input"), (Select::Stack, "Stack size"), (Select::Time, "Time")]; }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Selector { pub mode: Select, pub rising: bool, pub cmp: Cmp, pub index: Value, pub count: Option<Sig>, pub every: i32, pub time: [Option<Sig>; 3] }
impl Default for Selector { fn default() -> Selector { Selector { mode: Select::Input, rising: false, cmp: Cmp::Equal, index: Value::Num(0), count: None, every: 1, time: [Some(Sig::virt("T")), Some(Sig::virt("D")), Some(Sig::virt("L"))] } } }
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Colors { /** Red, green and so on, whichever comes first. */ #[default] Mapping, /** How much red, green and blue, from 0 to 255. */ Parts, /** All three in one number. */ Packed }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Lamp { pub color: [u8; 3], pub always: bool, pub colors: bool, pub way: Colors, pub parts: [Option<Sig>; 3], pub packed: Option<Sig> }
impl Default for Lamp { fn default() -> Lamp { Lamp { color: [255, 255, 191], always: false, colors: false, way: Colors::Mapping, parts: [Some(Sig::virt("red")), Some(Sig::virt("green")), Some(Sig::virt("blue"))], packed: Some(Sig::virt("white")) } } }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Speaker { pub volume: i32, pub volume_sig: Option<Sig>, pub scope: u8, pub polyphony: bool, pub pitch: bool, pub instrument: u8, pub note: u8, pub stop: bool, pub alert: bool, pub on_map: bool, pub icon: Option<Sig>, pub text: String }
impl Default for Speaker { fn default() -> Speaker { Speaker { volume: 100, volume_sig: None, scope: 0, polyphony: false, pitch: false, instrument: 0, note: 0, stop: false, alert: false, on_map: true, icon: None, text: String::new() } } }
/// A message of a display panel, and the condition it is shown on when wired.
#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
pub struct Message { pub cond: Cond, pub icon: Option<Sig>, pub text: String }
#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
pub struct Panel { pub icon: Option<Sig>, pub text: String, pub always: bool, pub on_map: bool, pub list: Vec<Message> }
/// The most messages a panel holds, and letters an alert or a message has.
pub const MESSAGES: usize = 100;
pub const LETTERS: usize = 150;

/// What only one kind of building has.
#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
pub enum Part { #[default] None, Arith(Arith), Decide(Decide), Constant { on: bool, groups: Vec<Group> }, Selector(Selector), Lamp(Lamp), Speaker(Speaker), Panel(Panel), Switch { on: bool } }

/// All the circuit settings of a building.
#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Circuit {
    /// Switched by a condition on the signals that reach it, and by one on what the logistic network around it holds. Both must hold.
    pub enable: bool, pub cond: Cond, pub robots: bool, pub stock: Cond,
    pub ops: Vec<(Op, Option<Sig>)>, pub mode: u8,
    /// A splitter's conditions for its left and right input and its left and right output.
    #[serde(skip_serializing_if = "blank")] pub sides: [Cond; 4],
    pub part: Part, #[serde(skip_serializing_if = "String::is_empty")] pub note: String,
    /// The technology a lab chooses when its condition holds.
    #[serde(skip_serializing_if = "Option::is_none")] pub tech: Option<u16>,
    /// A chest that its condition has shut for the robots just now.
    #[serde(skip_serializing_if = "no")] pub shut: bool,
}
fn blank(c: &[Cond; 4]) -> bool { *c == [Cond::default(); 4] }
impl Circuit {
    /// The settings a building starts with when it is first wired.
    pub fn fresh(p: &Protos, e: Id) -> Circuit {
        let q = &p.ents[e as usize];
        let part = match q.kind {
            Kind::Combinator => match q.id.split('-').next() { Some("arithmetic") => Part::Arith(Arith::default()), Some("decider") => Part::Decide(Decide::default()), Some("selector") => Part::Selector(Selector::default()), _ => Part::Constant { on: true, groups: vec![Group::default()] } },
            Kind::Lamp => Part::Lamp(Lamp::default()), Kind::Speaker => Part::Speaker(Speaker::default()), Kind::Panel => Part::Panel(Panel::default()), Kind::Switch => Part::Switch { on: false }, _ => Part::None,
        };
        Circuit { ops: rows(p, e).iter().filter(|r| r.on).map(|r| (r.op, r.sig.map(Sig::virt))).collect(), part, enable: q.kind == Kind::Speaker, mode: (q.kind == Kind::Belt || q.kind == Kind::Inserter) as u8, ..Default::default() }
    }
    pub fn has(&self, op: Op) -> bool { self.ops.iter().any(|o| o.0 == op) }
    /// The signal of something that is switched on.
    pub fn sig(&self, op: Op) -> Option<Sig> { self.ops.iter().find(|o| o.0 == op).and_then(|o| o.1) }
    pub fn set(&mut self, op: Op, on: bool, sig: Option<Sig>) { self.ops.retain(|o| o.0 != op); if on { self.ops.push((op, sig)); self.ops.sort_by_key(|o| o.0); } }
    /// Do signals choose a setting of it?
    fn rules(&self) -> bool { self.ops.iter().any(|o| o.0 >= Op::SetRecipe) }
    /// Does it listen to its wires or to the robots at all?
    fn listens(&self) -> bool { self.enable || self.robots || !matches!(self.part, Part::None) || self.ops.iter().any(|o| o.0 >= Op::SetRecipe) }
}

// ---- networks ----

/// Which networks each wired building is on, worked out from the wires whenever something is built or wired.
#[derive(Default)]
pub struct Web {
    /// By entity: the networks on its input, red and green, and on its output, or -1.
    pub at: BTreeMap<u32, [i32; 4]>,
    pub n: usize,
    /// Buildings that tell or heed something, in order of id, and whether anything in the world does.
    pub users: Vec<u32>, pub any: bool,
    /// The tracks of the belt that a belt reading "all belts" belongs to.
    pub lines: BTreeMap<u32, Vec<u32>>,
}
impl Web {
    pub fn of(w: &World, p: &Protos) -> Web {
        let mut ix: BTreeMap<(u32, u8, Hue), usize> = BTreeMap::new();
        let mut up: Vec<usize> = vec![];
        fn root(up: &mut Vec<usize>, mut a: usize) -> usize { while up[a] != a { up[a] = up[up[a]]; a = up[a]; } a }
        let mut web = Web::default();
        for e in w.iter() {
            let k = p.ents[e.p as usize].kind;
            let wired = e.cables.iter().any(|c| c.hue != Hue::Copper);
            if k != Kind::Pole && (e.setup.circuit.is_some() || wired) { web.users.push(e.id); web.any = true; }
            if !wired { continue; }
            web.any = true;
            // Radars pass on what reaches them to all others, each color by itself.
            for c in &e.cables { if c.hue == Hue::Copper { continue; } for n in [(e.id, c.from, c.hue), (c.to, c.into, c.hue)] { ix.entry(n).or_insert_with(|| { up.push(up.len()); up.len() - 1 }); } let (a, b) = (root(&mut up, ix[&(e.id, c.from, c.hue)]), root(&mut up, ix[&(c.to, c.into, c.hue)])); up[a.max(b)] = a.min(b); }
        }
        for hue in [Hue::Red, Hue::Green] {
            let mut first = None;
            for e in w.iter().filter(|e| p.ents[e.p as usize].kind == Kind::Radar) { if let Some(i) = ix.get(&(e.id, 0, hue)) { let a = root(&mut up, *i); match first { None => first = Some(a), Some(b) => { let b = root(&mut up, b); up[a.max(b)] = a.min(b); } } } }
        }
        let mut num: BTreeMap<usize, i32> = BTreeMap::new();
        for ((id, term, hue), i) in &ix {
            let r = root(&mut up, *i);
            let n = num.len() as i32;
            let n = *num.entry(r).or_insert(n);
            web.at.entry(*id).or_insert([-1; 4])[(*term * 2 + (*hue == Hue::Green) as u8) as usize] = n;
        }
        web.n = num.len();
        web
    }
    /// The belts joined end to end with this one, below ground too, but not through splitters or from the side.
    pub fn line(l: &crate::layout::Layout, id: u32) -> Vec<u32> {
        use crate::layout::Join;
        let Some(at) = l.link_ix.get(&(id, 0)) else { return vec![] };
        let single = |i: usize| l.links.get(i).map_or(false, |k| l.link_ix.get(&(k.id, 1)).is_none());
        let (mut v, mut seen) = (vec![id], std::collections::BTreeSet::from([at]));
        let mut i = at;
        while l.links[i].join == Join::Straight { let k = &l.links[i]; let Some(n) = l.link_ix.get(&(k.next, k.next_track)) else { break }; if !single(n) || !seen.insert(n) { break; } v.push(l.links[n].id); i = n; }
        let mut i = at;
        while let Some(f) = l.feeds[i].iter().filter(|f| **f != u32::MAX).map(|f| *f as usize).find(|f| l.links[*f].join == Join::Straight && single(*f)) { if !seen.insert(f) { break; } v.push(l.links[f].id); i = f; }
        v
    }
}

/// What circuits remember from one tick to the next.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    /// What each combinator sends, worked out from the networks as they were a tick before.
    pub sent: BTreeMap<u32, Signals>,
    /// Things told for one tick only.
    pub pulses: Vec<(u32, Sig, i32)>,
    /// The signal a random selector chose, and the ticks until the next choice.
    pub picks: BTreeMap<u32, (i32, Option<Sig>)>,
    /// What an ore patch held when last counted, and when.
    pub patches: BTreeMap<u32, (u64, Vec<(Id, i64)>)>,
    /// The end of the wire in hand that was clicked last.
    pub anchor: Option<crate::wires::End>,
    /// Walls whose gates someone is coming to.
    pub sensed: std::collections::BTreeSet<u32>,
    /// Buildings with a setting that signals choose just now.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")] pub ruled: std::collections::BTreeSet<u32>,
    /// Speakers sounding: since when, the last time a note began, and its pitch.
    pub sounding: BTreeMap<u32, (u64, u64, i32)>,
}
/// Values on the networks after the last tick. Worked out again whenever the layout changes, so it is not saved.
#[derive(Default)]
pub struct Live { pub version: u64, pub nets: Vec<Signals>, /** Networks that carry what they carried a tick ago, and combinators that worked then: those need not work it out again. */ same: Vec<bool>, worked: std::collections::BTreeSet<u32>, /** By entity: switched off by a condition. */ pub off: Vec<bool>, /** The same by robots' network contents. */ stock: Vec<Option<Signals>> }

/// The colors that color signals stand for, in the order in which a lamp looks for them.
pub const HUES: [(&str, [u8; 3]); 9] = [("red", [255, 32, 24]), ("green", [40, 230, 60]), ("blue", [50, 90, 255]), ("yellow", [255, 220, 30]), ("pink", [255, 60, 220]), ("cyan", [40, 230, 240]), ("white", [255, 255, 255]), ("grey", [140, 140, 140]), ("black", [30, 30, 30])];
/// What a programmable speaker can play, with the notes of each.
pub const INSTRUMENTS: [(&str, usize); 12] = [("Alarms", 6), ("Miscellaneous", 5), ("Drum kit", 17), ("Piano", 48), ("Bass", 36), ("Lead", 36), ("Sawtooth", 36), ("Square", 36), ("Celesta", 36), ("Vibraphone", 36), ("Plucked", 36), ("Steel drum", 36)];
static NOTHING: Signals = Signals(vec![]);
fn whole(n: i64) -> i32 { ((n + 500).div_euclid(1000)) as i32 }

impl Game {
    /// The circuit settings of a building; those it would start with if it has none yet.
    pub fn circuit(&self, e: &Ent) -> Circuit { e.setup.circuit.as_deref().cloned().unwrap_or_else(|| Circuit::fresh(&self.p, e.p)) }
    /// Is a red or green wire tied to it?
    pub fn wired(&self, id: u32) -> bool { self.layout.web.at.contains_key(&id) }
    /// What reaches a terminal by the red and by the green wire.
    pub fn on_wires(&self, id: u32, term: u8) -> (&Signals, &Signals) {
        let Some(at) = self.layout.web.at.get(&id) else { return (&NOTHING, &NOTHING) };
        let net = |k: i32| if k < 0 { &NOTHING } else { self.live.nets.get(k as usize).unwrap_or(&NOTHING) };
        (net(at[term as usize * 2]), net(at[term as usize * 2 + 1]))
    }
    /// The signals that reach a building, red and green added up.
    pub fn signals(&self, id: u32) -> Signals { let (r, g) = self.on_wires(id, 0); r.plus(g) }
    /// Has a condition switched this off?
    pub fn off(&self, id: u32) -> bool { self.live.off.get(id as usize).copied().unwrap_or(false) }
    /// Is its circuit condition, of a kind that acts when met (a gate to open, a mine to go off, a signal to close), met now?
    pub fn told_to(&self, id: u32) -> bool { let Some(c) = self.s.world.get(id).and_then(|e| e.setup.circuit.as_deref()) else { return false }; c.enable && self.wired(id) && c.cond.test(&self.signals(id)) }
    /// Whether something that acts on its condition is in the charge of one, and if so whether that holds now.
    pub fn ruled_by(&self, id: u32) -> Option<bool> {
        let e = self.s.world.get(id)?; let c = e.setup.circuit.as_deref()?;
        if !self.ruled(e, c) { return None; }
        Some((!(c.enable && self.wired(id)) || c.cond.test(&self.signals(id))) && (!c.robots || self.stock_at(e).map_or(true, |s| c.stock.test(&s))))
    }
    /// A row of gates that someone is at (or not): should it be open, and is that the doing of a circuit network?
    pub fn gate_rule(&mut self, row: &[u32], comes: bool) -> (bool, bool) {
        if !self.layout.web.any { return (comes, false); }
        let (mut open, mut held) = (comes, false);
        let walls: Vec<u32> = row.iter().filter_map(|i| self.s.world.get(*i)).flat_map(|e| (0..4).map(move |d| (e.x + DX[d], e.y + DY[d]))).filter_map(|t| self.s.world.at(t.0, t.1)).filter(|o| self.p.ents[o.p as usize].kind == Kind::Wall).map(|o| o.id).filter(|i| self.wired(*i)).collect();
        for w in walls {
            if comes { self.s.circuits.sensed.insert(w); } else { self.s.circuits.sensed.remove(&w); }
            if let Some(on) = self.ruled_by(w) { open = if held { open || on } else { on }; held = true; }
        }
        (open, held)
    }
    /// Does a lab choose what is researched?
    pub fn research_ruled(&self) -> bool { self.layout.web.any && self.layout.web.users.iter().any(|i| self.lab_choice(*i).is_some()) }
    fn lab_choice(&self, id: u32) -> Option<(usize, bool)> { let e = self.s.world.get(id)?; if self.p.ents[e.p as usize].kind != Kind::Lab || !self.wired(id) { return None; } let c = e.setup.circuit.as_deref()?; if !c.has(Op::SetResearch) { return None; } Some((c.tech? as usize, c.cond.test(&self.signals(id)))) }
    /// Labs that choose the research put it first when their condition holds.
    pub fn research_told(&mut self, q: &mut Vec<usize>) {
        if !self.layout.web.any { return; }
        for id in &self.layout.web.users { if let Some((t, true)) = self.lab_choice(*id) { let x = &self.p.techs[t]; if q.first() != Some(&t) && !self.s.research.done[t] && x.trigger.is_none() && x.prereqs.iter().all(|k| self.s.research.done[*k]) { q.retain(|k| *k != t); q.insert(0, t); q.truncate(7); self.s.research.current = Some(t); } return; } }
    }
    /// What the logistic network that covers a building holds, or None outside one.
    pub fn stock_at(&self, e: &Ent) -> Option<Signals> {
        let o = self.layout.robots.ports.iter().find(|o| (e.cx2() - o.cx).abs().max((e.cy2() - o.cy).abs()) < o.reach)?;
        Some(Signals::of(&self.robot_stock(o.net).iter().map(|x| (Sig::Item(x.0), x.1 as i32)).collect::<Vec<_>>()))
    }
    fn covered_by(&self, e: &Ent) -> Option<usize> { self.layout.robots.ports.iter().find(|o| (e.cx2() - o.cx).abs().max((e.cy2() - o.cy).abs()) < o.reach).map(|o| o.net) }

    /// Tell something for one tick, if the building is set to.
    pub fn pulse(&mut self, id: u32, op: Op, sig: Option<Sig>, n: i32) {
        if !self.layout.web.any || !self.wired(id) { return; }
        let Some(c) = self.s.world.get(id).and_then(|e| e.setup.circuit.as_deref()) else { return };
        if !c.has(op) { return; }
        if let Some(s) = sig.or(c.sig(op)) { self.s.circuits.pulses.push((id, s, n)); }
    }

    /// At the start of a tick: every building heeds the signals as they stood after the last one.
    pub fn circuits_heed(&mut self) {
        // Whoever has lost the wire, or no longer lets signals rule, goes back to what was set by hand.
        if !self.s.circuits.ruled.is_empty() { let mut ruled = std::mem::take(&mut self.s.circuits.ruled); ruled.retain(|id| {
            let stays = self.layout.web.any && self.wired(*id);
            let Some(e) = self.s.world.get_mut(*id) else { return false };
            if e.setup.told.is_none() { return false; }
            if !stays || !e.setup.circuit.as_ref().map_or(false, |c| c.rules()) { e.setup = e.setup.by_hand(); return false; }
            true
        }); self.s.circuits.ruled = ruled; }
        if !self.layout.web.any { self.s.circuits.pulses.clear(); if !self.live.off.is_empty() { self.live = Live::default(); } return; }
        if self.live.version != self.layout.version { self.circuits_add_up(); }
        self.s.circuits.pulses.clear();
        self.live.off.clear(); self.live.off.resize(self.s.world.ents.len(), false);
        self.live.stock.clear(); self.live.stock.resize(self.layout.robots.n, None);
        let mut switched = false;
        for id in self.layout.web.users.clone() {
            let Some(e) = self.s.world.get(id) else { continue };
            let Some(c) = e.setup.circuit.as_deref().filter(|c| c.listens()) else { continue };
            let k = self.p.ents[e.p as usize].kind;
            let wired = self.wired(id);
            let sig = if wired { self.signals(id) } else { Signals::default() };
            // With neither wire nor robots around, conditions say nothing.
            let mut on = !(c.enable && wired && heeds(k).is_some()) || c.cond.test(&sig);
            if c.robots && heeds_robots(k) { if let Some(n) = self.covered_by(e) {
                let stock = match self.live.stock[n].take() { Some(s) => s, None => self.stock_at(e).unwrap() };
                on &= c.stock.test(&stock);
                self.live.stock[n] = Some(stock);
            } }
            match k {
                Kind::Switch => { let by_hand = matches!(c.part, Part::Switch { on: true }); let asked = (c.enable && wired) || c.robots; let to = if asked { on } else { by_hand }; if e.active != to { self.s.world.get_mut(id).unwrap().active = to; switched = true; } }
                Kind::Speaker => {}
                Kind::Wall | Kind::Mine | Kind::Signal | Kind::Lab => {}
                Kind::Chest => { let shut = !on; if c.shut != shut { if let Some(c) = self.s.world.get_mut(id).unwrap().setup.circuit.as_deref_mut() { c.shut = shut; } } }
                Kind::Belt => { self.live.off[id as usize] = !on; let marked = self.s.player.plans.decon.contains_key(&id); self.layout.hold(id, !on || marked); }
                _ => self.live.off[id as usize] = !on,
            }
            if wired { self.heed_settings(id, k, &sig); }
        }
        if switched { let mut l = std::mem::take(&mut self.layout); l.power(&self.s.world, &self.p); self.layout = l; }
    }
    /// Belts that a condition stopped stay so when the map has changed.
    pub fn hold_belts(&mut self) { for id in self.layout.web.users.clone() { if self.off(id) && self.s.world.get(id).map_or(false, |e| self.p.ents[e.p as usize].kind == Kind::Belt) { self.layout.hold(id, true); } } }
    /// Let signals choose recipes, filters and the like.
    fn heed_settings(&mut self, id: u32, k: Kind, sig: &Signals) {
        let e = self.s.world.get(id).unwrap();
        let c = e.setup.circuit.as_deref().unwrap();
        if !c.rules() { return; }
        let p = self.p.clone();
        let items = |fluid: bool, most: usize| -> Vec<Id> { let mut v: Vec<Sig> = sig.0.iter().filter(|x| x.1 > 0 && x.0.item().map_or(false, |i| p.fluid(i) == fluid)).map(|x| x.0).collect(); v.sort_by_key(|s| s.rank(&p)); v.truncate(most); v.into_iter().filter_map(|s| s.item()).collect() };
        let mut set = e.setup.by_hand();
        let own = set.clone();
        let mut t = Told::default();
        let hand = self.hand_size(&p.ents[e.p as usize]);
        match k {
            Kind::Inserter => {
                if c.has(Op::SetFilters) { set.filters = items(false, 5); }
                if let Some(s) = c.sig(Op::SetHand) { set.hand = sig.get(s).clamp(1, hand.max(1) as i32) as u8; }
            }
            Kind::Mover if c.has(Op::SetFilter) => set.filters = items(true, 1),
            Kind::Chest | Kind::Pad if c.has(Op::SetRequests) => { let mut v: Vec<(Sig, i32)> = sig.listed(&p); v.retain(|x| x.1 > 0 && x.0.item().map_or(false, |i| !p.fluid(i))); t.asks = v.iter().map(|x| (x.0.item().unwrap(), x.1 as u32)).collect(); }
            Kind::Splitter => {
                let side = |a: &Cond, b: &Cond| match (a.test(sig), b.test(sig)) { (true, _) => -1, (_, true) => 1, _ => 0 };
                if c.has(Op::InSides) { set.prio[0] = side(&c.sides[0], &c.sides[1]); }
                if c.has(Op::OutSides) { set.prio[1] = side(&c.sides[2], &c.sides[3]); }
                if c.has(Op::SetFilter) { set.filters = if c.has(Op::OutSides) && set.prio[1] != 0 { items(false, 1) } else { vec![] }; }
            }
            Kind::Turret | Kind::Laser | Kind::Flame => {
                // The larger the signal of a kind of enemy, the higher it stands; equal ones as the game lists them.
                if c.has(Op::SetTargets) {
                    let mut v: Vec<(Sig, i32)> = sig.listed(&p); v.retain(|x| x.1 > 0); v.sort_by_key(|x| -(x.1 as i64));
                    set.targets = v.iter().filter_map(|x| if let Sig::Virt(n) = x.0 { crate::aims::Prey::find(&p, VIRTUAL[n as usize].0) } else { None }).take(crate::aims::LIST).collect();
                }
                if c.has(Op::OnlyTargets) { set.only_targets = c.sides[0].test(sig); }
            }
            Kind::Assembler if c.has(Op::SetRecipe) => {
                // A craft that has begun is finished first. The first signal that names something this machine can make wins.
                if e.active { return; }
                let (ep, now) = (e.p, e.recipe.map(|r| r as usize));
                let to = sig.listed(&p).into_iter().filter(|x| x.1 > 0).filter_map(|x| x.0.item()).find_map(|i| self.main_recipe(ep, i));
                if to != now {
                    let back = self.set_recipe(id, to);
                    // What was in it stays there to be taken out.
                    let e = self.s.world.get_mut(id).unwrap(); for s in back { match e.out.iter_mut().skip(1).find(|o| o.n > 0 && o.item == s.item) { Some(o) => o.n += s.n, None => e.out.push(s) } }
                }
                return;
            }
            _ => return,
        }
        let c = own.circuit.as_deref().unwrap();
        if c.has(Op::SetFilters) || c.has(Op::SetFilter) { t.filters = Some(own.filters); }
        if set.hand != own.hand { t.hand = Some(own.hand); }
        for k in 0..2 { if set.prio[k] != own.prio[k] { t.prio[k] = Some(own.prio[k]); } }
        if c.has(Op::SetTargets) { t.targets = Some(own.targets); }
        if set.only_targets != own.only_targets { t.only_targets = Some(own.only_targets); }
        if t != Told::default() { set.told = Some(Box::new(t)); self.s.circuits.ruled.insert(id); }
        let e = self.s.world.get_mut(id).unwrap();
        if e.setup != set { e.setup = set; }
    }
    /// The recipe that a signal for this item or fluid means to a machine: the usual one, if the machine makes it and it is researched.
    pub fn main_recipe(&self, e: Id, item: Id) -> Option<usize> {
        let ok = |r: &usize| self.p.makes(e, *r) && self.s.research.enabled[*r];
        let r = &self.p.recipes;
        (0..r.len()).filter(ok).find(|i| r[*i].id == self.p.items[item as usize].id).or_else(|| (0..r.len()).filter(ok).find(|i| r[*i].item == item)).or_else(|| (0..r.len()).filter(ok).find(|i| r[*i].products.iter().any(|x| x.0 == item)))
    }

    /// At the end of a tick: combinators work out what they send from the networks as they were, and then every network adds up what it is told.
    pub fn circuits_settle(&mut self, sat: &[i64]) {
        if !self.layout.web.any { if !self.s.circuits.sent.is_empty() { self.s.circuits.sent.clear(); } return; }
        self.refresh();
        if self.live.version != self.layout.version { self.circuits_add_up(); }
        for (id, i) in std::mem::take(&mut self.s.world.entered) { if self.s.world.get(id).and_then(|e| e.setup.circuit.as_ref()).map_or(false, |c| c.mode == 0) { self.pulse(id, Op::Contents, Some(Sig::Item(i)), 1); } }
        let mut sent = BTreeMap::new();
        let (mut before, mut worked) = (std::mem::take(&mut self.s.circuits.sent), std::collections::BTreeSet::new());
        for id in self.layout.web.users.clone() {
            let Some(e) = self.s.world.get(id) else { continue };
            let k = self.p.ents[e.p as usize].kind;
            // What is marked for removal has stopped.
            if matches!(k, Kind::Speaker | Kind::Combinator) && self.p.ents[e.p as usize].power > 0 && self.s.player.plans.decon.contains_key(&id) { self.s.circuits.sounding.remove(&id); continue; }
            if k == Kind::Speaker { self.sound(id, sat); continue; }
            if k != Kind::Combinator { continue; }
            let q = &self.p.ents[e.p as usize];
            let n = self.layout.net.get(id as usize).copied().unwrap_or(-1);
            if q.power > 0 && (n < 0 || sat.get(n as usize).map_or(true, |s| *s == 0)) { continue; }
            let steady = self.live.worked.contains(&id) && !matches!(e.setup.circuit.as_deref().map(|c| &c.part), Some(Part::Selector(s)) if matches!(s.mode, Select::Random | Select::Time))
                && self.layout.web.at.get(&id).map_or(true, |at| at[..2].iter().all(|k| *k < 0 || self.live.same.get(*k as usize) == Some(&true)));
            let o = if steady { before.remove(&id).unwrap_or_default() } else { self.combine(id) };
            worked.insert(id);
            if !o.is_empty() { sent.insert(id, o); }
        }
        self.s.circuits.sent = sent;
        self.live.worked = worked;
        self.s.circuits.picks.retain(|id, _| self.layout.web.users.binary_search(id).is_ok());
        self.s.circuits.sensed.retain(|id| self.layout.web.at.contains_key(id));
        self.s.circuits.sounding.retain(|id, _| self.layout.web.users.binary_search(id).is_ok());
        self.circuits_add_up();
    }
    /// Add up what is told on each network.
    fn circuits_add_up(&mut self) {
        let mut nets = vec![Signals::default(); self.layout.web.n];
        let mut patches = std::mem::take(&mut self.s.circuits.patches);
        for (id, at) in &self.layout.web.at {
            let Some(e) = self.s.world.get(*id) else { continue };
            let k = self.p.ents[e.p as usize].kind;
            if k == Kind::Pole { continue; }
            let told; let (out, to) = if k == Kind::Combinator { (self.s.circuits.sent.get(id).unwrap_or(&NOTHING), if two_sided(&self.p, e.p) { 2 } else { 0 }) } else { told = self.tells(e, &mut patches); (&told, 0) };
            if out.is_empty() { continue; }
            for n in &at[to..to + 2] { if *n >= 0 { nets[*n as usize].merge(out); } }
        }
        patches.retain(|id, _| self.layout.web.at.contains_key(id));
        self.s.circuits.patches = patches;
        for (id, s, n) in &self.s.circuits.pulses { if let Some(at) = self.layout.web.at.get(id) { for k in &at[..2] { if *k >= 0 { nets[*k as usize].add(*s, *n); } } } }
        let known = self.live.version == self.layout.version && self.live.nets.len() == nets.len();
        self.live.same = if known { nets.iter().zip(&self.live.nets).map(|(a, b)| a == b).collect() } else { self.live.worked.clear(); vec![false; nets.len()] };
        self.live.nets = nets;
        self.live.version = self.layout.version;
    }

    /// What a building tells its networks now.
    pub fn tells(&self, e: &Ent, patches: &mut BTreeMap<u32, (u64, Vec<(Id, i64)>)>) -> Signals {
        let mut o = Signals::default();
        let Some(c) = e.setup.circuit.as_deref() else { return o };
        if c.ops.is_empty() { return o; }
        let p = &self.p;
        let q = &p.ents[e.p as usize];
        let stacks = |o: &mut Signals, v: &[Stack]| for s in v { o.add(Sig::Item(s.item), s.n as i32); };
        let fuel = |o: &mut Signals| { stacks(o, &[e.fuel]); if e.energy > 0 && p.items.get(e.fuel.item as usize).map_or(false, |i| i.fuel_j > 0) { o.add(Sig::Item(e.fuel.item), 1); } };
        for (op, sig) in &c.ops {
            let tell = |o: &mut Signals, n: i64| if let Some(s) = sig { o.add(*s, wrap(n)); };
            match (op, q.kind) {
                (Op::Contents, Kind::Belt) => {
                    if c.mode == 0 { continue; }
                    let one = vec![e.id];
                    for i in if c.mode == 2 { self.layout.web.lines.get(&e.id).unwrap_or(&one) } else { &one } { if let Some(b) = self.s.world.get(*i) { for t in &b.tracks { for l in &t.lanes { for x in l { o.add(Sig::Item(x.0), 1); } } } } }
                }
                (Op::Contents, Kind::Inserter) => if c.mode == 1 { stacks(&mut o, &[e.held]) },
                (Op::Contents, Kind::Assembler | Kind::Furnace | Kind::Silo) => {
                    stacks(&mut o, &e.slots); stacks(&mut o, &e.out);
                    for f in &e.fl { o.add(Sig::Item(f.0), whole(f.1)); }
                    if let (true, true, Some(r)) = (c.has(Op::Crafting), e.active, e.recipe) { for x in &p.recipes[r as usize].ingr { o.add(Sig::Item(x.0), x.1 as i32); } }
                    if c.has(Op::Fuel) && q.burner { fuel(&mut o); }
                }
                (Op::Contents, Kind::Chest | Kind::Pad | Kind::Lab) => stacks(&mut o, &e.slots),
                (Op::Contents, Kind::Pipe | Kind::PipeGround | Kind::Tank) => if let Some(s) = self.layout.seg_of.get(&(e.id, 0)) { let g = &self.layout.segs[s]; if let Some(f) = g.fluid { o.add(Sig::Item(f), whole(if c.mode == 1 { g.amount } else { g.amount * q.fluid * 1000 / g.cap.max(1) })); } },
                (Op::Contents, Kind::Roboport) => if let Some(n) = self.layout.robots.port(e.id).map(|r| r.net) { for (i, k) in if c.mode == 0 { self.robot_stock(n) } else { self.unmet(n) } { o.add(Sig::Item(i), k as i32); } },
                (Op::Fuel, Kind::Reactor) => stacks(&mut o, &[e.fuel, e.held]),
                (Op::Fuel, Kind::Boiler) => fuel(&mut o),
                (Op::Heat, _) => tell(&mut o, self.degrees(e)),
                (Op::Player, _) => if self.s.circuits.sensed.contains(&e.id) { tell(&mut o, 1) },
                (Op::Ingredients, _) => if let Some(r) = e.recipe.filter(|_| q.kind != Kind::Furnace || e.active) { for x in &p.recipes[r as usize].ingr { o.add(Sig::Item(x.0), x.1 as i32); } } else if let Some(r) = e.slots.first().and_then(|s| s.get()).filter(|_| q.kind == Kind::Furnace).and_then(|i| self.smelts(i)) { for x in &p.recipes[r].ingr { o.add(Sig::Item(x.0), x.1 as i32); } },
                (Op::Working, _) => if e.active && !self.off(e.id) && matches!(e.status, Status::Working | Status::LowPower) { tell(&mut o, 1) },
                (Op::Empty, _) => tell(&mut o, e.slots[..e.setup.open(e.slots.len())].iter().filter(|s| s.n == 0).count() as i64),
                (Op::Charge, _) => tell(&mut o, (e.energy * 200 / q.store.max(1) + 1) / 2),
                (Op::FluidHeat, _) => if let Some(g) = self.layout.seg_of.get(&(e.id, 0)).map(|s| &self.layout.segs[s]).filter(|g| g.amount > 0) { if let Some(f) = g.fluid { tell(&mut o, if f == p.steam { crate::heat::steam_degrees(g.warmth()) } else { 15 }); } },
                (Op::Ammo, Kind::Flame) => if let Some(g) = self.layout.seg_of.get(&(e.id, 0)).map(|s| &self.layout.segs[s]) { if let Some(f) = g.fluid { o.add(Sig::Item(f), whole(g.amount * q.fluid * 1000 / g.cap.max(1))); } },
                (Op::Ammo, k) => { stacks(&mut o, &e.slots); if k == Kind::Turret && e.held.n > 0 { o.add(Sig::Item(e.held.item), 1); } }
                (Op::Ore, Kind::Pumpjack) => o.add(Sig::Item(p.crude), (self.well(e) * q.rate / 100) as i32),
                (Op::Ore, _) => {
                    if c.mode == 0 { for (i, n) in self.ore_under(e.p, e.x, e.y) { o.add(Sig::Item(i), n as i32); } continue; }
                    let now = self.s.world.tick;
                    let v = patches.entry(e.id).or_insert((0, vec![]));
                    if v.0 <= now { *v = (now + 60, self.patch(e)); }
                    for (i, n) in &v.1 { o.add(Sig::Item(*i), (*n).min(i32::MAX as i64) as i32); }
                }
                (Op::Cost, _) => if let Some(t) = self.s.research.current { for i in &p.techs[t].packs { o.add(Sig::Item(*i), self.cost(t).min(i32::MAX as i64) as i32); } },
                (Op::Level, _) => if let Some(t) = self.s.research.current { tell(&mut o, self.level(t) as i64) },
                (Op::FreeCarriers | Op::Carriers | Op::FreeBuilders | Op::Builders | Op::Ports, Kind::Roboport) => if let Some(n) = self.layout.robots.port(e.id).map(|r| r.net) {
                    let c = self.robot_count(n);
                    tell(&mut o, match op { Op::FreeCarriers => c[1].0, Op::Carriers => c[1].1, Op::FreeBuilders => c[0].0, Op::Builders => c[0].1, _ => self.layout.robots.ports.iter().filter(|r| r.net == n).count() as u32 } as i64);
                },
                (op, k) if k.rail() => self.rail_tells(e, *op, *sig, &mut o),
                _ => {}
            }
        }
        o
    }
    /// All the ore joined to what lies under a drill, by kind.
    fn patch(&self, e: &Ent) -> Vec<(Id, i64)> {
        let (x0, y0, a) = self.drill_area(e.p, e.x, e.y);
        let w = &self.s.world;
        let ore = |x: i32, y: i32| World::ix(x, y).filter(|i| w.ore[*i].n > 0 && w.ore[*i].item != self.p.crude);
        let mut seen = std::collections::BTreeSet::new();
        let mut todo: Vec<(i32, i32)> = (y0..y0 + a).flat_map(|y| (x0..x0 + a).map(move |x| (x, y))).filter(|t| ore(t.0, t.1).is_some()).collect();
        let kinds: Vec<Id> = todo.iter().map(|t| w.ore[ore(t.0, t.1).unwrap()].item).collect();
        for t in &todo { seen.insert(*t); }
        let mut sum: BTreeMap<Id, i64> = BTreeMap::new();
        while let Some((x, y)) = todo.pop() {
            let o = w.ore[ore(x, y).unwrap()];
            *sum.entry(o.item).or_insert(0) += o.n as i64;
            if seen.len() > 40_000 { continue; }
            for dy in -1..=1 { for dx in -1..=1 { let t = (x + dx, y + dy); if ore(t.0, t.1).map_or(false, |i| kinds.contains(&w.ore[i].item)) && seen.insert(t) { todo.push(t); } } }
        }
        sum.into_iter().collect()
    }

    /// Requests that a logistic network has not met.
    fn unmet(&self, net: usize) -> Vec<(Id, u32)> {
        let mut m: BTreeMap<Id, u32> = BTreeMap::new();
        for (id, _) in self.layout.robots.chests.iter().filter(|c| c.1 == net) { let e = self.s.world.get(*id).unwrap(); for (i, n) in &e.setup.wanted().iter().map(|a| (a.item, a.min)).collect::<Vec<_>>() { let has: u32 = e.slots.iter().filter(|s| s.n > 0 && s.item == *i).map(|s| s.n).sum(); if *n > has { *m.entry(*i).or_insert(0) += n - has; } } }
        m.into_iter().collect()
    }
    /// An inserter has picked this up.
    pub fn took(&mut self, id: u32, i: Id, n: u32) { if self.layout.web.any && self.s.world.get(id).and_then(|e| e.setup.circuit.as_ref()).map_or(false, |c| c.mode == 0) { self.pulse(id, Op::Contents, Some(Sig::Item(i)), n as i32); } }
    /// Someone has changed the circuit settings of a building.
    pub fn circuits_changed(&mut self, id: u32) { if self.s.world.get(id).map_or(false, |e| e.setup.circuit.is_some()) || self.layout.web.users.binary_search(&id).is_ok() { self.s.world.version += 1; } }
    /// Copy only the conditions, between buildings that have little else in common. False if these two share none.
    pub fn paste_condition(&mut self, id: u32, of: Kind, s: &crate::plans::Settings) -> bool {
        const SHARE: [Kind; 4] = [Kind::Inserter, Kind::Lamp, Kind::Mover, Kind::Pump];
        let Some(e) = self.s.world.get(id) else { return false };
        let Some(c) = s.setup.circuit.clone().filter(|_| SHARE.contains(&of) && SHARE.contains(&self.p.ents[e.p as usize].kind)) else { return false };
        self.adjust(id, |_| {});
        let mut to = self.circuit(self.s.world.get(id).unwrap());
        (to.enable, to.cond, to.robots, to.stock) = (c.enable, c.cond, c.robots, c.stock);
        self.adjust(id, |s| s.circuit = Some(Box::new(to)));
        self.circuits_changed(id);
        true
    }

    // ---- lamps and speakers ----

    /// Is a condition in charge of this, by wire or by robots?
    fn ruled(&self, e: &Ent, c: &Circuit) -> bool { (c.enable && self.wired(e.id)) || (c.robots && self.covered_by(e).is_some()) }
    /// Should a lamp shine? By night, or whenever its condition holds.
    pub fn lit(&self, e: &Ent) -> bool {
        let dark = daylight(self.s.world.tick) < 500;
        let Some(c) = e.setup.circuit.as_deref() else { return dark };
        !self.off(e.id) && (self.ruled(e, c) || dark || matches!(&c.part, Part::Lamp(l) if l.always))
    }
    /// The color a lamp shines in.
    pub fn lamp_color(&self, e: &Ent) -> [u8; 3] {
        let Some(c) = e.setup.circuit.as_deref() else { return Lamp::default().color };
        let Part::Lamp(l) = &c.part else { return Lamp::default().color };
        if !l.colors || !self.wired(e.id) { return l.color; }
        let s = self.signals(e.id);
        match l.way {
            Colors::Mapping => HUES.iter().find(|h| s.get(Sig::virt(h.0)) > 0).map_or(l.color, |h| h.1),
            Colors::Parts => { let k = |i: usize| l.parts[i].map_or(0, |x| s.get(x).clamp(0, 255) as u8); [k(0), k(1), k(2)] }
            Colors::Packed => { let v = l.packed.map_or(0, |x| s.get(x)).clamp(0, 0xffffff); [(v >> 16) as u8, (v >> 8) as u8, v as u8] }
        }
    }
    /// A speaker plays while its condition holds: ten notes a second with polyphony, two without.
    fn sound(&mut self, id: u32, sat: &[i64]) {
        let e = self.s.world.get(id).unwrap();
        let Some(c) = e.setup.circuit.as_deref() else { return };
        let Part::Speaker(k) = &c.part else { return };
        let n = self.layout.net.get(id as usize).copied().unwrap_or(-1);
        let power = n >= 0 && sat.get(n as usize).map_or(false, |s| *s > 0);
        let sig = self.signals(id);
        let on = power && self.wired(id) && c.cond.test(&sig);
        let t = self.s.world.tick;
        if !on { self.s.circuits.sounding.remove(&id); return; }
        let note = if k.pitch { c.cond.left.map_or(0, |s| sig.get(s)) } else { k.note as i32 + 1 };
        let gap = if k.polyphony { 6 } else { 30 };
        let changed = k.stop;
        let s = self.s.circuits.sounding.entry(id).or_insert((t, 0, 0));
        if note > 0 && (t >= s.1 + gap || (changed && note != s.2)) { s.1 = t; s.2 = note; }
    }
    /// Alerts that speakers raise now: the speaker, its picture and its text.
    pub fn speaker_alerts(&self) -> Vec<(u32, Option<Sig>, String, bool)> { self.s.circuits.sounding.keys().filter_map(|id| { let e = self.s.world.get(*id)?; match &e.setup.circuit.as_deref()?.part { Part::Speaker(k) if k.alert => Some((*id, k.icon, k.text.clone(), k.on_map)), _ => None } }).collect() }
    // ---- groups shared with requests ----

    /// Everything a named group of constants holds, or a group of requests of that name.
    pub fn group_rows(&self, name: &str) -> Option<Vec<Option<(Sig, i32)>>> {
        if name.is_empty() { return None; }
        let own = self.s.world.iter().find_map(|e| match e.setup.circuit.as_deref().map(|c| &c.part) { Some(Part::Constant { groups, .. }) => groups.iter().find(|s| s.name == name).map(|s| s.rows.clone()), _ => None });
        own.or_else(|| self.groups().get(name).map(|l| l.iter().map(|a| Some((Sig::Item(a.item), a.min as i32))).collect()))
    }
    /// The named groups of constant combinators, as requests: what stands for no item asks for nothing.
    pub fn constant_groups(&self) -> Vec<(String, Vec<crate::personal::Ask>)> {
        self.s.world.iter().filter_map(|e| match e.setup.circuit.as_deref().map(|c| &c.part) { Some(Part::Constant { groups, .. }) => Some(groups), _ => None }).flatten().filter(|s| !s.name.is_empty()).map(|s| (s.name.clone(), self.asks_of(&s.rows, &[]))).collect()
    }
    fn asks_of(&self, rows: &[Option<(Sig, i32)>], was: &[crate::personal::Ask]) -> Vec<crate::personal::Ask> {
        rows.iter().flatten().filter_map(|r| r.0.item().filter(|i| r.1 >= 0 && !self.p.fluid(*i)).map(|i| crate::personal::Ask { item: i, min: r.1 as u32, max: was.iter().find(|a| a.item == i).and_then(|a| a.max) })).collect()
    }
    /// A named group of a constant combinator changed: all others of that name follow.
    pub fn share_group(&mut self, s: &Group) {
        self.each_constant(|g| if g.name == s.name { g.rows = s.rows.clone(); });
        let was = self.s.player.logi.sections.iter().chain(self.s.world.iter().flat_map(|e| &e.setup.groups)).find(|x| x.name == s.name).map(|x| x.asks.clone());
        if let Some(was) = was { let asks = self.asks_of(&s.rows, &was); self.sync(&crate::personal::Section { name: s.name.clone(), on: true, asks, times: 1000 }); }
    }
    /// A named group of requests changed: constants of that name keep what is no item and take the rest.
    pub fn constants_follow(&mut self, name: &str, asks: &[crate::personal::Ask]) {
        let p = self.p.clone();
        self.each_constant(|g| if g.name == name {
            let own = |s: Sig| s.item().map_or(true, |i| p.fluid(i));
            let same = g.rows.iter().flatten().filter(|r| !own(r.0) && r.1 >= 0).map(|r| (r.0, r.1)).eq(asks.iter().map(|a| (Sig::Item(a.item), a.min as i32)));
            if !same { g.rows.retain(|r| r.map_or(false, |r| own(r.0))); g.rows.splice(0..0, asks.iter().map(|a| Some((Sig::Item(a.item), a.min as i32)))); }
        });
    }
    /// Settings that arrive with a blueprint use the groups of this game where the names are known here.
    pub fn adopt_constants(&self, s: &mut Setup) { if let Some(Part::Constant { groups, .. }) = s.circuit.as_deref_mut().map(|c| &mut c.part) { for g in groups { if let Some(r) = self.group_rows(&g.name) { g.rows = r; } } } }
    fn each_constant(&mut self, mut f: impl FnMut(&mut Group)) {
        let ids: Vec<u32> = self.s.world.iter().filter(|e| matches!(e.setup.circuit.as_deref().map(|c| &c.part), Some(Part::Constant { .. }))).map(|e| e.id).collect();
        for id in ids { if let Some(Part::Constant { groups, .. }) = self.s.world.get_mut(id).unwrap().setup.circuit.as_deref_mut().map(|c| &mut c.part) { for g in groups { f(g); } } self.circuits_changed(id); }
    }
    /// What a display panel shows now, if anything.
    pub fn shown(&self, e: &Ent) -> Option<(Option<Sig>, String)> {
        let c = e.setup.circuit.as_deref()?;
        let Part::Panel(k) = &c.part else { return None };
        if !self.wired(e.id) { return (k.icon.is_some() || !k.text.is_empty()).then(|| (k.icon, k.text.clone())); }
        let s = self.signals(e.id);
        let m = k.list.iter().find(|m| m.cond.test(&s))?;
        let icon = if m.icon == Some(ANYTHING) && m.cond.left == Some(ANYTHING) { m.cond.first(&self.p, &s, &s).or(m.icon) } else { m.icon };
        Some((icon, m.text.clone()))
    }

    // ---- combinators ----

    /// What a combinator makes of its inputs now.
    fn combine(&mut self, id: u32) -> Signals {
        let e = self.s.world.get(id).unwrap();
        let Some(c) = e.setup.circuit.clone() else { return Signals::default() };
        let p = self.p.clone();
        let (red, green) = self.on_wires(id, 0);
        let both = red.plus(green);
        let from = |w: Wires| -> std::borrow::Cow<Signals> { use std::borrow::Cow::*; match (w.red, w.green) { (true, true) => Borrowed(&both), (true, false) => Borrowed(red), (false, true) => Borrowed(green), _ => Borrowed(&NOTHING) } };
        match &c.part {
            Part::Constant { on, groups } => { let mut o = Signals::default(); if *on { for g in groups.iter().filter(|g| g.on) { for (s, n) in g.rows.iter().flatten() { o.add(*s, (*n as i64 * g.times as i64 / 1000) as i32); } } } o }
            Part::Arith(a) => a.work(&from(a.a_from), &from(a.b_from)),
            Part::Decide(d) => d.work(&p, red, green, &both),
            Part::Selector(s) => {
                let (tick, seed) = (self.s.world.tick, self.s.world.seed);
                if s.mode != Select::Random { return s.work(&p, &both, tick); }
                let list = both.listed(&p);
                let mut k = self.s.circuits.picks.get(&id).copied().unwrap_or((s.every, None));
                k.0 -= 1;
                if k.0 <= 0 || k.0 > s.every || k.1.is_none() { k = (s.every.max(1), if list.is_empty() { None } else { Some(list[hash(seed ^ tick, id as i32, 17) as usize % list.len()].0) }); }
                self.s.circuits.picks.insert(id, k);
                Signals::of(&k.1.map(|x| (x, both_get(&list, x))).into_iter().collect::<Vec<_>>())
            }
            _ => Signals::default(),
        }
    }
}
fn both_get(l: &[(Sig, i32)], s: Sig) -> i32 { l.iter().find(|x| x.0 == s).map_or(0, |x| x.1) }

impl Arith {
    pub fn work(&self, a: &Signals, b: &Signals) -> Signals {
        let mut o = Signals::default();
        let Some(out) = self.out else { return o };
        let (la, lb) = (self.a == Value::Sig(EACH), self.b == Value::Sig(EACH));
        if !la && !lb { if out != EACH { o.add(out, self.sum.of(self.a.read(a), self.b.read(b))); } return o; }
        // With Each on both sides, every signal of either side is worked with its own namesake on the other.
        let both = if la && lb { let mut m = a.clone(); for x in &b.0 { if a.get(x.0) == 0 { m.0.push((x.0, 0)); } } m.0.sort_by_key(|x| x.0); Some(m) } else { None };
        for x in &both.as_ref().unwrap_or(if la { a } else { b }).0 {
            let v = self.sum.of(if la { a.get(x.0) } else { self.a.read(a) }, if lb { b.get(x.0) } else { self.b.read(b) });
            o.add(if out == EACH { x.0 } else { out }, v);
        }
        o
    }
}
impl Decide {
    /// Does it go through its inputs one by one?
    pub fn each(&self) -> bool { self.when.iter().any(|c| c.cond.left == Some(EACH)) }
    pub fn work(&self, p: &Protos, red: &Signals, green: &Signals, both: &Signals) -> Signals {
        let from = |w: Wires| match (w.red, w.green) { (true, true) => both, (true, false) => red, (false, true) => green, _ => &NOTHING };
        let met = |each: Option<Sig>| {
            let (mut any, mut all) = (false, true);
            for (i, c) in self.when.iter().enumerate() {
                if i > 0 && c.or { any |= all; all = true; }
                all = all && c.cond.test_on(from(c.left_from), from(c.right_from), each);
            }
            any || (all && !self.when.is_empty())
        };
        let mut o = Signals::default();
        if !self.each() {
            let ok = met(None);
            for s in if ok { &self.then } else { &self.other } {
                let see = from(s.from);
                let val = |k: Sig| if s.count { see.get(k) } else { s.value };
                match s.sig {
                    None | Some(EACH) => {}
                    Some(EVERYTHING) => for x in &see.0 { o.add(x.0, val(x.0)); },
                    Some(ANYTHING) => {
                        let hit = self.when.iter().filter(|c| ok && c.cond.left == Some(ANYTHING)).find_map(|c| c.cond.first(p, from(c.left_from), from(c.right_from)).filter(|k| see.get(*k) != 0));
                        if let Some(k) = hit.or_else(|| see.0.iter().map(|x| x.0).min_by_key(|k| k.rank(p))) { o.add(k, val(k)); }
                    }
                    Some(k) => o.add(k, val(k)),
                }
            }
            return o;
        }
        let mut inputs: Vec<Sig> = red.0.iter().chain(&green.0).map(|x| x.0).collect();
        inputs.sort_by_key(|k| k.rank(p)); inputs.dedup();
        let (yes, no): (Vec<Sig>, Vec<Sig>) = inputs.into_iter().partition(|k| met(Some(*k)));
        for (list, sends) in [(yes, &self.then), (no, &self.other)] { for s in sends {
            let see = from(s.from);
            let val = |k: Sig| if s.count { see.get(k) } else { s.value };
            match s.sig {
                None | Some(EVERYTHING) => {}
                Some(ANYTHING) => if let Some(k) = list.first() { o.add(*k, val(*k)); },
                Some(EACH) => for k in &list { o.add(*k, val(*k)); },
                Some(t) => for k in &list { o.add(t, val(*k)); },
            }
        } }
        o
    }
}
impl Selector {
    pub fn work(&self, p: &Protos, s: &Signals, tick: u64) -> Signals {
        match self.mode {
            Select::Input => {
                let mut v = s.listed(p);
                if self.rising { v.sort_by_key(|x| x.1); } else { v.sort_by_key(|x| std::cmp::Reverse(x.1)); }
                if v.len() == 1 { return s.clone(); }
                let k = self.index.read(s);
                Signals::of(&v.into_iter().enumerate().filter(|(i, _)| self.cmp.test(*i as i32, k)).map(|x| x.1).collect::<Vec<_>>())
            }
            Select::Count => Signals::of(&self.count.map(|c| (c, s.0.len() as i32)).into_iter().collect::<Vec<_>>()),
            Select::Stack => Signals::of(&s.0.iter().filter_map(|x| x.0.item()).filter(|i| !p.fluid(*i)).map(|i| (Sig::Item(i), p.stack(i) as i32)).collect::<Vec<_>>()),
            Select::Time => { let t = [tick as i64, (tick % DAY) as i64, DAY as i64]; Signals::of(&self.time.iter().zip(t).filter_map(|(s, n)| s.map(|s| (s, wrap(n)))).collect::<Vec<_>>()) }
            Select::Random => Signals::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sig(s: &str) -> Sig { Sig::virt(s) }
    #[test]
    fn everything_and_anything() {
        let none = Signals::default();
        let c = |l, cmp, r| Cond::new(l, cmp, r);
        assert!(c(EVERYTHING, Cmp::More, Value::Num(5)).test(&none), "Everything holds when there are no signals");
        assert!(!c(ANYTHING, Cmp::Less, Value::Num(5)).test(&none), "Anything does not");
        let s = Signals::of(&[(sig("A"), 3), (sig("B"), 9), (sig("X"), 2)]);
        assert!(c(EVERYTHING, Cmp::Not, Value::Num(0)).test(&s));
        assert!(!c(ANYTHING, Cmp::Equal, Value::Num(0)).test(&s));
        assert!(c(EVERYTHING, Cmp::More, Value::Sig(sig("X"))).test(&s), "the signal on the right is not compared with itself");
        assert!(!c(ANYTHING, Cmp::Equal, Value::Sig(sig("X"))).test(&s));
        assert!(!c(EVERYTHING, Cmp::More, Value::Num(3)).test(&s));
        assert!(c(ANYTHING, Cmp::More, Value::Num(8)).test(&s));
        assert!(!Cond::default().test(&s), "nothing chosen is never met");
        assert!(c(sig("Q"), Cmp::Equal, Value::Num(0)).test(&s), "a signal that is not there is zero");
    }
    #[test]
    fn values_wrap_and_zero_vanishes() {
        let mut s = Signals::of(&[(sig("A"), i32::MAX)]);
        s.add(sig("A"), 10);
        assert_eq!(s.get(sig("A")), -2147483639);
        s.add(sig("A"), 2147483639);
        assert!(s.is_empty());
        s.add(EACH, 4);
        assert!(s.is_empty(), "logic signals do not travel");
    }
    #[test]
    fn listed_as_in_the_game() {
        let p = Protos::base();
        let it = |s: &str| Sig::Item(p.item(s));
        let s = Signals::of(&[(sig("A"), 1), (it("water"), 1), (it("iron-plate"), 1), (it("wooden-chest"), 1), (it("rail"), 1)]);
        assert_eq!(s.listed(&p).iter().map(|x| x.0).collect::<Vec<_>>(), [it("wooden-chest"), it("rail"), it("iron-plate"), it("water"), sig("A")]);
        for i in p.items.iter().filter(|i| i.like.is_none()) { assert!(ORDER.split_whitespace().any(|s| s == i.id), "{} has no place", i.id); }
        assert!(Cond::new(ANYTHING, Cmp::More, Value::Num(0)).first(&p, &s, &s) == Some(it("wooden-chest")));
    }
}
