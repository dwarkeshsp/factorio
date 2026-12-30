# Trains, against the wiki

Base game 2.0, one player, no elevated rails (Space Age). "Same" follows the wiki page named; "simplified" and "missing" say how it differs. Tests are in `tests/trains.rs`, or in `tests/train_windows.rs` where marked (w). "By hand" means it was played in the window with mouse and keyboard and looked at, and has no test of its own.

## Track (Rail, Rail planner)
| What the player relies on | State | Shown by |
|---|---|---|
| Sixteen headings, straight, half-diagonal and curved pieces on a two-tile grid; a quarter turn in 13 tiles | same | `the_pieces_of_track`, `a_quarter_turn_is_thirteen_tiles` |
| A straight costs 1 rail, a half-diagonal 2, a curve 3 | same in kind; costs of the diagonal and curve are from memory, the wiki page does not list them | `the_pieces_of_track` |
| Tracks fork, join and cross | same | `tracks_join_fork_and_cross` |
| Planner: click the arrow at the end of a track, aim, click, and it goes on from there | same | `track_is_laid_from_the_arrow`, by hand |
| Shift: shortest way, marking trees and rocks, with landfill over water once it is known. Ctrl: around everything. Both: through buildings | same | `track_is_planned_past_trees_and_joins_other_track`, `track_across_water_is_planned_with_landfill` |
| The planner joins track that is pointed at | same | `track_is_planned_past_trees_and_joins_other_track` |
| The planner on the map lays plans | same | by reading the code only |
| Blueprints with track turn, flip and copy; undo | same; blueprint text from this game keeps curves and diagonals, but track in text from the real game is not read | `blueprints_of_track_turn_and_flip`, `a_train_in_a_blueprint_goes_through_text` |
| Track can't be mined under a train | same | `a_gate_over_the_track_opens_for_a_train_and_track_under_it_stays` |
| Items can't lie on track; belts and pipes can't cross it except underground | same | `tracks_and_buildings_keep_apart` |
| Gates over track open for trains | same | `a_gate_over_the_track_opens_for_a_train_and_track_under_it_stays` |
| Elevated rails, ramps, supports | left out: Space Age | |

## Trains (Locomotive, Cargo wagon, Fluid wagon, Artillery wagon, Fuel, Railway)
| What the player relies on | State | Shown by |
|---|---|---|
| Top speed, acceleration, braking and fuel use, by weight, number of locomotives, fuel and which car leads | same | `speed_and_fuel_are_those_of_the_game` |
| Research for braking force | same | by reading the code only |
| Cars are placed on track with the pointer and couple to a train beside them; R turns them round | same | `a_train_is_put_together_and_filled_by_hand` (w) |
| J couples, K takes the car pointed at, or the one you sit in, off the rest | same; J reaches over a gap of up to 4 tiles | `couple_uncouple_and_take_away`, `riding_driving_coupling` (w) |
| R turns a car that stands on the track | same | `settings_are_copied_from_car_to_car_and_r_turns_one` (w) |
| A car placed near a stop goes where a train would stand | same | `a_car_by_a_stop_goes_where_a_train_would_stand` |
| Shift+right-click copies a car's settings, Shift+left-click pastes them: schedule, group and color, or filters and limit | same | `settings_are_copied_from_car_to_car_and_r_turns_one` (w) |
| Trains in blueprints, copy and cut, with schedule, color, filters, limit and the fuel they had | same; the fuel is asked for as it was when copied | `a_train_in_a_blueprint_turns_and_flips_with_its_track`, `a_train_in_a_blueprint_goes_through_text` |
| Planned cars are built by hand or by robots, and get their fuel; a complete train with a schedule sets out by itself | same | `robots_take_a_train_away_and_build_it_again` |
| Deconstruction planner on trains, with a filter; a marked train stops and stays | same; the fluid in a wagon is lost | `robots_take_a_train_away_and_build_it_again`, `a_marked_train_stops_and_the_filter_for_trains_holds` |
| Leaving trains out of a new blueprint | same: one switch in its window for trains and all other vehicles | by hand |
| Trains and other vehicles in one plan, one undo and one list of filters | same | `trains_and_vehicles_share_a_plan` |
| Schedules, filters and fuel in a blueprint that asks for its settings | same | by reading the code only |
| A destroyed car leaves no ghost, unlike other vehicles | same | by reading the code only |
| Cargo wagon: 40 slots, a filter on each (middle click), a red limit | same | `a_train_is_put_together_and_filled_by_hand` (w) |
| Inserters load and empty standing trains, and take fuel from locomotives | same | `a_train_runs_its_schedule_and_is_loaded`, `inserters_take_fuel_out_of_a_locomotive` |
| Fluid wagon: 50,000, filled and emptied by pumps on any of its three connections | same | `a_fluid_wagon_fills_in_42_seconds` |
| Artillery wagon carries shells and fires while it stands; the train waits until its guns are put away | same as the turret | `an_artillery_wagon_shells_nests_while_it_stands`, `a_train_waits_until_its_guns_are_put_away` |
| Enter gets in and out; W, S drive, A, D choose the fork; the way reverses from a stand | same | `driving_by_hand_takes_the_fork_held`, `riding_driving_coupling` (w) |
| Driving a train from afar | same in kind: a Drive button in the train's window | `a_train_is_driven_from_afar` (w) |
| Locomotives at both ends: runs both ways, and only those facing ahead pull | same | `two_locomotives_run_both_ways` |
| A train runs over the player, enemies, cars and tanks, with force by weight and speed, and loses that speed | same in kind; a car that holds is pushed along | `a_train_runs_over_whoever_stands_in_its_way`, `a_train_wrecks_a_car_on_the_track` (w) |
| Trains crash into each other, and both are damaged | same in kind; the formula is a guess | `trains_crash` |
| Health and resistances | same | `python/tests/test_rules.py` |
| What is too tough stops the train, stays in front of it and is hurt again as long as the train pushes on; nobody is left standing inside a car | same | `a_slow_train_pushes_against_tough_enemies_and_never_drives_through_them` |
| Enemies a train has hit attack it | same | `enemies_that_are_hit_attack_the_train` |
| Enemies in the way of a standing train walk around it, or bite through if there is no way | same in kind | `enemies_go_around_a_standing_train_or_break_through` |
| Repair packs, and construction robots while it stands | same | `enemies_that_are_hit_attack_the_train`, `robots_mend_a_standing_train_and_blasts_hurt_it` |
| Any color for locomotives and stops; a locomotive can take the color of the stop it goes to; a stop takes the color of others with its name | same | `colors_are_mixed_and_conditions_moved` (w), `a_renamed_stop_takes_conditions_along_and_a_color` |
| Headlights, smoke | same | by hand |

## Stops, signals (Train stop, Rail signal, Rail chain signal)
| What the player relies on | State | Shown by |
|---|---|---|
| A stop stands on the right of the track, and shows where the cars of a train would stand | same | `a_stop_stands_to_the_right_of_its_track`, by hand |
| Names, shared names, item pictures in names, rename all with Ctrl+Enter, also in conditions and interrupts | same | `stops_have_limits_priorities_and_names_in_common` (w), `a_renamed_stop_takes_conditions_along_and_a_color` |
| Limit, priority 0 to 255 (50 at first), the nearest free one of a name | same | `limits_priorities_and_choice_of_stop` |
| A train whose next stop is full keeps its place at the one it stands at, and goes on being loaded | same | `a_train_keeps_its_place_until_there_is_room_ahead` |
| The trains bound for a stop, in its window | same | by hand |
| Signals cut track into blocks, stand on the right, and work one way unless paired | same | `signals_cut_blocks`, `signals_stand_beside_every_track` |
| Green, yellow only for the signal the train will pass, red, and blinking where it divides nothing; trains stop before red | same | `signals_keep_trains_apart`, `only_the_signal_a_train_will_pass_is_yellow` |
| Chain signals look ahead; blue when only some ways out are free | same | `a_crossing_with_chain_signals_never_jams` (the blue light by reading the code only) |
| Free places and blocks in colors while a signal is in the hand | same | by hand |
| Stops and signals on circuit networks; a signal held shut by a circuit sends no color | same | `tests/circuits.rs`, `a_signal_the_wires_hold_shut_says_nothing` |
| Weights of the way: signals, stops, standing trains and red lights count as length | same list; checked only through the tests of limits | `limits_priorities_and_choice_of_stop` |

## Schedules (Railway, Train schedule, Interrupts)
| What the player relies on | State | Shown by |
|---|---|---|
| Stations in order, moved, removed, or sent to at once | same | `a_schedule_is_made_with_the_mouse` (w) |
| Conditions: time, inactivity, full, empty, items, fluids, fuel, circuit, passenger, station full or not, joined by and/or, moved up and down | same | `conditions_and_groups_of_them`, `colors_are_mixed_and_conditions_moved` (w) |
| Interrupts with conditions and stations of their own, shared by name; also checked at a stop that is only passed | same | `interrupts_break_into_a_schedule`, `interrupts_count_at_a_stop_that_is_only_passed` |
| Item, fluid and fuel wildcards in interrupts | same | `interrupts_break_into_a_schedule` (items; fluids and fuel by reading the code only) |
| Groups share one schedule | same | `a_schedule_is_made_with_the_mouse` (w) |
| Map in the window with the route; Ctrl+click sends the train, Shift+click adds the stop | same; the route to a place is not shown before the click | `a_click_on_the_map_sends_a_train` (w) |
| Temporary stops, with conditions that can be changed | same; 5 seconds at first | by hand |
| O: list of trains | same in kind: a plain list, without small maps | `a_click_on_the_map_sends_a_train` (w) |
| Trains are on the map everywhere, out of sight of radars too | same | by hand |
| Alerts for a train that finds no way, one without fuel, and a car attacked or destroyed | same | `a_wrecked_car_raises_an_alarm` (no way: by reading the code only) |

## Cost
Sixty trains on thirty signalled loops (3,120 pieces of track) take 0.13 ms a tick, measured with `busy_railway`.
