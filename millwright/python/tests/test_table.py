import json

from millwright import table


def game(path, model, score, usd, ended="time", rocket=None):
    path.mkdir()
    firsts = {"made:iron-plate": 1000} | ({"rocket": rocket} if rocket else {})
    (path / "config.json").write_text(json.dumps({"plan": "blue-1", "rules": "base", "minutes": 3, "model": model}))
    (path / "summary.json").write_text(json.dumps({"ended": ended, "score": score, "usd": usd, "report": {"tick": 10800, "minutes": 3.0, "firsts": firsts}}))
    (path / "diagnosis.json").write_text(json.dumps({"points_by_minute": [0, 40, score], "alone": [5, 10, 15], "time_seconds": {"waiting": 1, "doing": 1, "walking": 2}, "turn_minute_usd": [[1, 1.2, 1], [2, 2.5, 4], [3, 3, usd]]}))
    return path


def test_the_best_average_comes_first(tmp_path):
    rows = [table.read(game(tmp_path / str(k), *x)) for k, x in enumerate([("a", 100, 9), ("b", 300, 9), ("b", 50, 9)])]
    (world, models), = table.ranking(rows).items()
    assert [m for m, _ in models] == ["b", "a"] and world[0] == "blue-1"
    text = table.show(rows)
    assert "| b | 2 | 175 (50 to 300) | 160 |" in text and "| a | 1 | 100 | 85 |" in text


def test_launch_minute_and_an_empty_purse_are_told(tmp_path):
    a = table.read(game(tmp_path / "a", "a", 100, 9, "budget", rocket=7200))
    b = table.read(game(tmp_path / "b", "b", 100, 9, rocket=1000 + 9 * 3600))  # an old build that counted from the save's start
    assert a["launch"] == 2 and b["launch"] == 9 and "budget ran out at minute 3" in table.show([a])


def test_score_at_a_price_never_looks_ahead(tmp_path):
    a = table.read(game(tmp_path / "a", "a", 100, 9))
    assert [table.at_usd(a, u) for u in (0.5, 1, 4, 9)] == [0, 0, 40, 100]


def test_an_unfinished_game_is_left_out(tmp_path):
    assert table.read(tmp_path) is None
