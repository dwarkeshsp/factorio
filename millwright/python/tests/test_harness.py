"""The harness, checked without any paid call. Needs `cargo build --release` first."""
import json
import sys
from pathlib import Path
from types import SimpleNamespace as NS

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from millwright import prompts, run  # noqa: E402
from millwright.actions import compile_until_error  # noqa: E402
from millwright.players import Claude, Gemini, OpenAI, Script, cost  # noqa: E402

BASE = {"model": "script", "effort": "", "seed": 1, "rules": "base", "minutes": 2, "speed": 0, "usd": 1e9, "prompt": "1"}
WALK = [{"action": "hold", "keys": ["d"], "seconds": 5}]


def log(out):
    return [json.loads(x) for x in open(out / "log.jsonl")]


def test_paused_game_costs_only_the_actions(tmp_path):
    s = run.play(tmp_path / "g", Script([WALK] * 3, seconds=40), BASE)
    assert s["game_time"] == "0:15" and s["ended"] == "stopped acting"
    assert not s["whole"]
    assert run.replay(tmp_path / "g")


def test_thinking_is_charged_at_the_chosen_speed(tmp_path):
    run.play(tmp_path / "g", Script([WALK] * 2, seconds=8), {**BASE, "speed": 0.25})
    assert [r["tick_after"] for r in log(tmp_path / "g")[:2]] == [420, 840]  # 2 s of thought charged, then 5 s of walking
    assert run.replay(tmp_path / "g")


def test_game_ends_with_a_launch(tmp_path, monkeypatch):
    report = run.Game.report
    monkeypatch.setattr(run.Game, "report", lambda g: {**(r := report(g)), "rockets": int(r["tick"] >= 600)})
    s = run.play(tmp_path / "g", Script([WALK] * 9), BASE)
    assert s["ended"] == "launched" and s["game_time"] == "0:10" and s["whole"]
    s = run.play(tmp_path / "on", Script([WALK] * 30), {**BASE, "play_on": True})
    assert s["ended"] == "time" and s["report"]["tick"] == 7200


def test_game_ends_on_time_and_is_scored(tmp_path):
    s = run.play(tmp_path / "g", Script([[{"action": "wait", "seconds": 50}]] * 9), BASE)
    assert s["ended"] == "time" and s["report"]["tick"] == 7200 and s["score"] == 0


def test_a_game_whose_model_fails_is_kept(tmp_path):
    class Fails(Script):
        def step(self):
            if self.k == 2:
                raise RuntimeError("your prompt was flagged")
            self.k += 1
            return super().step()
    Fails.k = 0
    s = run.play(tmp_path / "g", Fails([WALK] * 9), BASE)
    assert s["ended"] == "failed" and "flagged" in s["error"] and s["game_time"] == "0:10" and not s["whole"]
    assert (tmp_path / "g" / "save.json").exists() and run.replay(tmp_path / "g")


def test_a_planned_world_replays(tmp_path):
    plan = tmp_path / "plan.json"
    plan.write_text(json.dumps({"shifts": [{"name": "x", "when": {"tick": 60}, "change": {"do": "rules", "patch": {"recipes": {"copper-cable": {"products": {"copper-cable": 3}}}}}}]}))
    s = run.play(tmp_path / "g", Script([WALK] * 2), BASE, plan=plan)
    assert s["report"]["shifts"][0]["done"] == 60 and run.replay(tmp_path / "g")


def test_an_early_stop_is_marked():
    r = {"machine_value_by_minute": [5, 10, 30, 60], "score": 2.0, "rockets": 0}
    assert run.score(r, 4)["whole"] and run.score(r, 4)["value_per_minute"] == 18.33
    assert not run.score(r, 5)["whole"] and run.score({**r, "rockets": 1}, 5)["whole"]


def test_bad_action_stops_the_batch_and_says_why():
    e, wrong = compile_until_error([WALK[0], {"action": "click", "x": 5000, "y": 3}, WALK[0]])
    assert len(e) == 3 and "action 2" in wrong and "off the" in wrong
    assert "needs" in compile_until_error([{"action": "press"}])[1]
    assert compile_until_error(None)[1]


def test_prices():
    c = {"input": 1_000_000, "output": 0, "cache_write": 0, "cache_read": 0}
    assert cost("claude-opus-5-6", c) == 4 and cost("claude-haiku-5-5", c) == 0.5


class Block(NS):
    def to_dict(self):
        return dict(self.__dict__)


class FakeClaude:
    """Acts once, says something without acting, then acts for the rest of the game."""

    def __init__(self):
        self.sent, self.messages = [], self

    def stream(self, **k):
        self.sent.append(json.loads(json.dumps(k)))
        n = len(self.sent)
        note = k.get("tool_choice") == {"type": "none"}
        content = [Block(type="text", text="note to self" if note else "hm")]
        if not note and n != 2:
            content.append(Block(type="tool_use", id=f"t{n}", name="act", input={"actions": WALK}))
        r = NS(content=content, stop_reason="end_turn" if note or n == 2 else "tool_use",
               usage=NS(input_tokens=10, output_tokens=100, cache_creation_input_tokens=5, cache_read_input_tokens=60_000 * (n == 4)))
        return Stream(r)


class Stream:
    def __init__(self, r): self.r = r
    def __enter__(self): return self
    def __exit__(self, *a): return False
    def get_final_message(self): return self.r


def test_claude_conversation(tmp_path):
    fake = FakeClaude()
    p = Claude("claude-opus-5-6", prompts.system(1, 0), client=fake, notes_at=50_000)
    s = run.play(tmp_path / "g", p, {**BASE, "minutes": 1})
    assert s["ended"] == "time" and s["usd"] > 0 and run.replay(tmp_path / "g")
    # Every tool call is answered by the next message, and history only grows until notes replace it.
    for a, b in zip(fake.sent, fake.sent[1:]):
        if len(b["messages"]) > len(a["messages"]):
            assert b["messages"][: len(a["messages"])] == a["messages"]
        use = [c["id"] for m in b["messages"] if m["role"] == "assistant" for c in m["content"] if c["type"] == "tool_use"]
        got = [c["tool_use_id"] for m in b["messages"] if m["role"] == "user" and isinstance(m["content"], list) for c in m["content"] if c["type"] == "tool_result"]
        assert use == got
    after = next(k for k in fake.sent[5:])
    assert len(after["messages"]) == 1 and "note to self" in after["messages"][0]["content"][0]["text"]


def test_openai_conversation(tmp_path):
    sent = []

    def post(body):
        sent.append(json.loads(json.dumps(body)))
        call = {"type": "function_call", "call_id": f"c{len(sent)}", "name": "act", "arguments": json.dumps({"actions": WALK}) if len(sent) != 2 else "{bad"}
        return {"status": "completed", "output": [{"type": "reasoning", "summary": [{"type": "summary_text", "text": "why"}], "encrypted_content": "x"}, call],
                "usage": {"input_tokens": 1000, "output_tokens": 50, "input_tokens_details": {"cached_tokens": 900}}}

    p = OpenAI("gpt-6.1-sol", prompts.system(1, 1), post=post)
    s = run.play(tmp_path / "g", p, {**BASE, "minutes": 1})
    assert s["ended"] == "time"
    assert "must be a list" in log(tmp_path / "g")[1]["notes"][0]
    outs = [i for i in sent[-1]["input"] if i.get("type") == "function_call_output"]
    assert len(outs) == len(sent) - 1 and outs[-1]["output"][-1]["type"] == "input_image"


def test_gemini_conversation(tmp_path):
    sent = []

    def post(body):
        sent.append(json.loads(json.dumps(body)))
        call = {"functionCall": {"name": "act", "args": {"actions": WALK}, "id": f"c{len(sent)}"}, "thoughtSignature": "s"}
        return {"finish": "STOP", "parts": [{"text": "why", "thought": True}, {"text": "ok"}] + ([call] if len(sent) != 2 else []),
                "usage": {"promptTokenCount": 1000, "candidatesTokenCount": 40, "thoughtsTokenCount": 10, "cachedContentTokenCount": 900}}

    s = run.play(tmp_path / "g", Gemini("gemini-4-neon", prompts.system(1, 0), post=post), {**BASE, "minutes": 1})
    assert s["ended"] == "time" and s["usd"] == round(cost("gemini-4-neon", {"input": 100, "output": 50, "cache_write": 0, "cache_read": 900}) * len(sent), 4)
    assert log(tmp_path / "g")[0]["thinking"] == "why" and log(tmp_path / "g")[1]["stop"] == "silent"
    assert sent[1]["contents"][1]["parts"][-1]["thoughtSignature"] == "s"
    assert sent[1]["contents"][2]["parts"][0]["functionResponse"]["id"] == "c1" and "inlineData" in sent[1]["contents"][2]["parts"][1]
    assert '"@0001"' in (tmp_path / "g/chat.jsonl").read_text()


def test_a_browser_recording_becomes_a_run_folder(tmp_path):
    from millwright.game import Game
    from millwright.recording import batches, unpack
    events = [{"t": "wait", "ticks": 700}, {"t": "key_down", "key": "d"}, {"t": "wait", "ticks": 2000}, {"t": "key_up", "key": "d"}, {"t": "wait", "ticks": 900}]
    assert sum(e.get("ticks", 0) for b in batches(events, 600) for e in b) == 3600
    with Game(2) as g:
        g.events(events)
        report = g.report()
    f = tmp_path / "r.json"
    f.write_text(json.dumps({"player": "me", "seed": 2, "minutes": 1, "rules_name": "base", "rules": None, "plan_name": None, "plan": None,
                             "started": "", "user_agent": "", "events": events, "report": report}))
    s = unpack(f, tmp_path / "g")
    assert s["ended"] == "time" and s["score"] == 0 and len(list((tmp_path / "g/frames").iterdir())) == 7 and run.replay(tmp_path / "g")


def test_a_cut_off_game_goes_on_with_the_same_conversation(tmp_path):
    import pytest
    cfg = {**BASE, "minutes": 1, "model": "claude-opus-5-6"}

    class Dies(FakeClaude):
        def stream(self, **k):
            if len(self.sent) == 5:
                raise RuntimeError("cut off")
            return super().stream(**k)

    whole = FakeClaude()
    run.play(tmp_path / "a", Claude("claude-opus-5-6", "s", client=whole), cfg)
    first = Dies()
    with pytest.raises(RuntimeError):
        run.play(tmp_path / "b", Claude("claude-opus-5-6", "s", client=first), cfg)
    second = FakeClaude()
    second.sent = list(first.sent)
    s = run.resume(tmp_path / "b", Claude("claude-opus-5-6", "s", client=second), cfg)
    assert s["ended"] == "time" and [k["messages"] for k in second.sent] == [k["messages"] for k in whole.sent]
    assert run.replay(tmp_path / "b")


def test_lessons_reach_the_next_game(tmp_path):
    cfg = {**BASE, "minutes": 1, "model": "claude-opus-5-6", "plan": None}
    fake = FakeClaude()
    run.play(tmp_path / "a", Claude("claude-opus-5-6", "s", client=fake), cfg)
    ask = FakeClaude()
    assert run.lessons(tmp_path / "a", Claude("claude-opus-5-6", "s", client=ask), cfg) == "note to self"
    assert "You scored 0 points" in ask.sent[0]["messages"][-1]["content"] and ask.sent[0]["messages"][:-1] == fake.sent[-1]["messages"] + ask.sent[0]["messages"][-3:-1]
    run.play(tmp_path / "b", Script([]), cfg, before=(tmp_path / "a" / "lessons.md").read_text())
    assert "note to self" in run.told(tmp_path / "b", cfg) and "played this game before" not in run.told(tmp_path / "a", cfg)


def test_only_a_plan_with_a_factory_speaks_of_one():
    plans = Path(__file__).parents[2] / "data" / "plans"
    assert [run.inherits(plans / f"{x}.json") for x in ("empty-calm", "empty", "blue-1", "hand-321")] == [False, False, True, True]
    assert not run.inherits(None)


def test_a_game_taken_over_forgets_the_last_players_deaths():
    with run.Game(seed=7, plan=Path(__file__).parents[2] / "data" / "plans" / "hand-636.json") as g:
        c = g.report()["combat"]
    assert c["deaths"] == 0 and not c["kills"] and c["evolution"] > 0.3


def test_what_the_last_player_dropped_is_still_there_without_enemies(tmp_path):
    seen = []
    for x in ("hand-636", "hand-636-calm"):
        with run.Game(seed=7, plan=Path(__file__).parents[2] / "data" / "plans" / f"{x}.json") as g:
            g.events([{"t": "wait", "ticks": 60}])
            g.save(tmp_path / x)
        seen.append(json.loads((tmp_path / x).read_text()))
    bodies = [s["state"]["combat"]["corpses"] for s in seen]
    assert bodies[0] == bodies[1] and len(bodies[0]) == 11


def test_the_supplies_in_the_notes_are_in_chests(tmp_path):
    with run.Game(seed=7, plan=Path(__file__).parents[2] / "data" / "plans" / "hand-636.json") as g:
        g.save(tmp_path / "s")
    s = json.loads((tmp_path / "s").read_text())
    rules = json.loads(s["rules"])
    chest = [e["id"] for e in rules["entities"]].index("steel-chest")
    found = {(e["x"] - 512, e["y"] - 512): json.dumps(e) for e in s["state"]["world"]["ents"] if e and e["p"] == chest}
    n = {i["id"]: k for k, i in enumerate(rules["items"])}
    assert s["state"]["player"]["down"] is None
    assert set(found) == {(-50, 46), (-50, 47), (-94, 159)}
    assert f'"item": {n["concrete"]}' in found[-50, 46] and f'"item": {n["processing-unit"]}' in found[-50, 46] and f'"item": {n["radar"]}' in found[-94, 159]
