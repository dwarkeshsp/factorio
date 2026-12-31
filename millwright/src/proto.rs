//! The rules: items, recipes, machines and technologies, read from a JSON file so that a changed world is a changed file.
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};

pub type Id = u16;

#[derive(Deserialize)]
struct RawItem { id: String, name: String, stack: u32, icon: String, color: String, #[serde(default)] fuel_kj: i64, #[serde(default)] place: Option<String>, #[serde(default)] fluid: bool, #[serde(default)] tab: String, #[serde(default)] tile: i32, #[serde(default)] fills: bool, #[serde(default)] robot: Option<RawRobot>,
    /// Which burners take it ("nuclear"; ordinary fuel has no kind), and what is left of it once burnt.
    #[serde(default)] fuel: String, #[serde(default)] burnt: Option<String>, #[serde(default)] equip: Option<EquipP>, #[serde(default)] vehicle: Option<VehicleP>, #[serde(default)] grid: Option<(usize, usize)>, #[serde(default)] inventory: usize }
/// A piece of equipment for the grid of an armor or vehicle: its size there and what it does, in watts and kilojoules.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct EquipP { pub w: usize, pub h: usize, #[serde(rename = "type")] pub kind: String, #[serde(default)] pub makes_w: i64, #[serde(default)] pub use_w: i64, #[serde(default)] pub store_kj: i64, #[serde(default)] pub walk_pct: i64,
    #[serde(default)] pub robots: u32, #[serde(default)] pub chargers: u32, #[serde(default)] pub area: i32, #[serde(default)] pub shield: i64, #[serde(default)] pub point_j: i64, #[serde(default)] pub damage: i64, #[serde(default)] pub range: i32, #[serde(default)] pub per_minute: i64, #[serde(default)] pub shot_kj: i64 }
/// Something that is driven, or coupled into a train. Vehicles are not entities on the grid.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct VehicleP { #[serde(rename = "type")] pub kind: String, pub health: i64, pub weight: i64, #[serde(default)] pub power_w: i64, #[serde(default)] pub slots: usize, #[serde(default)] pub fuel_slots: usize, #[serde(default)] pub fluid: i64, #[serde(default)] pub grid: Option<(usize, usize)>,
    #[serde(default)] pub mine_ms: i64, #[serde(default)] pub resist: crate::combat::Resist }
#[derive(Deserialize, Clone, Copy)]
struct RawRobot { builds: bool, speed: i64, battery_kj: i64, idle_w: i64, tile_j: i64 }
#[derive(Deserialize)]
struct RawRecipe { id: String, time_ms: i64, ingredients: BTreeMap<String, u32>, products: BTreeMap<String, u32>, category: String, enabled: bool, #[serde(default)] name: Option<String>, #[serde(default)] boxes: BTreeMap<String, usize>, #[serde(default)] productivity: bool, #[serde(default)] chances: BTreeMap<String, u32>, #[serde(default)] main: Option<String> }
#[derive(Deserialize)]
struct RawTrigger { item: String, count: u32, #[serde(default)] launched: bool }
#[derive(Deserialize)]
struct RawTech { id: String, name: String, prereqs: Vec<String>, unlocks: Vec<String>, trigger: Option<RawTrigger>, count: u32, unit_ms: i64, packs: Vec<String>, bonus: BTreeMap<String, i64>, #[serde(default)] level: Option<u32>, #[serde(default)] grow: Option<[i64; 4]> }
#[derive(Deserialize)]
struct RawEnt {
    id: String, #[serde(rename = "type")] kind: String, w: i32, h: i32, mine_ms: i64,
    #[serde(default)] speed: i32, #[serde(default)] range: i32, #[serde(default)] cycle: i32, #[serde(default)] power_w: i64,
    #[serde(default)] drain_w: i64, #[serde(default)] burner: bool, #[serde(default)] slots: usize, #[serde(default)] wire_x10: i32,
    #[serde(default)] supply: i32, #[serde(default)] fluid: i64, #[serde(default)] rate: i64, #[serde(default)] speed_pm: i64,
    #[serde(default)] area: i32, #[serde(default)] hand: u32, #[serde(default)] modules: usize, #[serde(default)] crafts: Vec<String>, #[serde(default)] store_kj: i64, #[serde(default)] logistic: Option<Role>, #[serde(default)] drops: BTreeMap<String, u32>, #[serde(default)] drops_more: u32,
}
#[derive(Deserialize, Clone)]
pub struct Character { pub mining_speed_pm: i64, pub walk: i32, pub reach: i32, pub resource_reach_x10: i32, pub inventory_slots: usize }
#[derive(Deserialize)]
struct Raw { name: String, #[serde(default)] modules: HashMap<String, Effect>, start_items: BTreeMap<String, u32>, character: Character, items: Vec<RawItem>, recipes: Vec<RawRecipe>, entities: Vec<RawEnt>, technologies: Vec<RawTech>, #[serde(default)] combat: crate::combat::Rules, /** What kind of world to make. */ #[serde(default)] world: crate::terms::Terms }

/// What modules do to a machine, in percent.
#[derive(Deserialize, Clone, Copy, Default, Debug, PartialEq)]
pub struct Effect { #[serde(default)] pub speed: i64, #[serde(default)] pub power: i64, #[serde(default)] pub productivity: i64, #[serde(default)] pub pollution: i64 }
/// What the logistic robots do with a chest.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Role { Passive, Active, Storage, Buffer, Requester }
impl Role { /** Has a list of things it asks for. */ pub fn asks(&self) -> bool { matches!(self, Role::Buffer | Role::Requester) } }
/// A flying robot: whether it builds or carries, its speed in 1/65536 of a tile a tick, and joules held, used each tick and used for each tile.
#[derive(Clone, Copy, Debug)]
pub struct RobotP { pub builds: bool, pub speed: i64, pub battery: i64, pub idle: i64, pub tile: i64 }
#[derive(Clone)]
pub struct Item { pub id: String, pub name: String, pub stack: u32, pub icon: String, pub color: [u8; 3], pub fuel_j: i64, pub place: Option<Id>, pub fluid: bool, pub tab: String, pub module: Option<Effect>,
    /// Laid as a floor, the walking speed it gives in percent (0: not a floor); and whether it turns water into land.
    pub floor: i32, pub fills: bool, pub robot: Option<RobotP>,
    pub fuel_kind: String, pub burnt: Option<Id>, pub equip: Option<EquipP>, pub vehicle: Option<VehicleP>, /** An armor's grid for equipment, and the inventory slots it adds. */ pub grid: Option<(usize, usize)>, pub inventory: usize,
    /// This is one particular armor or vehicle with things in its grid, and the kind of thing it is. See `equipment.rs`.
    pub like: Option<Id> }
#[derive(Clone)]
pub struct Recipe {
    pub id: String, pub name: String,
    /// The main product, for icons, and how many of it one craft makes.
    pub item: Id, pub count: u32,
    pub ticks: i64, pub cat: String, pub smelt: bool, pub enabled: bool, pub productivity: bool,
    /// Can be made by hand.
    pub hand: bool,
    pub ingr: Vec<(Id, u32)>, pub products: Vec<(Id, u32)>,
    /// Ingredients and products as a machine keeps them: `solid[i]` in slot i and `made[i]` in output slot i;
    /// fluids as (pipe opening, fluid, amount), inputs first, in the order of the machine's fluid boxes.
    pub solid: Vec<(Id, u32)>, pub made: Vec<(Id, u32)>, pub fluid_in: Vec<(usize, Id, u32)>, pub fluid_out: Vec<(usize, Id, u32)>,
    /// How often each of `made` comes out, in ten-thousandths; empty when always.
    pub chances: Vec<u32>,
}
impl Recipe {
    /// The slot that holds an ingredient.
    pub fn slot_of(&self, item: Id) -> Option<usize> { self.solid.iter().position(|x| x.0 == item) }
    /// How much of an item goes in and comes out again.
    pub fn through(&self, item: Id) -> u32 { let n = |v: &Vec<(Id, u32)>| v.iter().find(|x| x.0 == item).map_or(0, |x| x.1); n(&self.ingr).min(n(&self.products)) }
    pub fn has_fluid(&self) -> bool { !self.fluid_in.is_empty() || !self.fluid_out.is_empty() }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Rail, Belt, Underground, Splitter, Inserter, Chest, Pole, Pipe, PipeGround, Tank, Mover, Pump, Boiler, Engine, Solar, Accumulator, Lamp, Drill, Pumpjack, Furnace, Assembler, Lab, Beacon, Silo, Pad, Wall, Turret, Laser, Flame, Radar, Roboport, Tree, Rock, Nest, Worm,
    TrainStop, Signal, ChainSignal, Combinator, Switch, Speaker, Panel, Reactor, HeatPipe, Exchanger, Turbine, Gate, Mine, Artillery, Cliff }
impl Kind {
    /// Part of the railway: tracks, signals and stops.
    pub fn rail(&self) -> bool { matches!(self, Kind::Rail | Kind::TrainStop | Kind::Signal | Kind::ChainSignal) }
    /// Shoots at enemies by itself.
    pub fn guard(&self) -> bool { matches!(self, Kind::Turret | Kind::Laser | Kind::Flame | Kind::Artillery) }
    pub fn wild(&self) -> bool { matches!(self, Kind::Tree | Kind::Rock | Kind::Nest | Kind::Worm | Kind::Cliff) } }
#[derive(Clone)]
pub struct EntP {
    pub id: String, pub name: String, pub kind: Kind, pub w: i32, pub h: i32, pub mine_ticks: i64, pub speed: i32, pub range: i32, pub cycle: i32,
    /// Joules per tick.
    pub power: i64, pub drain: i64, pub burner: bool, pub slots: usize, pub wire_x10: i32, pub supply: i32, pub fluid: i64, pub rate: i64,
    pub speed_pm: i64, pub area: i32, pub drops: Vec<(Id, u32)>, /** Up to so many more of each. */ pub more: u32, pub item: Option<Id>,
    /// How many items an inserter's hand holds before research, module slots, recipe categories, and joules an accumulator stores.
    pub hand: u32, pub modules: usize, pub crafts: Vec<String>, pub store: i64, pub role: Option<Role>,
}
impl EntP {
    /// Runs on electricity.
    pub fn wired(&self) -> bool { !self.burner && !matches!(self.kind, Kind::Reactor | Kind::Exchanger) }
    /// Burns this item.
    pub fn burns(&self, i: &Item) -> bool { i.fuel_j > 0 && (self.burner || self.kind == Kind::Reactor) && (i.fuel_kind == "nuclear") == (self.kind == Kind::Reactor) }
    /// Makes electricity from steam.
    pub fn turns_steam(&self) -> bool { matches!(self.kind, Kind::Engine | Kind::Turbine) }
}
#[derive(Clone)]
pub struct Tech { pub id: String, pub name: String, pub prereqs: Vec<usize>, /// Recipes, by index.
    pub unlocks: Vec<usize>, pub trigger: Option<(Id, u32)>, pub count: u32, pub unit_ticks: i64, pub packs: Vec<Id>, pub bonus: BTreeMap<String, i64>,
    /// The trigger is a launch into space, not the making of the thing.
    pub launched: bool,
    /// The first level of a technology without a last one, and [a, b, c, d] of its cost: a * b^k + c * k + d units for the k-th level after the first.
    pub level: Option<u32>, pub grow: Option<[i64; 4]> }
impl Tech {
    /// Units needed when `had` levels of it are done already.
    pub fn cost(&self, had: u32) -> i64 { match self.grow { Some([a, b, c, d]) => a.saturating_mul(b.saturating_pow(had)).saturating_add(c * had as i64 + d), None => self.count as i64 } }
}

#[derive(Clone)]
pub struct Protos {
    pub terms: crate::terms::Terms,
    pub name: String, pub items: Vec<Item>, pub recipes: Vec<Recipe>, pub ents: Vec<EntP>, pub techs: Vec<Tech>, pub character: Character,
    pub start_items: Vec<(Id, u32)>, pub price: Vec<i64>, pub combat: crate::combat::Rules, pub water: Id, pub steam: Id, pub crude: Id, /** Uranium ore, and the acid it takes to mine it. */ pub uranium: Id, pub acid: Id, pub packs: Vec<Id>, /** The place of each item in the game's lists. */ pub order: Vec<u16>, item_ix: HashMap<String, Id>, ent_ix: HashMap<String, Id>,
    /// How many items the rules file has; those after them stand for single armors and vehicles with things in them.
    pub raw_items: usize,
    /// Where the sheets begin among the items: blueprints, books and planners that lie about as things. See `papers.rs`.
    pub papers: usize,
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
            items.push(Item { id: x.id.clone(), name: x.name.clone(), stack: x.stack, icon: x.icon.clone(), color: hex(&x.color), fuel_j: x.fuel_kj * 1000, place, fluid: x.fluid, tab: x.tab.clone(), floor: x.tile, fills: x.fills, fuel_kind: x.fuel.clone(), burnt: None, equip: x.equip.clone(), vehicle: x.vehicle.clone(), grid: x.grid.or(x.vehicle.as_ref().and_then(|v| v.grid)), inventory: x.inventory, like: None, robot: x.robot.map(|r| RobotP { builds: r.builds, speed: r.speed * 65536 / 60_000, battery: r.battery_kj * 1000, idle: r.idle_w / 60, tile: r.tile_j }), module: raw.modules.get(&x.id).copied() });
        }
        for (i, x) in raw.items.iter().enumerate() { if let Some(b) = &x.burnt { items[i].burnt = Some(it(b)?); } }
        let mut recipes = vec![];
        for x in &raw.recipes {
            // The product named like the recipe comes first; otherwise the last one listed does.
            let mut products = list(&x.products)?;
            if products.is_empty() { return Err(format!("recipe {} makes nothing", x.id)); }
            let main = products.iter().position(|q| items[q.0 as usize].id == *x.main.as_ref().unwrap_or(&x.id)).unwrap_or(products.len() - 1);
            products.swap(0, main);
            let ingr = list(&x.ingredients)?;
            let split = |v: &Vec<(Id, u32)>| -> (Vec<(Id, u32)>, Vec<(usize, Id, u32)>) {
                let (mut a, mut b): (Vec<(Id, u32)>, Vec<(usize, Id, u32)>) = (vec![], vec![]);
                for (i, n) in v { let t = &items[*i as usize]; if t.fluid { let k = x.boxes.get(&t.id).copied().unwrap_or(b.len()); b.push((k, *i, *n)); } else { a.push((*i, *n)); } }
                b.sort(); (a, b)
            };
            let ((solid, fluid_in), (made, fluid_out)) = (split(&ingr), split(&products));
            let chances = if x.chances.is_empty() { vec![] } else { made.iter().map(|m| x.chances.get(&items[m.0 as usize].id).copied().unwrap_or(10_000)).collect() };
            let main = products[0];
            recipes.push(Recipe {
                id: x.id.clone(), name: x.name.clone().unwrap_or(items[main.0 as usize].name.clone()), item: main.0, count: main.1, ticks: x.time_ms * 60 / 1000, cat: x.category.clone(), smelt: x.category == "smelt", enabled: x.enabled,
                productivity: x.productivity, hand: x.category == "craft" && fluid_in.is_empty() && fluid_out.is_empty(), ingr, products, solid, made, fluid_in, fluid_out, chances,
            });
        }
        let mut ents = vec![];
        for (i, x) in raw.entities.iter().enumerate() {
            use Kind::*;
            let kind = match x.kind.as_str() {
                "belt" => Belt, "underground" => Underground, "splitter" => Splitter, "inserter" => Inserter, "chest" => Chest, "pole" => Pole,
                "pipe" => Pipe, "pipe_ground" => PipeGround, "pump" => Pump, "boiler" => Boiler, "engine" => Engine, "drill" => Drill,
                "furnace" => Furnace, "assembler" => Assembler, "lab" => Lab, "tank" => Tank, "mover" => Mover, "solar" => Solar, "accumulator" => Accumulator, "lamp" => Lamp, "pumpjack" => Pumpjack, "beacon" => Beacon, "silo" => Silo, "pad" => Pad,
                "wall" => Wall, "turret" => Turret, "laser" => Laser, "flame" => Flame, "radar" => Radar, "roboport" => Roboport, "tree" => Tree, "rock" => Rock, "nest" => Nest, "worm" => Worm,
                "rail" => Rail, "train_stop" => TrainStop, "signal" => Signal, "chain_signal" => ChainSignal, "combinator" => Combinator, "switch" => Switch, "speaker" => Speaker, "panel" => Panel, "reactor" => Reactor, "heat_pipe" => HeatPipe, "exchanger" => Exchanger, "turbine" => Turbine, "gate" => Gate, "mine" => Mine, "artillery" => Artillery, "cliff" => Cliff, k => return Err(format!("unknown entity type {k}")),
            };
            let item = items.iter().position(|t| t.place == Some(i as Id)).map(|p| p as Id);
            let name = item.map(|p| items[p as usize].name.clone()).unwrap_or_else(|| raw.combat.name(&x.id).unwrap_or(match x.id.as_str() { "tree" => "Tree", "dead-tree" => "Dead tree", "cliff" => "Cliff", "huge-rock" => "Huge rock", "crash-ship" => "Wreck of the spaceship", "crash-debris" => "Piece of the wreck", _ => "Rock" }).into());
            ents.push(EntP {
                id: x.id.clone(), name, kind, w: x.w, h: x.h, mine_ticks: x.mine_ms * 60 / 1000, speed: x.speed, range: x.range, cycle: x.cycle,
                power: x.power_w / 60, drain: x.drain_w / 60, burner: x.burner, slots: x.slots, wire_x10: x.wire_x10, supply: x.supply, fluid: x.fluid,
                rate: x.rate, speed_pm: x.speed_pm, area: x.area, drops: list(&x.drops)?, more: x.drops_more, item, hand: x.hand.max(1), modules: x.modules, crafts: x.crafts.clone(), store: x.store_kj * 1000, role: x.logistic,
            });
        }
        let mut techs = vec![];
        for x in &raw.technologies {
            let ids = |v: &Vec<String>| v.iter().map(|s| it(s)).collect::<Result<Vec<_>, _>>();
            techs.push(Tech {
                id: x.id.clone(), name: x.name.clone(), count: x.count, unit_ticks: x.unit_ms * 60 / 1000, bonus: x.bonus.clone(), unlocks: x.unlocks.iter().map(|u| recipes.iter().position(|r| r.id == *u).ok_or(format!("unknown recipe {u}"))).collect::<Result<_, _>>()?, packs: ids(&x.packs)?,
                prereqs: x.prereqs.iter().map(|s| tech_ix.get(s).copied().ok_or(format!("unknown technology {s}"))).collect::<Result<_, _>>()?,
                trigger: match &x.trigger { Some(t) => Some((it(&t.item)?, t.count)), None => None }, launched: x.trigger.as_ref().map_or(false, |t| t.launched), level: x.level, grow: x.grow,
            });
        }
        let start_items = list(&raw.start_items)?;
        let find = |s: &str| item_ix.get(s).copied().unwrap_or(Id::MAX);
        let (water, steam, crude) = (find("water"), find("steam"), find("crude-oil"));
        let (uranium, acid) = (find("uranium-ore"), find("sulfuric-acid"));
        let packs: Vec<Id> = (0..items.len() as Id).filter(|i| techs.iter().any(|t: &Tech| t.packs.contains(i))).collect();
        let raw_items = items.len();
        let (mut combat, mut techs) = (raw.combat, techs); combat.index(&ents, &items)?;
        raw.world.apply(&mut techs, &mut combat);
        let order = crate::circuits::order(&items);
        let mut p = Protos { terms: raw.world, order, combat, water, steam, crude, uranium, acid, packs, name: raw.name, items, recipes, ents, techs, character: raw.character, start_items, price: vec![], item_ix, ent_ix, raw_items, papers: 0 };
        p.set_prices();
        p.add_loaded();
        p.add_papers();
        Ok(p)
    }

    /// Price of each item in thousandths: solid raw materials count 1 each, a unit of crude oil 0.1, water and steam nothing,
    /// and each second of crafting adds 0.2. Products made together share the cost evenly by amount.
    fn set_prices(&mut self) {
        let mut price: Vec<Option<i64>> = vec![None; self.items.len()];
        for (i, t) in self.items.iter().enumerate() { if [self.water, self.steam, self.crude].contains(&(i as Id)) || !self.recipes.iter().any(|r| r.products.iter().any(|x| x.0 == i as Id)) { price[i] = Some(if i as Id == self.crude { 100 } else if t.fluid { 0 } else { 1000 }); } }
        for _ in 0..self.recipes.len() {
            for r in &self.recipes {
                if r.products.iter().all(|x| price[x.0 as usize].is_some()) { continue; }
                let Some(sum) = r.ingr.iter().map(|(i, n)| price[*i as usize].map(|v| v * *n as i64)).sum::<Option<i64>>() else { continue };
                let n: i64 = r.products.iter().map(|x| x.1 as i64).sum();
                for x in &r.products { if price[x.0 as usize].is_none() { price[x.0 as usize] = Some((sum + r.ticks * 200 / 60) / n); } }
            }
        }
        self.price = price.into_iter().map(|v| v.unwrap_or(0)).collect();
    }

    pub fn item(&self, id: &str) -> Id { *self.item_ix.get(id).unwrap_or_else(|| panic!("no item {id}")) }
    pub fn find_item(&self, id: &str) -> Option<Id> { self.item_ix.get(id).copied() }
    pub fn ent(&self, id: &str) -> Id { *self.ent_ix.get(id).unwrap_or_else(|| panic!("no entity {id}")) }
    /// The usual recipe for an item: the first whose main product it is.
    pub fn recipe_for(&self, item: Id) -> Option<usize> { self.recipes.iter().position(|r| r.item == item) }
    pub fn recipe(&self, id: &str) -> usize { self.recipes.iter().position(|r| r.id == id).unwrap_or_else(|| panic!("no recipe {id}")) }
    /// Can this machine make this recipe?
    pub fn makes(&self, e: Id, r: usize) -> bool { self.ents[e as usize].crafts.contains(&self.recipes[r].cat) }
    pub fn fluid(&self, item: Id) -> bool { self.items.get(item as usize).map_or(false, |i| i.fluid) }
    /// Can this drill mine this at all? Uranium takes acid, and so an electric drill.
    pub fn drills(&self, e: Id, ore: Id) -> bool { ore != self.crude && (ore != self.uranium || !self.ents[e as usize].burner) }
    pub fn stack(&self, item: Id) -> u32 { self.items[item as usize].stack }
}
