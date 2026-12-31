"""Write data/base.json: the normal game's items, recipes, machines and technologies, with the numbers of the Factorio wiki.

    python3 tools/make_rules.py data/base.json
"""
import json
import sys

import combat_rules
import full_rules

# ---- items: id, name, stack, icon, colour, tab in the crafting window ----
I = []
def it(id, name, stack, icon, color, tab='intermediate', **k): I.append(dict(id=id, name=name, stack=stack, icon=icon, color=color, tab=tab, **k))
def fluid(id, name, color): I.append(dict(id=id, name=name, stack=1, icon='drop', color=color, tab='fluid', fluid=True))
def things(tab, *rows):
    for id, name, stack in rows: it(id, name, stack, 'entity', '#ffffff', tab, place=id)
things('logistics',
    ('wooden-chest', 'Wooden chest', 50), ('iron-chest', 'Iron chest', 50), ('steel-chest', 'Steel chest', 50), ('storage-tank', 'Storage tank', 50),
    ('transport-belt', 'Transport belt', 100), ('fast-transport-belt', 'Fast transport belt', 100), ('express-transport-belt', 'Express transport belt', 100),
    ('underground-belt', 'Underground belt', 50), ('fast-underground-belt', 'Fast underground belt', 50), ('express-underground-belt', 'Express underground belt', 50),
    ('splitter', 'Splitter', 50), ('fast-splitter', 'Fast splitter', 50), ('express-splitter', 'Express splitter', 50),
    ('burner-inserter', 'Burner inserter', 50), ('inserter', 'Inserter', 50), ('long-handed-inserter', 'Long-handed inserter', 50), ('fast-inserter', 'Fast inserter', 50), ('bulk-inserter', 'Bulk inserter', 50),
    ('small-electric-pole', 'Small electric pole', 50), ('medium-electric-pole', 'Medium electric pole', 50), ('big-electric-pole', 'Big electric pole', 50), ('substation', 'Substation', 50),
    ('pipe', 'Pipe', 100), ('pipe-to-ground', 'Pipe to ground', 50), ('pump', 'Pump', 50), ('small-lamp', 'Lamp', 50))
it('concrete', 'Concrete', 100, 'concrete', '#8f908c', 'logistics', tile=140)
it('refined-concrete', 'Refined concrete', 100, 'concrete', '#b3b6b6', 'logistics', tile=150)
it('landfill', 'Landfill', 100, 'powder', '#7a6243', 'logistics', fills=True)
things('production',
    ('offshore-pump', 'Offshore pump', 20), ('boiler', 'Boiler', 50), ('steam-engine', 'Steam engine', 10), ('solar-panel', 'Solar panel', 50), ('accumulator', 'Accumulator', 50),
    ('burner-mining-drill', 'Burner mining drill', 50), ('electric-mining-drill', 'Electric mining drill', 50), ('pumpjack', 'Pumpjack', 20),
    ('stone-furnace', 'Stone furnace', 50), ('steel-furnace', 'Steel furnace', 50), ('electric-furnace', 'Electric furnace', 50),
    ('assembling-machine-1', 'Assembling machine 1', 50), ('assembling-machine-2', 'Assembling machine 2', 50), ('assembling-machine-3', 'Assembling machine 3', 50),
    ('oil-refinery', 'Oil refinery', 10), ('chemical-plant', 'Chemical plant', 10), ('lab', 'Lab', 10), ('beacon', 'Beacon', 20), ('rocket-silo', 'Rocket silo', 1), ('cargo-landing-pad', 'Cargo landing pad', 1))
for k, n, c in [('speed', 'Speed module', '#3d8fd6'), ('productivity', 'Productivity module', '#d8573d'), ('efficiency', 'Efficiency module', '#4fae4c')]:
    for t in (1, 2, 3): it(f'{k}-module' + ('' if t == 1 else f'-{t}'), n + ('' if t == 1 else f' {t}'), 50, f'module{t}', c, 'production')
it('wood', 'Wood', 100, 'log', '#9a6b3f', fuel_kj=2000)
it('coal', 'Coal', 50, 'ore', '#26262b', fuel_kj=4000)
it('stone', 'Stone', 50, 'ore', '#b9a888')
it('iron-ore', 'Iron ore', 50, 'ore', '#5f8fb4')
it('copper-ore', 'Copper ore', 50, 'ore', '#d1713f')
it('solid-fuel', 'Solid fuel', 50, 'cube', '#4a4038', fuel_kj=12000)
it('iron-plate', 'Iron plate', 100, 'plate', '#c3c9cf')
it('copper-plate', 'Copper plate', 100, 'plate', '#e08850')
it('steel-plate', 'Steel plate', 100, 'plate', '#7d8894')
it('stone-brick', 'Stone brick', 100, 'brick', '#a99a86', tile=130)
it('plastic-bar', 'Plastic bar', 100, 'bar', '#e6e4dc')
it('sulfur', 'Sulfur', 50, 'powder', '#d9c832')
it('battery', 'Battery', 200, 'battery', '#c7772e')
it('iron-gear-wheel', 'Iron gear wheel', 100, 'gear', '#a7adb3')
it('iron-stick', 'Iron stick', 100, 'stick', '#b4bac0')
it('copper-cable', 'Copper cable', 200, 'coil', '#e07a3c')
it('electronic-circuit', 'Electronic circuit', 200, 'chip', '#3f9e4d')
it('advanced-circuit', 'Advanced circuit', 200, 'chip', '#c43a32')
it('processing-unit', 'Processing unit', 100, 'chip', '#3a62c4')
it('engine-unit', 'Engine unit', 50, 'engine', '#8a7a5c')
it('electric-engine-unit', 'Electric engine unit', 50, 'motor', '#6d7f93')
it('flying-robot-frame', 'Flying robot frame', 50, 'robot', '#b9bfc6')
it('low-density-structure', 'Low density structure', 50, 'lattice', '#cfa268')
it('rail', 'Rail', 100, 'rail', '#8c8f92', 'logistics', place='rail')
it('rocket-fuel', 'Rocket fuel', 20, 'canister', '#d07a2a', fuel_kj=100000)
it('rocket-part', 'Rocket part', 5, 'rocket', '#d5d8da')
it('satellite', 'Satellite', 1, 'satellite', '#d8c070')
for id, n, c in [('automation', 'Automation', '#e23b35'), ('logistic', 'Logistic', '#43b649'), ('military', 'Military', '#5a5f66'), ('chemical', 'Chemical', '#46b8d8'), ('production', 'Production', '#a14fc4'), ('utility', 'Utility', '#e6c23a'), ('space', 'Space', '#e9edf0')]:
    it(f'{id}-science-pack', f'{n} science pack', 2000 if id == 'space' else 200, 'flask', c)
things('combat', ('stone-wall', 'Wall', 100), ('gun-turret', 'Gun turret', 50), ('laser-turret', 'Laser turret', 50), ('flamethrower-turret', 'Flamethrower turret', 50), ('radar', 'Radar', 50))
it('pistol', 'Pistol', 5, 'gun', '#5c5a55', 'combat')
it('repair-pack', 'Repair pack', 100, 'wrench', '#c9a23c', 'production')
it('submachine-gun', 'Submachine gun', 5, 'smg', '#4a4a48', 'combat')
it('firearm-magazine', 'Firearm magazine', 100, 'bullets', '#d0a040', 'combat')
it('piercing-rounds-magazine', 'Piercing rounds magazine', 100, 'bullets', '#c04a3a', 'combat')
it('grenade', 'Grenade', 100, 'grenade', '#5a6b46', 'combat')
it('shotgun', 'Shotgun', 5, 'shotgun', '#6a4a30', 'combat')
it('shotgun-shell', 'Shotgun shells', 100, 'shells', '#b8402f', 'combat')
it('light-armor', 'Light armor', 1, 'armor', '#8f8266', 'combat')
it('heavy-armor', 'Heavy armor', 1, 'armor', '#a8653a', 'combat')
fluid('water', 'Water', '#3b80a4'); fluid('steam', 'Steam', '#d3dadd'); fluid('crude-oil', 'Crude oil', '#2a2420'); fluid('heavy-oil', 'Heavy oil', '#a2481c'); fluid('light-oil', 'Light oil', '#d59a2e')
fluid('petroleum-gas', 'Petroleum gas', '#7a4f9c'); fluid('sulfuric-acid', 'Sulfuric acid', '#c9c52c'); fluid('lubricant', 'Lubricant', '#3f8a45')
# Robots and what they work with. A robot's speed is in thousandths of a tile a second; it uses `idle_w` in the air and `tile_j` for each tile it flies.
CHESTS = [('passive-provider-chest', 'Passive provider chest', 'passive'), ('active-provider-chest', 'Active provider chest', 'active'), ('storage-chest', 'Storage chest', 'storage'), ('buffer-chest', 'Buffer chest', 'buffer'), ('requester-chest', 'Requester chest', 'requester')]
things('logistics', *[(id, n, 50) for id, n, _ in CHESTS], ('roboport', 'Roboport', 10))
it('construction-robot', 'Construction robot', 50, 'builder', '#d9a02e', 'logistics', robot=dict(builds=True, speed=3600, battery_kj=3000, idle_w=3000, tile_j=5000))
it('logistic-robot', 'Logistic robot', 50, 'carrier', '#4a90c8', 'logistics', robot=dict(builds=False, speed=3000, battery_kj=1500, idle_w=3000, tile_j=5000))

# ---- recipes. Categories: craft (hand or any assembler), assemble (assemblers only), mix (assemblers with a pipe), smelt, chem, oil, rocket ----
R = []
def r(id, t, ing, out=1, cat='craft', start=False, name=None, boxes=None, prod=False, chances=None, main=None):
    """`out` is a count of the item with this id, or a dict of products, main one first. `boxes` fixes which pipe opening a fluid uses. `prod`: productivity modules allowed."""
    R.append(dict(id=id, time_ms=round(t * 1000), ingredients=ing, products=out if isinstance(out, dict) else {id: out}, category=cat, enabled=start, **({'name': name} if name else {}), **({'boxes': boxes} if boxes else {}), **({'productivity': True} if prod else {}), **({'chances': chances} if chances else {}), **({'main': main} if main else {})))
S = True
P = dict(prod=True)
r('iron-plate', 3.2, {'iron-ore': 1}, cat='smelt', start=S, **P); r('copper-plate', 3.2, {'copper-ore': 1}, cat='smelt', start=S, **P)
r('stone-brick', 3.2, {'stone': 2}, cat='smelt', start=S, **P); r('steel-plate', 16, {'iron-plate': 5}, cat='smelt', **P)
r('wooden-chest', .5, {'wood': 2}, start=S); r('iron-chest', .5, {'iron-plate': 8}, start=S); r('steel-chest', .5, {'steel-plate': 8}); r('storage-tank', 3, {'iron-plate': 20, 'steel-plate': 5})
r('transport-belt', .5, {'iron-plate': 1, 'iron-gear-wheel': 1}, 2, start=S); r('fast-transport-belt', .5, {'iron-gear-wheel': 5, 'transport-belt': 1}); r('express-transport-belt', .5, {'iron-gear-wheel': 10, 'fast-transport-belt': 1, 'lubricant': 20}, cat='mix')
r('underground-belt', 1, {'iron-plate': 10, 'transport-belt': 5}, 2); r('fast-underground-belt', 2, {'iron-gear-wheel': 40, 'underground-belt': 2}, 2); r('express-underground-belt', 2, {'iron-gear-wheel': 80, 'fast-underground-belt': 2, 'lubricant': 40}, 2, cat='mix')
r('splitter', 1, {'electronic-circuit': 5, 'iron-plate': 5, 'transport-belt': 4}); r('fast-splitter', 2, {'splitter': 1, 'iron-gear-wheel': 10, 'electronic-circuit': 10}); r('express-splitter', 2, {'fast-splitter': 1, 'iron-gear-wheel': 10, 'advanced-circuit': 10, 'lubricant': 80}, cat='mix')
r('burner-inserter', .5, {'iron-plate': 1, 'iron-gear-wheel': 1}, start=S); r('inserter', .5, {'electronic-circuit': 1, 'iron-gear-wheel': 1, 'iron-plate': 1})
r('long-handed-inserter', .5, {'inserter': 1, 'iron-gear-wheel': 1, 'iron-plate': 1}); r('fast-inserter', .5, {'electronic-circuit': 2, 'inserter': 1, 'iron-plate': 2}); r('bulk-inserter', .5, {'advanced-circuit': 1, 'electronic-circuit': 15, 'fast-inserter': 1, 'iron-gear-wheel': 15})
r('small-electric-pole', .5, {'wood': 1, 'copper-cable': 2}, 2); r('medium-electric-pole', .5, {'iron-stick': 4, 'steel-plate': 2, 'copper-cable': 2}); r('big-electric-pole', .5, {'iron-stick': 8, 'steel-plate': 5, 'copper-cable': 4}); r('substation', .5, {'advanced-circuit': 5, 'copper-cable': 6, 'steel-plate': 10})
r('pipe', .5, {'iron-plate': 1}); r('pipe-to-ground', .5, {'pipe': 10, 'iron-plate': 5}, 2); r('pump', 2, {'engine-unit': 1, 'pipe': 1, 'steel-plate': 1}); r('small-lamp', .5, {'copper-cable': 3, 'electronic-circuit': 1, 'iron-plate': 1})
r('concrete', 10, {'iron-ore': 1, 'stone-brick': 5, 'water': 100}, 10, cat='mix'); r('refined-concrete', 15, {'concrete': 20, 'iron-stick': 8, 'steel-plate': 1, 'water': 100}, 10, cat='mix'); r('landfill', .5, {'stone': 50})
r('offshore-pump', .5, {'pipe': 3, 'iron-gear-wheel': 2}); r('boiler', .5, {'stone-furnace': 1, 'pipe': 4}); r('steam-engine', .5, {'iron-gear-wheel': 8, 'pipe': 5, 'iron-plate': 10})
r('solar-panel', 10, {'copper-plate': 5, 'electronic-circuit': 15, 'steel-plate': 5}); r('accumulator', 10, {'battery': 5, 'iron-plate': 2})
r('burner-mining-drill', 2, {'iron-gear-wheel': 3, 'stone-furnace': 1, 'iron-plate': 3}, start=S); r('electric-mining-drill', 2, {'electronic-circuit': 3, 'iron-gear-wheel': 5, 'iron-plate': 10}); r('pumpjack', 5, {'electronic-circuit': 5, 'iron-gear-wheel': 10, 'pipe': 10, 'steel-plate': 5})
r('stone-furnace', .5, {'stone': 5}, start=S); r('steel-furnace', 3, {'steel-plate': 6, 'stone-brick': 10}); r('electric-furnace', 5, {'advanced-circuit': 5, 'steel-plate': 10, 'stone-brick': 10})
r('assembling-machine-1', .5, {'electronic-circuit': 3, 'iron-gear-wheel': 5, 'iron-plate': 9}); r('assembling-machine-2', .5, {'assembling-machine-1': 1, 'electronic-circuit': 3, 'iron-gear-wheel': 5, 'steel-plate': 2}); r('assembling-machine-3', .5, {'assembling-machine-2': 2, 'speed-module': 4})
r('oil-refinery', 8, {'electronic-circuit': 10, 'iron-gear-wheel': 10, 'pipe': 10, 'steel-plate': 15, 'stone-brick': 10}); r('chemical-plant', 5, {'electronic-circuit': 5, 'iron-gear-wheel': 5, 'pipe': 5, 'steel-plate': 5})
r('lab', 2, {'electronic-circuit': 10, 'iron-gear-wheel': 10, 'transport-belt': 4}); r('beacon', 15, {'advanced-circuit': 20, 'copper-cable': 10, 'electronic-circuit': 20, 'steel-plate': 10})
r('rocket-silo', 30, {'concrete': 1000, 'electric-engine-unit': 200, 'pipe': 100, 'processing-unit': 200, 'steel-plate': 1000})
for k in ('speed', 'productivity', 'efficiency'):
    r(f'{k}-module', 15, {'advanced-circuit': 5, 'electronic-circuit': 5})
    r(f'{k}-module-2', 30, {f'{k}-module': 4, 'advanced-circuit': 5, 'processing-unit': 5}); r(f'{k}-module-3', 60, {f'{k}-module-2': 4, 'advanced-circuit': 5, 'processing-unit': 5})
r('basic-oil-processing', 5, {'crude-oil': 100}, {'petroleum-gas': 45}, 'oil', name='Basic oil processing', boxes={'crude-oil': 1, 'petroleum-gas': 2}, **P)
r('advanced-oil-processing', 5, {'water': 50, 'crude-oil': 100}, {'heavy-oil': 25, 'light-oil': 45, 'petroleum-gas': 55}, 'oil', name='Advanced oil processing', boxes={'water': 0, 'crude-oil': 1, 'heavy-oil': 0, 'light-oil': 1, 'petroleum-gas': 2}, **P)
r('heavy-oil-cracking', 2, {'water': 30, 'heavy-oil': 40}, {'light-oil': 30}, 'chem', name='Heavy oil cracking to light oil', boxes={'water': 0, 'heavy-oil': 1}, **P); r('light-oil-cracking', 2, {'water': 30, 'light-oil': 30}, {'petroleum-gas': 20}, 'chem', name='Light oil cracking to petroleum gas', boxes={'water': 0, 'light-oil': 1}, **P)
r('solid-fuel-from-petroleum-gas', 1, {'petroleum-gas': 20}, {'solid-fuel': 1}, 'chem', name='Solid fuel from petroleum gas', **P); r('solid-fuel-from-light-oil', 1, {'light-oil': 10}, {'solid-fuel': 1}, 'chem', name='Solid fuel from light oil', **P); r('solid-fuel-from-heavy-oil', 1, {'heavy-oil': 20}, {'solid-fuel': 1}, 'chem', name='Solid fuel from heavy oil', **P)
r('plastic-bar', 1, {'coal': 1, 'petroleum-gas': 20}, 2, 'chem', **P); r('sulfur', 1, {'petroleum-gas': 30, 'water': 30}, 2, 'chem', **P); r('sulfuric-acid', 1, {'iron-plate': 1, 'sulfur': 5, 'water': 100}, 50, 'chem', **P); r('lubricant', 1, {'heavy-oil': 10}, 10, 'chem', **P)
r('battery', 4, {'iron-plate': 1, 'copper-plate': 1, 'sulfuric-acid': 20}, cat='chem', **P)
r('iron-gear-wheel', .5, {'iron-plate': 2}, start=S, **P); r('iron-stick', .5, {'iron-plate': 1}, 2, **P); r('copper-cable', .5, {'copper-plate': 1}, 2, **P); r('electronic-circuit', .5, {'copper-cable': 3, 'iron-plate': 1}, **P)
r('advanced-circuit', 6, {'electronic-circuit': 2, 'plastic-bar': 2, 'copper-cable': 4}, **P); r('processing-unit', 10, {'electronic-circuit': 20, 'advanced-circuit': 2, 'sulfuric-acid': 5}, cat='mix', **P)
r('engine-unit', 10, {'steel-plate': 1, 'iron-gear-wheel': 1, 'pipe': 2}, cat='assemble', **P); r('electric-engine-unit', 10, {'electronic-circuit': 2, 'engine-unit': 1, 'lubricant': 15}, cat='mix', **P)
r('flying-robot-frame', 20, {'battery': 2, 'electric-engine-unit': 1, 'electronic-circuit': 3, 'steel-plate': 1}, **P); r('low-density-structure', 15, {'copper-plate': 20, 'steel-plate': 2, 'plastic-bar': 5}, **P)
r('rail', .5, {'iron-stick': 1, 'steel-plate': 1, 'stone': 1}, 2); r('rocket-fuel', 15, {'solid-fuel': 10, 'light-oil': 10}, cat='mix', **P); r('rocket-part', 3, {'low-density-structure': 10, 'processing-unit': 10, 'rocket-fuel': 10}, cat='rocket', **P)
r('cargo-landing-pad', 30, {'concrete': 200, 'processing-unit': 10, 'steel-plate': 25})
r('satellite', 5, {'accumulator': 100, 'low-density-structure': 100, 'processing-unit': 100, 'radar': 5, 'rocket-fuel': 50, 'solar-panel': 100})
r('automation-science-pack', 5, {'copper-plate': 1, 'iron-gear-wheel': 1}, **P); r('logistic-science-pack', 6, {'inserter': 1, 'transport-belt': 1}, **P); r('military-science-pack', 10, {'grenade': 1, 'piercing-rounds-magazine': 1, 'stone-wall': 2}, 2, **P)
r('chemical-science-pack', 24, {'advanced-circuit': 3, 'engine-unit': 2, 'sulfur': 1}, 2, **P); r('production-science-pack', 21, {'electric-furnace': 1, 'productivity-module': 1, 'rail': 30}, 3, **P); r('utility-science-pack', 21, {'flying-robot-frame': 1, 'low-density-structure': 3, 'processing-unit': 2}, 3, **P)
r('stone-wall', .5, {'stone-brick': 5}); r('gun-turret', 8, {'copper-plate': 10, 'iron-gear-wheel': 10, 'iron-plate': 20}); r('radar', .5, {'electronic-circuit': 5, 'iron-gear-wheel': 5, 'iron-plate': 10})
r('light-armor', 3, {'iron-plate': 40}, start=S); r('heavy-armor', 8, {'copper-plate': 100, 'steel-plate': 50})
r('shotgun', 10, {'copper-plate': 10, 'iron-gear-wheel': 5, 'iron-plate': 15, 'wood': 5}); r('shotgun-shell', 3, {'copper-plate': 2, 'iron-plate': 2})
r('laser-turret', 20, {'battery': 12, 'electronic-circuit': 20, 'steel-plate': 20}); r('flamethrower-turret', 20, {'engine-unit': 5, 'iron-gear-wheel': 15, 'pipe': 10, 'steel-plate': 30})
r('repair-pack', .5, {'electronic-circuit': 2, 'iron-gear-wheel': 2}); r('submachine-gun', 10, {'copper-plate': 5, 'iron-gear-wheel': 10, 'iron-plate': 10}); r('firearm-magazine', 1, {'iron-plate': 4}, start=S); r('piercing-rounds-magazine', 6, {'copper-plate': 2, 'firearm-magazine': 2, 'steel-plate': 1}, 2); r('grenade', 8, {'coal': 10, 'iron-plate': 5})
r('roboport', 5, {'advanced-circuit': 45, 'iron-gear-wheel': 45, 'steel-plate': 45})
for id, _, _ in CHESTS: r(id, .5, {'steel-chest': 1, 'electronic-circuit': 3, 'advanced-circuit': 1})
r('construction-robot', .5, {'flying-robot-frame': 1, 'electronic-circuit': 2}); r('logistic-robot', .5, {'flying-robot-frame': 1, 'advanced-circuit': 2})

# ---- everything that stands in the world ----
E = []
def e(id, type, w, h, mine=.2, **k): E.append(dict(id=id, type=type, w=w, h=h, mine_ms=int(mine * 1000), **k))
for p, s, u in [('', 8, 5), ('fast-', 16, 7), ('express-', 24, 9)]:
    e(p + 'transport-belt', 'belt', 1, 1, .1, speed=s); e(p + 'underground-belt', 'underground', 1, 1, .1, speed=s, range=u); e(p + 'splitter', 'splitter', 2, 1, .1, speed=s)
e('burner-inserter', 'inserter', 1, 1, .1, cycle=76, range=1, power_w=144000, burner=True)
e('inserter', 'inserter', 1, 1, .1, cycle=70, range=1, power_w=15100, drain_w=400)
e('long-handed-inserter', 'inserter', 1, 1, .1, cycle=48, range=2, power_w=21400, drain_w=400)
e('fast-inserter', 'inserter', 1, 1, .1, cycle=24, range=1, power_w=59300, drain_w=500)
e('bulk-inserter', 'inserter', 1, 1, .1, cycle=24, range=1, power_w=169000, drain_w=1000, hand=2)
e('wooden-chest', 'chest', 1, 1, .1, slots=16); e('iron-chest', 'chest', 1, 1, slots=32); e('steel-chest', 'chest', 1, 1, slots=48)
e('small-electric-pole', 'pole', 1, 1, .1, wire_x10=75, supply=5); e('medium-electric-pole', 'pole', 1, 1, .1, wire_x10=90, supply=7); e('big-electric-pole', 'pole', 2, 2, .1, wire_x10=320, supply=4); e('substation', 'pole', 2, 2, .1, wire_x10=180, supply=18)
e('pipe', 'pipe', 1, 1, .1, fluid=100); e('pipe-to-ground', 'pipe_ground', 1, 1, .1, fluid=100, range=11); e('storage-tank', 'tank', 3, 3, .5, fluid=25000); e('pump', 'mover', 1, 2, .2, fluid=400, rate=1200, power_w=29000, drain_w=1000)
e('offshore-pump', 'pump', 1, 2, .1, fluid=100, rate=1200); e('boiler', 'boiler', 3, 2, fluid=200, power_w=1800000, burner=True); e('steam-engine', 'engine', 3, 5, .3, fluid=200, power_w=900000)
e('solar-panel', 'solar', 3, 3, .1, power_w=60000); e('accumulator', 'accumulator', 2, 2, .1, power_w=300000, store_kj=5000); e('small-lamp', 'lamp', 1, 1, .1, power_w=5000)
e('burner-mining-drill', 'drill', 2, 2, .3, speed_pm=250, area=2, power_w=150000, burner=True); e('electric-mining-drill', 'drill', 3, 3, .3, speed_pm=500, area=5, power_w=90000, modules=3)
e('pumpjack', 'pumpjack', 3, 3, .5, rate=10, power_w=90000, modules=2)
e('stone-furnace', 'furnace', 2, 2, speed_pm=1000, power_w=90000, burner=True, crafts=['smelt']); e('steel-furnace', 'furnace', 2, 2, speed_pm=2000, power_w=90000, burner=True, crafts=['smelt']); e('electric-furnace', 'furnace', 3, 3, speed_pm=2000, power_w=180000, drain_w=6000, modules=2, crafts=['smelt'])
e('assembling-machine-1', 'assembler', 3, 3, speed_pm=500, power_w=75000, drain_w=2500, crafts=['craft', 'assemble']); e('assembling-machine-2', 'assembler', 3, 3, speed_pm=750, power_w=150000, drain_w=5000, modules=2, crafts=['craft', 'assemble', 'mix']); e('assembling-machine-3', 'assembler', 3, 3, speed_pm=1250, power_w=375000, drain_w=12500, modules=4, crafts=['craft', 'assemble', 'mix'])
e('oil-refinery', 'assembler', 5, 5, speed_pm=1000, power_w=420000, drain_w=14000, modules=3, crafts=['oil']); e('chemical-plant', 'assembler', 3, 3, .1, speed_pm=1000, power_w=210000, drain_w=7000, modules=3, crafts=['chem'])
e('lab', 'lab', 3, 3, speed_pm=1000, power_w=60000, modules=2); e('beacon', 'beacon', 3, 3, .2, power_w=0, drain_w=480000, modules=2, area=9); e('rocket-silo', 'silo', 9, 9, 1, speed_pm=1000, power_w=4000000, drain_w=133000, modules=4, crafts=['rocket']); e('cargo-landing-pad', 'pad', 8, 8, 1, slots=80, logistic='passive')
e('stone-wall', 'wall', 1, 1); e('gun-turret', 'turret', 2, 2, .5); e('laser-turret', 'laser', 2, 2, .5, power_w=1200000, drain_w=24000, store_kj=801); e('flamethrower-turret', 'flame', 2, 3, .5, fluid=100); e('radar', 'radar', 3, 3, .1, power_w=300000)
e('tree', 'tree', 1, 1, .55, drops={'wood': 4}); e('rock', 'rock', 2, 2, 2, drops={'stone': 20})

# ---- what modules do, in percent ----
M = {}
for k, t, v in [('speed', 1, dict(speed=20, power=50)), ('speed', 2, dict(speed=30, power=60)), ('speed', 3, dict(speed=50, power=70)), ('productivity', 1, dict(productivity=4, pollution=5, speed=-5, power=40)), ('productivity', 2, dict(productivity=6, pollution=7, speed=-10, power=60)), ('productivity', 3, dict(productivity=10, pollution=10, speed=-15, power=80)),
                ('efficiency', 1, dict(power=-30)), ('efficiency', 2, dict(power=-40)), ('efficiency', 3, dict(power=-50))]:
    M[f'{k}-module' + ('' if t == 1 else f'-{t}')] = v

# ---- technologies: what they need first, what recipes they unlock, and their cost ----
T = []
def t(id, name, pre, unlock, trig=None, n=0, sec=0, packs='', **bonus):
    names = dict(R='automation', G='logistic', B='chemical', P='production', Y='utility', M='military', W='space')
    T.append(dict(id=id, name=name, prereqs=pre, unlocks=unlock, trigger=trig, count=n, unit_ms=sec * 1000, packs=[names[k] + '-science-pack' for k in packs], bonus=bonus))
A = ['automation-science-pack']; L = ['logistic-science-pack']; C = ['chemical-science-pack']
t('electronics', 'Electronics', [], ['copper-cable', 'electronic-circuit', 'inserter', 'lab', 'small-electric-pole'], {'item': 'copper-plate', 'count': 10})
t('steam-power', 'Steam power', [], ['pipe', 'pipe-to-ground', 'offshore-pump', 'boiler', 'steam-engine'], {'item': 'iron-plate', 'count': 50})
t('automation-science-pack', 'Automation science pack', ['electronics', 'steam-power'], ['automation-science-pack'], {'item': 'lab', 'count': 1})
t('automation', 'Automation', A, ['assembling-machine-1', 'long-handed-inserter'], n=10, sec=10, packs='R')
t('logistics', 'Logistics', A, ['underground-belt', 'splitter'], n=20, sec=15, packs='R')
t('electric-mining-drill', 'Electric mining drill', A, ['electric-mining-drill'], n=25, sec=10, packs='R')
t('fast-inserter', 'Fast inserter', A, ['fast-inserter'], n=30, sec=15, packs='R')
t('steel-processing', 'Steel processing', A, ['steel-plate', 'steel-chest'], n=50, sec=5, packs='R')
t('logistic-science-pack', 'Logistic science pack', A, ['logistic-science-pack'], n=75, sec=5, packs='R')
t('lamp', 'Lamp', A, ['small-lamp'], n=10, sec=15, packs='R')
t('stone-wall', 'Stone wall', A, ['stone-wall'], n=10, sec=10, packs='R')
t('gun-turret', 'Gun turret', A, ['gun-turret'], n=10, sec=10, packs='R')
t('military', 'Military', A, ['submachine-gun', 'shotgun', 'shotgun-shell'], n=10, sec=15, packs='R')
t('radar', 'Radar', A, ['radar'], n=20, sec=10, packs='R')
t('repair-pack', 'Repair pack', A, ['repair-pack'], n=25, sec=10, packs='R')
t('steel-axe', 'Steel axe', ['steel-processing'], [], {'item': 'steel-plate', 'count': 50}, mining_speed_pct=100)
t('military-2', 'Military 2', ['military', 'steel-processing'] + L, ['piercing-rounds-magazine', 'grenade'], n=20, sec=15, packs='RG')
t('military-science-pack', 'Military science pack', ['military-2', 'stone-wall'], ['military-science-pack'], n=30, sec=15, packs='RG')
# Bullets hit harder and guns fire faster.
for k, n, key, v in [('physical-projectile-damage', 'Physical projectile damage', 'damage', (10, 10, 20, 20)), ('weapon-shooting-speed', 'Weapon shooting speed', 'speed', (10, 20, 20, 30))]:
    for i, (cost, sec, packs, more) in enumerate([(100, 30, 'R', ['military']), (200, 30, 'RG', L), (300, 60, 'RGM', ['military-science-pack']), (400, 60, 'RGM', [])]):
        bonus = dict(bullet_damage_pct=v[i], turret_damage_pct=v[i]) if key == 'damage' else dict(shooting_speed_pct=v[i])
        t(f'{k}-{i + 1}', f'{n} {i + 1}', more + ([f'{k}-{i}'] if i else []), [], n=cost, sec=sec, packs=packs, **bonus)
t('toolbelt', 'Toolbelt', L, [], n=100, sec=30, packs='RG', inventory_slots=10)
t('electric-energy-distribution-1', 'Electric energy distribution 1', L + ['steel-processing'], ['iron-stick', 'medium-electric-pole', 'big-electric-pole'], n=120, sec=30, packs='RG')
t('automation-2', 'Automation 2', ['automation', 'steel-processing'] + L, ['assembling-machine-2'], n=40, sec=15, packs='RG')
t('advanced-material-processing', 'Advanced material processing', L + ['steel-processing'], ['steel-furnace'], n=75, sec=30, packs='RG')
t('logistics-2', 'Logistics 2', L + ['logistics'], ['fast-transport-belt', 'fast-underground-belt', 'fast-splitter'], n=200, sec=30, packs='RG')
t('engine', 'Engine', L + ['steel-processing'], ['engine-unit'], n=100, sec=15, packs='RG')
t('fluid-handling', 'Fluid handling', ['automation-2', 'engine'], ['storage-tank', 'pump'], n=50, sec=15, packs='RG')
t('oil-gathering', 'Oil gathering', ['fluid-handling'], ['pumpjack'], n=100, sec=30, packs='RG')
t('oil-processing', 'Oil processing', ['oil-gathering'], ['oil-refinery', 'chemical-plant', 'basic-oil-processing', 'solid-fuel-from-petroleum-gas'], {'item': 'crude-oil', 'count': 1})
t('plastics', 'Plastics', ['oil-processing'], ['plastic-bar'], n=200, sec=30, packs='RG')
t('sulfur-processing', 'Sulfur processing', ['oil-processing'], ['sulfur', 'sulfuric-acid'], n=150, sec=30, packs='RG')
t('advanced-circuit', 'Advanced circuit', ['plastics'], ['advanced-circuit'], n=200, sec=15, packs='RG')
t('flammables', 'Flammables', ['oil-processing'], [], n=50, sec=30, packs='RG')
t('battery', 'Battery', ['sulfur-processing'], ['battery'], n=150, sec=30, packs='RG')
t('solar-energy', 'Solar energy', ['steel-processing'] + L, ['solar-panel'], n=250, sec=30, packs='RG')
t('electric-energy-accumulators', 'Electric energy accumulators', ['battery', 'electric-energy-distribution-1'], ['accumulator'], n=150, sec=30, packs='RG')
t('concrete', 'Concrete', ['advanced-material-processing', 'automation-2'], ['concrete', 'refined-concrete', 'iron-stick'], n=250, sec=30, packs='RG')
t('landfill', 'Landfill', L, ['landfill'], n=50, sec=30, packs='RG')
t('railway', 'Railway', ['engine', 'logistics-2'], ['iron-stick', 'rail'], n=75, sec=30, packs='RG')
t('modules', 'Modules', ['advanced-circuit'], [], n=100, sec=30, packs='RG')
for k, n in [('speed', 'Speed'), ('productivity', 'Productivity'), ('efficiency', 'Efficiency')]: t(f'{k}-module', f'{n} module', ['modules'], [f'{k}-module'], n=50, sec=30, packs='RG')
t('bulk-inserter', 'Bulk inserter', ['advanced-circuit', 'fast-inserter', 'logistics-2'], ['bulk-inserter'], n=150, sec=30, packs='RG')
t('inserter-capacity-bonus-1', 'Inserter capacity bonus 1', ['bulk-inserter'], [], n=200, sec=30, packs='RG', bulk_hand=1)
t('inserter-capacity-bonus-2', 'Inserter capacity bonus 2', ['inserter-capacity-bonus-1'], [], n=250, sec=30, packs='RG', hand=1, bulk_hand=1)
t('mining-productivity-1', 'Mining productivity 1', ['advanced-circuit'], [], n=250, sec=60, packs='RG', drill_productivity_pct=10)
t('lab-research-speed', 'Lab research speed 1', ['automation-2'], [], n=100, sec=30, packs='RG', lab_speed_pct=20)
t('lab-research-speed-2', 'Lab research speed 2', ['lab-research-speed'], [], n=200, sec=30, packs='RG', lab_speed_pct=30)
t('chemical-science-pack', 'Chemical science pack', ['advanced-circuit', 'sulfur-processing'], ['chemical-science-pack'], n=75, sec=10, packs='RG')
t('advanced-oil-processing', 'Advanced oil processing', C, ['advanced-oil-processing', 'heavy-oil-cracking', 'light-oil-cracking', 'solid-fuel-from-heavy-oil', 'solid-fuel-from-light-oil'], n=75, sec=30, packs='RGB')
t('lubricant', 'Lubricant', ['advanced-oil-processing'], ['lubricant'], n=50, sec=30, packs='RGB')
t('electric-engine', 'Electric engine', ['lubricant'], ['electric-engine-unit'], n=50, sec=30, packs='RGB')
t('robotics', 'Robotics', ['battery', 'electric-engine'], ['flying-robot-frame'], n=75, sec=30, packs='RGB')
t('low-density-structure', 'Low density structure', ['advanced-material-processing'] + C, ['low-density-structure'], n=300, sec=45, packs='RGB')
t('rocket-fuel', 'Rocket fuel', ['advanced-oil-processing', 'flammables'], ['rocket-fuel'], n=300, sec=45, packs='RGB')
t('processing-unit', 'Processing unit', C, ['processing-unit'], n=300, sec=30, packs='RGB')
t('advanced-material-processing-2', 'Advanced material processing 2', ['advanced-material-processing'] + C, ['electric-furnace'], n=250, sec=30, packs='RGB')
t('electric-energy-distribution-2', 'Electric energy distribution 2', ['electric-energy-distribution-1'] + C, ['substation'], n=100, sec=45, packs='RGB')
for k, n in [('speed', 'Speed'), ('productivity', 'Productivity'), ('efficiency', 'Efficiency')]: t(f'{k}-module-2', f'{n} module 2', [f'{k}-module', 'processing-unit'], [f'{k}-module-2'], n=75, sec=30, packs='RGB')
t('inserter-capacity-bonus-3', 'Inserter capacity bonus 3', ['inserter-capacity-bonus-2'] + C, [], n=250, sec=30, packs='RGB', bulk_hand=1)
t('mining-productivity-2', 'Mining productivity 2', ['mining-productivity-1'] + C, [], n=500, sec=60, packs='RGB', drill_productivity_pct=10)
t('lab-research-speed-3', 'Lab research speed 3', ['lab-research-speed-2'] + C, [], n=250, sec=30, packs='RGB', lab_speed_pct=40)
t('lab-research-speed-4', 'Lab research speed 4', ['lab-research-speed-3'], [], n=500, sec=30, packs='RGB', lab_speed_pct=50)
t('production-science-pack', 'Production science pack', ['advanced-material-processing-2', 'productivity-module', 'railway'], ['production-science-pack'], n=100, sec=30, packs='RGB')
t('utility-science-pack', 'Utility science pack', ['low-density-structure', 'processing-unit', 'robotics'], ['utility-science-pack'], n=100, sec=30, packs='RGB')
t('automation-3', 'Automation 3', ['electric-engine', 'production-science-pack', 'speed-module'], ['assembling-machine-3'], n=150, sec=60, packs='RGBP')
t('logistics-3', 'Logistics 3', ['lubricant', 'production-science-pack'], ['express-transport-belt', 'express-underground-belt', 'express-splitter'], n=300, sec=15, packs='RGBP')
t('lab-research-speed-5', 'Lab research speed 5', ['lab-research-speed-4', 'production-science-pack'], [], n=500, sec=30, packs='RGBP', lab_speed_pct=50)
t('lab-research-speed-6', 'Lab research speed 6', ['lab-research-speed-5', 'utility-science-pack'], [], n=500, sec=30, packs='RGBPY', lab_speed_pct=60)
t('effect-transmission', 'Effect transmission', ['processing-unit', 'production-science-pack'], ['beacon'], n=75, sec=30, packs='RGBP')
t('inserter-capacity-bonus-4', 'Inserter capacity bonus 4', ['inserter-capacity-bonus-3', 'production-science-pack'], [], n=250, sec=30, packs='RGBP', bulk_hand=1)
t('inserter-capacity-bonus-5', 'Inserter capacity bonus 5', ['inserter-capacity-bonus-4'], [], n=300, sec=30, packs='RGBP', bulk_hand=2)
t('inserter-capacity-bonus-6', 'Inserter capacity bonus 6', ['inserter-capacity-bonus-5'], [], n=400, sec=30, packs='RGBP', bulk_hand=2)
t('inserter-capacity-bonus-7', 'Inserter capacity bonus 7', ['inserter-capacity-bonus-6', 'utility-science-pack'], [], n=600, sec=30, packs='RGBPY', hand=1, bulk_hand=2)
for k, n in [('speed', 'Speed'), ('productivity', 'Productivity'), ('efficiency', 'Efficiency')]: t(f'{k}-module-3', f'{n} module 3', [f'{k}-module-2', 'production-science-pack'], [f'{k}-module-3'], n=300, sec=60, packs='RGBP')
t('rocket-silo', 'Rocket silo', ['concrete', 'electric-energy-accumulators', 'productivity-module-3', 'radar', 'rocket-fuel', 'solar-energy', 'speed-module-3', 'utility-science-pack'], ['rocket-silo', 'rocket-part', 'satellite', 'cargo-landing-pad'], n=1000, sec=60, packs='RGBPY')
t('mining-productivity-3', 'Mining productivity 3', ['mining-productivity-2', 'production-science-pack', 'utility-science-pack'], [], n=1000, sec=60, packs='RGBPY', drill_productivity_pct=10)

# ---- defence ----
MIL = ['military-science-pack']; U = ['utility-science-pack']
def levels(id, name, key, first, rows):
    for i, (n, sec, packs, more, v) in enumerate(rows): t(f'{id}-{i + first}', f'{name} {i + first}', more + ([f'{id}-{i + first - 1}'] if i + first > 1 else []), [], n=n, sec=sec, packs=packs, **{k: v for k in key})
t('heavy-armor', 'Heavy armor', ['military', 'steel-processing'], ['heavy-armor'], n=30, sec=30, packs='R')
levels('physical-projectile-damage', 'Physical projectile damage', ['bullet_damage_pct', 'turret_damage_pct'], 5, [(500, 60, 'RGMB', C, 20), (600, 60, 'RGMBY', U, 40)])
levels('weapon-shooting-speed', 'Weapon shooting speed', ['shooting_speed_pct'], 5, [(500, 60, 'RGMB', C, 30), (600, 60, 'RGMBY', U, 40)])
levels('stronger-explosives', 'Stronger explosives', ['grenade_damage_pct'], 1, [(100, 30, 'RG', ['military-2'], 25), (200, 30, 'RGM', MIL, 20)])
t('flamethrower', 'Flamethrower', ['flammables'] + MIL, ['flamethrower-turret'], n=50, sec=30, packs='RGM')
levels('refined-flammables', 'Refined flammables', ['fire_damage_pct'], 1, [(100, 30, 'RGM', ['flamethrower'], 20), (200, 30, 'RGM', [], 20), (300, 60, 'RGMB', C, 20)])
t('laser', 'Laser', ['battery'] + C, [], n=100, sec=30, packs='RGB')
t('laser-turret', 'Laser turret', ['laser'] + MIL, ['laser-turret'], n=150, sec=30, packs='RGMB')
levels('laser-weapons-damage', 'Energy weapons damage', ['laser_damage_pct'], 1, [(100, 30, 'RGMB', ['laser'] + MIL, 20), (200, 30, 'RGMB', [], 20), (300, 60, 'RGMB', [], 30), (400, 60, 'RGMB', [], 40), (500, 60, 'RGMBY', U, 50), (600, 60, 'RGMBY', [], 70)])
levels('laser-shooting-speed', 'Laser shooting speed', ['laser_speed_pct'], 1, [(50, 30, 'RGMB', ['laser'] + MIL, 10), (100, 30, 'RGMB', [], 20), (200, 60, 'RGMB', [], 30), (200, 60, 'RGMB', [], 30), (200, 60, 'RGMBY', U, 40), (350, 60, 'RGMBY', [], 40), (450, 60, 'RGMBY', [], 50)])

# ---- robots ----
RP = ['roboport', 'passive-provider-chest', 'storage-chest']
t('construction-robotics', 'Construction robotics', ['robotics'], ['construction-robot'] + RP, n=100, sec=30, packs='RGB', leave_plans=1)
t('logistic-robotics', 'Logistic robotics', ['robotics'], ['logistic-robot'] + RP, n=250, sec=30, packs='RGB')
t('logistic-system', 'Logistic system', ['logistic-robotics'] + U, ['active-provider-chest', 'buffer-chest', 'requester-chest'], n=500, sec=30, packs='RGBY')
PR = ['production-science-pack']
levels('worker-robots-speed', 'Worker robot speed', ['robot_speed_pct'], 1, [(50, 30, 'RGB', ['robotics'], 35), (100, 30, 'RGB', [], 40), (150, 60, 'RGBY', U, 45), (250, 60, 'RGBY', [], 55), (500, 60, 'RGBPY', PR, 65), (1000, 60, 'RGBPYW', ['rocket-silo'], 65)])
levels('worker-robots-storage', 'Worker robot cargo size', ['robot_cargo'], 1, [(200, 30, 'RGB', ['robotics'], 1), (300, 60, 'RGBP', PR, 1), (450, 60, 'RGBPY', U, 1)])

# ---- enemies and fighting ----
for id, type, n in combat_rules.BODIES: e(id, type, n, n)

# ---- robots' buildings: `supply` and `area` are the sides of a roboport's logistic and construction areas, `rate` what each of its four chargers gives, `slots` for robots and as many again for repair packs ----
for id, _, k in CHESTS: e(id, 'chest', 1, 1, .1, slots=48, logistic=k)
e('roboport', 'roboport', 4, 4, .1, slots=7, supply=50, area=110, power_w=2100000, drain_w=50000, rate=500000, store_kj=100000)

full_rules.add(it, things, r, e, t, T, I, [(x['id'], x['name'], x['color']) for x in I if x.get('fluid')])
# `drops_more`: up to so many more of each, different from rock to rock.
e('dead-tree', 'tree', 1, 1, .5, drops={'wood': 2}); e('huge-rock', 'rock', 3, 3, 3, drops={'stone': 24, 'coal': 24}, drops_more=26)
# The ship the player came in, and pieces of it: they hold a few things, and mining them gives nothing more.
e('crash-ship', 'chest', 5, 4, 2, slots=5); e('crash-debris', 'chest', 2, 2, 1, slots=3)


def dump(L): return '[\n' + ',\n'.join('  ' + json.dumps(x) for x in L) + '\n ]'


character = {'mining_speed_pm': 500, 'walk': 38, 'reach': 10, 'resource_reach_x10': 27, 'inventory_slots': 80}
start = {'iron-plate': 8, 'wood': 1, 'burner-mining-drill': 1, 'stone-furnace': 1, 'pistol': 1, 'firearm-magazine': 10}
out = '{\n "name": "base",\n "start_items": ' + json.dumps(start) + ',\n "character": ' + json.dumps(character) + ',\n "modules": ' + json.dumps(M) + ',\n "combat": ' + json.dumps(combat_rules.combat()) + ',\n "items": ' + dump(I) + ',\n "recipes": ' + dump(R) + ',\n "entities": ' + dump(E) + ',\n "technologies": ' + dump(T) + '\n}\n'
rules = json.loads(out)
ids, made, unlocked = {x['id'] for x in I}, {x['id'] for x in R}, {u for x in T for u in x['unlocks']}
for x in R: assert set(x['ingredients']) | set(x['products']) <= ids, x
for x in T: assert set(x['unlocks']) <= made and set(x['packs']) <= ids and set(x['prereqs']) <= {y['id'] for y in T}, x
for x in R: assert x['enabled'] or x['id'] in unlocked, f"nothing unlocks {x['id']}"
for x in I: assert 'place' not in x or x['place'] in {y['id'] for y in E}, x
open(sys.argv[1], 'w').write(out)
