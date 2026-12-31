"""Play by hand from a shell, one batch of actions at a time: the game is saved between calls.

    python -m millwright.hand DIR new [SEED] [RULES]
    python -m millwright.hand DIR '[{"action": "hold", "keys": ["w"], "seconds": 1}]'

Each call writes DIR/frame.png and prints the game time.
"""
import json
import sys
from pathlib import Path

from .actions import compile_actions
from .game import Game


def main():
    d = Path(sys.argv[1])
    d.mkdir(parents=True, exist_ok=True)
    if sys.argv[2] == "new":
        g = Game(seed=int(sys.argv[3]) if len(sys.argv) > 3 else 1, rules=sys.argv[4] if len(sys.argv) > 4 else None)
        t = 0
    else:
        g = Game(load=d / "save.json")
        t = g.events(compile_actions(json.loads(sys.argv[2])))
        with open(d / "log.jsonl", "a") as f:
            f.write(sys.argv[2].replace("\n", " ") + "\n")
    g.frame().save(d / "frame.png")
    g.save(d / "save.json")
    print(f"{t // 3600}:{t // 60 % 60:02d}")
    g.close()


if __name__ == "__main__":
    main()
