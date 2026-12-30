"""Make up the rules of a new world: the same game to look at, in which remembered recipes, ratios and builds are wrong.

    python -m millwright.worlds OUT.json --seed 7

Amounts, crafting times and machine speeds change, and many recipes swap one ingredient for another. What
stays the same is the shape of the game: which technology unlocks what, what is dug up and how, and the total work on the way
to a rocket, so that scores in different worlds can be compared. Every world is checked: each recipe can be made with what is
known when it is unlocked, and nothing needs itself.
"""
import argparse
import copy
import json
import math
import random
from pathlib import Path

from .rules import Rules

FACTORS = [0.5, 0.67, 1, 1.5, 2]
SPEEDS = [0.67, 0.8, 1, 1.25, 1.5]
SWAPS = 0.4
WITHIN = math.log(1.3)  # how far the work in any one item may drift from the normal game
WORK_PER_SECOND = 0.2  # as the game prices things: a second of crafting is worth a fifth of a piece of ore
RAW = {"wood", "coal", "stone", "iron-ore", "copper-ore", "crude-oil", "water", "steam", "uranium-ore", "raw-fish"}


def prices(rules):
    p = {i: {"crude-oil": 0.1, "water": 0, "steam": 0}.get(i, 1) for i in RAW}
    for _ in rules.recipes:
        for i in rules.items:
            r = rules.recipe(i)
            if i not in p and r and all(k in p for k in r.ingredients):
                p[i] = (sum(p[k] * n for k, n in r.ingredients.items()) + r.seconds * WORK_PER_SECOND) / sum(r.products.values())
    return p


def known(rules):
    """For each recipe, everything that can be made by the time it is unlocked."""
    first = {r for r, x in rules.recipes.items() if x.enabled}
    unlocked = {}

    def before(t):
        if t not in unlocked:
            x = rules.technologies[t]
            unlocked[t] = first.union(x["unlocks"], *(before(q) for q in x["prereqs"]))
        return unlocked[t]

    def makes(recipes):
        have, grew = set(RAW), True
        while grew:
            new = {p for r in recipes for p in rules.recipes[r].products if set(rules.recipes[r].ingredients) <= have} - have
            have |= new
            grew = bool(new)
        return have
    out = {r: makes(first) for r in first}
    for t, x in rules.technologies.items():
        for r in x["unlocks"]:
            out.setdefault(r, makes(before(t)))
    return out


def needs(rules, item, seen=None):
    seen = set() if seen is None else seen
    r = rules.recipe(item)
    for k in r.ingredients if r else ():
        if k not in seen:
            seen.add(k)
            needs(rules, k, seen)
    return seen


def sound(rules):
    """What is wrong with a set of rules, or None."""
    for r, have in known(rules).items():
        if not r.endswith(("-barrel", "-reprocessing")) and not set(rules.recipes[r].ingredients) <= have:  # as in the normal game, these come before some of what goes into them
            return f"{r} cannot be made when it is unlocked"
    return next((f"{i} needs itself" for i in rules.items if not i.startswith(("uranium-2", "depleted")) and i in needs(rules, i)), None)


def variation(r, base, rng, usable, price, old_price):
    """One random change to a recipe: other amounts, another time and perhaps one ingredient for another."""
    r = copy.deepcopy(r)
    ing, main = r["ingredients"], next(iter(r["products"]))
    solid = [k for k in ing if k not in base.fluids]
    r["time_ms"] = max(500, round(r["time_ms"] * rng.choice(FACTORS) / 100) * 100)
    if usable and solid:
        out = rng.choice(solid)
        worth = old_price[out] * ing[out]
        fits = [k for k in usable if k not in ing and 0.5 <= worth / price[k] <= 60]
        if fits:
            del ing[out]
            new = rng.choice(fits)
            ing[new] = max(1, round(worth / price[new]))
    for k in ing:
        ing[k] = max(1, round(ing[k] * rng.choice(FACTORS)))
    if r["products"][main] > 1 and main not in base.fluids:
        r["products"][main] = max(1, r["products"][main] + rng.choice([-1, 0, 1]))
    return r


def make_up(base, seed):
    rng = random.Random(f"world-{seed}")
    raw = copy.deepcopy(base.raw)
    raw["name"] = f"world-{seed}"
    old_price, have = prices(base), known(base)
    parts = {k for r in base.recipes.values() for k in r.ingredients} - base.fluids - {"uranium-ore", "raw-fish", "wood", "firearm-magazine", "piercing-rounds-magazine", "grenade"}
    at = {r["id"]: i for i, r in enumerate(raw["recipes"])}
    price = {i: old_price[i] for i in RAW}
    usual = [r for r in map(base.recipe, base.order(sorted(base.items))[::-1]) if r]  # ingredients first, so that costs do not pile up along a chain
    seen = set()
    for r in usual + list(base.recipes.values()):
        if r.id not in seen:
            seen.add(r.id)
            if r.id.endswith("-barrel"):  # filling and emptying barrels must give back what went in
                continue
            if any(k not in price for k in r.ingredients):  # enriching uranium and its like need what they make
                for k in r.products:
                    if k in old_price:
                        price.setdefault(k, old_price[k])
                continue
            item = next(iter(r.products))
            if item not in old_price:
                continue
            now = raw["recipes"][at[r.id]]
            swap = r.category in ("craft", "assemble", "mix") and rng.random() < SWAPS
            usable = sorted(k for k in parts & have[r.id] if k in price and k != item) if swap else []
            best = None
            for _ in range(60):
                v = variation(now, base, rng, usable, price, old_price)
                if v == now or usable and set(v["ingredients"]) == set(now["ingredients"]):
                    continue
                p = (sum(price[k] * n for k, n in v["ingredients"].items()) + v["time_ms"] / 1000 * WORK_PER_SECOND) / sum(v["products"].values())
                off = abs(math.log(p / old_price[item])) if r is base.recipe(item) else 0
                if not best or off < best[0]:
                    best = off, p, v
                if off < WITHIN:
                    break
            if best:
                raw["recipes"][at[r.id]] = best[2]
            if r is base.recipe(item):
                for k in r.products:
                    price.setdefault(k, best[1] if best else old_price[k])
    for e in raw["entities"]:  # boilers and engines are left alone, so that one still feeds two
        if e["type"] in ("drill", "assembler", "furnace", "lab"):
            e["speed_pm"] = round(e["speed_pm"] * rng.choice(SPEEDS) / 50) * 50
    # Dearer packs, fewer of them: each technology keeps the work it has in the normal game. Space science, which comes from rockets, has no price.
    rules = Rules(raw)
    new_price = prices(rules)
    for t in raw["technologies"]:
        if t["packs"]:
            t["count"] = max(5, round(t["count"] * sum(old_price.get(p, 0) for p in t["packs"]) / sum(new_price.get(p, 0) for p in t["packs"]) / 5) * 5)
    wrong = sound(rules)
    if wrong:
        raise ValueError(f"world {seed}: {wrong}")
    return raw


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("out")
    a.add_argument("--seed", type=int, required=True)
    a = a.parse_args()
    Path(a.out).write_text(json.dumps(make_up(Rules(), a.seed), indent=1) + "\n")


if __name__ == "__main__":
    main()
