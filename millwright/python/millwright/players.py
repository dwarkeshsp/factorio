"""Models as players. Each keeps one conversation, reports what it cost and how long it thought.

Every model gets the same single tool and the same way of dropping old history: it writes notes, and the
conversation starts again from those notes and the current screen.
"""
import base64
import json
import os
import random
import re
import time
import urllib.error
import urllib.request
from dataclasses import dataclass, field

from .actions import tool_schema
from .prompts import NOTES

# USD per million tokens: input, output, cache write, cache read.
# Claude: platform.claude.com price list as of 10 Dec 2026. OpenAI: model pages, checked 5 Nov to 11 Dec 2026.
PRICES = {
    "claude-fable-5-2": (8, 40, 10, 0.20),
    "claude-opus-5-6": (4, 20, 5, 0.20),
    "claude-sonnet-5-6": (2, 10, 2.5, 0.10),
    "claude-haiku-5-5": (0.10, 0.50, 0.125, 0.01),
    "gpt-6.3-astra": (8, 40, 10, 0.40),
    "gpt-6.1-sol": (2, 10, 2.5, 0.10),
    "gemini-4-neon": (3, 15, 3, 0.30),  # caches by itself and charges nothing for writing
}
# Above this many prompt tokens the whole request costs more: (threshold, input factor, output factor).
LONG = {"claude-haiku-5-5": (100_000, 5, 5), "gpt-6.3-astra": (272_000, 2, 1.5), "gpt-6.1-sol": (272_000, 2, 1.5)}
PICTURE = re.compile(r'(data:image/jpeg;base64,|"data": ")/9j/[A-Za-z0-9+/=]+')  # a JPEG in any lab's format
ABOUT = "Do things with the mouse and keyboard, then see the screen again. Of several uses in one reply, only the last shows the screen."


def cost(model, c):
    i, o, w, r = PRICES[model]
    limit, fi, fo = LONG.get(model, (float("inf"), 1, 1))
    if c["input"] + c["cache_write"] + c["cache_read"] <= limit:
        fi = fo = 1
    return (fi * (c["input"] * i + c["cache_write"] * w + c["cache_read"] * r) + fo * c["output"] * o) / 1e6


@dataclass
class Reply:
    calls: list  # (id, actions) for each use of the tool
    text: str = ""
    thinking: str = ""
    stop: str = "act"  # act, silent (no action), refusal or cut_off
    seconds: float = 0.0  # how long the answered request took, without failed attempts
    usd: float = 0.0
    tokens: dict = field(default_factory=dict)


class Player:
    def __init__(self, model, system, effort="medium", notes_at=150_000, notes_at_screens=100):
        if model not in PRICES:
            raise KeyError(f"no price known for {model}; add it to PRICES")
        self.model, self.system, self.effort, self.notes_at = model, system, effort, notes_at
        self.notes_at_screens, self.screens = notes_at_screens, 0  # whole requests have a size limit, 128 MB at Anthropic
        self.history, self.context, self.spent = [], 0, 0.0
        self.kept = 0  # how much of the history is already on file

    def keep(self, path, turn):
        """Add what is new in the conversation to a file. Pictures are left out: each is the screen of the turn it stands in."""
        items = json.dumps(self.history[self.kept:])
        with open(path, "a") as f:
            f.write(json.dumps({"turn": turn, "fresh": self.kept == 0, "items": json.loads(PICTURE.sub(rf"\1@{turn:04d}", items))}) + "\n")
        self.kept = len(self.history)

    def recall(self, path, frames):
        """Take the conversation back up from such a file. Returns the last whole turn."""
        def picture(m):
            self.screens += 1
            return m[1] + base64.b64encode((frames / f"{m[2]}.jpg").read_bytes()).decode()
        lines = [json.loads(x) for x in open(path) if x.endswith("\n")]
        first = max(i for i, x in enumerate(lines) if x["fresh"])
        self.history = json.loads(re.sub(r"(data:image/jpeg;base64,|\"data\": \")@(\d+)", picture, json.dumps([i for x in lines[first:] for i in x["items"]])))
        self.kept = len(self.history)
        self.screens = max(0, self.screens - 1)  # the first picture came before any step
        return lines[-1]["turn"]

    def _charge(self, tokens):
        usd = cost(self.model, tokens)
        self.spent += usd
        self.context = sum(tokens.values())
        return usd

    def _timed(self, send):
        """Retry what may pass; time only the attempt that worked."""
        for n in range(8):
            t = time.monotonic()
            try:
                return send(), time.monotonic() - t
            except Exception as e:
                if n == 7 or not self._passing(e):
                    raise
            time.sleep(min(2**n, 60) + random.random())

    def full(self):
        return self.context > self.notes_at or self.screens >= self.notes_at_screens

    def restart(self, notes, jpg):
        self.history = []
        self.context = self.screens = self.kept = 0
        self.show(f"Your notes from earlier in this game:\n\n{notes}\n\nThe game goes on. This is the screen now.", jpg)


class Claude(Player):
    def __init__(self, *a, client=None, **k):
        super().__init__(*a, **k)
        if client is None:
            import anthropic
            headers = {"anthropic-workspace-id": os.environ["ANTHROPIC_WORKSPACE_ID"]} if os.environ.get("ANTHROPIC_WORKSPACE_ID") else {}
            client = anthropic.Anthropic(api_key=os.environ.get("ANTHROPIC_API_KEY") or os.environ.get("MY_ANTHROPIC_API_KEY"),
                                         default_headers=headers, max_retries=0, timeout=900)
        self.client = client
        self.tools = [{"name": "act", "description": ABOUT, "input_schema": tool_schema()}]

    @staticmethod
    def _passing(e):
        import anthropic
        return isinstance(e, anthropic.APIConnectionError) or getattr(e, "status_code", 0) in (408, 409, 429) or getattr(e, "status_code", 0) >= 500

    @staticmethod
    def _image(jpg):
        return {"type": "image", "source": {"type": "base64", "media_type": "image/jpeg", "data": base64.b64encode(jpg).decode()}}

    def show(self, text, jpg):
        self.history.append({"role": "user", "content": [{"type": "text", "text": text}, self._image(jpg)]})

    def results(self, calls, notes, jpg):
        content = [{"type": "tool_result", "tool_use_id": i, "content": [{"type": "text", "text": n}]} for (i, _), n in zip(calls, notes)]
        content[-1]["content"].append(self._image(jpg))
        self.history.append({"role": "user", "content": content})

    def _ask(self, messages, **more):
        # No fallback model: a game must be played by one model from start to end.
        def send():
            with self.client.messages.stream(
                model=self.model, max_tokens=32000, system=self.system, tools=self.tools, messages=messages,
                thinking={"type": "adaptive", "display": "summarized"}, output_config={"effort": self.effort},
                cache_control={"type": "ephemeral"}, **more) as s:
                return s.get_final_message()
        r, seconds = self._timed(send)
        u = r.usage
        tokens = {"input": u.input_tokens, "output": u.output_tokens, "cache_write": u.cache_creation_input_tokens or 0, "cache_read": u.cache_read_input_tokens or 0}
        return r, seconds, tokens, self._charge(tokens)

    def step(self):
        r, seconds, tokens, usd = self._ask(self.history)
        self.screens += 1
        self.history.append({"role": "assistant", "content": [b.to_dict() for b in r.content]})
        done = r.stop_reason in ("tool_use", "end_turn")
        calls = [(b.id, b.input.get("actions")) for b in r.content if b.type == "tool_use"]
        stop = "refusal" if r.stop_reason == "refusal" else "cut_off" if not done else "act" if calls else "silent"
        return Reply(calls, " ".join(b.text for b in r.content if b.type == "text"),
                     " ".join(b.thinking for b in r.content if b.type == "thinking"), stop, seconds, usd, tokens)

    def write_notes(self, ask=NOTES):
        r, _, tokens, usd = self._ask([*self.history, {"role": "user", "content": ask}], tool_choice={"type": "none"})
        return " ".join(b.text for b in r.content if b.type == "text").strip(), usd, tokens


class OpenAI(Player):
    URL = "https://api.openai.com/v1/responses"

    def __init__(self, *a, post=None, **k):
        super().__init__(*a, **k)
        self.post = post or self._post
        self.cache_key = f"millwright-{random.randrange(10**9)}"
        self.tools = [{"type": "function", "name": "act", "description": ABOUT, "parameters": tool_schema(), "strict": False}]

    @staticmethod
    def _passing(e):
        return e.code in (408, 409, 429) or e.code >= 500 if isinstance(e, urllib.error.HTTPError) else isinstance(e, OSError)

    def _post(self, body):
        req = urllib.request.Request(self.URL, data=json.dumps({**body, "stream": True}).encode(), headers={
            "Authorization": f"Bearer {os.environ['OPENAI_API_KEY']}", "Content-Type": "application/json"})
        with urllib.request.urlopen(req, timeout=900) as f:
            for raw in f:
                line = raw.decode(errors="replace").strip()
                if line.startswith("data: {"):
                    e = json.loads(line[6:])
                    if e["type"] in ("response.completed", "response.incomplete", "response.failed"):
                        return e["response"]
                    if e["type"] == "error":
                        raise ConnectionError(str(e)[:500])
        raise ConnectionError("the stream ended without an answer")

    @staticmethod
    def _image(jpg):
        return {"type": "input_image", "detail": "original", "image_url": "data:image/jpeg;base64," + base64.b64encode(jpg).decode()}

    def show(self, text, jpg):
        self.history.append({"role": "user", "content": [{"type": "input_text", "text": text}, self._image(jpg)]})

    def results(self, calls, notes, jpg):
        for n, ((i, _), note) in enumerate(zip(calls, notes), 1):
            out = [{"type": "input_text", "text": note}] + ([self._image(jpg)] if n == len(calls) else [])
            self.history.append({"type": "function_call_output", "call_id": i, "output": out})

    def _ask(self, items, **more):
        body = {"model": self.model, "store": False, "instructions": self.system, "input": items, "tools": self.tools, "max_output_tokens": 32000,
                "reasoning": {"effort": self.effort, "summary": "concise"}, "include": ["reasoning.encrypted_content"], "prompt_cache_key": self.cache_key, **more}
        r, seconds = self._timed(lambda: self.post(body))
        if r.get("status") == "failed":
            raise RuntimeError(f"OpenAI: {r.get('error')}")
        u = r.get("usage") or {}
        d = u.get("input_tokens_details") or {}
        read, write = d.get("cached_tokens") or 0, d.get("cache_write_tokens") or 0
        tokens = {"input": u.get("input_tokens", 0) - read - write, "output": u.get("output_tokens", 0), "cache_write": write, "cache_read": read}
        return r, seconds, tokens, self._charge(tokens)

    @staticmethod
    def _text(r):
        return " ".join(c.get("text", "") for i in r["output"] if i["type"] == "message" for c in i["content"] if c["type"] == "output_text").strip()

    def step(self):
        r, seconds, tokens, usd = self._ask(self.history)
        self.screens += 1
        self.history += r["output"]
        calls = []
        for i in r["output"]:
            if i["type"] == "function_call":
                try:
                    calls.append((i["call_id"], json.loads(i["arguments"]).get("actions")))
                except (json.JSONDecodeError, AttributeError):
                    calls.append((i["call_id"], None))
        refused = any(c["type"] == "refusal" for i in r["output"] if i["type"] == "message" for c in i["content"])
        stop = "refusal" if refused else "cut_off" if r["status"] != "completed" else "act" if calls else "silent"
        thinking = " ".join(s.get("text", "") for i in r["output"] if i["type"] == "reasoning" for s in i.get("summary") or [])
        return Reply(calls, self._text(r), thinking, stop, seconds, usd, tokens)

    def write_notes(self, ask=NOTES):
        r, _, tokens, usd = self._ask([*self.history, {"role": "user", "content": [{"type": "input_text", "text": ask}]}], tool_choice="none")
        return self._text(r), usd, tokens


class Gemini(Player):
    URL = "https://generativelanguage.googleapis.com/v1beta/models/{}:streamGenerateContent?alt=sse"
    REFUSALS = ("SAFETY", "PROHIBITED_CONTENT", "BLOCKLIST", "SPII", "RECITATION", "IMAGE_SAFETY")

    def __init__(self, *a, post=None, **k):
        super().__init__(*a, **k)
        self.post = post or self._post
        self.tools = [{"functionDeclarations": [{"name": "act", "description": ABOUT, "parametersJsonSchema": tool_schema()}]}]

    _passing = staticmethod(OpenAI._passing)

    def _post(self, body):
        """One streamed request. Pieces of text are joined; a thought signature closes the part it comes on, and goes back with it."""
        req = urllib.request.Request(self.URL.format(self.model), data=json.dumps(body).encode(), headers={
            "x-goog-api-key": os.environ.get("GEMINI_API_KEY") or os.environ["GOOGLE_API_KEY"], "Content-Type": "application/json"})
        parts, usage, finish = [], {}, None
        with urllib.request.urlopen(req, timeout=900) as f:
            for raw in f:
                line = raw.decode(errors="replace").strip()
                if not line.startswith("data: "):
                    continue
                c = json.loads(line[6:])
                if c.get("error"):
                    raise ConnectionError(str(c)[:500])
                usage = c.get("usageMetadata") or usage
                finish = (c.get("promptFeedback") or {}).get("blockReason") or finish
                for x in c.get("candidates") or []:
                    finish = x.get("finishReason") or finish
                    for p in (x.get("content") or {}).get("parts") or []:
                        last = parts[-1] if parts else {}
                        if set(p) <= {"text", "thought", "thoughtSignature"} and "text" in last and "thoughtSignature" not in last and bool(p.get("thought")) == bool(last.get("thought")):
                            last["text"] += p.get("text", "")
                            last.update({k: v for k, v in p.items() if k == "thoughtSignature"})
                        else:
                            parts.append(dict(p))
        if finish is None:
            raise ConnectionError("the stream ended without an answer")
        return {"parts": parts, "usage": usage, "finish": finish}

    @staticmethod
    def _image(jpg):
        return {"inlineData": {"mimeType": "image/jpeg", "data": base64.b64encode(jpg).decode()}}

    def show(self, text, jpg):
        self.history.append({"role": "user", "parts": [{"text": text}, self._image(jpg)]})

    def results(self, calls, notes, jpg):
        answers = [{"functionResponse": {"name": "act", "response": {"result": n}, **({"id": i} if i else {})}} for (i, _), n in zip(calls, notes)]
        self.history.append({"role": "user", "parts": [*answers, self._image(jpg)]})

    def _ask(self, items, **more):
        body = {"systemInstruction": {"parts": [{"text": self.system}]}, "contents": items, "tools": self.tools,
                "generationConfig": {"maxOutputTokens": 32000, "thinkingConfig": {"thinkingLevel": self.effort, "includeThoughts": True}}, **more}
        r, seconds = self._timed(lambda: self.post(body))
        u = r["usage"]
        read = u.get("cachedContentTokenCount", 0)
        tokens = {"input": u.get("promptTokenCount", 0) - read, "output": u.get("candidatesTokenCount", 0) + u.get("thoughtsTokenCount", 0), "cache_write": 0, "cache_read": read}
        return r, seconds, tokens, self._charge(tokens)

    @staticmethod
    def _text(r, thought=False):
        return " ".join(p["text"] for p in r["parts"] if "text" in p and bool(p.get("thought")) == thought).strip()

    def step(self):
        r, seconds, tokens, usd = self._ask(self.history)
        self.screens += 1
        self.history.append({"role": "model", "parts": r["parts"] or [{"text": "(nothing)"}]})
        calls = [(p["functionCall"].get("id"), (p["functionCall"].get("args") or {}).get("actions")) for p in r["parts"] if "functionCall" in p]
        stop = "refusal" if r["finish"] in self.REFUSALS else "cut_off" if r["finish"] == "MAX_TOKENS" else "act" if calls else "silent"
        return Reply(calls, self._text(r), self._text(r, True), stop, seconds, usd, tokens)

    def write_notes(self, ask=NOTES):
        r, _, tokens, usd = self._ask([*self.history, {"role": "user", "parts": [{"text": ask}]}], toolConfig={"functionCallingConfig": {"mode": "NONE"}})
        return self._text(r), usd, tokens


class Script:
    """Plays a fixed list of action batches, for free. `seconds` stands in for thinking time."""

    def __init__(self, batches, seconds=0.0):
        self.batches, self.seconds, self.spent, self.model = list(batches), seconds, 0.0, "script"

    def show(self, text, jpg): pass
    def results(self, calls, notes, jpg): pass
    def full(self): return False
    def keep(self, path, turn): pass

    def step(self):
        if not self.batches:
            return Reply([], stop="silent", seconds=self.seconds)
        return Reply([("script", self.batches.pop(0))], seconds=self.seconds)


def make(model, system, **k):
    if model.startswith(("cc:", "codex:")):
        from .subscription import Subscription  # needs the clocktower package, so only then
        return Subscription(model, system, **k)
    return (Claude if model.startswith("claude-") else Gemini if model.startswith("gemini-") else OpenAI)(model, system, **k)
