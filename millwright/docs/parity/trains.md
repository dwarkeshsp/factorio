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
| Blueprints with track turn, flip and copy; undo | same | `blueprints_of_track_turn_and_flip` |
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
| G couples, V uncouples | same keys; G reaches over a gap of up to 4 tiles | `couple_uncouple_and_take_away`, `riding_driving_coupling` (w) |
| Cargo wagon: 40 slots, a filter on each (middle click), a red limit | same | `a_train_is_put_together_and_filled_by_hand` (w) |
| Inserters load and empty standing trains | same | `a_train_runs_its_schedule_and_is_loaded` |
| Fluid wagon: 50,000, filled and emptied by pumps on any of its three connections | same | `a_fluid_wagon_fills_in_42_seconds` |
| Artillery wagon carries shells and fires while it stands | same as the turret | `an_artillery_wagon_shells_nests_while_it_stands` |
| Enter gets in and out; W, S drive, A, D choose the fork; the way reverses from a stand | same | `driving_by_hand_takes_the_fork_held`, `riding_driving_coupling` (w) |
| Driving a train from afar | same in kind: a Drive button in the train's window | `a_train_is_driven_from_afar` (w) |
| Locomotives at both ends: runs both ways, and only those facing ahead pull | same | `two_locomotives_run_both_ways` |
| A train runs over the player, enemies, cars and tanks, with force by weight and speed, and loses that speed | same in kind; a car that holds is pushed along | `a_train_runs_over_whoever_stands_in_its_way`, `a_train_wrecks_a_car_on_the_track` (w) |
| Trains crash into each other, and both are damaged | same in kind; the formula is a guess | `trains_crash` |
| Health and resistances | same | `python/tests/test_rules.py` |
| Enemies a train has hit attack it | same | `enemies_that_are_hit_attack_the_train` |
| Enemies in the way of a standing train walk around it | simplified: they walk through it | |
| Repair packs, and construction robots while it stands | same | `enemies_that_are_hit_attack_the_train`, `robots_mend_a_standing_train_and_blasts_hurt_it` |
| Colour of locomotives and stops | simplified: twelve colours and none, not a free mix | by hand |
| Headlights, smoke | same | by hand |

## Stops, signals (Train stop, Rail signal, Rail chain signal)
| What the player relies on | State | Shown by |
|---|---|---|
| A stop stands on the right of the track, and shows where the cars of a train would stand | same | `a_stop_stands_to_the_right_of_its_track`, by hand |
| Names, shared names, item pictures in names, rename all with Ctrl+Enter | same | `stops_have_limits_priorities_and_names_in_common` (w) |
| Limit, priority 0 to 255 (50 at first), the nearest free one of a name | same | `limits_priorities_and_choice_of_stop` |
| The trains bound for a stop, in its window | same | by hand |
| Signals cut track into blocks, stand on the right, and work one way unless paired | same | `signals_cut_blocks`, `signals_stand_beside_every_track` |
| Green, yellow, red, and blinking where it divides nothing; trains stop before red | same | `signals_keep_trains_apart` |
| Chain signals look ahead; blue when only some ways out are free | same | `a_crossing_with_chain_signals_never_jams` (the blue light by reading the code only) |
| Free places and blocks in colours while a signal is in the hand | same | by hand |
| Stops and signals on circuit networks | the engine does all of it; a train stop's circuit window comes with the circuits work | `tests/circuits.rs` |
| Weights of the way: signals, stops, standing trains and red lights count as length | same list; checked only through the tests of limits | `limits_priorities_and_choice_of_stop` |

## Schedules (Railway, Train schedule, Interrupts)
| What the player relies on | State | Shown by |
|---|---|---|
| Stations in order, moved, removed, or sent to at once | same | `a_schedule_is_made_with_the_mouse` (w) |
| Conditions: time, inactivity, full, empty, items, fluids, fuel, circuit, passenger, station full or not, joined by and/or | same | `conditions_and_groups_of_them` |
| Interrupts with conditions and stations of their own, shared by name | same | `interrupts_break_into_a_schedule` |
| Item, fluid and fuel wildcards in interrupts | same | `interrupts_break_into_a_schedule` (items; fluids and fuel by reading the code only) |
| Groups share one schedule | same | `a_schedule_is_made_with_the_mouse` (w) |
| Map in the window with the route; Ctrl+click sends the train, Shift+click adds the stop | same; the route to a place is not shown before the click | `a_click_on_the_map_sends_a_train` (w) |
| Temporary stops | simplified: always wait 5 seconds | by hand |
| O: list of trains | same in kind: a plain list, without small maps | `a_click_on_the_map_sends_a_train` (w) |
| Trains are on the map everywhere, out of sight of radars too | same | by hand |
| Alerts for trains that find no way or run out of fuel | simplified: a sign over the train and its status | by hand |

## Cost
Sixty trains on thirty signalled loops (3,120 pieces of track) take 0.13 ms a tick, measured with `busy_railway`.
