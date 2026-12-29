"""Read a rules file for the tools that build worlds and score games."""
import json
from pathlib import Path
from types import SimpleNamespace

BASE = Path(__file__).resolve().parents[2] / "data" / "base.json"


class Rules:
    def __init__(self, path=None):
        self.raw = json.loads(Path(path or BASE).read_text())
        self.recipes = {r["id"]: SimpleNamespace(ingredients=r["ingredients"], count=r["count"], seconds=r["time_ms"] / 1000, smelt=r["category"] == "smelt") for r in self.raw["recipes"]}
        self.entities = {e["id"]: e for e in self.raw["entities"]}
        self.technologies = {t["id"]: t for t in self.raw["technologies"]}
        self.lab_packs, self.lab_seconds = [], 30

    def order(self, goals):
        """Everything the goals need, each item before what it is made from."""
        seen, out = set(), []

        def visit(i):
            if i in seen:
                return
            seen.add(i)
            for k in self.recipes[i].ingredients if i in self.recipes else ():
                visit(k)
            out.append(i)
        for g in goals:
            visit(g)
        return out[::-1]

    def block_limit(self, item):
        """Items a second one block may be asked for, so that a factory has several smaller blocks of common things."""
        return {True: 4.0, False: 5.0}[item not in self.recipes] if item not in self.recipes or self.recipes[item].smelt else 3.0

    def watts(self, id):
        e = self.entities[id]
        return 0 if e.get("burner") or e["type"] in ("engine", "boiler") else e.get("power_w", 0) + e.get("drain_w", 0)
