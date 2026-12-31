"""Boil the wiki's data boxes down to the plain numbers of the base game, for tests/facts.json, which the tests hold the rules against.

    python3 -I tools/wiki_facts.py infoboxes.json python/tests/facts.json

`infoboxes.json` maps page titles (namespace 3002 of wiki.factorio.com, "Infobox:...") to wikitext. Things that only exist in the Space Age expansion, and things long gone from the game, are left out.
"""
import json
import re
import sys

GONE = set("""Copper wire, Filter inserter, Stack filter inserter, Rocket control unit, Rocket control unit (research), Zippy/workbench, Advanced chemistry (research), Alien artifact, Alien science pack, Alien technology (research),
Armor crafting (research), Automated construction (research), Bullet damage (research), Bullet shooting speed (research), Cannon shell damage (research), Cannon shell shooting speed (research), Character logistic slots (research), Character logistic trash slots (research),
Auto character logistic trash slots (research), Chemistry (research), Cluster grenade (research), Combat robot damage (research), Flamethrower damage (research), Flight (research), Grenade damage (research), Gun turret damage (research), Iron axe, Iron working (research),
Laser turret damage (research), Rail signals (research), Rocket damage (research), Rocket defense, Rocket defense (research), Rocket shooting speed (research), Shotgun shell damage (research), Shotgun shell shooting speed (research), Smart chest, Smart inserter, Steel axe,
Curved rail, Player, Wood (archived), Energy weapons damage (research), Blueprint, Blueprint book, Deconstruction planner, Upgrade planner, Red wire, Green wire, Artillery targeting remote, Discharge defense remote, Spidertron remote, Player character, Tree, Rock, Cliff, Raw fish, Uranium ore, Cargo pod, Display panel/old,
Steel plate productivity (research), Rocket part productivity (research), Foundation (research), Lithium processing (research), Ashland tree, Boompuff, Chimney vent, Cuttlepop, Fulgoran lightning attractor, Fulgoran ruin, Fulgoran vault ruin, Fulgorite, Funneltrunk, Hairy clubnub, Lickmaw,
Lithium ice formation, Slipstack, Stingfrond, Sunnycomb, Teflilly, Water cane""".replace("\n", " ").split(", "))


def fields(text):
    return {m[1].strip(): m[2].strip() for m in re.finditer(r"^\|\s*([\w-]+)\s*=\s*(.*?)\s*$", text, re.M)}


def parts(s):
    """'Time, 5 + Iron plate, 3' to [('Time', 5.0), ('Iron plate', 3.0)]"""
    out = []
    for x in filter(None, (q.strip() for q in s.split("+"))):
        m = re.match(r"(.*?),\s*([\d.k]+)$", x)
        out.append((m[1].strip(), float(m[2].replace("k", "e3"))) if m else (x, 1.0))
    return out


def number(s):
    s = re.sub(r"\{\{Quality\|([^|}]*).*", r"\1", s)
    m = re.match(r"[\d.,]+", s)
    return float(m[0].replace(",", "")) if m else None


def main(src, dst):
    boxes = json.load(open(src))
    out = {"items": {}, "technologies": {}}
    for title, text in sorted(boxes.items()):
        name = title.split(":", 1)[1]
        f = fields(text)
        if name in GONE or re.search(r"space-age\s*=\s*yes", text) or "internal-name" not in f and "recipe" not in f and "cost" not in f:
            continue
        if f.get("prototype-type") == "technology" or name.endswith("(research)"):
            cost = dict(parts(f.get("cost", "")))
            out["technologies"][name[:-11]] = {
                "seconds": cost.pop("Time", 0), "packs": sorted(cost), "count": number(f.get("cost-multiplier", "0")) or 0,
                "needs": sorted({n for n, _ in parts(f.get("required-technologies", ""))}),
                "unlocks": sorted(n for n, _ in parts(f.get("effects", ""))), "trigger": f.get("technology-trigger", "")}
            continue
        q = {}
        if "stack-size" in f: q["stack"] = number(f["stack-size"])
        if "health" in f: q["health"] = number(f["health"])
        if "mining-time" in f: q["mining"] = number(f["mining-time"])
        m = re.match(r"(\d+)×(\d+)", f.get("dimensions", ""))
        if m: q["size"] = sorted([int(m[1]), int(m[2])])
        if "resistance" in f:
            q["resist"] = {a.lower(): [float(b), float(c)] for a, b, c in re.findall(r"\{\{Translation\|(\w+)\}\}:?\s*([\d.]+)/([\d.]+)%", f["resistance"])}
        if "recipe" in f:
            made, _, given = f["recipe"].partition("=")
            need = dict(parts(made))
            q["recipe"] = {"seconds": need.pop("Time", None), "takes": need, "gives": dict(parts(given)) or {name: 1.0}}
        out["items"][name] = q
    before(out)
    json.dump(out, open(dst, "w"), indent=0, sort_keys=True)
    print(len(out["items"]), "items,", len(out["technologies"]), "technologies")


def before(out):
    """The info boxes tell of version 2.1, this game is 2.0: put back what the history sections of the pages say was changed."""
    out["items"]["Piercing shotgun shells"]["recipe"] = {"seconds": 8.0, "takes": {"Copper plate": 5.0, "Shotgun shells": 2.0, "Steel plate": 2.0}, "gives": {"Piercing shotgun shells": 1.0}}
    out["items"]["Centrifuge"]["stack"] = 50.0
    out["technologies"]["Military 3"]["unlocks"] = ["Combat shotgun", "Poison capsule", "Slowdown capsule"]
    out["technologies"]["Military 4"]["unlocks"] = ["Cluster grenade", "Piercing shotgun shells"]


main(*sys.argv[1:])
