"""The subscription route without a model: what the player is told, and what happens when the prompt is turned down."""
from types import SimpleNamespace

import pytest

pytest.importorskip("clocktower.llm_codex")

from millwright import prompts, run, subscription  # noqa: E402


def test_the_instructions_do_not_contradict_each_other():
    for text in (prompts.system(60, 0), prompts.NOTES, prompts.lessons(1, [1] * 6, False)):
        for word in ("act tool", "text only"):
            assert word not in subscription.here(text)
    everything = prompts.system(60, 0) + prompts.NOTES + "Use the act tool to go on playing."
    assert all(usual in everything for usual in subscription.SAME)


@pytest.mark.parametrize("at_notes", [False, True])
def test_a_refused_prompt_is_not_sent_again_and_the_game_is_kept(tmp_path, monkeypatch, at_notes):
    sent = []

    async def call(self, args, prompt):
        sent.append(prompt)
        return SimpleNamespace(ok=lambda: False, message=lambda: "Invalid prompt: your prompt was flagged as potentially violating our usage policy.")

    def bare(self, system, schema, **k):  # without the program itself
        subscription.llm_codex._Base.__init__(self, system, schema, **k)
        self.cli_model, self.version = "gpt-6.1-sol", "none"
    monkeypatch.setattr(subscription.llm_codex.CodexConversation, "__init__", bare)
    monkeypatch.setattr(subscription.llm_codex.CodexConversation, "call", call)
    p = subscription.Subscription("codex:gpt-6.1-sol", "s")
    if at_notes:
        monkeypatch.setattr(p, "step", lambda: subscription.Reply([("act", [{"action": "wait", "seconds": 1}])]))
        monkeypatch.setattr(p, "full", lambda: True)
    monkeypatch.setattr(p.seat, "args", lambda thread=None: [])
    s = run.play(tmp_path / "g", p, {"seed": 1, "minutes": 1, "usd": 5, "speed": 0})
    assert s["ended"] == "refusal" and len(sent) == 1 and (tmp_path / "g" / "save.json").exists()
