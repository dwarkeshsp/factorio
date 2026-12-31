# Weapons and enemies, against the wiki

The base game, version 2.0, page by page. "Same" with `none` means that the number or rule was read in the code or data and agrees, but no test shows it; "elsewhere" is covered by another list.

Shared checks: item stack sizes, health, sizes and resistances are compared with the wiki by `test_every_item_is_here_with_its_numbers`, recipes by `test_every_recipe_matches`, and research cost, packs, needs and unlocks by `test_every_technology_matches` (all in python/tests/test_rules.py). They do not check what a research adds.

## Weapons and Damage

| What | State | Test or where |
|---|---|---|
| Resistances: flat part, then percent, with the soft floor when the flat part is larger | same | armour_follows_the_formula |
| Damage kinds: physical, explosion, fire, acid, laser, electric, poison, impact | same | test_every_item_is_here_with_its_numbers |
| Space shoots at the enemy nearest the pointer, Shift and Space shoots exactly there | same | a_gun_aimed_exactly_shoots_the_players_own_things |
| Next gun by key | same (C or Tab) | none, src/ui.rs |
| Research adds to the right guns only | same (apart from the bonus rows below) | guns_do_what_their_research_adds_and_no_other |
| Damaged buildings stay damaged as items | same | a_damaged_building_stays_damaged_when_picked_up_stored_and_placed_again |
| Bullets and fire kill fish, shot does not | same | bullets_and_burning_fuel_kill_fish_and_shot_does_not |

## Gun pages: Pistol, Submachine gun, Shotgun, Combat shotgun, Rocket launcher, Flamethrower

| What | State | Test or where |
|---|---|---|
| Pistol and submachine gun range and rate of fire | same | none, tools/combat_rules.py |
| Shotgun 1 shot a second, combat shotgun 2 a second and 1.2 times damage (2.0; the 2.1 numbers are higher) | same | shotguns_are_those_of_version_two, a_shotgun_hits_hard_up_close_and_takes_only_shells |
| Shooting slows the player, by the gun | simplified (the wiki says so but gives no amounts; those here are from memory) | shooting_slows_the_player_by_the_gun |
| Rocket launcher range and rate | same | a_rocket_does_two_hundred_to_one_and_an_explosive_one_a_hundred_to_all |
| Flamethrower: a canister lasts 100 ticks and sets a forest on fire | same | a_flamethrower_empties_a_canister_in_a_hundred_ticks_and_burns_a_forest |
| Flamethrower: damage of the stream itself | same | none, src/weapons.rs |
| Flamethrower: stream hurts the player's own buildings | simplified (only the fire left on the ground does) | none, src/weapons.rs |
| Flamethrower: fire spreads wider the longer it sprays | same | none, src/weapons.rs |
| Vehicle guns | elsewhere | |
| Tank flamethrower sets nothing alight | same | the_flamethrower_of_a_tank_sets_nothing_alight |
| Blasts hurt a vehicle once, driven or not | same | a_blast_hurts_a_vehicle_once_whether_or_not_somebody_drives_it |

## Ammunition pages: Firearm, Piercing and Uranium magazines, Shotgun shells, Rockets, Atomic bomb, Cannon shells, Flamethrower ammo

| What | State | Test or where |
|---|---|---|
| Magazines 5, 8 and 24 damage, 10 shots each | same | a_turret_uses_ten_shots_a_magazine_and_kills_small_biters (plain magazine), others none, tools/combat_rules.py |
| Shotgun shells 12 pellets of 8, piercing 16 pellets of 8 (2.0) | same | shotguns_are_those_of_version_two |
| Shot hits the player's own walls, cannon shells pass over them | same | a_shell_passes_over_the_players_own_walls_but_shot_does_not |
| Rocket 200 to one target | same | a_rocket_does_two_hundred_to_one_and_an_explosive_one_a_hundred_to_all |
| Explosive rocket 50 and 100 around it within 6.5 | same | a_rocket_does_two_hundred_to_one_and_an_explosive_one_a_hundred_to_all |
| Atomic bomb: direct hit, inner and outer blast, 1.5 times range, slow rocket | same | an_atomic_bomb_leaves_nothing_within_reach |
| Atomic bomb: cliffs within 12 gone, lasting scorch mark | same | none, src/ordnance.rs |
| Atomic bomb: burnt ground that takes in less smog, floors gone, landfill there cannot be dug out | same | an_atomic_bomb_leaves_burnt_ground |
| Cannon shells: damage and going on through what they kill | same | a_shell_goes_on_through_what_it_kills_until_its_force_is_spent |

## Capsules: Grenade, Cluster grenade, Poison, Slowdown, Cliff explosives

| What | State | Test or where |
|---|---|---|
| Capsules, explosives and fish are used with the right button, repair packs with the left | same | a_grenade_goes_with_the_right_button_and_a_body_opens_with_the_left |
| Grenade 35 within 6.5, range 15 | same | an_explosion_hurts_all_around_it_and_can_spare_what_is_the_players |
| Cluster grenade bursts into seven | same | a_cluster_grenade_bursts_into_seven |
| Poison cloud radius 11, 20 seconds, spares nests, machines and robots | same | poison_kills_what_lives_over_twenty_seconds_and_leaves_nests_and_machines |
| Poison spares vehicles and whoever sits in them | same | poison_harms_neither_vehicles_nor_who_sits_in_them |
| Holding the button goes on throwing | same | holding_the_right_button_goes_on_throwing |
| Alt+Y takes the discharge remote | same | alt_y_takes_the_discharge_remote |
| Slowdown to a quarter of the pace, radius 9, 30 seconds | same | slowed_creatures_walk_at_a_quarter_of_their_pace_for_half_a_minute |
| Cliff explosives: range 10, 2 a second, radius 1.5, only on cliffs, nothing else hurt | same | cliffs_stand_in_lines_away_from_the_start_and_explosives_clear_them |
| Robots clear marked cliffs, once researched, using explosives from the network | same | robots_blow_up_cliffs_catch_fish_and_dig_out_landfill |

## Combat robot capsules: Defender, Distractor, Destroyer

| What | State | Test or where |
|---|---|---|
| Defender: follows, counts to the limit, damage, health, time | same | defenders_follow_and_fight_up_to_the_limit_for_their_time |
| Distractor: three at once, stay put, draw enemies | same | distractors_stay_three_together_and_draw_worms |
| Destroyer: five at once, follow | same | destroyers_come_five_at_a_time |
| Destroyer: damage from energy weapons research | same | energy_weapons_research_counts_for_each_kind_by_its_own_share |
| Icon with the number of followers beside the quickbar, with a list | same | none, src/combat_view.rs |

## Artillery, Artillery turret, Artillery shell, Artillery targeting remote

| What | State | Test or where |
|---|---|---|
| Range 224 by itself, 560 by hand | same | the_remote_sends_one_shell_a_click_up_to_five_hundred_and_sixty_tiles |
| Never closer than 32 | same | none, src/artillery.rs |
| Shoots nests and worms by itself, not creatures; can be switched off | same | artillery_leaves_creatures_alone_and_obeys_its_switch |
| Holds 15 shells | same (inserters stop at 5) | inserters_give_an_artillery_turret_five_shells_and_take_magazines_from_a_gun_turret |
| Three shots in ten seconds | same | artillery_fires_three_shots_in_ten_seconds_and_uncovers_the_map |
| Inserters can take shells out | same | an_inserter_can_take_shells_out_of_an_artillery_turret |
| Creatures near the impact come for the gun | same | those_a_shell_lands_among_come_for_the_gun |
| Shells uncover the chunks they cross | same | artillery_fires_three_shots_in_ten_seconds_and_uncovers_the_map |
| Remote: Alt and T, marks shown with a count, gone after a minute | same | none, src/artillery.rs, src/ui.rs |
| Artillery wagon, circuits | elsewhere | |

## Gate, Wall, Land mine

| What | State | Test or where |
|---|---|---|
| Gate opens in time for a walker and shuts behind | same | a_gate_opens_for_the_player_in_time_and_shuts_behind |
| Gate does not open for creatures | same | creatures_do_not_get_a_gate_opened |
| Gate over rails, for trains and vehicles, circuit control through a wall | elsewhere | |
| Wall health and resistances | same | test_every_item_is_here_with_its_numbers |
| Two by two walls fill in to a solid block | missing (picture only) | none, src/view.rs |
| Big and behemoth biters reach over one wall, medium do not | same | none, src/creatures.rs |
| Mine arms in 2 seconds, set off within 2.5, 250 damage within 6, spares the player's things | same | a_mine_arms_in_two_seconds_and_spares_what_is_the_players |
| Mine stuns for 3 seconds and leaves a ghost for robots | same | none, src/ordnance.rs |
| Armed mines can be walked over and go off when shot | same | an_armed_mine_that_is_shot_goes_off_and_can_be_walked_over |
| Creatures do not become angry from mine damage | same | a_mine_angers_nobody |
| Mines may be placed off the tile grid | same | mines_lie_where_they_are_put_and_not_on_a_grid |

## Turrets: Gun turret, Laser turret, Flamethrower turret

| What | State | Test or where |
|---|---|---|
| Gun turret 10 shots a second, ten shots a magazine | same | a_turret_uses_ten_shots_a_magazine_and_kills_small_biters |
| Inserters stock ten magazines | same | inserters_keep_ten_magazines_in_a_turret |
| Inserters can take magazines out of a gun turret, so turrets can be chained | same | inserters_give_an_artillery_turret_five_shells_and_take_magazines_from_a_gun_turret |
| Gun turret range 18, laser turret 24 | same | turrets_reach_as_far_as_they_say |
| Empty turret falls and an alarm is shown | same | a_turret_without_ammunition_falls_and_leaves_an_alarm |
| Laser turret: 20 damage, 800 kJ a shot, 24 kW at rest, 800 kJ store | same | a_laser_turret_kills_on_electricity_alone |
| Laser turret without power does nothing | same | a_laser_turret_without_power_does_nothing |
| Flamethrower turret: 6 to 30 tiles, 120 degrees ahead, not with water | same | a_flamethrower_turret_reaches_neither_behind_nor_with_water |
| Flamethrower turret: 3 fluid a second, light oil 110%, heavy oil 105% | same | none, tools/combat_rules.py |
| Burning creatures: 100 a second for 30 seconds | same | a_flamethrower_turret_burns_what_is_ahead_of_it (burns), numbers none, tools/combat_rules.py |
| Burning ground: 13 a second when fresh, up to 78 | same | ground_fire_burns_thirteen_a_second_and_up_to_six_times_that |
| Picks the closest enemy not yet burning, then the closest | same | a_flamethrower_turret_gains_twice_from_research_and_changes_target |
| Aims where the enemy was and so misses fast ones | same | none, src/weapons.rs |
| Own fluid buffer of 100 besides 100 passing through | simplified (one box of 100) | none, src/layout.rs |
| Flamethrower turret can face diagonally | missing (came with version 2.1) | none |
| Target priorities, dragged into order, and "ignore others" | same | turrets_aim_at_what_their_list_says, a_turret_changes_over_when_something_higher_in_its_list_comes_near, the_window_of_a_turret_holds_its_list_and_copies_carry_it |
| A turret in hand shows the ranges of those that stand | same | none, src/combat_view.rs |
| "Turret fighting" sign off unless asked for | same | a_turret_that_fights_raises_no_sign_unless_it_is_asked_for |
| Turret circuits | elsewhere | |

## Radar (military side)

| What | State | Test or where |
|---|---|---|
| Health, resistances, 300 kW | same | test_every_item_is_here_with_its_numbers (not the power) |
| Enemies leave radars alone unless in the way | same | creatures_leave_radars_alone_and_go_for_turrets_from_home |
| 7x7 chunks around shown about every second | elsewhere | none |
| One far chunk of 29x29 every 33.3 seconds | elsewhere | none |
| Far chunks from the top left, clockwise, then seen again oldest first | elsewhere | none |
| Fog of war: charted ground shows the last known state | elsewhere | none |
| Enemies in the area shown on the map, also at low power | same | none, src/combat_view.rs |
| Radar circuits | elsewhere | |

## Enemies (biters, spitters, worms, nests)

| What | State | Test or where |
|---|---|---|
| Belts carry creatures along | same | belts_carry_creatures |
| Health, healing, speed, damage, range, resistances of all biters and spitters | same | none, tools/combat_rules.py |
| Worm health, damage, range, resistances | same | none, tools/combat_rules.py |
| Worm rate of fire, one spit in 1.5 seconds | same | none, src/creatures.rs |
| Nest health, ten times as much at full evolution | same | none, src/combat.rs |
| Spawning gets faster with evolution, 360 to 150 ticks, and which kinds hatch | same | none, tools/combat_rules.py |
| Acid puddles for 32 seconds, slowing players and vehicles and hurting both, empty vehicles too | same | acid_on_the_ground_eats_at_vehicles_and_slows_them |
| Acid goes on hurting for 2 seconds after leaving the puddle | same | none, src/weapons.rs |
| Evolution from time, smog and destroyed nests | same | evolution_follows_time (time), others none, src/combat.rs |
| The player can look up evolution and kill counts | same (at the foot of the kills tab; the real game has a console command) | none, src/windows.rs |
| Settings for enemies, smog, expansion and evolution at the start of a game | same | none, src/terms.rs |
| Smog sends attacks, the more the larger | same | a_nest_fed_with_smog_sends_an_attack_that_arrives, an_attack_is_announced_and_grows_with_the_smog_that_reaches_the_nest |
| Groups gather for 1 to 10 minutes, 2 more for stragglers | same | a_group_waits_out_its_time_even_when_many_have_come |
| Walk around walls when there is a gap | same | walls_are_walked_around_when_there_is_a_gap |
| Go for turrets and players on sight | same | creatures_leave_radars_alone_and_go_for_turrets_from_home |
| Go for combat robots in a fight | same | creatures_in_a_fight_go_for_robots |
| Expansion every 4 to 60 minutes, sooner with evolution | same | enemies_wait_four_minutes_to_an_hour_between_new_nests |
| First expansion after 4 to 60 minutes | same | none, src/combat.rs |
| Settlers are creatures from nearby nests, 5 to 20 | same (nests far from everything sleep, so their settlers hatch for the purpose) | a_party_comes_from_the_nests_nearby_and_breaks_what_is_in_its_way |
| Settling place: 3 to 5 chunks off, scored down near buildings | same | none, src/combat.rs |
| New nests break the player's things standing in the way | same | a_party_comes_from_the_nests_nearby_and_breaks_what_is_in_its_way |
| Start area without nests | same | every_start_is_clear_of_nests |
| Behemoth worms only from expansion | same | none, tools/combat_rules.py |

## Pollution

| What | State | Test or where |
|---|---|---|
| Spreads 2% to each side from 15 on, every 64 ticks | same | none, src/combat.rs |
| Machines smoke by their numbers, also with modules, none without power | same | a_burner_drill_smokes_twelve_a_minute, productivity_modules_smoke_more, a_factory_without_power_does_not_smoke |
| Nests take in 20 and 1% | same | none, src/combat.rs |
| Smog cost of each creature | same | none, tools/combat_rules.py |
| Ground takes in smog by its kind | simplified (one kind of ground, as grass, and burnt ground; pavement and landfill take in nothing; no sand) | paved_ground_takes_in_no_pollution, an_atomic_bomb_leaves_burnt_ground |
| Fire makes smog as long as it burns | same | none, src/weapons.rs |
| Water turns green | missing (picture only) | none, src/view.rs |
| Smog on the map can be switched off | same | none, src/ui.rs |

## Tree, Rock

| What | State | Test or where |
|---|---|---|
| Tree and dead tree health, wood, mining time | same | dead_trees_and_huge_rocks_stand_among_the_others_and_give_what_they_should |
| Trees lose leaves in smog and take in less | simplified (per chunk, not per tree; no graying) | none, src/combat.rs |
| Trees burn and fire spreads | same | a_flamethrower_empties_a_canister_in_a_hundred_ticks_and_burns_a_forest |
| Rock and huge rock yields | same | dead_trees_and_huge_rocks_stand_among_the_others_and_give_what_they_should |
| Big sandy rock | missing | none, data/base.json |

## Repair pack

| What | State | Test or where |
|---|---|---|
| Mends 600 health a pack, by hand | same | none, src/combat.rs |
| Robots mend with packs from the network | same | damage_is_mended_with_packs_and_what_is_destroyed_is_built_again |

## Player (health, death, coming back)

| What | State | Test or where |
|---|---|---|
| 250 health, heals 10 seconds after the last hit | same | none, tools/combat_rules.py |
| Comes back at the start after 10 seconds with a pistol | same | dying_leaves_a_body_and_brings_back_a_pistol |
| The body keeps everything, armor included | same | armor_takes_its_share_and_stays_with_the_body |
| What is fetched from the body goes back into free gun, ammunition and armor slots | same | both_guns_come_back_from_a_body (tests/vehicles.rs) |
| The body can be opened and things picked out, and stays until then | same | the_body_stays_for_good, a_body_can_be_picked_through, a_grenade_goes_with_the_right_button_and_a_body_opens_with_the_left |
| Ruins stay where things were destroyed until something is built there | same (at most 20,000) | ruins_stay_until_something_is_built_on_them_and_dead_enemies_lie_a_quarter_of_an_hour |
| Dead enemies lie about 15 minutes | same (at most 4,000) | ruins_stay_until_something_is_built_on_them_and_dead_enemies_lie_a_quarter_of_an_hour |
| The body shows the armor worn | missing (picture only) | none, src/combat_view.rs |

## Military research

| What | State | Test or where |
|---|---|---|
| Military 1 to 4: cost, needs, unlocks | same | test_every_technology_matches |
| Physical projectile damage 1 to 6 | same | test_military_research_adds_what_it_should |
| Physical projectile damage 7 and on: gun turrets 70%, cannon shells 100% | same | test_military_research_adds_what_it_should |
| Stronger explosives 1 to 6 | same | test_military_research_adds_what_it_should |
| Stronger explosives 7 and on: rockets 50% | same | test_military_research_adds_what_it_should |
| Refined flammables values | same | test_military_research_adds_what_it_should |
| Refined flammables count twice for the flamethrower turret (44% at 1, 576% at 6) | same | a_flamethrower_turret_gains_twice_from_research_and_changes_target |
| Energy weapons damage, laser turrets | same | test_military_research_adds_what_it_should |
| Energy weapons damage, the name | same | none |
| Weapon shooting speed, laser shooting speed | same | test_military_research_adds_what_it_should |
| Followers: 5 with the defender capsule, then 10, 20, 30, 50, and 25 more each level | same | defenders_follow_and_fight_up_to_the_limit_for_their_time (the limit) |
| Artillery shell range 30%, shooting speed 100% each | same | test_military_research_adds_what_it_should |

## Robots, repair and trains, checked in the last round of play

- Construction and logistic robots have 100 health and the wiki's resistances, and fire and acid hurt them as bites do. That acid hurts them is from memory. Explosions don't reach them, which is a guess.
- Walls mend twice as fast as other things.
- A damaged robot comes out of a roboport whole. Whether it does so in the real game was not checked.
- The sides of a moving train only push the player. The wiki says that they can still do damage, but not how much.
