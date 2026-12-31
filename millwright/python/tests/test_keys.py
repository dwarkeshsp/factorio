import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from millwright.actions import KEYS, _key, compile_action


@pytest.mark.parametrize("name, key", [("ArrowDown", "down"), ("Page_Down", "pagedown"), ("PageUp", "pageup"), ("Return", "enter"), ("KP_1", "1"), ("KeyE", "e"), ("Shift_L", "shift"), ("left_ctrl", "ctrl"),
                                       ("ControlRight", "ctrl"), ("down arrow", "down"), ("left", "left"), ("Delete", "delete"), ("=", "="), ("-", "-"), ("F5", "f5"), ("E", "e"), ("Escape", "escape"), ("Space", "space")])
def test_common_names_of_keys(name, key):
    assert _key(name) == key


def test_every_key_is_its_own_name_and_nonsense_is_refused():
    assert all(_key(k) == k for k in KEYS)
    with pytest.raises(ValueError):
        _key("banana")


def test_a_chord_holds_the_rest_down():
    e = compile_action({"action": "press", "key": "ctrl+shift+Z"})
    assert [x["key"] for x in e if x["t"] == "key_down"] == ["ctrl", "shift", "z"]
    assert e == compile_action({"action": "press", "key": "z", "modifiers": ["ctrl", "shift"]})


def test_capitals_and_signs_are_typed_with_shift():
    e = compile_action({"action": "type", "text": "Iron #2"})
    assert [x["key"] for x in e if x["t"] == "key_down"] == ["shift", "i", "r", "o", "n", "space", "shift", "3", "2"]
