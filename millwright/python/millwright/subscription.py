"""Test games on a Claude or ChatGPT subscription: --model cc:claude-opus-5-6 or codex:gpt-6.1-sol. Never for rated games.

The calls go through the Claude Code and Codex programs, by way of the clocktower package (PYTHONPATH). Neither program
can be given this game's tool, so the player writes the same list of actions as JSON text in its reply instead.
"""
import asyncio
import base64
import json
import tempfile
from pathlib import Path

from clocktower import llm, llm_claude_code, llm_codex
from clocktower.llm_claude_code import ClaudeCodeConversation

from .actions import ACTIONS
from .players import Player, Reply
from .prompts import NOTES

SCHEMA = {"type": "object", "properties": {"text": {"type": "string"}, "actions": {"type": "string"}}, "required": ["text", "actions"], "additionalProperties": False}
# What the usual instructions say about the act tool and about plain text, in the terms of this route, so that nothing contradicts.
SAME = {
    "Use the act tool to play. Give it one or more actions; they are done in order, and then you are shown the screen again.":
        "Answer every message with a JSON object of two strings. \"actions\" is what you do: a JSON list of one or more actions, such as "
        "[{\"action\": \"click\", \"x\": 640, \"y\": 360}, {\"action\": \"wait\", \"seconds\": 1}]. They are done in order, and then you are shown "
        "the screen again. \"text\" is for anything you want to write down, and may be empty.",
    "so say plainly, as you go, what you will need later": "so write in \"text\", as you go, what you will need later",
    "Write text only.": "Write them in \"text\", in ordinary readable sentences, and leave \"actions\" as \"[]\".",
    "Use the act tool to go on playing.": "Go on playing.",
}
HOW = f"\n\nThese are the actions:\n\n{ACTIONS}"
REFUSED = "flagged as potentially violating"


class Refused(Exception):
    """The model's maker turned the prompt down. That is an answer, not a fault of the line, so it is not sent again."""


def here(text):
    for usual, said in SAME.items():
        text = text.replace(usual, said)
    return text


class JoinedRun(llm_claude_code.Run):
    """Opus sometimes splits one reply into several answers. They belong to one message, so they count as one: all their actions, in order."""
    message_id = None

    def feed(self, raw):
        try:
            e = json.loads(raw)
        except ValueError:
            e = None
        if isinstance(e, dict) and e.get("type") == "assistant":
            i = (e.get("message") or {}).get("id")
            if i and i == self.message_id:
                self.anchor = None  # the reply goes on; its last answer's result becomes the place to continue from
            self.message_id = i
        return super().feed(raw)

    def action(self):
        last = super().action()
        said = [b["input"] for b in self.blocks if b.get("type") == "tool_use" and b.get("name") == "StructuredOutput"]
        if last is None or len(said) < 2:
            return last
        try:
            return {**last, "actions": json.dumps([a for x in said for a in json.loads(x["actions"])])}
        except (KeyError, TypeError, ValueError):
            return last


llm_claude_code.Run = JoinedRun  # in this process only


class ClaudeSeat(ClaudeCodeConversation):
    def args(self, *a):
        return [*super().args(*a), "--input-format", "stream-json"]

    async def call(self, args, prompt):
        content = [{"type": "text", "text": prompt}]
        if self.jpg:
            content.append({"type": "image", "source": {"type": "base64", "media_type": "image/jpeg", "data": base64.b64encode(self.jpg).decode()}})
        return await super().call(args, json.dumps({"type": "user", "message": {"role": "user", "content": content}}) + "\n")


class CodexSeat(llm_codex.CodexConversation):
    async def call(self, args, prompt):
        r = await super().call(args, prompt)
        if not r.ok() and REFUSED in r.message():
            raise Refused(r.message())
        return r

    def args(self, thread=None):
        args = super().args(thread)
        if not self.jpg:
            return args
        f = Path(tempfile.gettempdir()) / f"millwright-{id(self)}.jpg"
        f.write_bytes(self.jpg)
        return [*args[:-1], f"--image={f}", "-"]

    def outside_text(self, path, start, prompt):
        """As the original, but the picture and the marks Codex puts around it are expected."""
        with path.open("rb") as f:
            f.seek(start)
            lines = [json.loads(x) for x in f.read().splitlines()]
        for e in lines:
            item = e.get("payload") or {}
            if e.get("type") == "response_item" and item.get("type") == "message" and item.get("role") != "assistant":
                for part in item.get("content") or []:
                    text = (part.get("text") or "").strip()
                    if text and text not in (self.system.strip(), prompt.strip()) and not (text[0] == "<" and text.lstrip("</").startswith("image")):
                        return f"{item.get('role')} message of {len(text)} characters"
        return ""


class Subscription(Player):
    def __init__(self, model, system, **k):
        super().__init__(model.partition(":")[2], here(system) + HOW, **k)
        self.name, self.calls, self.ledger = model, [], llm.Ledger(Path(tempfile.mkdtemp()) / "ledger.jsonl")
        self.fresh()

    def fresh(self):
        kind = ClaudeSeat if self.name.startswith("cc:") else CodexSeat
        self.seat = kind(self.system, SCHEMA, model=self.name, label="player", ledger=self.ledger, semaphore=llm.NO_LIMIT,
                         effort=self.effort, max_tokens=32000, on_call=self.calls.append)

    def show(self, text, jpg):
        self.text, self.jpg = here(text), jpg

    def results(self, calls, notes, jpg):
        self.show("\n".join(notes), jpg)

    def restart(self, notes, jpg):
        self.fresh()
        super().restart(notes, jpg)

    def keep(self, path, turn):  # the programs keep the conversation themselves, so such a game cannot be resumed
        pass

    def _say(self, text, jpg):
        self.seat.jpg, n = jpg, len(self.calls)
        r = asyncio.run(self.seat.send(text))
        usd, tokens = 0.0, {}
        for c in self.calls[n:]:
            u = c["usage"]
            tokens = {"input": u.get("input_tokens", 0), "output": u.get("output_tokens", 0),
                      "cache_write": u.get("cache_creation_input_tokens", 0), "cache_read": u.get("cache_read_input_tokens", 0)}
            usd += self._charge(tokens)
        return r, self.calls[-1]["latency"], usd, tokens

    def step(self):
        try:
            r, seconds, usd, tokens = self._say(self.text, self.jpg)
        except Refused as e:
            return Reply([], str(e), stop="refusal")
        self.screens += 1
        try:
            actions = json.loads(r.action["actions"])
        except (KeyError, ValueError):
            actions = None
        return Reply([("act", actions)] if r.action else [], (r.action or {}).get("text", ""), r.thinking, "act" if r.action else "silent", seconds, usd, tokens)

    def write_notes(self, ask=NOTES):
        r, _, usd, tokens = self._say(here(ask), None)
        return r.action.get("text", "").strip(), usd, tokens
