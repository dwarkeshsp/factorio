"""Is everything in the real base game here, with the same numbers? `facts.json` holds the numbers of the Factorio wiki, made by tools/wiki_facts.py."""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
FACTS = json.loads((HERE / "facts.json").read_text())
RULES = json.loads((HERE.parents[1] / "data" / "base.json").read_text())
ITEMS = {x["id"]: x for x in RULES["items"]}
IDS = {x["name"].lower(): x["id"] for x in RULES["items"]}
ENTS = {x["id"]: x for x in RULES["entities"]}
RECIPES = {x["id"]: x for x in RULES["recipes"]}
# Names that the wiki's boxes write another way, and things with no item.
ALIAS = {"rail": "rail", "biter nest": "biter-spawner"}
NOT_ITEMS = {"kovarex enrichment process", "nuclear fuel reprocessing", "uranium processing"}


def the(name):
    return IDS.get(name.lower()) or ALIAS.get(name.lower())


def test_every_item_is_here_with_its_numbers():
    wrong = []
    for name, q in FACTS["items"].items():
        if name.lower() in NOT_ITEMS: continue
        i = the(name)
        if not i: wrong.append(f"missing: {name}"); continue
        e = ENTS.get(i)
        def same(what, here, there):
            if here != there: wrong.append(f"{name}: {what} is {here}, should be {there}")
        if "stack" in q and not ITEMS[i].get("fluid"): same("stack", ITEMS[i]["stack"], q["stack"])
        v = ITEMS[i].get("vehicle")
        if "health" in q and (e or v): same("health", v["health"] if v else RULES["combat"]["health"].get(i), q["health"])
        if e and "mining" in q: same("mining time", e["mine_ms"], round(q["mining"] * 1000))
        if e and "size" in q: same("size", sorted([e["w"], e["h"]]), q["size"])
        if e and "resist" in q: same("resistances", {k: [float(x) for x in v] for k, v in RULES["combat"]["resist"].get(i, {}).items()}, {k: v for k, v in q["resist"].items() if k in ("physical", "explosion", "fire", "acid", "laser", "impact", "electric", "poison")})
        worn = RULES["combat"]["armors"].get(i)
        if "resist" in q and (worn or v and "resist" in v): same("resistances", {k: [float(x) for x in r] for k, r in (v["resist"] if v else worn).items()}, q["resist"])
        if v and "mine_ms" in v: same("mining time", v["mine_ms"], round(q["mining"] * 1000))
    assert not wrong, "\n" + "\n".join(wrong)


def test_every_recipe_matches():
    wrong = []
    for name, q in FACTS["items"].items():
        if "recipe" not in q: continue
        i = the(name) or name.lower().replace(" ", "-")
        r = RECIPES.get({"uranium-235": "uranium-processing", "uranium-238": "uranium-processing", "solid-fuel": "solid-fuel-from-petroleum-gas"}.get(i, i))
        if not r:
            if i != "depleted-uranium-fuel-cell": wrong.append(f"no recipe: {name}")
            continue
        takes = {the(k) or k: v for k, v in q["recipe"]["takes"].items()}
        gives = {the(k) or k: v for k, v in q["recipe"]["gives"].items()}
        mine = {k: n * r.get("chances", {}).get(k, 10000) / 10000 for k, n in r["products"].items()}
        if (r["time_ms"] / 1000, r["ingredients"], mine) != (q["recipe"]["seconds"], takes, gives): wrong.append(f"{name}: {r['time_ms'] / 1000} {r['ingredients']} {mine}, should be {q['recipe']['seconds']} {takes} {gives}")
    assert not wrong, "\n" + "\n".join(wrong)


def test_every_technology_matches():
    wrong = []
    techs = {x["name"].lower(): x for x in RULES["technologies"]}
    names = {x["id"]: x["name"] for x in RULES["technologies"]}
    for name, q in FACTS["technologies"].items():
        t = techs.get(name.lower() + " 1") or techs.get(name.lower())
        if not t: wrong.append(f"missing: {name}"); continue
        if not t["trigger"]:
            if t["count"] != q["count"] or t["unit_ms"] / 1000 != q["seconds"]: wrong.append(f"{name}: {t['count']} x {t['unit_ms'] / 1000}, should be {q['count']} x {q['seconds']}")
            if sorted(t["packs"]) != sorted(the(k) or k for k in q["packs"]): wrong.append(f"{name}: packs {t['packs']}, should be {q['packs']}")
        elif not q["trigger"]: wrong.append(f"{name}: has a trigger")
        needs = sorted(names[k].lower() for k in t["prereqs"])
        if needs != sorted(k.lower() for k in q["needs"]): wrong.append(f"{name}: needs {needs}, should be {q['needs']}")
        gives = sorted(RECIPES[k].get("name", ITEMS.get(k, {}).get("name", k)).lower() for k in t["unlocks"])
        if q["unlocks"] and [k.split(" to ")[0] if "cracking" in k else k for k in gives] != sorted(k.lower().split(" to ")[0] if "cracking" in k else k.lower() for k in q["unlocks"]): wrong.append(f"{name}: unlocks {gives}, should be {q['unlocks']}")
    assert not wrong, "\n" + "\n".join(wrong)
