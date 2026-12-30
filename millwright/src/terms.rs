//! What a new world is like: how much ore, water, forest and cliff there is, how the enemies are, and what research costs.
//! Every setting has a name, a usual value and a row of values to choose from. The rules file keeps those that are not usual under "world".
use crate::proto::*;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;

pub const STEPS: [u32; 12] = [17, 25, 33, 50, 75, 100, 133, 150, 200, 300, 400, 600];
const TILT: [u32; 11] = [50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150];
const YES: [u32; 2] = [0, 1];
/// Kinds of ore as the settings name them, in the order of the window.
pub const ORES: [&str; 6] = ["iron-ore", "copper-ore", "coal", "stone", "crude-oil", "uranium-ore"];
/// How a setting is written: percent (nothing at all when switched off), percent around the middle, yes or no, or a plain number with what it counts.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Percent, Tilt, Switch, Choice(&'static [&'static str]), Number(&'static str) }
pub struct Setting { pub key: &'static str, pub name: &'static str, pub usual: u32, pub list: &'static [u32], pub kind: Kind }
const fn pc(key: &'static str, name: &'static str) -> Setting { Setting { key, name, usual: 100, list: &STEPS, kind: Kind::Percent } }
const fn tilt(key: &'static str, name: &'static str) -> Setting { Setting { key, name, usual: 100, list: &TILT, kind: Kind::Tilt } }
const fn yes(key: &'static str, name: &'static str, usual: u32) -> Setting { Setting { key, name, usual, list: &YES, kind: Kind::Switch } }
const fn num(key: &'static str, name: &'static str, usual: u32, list: &'static [u32], unit: &'static str) -> Setting { Setting { key, name, usual, list, kind: Kind::Number(unit) } }

pub const N: usize = 53;
pub const SETTINGS: [Setting; N] = [
    pc("iron-ore.frequency", "Frequency"), pc("iron-ore.size", "Size"), pc("iron-ore.richness", "Richness"),
    pc("copper-ore.frequency", "Frequency"), pc("copper-ore.size", "Size"), pc("copper-ore.richness", "Richness"),
    pc("coal.frequency", "Frequency"), pc("coal.size", "Size"), pc("coal.richness", "Richness"),
    pc("stone.frequency", "Frequency"), pc("stone.size", "Size"), pc("stone.richness", "Richness"),
    pc("crude-oil.frequency", "Frequency"), pc("crude-oil.size", "Size"), pc("crude-oil.richness", "Richness"),
    pc("uranium-ore.frequency", "Frequency"), pc("uranium-ore.size", "Size"), pc("uranium-ore.richness", "Richness"),
    Setting { key: "map.type", name: "Map type", usual: 0, list: &[0, 1, 2], kind: Kind::Choice(&["Normal", "Lakes", "Island"]) },
    pc("water.scale", "Scale"), pc("water.coverage", "Coverage"),
    pc("trees.scale", "Scale"), pc("trees.coverage", "Coverage"),
    pc("cliffs.frequency", "Frequency"), pc("cliffs.continuity", "Continuity"),
    pc("moisture.scale", "Scale"), tilt("moisture.bias", "Bias"),
    pc("sand.scale", "Scale"), tilt("sand.bias", "Bias"),
    num("map.height", "Height of the map", 0, &[0, 64, 128, 256, 512, 1024], "tiles"),
    num("map.width", "Width of the map", 0, &[0, 64, 128, 256, 512, 1024], "tiles"),
    pc("start.size", "Starting area"),
    pc("bases.frequency", "Frequency"), pc("bases.size", "Size"),
    yes("enemies.none", "No enemies: nests stand empty", 0), yes("enemies.peaceful", "Peaceful: enemies only fight back", 0),
    yes("expansion", "Enemies found new bases", 1),
    num("expansion.distance", "How far from their bases", 7, &[2, 3, 5, 7, 10, 14, 20], "chunks"),
    num("expansion.least", "Smallest group", 5, &[1, 2, 5, 10, 15, 20], ""), num("expansion.most", "Largest group", 20, &[5, 10, 20, 30, 40, 50], ""),
    num("expansion.soonest", "Shortest wait", 10, &[1, 2, 4, 10, 20, 30, 60], "min"), num("expansion.latest", "Longest wait", 60, &[10, 20, 30, 60, 90, 120, 180], "min"),
    yes("evolution", "Enemies evolve", 1),
    num("evolution.time", "By time", 40, &[0, 10, 20, 40, 80, 120, 150, 200, 300, 400], ""), num("evolution.nests", "By nests destroyed", 200, &[0, 50, 100, 200, 300, 400, 600, 1000], ""),
    num("evolution.pollution", "By pollution", 9, &[0, 3, 6, 9, 10, 12, 15, 20, 30], ""),
    yes("pollution", "Machines pollute", 1),
    pc("pollution.absorbed", "Taken up by the land"), pc("pollution.attacks", "Cost of an attack"),
    num("pollution.damage", "Damages trees from", 60, &[5, 10, 20, 30, 40, 50, 60, 80, 100, 150, 200, 300, 500], ""), num("pollution.tree", "Taken up by a damaged tree", 10, &[0, 1, 2, 5, 10, 15, 20, 30, 50, 100], ""),
    num("pollution.spread", "Spreads to each side", 2, &[0, 1, 2, 3, 4, 5, 7, 10, 15, 20, 25], "%"),
    num("research.price", "Price of technologies", 1, &[1, 2, 3, 4, 5, 10, 20, 50, 100, 1000], "times"),
];
/// Ready-made worlds: the name, what is said of it, and its settings.
pub const PRESETS: [(&str, &str, &[(&str, u32)]); 9] = [
    ("Default", "Normal settings. The recommended way to play.", &[]),
    ("Rich resources", "Ore fields hold twice as much, so there is less need to go far.", &[("*.richness", 200)]),
    ("Marathon", "Technologies cost four times as much.", &[("research.price", 4)]),
    ("Death world", "Enemies are many and near, and they evolve faster.", &[("bases.frequency", 200), ("bases.size", 200), ("start.size", 75), ("evolution.time", 200), ("evolution.pollution", 12), ("pollution.absorbed", 50), ("pollution.attacks", 50)]),
    ("Death world marathon", "Technologies cost four times as much, and enemies are many and dangerous.", &[("research.price", 4), ("bases.frequency", 200), ("bases.size", 200), ("start.size", 75), ("evolution.time", 150), ("evolution.pollution", 10), ("pollution.absorbed", 50), ("pollution.attacks", 80)]),
    ("Rail world", "Large ore fields far apart, for trains. Enemies found no new bases.", &[("*.frequency", 33), ("*.size", 300), ("water.scale", 200), ("water.coverage", 150), ("evolution.time", 20), ("expansion", 0)]),
    ("Ribbon world", "The map is a strip only 128 tiles high.", &[("map.height", 128), ("*.frequency", 300), ("*.size", 50), ("*.richness", 200), ("water.scale", 25), ("water.coverage", 25), ("start.size", 300)]),
    ("Lakes", "Many lakes of much the same size, and fewer trees.", &[("map.type", 1), ("trees.coverage", 50)]),
    ("Island", "One large island in an endless ocean, with fewer trees.", &[("map.type", 2), ("trees.coverage", 50)]),
];

#[derive(Clone, PartialEq, Debug)]
pub struct Terms(pub [u32; N]);
impl Default for Terms { fn default() -> Terms { Terms(std::array::from_fn(|k| SETTINGS[k].usual)) } }
impl Serialize for Terms {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { s.collect_map(SETTINGS.iter().zip(&self.0).filter(|(q, v)| q.usual != **v).map(|(q, v)| (q.key, v))) }
}
impl<'de> Deserialize<'de> for Terms {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Terms, D::Error> {
        let mut t = Terms::default();
        for (k, v) in BTreeMap::<String, u32>::deserialize(d)? {
            let i = place(&k).ok_or_else(|| serde::de::Error::custom(format!("unknown setting of the world: {k}")))?;
            let q = &SETTINGS[i];
            // Any number will do between the ends of the row, and nothing at all of what is counted in percent.
            t.0[i] = if v == 0 && q.kind == Kind::Percent { 0 } else { v.clamp(q.list[0], q.list[q.list.len() - 1]) };
        }
        Ok(t)
    }
}
pub fn place(key: &str) -> Option<usize> { SETTINGS.iter().position(|s| s.key == key) }

impl Terms {
    pub fn get(&self, key: &str) -> u32 { self.0[place(key).expect(key)] }
    pub fn yes(&self, key: &str) -> bool { self.get(key) != 0 }
    pub fn set(&mut self, key: &str, v: u32) { self.0[place(key).expect(key)] = v; }
    pub fn preset(k: usize) -> Terms {
        let mut t = Terms::default();
        for (key, v) in PRESETS[k].2 { match key.strip_prefix('*') { Some(rest) => for o in ORES { t.set(&format!("{o}{rest}"), *v); }, None => t.set(key, *v) } }
        t
    }
    /// Which ready-made world this is, if it is one.
    pub fn which(&self) -> Option<usize> { (0..PRESETS.len()).find(|k| *self == Terms::preset(*k)) }
    /// How many steps of the row a percentage lies above or below the usual one.
    pub fn steps(&self, key: &str) -> i32 { let v = self.get(key); STEPS.iter().position(|s| *s >= v).unwrap_or(STEPS.len() - 1) as i32 - 5 }
    /// Frequency, size and richness of an ore, in percent.
    pub fn ore(&self, id: &str) -> [u32; 3] { ORES.iter().position(|o| *o == id).map_or([100; 3], |k| [self.0[k * 3], self.0[k * 3 + 1], self.0[k * 3 + 2]]) }
    /// Turn the numbers of the rules into those of this world.
    pub fn apply(&self, techs: &mut [Tech], c: &mut crate::combat::Rules) {
        let price = self.get("research.price");
        if price != 1 { for t in techs { t.count *= price; if let Some([a, _, c, d]) = &mut t.grow { for x in [a, c, d] { *x *= price as i64; } } } }
        let part = |n: i64, key: &str| { let k = place(key).unwrap(); n * self.0[k] as i64 / SETTINGS[k].usual as i64 };
        let e = &mut c.evolution;
        (e.second_e12, e.pollution_e12, e.nest_e12) = if self.yes("evolution") { (part(e.second_e12, "evolution.time"), part(e.pollution_e12, "evolution.pollution"), part(e.nest_e12, "evolution.nests")) } else { (0, 0, 0) };
        let x = &mut c.expansion;
        x.chunks.1 = (part(x.chunks.1 as i64, "expansion.distance") as i32).max(x.chunks.0 + 1);
        x.size.0 = part(x.size.0, "expansion.least"); x.size.1 = part(x.size.1, "expansion.most").max(x.size.0);
        x.wait.0 = part(x.wait.0 as i64, "expansion.soonest") as u32; x.wait.1 = (part(x.wait.1 as i64, "expansion.latest") as u32).max(x.wait.0);
        let m = &mut c.map;
        m.clear = part(m.clear as i64, "start.size") as i32;
        m.two = (part(m.two.0 as i64, "start.size") as i32, part(m.two.1 as i64, "start.size") as i32);
        m.bases = (part(m.bases.0, "bases.frequency"), part(m.bases.1, "bases.frequency"));
        m.nests = ((part(m.nests.0 as i64, "bases.size") as i32).max(1), (part(m.nests.1 as i64, "bases.size") as i32).max(1));
        if self.get("bases.frequency") == 0 || self.get("bases.size") == 0 { m.cell = 0; }
        if !self.yes("pollution") { for s in &mut c.smoke { *s = 0; } }
        for u in &mut c.units { u.cost = part(u.cost, "pollution.attacks").max(1); }
        (c.quiet, c.peace, c.settle) = (self.yes("enemies.none"), self.yes("enemies.peaceful"), self.yes("expansion") && !self.yes("enemies.peaceful"));
        c.absorbed = self.get("pollution.absorbed") as i64;
        c.trees = (self.get("pollution.damage") as i64, self.get("pollution.tree") as i64); c.spread = self.get("pollution.spread") as i64;
    }
}

/// A map's number and settings as a line of text, to give to others.
pub fn exchange(seed: u32, t: &Terms) -> String { format!(">>>{}<<<", crate::sheets::pack(&serde_json::json!({ "seed": seed, "world": t }))) }
/// Read such a line. Spaces and line breaks in it do no harm.
pub fn exchanged(s: &str) -> Result<(u32, Terms), String> {
    let bad = || "This is not a map exchange string".to_string();
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let v = crate::sheets::unpack(s.strip_prefix(">>>").and_then(|s| s.strip_suffix("<<<")).ok_or_else(bad)?).map_err(|_| bad())?;
    let seed = v["seed"].as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(bad)?;
    Ok((seed, serde_json::from_value(v["world"].clone()).map_err(|_| bad())?))
}
