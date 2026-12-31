"""Read a rules file for the tools that build worlds and score games."""
import json
from pathlib import Path
from types import SimpleNamespace

BASE = Path(__file__).resolve().parents[2] / "data" / "base.json"


class Rules:
    def __init__(self, source=None):
        self.raw = source if isinstance(source, dict) else json.loads(Path(source or BASE).read_text())
        self.recipes = {r["id"]: SimpleNamespace(**r, seconds=r["time_ms"] / 1000) for r in self.raw["recipes"]}
        self.entities = {e["id"]: e for e in self.raw["entities"]}
        self.items = {i["id"]: i for i in self.raw["items"]}
        self.technologies = {t["id"]: t for t in self.raw["technologies"]}
        self.fluids = {i for i, x in self.items.items() if x.get("fluid")}

    def recipe(self, item):
        """The usual way to make an item: the recipe named after it, or the first whose main product it is. None for raw materials."""
        if item in self.recipes:
            return self.recipes[item]
        return next((r for r in self.recipes.values() if item in r.products and not r.id.startswith("empty-") and len(r.products) == 1), next((r for r in self.recipes.values() if item in r.products and not r.id.startswith("empty-")), None))

    def order(self, goals):
        """Everything the goals need, each item before what it is made from."""
        seen, out = set(), []

        def visit(i):
            if i in seen:
                return
            seen.add(i)
            r = self.recipe(i)
            for k in r.ingredients if r else ():
                visit(k)
            out.append(i)
        for g in goals:
            visit(g)
        return out[::-1]

    def watts(self, id):
        e = self.entities[id]
        return 0 if e.get("burner") or e["type"] in ("engine", "boiler", "solar", "accumulator") else e.get("power_w", 0) + e.get("drain_w", 0)
