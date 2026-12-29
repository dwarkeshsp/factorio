"""Play one game with a model and keep everything needed to replay and rescore it.

    python -m millwright.run OUT --model claude-opus-5-6 --minutes 60 --usd 10
    python -m millwright.run OUT --script batches.json --minutes 5        # free, no model
    python -m millwright.run OUT --replay                                 # plays the log again and compares

OUT holds config.json, log.jsonl (one line a turn), frames/, save.json and summary.json.
"""
import argparse
import io
import json
import sys
from pathlib import Path

from . import prompts
from .actions import compile_until_error
from .game import Game
from .players import Script, make

MINUTE = 3600  # ticks


def clock(tick):
    return f"{tick // MINUTE}:{tick // 60 % 60:02d}"


def png(game):
    b = io.BytesIO()
    game.frame().save(b, "PNG")
    return b.getvalue()


def score(report, minutes, window):
    """Value made by machines per minute, over the last `window` minutes of a game of `minutes`."""
    totals = report["machine_value_by_minute"][:minutes]  # running totals at each full minute
    if not totals:
        return {"score": None, "minutes_played": 0}
    if len(totals) < minutes:  # stopped early: nothing is known of the final minutes, so there is no score
        return {"score": None, "minutes_played": len(totals), "total_value": totals[-1]}
    before = totals[minutes - window - 1] if minutes > window else 0
    return {"score": (totals[-1] - before) / window, "minutes_played": minutes, "total_value": totals[-1]}


def start(out, cfg):
    """The game a folder describes, at its first tick."""
    have = {k: out / f"{k}.json" for k in ("rules", "plan") if (out / f"{k}.json").exists()}
    return Game(cfg["seed"], **have)


def play(out, player, cfg, rules=None, plan=None):
    out = Path(out)
    (out / "frames").mkdir(parents=True, exist_ok=False)
    (out / "config.json").write_text(json.dumps(cfg, indent=1))
    if rules:
        (out / "rules.json").write_text(Path(rules).read_text())
    if plan:
        (out / "plan.json").write_text(Path(plan).read_text())
    end, tick, turn, silent, why = cfg["minutes"] * MINUTE, 0, 0, 0, "time"
    with start(out, cfg) as g, open(out / "log.jsonl", "w", buffering=1) as log:
        shot = png(g)
        (out / "frames" / "0000.png").write_bytes(shot)
        player.show(f"The game begins. Game time 0:00 of {cfg['minutes']}:00.", shot)
        while tick < end:
            if player.spent >= cfg["usd"]:
                why = "budget"
                break
            r = player.step()
            turn += 1
            rec = {"turn": turn, "tick": tick, "think": round(r.seconds, 3), "stop": r.stop, "text": r.text, "thinking": r.thinking, "usd": r.usd, "tokens": r.tokens}
            events = []
            if cfg["speed"]:  # the world runs on while the model thinks, and only then come its actions
                events.append({"t": "wait", "ticks": round(r.seconds * 60 * cfg["speed"])})
            notes = []
            if r.stop == "act":
                for _, actions in r.calls:
                    e, wrong = compile_until_error(actions)
                    events += e
                    notes.append(wrong or "Done.")
            # Never play past the end of the game.
            events = cut(events, end - tick)
            if events:
                tick = g.events(events)
            rec.update(calls=[a for _, a in r.calls], notes=notes, events=events, tick_after=tick)
            log.write(json.dumps(rec) + "\n")
            shot = png(g)
            (out / "frames" / f"{turn:04d}.png").write_bytes(shot)
            if r.stop == "refusal":
                why = "refusal"
                break
            now = f"Game time {clock(tick)} of {cfg['minutes']}:00."
            if r.stop == "act":
                silent = 0
                notes[-1] += " " + now
                player.results(r.calls, notes, shot)
            else:
                silent += 1
                if silent == 3:
                    why = "stopped acting"
                    break
                if r.calls:  # a reply cut off mid-call: answer the calls, do nothing
                    player.results(r.calls, ["Not done: your reply was cut off." for _ in r.calls], shot)
                else:
                    player.show(f"Nothing was done. {now} Use the act tool to go on playing.", shot)
            if player.full() and tick < end:
                text, usd, tokens = player.write_notes()
                log.write(json.dumps({"turn": turn, "wrote_notes": text, "usd": usd, "tokens": tokens}) + "\n")
                if text:
                    player.restart(text, shot)
        report = g.report()
        s = {"ended": why, "turns": turn, "game_time": clock(tick), "usd": round(player.spent, 4), **score(report, cfg["minutes"], cfg["window"]), "report": report}
        (out / "summary.json").write_text(json.dumps(s, indent=1))
        g.save(out / "save.json")
    return s


def cut(events, ticks):
    """Keep the events that fit in `ticks` of game time."""
    kept = []
    for e in events:
        n = e.get("ticks", 0)
        if n > ticks:
            if ticks:
                kept.append({"t": "wait", "ticks": ticks})
            return kept
        kept.append(e)
        ticks -= n
    return kept


def replay(out):
    out = Path(out)
    cfg, old = json.loads((out / "config.json").read_text()), json.loads((out / "summary.json").read_text())
    with start(out, cfg) as g:
        for line in open(out / "log.jsonl"):
            e = json.loads(line).get("events")
            if e:
                g.events(e)
        return g.report() == old["report"]


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("out")
    a.add_argument("--model")
    a.add_argument("--script", help="JSON list of action lists, played in place of a model")
    a.add_argument("--think", type=float, default=0, help="with --script, pretend seconds of thought a turn")
    a.add_argument("--replay", action="store_true")
    a.add_argument("--seed", type=int, default=1)
    a.add_argument("--rules", help="a rules file; the normal game without it")
    a.add_argument("--plan", help="a plan file: what already stands in the world, and what changes during the game")
    a.add_argument("--minutes", type=int, default=60)
    a.add_argument("--window", type=int, default=10, help="final minutes that count")
    a.add_argument("--speed", type=float, default=0, help="how fast the game runs while the model thinks: 0 stops it, 1 is real time")
    a.add_argument("--effort", default="medium")
    a.add_argument("--usd", type=float, default=0, help="stop once this much is spent")
    a = a.parse_args()
    if a.replay:
        same = replay(a.out)
        print("The replay matches the recorded game." if same else "The replay differs from the recorded game.")
        sys.exit(not same)
    if bool(a.model) == bool(a.script):
        sys.exit("give either --model or --script")
    if a.model and a.usd <= 0:
        sys.exit("a model costs money: set a limit with --usd")
    window = min(a.window, a.minutes)
    cfg = {"model": a.model or "script", "effort": a.effort, "seed": a.seed, "rules": Path(a.rules).stem if a.rules else "base", "plan": Path(a.plan).stem if a.plan else None, "minutes": a.minutes,
           "window": window, "speed": a.speed, "usd": a.usd or 1e9, "prompt": prompts.VERSION}
    if a.model:
        player = make(a.model, prompts.system(a.minutes, window, a.speed), effort=a.effort)
    else:
        player = Script(json.loads(Path(a.script).read_text()), a.think)
    s = play(a.out, player, cfg, a.rules, a.plan)
    print(json.dumps({k: v for k, v in s.items() if k != "report"}))


if __name__ == "__main__":
    main()
