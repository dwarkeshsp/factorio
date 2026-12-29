"""Write the other rule sets in data/ from data/base.json. Run after changing the base rules."""
import copy
import json
from pathlib import Path

DATA = Path(__file__).resolve().parents[1] / "data"
base = json.loads((DATA / "base.json").read_text())


def write(name, rules):
    rules["name"] = name
    (DATA / f"{name}.json").write_text(json.dumps(rules, indent=1) + "\n")


# A head start: parts for a small powered factory, and every recipe known. For drills and for trying things out.
r = copy.deepcopy(base)
r["start_items"] = {
    "transport-belt": 400, "underground-belt": 20, "splitter": 10, "inserter": 50, "burner-inserter": 10,
    "long-handed-inserter": 10, "small-electric-pole": 100, "pipe": 50, "offshore-pump": 2, "boiler": 2,
    "steam-engine": 4, "electric-mining-drill": 20, "burner-mining-drill": 5, "stone-furnace": 20,
    "assembling-machine-1": 10, "lab": 4, "coal": 150, "iron-chest": 10, "iron-plate": 200, "copper-plate": 200,
    "iron-gear-wheel": 100, "electronic-circuit": 100,
}
for x in r["recipes"]:
    x["enabled"] = True
write("parts", r)

# Changed numbers: the same game to look at, but remembered recipes and ratios no longer hold.
r = copy.deepcopy(base)
new = {
    "iron-gear-wheel": ({"iron-plate": 3}, 1, 800),
    "copper-cable": ({"copper-plate": 1}, 3, 500),
    "electronic-circuit": ({"copper-cable": 2, "iron-plate": 2}, 1, 1000),
    "automation-science-pack": ({"copper-plate": 2, "iron-gear-wheel": 1}, 1, 3000),
    "iron-plate": ({"iron-ore": 1}, 1, 4000),
    "copper-plate": ({"copper-ore": 2}, 1, 2400),
}
for x in r["recipes"]:
    if x["id"] in new:
        x["ingredients"], x["products"], x["time_ms"] = new[x["id"]][0], {x["id"]: new[x["id"]][1]}, new[x["id"]][2]
write("changed-numbers", r)
