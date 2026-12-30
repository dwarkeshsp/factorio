import json
import shutil
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from millwright import film, run  # noqa: E402
from millwright.players import Script  # noqa: E402

CFG = {"model": "script", "effort": "", "seed": 1, "rules": "base", "minutes": 1, "speed": 0, "usd": 1e9, "prompt": "1"}


@pytest.mark.skipif(not shutil.which("ffmpeg"), reason="needs ffmpeg")
def test_a_film_shows_every_turn(tmp_path):
    run.play(tmp_path / "g", Script([[{"action": "hold", "keys": ["d"], "seconds": 3}], [{"action": "wait", "seconds": 50}]]), CFG)
    r = film.film(tmp_path / "g", fps=4)
    turns = [json.loads(x) for x in open(tmp_path / "g" / "log.jsonl")]
    assert [t["tick"] for t in r["turns"]] == [x["tick"] for x in turns]
    assert r["end"] == turns[-1]["tick_after"] and (tmp_path / "g" / "film.mp4").stat().st_size > 1000


def test_stopped_finds_the_minutes_without_a_point():
    from millwright.diagnose import stopped

    assert stopped([0, 1, 1, 1, 2, 2]) == [[1, 1], [3, 2], [6, 1]]
    assert stopped([1, 2, 3]) == []


def test_a_shift_is_followed_until_the_next_one():
    from millwright.diagnose import shift_recoveries

    made = [{"science-pack": n} for n in [10] * 10 + [2] * 5 + [10] * 5 + [0] * 10]
    r = shift_recoveries(made, {"machine_made": {"science-pack": 1}, "shifts": [{"name": "b", "done": 20 * 3600}, {"name": "a", "done": 10 * 3600}, {"name": "c", "done": None}]})
    assert [(x["name"], x["before"], x["worst"], x["minutes_to_recover"]) for x in r] == [("a", 10, 2, 5), ("b", 10, 0, None)]
