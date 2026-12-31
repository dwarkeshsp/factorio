"""The "combat" section of the rules: health, pollution, creatures, weapons and evolution. Numbers follow the Factorio wiki.

Health, damage and pollution are in whole units here (three decimals allowed) and in thousandths or millionths in the program.
"""


def rng(points):
    return [[round(e * 1000), round(w * 1000)] for e, w in points]


def unit(id, name, look, scale, hp, regen, speed, cost, dmg, cooldown, reach, resist=None, acid=None):
    """`speed` is in 1/256 of a tile a tick. `acid` is (splash radius, puddle damage a second, slowed to %)."""
    u = dict(id=id, name=name, look=look, scale=scale, health=hp, regen=regen, speed=speed, cost=cost, damage=dmg, cooldown=cooldown, range_x100=round(reach * 100), resist=resist or {})
    if acid:
        u["acid"] = dict(radius_x100=round(acid[0] * 100), pool=acid[1], slow_pct=acid[2])
    return u


UNITS = [
    unit("small-biter", "Small biter", "biter", 75, 15, 0.6, 51, 4, 7, 35, 0.5),
    unit("medium-biter", "Medium biter", "biter", 105, 75, 0.6, 61, 20, 15, 35, 1, {"physical": [4, 10], "explosion": [0, 10]}),
    unit("big-biter", "Big biter", "biter", 145, 375, 1.2, 59, 80, 30, 35, 1.5, {"physical": [8, 10], "explosion": [0, 10]}),
    unit("behemoth-biter", "Behemoth biter", "biter", 190, 3000, 6, 77, 400, 90, 50, 1.5, {"physical": [12, 10], "explosion": [12, 10]}),
    unit("small-spitter", "Small spitter", "spitter", 75, 10, 0.6, 47, 4, 12, 100, 13, acid=(1, 7.2, 60)),
    unit("medium-spitter", "Medium spitter", "spitter", 105, 50, 0.6, 42, 12, 24, 100, 14, {"explosion": [0, 10]}, (1.25, 28.8, 50)),
    unit("big-spitter", "Big spitter", "spitter", 140, 200, 0.6, 38, 30, 36, 100, 15, {"explosion": [0, 15]}, (1.35, 130, 40)),
    unit("behemoth-spitter", "Behemoth spitter", "spitter", 180, 1500, 6, 38, 200, 60, 100, 16, {"explosion": [0, 30]}, (1.75, 360, 30)),
]
WORMS = [  # `from_evolution` is when an expansion party may leave one; `from_tiles` how far out the map starts with them
    dict(unit("small-worm", "Small worm", "worm", 100, 200, 0.6, 0, 0, 36, 92, 25, acid=(1.4, 21.6, 60)), from_evolution=0, from_tiles=0),
    dict(unit("medium-worm", "Medium worm", "worm", 130, 500, 0.9, 0, 0, 48, 92, 30, {"physical": [5, 0], "explosion": [5, 15], "fire": [2, 50], "laser": [0, 20]}, (1.55, 57.6, 50)), from_evolution=300, from_tiles=300),
    dict(unit("big-worm", "Big worm", "worm", 165, 1500, 1.2, 0, 0, 72, 92, 38, {"physical": [10, 0], "explosion": [10, 30], "fire": [3, 70], "laser": [0, 50]}, (1.75, 259, 40)), from_evolution=500, from_tiles=440),
    dict(unit("behemoth-worm", "Behemoth worm", "worm", 200, 3000, 1.2, 0, 0, 96, 92, 48, {"physical": [10, 0], "explosion": [10, 30], "fire": [3, 70], "laser": [0, 80]}, (2, 691, 30)), from_evolution=900, from_tiles=100000),
]
# Which creatures a nest makes: weight of each at points along the evolution factor, straight lines between.
BITERS = {
    "small-biter": rng([(0, .3), (.6, 0)]),
    "medium-biter": rng([(.2, 0), (.6, .3), (.7, .1)]),
    "big-biter": rng([(.5, 0), (1, .4)]),
    "behemoth-biter": rng([(.9, 0), (1, .3)]),
}
SPITTERS = {
    "small-biter": rng([(0, .3), (.35, 0)]),
    "small-spitter": rng([(.25, 0), (.5, .3), (.7, 0)]),
    "medium-spitter": rng([(.4, 0), (.7, .3), (.9, .1)]),
    "big-spitter": rng([(.5, 0), (1, .4)]),
    "behemoth-spitter": rng([(.9, 0), (1, .3)]),
}
_nest = {"physical": [2, 15], "explosion": [5, 0], "fire": [3, 60]}
HEALTH = {
    "construction-robot": 100, "logistic-robot": 100,
    "wooden-chest": 100, "iron-chest": 200, "steel-chest": 350,
    "transport-belt": 150, "fast-transport-belt": 160, "express-transport-belt": 170,
    "underground-belt": 150, "fast-underground-belt": 160, "express-underground-belt": 170,
    "splitter": 170, "fast-splitter": 180, "express-splitter": 190,
    "burner-inserter": 100, "inserter": 150, "long-handed-inserter": 160, "fast-inserter": 150, "bulk-inserter": 160, "filter-inserter": 150,
    "small-electric-pole": 100, "medium-electric-pole": 100, "big-electric-pole": 150, "substation": 200,
    "pipe": 100, "pipe-to-ground": 150, "pump": 180, "storage-tank": 500, "offshore-pump": 150,
    "boiler": 200, "steam-engine": 400, "solar-panel": 200, "accumulator": 150, "small-lamp": 100,
    "burner-mining-drill": 150, "electric-mining-drill": 300, "pumpjack": 200,
    "crash-ship": 600, "crash-debris": 150, "stone-furnace": 200, "steel-furnace": 300, "electric-furnace": 350,
    "assembling-machine-1": 300, "assembling-machine-2": 350, "assembling-machine-3": 400,
    "chemical-plant": 300, "oil-refinery": 350, "lab": 150, "beacon": 200, "rocket-silo": 5000, "cargo-landing-pad": 1000,
    "gun-turret": 400, "laser-turret": 1000, "flamethrower-turret": 1400, "stone-wall": 350, "radar": 250, "roboport": 500, **{k + "-chest": 350 for k in ("passive-provider", "active-provider", "storage", "buffer", "requester")}, "tree": 50, "dead-tree": 20, "rock": 500, "huge-rock": 2000,
    "arithmetic-combinator": 150, "decider-combinator": 150, "selector-combinator": 150, "constant-combinator": 120, "power-switch": 200, "programmable-speaker": 150, "display-panel": 50, "train-stop": 250, "rail-signal": 100, "rail-chain-signal": 100, "rail": 200,
    "centrifuge": 350, "nuclear-reactor": 500, "heat-pipe": 200, "heat-exchanger": 200, "steam-turbine": 300, "gate": 350, "land-mine": 15, "artillery-turret": 2000,
}
_fire = lambda p: {"fire": [0, p]}
RESIST = {
    "construction-robot": {"electric": [0, 50], "fire": [0, 85]}, "logistic-robot": _fire(85),
    "stone-wall": {"physical": [3, 20], "explosion": [10, 30], "fire": [0, 100], "acid": [0, 80], "laser": [0, 70]},
    "radar": _fire(70), "roboport": _fire(60), **{k + "-chest": _fire(90) for k in ("passive-provider", "active-provider", "storage", "buffer", "requester")}, "transport-belt": _fire(90), "fast-transport-belt": _fire(50), "express-transport-belt": _fire(50), "underground-belt": _fire(60), "fast-underground-belt": _fire(60), "express-underground-belt": _fire(60),
    "splitter": _fire(60), "fast-splitter": _fire(60), "express-splitter": _fire(60), "burner-inserter": _fire(90), "inserter": _fire(90), "long-handed-inserter": _fire(90), "fast-inserter": _fire(90), "bulk-inserter": _fire(90),
    "offshore-pump": _fire(70), "rocket-silo": _fire(60), "iron-chest": _fire(80), "steel-chest": _fire(90), "medium-electric-pole": _fire(100), "big-electric-pole": _fire(100), "substation": _fire(90),
    "pipe": _fire(80), "pipe-to-ground": _fire(80), "pump": _fire(80), "boiler": {"fire": [0, 90], "explosion": [0, 30]}, "steam-engine": _fire(70), "stone-furnace": {"fire": [0, 90], "explosion": [0, 30]}, "steel-furnace": _fire(100), "electric-furnace": _fire(80),
    "assembling-machine-1": _fire(70), "assembling-machine-2": _fire(70), "assembling-machine-3": _fire(70),
    "centrifuge": _fire(70), "steam-turbine": _fire(70), "flamethrower-turret": _fire(100), "heat-pipe": {"explosion": [0, 30], "fire": [0, 90]}, "heat-exchanger": {"explosion": [0, 30], "fire": [0, 90]},
    "gate": {"physical": [3, 20], "explosion": [10, 30], "fire": [0, 100], "acid": [0, 80], "laser": [0, 70]}, "artillery-turret": {"physical": [15, 30], "explosion": [15, 30], "fire": [15, 50], "acid": [3, 20]},
}
# Being run into by a car, tank or train.
for _ids, _r in [("active-provider-chest buffer-chest passive-provider-chest requester-chest storage-chest steel-chest rocket-silo", [0, 60]), ("pipe-to-ground", [0, 40]), ("artillery-turret", [50, 50]), ("gate stone-wall", [45, 60]),
                 ("boiler underground-belt fast-underground-belt express-underground-belt heat-exchanger heat-pipe iron-chest offshore-pump pipe pump radar roboport steam-engine stone-furnace", [0, 30])]:
    for _i in _ids.split(): RESIST[_i]["impact"] = _r
POLLUTION = {  # units a minute while working
    "stone-furnace": 2, "steel-furnace": 4, "electric-furnace": 1, "burner-mining-drill": 12, "electric-mining-drill": 10, "pumpjack": 10,
    "assembling-machine-1": 4, "assembling-machine-2": 3, "assembling-machine-3": 2, "boiler": 30, "oil-refinery": 6, "chemical-plant": 4, "centrifuge": 4,
}


# What is shot: `damage` is physical harm to what is struck, `hit` any other harm to it, `area` harm to all within the radius.
# A cannon shell goes on through what it kills until it has done `pierce` damage.
AMMO = {
    "firearm-magazine": {"damage": 5, "shots": 10}, "piercing-rounds-magazine": {"damage": 8, "shots": 10}, "uranium-rounds-magazine": {"damage": 24, "shots": 10},
    "shotgun-shell": {"fits": "shell", "damage": 8, "shots": 10, "pellets": 12}, "piercing-shotgun-shell": {"fits": "shell", "damage": 8, "shots": 10, "pellets": 16},
    "rocket": {"fits": "rocket", "hit": {"explosion": 200}, "shots": 1},
    "explosive-rocket": {"fits": "rocket", "hit": {"explosion": 50}, "area": {"explosion": 100}, "radius_x100": 650, "shots": 1},
    "atomic-bomb": {"fits": "rocket", "hit": {"explosion": 400}, "range_pct": 150, "rate_pct": 10, "nuke": True, "shots": 1},
    "flamethrower-ammo": {"fits": "flame", "hit": {"fire": 2}, "shots": 100},
    "cannon-shell": {"fits": "cannon", "damage": 1000, "hit": {"explosion": 100}, "pierce": 1000, "shots": 1},
    "explosive-cannon-shell": {"fits": "cannon", "damage": 180, "area": {"explosion": 300}, "radius_x100": 400, "pierce": 100, "shots": 1},
    "uranium-cannon-shell": {"fits": "cannon", "damage": 2000, "hit": {"explosion": 200}, "pierce": 2200, "shots": 1},
    "explosive-uranium-cannon-shell": {"fits": "cannon", "damage": 350, "area": {"explosion": 315}, "radius_x100": 425, "pierce": 150, "shots": 1},
    "artillery-shell": {"fits": "artillery", "area": {"physical": 1000, "explosion": 1000}, "radius_x100": 400, "shots": 1},
}
# The last four are built into vehicles.
# `slow_pct`: how much slower the player walks while firing. `dry`: fire that sets nothing alight.
GUNS = {
    "pistol": {"range": 15, "per_second": 4, "slow_pct": 80}, "submachine-gun": {"range": 18, "per_second": 10, "slow_pct": 30},
    "shotgun": {"fits": "shell", "range": 15, "per_second": 1, "slow_pct": 40}, "combat-shotgun": {"fits": "shell", "range": 15, "per_second": 2, "damage_pct": 120, "slow_pct": 50},
    "rocket-launcher": {"fits": "rocket", "range": 36, "per_second": 1, "slow_pct": 20}, "flamethrower": {"fits": "flame", "range": 15, "per_second": 60, "slow_pct": 60},
    "vehicle-machine-gun": {"range": 20, "per_second": 15}, "tank-cannon": {"fits": "cannon", "range": 30, "per_second": 0.667},
    "tank-flamethrower": {"fits": "flame", "range": 9, "per_second": 67.5, "dry": True}, "spidertron-rocket-launcher": {"fits": "rocket", "range": 36, "per_second": 1},
}
# What is thrown.
CAPSULES = {
    "grenade": {"range": 15, "per_second": 2, "radius_x100": 650, "area": {"explosion": 35}},
    "cluster-grenade": {"range": 20, "per_second": 2, "radius_x100": 1100, "splits": 7, "into": "grenade"},
    "poison-capsule": {"range": 25, "per_second": 2, "radius_x100": 1100, "cloud": {"poison": 8}, "every": 30, "ticks": 1200},
    "slowdown-capsule": {"range": 25, "per_second": 2, "radius_x100": 900, "slow_pct": 25, "ticks": 1800},
    "defender-capsule": {"range": 20, "per_second": 4, "helper": "defender", "helpers": 1},
    "distractor-capsule": {"range": 25, "per_second": 2, "helper": "distractor", "helpers": 3},
    "destroyer-capsule": {"range": 25, "per_second": 2, "helper": "destroyer", "helpers": 5},
    "cliff-explosives": {"range": 10, "per_second": 2, "radius_x100": 150, "cliffs": True},
}
# Robots that fight: two kinds go with whoever threw them and are limited in number, the third stays where it was thrown.
HELPERS = [
    {"id": "defender", "name": "Defender", "health": 60, "resist": {"acid": [0, 80], "fire": [0, 95]}, "ticks": 2700, "damage": 8, "harm": "physical", "range": 15, "per_second": 3, "follows": True},
    {"id": "distractor", "name": "Distractor", "health": 180, "resist": {"acid": [0, 85], "fire": [0, 95]}, "ticks": 5400, "damage": 5, "harm": "laser", "range": 15, "per_second": 1.5, "follows": False},
    {"id": "destroyer", "name": "Destroyer", "health": 60, "resist": {"acid": [0, 90], "fire": [0, 95]}, "ticks": 7200, "damage": 20, "harm": "electric", "range": 20, "per_second": 3, "follows": True},
]


def combat():
    return {
        "enemies": True,
        "health": HEALTH, "resist": RESIST, "pollution": POLLUTION,
        "evolution": {"second_e12": 4_000_000, "pollution_e12": 900_000, "nest_e12": 2_000_000_000},
        "units": UNITS, "worms": WORMS,
        "nests": [
            {"id": "biter-spawner", "name": "Biter nest", "health": 350, "regen": 1.2, "resist": _nest, "most": 7, "makes": BITERS},
            {"id": "spitter-spawner", "name": "Spitter nest", "health": 350, "regen": 1.2, "resist": _nest, "most": 7, "makes": SPITTERS},
        ],
        "nest_cooldown": [360, 150],
        "ammo": AMMO, "guns": GUNS, "capsules": CAPSULES, "helpers": HELPERS,
        # A mine is armed after two seconds, then goes off under anything within reach and stuns what it hurts.
        "mine": {"arms": 120, "reach_x100": 250, "radius_x100": 600, "area": {"explosion": 250}, "stun": 180},
        "artillery": {"range": 224, "far": 560, "near": 32, "per_second": 0.3, "holds": 15, "flare": 3600},
        "turret": {"range": 18, "per_second": 10, "magazines": 10},
        "armors": {
            "light-armor": {"physical": [3, 20], "acid": [0, 20], "explosion": [2, 20], "fire": [0, 10]},
            "heavy-armor": {"physical": [6, 30], "acid": [0, 40], "explosion": [20, 30], "fire": [0, 30]},
            "modular-armor": {"physical": [6, 30], "acid": [0, 50], "explosion": [30, 35], "fire": [0, 40]},
            "power-armor": {"physical": [8, 30], "acid": [0, 60], "explosion": [40, 40], "fire": [0, 60]},
            "power-armor-mk2": {"physical": [10, 40], "acid": [0, 70], "explosion": [60, 50], "fire": [0, 70]},
        },
        "laser": {"range": 24, "per_second": 1.5, "damage": 20, "shot_kj": 800},
        # Fire in units a second; a patch of burning ground grows up to six times as hot and lasts two to thirty seconds.
        "flame": {"range": 30, "near": 6, "use": 3, "touch": 3, "burn": 100, "burn_ticks": 1800, "ground": 13, "ground_ticks": [120, 1800], "hotter": 6, "fuels": {"crude-oil": 100, "heavy-oil": 105, "light-oil": 110}},
        "grenade": {"range": 15, "radius_x100": 650, "damage": 35},
        "repair": {"per_pack": 600, "per_tick": 2, "quick": {"stone-wall": 2}},
        "player": {"health": 250, "regen": 9, "regen_after": 600, "respawn": 600, "kit": {"pistol": 1, "firearm-magazine": 10}},
        "groups": {"gather": [3600, 36000], "late": 7200, "most": 200, "groups": 30, "vision": 30},
        "expansion": {"wait": [14400, 216000], "size": [5, 20], "chunks": [3, 5]},
        "map": {"clear": 150, "cell": 128, "bases": [100, 9], "two": [170, 215], "nests": [4, 12]},
    }


# What make_rules.py needs for the living things that stand on the map: (id, type, side).
BODIES = [("biter-spawner", "nest", 5), ("spitter-spawner", "nest", 5), ("small-worm", "worm", 2), ("medium-worm", "worm", 2), ("big-worm", "worm", 2), ("behemoth-worm", "worm", 2)]
