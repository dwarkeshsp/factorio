# Vehicles, armor and equipment, against the wiki

Base game 2.0, one player. "Same" follows the wiki page named; "simplified" and "missing" say how it differs. Tests are in `tests/vehicles.rs` unless another file is named. "By hand" means it was played in the window with mouse and keyboard and has no test of its own.

## Vehicles (Car, Tank, Spidertron)
| What the player relies on | State | Shown by |
|---|---|---|
| Enter gets in within 3 tiles, and out beside it | same | `getting_in_and_out` |
| Car top speeds by fuel and ground, within 4 km/h | same | `a_car_reaches_the_speeds_of_the_wiki`, `ground_slows_a_car`, `better_fuel_is_faster` |
| Tank top speed within 2.5 km/h, hardly slowed by ground | same | `a_tank_is_slow_on_any_ground` |
| Acceleration and turning circle | simplified: tuned by hand, the wiki gives no numbers | `steering_turns_it` |
| Braking: the key must be let go before it reverses | same | `no_fuel_no_go_and_brakes_stop_it` |
| A tank turns on the spot | same | `steering_turns_it` |
| Collisions hurt both, by speed; trees break; a tank rams trees unharmed | same in kind; the damage formula is a guess | `a_crash_breaks_trees_and_hurts`, `a_car_runs_over_biters` |
| Pushing against something from a standstill harms neither side | same; up to twice the speed one tick of the engine gives, which is a guess | `leaning_on_something_does_no_harm` |
| Slowdown capsules leave vehicles alone | same | `a_slowdown_capsule_leaves_vehicles_alone` |
| A spidertron's launchers fire in turn; "no ammunition" only when all four are empty | same | `a_launcher_that_cools_down_is_not_out_of_ammunition` |
| Water and cliffs stop cars and tanks | same | `water_stops_a_car` (water only) |
| Belts carry them | same for car and tank | `a_belt_carries_a_car` |
| Belts carry a spidertron by its legs, not with belt immunity | same in kind | `belts_carry_a_spidertron_unless_it_is_immune` |
| Inserters load and empty cars and tanks, not spidertrons | same | `inserters_load_and_empty_a_car` |
| Trunk: 80 slots, slots kept for one item | same | `trunk_filters_and_slots` |
| Trunk: red limit on slots, for machines and robots, not by hand | same for car and tank; a spidertron has none | `the_red_limit_closes_the_trunk_to_machines_only` |
| They fill their tank from the trunk when it is empty | same; the wiki does not say which fuel first: here the first in the trunk | `cars_and_tanks_refuel_from_their_trunk` |
| Driving by heading or by steering, a setting | same; the wiki does not say how it gets away from a wall: here it backs off for a moment | `driving_by_heading_goes_the_way_of_the_key`, `driving_by_heading_gets_away_from_a_wall` |
| Braked to a stop, it stays until the key is pressed again | same, from memory | `a_key_pressed_again_in_the_same_instant_sets_off` |
| The hand fills up again after one is set down | same | `the_hand_fills_up_again_after_a_vehicle` |
| A begun magazine keeps the shots left in it when a vehicle or turret is taken up, on dying, and on changing guns; two begun ones make up whole ones in the bag | same; on a belt or in an inserter it counts as whole | `a_begun_magazine_is_kept_with_the_shots_left_in_it` |
| Snapping to the eight main directions | same; "a few degrees" is taken as four | `steering_falls_into_the_main_directions` |
| Picking one up gives you what is in it and keeps grid, name, colour, requests, filters and limit; damage stays | same | `mining_a_car_keeps_what_was_in_it`, `the_settings_of_a_vehicle_stay_with_it_when_it_is_picked_up`, `a_damaged_car_is_still_damaged_when_it_is_set_down_again` |
| Any number of armors and vehicles carried with equipment in them | same | `any_number_of_armors_keep_their_equipment` |
| Destroyed: its contents are lost, the driver is put out, a ghost stays once construction robotics is known | same | `a_destroyed_vehicle_leaves_a_ghost`, by hand |
| Enemies attack it; the driver is not hurt inside | same | `a_ridden_car_shields_its_driver`, `biters_go_for_a_parked_car` |
| Repair packs and construction robots mend it | same | `a_repair_pack_mends_a_car`, `personal_robots_clear_trees_and_mend_the_tank` |
| Car: vehicle machine gun | same | by hand |
| Tank: cannon, machine gun, flamethrower; Tab changes gun | same | `a_tank_fires_its_cannon` (cannon only) |
| The driver can throw grenades and capsules, and uses their own equipment | same | `a_driver_can_throw_grenades` |
| Headlights | same | by hand |
| Tank and spidertron driven from afar; a tank has to be in sight of something | same | `the_remote_drives_from_afar`, `a_spidertron_sees_around_itself_and_a_tank_does_not` |
| Tank steered from afar out of sight: stranded once you let go | same | by reading the code only |
| Passengers, colours of players | left out: one player | |

## Spidertron (Spidertron, Spidertron remote)
| What the player relies on | State | Shown by |
|---|---|---|
| 46 km/h on any ground, over water's edge, cliffs and buildings, not across lakes wider than its stride | same | `a_spidertron_walks_over_anything_at_46_km_an_hour` |
| 57, 68, 85 km/h and so on with exoskeletons | same rate of increase; checked for 2 | `exoskeletons_speed_a_spidertron_up` |
| Four launchers one after the other; shoots by itself with and without a driver, as set | same | `a_spidertron_goes_where_it_is_sent_and_shoots_alone` |
| Remote: Alt+A, drag to connect, right-click to send, Shift to add a stop or follow, on the map too, routes drawn | same | the same test, and by hand |
| Shift+right-click on the player, a vehicle, a train, a building or a creature: follow it. Each spidertron walks beside it at a place of its own | same; the place is drawn by lot, three to six tiles off (its size is a guess) | `spidertrons_that_follow_keep_apart`, `spidertrons_follow_trains_creatures_and_buildings` |
| Stopped by water: says so after two seconds without getting nearer, and goes on to the next stop | simplified: the message and the going on are this game's | `a_spidertron_that_water_stops_says_so_and_goes_on_to_its_next_stop` |
| Walks in a straight line, no way around obstacles | same | the same test |
| Several remotes in the quickbar, each with its own spidertrons | same | `each_remote_in_the_quickbar_remembers_its_own_spidertrons` |
| Its trunk is kept in order | same | `a_spidertron_keeps_its_trunk_in_order` |
| Name and colour | same; eight colours instead of any | by hand |
| Sees the map around it | same | `a_spidertron_sees_around_itself_and_a_tank_does_not` |

## Planners (Version history 2.0.0, Blueprint, Deconstruction planner, Copy and paste)
| What the player relies on | State | Shown by |
|---|---|---|
| Deconstruction planner marks vehicles, Shift lets go; robots carry off what is in them, then the vehicle; nobody gets into a marked one | same | `robots_take_a_marked_vehicle_away` |
| Vehicles as filters of a deconstruction planner | same | `a_filter_of_the_deconstruction_planner_can_name_vehicles` |
| Copy, cut, blueprints with vehicles: heading, filters, limit, requests, colour, name, equipment; robots build them and bring the equipment | same; fuel and ammunition are not in the plan | `a_blueprint_holds_a_vehicle_and_robots_build_it`, `personal_robots_build_and_take_away_vehicles` |
| Turning, flipping and strings | same; the color of a car is kept under a key of our own in strings | `a_blueprint_with_vehicles_turns_flips_and_goes_through_a_string`, `a_vehicle_from_a_string_of_the_real_game` |
| Shift+click with one in the hand plans it; one set down on its ghost takes it over; right-click removes the ghost | same | `a_vehicle_set_down_on_its_ghost_takes_it_over`, by hand |
| Shift+right-click copies settings, Shift+click pastes: filters, limit, requests, colour, equipment from the inventory, or later by robots; undo | same; equipment is not taken out again by undo | `settings_go_from_one_vehicle_to_another_with_shift_and_the_buttons` |
| The window of a planned vehicle | missing: its settings change by pasting onto the ghost, or once it stands | |

## Logistics of tanks and spidertrons
| What the player relies on | State | Shown by |
|---|---|---|
| Requests with least and most, groups, on and off, trash slots, trash the rest, after Logistic system | same | `tests/personal.rs`: `robots_supply_a_tank_and_take_its_trash` |
| Robots that aim for a moving vehicle | same as for the player | not tested |

## Armor and equipment (Modular armor, Power armor, Equipment modules and the page of each piece)
| What the player relies on | State | Shown by |
|---|---|---|
| Grids 5x5, 6x8, 10x10; tank 6x8, spidertron 10x6 | same | `grids_have_the_real_sizes` |
| More inventory slots; it will not come off while they are needed | same | `armor_adds_slots_and_will_not_come_off_full` |
| Equipment stays in an armor that is taken off, carried or left behind by death | same | `an_armor_in_the_inventory_can_be_fitted_out`, `a_dead_players_armor_keeps_its_equipment` |
| Right-click opens the grid; a preview shows if it fits; Shift and Ctrl+click move pieces | same | by hand |
| Solar panel, by the sun; fission reactor; batteries | same | `solar_panels_need_the_sun_and_batteries_store` |
| Who gets power first: shields, night vision and belt immunity; then the rest; batteries last | the wiki gives only that shields come first; the rest is from memory | `night_vision_gets_power_before_a_roboport_that_charges` |
| Energy shields: share damage, come back at 12 and 30 points a second | same | `shields_take_harm_first_and_come_back` |
| Exoskeleton: 30% each; Alt+E switches it | same | `exoskeletons_make_you_walk_faster` |
| Belt immunity | same | `belts_do_not_move_you_with_immunity` |
| Night vision; worn, it also works while a vehicle is driven from afar | same: nearly as bright as day | `night_vision_in_a_suit_works_while_a_vehicle_is_driven_from_afar`, by hand |
| Personal laser defense, also from inside a vehicle | same | `personal_lasers_defend_you`, and by hand from a vehicle |
| Discharge defense: remote and right-click; hurts, throws back, stuns | same | `a_discharge_throws_enemies_back`, and by hand |
| Personal roboports: robots, area, chargers; add up; start at 20% charge; Alt+F | same | `a_personal_roboport_builds_from_the_inventory`, `personal_roboport_areas_add_up_like_the_wiki_says`, `a_personal_roboport_switched_off_sends_nobody` |
| Their robots build, upgrade, take away, repair, fill modules, lay and lift floors, fish, clear items, blow up cliffs | same; fish, items and cliffs not tested | `personal_robots_lay_and_lift_floors`, `personal_robots_clear_trees_and_mend_the_tank` |
| Robots set out from a tank or spidertron | same | `a_spidertron_builds_with_its_own_roboport` |
| Enemies in a fight attack personal robots in the air | same | `personal_robots_can_be_shot_down` |
