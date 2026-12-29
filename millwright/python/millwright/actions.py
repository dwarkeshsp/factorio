"""The actions a player can take, and how each becomes timed key and mouse events.

Every action costs the game time a brisk person would need for it. 60 ticks are one second.
"""

MOVE = 6  # ticks to bring the pointer to a new spot
PRESS = 3  # ticks a click or key press is held
GAP = 2  # ticks after releasing

ACTIONS = """move {x, y}
click {x, y, button?: left|right, modifiers?: [shift, ctrl], count?}
drag {path: [[x, y], ...], button?, modifiers?, seconds?}      press at the first point, pass through the rest, release
hold {keys?: [w, a, s, d, ...], button?: left|right, x?, y?, seconds}   hold keys and/or a mouse button together
press {key, modifiers?}
scroll {direction: up|down, amount?, x?, y?}
wait {seconds}"""


def ticks(seconds):
    return max(0, min(round(float(seconds) * 60), 60 * 60))


def _with(mods, inner):
    mods = [m.lower() for m in mods or []]
    return [{"t": "key_down", "key": m} for m in mods] + inner + [{"t": "key_up", "key": m} for m in mods]


def compile_action(a):
    kind = a["action"]
    move = [{"t": "move", "x": int(a["x"]), "y": int(a["y"]), "ticks": MOVE}] if "x" in a and "y" in a else []
    wait = lambda n: {"t": "wait", "ticks": n}
    b = a.get("button", "left")
    if kind == "move":
        return move
    if kind == "click":
        one = [{"t": "down", "button": b}, wait(PRESS), {"t": "up", "button": b}, wait(GAP)]
        return move + _with(a.get("modifiers"), one * max(1, min(int(a.get("count", 1)), 50)))
    if kind == "drag":
        pts = a["path"]
        n = max(MOVE, ticks(a.get("seconds", 0.25 * (len(pts) - 1))) // max(1, len(pts) - 1))
        legs = [{"t": "move", "x": int(x), "y": int(y), "ticks": n} for x, y in pts[1:]]
        start = {"t": "move", "x": int(pts[0][0]), "y": int(pts[0][1]), "ticks": MOVE}
        return [start] + _with(a.get("modifiers"), [{"t": "down", "button": b}, wait(1), *legs, wait(1), {"t": "up", "button": b}])
    if kind == "hold":
        keys = [k.lower() for k in a.get("keys", [])]
        mouse = "button" in a
        down = [{"t": "key_down", "key": k} for k in keys] + ([{"t": "down", "button": b}] if mouse else [])
        up = [{"t": "key_up", "key": k} for k in keys] + ([{"t": "up", "button": b}] if mouse else [])
        return move + down + [wait(ticks(a["seconds"]))] + up
    if kind == "press":
        k = a["key"].lower()
        k = {"esc": "escape", "control": "ctrl"}.get(k, k)
        return _with(a.get("modifiers"), [{"t": "key_down", "key": k}, wait(PRESS), {"t": "key_up", "key": k}, wait(GAP)])
    if kind == "scroll":
        return move + [{"t": "scroll", "up": a["direction"] == "up"}, wait(2)] * max(1, min(int(a.get("amount", 1)), 20))
    if kind == "wait":
        return [wait(ticks(a["seconds"]))]
    raise ValueError(f"unknown action {kind!r}")


def compile_actions(actions):
    return [e for a in actions for e in compile_action(a)]
