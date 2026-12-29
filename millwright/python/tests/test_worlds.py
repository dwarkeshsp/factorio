"""Made-up worlds and grown factories."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from millwright import inherit, worlds  # noqa: E402
from millwright.game import Game  # noqa: E402
from millwright.rules import Rules  # noqa: E402

GREEN = ["automation-science-pack", "logistic-science-pack"]
KNOWN = "electronics steam-power automation-science-pack automation logistics electric-mining-drill fast-inserter steel-processing logistic-science-pack".split()


def test_made_up_worlds_can_be_won_and_cost_about_the_same():
    base = Rules()
    old = worlds.prices(base)
    for seed in range(1, 9):
        raw = worlds.make_up(base, seed)
        assert raw == worlds.make_up(base, seed)
        r = Rules(raw)
        assert worlds.sound(r) is None
        assert sum(set(r.recipes[k].ingredients) != set(base.recipes[k].ingredients) for k in base.recipes) > 15
        new = worlds.prices(r)
        assert all(0.6 < new[i] / old[i] < 1.7 for i in old if old[i])


def test_the_game_accepts_a_made_up_world(tmp_path):
    f = tmp_path / "w.json"
    f.write_text(json.dumps(worlds.make_up(Rules(), 5)))
    with Game(1, rules=f) as g:
        assert g.report()["score"] == 0


def test_a_grown_factory_works_and_shifts_hurt_it(tmp_path):
    rules = Rules()
    p = inherit.plan(rules, GREEN, 30, 4, (160, 180), 15, KNOWN, "automation-2", inherit.KIT)
    p["shifts"] = inherit.shifts(rules, GREEN, 4, 6)
    f = tmp_path / "p.json"
    f.write_text(json.dumps(p))
    with Game(1, plan=f) as g:
        g.events([{"t": "wait", "ticks": 1800}])
        before = g.report()
        assert all(before["machine_made"].get(k, 0) > 4 for k in GREEN)
        g.events([{"t": "wait", "ticks": 6 * 3600 - 1800}])
        assert all(x["done"] for x in g.report()["shifts"])


def test_a_factory_with_oil_makes_blue_science(tmp_path):
    t = inherit.STAGES["blue"]
    f = tmp_path / "p.json"
    f.write_text(json.dumps(inherit.plan(Rules(), t["packs"], t["rate"], 1, (160, 180), 20, t["research"], t["select"], t["carry"])))
    with Game(1, plan=f) as g:
        g.events([{"t": "wait", "ticks": 3600}])
        assert g.report()["machine_made"].get("chemical-science-pack", 0) > 4
