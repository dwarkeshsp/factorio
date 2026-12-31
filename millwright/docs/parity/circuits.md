# Circuit networks, against the wiki

Each row is something the real base game (2.0 and 2.1, no Space Age) does, the wiki page that says so, and where it stands here. The last column names the test in `tests/circuits.rs` that shows it; "by hand" means it was only looked at in the running game.

## Networks and wires

| What | Wiki page | State | Test |
|---|---|---|---|
| Wires of one color that touch form a network; its members' values add up; red and green stay apart | Circuit network | same | wires_of_one_color_add_up_and_receivers_add_both_colors |
| Buildings read red and green added up | Circuit network | same | wires_of_one_color_add_up_and_receivers_add_both_colors |
| Values are 32-bit and wrap around; zero is no signal | Circuit network | same | arithmetic_works_like_the_real_one |
| Wired radars pass signals to all others, each color by itself | Radar | same (one surface, so no channels) | radars_join_the_networks_wired_to_them |
| Alt+R, Alt+G, Alt+C or the shortcut buttons take a wire; click one thing, then the next; the same again takes it off; wire is not used up; Q stops | Red wire, Green wire, Copper wire | same | wires_are_strung_with_alt_r_and_the_same_again_takes_them_off |
| A wire reaches as far as the shorter of its two ends; out of reach is refused | Circuit network | same | wires_are_strung_with_alt_r_and_the_same_again_takes_them_off |
| Combinators have an input half and an output half | Arithmetic combinator | same | each_half_of_a_combinator_has_its_own_terminal |
| Shift+click on a pole: copper wires first, then red and green | Circuit network | same | shift_click_strips_a_pole |
| Taking down a pole ties its neighbours together where they reach; a destroyed one does not | Circuit network | same | a_mined_pole_leaves_its_neighbours_joined_and_a_destroyed_one_does_not |
| Copies and blueprints keep wires and settings; cutting keeps wires to what stays | Circuit network | same: copper between poles stays as it was, and poles outside the print are joined as ever | settings_and_wires_travel_with_copies_and_upgrades, a_print_keeps_copper_as_it_was |
| Blueprint strings list the wires | Blueprint | same, in the real game's numbers | a_print_keeps_copper_as_it_was |
| Blueprint strings carry every circuit setting | API: BlueprintEntity | same, in the real game's fields | strings: circuit_settings_of_every_building_come_back, real_combinators, real_circuit_settings_of_machines_and_the_rest |
| Dragging poles from one with red or green wires strings those too | Version history/2.0.0 | same | dragging_poles_strings_red_and_green_too, dragged_plans_of_poles_carry_the_wires_along |
| Small and medium poles take each other's place, keep their wires and reach for poles further off | Version history/0.16.0, 0.17.0 | same | a_pole_put_in_place_of_another_keeps_its_copper |
| Upgrading keeps wires and settings | Upgrade planner | same | settings_and_wires_travel_with_copies_and_upgrades |
| Pointing at something shows its wires and signals | Circuit network | same | by hand |
| Everything goes on after a save as if there had been none | | same | a_saved_game_goes_on_exactly_as_it_would_have |

## Conditions

| What | Wiki page | State | Test |
|---|---|---|---|
| Six comparisons, of a signal with a signal or number | Circuit network | same | deciders_choose_by_groups_of_conditions |
| Everything is true of nothing, Anything is false; the signal on the right is left out of both | Circuit network | same | deciders_choose_by_groups_of_conditions |
| Buildings can also be switched by what the logistic network holds; both conditions must hold | Circuit network | same | conditions_on_the_logistic_network_need_no_wire, a_logistic_condition_is_set_on_the_second_page |
| Both kinds of condition are seen together | Version history/2.0.0 | same: one window below the other | both_kinds_of_condition_are_in_one_window |
| A building reads and sends on the red or the green wire alone | Version history/2.1.0 | missing: only version 2.1 has it | |
| Signals: letters, digits, punctuation, colors, arrows, shapes, icons | Circuit network | simplified: 169 of 177. The wiki has no list; the names follow what the real game is known to have, and of trees, rocks and cliffs only the kinds this world has are there | by hand |
| Numbers can be typed as 1k, 2M, 3G | Circuit network | same, and as sums such as 3*7+7k; also in the boxes for requests | a_lamp_is_set_in_its_window, number_boxes_take_sums |

## Combinators

| What | Wiki page | State | Test |
|---|---|---|---|
| Arithmetic: 11 operations, Each, choice of wires for each side, division and remainder with signs | Arithmetic combinator | same | arithmetic_works_like_the_real_one |
| Each with Each pairs a signal with its namesake on the other side | Version history/2.0.0 | same | each_with_each_pairs_a_signal_with_its_namesake |
| Decider: any number of conditions with AND before OR, several outputs, outputs otherwise, input value or a constant, Everything, Anything, Each | Decider combinator | same; up to 250 conditions | deciders_choose_by_groups_of_conditions |
| Selector: select with sorting and a range of places, count, random, stack size, time | Selector combinator | same | selectors_sort_count_and_look_up, a_random_selector_keeps_its_choice_for_the_set_time |
| Constant: groups that switch on and off, off switch, needs no power; a signal once in a group | Constant combinator | same | a_combinator_without_power_says_nothing_and_a_constant_one_needs_none, a_group_of_constants_has_a_multiplier_and_holds_a_signal_once |
| Groups of constants and of requests have a multiplier, also below zero | Version history/2.0.0 | same; a chest's first group, which has no name here, has none | a_group_of_constants_has_a_multiplier_and_holds_a_signal_once, sums_and_multipliers_of_requests |
| Named groups are shared with requests to logistic robots | Constant combinator | same; a letter or fluid in a group is not shown among requests | a_named_group_of_constants_is_shared_with_requests |
| One tick from input to output; loops make memory cells, clocks and latches | Circuit network | same | every_combinator_takes_one_tick, memory_cell_clock_and_latch |
| Windows with input and output signals, and a note | | same | combinators_are_set_in_their_windows |

## Buildings

| Building | Wiki page | State | Test |
|---|---|---|---|
| Belts: enable, read pulse, hold, hold all belts; yellow cage | Belt transport system | same | belts_stop_and_start_and_splitters_take_sides, belts_tell_each_thing_once_or_all_that_lies_on_them |
| Splitters: input side, output side, filter | Splitters | same | belts_stop_and_start_and_splitters_take_sides |
| Inserters: enable, filters, stack size, read hand | Inserters | same; what was set by hand comes back when the wire goes, as for pumps, splitters and turrets | what_signals_choose_goes_when_the_wire_goes, an_inserter_heeds_a_condition, inserters_take_filters_and_hand_size_from_signals, an_inserter_tells_what_is_in_its_hand |
| Assemblers, refineries, chemical plants, centrifuges: enable, set recipe, read contents, ingredients, finished, working | Assembling machine | same | an_assembler_takes_its_recipe_from_signals, machines_tell_what_they_do |
| Furnaces: the same without a recipe | Furnace | same | machines_tell_what_they_do |
| Chests, landing pad: contents, empty slots | Chests | same | chests_tell_what_they_hold_and_how_much_is_free |
| Requester and buffer chests: requests from signals; all logistic chests can be switched off | Requester chest | same; they come on top of those set by hand and go with the wire | a_chest_takes_requests_from_signals |
| Pipes and tanks: contents, whole pipeline, temperature | Storage tank | same | tanks_accumulators_drills_and_labs_tell |
| Pump: enable, filter; offshore pump: enable | Pump | same | pumps_boilers_guns_and_silos_tell_and_heed |
| Boiler: enable, fuel; heat exchanger: enable; heat pipe: temperature | Boiler | same | pumps_boilers_guns_and_silos_tell_and_heed |
| Reactor: fuel, temperature | Nuclear reactor | same | a_reactor_tells_its_heat_and_fuel |
| Drills: enable, expected ore, whole patch; pumpjack: rate | Mining drill | same; a patch is counted again now and then, not every tick | tanks_accumulators_drills_and_labs_tell |
| Labs: contents, cost, level, set research | Lab | simplified: the technology is taken from the one being researched, not from a list | a_lab_tells_the_cost_and_chooses_the_research |
| Roboport: contents or unmet requests, robots, ports | Roboport | same | roboports_tell_the_network_and_its_robots |
| Accumulator: charge in percent | Accumulator | same | tanks_accumulators_drills_and_labs_tell |
| Walls and gates: open if, sensor; yellow box | Gate | same | gates_open_when_told_and_tell_who_comes |
| Turrets: enable, ammunition, for flamethrowers the oil in them | Gun turret | same | turrets_tell_their_ammunition_and_can_be_switched_off, guns_tell_of_the_open_magazine_and_flamethrowers_of_their_oil |
| Turrets: priority list from signals; ignoring everything else on a condition | LuaTurretControlBehavior in the game's API pages, since the wiki names neither | same; that a larger signal stands higher is my reading, no page says | signals_say_what_a_turret_aims_at |
| Artillery turret: enable, ammunition | Artillery turret | same | pumps_boilers_guns_and_silos_tell_and_heed |
| Land mine: goes off when told, and then not when stepped on | Land mine | same. The table on the page Circuit network leaves the logistic condition out; the page Land mine says it has one, and so it is here | a_mine_goes_off_when_told |
| Rocket silo: contents | Rocket silo | same | pumps_boilers_guns_and_silos_tell_and_heed |
| Train stops: enable, send to train, read contents, train, number of trains, limit, priority; rail signals | Train stop, Rail signal | same | trains: a_wired_stop_reads_its_train_and_is_ruled_by_signals, a_signal_the_wires_hold_shut_says_nothing |

## Power switch, lamp, speaker, display panel

| What | Wiki page | State | Test |
|---|---|---|---|
| Power switch: copper to each side, by hand or by condition; off when built | Power switch | same. That it starts off is not on the wiki; it is my reading of an old bug report | a_power_switch_joins_two_networks_when_told |
| Lamp: color, always on, condition, colors by mapping, by parts, packed | Lamp | same | lamps_shine_when_told_and_in_the_color_told |
| Speaker: condition, volume by hand or signal, instruments and notes, pitch by signal, polyphony | Programmable speaker | simplified: the game has no sound, so the note is shown over the speaker by name, and volume, reach and instrument change nothing | speakers_play_and_raise_alerts |
| Speaker alerts with icon and text, beside the quickbar and on the map; a click goes there, and they can be switched off | Programmable speaker, Alerts | same; the text shows when the pointer is on the sign | a_speaker_a_panel_and_a_switch_are_set_in_their_windows; alerts: a_speakers_alert_leads_to_it_and_can_be_switched_off |
| Conditions copied between inserters, lamps, pumps and offshore pumps | Copy and paste | same; between other kinds a message says that they do not fit | what_a_wire_has_switched_off_says_so_and_what_does_not_fit_is_not_pasted |
| Panel: icon and text, always shown, on the map, first of 100 messages that fits, Anything as icon | Display panel | same; needs no power | a_display_panel_shows_the_first_message_that_fits |
| Panel texts have pictures such as [item=iron-plate] and several lines; the first stands above the panel, all of them while the pointer is on it | Display panel, Rich text | same; tags for color and font are not read | a_panel_has_pictures_and_several_lines |

## Electricity on show

| What | Wiki page | State | Test |
|---|---|---|---|
| Electric network window: satisfaction, production with what goes into accumulators, charge; graphs and lists of use, production and, with accumulators, charge over time | Electric system | same | the_electric_window_tells_what_is_made_and_held |
| Pointing at a pole tells what is drawn and made; at a steam engine or turbine, what it makes and could make | Steam engine | same | the_electric_window_tells_what_is_made_and_held, a_steam_engine_tells_what_it_makes_and_could_make |
