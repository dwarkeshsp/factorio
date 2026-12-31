# Millwright

A factory-building game written from scratch as a test for language models. A model plays it as a person does: it sees a 1280 by 720 screen and answers with mouse and keyboard. There is no other way in. "Millwright" is a placeholder name.

It is an independent homage to [Factorio](https://factorio.com) by Wube Software, whose design it follows. All code and art here are original, and it is not affiliated with or endorsed by Wube. Machine speeds, recipes and power figures follow the [Factorio wiki](https://wiki.factorio.com).

## Why not the real game

One deterministic program holds the world, the interface and the drawing. So a game can stop while a model thinks, run slower or faster than real time, resume from any moment, replay exactly from its input log, and start from changed rules or a changed map.

## What is in it

All of the base game of Factorio 2.0 that one player meets, from an empty hand to the rocket and past it. Every item, recipe and technology is in the rules and is tested against the wiki.

- **Production**: mining and hand-crafting; three tiers of belts, undergrounds and splitters; every inserter; drills, furnaces, assemblers and labs; oil, refineries and chemistry with pipes, tanks and pumps; modules and beacons; uranium.
- **Power**: steam, solar, accumulators, nuclear reactors with heat pipes, turbines, networks and switches.
- **Trains**: rails, signals and stops, schedules with conditions and interrupts, cargo, fluid and artillery wagons.
- **Circuits**: red and green wires, combinators, conditions and readings on machines, speakers and displays.
- **Robots and planning**: construction and logistic robots, copy and paste, blueprints, books and parameters, planners, undo. Blueprint strings are in the real game's format, both ways.
- **Vehicles and equipment**: car, tank, spidertron, and power armor with its grid.
- **War**: every base game weapon, turret, wall, mine and capsule, artillery and the atomic bomb.

What was compared, and what still differs, is listed part by part in `docs/parity/`. Belts, inserters, machines, power, yields and working stocks are checked against the published numbers in `tests/`.

Factories pollute. Smog drifts, trees soak some of it up, and nests that breathe it send attacks that grow with time, smoke and nests destroyed. Turrets, walls, guns and armor hold them off. A character who dies comes back after ten seconds; what they carried stays in the body until it is fetched. Modules count: a machine's smoke follows its energy use, and productivity modules add to it. `tests/combat.rs` checks this; `cargo run --release --example siege -- 1 6 80 5` shows how attacks grow over six hours, `--example fresh -- 1 150 120` what an undefended new base meets, `--example speed -- data/plans/blue-1.json 2` what enemies cost in time, and `--example battle -- DIR` draws staged fights. Set `combat.enemies` to false in a rules file for a world without them.

Left out on purpose: the Space Age expansion, and playing with others.

## Run it

```
cargo build --release
PYTHONPATH=python python3 -m millwright.hand /tmp/game new 1                  # start on map 1, writes /tmp/game/frame.png
PYTHONPATH=python python3 -m millwright.hand /tmp/game '[{"action": "press", "key": "e"}]'
cargo test --release
cargo run --release --example same -- blue-1-shifts60 60    # must print the same as: node web/same.mjs blue-1-shifts60 60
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

## Test a model

```
pip install -e 'python[dev]'
python3 -m millwright.run OUT --model claude-opus-5-6 --minutes 60 --usd 10
python3 -m millwright.run OUT --replay           # plays the log again and checks that it matches
python3 -m pytest python/tests                   # free: stand-in models, no paid calls
```

- The game stands still while the model thinks. With `--speed 1` (or `0.25`) it runs on for as long as the model thought, at that speed, before the model's actions are done. Failed or retried requests are not charged.
- The score is how much of the way to a rocket the player covered, out of 10,000: every technology the rocket needs, the silo, the rocket's 100 parts, its satellite and the landing pad, each weighted by the raw materials and machine time in it. Stockpiles and side technologies earn nothing. A game ends with its first launch, unless `--play-on` is given: then it runs until its time is up and every further rocket adds about 2,660 points, so the scale has no top. A game that stops early has no score.
- Every model has the same prompt and the same single tool, a list of mouse and keyboard actions. When its history grows long it writes notes and goes on from those.
- `--usd` is required for a model: no turn starts once that much is spent.

## Worlds to test in

```
cd python
python3 -m millwright.inherit OUT.json --stage blue --seed 7                  # a tangled factory to take over; play it with run --plan OUT.json
python3 -m millwright.inherit OUT.json --stage green --seed 7 --shifts 60     # the same, with things going wrong or changing: four in 60 minutes, twelve in 300
python3 -m millwright.run OUT --plan ../data/plans/hand-321-calm.json --handover ../data/saves/hand-321.md --minutes 300 --model claude-sonnet-5-6 --usd 25
                                                                              # a factory built by hand on the screen, lacking only the rocket, with its builder's notes; hand-321.json has enemies
python3 -m millwright.worlds RULES.json --seed 7                              # other recipes at about the same total cost; play it with run --rules RULES.json
python3 -m millwright.baseline ../data/plans/green-1.json --minutes 60        # what the factory scores if nobody builds anything
python3 -m millwright.run OUT --plan ../data/plans/blue-1.json --minutes 5 --usd 5 --model codex:gpt-6.1-sol
                                                                              # a test game on a Codex (codex:) or Claude Code (cc:) plan; needs the clocktower package. Never rated, never resumed
python3 -m millwright.diagnose OUT                                            # a finished game: breakages, recovery, repeated mistakes, where the time went
python3 -m millwright.table OUT OUT ... --usd 25                                 # diagnosed games as one ranking for each world: margin, launch minute, cost
python3 -m millwright.film OUT                                                # a finished game as a video, with what the player was thinking; web/watch.html shows several
```

- `data/plans/` holds ready ones. `green` factories make red and green science at about 1,500 parts; `blue` ones add oil, plastic, engines and blue science at about 3,000. Points count from the moment the player takes over. `hand-321` and `hand-636` take over the same hand-built factory, the first before the last research and the second with only the rocket itself left to build; `-calm` is without enemies. `empty` and `empty-calm` hand over nothing: a bare map with and without enemies.
- A plan can also change the game on the way: a recipe is replaced, an ore field runs dry, an inserter turns round, a belt loses a piece (`src/scenario.rs`).
- `bench.html` in the browser build plays the same worlds at full speed and records every input. `python3 -m millwright.recording FILE OUT` replays the recording and scores it.

## Layout

- `data/`: the rules as JSON. `base` is the normal game, `parts` starts with a small factory's worth of parts, `changed-numbers` looks the same but has different recipes. Written by `tools/make_rules.py` and `tools/make_variants.py`.
- `src/world.rs`, `layout.rs`, `belts.rs`, `sim.rs`, `player.rs`: the simulation, 60 steps a second in whole numbers.
- `src/combat.rs` (pollution, nests, evolution, attack groups), `creatures.rs` (how enemies move and choose), `weapons.rs` (turrets, guns, health), `combat_view.rs` (drawing them). Their numbers come from `tools/combat_rules.py`.
- `src/ui.rs` (what windows hold and what clicks and keys do), `hud.rs` (drawing them), `view.rs`, `ground.rs`, `art.rs`, `pack.rs`, `gfx.rs` (drawing the world).
- `art/`: every machine, item, plant and ground texture, modelled in code and rendered with light and shadow into `assets/art.bin`. To change one: `cd art && cargo run --release icons.tsv ../assets/art.bin` (about three minutes on four cores). The browser build shows the same pictures from PNG sheets that `examples/sheets.rs` lays out.
- `src/session.rs`: input events in, frames out. The command-line program (`main.rs`) and the browser build (`web.rs`) both sit on it.
- `python/millwright/`: the Python driver, the action set, the prompt, the model players and the run loop.
- `assets/`: the rendered pictures, and DejaVu fonts, under their own licence.
