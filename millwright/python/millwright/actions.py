"""The actions a player can take, and how each becomes timed key and mouse events.

Every action costs the game time a brisk person would need for it. 60 ticks are one second.
"""

MOVE = 6  # ticks to bring the pointer to a new spot
PRESS = 3  # ticks a click or key press is held
GAP = 2  # ticks after releasing

ACTIONS = """move {x, y}
click {x, y, button?: left|right|middle, modifiers?: [shift, ctrl], count?}
drag {path: [[x, y], ...], button?, modifiers?, seconds?}      press at the first point, pass through the rest, release
hold {keys?: [w, a, s, d, ...], button?: left|right, x?, y?, seconds}   hold keys and/or a mouse button together
press {key, modifiers?: [shift, ctrl, alt]}
type {text}      letters, digits and spaces, into a text box that has been clicked
scroll {direction: up|down, amount?, x?, y?, modifiers?}
wait {seconds}"""


MODIFIERS = {"shift", "ctrl", "alt"}
# Every ordinary key can be pressed. The ones the game has no use for do nothing, as on a real keyboard.
KEYS = MODIFIERS | {"escape", "enter", "tab", "space", "backspace", "delete", "insert", "home", "end", "pageup", "pagedown", "up", "down", "left", "right", "capslock",
                    *(f"f{n}" for n in range(1, 13)), *"abcdefghijklmnopqrstuvwxyz0123456789-=[]\\;',./`"}
_NAMES = {"esc": "escape", "control": "ctrl", "return": "enter", " ": "space", "spacebar": "space", "del": "delete", "ins": "insert", "back": "backspace", "pgup": "pageup", "pgdn": "pagedown", "pgdown": "pagedown", "prior": "pageup", "next": "pagedown",
          "option": "alt", "cmd": "ctrl", "command": "ctrl", "meta": "ctrl", "super": "ctrl", "win": "ctrl", "minus": "-", "equal": "=", "equals": "=", "plus": "=", "comma": ",", "period": ".", "dot": ".", "slash": "/", "backslash": "\\", "semicolon": ";",
          "shiftl": "shift", "shiftr": "shift", "controll": "ctrl", "controlr": "ctrl", "ctrll": "ctrl", "ctrlr": "ctrl", "altl": "alt", "altr": "alt", "+": "=",
          "apostrophe": "'", "quote": "'", "grave": "`", "backquote": "`", "backtick": "`", "bracketleft": "[", "bracketright": "]"}


SHIFTED = dict(zip('!@#$%^&*()_+{}|:"<>?~', "1234567890-=[]\\;',./`"))


def _key(k):
    name = str(k).lower()
    if len(name) > 1:
        name = name.strip().replace("_", "").replace("-", "").replace(" ", "")
        for start in ("arrow", "key", "digit", "kp", "numpad", "left", "right"):
            rest = name[len(start):]
            if name.startswith(start) and (rest in KEYS or rest in _NAMES) and (start not in ("left", "right") or _NAMES.get(rest, rest) in MODIFIERS):
                name = rest
                break
        for end in ("arrow", "key", "left", "right"):
            rest = name[:-len(end)]
            if name.endswith(end) and rest and (_NAMES.get(rest, rest) in (MODIFIERS if end in ("left", "right") else KEYS)):
                name = rest
                break
    name = _NAMES.get(name, name)
    if name not in KEYS:
        raise ValueError(f"no keyboard has a key {k!r}")
    return name


def _chord(k, mods):
    """A key given as "ctrl+c" is the key with the rest held down."""
    parts = [x for x in str(k).split("+") if x] if len(str(k)) > 1 else [str(k)]
    return parts[-1], [*(mods or []), *parts[:-1]]


def _point(x, y):
    x, y = int(x), int(y)
    if not (0 <= x < 1280 and 0 <= y < 720):
        raise ValueError(f"({x}, {y}) is off the 1280 by 720 screen")
    return x, y


def ticks(seconds):
    return max(0, min(round(float(seconds) * 60), 60 * 60))


def _with(mods, inner):
    mods = [_key(m) for m in mods or []]
    return [{"t": "key_down", "key": m} for m in mods] + inner + [{"t": "key_up", "key": m} for m in mods]


def compile_action(a):
    kind = a["action"]
    move = []
    if "x" in a and "y" in a:
        x, y = _point(a["x"], a["y"])
        move = [{"t": "move", "x": x, "y": y, "ticks": MOVE}]
    elif kind in ("move", "click"):
        raise ValueError(f"{kind} needs x and y")
    wait = lambda n: {"t": "wait", "ticks": n}
    b = a.get("button", "left")
    if b not in ("left", "right", "middle"):
        raise ValueError(f"the mouse has no {b!r} button")
    if kind == "move":
        return move
    if kind == "click":
        one = [{"t": "down", "button": b}, wait(PRESS), {"t": "up", "button": b}, wait(GAP)]
        return move + _with(a.get("modifiers"), one * max(1, min(int(a.get("count", 1)), 50)))
    if kind == "drag":
        pts = [_point(*p) for p in a["path"]]
        if len(pts) < 2:
            raise ValueError("a drag needs at least two points")
        n = max(MOVE, ticks(a.get("seconds", 0.25 * (len(pts) - 1))) // max(1, len(pts) - 1))
        legs = [{"t": "move", "x": x, "y": y, "ticks": n} for x, y in pts[1:]]
        start = {"t": "move", "x": pts[0][0], "y": pts[0][1], "ticks": MOVE}
        return [start] + _with(a.get("modifiers"), [{"t": "down", "button": b}, wait(1), *legs, wait(1), {"t": "up", "button": b}])
    if kind == "hold":
        keys = [_key(x) for k in a.get("keys", []) for x in (str(k).split("+") if len(str(k)) > 1 else [k])]
        mouse = "button" in a
        down = [{"t": "key_down", "key": k} for k in keys] + ([{"t": "down", "button": b}] if mouse else [])
        up = [{"t": "key_up", "key": k} for k in keys] + ([{"t": "up", "button": b}] if mouse else [])
        return move + down + [wait(ticks(a["seconds"]))] + up
    if kind == "press":
        k, mods = _chord(a["key"], a.get("modifiers"))
        k = _key(k)
        return _with(mods, [{"t": "key_down", "key": k}, wait(PRESS), {"t": "key_up", "key": k}, wait(GAP)])
    if kind == "type":
        out = []
        for c in str(a["text"])[:40]:
            # Capitals and signs above other keys take Shift, as on a keyboard.
            base = SHIFTED.get(c, c.lower())
            k = _key(base)
            out += _with(["shift"] if base != c else [], [{"t": "key_down", "key": k}, wait(PRESS), {"t": "key_up", "key": k}, wait(GAP)])
        return out
    if kind == "scroll":
        return move + _with(a.get("modifiers"), [{"t": "scroll", "up": a["direction"] == "up"}, wait(2)] * max(1, min(int(a.get("amount", 1)), 20)))
    if kind == "wait":
        return [wait(ticks(a["seconds"]))]
    raise ValueError(f"unknown action {kind!r}")


def compile_actions(actions):
    return [e for a in actions for e in compile_action(a)]


def compile_until_error(actions):
    """The events of every action up to the first one that makes no sense, and what was wrong with it."""
    events = []
    if not isinstance(actions, list):
        return [], "actions must be a list"
    for i, a in enumerate(actions, 1):
        try:
            events += compile_action(a)
        except KeyError as e:
            return events, f"action {i} was not done, nor any after it: it needs {e}"
        except (ValueError, TypeError, AttributeError) as e:
            return events, f"action {i} was not done, nor any after it: {e}"
    return events, None


def _obj(props, required, about):
    return {"type": "object", "properties": props, "required": required, "additionalProperties": False, "description": about}


def tool_schema():
    """The one tool a model has: a list of things a hand on a mouse and keyboard can do."""
    x, y = {"type": "integer", "description": "0 to 1279, from the left"}, {"type": "integer", "description": "0 to 719, from the top"}
    button = {"type": "string", "enum": ["left", "right", "middle"]}
    mods = {"type": "array", "items": {"type": "string", "enum": ["shift", "ctrl", "alt"]}, "description": "Keys held during the action"}
    secs = {"type": "number", "description": "0 to 60"}
    k = lambda name: {"type": "string", "enum": [name]}
    kinds = [
        _obj({"action": k("move"), "x": x, "y": y}, ["action", "x", "y"], "Move the pointer"),
        _obj({"action": k("click"), "x": x, "y": y, "button": button, "modifiers": mods, "count": {"type": "integer"}}, ["action", "x", "y"], "Click"),
        _obj({"action": k("drag"), "path": {"type": "array", "items": {"type": "array", "items": {"type": "integer"}}, "description": "Points as [x, y]"},
              "button": button, "modifiers": mods, "seconds": secs}, ["action", "path"], "Press the button at the first point, pass through the others, release at the last"),
        _obj({"action": k("hold"), "keys": {"type": "array", "items": {"type": "string"}}, "button": button, "x": x, "y": y, "seconds": secs},
             ["action", "seconds"], "Hold keys, a mouse button or both together for a time"),
        _obj({"action": k("press"), "key": {"type": "string"}, "modifiers": mods}, ["action", "key"], "Press and release a key"),
        _obj({"action": k("type"), "text": {"type": "string", "description": "Letters, digits and spaces"}}, ["action", "text"], "Type into a text box that has been clicked"),
        _obj({"action": k("scroll"), "direction": {"type": "string", "enum": ["up", "down"]}, "amount": {"type": "integer"}, "x": x, "y": y, "modifiers": mods},
             ["action", "direction"], "Turn the mouse wheel"),
        _obj({"action": k("wait"), "seconds": secs}, ["action", "seconds"], "Do nothing for a time"),
    ]
    return {"type": "object", "properties": {"actions": {"type": "array", "items": {"anyOf": kinds}, "description": "Done in order"}},
            "required": ["actions"], "additionalProperties": False}
