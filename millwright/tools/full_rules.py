"""The rest of the normal game: trains, circuit networks, nuclear power, vehicles, armor equipment and the heavier weapons.

Called by make_rules.py. Everything here is added after the older lists, so that what older saves count by number keeps its number.
Numbers follow the Factorio wiki. `equip` is a piece for an armor's or vehicle's grid, `vehicle` something that is driven or coupled into a train.
"""


def add(it, things, r, e, t, T, I, fluids):
    tech = {x['id']: x for x in T}
    C, U, MIL, PR = ['chemical-science-pack'], ['utility-science-pack'], ['military-science-pack'], ['production-science-pack']

    # ---- items ----
    things('logistics',
        ('train-stop', 'Train stop', 10), ('rail-signal', 'Rail signal', 50), ('rail-chain-signal', 'Rail chain signal', 50),
        ('arithmetic-combinator', 'Arithmetic combinator', 50), ('decider-combinator', 'Decider combinator', 50), ('selector-combinator', 'Selector combinator', 50), ('constant-combinator', 'Constant combinator', 50),
        ('power-switch', 'Power switch', 10), ('programmable-speaker', 'Programmable speaker', 10), ('display-panel', 'Display panel', 10))
    for id, n, m in [('locomotive', 'Locomotive', 5), ('cargo-wagon', 'Cargo wagon', 5), ('fluid-wagon', 'Fluid wagon', 5), ('artillery-wagon', 'Artillery wagon', 5), ('car', 'Car', 1), ('tank', 'Tank', 1), ('spidertron', 'Spidertron', 1)]:
        it(id, n, m, 'vehicle', '#ffffff', 'logistics', vehicle=VEHICLES[id])
    it('hazard-concrete', 'Hazard concrete', 100, 'concrete', '#c9a72e', 'logistics', tile=140)
    it('refined-hazard-concrete', 'Refined hazard concrete', 100, 'concrete', '#d9b93a', 'logistics', tile=150)
    it('cliff-explosives', 'Cliff explosives', 20, 'grenade', '#c98a3a', 'logistics')
    things('production', ('centrifuge', 'Centrifuge', 50), ('nuclear-reactor', 'Nuclear reactor', 10), ('heat-pipe', 'Heat pipe', 50), ('heat-exchanger', 'Heat exchanger', 50), ('steam-turbine', 'Steam turbine', 10))
    it('uranium-ore', 'Uranium ore', 50, 'ore', '#6fae3c')
    it('uranium-235', 'Uranium-235', 100, 'crystal', '#8cff4a')
    it('uranium-238', 'Uranium-238', 100, 'crystal', '#4c8a3a')
    it('uranium-fuel-cell', 'Uranium fuel cell', 50, 'cell', '#9be04a', fuel_kj=8_000_000, fuel='nuclear', burnt='depleted-uranium-fuel-cell')
    it('depleted-uranium-fuel-cell', 'Depleted uranium fuel cell', 50, 'cell', '#66705a')
    it('nuclear-fuel', 'Nuclear fuel', 1, 'canister', '#7fd03c', fuel_kj=1_210_000)
    it('explosives', 'Explosives', 50, 'dynamite', '#c0392b')
    it('barrel', 'Barrel', 10, 'barrel', '#8a8f94')
    for id, name, color in fluids:
        if id != 'steam': it(f'{id}-barrel', f'{name} barrel', 10, 'barrel', color)
    it('raw-fish', 'Raw fish', 100, 'fish', '#7fb0c4')
    things('combat', ('gate', 'Gate', 50), ('land-mine', 'Land mine', 100), ('artillery-turret', 'Artillery turret', 10))
    for id, n, m, icon, c in [
            ('uranium-rounds-magazine', 'Uranium rounds magazine', 100, 'bullets', '#7bd04a'), ('piercing-shotgun-shell', 'Piercing shotgun shells', 100, 'shells', '#d0a040'),
            ('combat-shotgun', 'Combat shotgun', 5, 'shotgun', '#4a4a48'), ('rocket-launcher', 'Rocket launcher', 5, 'launcher', '#5c6a4a'), ('flamethrower', 'Flamethrower', 5, 'smg', '#a0522d'),
            ('flamethrower-ammo', 'Flamethrower ammo', 100, 'canister', '#c4502a'), ('rocket', 'Rocket', 100, 'missile', '#8f9a5a'), ('explosive-rocket', 'Explosive rocket', 100, 'missile', '#c0392b'), ('atomic-bomb', 'Atomic bomb', 10, 'missile', '#7bd04a'),
            ('cannon-shell', 'Cannon shell', 100, 'shell', '#c8a850'), ('explosive-cannon-shell', 'Explosive cannon shell', 100, 'shell', '#c0392b'), ('uranium-cannon-shell', 'Uranium cannon shell', 100, 'shell', '#7bd04a'), ('explosive-uranium-cannon-shell', 'Explosive uranium cannon shell', 100, 'shell', '#c4d83a'),
            ('artillery-shell', 'Artillery shell', 1, 'shell', '#6d7f93'), ('cluster-grenade', 'Cluster grenade', 100, 'grenade', '#c0392b'), ('poison-capsule', 'Poison capsule', 100, 'capsule', '#5fae4a'), ('slowdown-capsule', 'Slowdown capsule', 100, 'capsule', '#d8c23a'),
            ('defender-capsule', 'Defender capsule', 100, 'capsule', '#9aa0a6'), ('distractor-capsule', 'Distractor capsule', 100, 'capsule', '#3a8fd0'), ('destroyer-capsule', 'Destroyer capsule', 100, 'capsule', '#a04fc4')]:
        it(id, n, m, icon, c, 'combat')
    for id, n, inv, w, h, c in [('modular-armor', 'Modular armor', 10, 5, 5, '#7d8894'), ('power-armor', 'Power armor', 20, 6, 8, '#4a6a9a'), ('power-armor-mk2', 'Power armor MK2', 30, 10, 10, '#8a3a3a')]:
        it(id, n, 1, 'armor', c, 'combat', grid=[w, h], inventory=inv)
    for id, n, w, h, c, k in EQUIPMENT: it(id, n, 20, 'equipment', c, 'combat', equip=dict(w=w, h=h, **k))

    # ---- recipes ----
    r('locomotive', 4, {'electronic-circuit': 10, 'engine-unit': 20, 'steel-plate': 30}); r('cargo-wagon', 1, {'iron-gear-wheel': 10, 'iron-plate': 20, 'steel-plate': 20})
    r('fluid-wagon', 1.5, {'iron-gear-wheel': 10, 'pipe': 8, 'steel-plate': 16, 'storage-tank': 1}); r('artillery-wagon', 4, {'advanced-circuit': 20, 'engine-unit': 64, 'iron-gear-wheel': 10, 'pipe': 16, 'steel-plate': 40})
    r('train-stop', .5, {'electronic-circuit': 5, 'iron-plate': 6, 'iron-stick': 6, 'steel-plate': 3}); r('rail-signal', .5, {'electronic-circuit': 1, 'iron-plate': 5}); r('rail-chain-signal', .5, {'electronic-circuit': 1, 'iron-plate': 5})
    r('car', 2, {'engine-unit': 8, 'iron-plate': 20, 'steel-plate': 5}); r('tank', 5, {'advanced-circuit': 10, 'engine-unit': 32, 'iron-gear-wheel': 15, 'steel-plate': 50})
    r('spidertron', 10, {'efficiency-module-3': 2, 'exoskeleton-equipment': 4, 'fission-reactor-equipment': 2, 'low-density-structure': 150, 'processing-unit': 16, 'radar': 2, 'raw-fish': 1, 'rocket-launcher': 4})
    r('arithmetic-combinator', .5, {'copper-cable': 5, 'electronic-circuit': 5}); r('decider-combinator', .5, {'copper-cable': 5, 'electronic-circuit': 5}); r('selector-combinator', .5, {'advanced-circuit': 2, 'decider-combinator': 5}); r('constant-combinator', .5, {'copper-cable': 5, 'electronic-circuit': 2})
    r('power-switch', 2, {'copper-cable': 5, 'electronic-circuit': 2, 'iron-plate': 5}); r('programmable-speaker', 2, {'copper-cable': 5, 'electronic-circuit': 4, 'iron-plate': 3, 'iron-stick': 4}); r('display-panel', .5, {'electronic-circuit': 1, 'iron-plate': 1})
    r('hazard-concrete', .25, {'concrete': 10}, 10); r('refined-hazard-concrete', .25, {'refined-concrete': 10}, 10); r('cliff-explosives', 8, {'barrel': 1, 'explosives': 10, 'grenade': 1})
    r('centrifuge', 4, {'advanced-circuit': 100, 'concrete': 100, 'iron-gear-wheel': 100, 'steel-plate': 50}); r('nuclear-reactor', 8, {'advanced-circuit': 500, 'concrete': 500, 'copper-plate': 500, 'steel-plate': 500})
    r('heat-pipe', 1, {'copper-plate': 20, 'steel-plate': 10}); r('heat-exchanger', 3, {'copper-plate': 100, 'pipe': 10, 'steel-plate': 10}); r('steam-turbine', 3, {'copper-plate': 50, 'iron-gear-wheel': 50, 'pipe': 20})
    # `chances` gives, in ten-thousandths, how often a product comes out.
    r('uranium-processing', 12, {'uranium-ore': 10}, {'uranium-235': 1, 'uranium-238': 1}, 'centrifuge', name='Uranium processing', prod=True, main='uranium-238', chances={'uranium-235': 70, 'uranium-238': 9930})
    r('kovarex-enrichment-process', 60, {'uranium-235': 40, 'uranium-238': 5}, {'uranium-235': 41, 'uranium-238': 2}, 'centrifuge', name='Kovarex enrichment process', prod=True, main='uranium-235')
    r('nuclear-fuel-reprocessing', 60, {'depleted-uranium-fuel-cell': 5}, {'uranium-238': 3}, 'centrifuge', name='Nuclear fuel reprocessing', prod=True)
    r('uranium-fuel-cell', 10, {'iron-plate': 10, 'uranium-235': 1, 'uranium-238': 19}, 10, prod=True); r('nuclear-fuel', 90, {'rocket-fuel': 1, 'uranium-235': 1}, cat='centrifuge', prod=True)
    r('coal-liquefaction', 5, {'coal': 10, 'heavy-oil': 25, 'steam': 50}, {'heavy-oil': 90, 'light-oil': 20, 'petroleum-gas': 10}, 'oil', name='Coal liquefaction', prod=True, boxes={'heavy-oil': 0, 'steam': 1, 'light-oil': 1, 'petroleum-gas': 2})
    r('explosives', 4, {'coal': 1, 'sulfur': 1, 'water': 10}, 2, 'chem', prod=True); r('barrel', 1, {'steel-plate': 1})
    for id, name, _ in fluids:
        if id == 'steam': continue
        r(f'{id}-barrel', .2, {'barrel': 1, id: 50}, cat='mix', name=f'Fill {name.lower()} barrel'); r(f'empty-{id}-barrel', .2, {f'{id}-barrel': 1}, {id: 50, 'barrel': 1}, 'mix', name=f'Empty {name.lower()} barrel')
    r('gate', .5, {'electronic-circuit': 2, 'steel-plate': 2, 'stone-wall': 1}); r('land-mine', 5, {'explosives': 2, 'steel-plate': 1}, 4); r('artillery-turret', 40, {'advanced-circuit': 20, 'concrete': 60, 'iron-gear-wheel': 40, 'steel-plate': 60})
    r('uranium-rounds-magazine', 10, {'piercing-rounds-magazine': 1, 'uranium-238': 1}); r('piercing-shotgun-shell', 8, {'copper-plate': 5, 'shotgun-shell': 2, 'steel-plate': 2}); r('combat-shotgun', 10, {'copper-plate': 10, 'iron-gear-wheel': 5, 'steel-plate': 15, 'wood': 10})
    r('rocket-launcher', 10, {'electronic-circuit': 5, 'iron-gear-wheel': 5, 'iron-plate': 5}); r('flamethrower', 10, {'iron-gear-wheel': 10, 'steel-plate': 5}); r('flamethrower-ammo', 6, {'crude-oil': 100, 'steel-plate': 5}, cat='chem')
    r('rocket', 4, {'explosives': 1, 'iron-plate': 2}); r('explosive-rocket', 8, {'explosives': 2, 'rocket': 1}); r('atomic-bomb', 50, {'explosives': 10, 'processing-unit': 10, 'uranium-235': 30})
    r('cannon-shell', 8, {'explosives': 1, 'plastic-bar': 2, 'steel-plate': 2}); r('explosive-cannon-shell', 8, {'explosives': 2, 'plastic-bar': 2, 'steel-plate': 2}); r('uranium-cannon-shell', 12, {'cannon-shell': 1, 'uranium-238': 1}); r('explosive-uranium-cannon-shell', 12, {'explosive-cannon-shell': 1, 'uranium-238': 1})
    r('artillery-shell', 15, {'explosive-cannon-shell': 4, 'explosives': 8, 'radar': 1}); r('cluster-grenade', 8, {'explosives': 5, 'grenade': 7, 'steel-plate': 5})
    r('poison-capsule', 8, {'coal': 10, 'electronic-circuit': 3, 'steel-plate': 3}); r('slowdown-capsule', 8, {'coal': 5, 'electronic-circuit': 2, 'steel-plate': 2})
    r('defender-capsule', 8, {'electronic-circuit': 3, 'iron-gear-wheel': 3, 'piercing-rounds-magazine': 3}); r('distractor-capsule', 15, {'advanced-circuit': 3, 'defender-capsule': 4}); r('destroyer-capsule', 15, {'distractor-capsule': 4, 'speed-module': 1})
    r('modular-armor', 15, {'steel-plate': 50, 'advanced-circuit': 30}); r('power-armor', 20, {'steel-plate': 40, 'processing-unit': 40, 'electric-engine-unit': 20}); r('power-armor-mk2', 25, {'processing-unit': 60, 'electric-engine-unit': 40, 'low-density-structure': 30, 'speed-module-2': 25, 'efficiency-module-2': 25})
    r('solar-panel-equipment', 10, {'advanced-circuit': 2, 'solar-panel': 1, 'steel-plate': 5}); r('fission-reactor-equipment', 10, {'low-density-structure': 50, 'processing-unit': 200, 'uranium-fuel-cell': 4})
    r('battery-equipment', 10, {'battery': 5, 'steel-plate': 10}); r('battery-mk2-equipment', 10, {'battery-equipment': 10, 'low-density-structure': 5, 'processing-unit': 15}); r('belt-immunity-equipment', 10, {'advanced-circuit': 5, 'steel-plate': 10})
    r('exoskeleton-equipment', 10, {'electric-engine-unit': 30, 'processing-unit': 10, 'steel-plate': 20}); r('night-vision-equipment', 10, {'advanced-circuit': 5, 'steel-plate': 10})
    r('personal-roboport-equipment', 10, {'advanced-circuit': 10, 'battery': 45, 'iron-gear-wheel': 40, 'steel-plate': 20}); r('personal-roboport-mk2-equipment', 20, {'low-density-structure': 20, 'personal-roboport-equipment': 5, 'processing-unit': 100})
    r('energy-shield-equipment', 10, {'advanced-circuit': 5, 'steel-plate': 10}); r('energy-shield-mk2-equipment', 10, {'energy-shield-equipment': 10, 'low-density-structure': 5, 'processing-unit': 5})
    r('personal-laser-defense-equipment', 10, {'laser-turret': 5, 'low-density-structure': 5, 'processing-unit': 20}); r('discharge-defense-equipment', 10, {'laser-turret': 10, 'processing-unit': 5, 'steel-plate': 20})

    # ---- what stands in the world. Rails, vehicles and wires have files of their own in the program ----
    e('train-stop', 'train_stop', 2, 2, .2); e('rail-signal', 'signal', 1, 1, .1); e('rail-chain-signal', 'chain_signal', 1, 1, .1)
    for k in ('arithmetic', 'decider', 'selector'): e(f'{k}-combinator', 'combinator', 1, 2, .1, power_w=1000)
    e('constant-combinator', 'combinator', 1, 1, .1); e('power-switch', 'switch', 2, 2, .2, wire_x10=90); e('programmable-speaker', 'speaker', 1, 1, .1, power_w=2000); e('display-panel', 'panel', 1, 1, .2)
    e('centrifuge', 'assembler', 3, 3, .1, speed_pm=1000, power_w=350000, drain_w=11600, modules=2, crafts=['centrifuge'])
    # A reactor gives `power_w` of heat for each fuel cell's worth, and as much again for every running neighbour.
    e('nuclear-reactor', 'reactor', 5, 5, .5, power_w=40_000_000); e('heat-pipe', 'heat_pipe', 1, 1, .1); e('heat-exchanger', 'exchanger', 3, 2, .1, fluid=200, power_w=10_000_000); e('steam-turbine', 'turbine', 3, 5, .3, fluid=200, power_w=5_820_000)
    e('gate', 'gate', 1, 1, .1); e('land-mine', 'mine', 1, 1, .5); e('artillery-turret', 'artillery', 3, 3, .5)
    e('cliff', 'cliff', 2, 2, 0)
    e('rail', 'rail', 2, 2, .2)

    # ---- technologies ----
    def more(id, unlock=(), **bonus): tech[id]['unlocks'] += list(unlock); tech[id]['bonus'].update(bonus)
    barrels = [x for f in fluids if f[0] != 'steam' for x in (f'{f[0]}-barrel', f'empty-{f[0]}-barrel')]
    more('fluid-handling', ['barrel'] + barrels); more('railway', ['locomotive', 'cargo-wagon']); more('concrete', ['hazard-concrete', 'refined-hazard-concrete']); more('flamethrower', ['flamethrower', 'flamethrower-ammo'])
    # Shots of each kind gain by their own share: see the tables on the wiki's research pages.
    for i, v in [(1, 10), (2, 10), (3, 20), (4, 20), (5, 20), (6, 40)]: more(f'physical-projectile-damage-{i}', shotgun_damage_pct=v)
    more('physical-projectile-damage-5', cannon_damage_pct=90); more('physical-projectile-damage-6', cannon_damage_pct=130)
    for i, v in [(1, 10), (2, 20), (3, 20), (4, 30), (5, 40), (6, 40)]: more(f'weapon-shooting-speed-{i}', shotgun_speed_pct=v)
    for i, v in [(3, 50), (4, 70), (5, 90), (6, 130)]: more(f'weapon-shooting-speed-{i}', rocket_speed_pct=v)
    more('weapon-shooting-speed-5', cannon_speed_pct=80); more('weapon-shooting-speed-6', cannon_speed_pct=150)
    more('laser-weapons-damage-5', destroyer_damage_pct=40); more('laser-weapons-damage-6', destroyer_damage_pct=60, discharge_damage_pct=70)
    more('stronger-explosives-2', mine_damage_pct=20)
    def levels(id, name, first, rows):
        for i, (n, sec, packs, pre, bonus) in enumerate(rows): t(f'{id}-{i + first}', f'{name} {i + first}', pre + ([f'{id}-{i + first - 1}'] if i + first > 1 else []), [], n=n, sec=sec, packs=packs, **bonus)
    def endless(id, name, level, pre, sec, packs, grow, **bonus):
        """A technology without a last level. Level L, the first being `level`, costs a * b^k + c * k + d packs of each kind, where k = L - level and grow = [a, b, c, d]."""
        t(f'{id}-{level}', name, pre + ([f'{id}-{level - 1}'] if level > 1 else []), [], n=grow[0] + grow[3], sec=sec, packs=packs, **bonus); T[-1].update(level=level, grow=grow)
    W = ['space-science-pack']; twice = [1000, 2, 0, 0]
    t('space-science-pack', 'Space science pack', ['rocket-silo'], [], {'item': 'satellite', 'count': 1, 'launched': True})
    levels('stronger-explosives', 'Stronger explosives', 3, [(300, 60, 'RGMB', C, dict(grenade_damage_pct=20, mine_damage_pct=20, rocket_damage_pct=30)), (400, 60, 'RGMBY', U, dict(grenade_damage_pct=20, mine_damage_pct=20, rocket_damage_pct=40)), (500, 60, 'RGMBY', [], dict(grenade_damage_pct=20, mine_damage_pct=20, rocket_damage_pct=50)), (600, 60, 'RGMBY', [], dict(grenade_damage_pct=20, mine_damage_pct=20, rocket_damage_pct=60))])
    levels('refined-flammables', 'Refined flammables', 4, [(400, 60, 'RGMBY', U, dict(fire_damage_pct=30)), (500, 60, 'RGMBY', [], dict(fire_damage_pct=30)), (600, 60, 'RGMBY', [], dict(fire_damage_pct=40))])
    levels('braking-force', 'Braking force', 1, [(n, sec, packs, pre, dict(braking_pct=v)) for n, sec, packs, pre, v in [(100, 30, 'RGB', C + ['railway'], 10), (200, 30, 'RGB', [], 15), (250, 30, 'RGBP', PR, 15), (350, 30, 'RGBP', [], 15), (450, 35, 'RGBP', [], 15), (550, 45, 'RGBPY', U, 15), (650, 60, 'RGBPY', [], 15)]])
    # Rail, circuits
    t('automated-rail-transportation', 'Automated rail transportation', ['railway'], ['train-stop', 'rail-signal', 'rail-chain-signal'], n=200, sec=30, packs='RG')
    t('fluid-wagon', 'Fluid wagon', ['fluid-handling', 'railway'], ['fluid-wagon'], n=200, sec=30, packs='RG')
    t('circuit-network', 'Circuit network', ['logistic-science-pack'], ['arithmetic-combinator', 'constant-combinator', 'decider-combinator', 'display-panel', 'iron-stick', 'power-switch', 'programmable-speaker'], n=100, sec=15, packs='RG')
    t('advanced-combinators', 'Advanced combinators', C + ['circuit-network'], ['selector-combinator'], n=50, sec=30, packs='RGB')
    # Explosives, vehicles, nuclear power
    t('explosives', 'Explosives', ['sulfur-processing'], ['explosives'], n=100, sec=15, packs='RG')
    t('cliff-explosives', 'Cliff explosives', ['explosives', 'military-2'], ['cliff-explosives'], n=200, sec=15, packs='RG')
    t('automobilism', 'Automobilism', ['engine', 'logistics-2'], ['car'], n=100, sec=30, packs='RG')
    t('coal-liquefaction', 'Coal liquefaction', ['advanced-oil-processing'] + PR, ['coal-liquefaction'], n=200, sec=30, packs='RGBP')
    t('uranium-mining', 'Uranium mining', C + ['concrete'], [], n=100, sec=30, packs='RGB', acid_mining=1)
    t('uranium-processing', 'Uranium processing', ['uranium-mining'], ['centrifuge', 'uranium-processing'], {'item': 'uranium-ore', 'count': 1})
    t('nuclear-power', 'Nuclear power', ['uranium-processing'], ['heat-exchanger', 'heat-pipe', 'nuclear-reactor', 'steam-turbine', 'uranium-fuel-cell'], n=800, sec=30, packs='RGB')
    t('nuclear-fuel-reprocessing', 'Nuclear fuel reprocessing', ['nuclear-power'] + PR, ['nuclear-fuel-reprocessing'], n=50, sec=30, packs='RGBP')
    t('kovarex-enrichment-process', 'Kovarex enrichment process', PR + ['rocket-fuel', 'uranium-processing'], ['kovarex-enrichment-process', 'nuclear-fuel'], n=1500, sec=30, packs='RGBP')
    # Weapons
    t('gate', 'Gate', ['military-2', 'stone-wall'], ['gate'], n=100, sec=30, packs='RG')
    t('land-mine', 'Land mines', ['explosives'] + MIL, ['land-mine'], n=100, sec=30, packs='RGM')
    t('military-3', 'Military 3', C + MIL, ['combat-shotgun', 'poison-capsule', 'slowdown-capsule'], n=100, sec=30, packs='RGMB')
    t('military-4', 'Military 4', ['explosives', 'military-3'] + U, ['cluster-grenade', 'piercing-shotgun-shell'], n=150, sec=45, packs='RGMBY')
    t('rocketry', 'Rocketry', ['explosives', 'flammables'] + MIL, ['rocket', 'rocket-launcher'], n=120, sec=15, packs='RGM')
    t('explosive-rocketry', 'Explosive rocketry', ['military-3', 'rocketry'], ['explosive-rocket'], n=100, sec=30, packs='RGMB')
    t('tank', 'Tank', ['automobilism', 'explosives', 'military-3'], ['cannon-shell', 'explosive-cannon-shell', 'tank'], n=250, sec=30, packs='RGMB')
    t('uranium-ammo', 'Uranium ammo', ['military-4', 'tank', 'uranium-processing'], ['explosive-uranium-cannon-shell', 'uranium-cannon-shell', 'uranium-rounds-magazine'], n=1000, sec=45, packs='RGMBY')
    t('atomic-bomb', 'Atomic bomb', ['kovarex-enrichment-process', 'military-4', 'rocketry'], ['atomic-bomb'], n=5000, sec=45, packs='RGMBPY')
    t('artillery', 'Artillery', ['concrete', 'military-4', 'radar', 'tank'], ['artillery-shell', 'artillery-turret', 'artillery-wagon'], n=2000, sec=30, packs='RGMBY')
    t('defender', 'Defender', MIL, ['defender-capsule'], n=100, sec=30, packs='RGM', followers=5)
    t('distractor', 'Distractor', ['defender', 'laser', 'military-3'], ['distractor-capsule'], n=200, sec=30, packs='RGMB')
    t('destroyer', 'Destroyer', ['distractor', 'military-4', 'speed-module'], ['destroyer-capsule'], n=300, sec=30, packs='RGMBY')
    levels('follower-robot-count', 'Follower robot count', 1, [(100, 30, 'RGM', ['defender'], dict(followers=5)), (200, 30, 'RGM', [], dict(followers=10)), (300, 30, 'RGMB', C, dict(followers=10)), (400, 30, 'RGMBY', U, dict(followers=20))])
    # Armor and what goes in it
    t('modular-armor', 'Modular armor', ['advanced-circuit', 'heavy-armor'], ['modular-armor'], n=100, sec=30, packs='RG')
    t('solar-panel-equipment', 'Portable solar panel', ['modular-armor', 'solar-energy'], ['solar-panel-equipment'], n=100, sec=15, packs='RG')
    SP = ['solar-panel-equipment']
    t('battery-equipment', 'Personal battery', ['battery'] + SP, ['battery-equipment'], n=50, sec=15, packs='RG'); t('belt-immunity-equipment', 'Belt immunity equipment', SP, ['belt-immunity-equipment'], n=50, sec=15, packs='RG'); t('night-vision-equipment', 'Nightvision equipment', SP, ['night-vision-equipment'], n=50, sec=15, packs='RG')
    t('energy-shield-equipment', 'Energy shield equipment', MIL + SP, ['energy-shield-equipment'], n=150, sec=15, packs='RGM')
    t('power-armor', 'Power armor', ['electric-engine', 'modular-armor', 'processing-unit'], ['power-armor'], n=200, sec=30, packs='RGB')
    t('exoskeleton-equipment', 'Exoskeleton equipment', ['electric-engine', 'processing-unit'] + SP, ['exoskeleton-equipment'], n=50, sec=30, packs='RGB')
    t('personal-roboport-equipment', 'Personal roboport', ['construction-robotics'] + SP, ['personal-roboport-equipment'], n=50, sec=30, packs='RGB')
    t('battery-mk2-equipment', 'Personal battery MK2', ['battery-equipment', 'low-density-structure', 'power-armor'], ['battery-mk2-equipment'], n=100, sec=30, packs='RGB')
    t('energy-shield-mk2-equipment', 'Energy shield MK2 equipment', ['energy-shield-equipment', 'low-density-structure', 'military-3', 'power-armor'], ['energy-shield-mk2-equipment'], n=200, sec=30, packs='RGMB')
    t('personal-laser-defense-equipment', 'Personal laser defense', ['laser-turret', 'low-density-structure', 'military-3', 'power-armor'] + SP, ['personal-laser-defense-equipment'], n=100, sec=30, packs='RGMB')
    t('discharge-defense-equipment', 'Discharge defense', ['laser-turret', 'military-3', 'power-armor'] + SP, ['discharge-defense-equipment'], n=100, sec=30, packs='RGMB')
    t('fission-reactor-equipment', 'Portable fission reactor', MIL + ['nuclear-power', 'power-armor'] + U, ['fission-reactor-equipment'], n=200, sec=30, packs='RGMBY')
    t('personal-roboport-mk2-equipment', 'Personal roboport MK2', ['personal-roboport-equipment'] + U, ['personal-roboport-mk2-equipment'], n=250, sec=30, packs='RGBY')
    t('power-armor-mk2', 'Power armor MK2', ['efficiency-module-2', 'military-4', 'power-armor', 'speed-module-2'], ['power-armor-mk2'], n=400, sec=30, packs='RGMBY')
    t('spidertron', 'Spidertron', ['efficiency-module-3', 'exoskeleton-equipment', 'fission-reactor-equipment', 'military-4', 'radar', 'rocketry'], ['spidertron'], n=2500, sec=30, packs='RGMBPY')
    # Without end
    endless('mining-productivity', 'Mining productivity', 4, W, 60, 'RGBPYW', [0, 1, 2500, 2500], drill_productivity_pct=10)
    endless('physical-projectile-damage', 'Physical projectile damage', 7, W, 60, 'RGMBYW', twice, bullet_damage_pct=40, turret_damage_pct=70, shotgun_damage_pct=40, cannon_damage_pct=100)
    endless('stronger-explosives', 'Stronger explosives', 7, W, 60, 'RGMBYW', twice, grenade_damage_pct=20, mine_damage_pct=20, rocket_damage_pct=50)
    endless('refined-flammables', 'Refined flammables', 7, W, 60, 'RGMBYW', twice, fire_damage_pct=20)
    endless('laser-weapons-damage', 'Energy weapons damage', 7, W, 60, 'RGMBYW', twice, laser_damage_pct=70, destroyer_damage_pct=30, discharge_damage_pct=70)
    endless('follower-robot-count', 'Follower robot count', 5, W, 30, 'RGMBPYW', [0, 1, 1000, 1000], followers=25)
    endless('artillery-shell-range', 'Artillery shell range', 1, ['artillery'] + W, 60, 'RGMBYW', [2000, 2, 0, 0], artillery_range_pct=30)
    endless('artillery-shell-speed', 'Artillery shell shooting speed', 1, ['artillery'] + W, 60, 'RGMBYW', [1000, 3, 0, 1000], artillery_speed_pct=100)
    robot = next(x for x in T if x['id'] == 'worker-robots-speed-6'); robot.update(name='Worker robot speed', level=6, grow=twice, prereqs=['worker-robots-speed-5'] + W)


# `weight` in kilograms as the wiki gives it, `power_w` of its engine, `slots` it carries, `grid` for equipment. Lengths of wagons are in rails.
ARMOR = {'acid': [3, 20], 'explosion': [15, 30], 'fire': [15, 50], 'impact': [50, 60], 'physical': [15, 30]}
VEHICLES = {
    'locomotive': dict(type='locomotive', health=1000, weight=2000, power_w=600000, fuel_slots=3, resist=ARMOR), 'cargo-wagon': dict(type='cargo', health=600, weight=1000, slots=40, resist=ARMOR), 'fluid-wagon': dict(type='fluid', health=600, weight=1000, fluid=50000, resist=ARMOR), 'artillery-wagon': dict(type='artillery', health=600, weight=4000, slots=1, resist={**ARMOR, 'impact': [50, 50]}),
    'car': dict(type='car', health=450, weight=700, power_w=150000, slots=80, fuel_slots=1, mine_ms=400, resist={'acid': [0, 20], 'fire': [0, 50], 'impact': [50, 30]}), 'tank': dict(type='tank', health=2000, weight=20000, power_w=600000, slots=80, fuel_slots=2, grid=[6, 8], mine_ms=500, resist={'acid': [0, 70], 'explosion': [15, 70], 'fire': [15, 60], 'impact': [50, 80], 'physical': [15, 60]}), 'spidertron': dict(type='spider', health=3000, weight=1, slots=80, grid=[10, 6], mine_ms=1000, resist={'acid': [0, 70], 'electric': [0, 70], 'explosion': [20, 75], 'fire': [15, 60], 'impact': [50, 80], 'laser': [0, 70], 'physical': [15, 60]}),
}
# Item, name, width and height in the grid, colour, and what it does: `makes_w` gives power, `store_kj` holds it, `use_w` is what it draws.
EQUIPMENT = [
    ('solar-panel-equipment', 'Portable solar panel', 1, 1, '#3a5f9a', dict(type='solar', makes_w=30000)), ('fission-reactor-equipment', 'Portable fission reactor', 4, 4, '#6fae3c', dict(type='reactor', makes_w=750000)),
    ('battery-equipment', 'Personal battery', 1, 2, '#c7772e', dict(type='battery', store_kj=20000)), ('battery-mk2-equipment', 'Personal battery MK2', 1, 2, '#d8453a', dict(type='battery', store_kj=100000)),
    ('belt-immunity-equipment', 'Belt immunity equipment', 1, 1, '#d9c832', dict(type='belt', use_w=100000, store_kj=100)), ('exoskeleton-equipment', 'Exoskeleton', 2, 4, '#8a8f94', dict(type='legs', use_w=200000, store_kj=56, walk_pct=30)), ('night-vision-equipment', 'Nightvision', 2, 2, '#3f9e4d', dict(type='night', use_w=10000, store_kj=120)),
    ('personal-roboport-equipment', 'Personal roboport', 2, 2, '#b9a04a', dict(type='roboport', use_w=2000000, store_kj=35000, robots=10, chargers=2, area=30)), ('personal-roboport-mk2-equipment', 'Personal roboport MK2', 2, 2, '#d0703a', dict(type='roboport', use_w=4000000, store_kj=35000, robots=25, chargers=4, area=40)),
    ('energy-shield-equipment', 'Energy shield', 2, 2, '#3a8fd0', dict(type='shield', use_w=240000, store_kj=120, shield=50, point_j=20000)), ('energy-shield-mk2-equipment', 'Energy shield MK2', 2, 2, '#7a4fc4', dict(type='shield', use_w=360000, store_kj=180, shield=150, point_j=30000)),
    ('personal-laser-defense-equipment', 'Personal laser defense', 2, 2, '#d05050', dict(type='laser', use_w=75000, store_kj=220, damage=10, range=15, per_minute=90, shot_kj=50)), ('discharge-defense-equipment', 'Discharge defense', 2, 2, '#50c0d0', dict(type='discharge', use_w=800000, store_kj=4040, damage=100, range=10, per_minute=24)),
]
