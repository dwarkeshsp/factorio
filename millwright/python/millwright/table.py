"""Puts finished games into one table for each world: who got how far, how soon and for how much.

    python -m millwright.table OUT [OUT ...] [--usd 25]

Run diagnose.py on the games first. Games belong together when they have the same world and length; the model with the best
average margin over the factory left alone comes first. `--usd` adds the score each game had when it had cost that much.
"""
import argparse
import json
from collections import defaultdict
from pathlib import Path
from statistics import mean


def read(out):
    """One game as a row, or None if it is not finished."""
    out = Path(out)
    if not all((out / x).exists() for x in ("config.json", "summary.json", "diagnosis.json")):
        return None
    cfg, end, d = (json.loads((out / x).read_text()) for x in ("config.json", "summary.json", "diagnosis.json"))
    firsts = end["report"]["firsts"]
    rocket = firsts.get("rocket")
    if rocket and rocket > end["report"]["tick"]:  # builds before this file counted from the start of the save, not of the game
        rocket -= min(firsts.values())
    points, alone = d["points_by_minute"], d["alone"]
    time = d["time_seconds"]
    return {
        "world": (cfg.get("plan") or "empty map", cfg.get("rules", "base"), cfg["minutes"]), "model": cfg["model"], "score": end["score"],
        "alone": alone[min(len(points), len(alone)) - 1] if alone else 0, "minutes": end["report"]["minutes"], "usd": end["usd"],
        "launch": rocket / 3600 if rocket else None, "waiting": time["waiting"] / max(1, sum(time.values())), "cut": {"budget": "budget ran out", "failed": "broke off", "refusal": "refused to go on"}.get(end["ended"]), "by_usd": d["turn_minute_usd"], "points": points,
    }


def at_usd(row, usd):
    """The score when the game had cost this much. A game that ended for less keeps its last one."""
    if usd >= row["usd"]:
        return row["score"]
    minute = max((m for _, m, u in row["by_usd"] if u <= usd), default=0)
    k = min(int(minute), len(row["points"]))
    return row["points"][k - 1] if k else 0


def ranking(rows):
    """For each world its models, best average margin first."""
    worlds = defaultdict(lambda: defaultdict(list))
    for r in rows:
        worlds[r["world"]][r["model"]].append(r)
    return {w: sorted(m.items(), key=lambda x: -mean(r["score"] - r["alone"] for r in x[1])) for w, m in sorted(worlds.items())}


def show(rows, usd=None):
    text = []
    for (plan, rules, minutes), models in ranking(rows).items():
        text += [f"## {plan}, {minutes} minutes" + ("" if rules == "base" else f", rules {rules}"), "",
                 "| Model | Games | Score | Over left alone | Launched at | Waiting | Cost |" + (f" Score at ${usd:g} |" if usd else ""), "| --- " * (7 + bool(usd)) + "|"]
        for model, games in models:
            s = sorted(r["score"] for r in games)
            spread = f"{mean(s):,.0f}" + (f" ({s[0]:,.0f} to {s[-1]:,.0f})" if len(s) > 1 else "")
            cut = [r for r in games if r["cut"]]
            for why in sorted({r["cut"] for r in cut}):
                spread += f", {why} at minute " + " and ".join(f"{r['minutes']:.0f}" for r in cut if r["cut"] == why)
            went = [f"{r['launch']:.0f}" for r in games if r["launch"] is not None]
            text.append(f"| {model} | {len(games)} | {spread} | {mean(r['score'] - r['alone'] for r in games):,.0f} | {', '.join(went) or 'no'} | "
                        f"{mean(r['waiting'] for r in games):.0%} | ${mean(r['usd'] for r in games):,.0f} |" + (f" {mean(at_usd(r, usd) for r in games):,.0f} |" if usd else ""))
        text.append("")
    return "\n".join(text)


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("out", nargs="+")
    a.add_argument("--usd", type=float)
    a = a.parse_args()
    rows = {o: read(o) for o in a.out}
    for o, r in rows.items():
        if r is None:
            print(f"{o}: not finished or not diagnosed, left out")
    print(show([r for r in rows.values() if r], a.usd))


if __name__ == "__main__":
    main()
