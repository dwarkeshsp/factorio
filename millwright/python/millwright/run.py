"""Play one game with a model and keep everything needed to replay and rescore it.

    python -m millwright.run OUT --model claude-opus-5-6 --minutes 60 --usd 10
    python -m millwright.run OUT --script batches.json --minutes 5        # free, no model
    python -m millwright.run OUT --resume --usd 20                        # goes on with a game that was cut off or ran out of money
    python -m millwright.run OUT --lessons                                # after a game: the model writes what it learned to lessons.md
    python -m millwright.run NEXT --after OUT --model ...                 # a new game, begun with those lessons
    python -m millwright.run OUT --replay                                 # plays the log again and compares

OUT holds config.json, log.jsonl (one line a turn), chat.jsonl (what the model was sent and said), frames/, save.json and summary.json.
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


def shoot(game, path):
    """Save the screen and return it as the model gets it. JPEG, because a hundred of these must fit in one request."""
    b = io.BytesIO()
    game.frame().save(b, "JPEG", quality=92, subsampling=0)
    path.write_bytes(b.getvalue())
    return b.getvalue()


def score(report, minutes):
    """Points gained on the way to a rocket, and what machines made per minute at the end. A game that stopped early is marked as not whole."""
    value = report["machine_value_by_minute"][:minutes]
    late = value[-1 - min(10, len(value) - 1)] if len(value) > 1 else 0
    return {"score": round(report["score"], 3), "whole": len(value) >= minutes or report["rockets"] > 0, "minutes_played": len(value),
            "value_per_minute": round((value[-1] - late) / min(10, max(1, len(value) - 1)), 2) if value else 0}


def start(out, cfg):
    """The game a folder describes, at its first tick."""
    have = {k: out / f"{k}.json" for k in ("rules", "plan") if (out / f"{k}.json").exists()}
    return Game(cfg["seed"], **have)


def play(out, player, cfg, rules=None, plan=None, before=None, handover=None):
    out = Path(out)
    (out / "frames").mkdir(parents=True, exist_ok=False)
    (out / "config.json").write_text(json.dumps(cfg, indent=1))
    if rules:
        (out / "rules.json").write_text(Path(rules).read_text())
    if plan:
        (out / "plan.json").write_text(Path(plan).read_text())
    if before:
        (out / "before.md").write_text(before)
    if handover:
        (out / "handover.md").write_text(handover)
    with start(out, cfg) as g:
        player.show(f"The game begins. Game time 0:00 of {cfg['minutes']}:00.", shoot(g, out / "frames" / "0000.jpg"))
        player.keep(out / "chat.jsonl", 0)
        return go_on(out, player, cfg, g, 0, 0)


def resume(out, player, cfg):
    """Go on with a game that was cut off, from its last whole turn and with the same conversation."""
    out = Path(out)
    last = player.recall(out / "chat.jsonl", out / "frames")
    lines = [x for x in map(json.loads, open(out / "log.jsonl")) if x["turn"] <= last]
    (out / "log.jsonl").write_text("".join(json.dumps(x) + "\n" for x in lines))
    player.spent = sum(x["usd"] for x in lines)
    turns = [x for x in lines if "events" in x]
    player.context = sum(turns[-1]["tokens"].values()) if turns and "wrote_notes" not in lines[-1] else 0
    with start(out, cfg) as g:
        tick = 0
        for x in turns:
            if x["events"]:
                tick = g.events(x["events"])
        if turns and tick != turns[-1]["tick_after"]:
            raise SystemExit("this build of the game does not replay the log; resume with the build that began it")
        return go_on(out, player, cfg, g, tick, last)


def go_on(out, player, cfg, g, tick, turn):
    end, silent, why, error = cfg["minutes"] * MINUTE, 0, "time", None
    with open(out / "log.jsonl", "a", buffering=1) as log:
        while tick < end:
            if player.spent >= cfg["usd"]:
                why = "budget"
                break
            try:
                r = player.step()
            except Exception as e:  # after all its retries, for example a prompt that the model's maker refuses: keep the game, it can be resumed
                why, error = "failed", f"{type(e).__name__}: {e}"[:500]
                break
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
            shot = shoot(g, out / "frames" / f"{turn:04d}.jpg")
            if r.stop == "refusal":
                why = "refusal"
                break
            if events and not cfg.get("play_on") and g.report()["rockets"]:  # that is all there is to do
                why = "launched"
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
                try:
                    text, usd, tokens = player.write_notes()
                except Exception as e:
                    why, error = "refusal" if type(e).__name__ == "Refused" else "failed", f"{type(e).__name__}: {e}"[:500]
                    break
                log.write(json.dumps({"turn": turn, "wrote_notes": text, "usd": usd, "tokens": tokens}) + "\n")
                if text:
                    player.restart(text, shot)
            player.keep(out / "chat.jsonl", turn)
    report = g.report()
    s = {"ended": why, **({"error": error} if error else {}), "turns": turn, "game_time": clock(tick), "usd": round(player.spent, 4), **score(report, cfg["minutes"]), "report": report}
    (out / "summary.json").write_text(json.dumps(s, indent=1))
    g.save(out / "save.json")
    return s


def lessons(out, player, cfg):
    """After a game, have the player write what it would want to know in the next one."""
    out = Path(out)
    s = json.loads((out / "summary.json").read_text())
    player.recall(out / "chat.jsonl", out / "frames")
    text, usd, tokens = player.write_notes(prompts.lessons(s["score"], s["report"]["score_by_minute"], inherits(out / "plan.json")))
    if not text:
        raise SystemExit("the model wrote nothing")
    (out / "lessons.md").write_text(text)
    (out / "lessons.json").write_text(json.dumps({"usd": usd, "tokens": tokens}))
    return text


def inherits(plan):
    """Does this plan hand the player a factory? One for an empty map only says whether anything attacks, or what changes."""
    p = json.loads(Path(plan).read_text()) if plan and Path(plan).exists() else {}
    return bool(p.get("setup") or p.get("from"))


def told(out, cfg):
    """What the player of this folder's game is told at the start."""
    before, handover = ((Path(out) / f).read_text() if (Path(out) / f).exists() else None for f in ("before.md", "handover.md"))
    return prompts.system(cfg["minutes"], cfg["speed"], inherits(Path(out) / "plan.json"), before, handover, cfg.get("play_on", False))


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
    a.add_argument("--resume", action="store_true")
    a.add_argument("--lessons", action="store_true")
    a.add_argument("--after", help="the folder of an earlier game with lessons, which the player is given")
    a.add_argument("--seed", type=int, default=1)
    a.add_argument("--rules", help="a rules file; the normal game without it")
    a.add_argument("--plan", help="a plan file: what already stands in the world, and what changes during the game")
    a.add_argument("--handover", help="a file of notes that the factory's builder left, which the player is given")
    a.add_argument("--minutes", type=int, default=60)
    a.add_argument("--play-on", action="store_true", help="go on after the first launch until the time is up: every further rocket counts")
    a.add_argument("--speed", type=float, default=0, help="how fast the game runs while the model thinks: 0 stops it, 1 is real time")
    a.add_argument("--effort", default="medium")
    a.add_argument("--usd", type=float, default=0, help="stop once this much is spent")
    a = a.parse_args()
    if a.replay:
        same = replay(a.out)
        print("The replay matches the recorded game." if same else "The replay differs from the recorded game.")
        sys.exit(not same)
    if a.lessons:
        cfg = json.loads((Path(a.out) / "config.json").read_text())
        print(lessons(a.out, make(cfg["model"], told(a.out, cfg), effort=cfg["effort"]), cfg))
        return
    if a.resume:
        cfg = json.loads((Path(a.out) / "config.json").read_text())
        cfg["usd"] = a.usd or cfg["usd"]
        s = resume(a.out, make(cfg["model"], told(a.out, cfg), effort=cfg["effort"]), cfg)
        print(json.dumps({k: v for k, v in s.items() if k != "report"}))
        return
    if bool(a.model) == bool(a.script):
        sys.exit("give either --model or --script")
    if a.model and a.usd <= 0:
        sys.exit("a model costs money: set a limit with --usd")
    cfg = {"model": a.model or "script", "effort": a.effort, "seed": a.seed, "rules": Path(a.rules).stem if a.rules else "base", "plan": Path(a.plan).stem if a.plan else None, "minutes": a.minutes,
           "speed": a.speed, "usd": a.usd or 1e9, "play_on": a.play_on, "prompt": prompts.VERSION, "after": a.after and Path(a.after).name, "handover": a.handover and Path(a.handover).stem}
    before = (Path(a.after) / "lessons.md").read_text() if a.after else None
    handover = Path(a.handover).read_text() if a.handover else None
    if a.model:
        player = make(a.model, prompts.system(a.minutes, a.speed, inherits(a.plan), before, handover, a.play_on), effort=a.effort)
    else:
        player = Script(json.loads(Path(a.script).read_text()), a.think)
    s = play(a.out, player, cfg, a.rules, a.plan, before, handover)
    print(json.dumps({k: v for k, v in s.items() if k != "report"}))


if __name__ == "__main__":
    main()
