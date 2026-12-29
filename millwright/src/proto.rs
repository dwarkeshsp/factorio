//! The rules: items, recipes, machines and technologies, read from a JSON file so that a changed world is a changed file.
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};

pub type Id = u16;

#[derive(Deserialize)]
struct RawItem { id: String, name: String, stack: u32, icon: String, color: String, #[serde(default)] fuel_kj: i64, #[serde(default)] place: Option<String> }
#[derive(Deserialize)]
struct RawRecipe { id: String, time_ms: i64, ingredients: BTreeMap<String, u32>, count: u32, category: String, enabled: bool }
#[derive(Deserialize)]
struct RawTrigger { item: String, count: u32 }
#[derive(Deserialize)]
struct RawTech { id: String, name: String, prereqs: Vec<String>, unlocks: Vec<String>, trigger: Option<RawTrigger>, count: u32, unit_ms: i64, packs: Vec<String>, bonus: BTreeMap<String, i64> }
#[derive(Deserialize)]
struct RawEnt {
    id: String, #[serde(rename = "type")] kind: String, w: i32, h: i32, mine_ms: i64,
    #[serde(default)] speed: i32, #[serde(default)] range: i32, #[serde(default)] cycle: i32, #[serde(default)] power_w: i64,
    #[serde(default)] drain_w: i64, #[serde(default)] burner: bool, #[serde(default)] slots: usize, #[serde(default)] wire_x10: i32,
    #[serde(default)] supply: i32, #[serde(default)] fluid: i64, #[serde(default)] rate: i64, #[serde(default)] speed_pm: i64,
    #[serde(default)] area: i32, #[serde(default)] drops: BTreeMap<String, u32>,
}
#[derive(Deserialize, Clone)]
pub struct Character { pub mining_speed_pm: i64, pub walk: i32, pub reach: i32, pub resource_reach_x10: i32, pub inventory_slots: usize }
#[derive(Deserialize)]
struct Raw { name: String, start_items: BTreeMap<String, u32>, character: Character, items: Vec<RawItem>, recipes: Vec<RawRecipe>, entities: Vec<RawEnt>, technologies: Vec<RawTech> }

pub struct Item { pub id: String, pub name: String, pub stack: u32, pub icon: String, pub color: [u8; 3], pub fuel_j: i64, pub place: Option<Id> }
pub struct Recipe { pub item: Id, pub ticks: i64, pub ingr: Vec<(Id, u32)>, pub count: u32, pub smelt: bool, pub enabled: bool }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Belt, Underground, Splitter, Inserter, Chest, Pole, Pipe, PipeGround, Pump, Boiler, Engine, Drill, Furnace, Assembler, Lab, Tree, Rock }
pub struct EntP {
    pub id: String, pub name: String, pub kind: Kind, pub w: i32, pub h: i32, pub mine_ticks: i64, pub speed: i32, pub range: i32, pub cycle: i32,
    /// Joules per tick.
    pub power: i64, pub drain: i64, pub burner: bool, pub slots: usize, pub wire_x10: i32, pub supply: i32, pub fluid: i64, pub rate: i64,
    pub speed_pm: i64, pub area: i32, pub drops: Vec<(Id, u32)>, pub item: Option<Id>,
}
pub struct Tech { pub id: String, pub name: String, pub prereqs: Vec<usize>, pub unlocks: Vec<Id>, pub trigger: Option<(Id, u32)>, pub count: u32, pub unit_ticks: i64, pub packs: Vec<Id>, pub bonus: BTreeMap<String, i64> }

pub struct Protos {
    pub name: String, pub items: Vec<Item>, pub recipes: Vec<Recipe>, pub ents: Vec<EntP>, pub techs: Vec<Tech>, pub character: Character,
    pub start_items: Vec<(Id, u32)>, pub price: Vec<i64>, item_ix: HashMap<String, Id>, ent_ix: HashMap<String, Id>,
}

fn hex(s: &str) -> [u8; 3] { let v = u32::from_str_radix(&s[1..], 16).expect("colour"); [(v >> 16) as u8, (v >> 8) as u8, v as u8] }

impl Protos {
    pub fn base() -> Protos { Protos::parse(include_str!("../data/base.json")).expect("base rules") }

    pub fn parse(text: &str) -> Result<Protos, String> {
        let raw: Raw = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let item_ix: HashMap<String, Id> = raw.items.iter().enumerate().map(|(i, x)| (x.id.clone(), i as Id)).collect();
        let ent_ix: HashMap<String, Id> = raw.entities.iter().enumerate().map(|(i, x)| (x.id.clone(), i as Id)).collect();
        let tech_ix: HashMap<String, usize> = raw.technologies.iter().enumerate().map(|(i, x)| (x.id.clone(), i)).collect();
        let it = |s: &str| item_ix.get(s).copied().ok_or(format!("unknown item {s}"));
        let list = |m: &BTreeMap<String, u32>| m.iter().map(|(k, n)| Ok((it(k)?, *n))).collect::<Result<Vec<_>, String>>();
        let mut items = vec![];
        for x in &raw.items {
            let place = match &x.place { Some(p) => Some(*ent_ix.get(p).ok_or(format!("unknown entity {p}"))?), None => None };
            items.push(Item { id: x.id.clone(), name: x.name.clone(), stack: x.stack, icon: x.icon.clone(), color: hex(&x.color), fuel_j: x.fuel_kj * 1000, place });
        }
        let mut recipes = vec![];
        for x in &raw.recipes {
            recipes.push(Recipe { item: it(&x.id)?, ticks: x.time_ms * 60 / 1000, ingr: list(&x.ingredients)?, count: x.count, smelt: x.category == "smelt", enabled: x.enabled });
        }
        let mut ents = vec![];
        for (i, x) in raw.entities.iter().enumerate() {
            use Kind::*;
            let kind = match x.kind.as_str() {
                "belt" => Belt, "underground" => Underground, "splitter" => Splitter, "inserter" => Inserter, "chest" => Chest, "pole" => Pole,
                "pipe" => Pipe, "pipe_ground" => PipeGround, "pump" => Pump, "boiler" => Boiler, "engine" => Engine, "drill" => Drill,
                "furnace" => Furnace, "assembler" => Assembler, "lab" => Lab, "tree" => Tree, "rock" => Rock, k => return Err(format!("unknown entity type {k}")),
            };
            let item = items.iter().position(|t| t.place == Some(i as Id)).map(|p| p as Id);
            let name = item.map(|p| items[p as usize].name.clone()).unwrap_or(if kind == Tree { "Tree".into() } else { "Rock".into() });
            ents.push(EntP {
                id: x.id.clone(), name, kind, w: x.w, h: x.h, mine_ticks: x.mine_ms * 60 / 1000, speed: x.speed, range: x.range, cycle: x.cycle,
                power: x.power_w / 60, drain: x.drain_w / 60, burner: x.burner, slots: x.slots, wire_x10: x.wire_x10, supply: x.supply, fluid: x.fluid,
                rate: x.rate, speed_pm: x.speed_pm, area: x.area, drops: list(&x.drops)?, item,
            });
        }
        let mut techs = vec![];
        for x in &raw.technologies {
            let ids = |v: &Vec<String>| v.iter().map(|s| it(s)).collect::<Result<Vec<_>, _>>();
            techs.push(Tech {
                id: x.id.clone(), name: x.name.clone(), count: x.count, unit_ticks: x.unit_ms * 60 / 1000, bonus: x.bonus.clone(), unlocks: ids(&x.unlocks)?, packs: ids(&x.packs)?,
                prereqs: x.prereqs.iter().map(|s| tech_ix.get(s).copied().ok_or(format!("unknown technology {s}"))).collect::<Result<_, _>>()?,
                trigger: match &x.trigger { Some(t) => Some((it(&t.item)?, t.count)), None => None },
            });
        }
        let start_items = list(&raw.start_items)?;
        let mut p = Protos { name: raw.name, items, recipes, ents, techs, character: raw.character, start_items, price: vec![], item_ix, ent_ix };
        p.set_prices();
        Ok(p)
    }

    /// Price of each item in thousandths: raw materials count 1 each, and each second of crafting adds 0.2.
    fn set_prices(&mut self) {
        let mut price = vec![0i64; self.items.len()];
        for i in 0..self.items.len() { if self.recipe_for(i as Id).is_none() { price[i] = 1000; } }
        for _ in 0..self.recipes.len() {
            for r in &self.recipes {
                if price[r.item as usize] == 0 && r.ingr.iter().all(|(i, _)| price[*i as usize] > 0) {
                    let sum: i64 = r.ingr.iter().map(|(i, n)| price[*i as usize] * *n as i64).sum();
                    price[r.item as usize] = (sum + r.ticks * 200 / 60) / r.count as i64;
                }
            }
        }
        self.price = price;
    }

    pub fn item(&self, id: &str) -> Id { *self.item_ix.get(id).unwrap_or_else(|| panic!("no item {id}")) }
    pub fn find_item(&self, id: &str) -> Option<Id> { self.item_ix.get(id).copied() }
    pub fn ent(&self, id: &str) -> Id { *self.ent_ix.get(id).unwrap_or_else(|| panic!("no entity {id}")) }
    pub fn recipe_for(&self, item: Id) -> Option<usize> { self.recipes.iter().position(|r| r.item == item) }
    pub fn stack(&self, item: Id) -> u32 { self.items[item as usize].stack }
}
