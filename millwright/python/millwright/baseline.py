"""What a world scores when nobody builds anything: research is kept on the way to the rocket and the factory just runs.

    python -m millwright.baseline PLAN.json --minutes 60

A player who takes over a running factory gets these points for a few clicks, so a score only says something next to this one.
"""
import argparse
import json
import tempfile
from pathlib import Path

from .game import Game
from .rules import BASE, Rules


def way(rules, made, known):
    """The technologies a rocket needs, each after those it builds on. Among those that are open, first the ones that use the most
    kinds of the science packs the factory makes, since they are worth the most a minute, and then the cheapest."""
    tech = rules.technologies
    need, todo = set(), [t for t, x in tech.items() if "rocket-part" in x["unlocks"]]
    while todo:
        t = todo.pop()
        if t not in need:
            need.add(t)
            todo += tech[t]["prereqs"]
    out = [t for t in known if t in need]
    while len(out) < len(need):
        out.append(min((t for t in sorted(need) if t not in out and all(q in out for q in tech[t]["prereqs"])), key=lambda t: (not set(tech[t].get("packs", ())) <= made, -len(tech[t].get("packs", ())), tech[t].get("count", 0))))
    return out


def baseline(plan, minutes, rules=None, seed=1):
    p = json.loads(Path(plan).read_text())
    if "from" not in p:  # a game taken over keeps the research its last player lined up
        p["setup"].append({"do": "queue", "ids": way(Rules(rules or BASE), {s["recipe"] for s in p["setup"] if s.get("recipe", "").endswith("science-pack")},
                                                            [t for s in p["setup"] if s["do"] == "research" for t in s["ids"]])})
    with tempfile.NamedTemporaryFile("w", suffix=".json") as f:
        json.dump(p, f)
        f.flush()
        with Game(seed=seed, rules=rules, plan=f.name) as g:
            for _ in range(minutes):
                g.events([{"t": "wait", "ticks": 3600}])
            return g.report()


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("plan")
    a.add_argument("--minutes", type=int, default=60)
    a.add_argument("--rules")
    a.add_argument("--seed", type=int, default=1)
    a = a.parse_args()
    r = baseline(a.plan, a.minutes, a.rules, a.seed)
    print(json.dumps({"score": round(r["score"], 1), "by_minute": [round(x) for x in r["score_by_minute"]], "research": r["research"]}, indent=1))


if __name__ == "__main__":
    main()
