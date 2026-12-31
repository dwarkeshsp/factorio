"""Look back at finished games: play the log again and measure how the player ran things.

    python -m millwright.diagnose OUT [OUT ...]

Writes OUT/diagnosis.json and prints a summary. Nothing here changes the score.

- curve: points by game minute, and by turn and dollar, so that games which stopped at different times can be compared.
- alone: points by game minute if nobody had built anything and only research had been kept going; missing without a plan.
- stopped: spells of whole minutes in which not one point was made, as [first minute, number of minutes]. In an inherited
  factory this means that research stood still.
- breakages: spells in which a machine that had been working stood still for want of power, fuel, ore or ingredients, or
  because its output was full, and how long each lasted. Only spells of over a minute count; many are normal waiting, so
  compare games with each other, and look at power, fuel and ore first.
- shifts: for each one, what the factory made per minute before it, the worst minute after it, and the minutes until it was
  back to nine tenths, or null if it never was. Each is followed until the next shift, or to the end of the game.
- refusals: messages by which the game turned something down, how often each came back, and how many came back again after
  the player had last written notes.
- time: how much game time passed while waiting, walking and doing.
"""
import json
import sys
from collections import Counter, defaultdict
from pathlib import Path

from .baseline import baseline
from .run import MINUTE, start

STILL = {"NoPower": "power", "LowPower": "power", "NoFuel": "fuel", "NoSteam": "power", "NoWater": "power", "NoResources": "ore", "NoIngredients": "ingredients", "OutputFull": "output full"}
REFUSED = ("Too far", "Something is", "Cannot", "Must be", "Not enough", "Inventory is full", "does not go", "You have no", "You are standing", "Nothing to take", "no key")


def pieces(events, tick, every):
    """Events cut so that the world can be looked at every so many ticks."""
    part = []
    for e in events:
        n = e.get("ticks", 0)
        while e["t"] == "wait" and n and tick // every != (tick + n) // every:
            k = every - tick % every
            yield part + [{"t": "wait", "ticks": k}]
            tick, n, part = tick + k, n - k, []
        part.append({**e, "ticks": n} if e["t"] == "wait" else e)
        tick += n
    yield part


def diagnose(out):
    out = Path(out)
    cfg = json.loads((out / "config.json").read_text())
    lines = [json.loads(x) for x in open(out / "log.jsonl")]
    curve, per_minute, spells, open_spells, worked = [], [], [], {}, set()
    said, after_notes, seen, time = Counter(), Counter(), set(), Counter()
    tick = usd = 0
    noted = False
    with start(out, cfg) as g:
        before = defaultdict(int)
        for x in lines:
            usd += x.get("usd", 0)
            if "wrote_notes" in x:
                noted, seen = True, set(said)
                continue
            for part in pieces(x["events"], tick, 600):
                if not part:
                    continue
                was, tick = tick, g.events(part)
                c = g.census()
                alive = set()
                for id, kind, mx, my, status, recipe in c["machines"]:
                    alive.add(id)
                    if status == "Working":
                        worked.add(id)
                        if id in open_spells:
                            spells.append((*open_spells.pop(id), tick))
                    elif id in worked and status in STILL and "inserter" not in kind:
                        why = STILL[status]
                        if id in open_spells and open_spells[id][2] != why:
                            spells.append((*open_spells.pop(id), tick))
                        open_spells.setdefault(id, (kind, recipe, why, tick))
                for id in set(open_spells) - alive:  # taken down: that is an answer too
                    spells.append((*open_spells.pop(id), tick))
                worked &= alive
                for m, t in c["messages"]:
                    if was < t <= tick and any(k in m for k in REFUSED):
                        said[m] += 1
                        if noted and m in seen:
                            after_notes[m] += 1
                if tick // MINUTE != was // MINUTE:
                    made = g.report()["machine_made"]
                    per_minute.append({k: v - before[k] for k, v in made.items() if v != before[k]})
                    before.update(made)
            held = 0
            for e in x["events"]:
                if e["t"] == "key_down" and e["key"] in "wasd":
                    held += 1
                elif e["t"] == "key_up" and e["key"] in "wasd":
                    held -= 1
                n = e.get("ticks", 0)
                time["walking" if held else "waiting" if e["t"] == "wait" and n > 60 else "doing"] += n
            curve.append((x["turn"], round(tick / MINUTE, 2), round(usd, 2), None))
        report = g.report()
    spells += [(*s, tick) for s in open_spells.values()]
    long = [s for s in spells if s[4] - s[3] > MINUTE]
    lost = Counter()
    for kind, recipe, why, a, b in long:
        lost[why] += b - a
    have = {k: out / f"{k}.json" for k in ("plan", "rules")}
    alone = baseline(have["plan"], round(tick / MINUTE), have["rules"] if have["rules"].exists() else None, cfg["seed"]) if have["plan"].exists() else None
    d = {
        "score": round(report["score"], 2), "turns": len(curve), "minutes": round(tick / MINUTE, 1), "usd": round(usd, 2),
        "points_by_minute": [round(p, 2) for p in report["score_by_minute"]],
        **({"alone": [round(p, 2) for p in alone["score_by_minute"]]} if alone else {}),
        "stopped": stopped(report["score_by_minute"]),
        "breakages": {k: {"spells": sum(s[2] == k for s in long), "machine_minutes": round(v / MINUTE, 1)} for k, v in lost.most_common()},
        "shifts": shift_recoveries(per_minute, report),
        "refusals": {"all": sum(said.values()), "again_after_notes": sum(after_notes.values()), "most": said.most_common(5)},
        "time_seconds": {k: round(v / 60) for k, v in time.items()},
        "turn_minute_usd": [c[:3] for c in curve][:: max(1, len(curve) // 60)],
        "made_per_minute": per_minute,
    }
    (out / "diagnosis.json").write_text(json.dumps(d, indent=1))
    return d


def stopped(points):
    """Runs of whole minutes without a point, as [first minute counted from 1, how many]."""
    runs = []
    for i in range(len(points)):
        if points[i] - (points[i - 1] if i else 0) < 1e-6:
            if runs and sum(runs[-1]) == i + 1:
                runs[-1][1] += 1
            else:
                runs.append([i + 1, 1])
    return runs


def shift_recoveries(per_minute, report):
    """Output of science around each shift: before, worst after, and minutes until nine tenths of before."""
    packs = [k for k in report["machine_made"] if k.endswith("science-pack")]
    made = [sum(m.get(k, 0) for k in packs) for m in per_minute]
    done = sorted((x for x in report["shifts"] if x["done"]), key=lambda x: x["done"])
    ends = [x["done"] // MINUTE for x in done[1:]] + [len(made)]
    return [recovery(x["name"], x["done"] // MINUTE, made[:end]) for x, end in zip(done, ends)]


def recovery(name, at, made):
    before = sum(made[max(0, at - 5):at]) / max(1, min(5, at))
    later = [sum(made[i:i + 3]) / 3 for i in range(at + 1, len(made) - 2)]
    low = min(range(len(later)), key=later.__getitem__, default=None)
    back = next((i + 1 for i in range(low, len(later)) if later[i] >= 0.9 * before), None) if low is not None else None
    return {"name": name, "minute": at, "before": round(before, 1), "worst": round(later[low], 1) if low is not None else None, "minutes_to_recover": back}


def main():
    for out in sys.argv[1:]:
        d = diagnose(out)
        print(out)
        for k, v in d.items():
            if k not in ("turn_minute_usd", "made_per_minute"):
                print(f"  {k}: {json.dumps(v)}")


if __name__ == "__main__":
    main()
