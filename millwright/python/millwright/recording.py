"""Turn a recording of a full-speed browser game (web/bench.html) into a run folder like the ones run.py writes.

    python -m millwright.recording FILE OUT [--every 10]

The game is played again from the recorded input and must end in the same state, or this fails.
"""
import argparse
import json
import sys
from pathlib import Path

from .run import MINUTE, clock, png, score, start


def batches(events, ticks):
    """The recorded input in pieces of about `ticks` of game time, cutting waits where needed."""
    part, room = [], ticks
    for e in events:
        n = e.get("ticks", 0)
        while e["t"] == "wait" and n >= room:
            yield part + [{"t": "wait", "ticks": room}]
            n, part, room = n - room, [], ticks
        if e["t"] != "wait" or n:
            part.append({**e, "ticks": n} if e["t"] == "wait" else e)
            room -= n
    if part:
        yield part


def unpack(file, out, every=10):
    r, out = json.loads(Path(file).read_text()), Path(out)
    (out / "frames").mkdir(parents=True)
    for k in ("rules", "plan"):
        if r.get(k):
            (out / f"{k}.json").write_text(r[k])
    cfg = {"model": r["player"], "effort": None, "seed": r["seed"], "rules": r["rules_name"], "plan": r["plan_name"], "minutes": r["minutes"],
           "window": r["window"], "speed": 1, "usd": 0, "prompt": "browser", "started": r["started"], "user_agent": r["user_agent"]}
    (out / "config.json").write_text(json.dumps(cfg, indent=1))
    tick = turn = 0
    with start(out, cfg) as g, open(out / "log.jsonl", "w") as log:
        (out / "frames" / "0000.png").write_bytes(png(g))
        for turn, e in enumerate(batches(r["events"], every * 60), 1):
            before, tick = tick, g.events(e)
            log.write(json.dumps({"turn": turn, "tick": before, "events": e, "tick_after": tick}) + "\n")
            (out / "frames" / f"{turn:04d}.png").write_bytes(png(g))
        report = g.report()
    if "report" in r and r["report"] != report:
        raise SystemExit("The replay differs from the recorded game.")
    s = {"ended": "time" if tick == r["minutes"] * MINUTE else "cut short", "turns": turn, "game_time": clock(tick), "usd": 0, **score(report, r["minutes"], r["window"]), "report": report}
    (out / "summary.json").write_text(json.dumps(s, indent=1))
    return s


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("file")
    a.add_argument("out")
    a.add_argument("--every", type=int, default=10, help="game seconds between frames")
    a = a.parse_args()
    s = unpack(a.file, a.out, a.every)
    print(json.dumps({k: v for k, v in s.items() if k != "report"}))


if __name__ == "__main__":
    sys.exit(main())
