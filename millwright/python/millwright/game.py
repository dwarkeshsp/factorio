import gzip
import json
import subprocess
import tempfile
from pathlib import Path

from PIL import Image

BINARY = Path(__file__).resolve().parents[2] / "target" / "release" / "millwright"
SAVES = Path(__file__).resolve().parents[2] / "data" / "saves"


class Game:
    """One running game. It advances only when told to, so nothing happens while a model thinks.

    `rules` and `plan` are JSON files: the rules of the world, and what stands in it already and what will change on the way.
    A plan with a `from` takes over the saved game of that name in `data/saves`, rules and all.
    """

    def __init__(self, seed=1, rules=None, load=None, plan=None, binary=BINARY):
        self.p = subprocess.Popen([str(binary)], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        if load:
            self._send({"cmd": "load", "path": str(load)})
            return
        old = plan and json.loads(Path(plan).read_text()).get("from")
        with tempfile.NamedTemporaryFile(suffix=".json") as f:
            if old:
                f.write(gzip.decompress((SAVES / f"{old}.json.gz").read_bytes()))
                f.flush()
            self._send({"cmd": "new", "seed": seed, **({"rules": str(rules)} if rules else {}), **({"plan": str(plan)} if plan else {}), **({"save": f.name} if old else {})})

    def _send(self, cmd):
        self.p.stdin.write((json.dumps(cmd) + "\n").encode())
        self.p.stdin.flush()
        r = json.loads(self.p.stdout.readline())
        if "error" in r:
            raise RuntimeError(r["error"])
        return r

    def events(self, events):
        """Apply raw input events; returns the game's tick (60 a second)."""
        return self._send({"cmd": "events", "events": events})["tick"]

    def frame(self):
        r = self._send({"cmd": "frame"})
        n = r["width"] * r["height"] * 4
        return Image.frombytes("RGBA", (r["width"], r["height"]), self.p.stdout.read(n)).convert("RGB")

    def report(self):
        """Production, research and firsts, for the harness only."""
        return self._send({"cmd": "report"})

    def census(self):
        """The state of every machine, the player's place and the latest messages, for the harness only."""
        return self._send({"cmd": "census"})

    def save(self, path):
        self._send({"cmd": "save", "path": str(path)})

    def close(self):
        self.p.stdin.close()
        self.p.wait()

    def __enter__(self):
        return self

    def __exit__(self, *a):
        self.close()
