//! Circuit networks: signals and conditions on them, the wires that carry them, combinators, and what every building tells and heeds.
//!
//! Other parts of the game need three things from here. `Cond::test` answers a condition for a set of signals. `Game::signals(id)`
//! gives the signals that reach a building over both its wires. `Game::off(id)` says whether a condition has switched it off.
use crate::proto::*;
use serde::{Deserialize, Serialize};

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
];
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
        match self.0.binary_search_by_key(&s, |x| x.0) {
            Ok(i) => { let v = self.0[i].1.wrapping_add(n); if v == 0 { self.0.remove(i); } else { self.0[i].1 = v; } }
            Err(i) => self.0.insert(i, (s, n)),
        }
    }
    pub fn merge(&mut self, o: &Signals) { if self.0.is_empty() { self.0 = o.0.clone(); } else { for x in &o.0 { self.add(x.0, x.1); } } }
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
