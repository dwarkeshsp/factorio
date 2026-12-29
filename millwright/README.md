# Millwright

A factory-building game written from scratch as a test for language models. A model plays it as a person does: it sees a 1280 by 720 screen and answers with mouse and keyboard. There is no other way in. "Millwright" is a placeholder name.

It is an independent homage to [Factorio](https://factorio.com) by Wube Software, whose design it follows. All code and art here are original, and it is not affiliated with or endorsed by Wube. Machine speeds, recipes and power figures follow the [Factorio wiki](https://wiki.factorio.com).

## Why not the real game

One deterministic program holds the world, the interface and the drawing. So a game can stop while a model thinks, run slower or faster than real time, resume from any moment, replay exactly from its input log, and start from changed rules or a changed map.

## What is in this first version

Walking, mining, hand-crafting, belts (corners, side-loading, undergrounds, splitters), four inserters, burner and electric drills, furnaces, assemblers, chests, pipes, steam power, poles, labs, red and green science, 16 technologies, map, production screen and tooltips.

Not in yet: oil, trains, circuits, robots, enemies, blueprints and later science. The model harness, scoring runs and mid-game surprises are not in yet either.

## Run it

```
cargo build --release
PYTHONPATH=python python3 -m millwright.hand /tmp/game new 1                  # start on map 1, writes /tmp/game/frame.png
PYTHONPATH=python python3 -m millwright.hand /tmp/game '[{"action": "press", "key": "e"}]'
cargo test --release
```

Browser version (needs the `wasm32-unknown-unknown` target): `web/build.sh`, then serve `web/dist`.

From Python:

```python
from millwright.game import Game
from millwright.actions import compile_actions

with Game(seed=1, rules="data/changed-numbers.json") as g:
    g.events(compile_actions([{"action": "hold", "keys": ["d"], "seconds": 1}]))
    g.frame().save("frame.png")   # the game stands still until the next events
    print(g.report())             # production and research, for scoring; never shown to a model
```

## Layout

- `data/`: the rules as JSON. `base` is the normal game, `parts` starts with a small factory's worth of parts, `changed-numbers` looks the same but has different recipes. Written by `tools/make_rules.py` and `tools/make_variants.py`.
- `src/world.rs`, `layout.rs`, `belts.rs`, `sim.rs`, `player.rs`: the simulation, 60 steps a second in whole numbers.
- `src/ui.rs`, `view.rs`, `art.rs`, `gfx.rs`: the interface and drawing.
- `src/session.rs`: input events in, frames out. The command-line program (`main.rs`) and the browser build (`web.rs`) both sit on it.
- `python/millwright/`: the Python driver and the action set.
- `assets/`: DejaVu fonts, under their own licence.
