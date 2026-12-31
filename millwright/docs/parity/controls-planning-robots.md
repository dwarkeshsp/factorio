# Controls, windows, planning and robots, against the wiki

Each row is something the real base game (2.0, no Space Age) does, the wiki page that says so, and where it stands here. The last column names the test that shows it, as file: test in `tests/`; "by hand" means it was only looked at in the running game. Tests press the same keys and buttons a player does.

## Moving and building

| What | Wiki page | State | Test |
|---|---|---|---|
| W A S D walk; walls stop the walker, corners let them round | Controls | same | interface: a_long_wall_stops_a_walker_and_a_corner_lets_them_round |
| Left click builds and opens; holding and dragging builds a row; belts dragged crookedly stay straight | Controls | same | interface: a_belt_dragged_crookedly_stays_straight_and_turns_with_r |
| A belt dragged over an obstacle goes under it when undergrounds are carried | Transport belts/Physics | same | interface: a_belt_dragged_over_a_machine_goes_under_it |
| Dragged underground pieces stand as far apart as they reach; gates go over walls | Underground belts, Gate | same | standin: dragging_underground_pieces_spaces_them_as_far_as_they_reach, gates_go_over_walls_and_pipes_below_ground_over_pipes |
| Right button, held, mines | Mining | same | interface: control_a_replaces_a_search_and_letting_go_of_a_rock_says_so |
| Q empties the hand or takes what is under the pointer; over ore, the best drill known; a plan when none is carried | Controls, Ghost | same, but right after the last piece is placed the first Q leaves the hand empty | standin: over_ore_q_takes_a_plan_of_the_best_drill_known; interface: q_after_the_last_one_is_placed_leaves_the_hand_empty |
| R, Shift+R turn; H, V flip | Controls | same | interface: four_turns_or_two_flips_change_nothing; rates: mirrored_machines_swap_their_openings |
| F picks up from ground and belts; Z drops one | Controls | same | interface: z_drops_on_ground_and_belt_and_a_save_keeps_it |
| Ctrl+click puts in or takes out, right button half, dragging does a row | Controls | same; a drag that hands out goes on doing so, and the hand is filled again | interface: control_drag_fills_every_furnace; pasting: handing_out_by_dragging_never_turns_into_taking |
| Better modules handed over the quick way replace lesser ones of their kind | Version history 0.13.0 | same | pasting: better_modules_take_the_place_of_lesser_ones |
| Shift+right click copies settings, Shift+left pastes, also from machine to chest and inserter | Copy and paste | same | interface: requests_are_set_typed_pasted_and_brought |
| Placing a better building on a worse one replaces it and keeps its work and settings | Controls | same | details: a_better_machine_goes_on_with_the_work |
| Things are pressed into gaps by moving the player's figure | | same | details: things_are_pressed_into_gaps_that_are_too_small |
| - and = change the size of a floor patch | Controls | same | by hand |
| Mouse wheel zooms, out to the map; F9 goes back | Controls, Map | same; eight steps instead of a smooth zoom | binding: f9_goes_back_to_the_usual_zoom_and_alt_y_takes_the_discharge_remote |
| Alt shows what machines make | Controls | same; it is on when a game starts, in the real game it is off | by hand |
| Ctrl+Alt+click pings a place; chat and console | Controls, Console | missing: both are for playing together | |
| Another key for every control, none, or the usual again | Controls | same for keys; the buttons of the mouse can't be changed, and the help pages go on showing the usual keys | binding: all |

## Inventory, crafting and quickbars

| What | Wiki page | State | Test |
|---|---|---|---|
| Click, right click, with Shift, with Ctrl: stack, half, move, move all | Controls, Stack | same | interface: a_stack_taken_in_hand_leaves_its_place_empty_until_it_is_put_back |
| The place a stack was taken from is kept for it | Inventory | same | interface: the_place_of_a_stack_in_hand_is_not_filled_by_other_things |
| Middle click keeps a slot for one thing; Shift+right and Shift+left copy that to other slots | Controls | same | keys: a_slot_kept_for_one_thing_takes_nothing_else; kept: the_filter_of_a_slot_is_copied_to_another_with_shift |
| Craft one, five, all; parts are made on the way | Crafting | same | rates: hand_crafting_makes_the_parts_it_needs |
| Parts made on the way stand in the queue in their own color | Crafting | same | afar: parts_that_are_made_on_the_way_stand_in_the_queue |
| Cancel one, five, all of a kind; what went in and what was made on the way comes back | Crafting | same | keys: shift_click_takes_all_of_one_thing_out_of_the_queue; standin: a_cancelled_craft_gives_back_what_was_made_on_the_way |
| Ten quickbars, one to four on screen; Shift+number chooses, X swaps, the number opens the list | Quickbar | same; two are on screen at first | interface: quickbars_pages_and_links; menu: up_to_four_quickbars_are_on_screen |
| Links to things, blueprints, books and planners; middle click clears | Quickbar | same | interface: quickbars_pages_and_links |
| The artillery remote shows how many loaded guns reach | Quickbar | same | standin: the_artillery_remote_counts_the_guns_that_reach |
| Shortcut bar appears with its research; buttons hidden and moved | Shortcut bar | same; one row, no choice of more, and research in an earlier game doesn't count | strip: eleven_buttons_at_first_and_the_rest_with_their_research, buttons_are_hidden_and_dragged_to_another_place |
| F1, F2, F3 open pages of the character window; Alt+left and right go back and forward | Controls | same | keys: function_keys_open_the_pages_of_the_character_window_and_alt_arrows_go_back |
| Ctrl+F searches in a window | Controls | same | kept: production_is_searched_by_name |
| Alt+click opens the encyclopedia | Factoriopedia | same in use; texts are our own and shorter | keys: alt_click_opens_the_encyclopedia_on_whatever_is_there |
| Achievements; tips and tricks | Achievements | missing; three pages of controls stand in for the tips | strip: the_list_of_controls_fits_on_its_three_pages |
| Sound | | missing: the game is silent | |

## Copies, blueprints and planners

| What | Wiki page | State | Test |
|---|---|---|---|
| Ctrl+C, Ctrl+X, Ctrl+V; turn, flip; Shift+wheel goes through the last copies | Copy and paste | same | interface: copy_paste_turn_fill_and_undo |
| Shift with a copy opens the blueprint window; Shift with a new blueprint skips it | Copy and paste, Controls | same | planners: a_new_blueprint_with_shift_skips_its_window |
| What is in the way stops a paste; Shift marks trees, rocks and cliffs and leaves out what doesn't fit | Copy and paste | same | interface: trees_block_a_paste_until_shift_marks_them |
| Ctrl+Shift marks every building in the way and takes belts below | Blueprint | same | planners: belts_go_below_what_is_forced_down_on_them |
| Over water a forced blueprint plans landfill | Blueprint | same | plans: a_print_over_water_plans_landfill_first |
| Pasting over the same building passes on its settings, plain ones too | Copy and paste | same | interface: filters_and_limits_bind_machines_and_travel_with_copies; afar: a_plain_building_pasted_over_a_set_one_takes_its_settings_away |
| Names, up to four pictures, description, parts left out, contents with or without floors, modules, trains, vehicles | Blueprint | same | interface: blueprints_are_named_kept_and_placed; vehicles: a_blueprint_holds_a_vehicle_and_robots_build_it |
| Ctrl+drag takes things out of a selection | Controls | missing; kinds are taken out in the window | |
| Grid snapping, relative and absolute | Blueprint | same | plans: a_print_with_a_grid_repeats_side_by_side |
| Parameters: recipes, things, signals, numbers with formulas, conditions, pictures in names | Blueprint | same | planners: a_blueprint_asks_for_signals_conditions_numbers_and_pictures_in_names; plans: a_print_asks_for_its_recipe_each_time, formulas_count_as_written |
| Descriptions of blueprints, books and planners | Blueprint | same | afar: blueprints_books_and_planners_have_descriptions |
| Books, books in books, Shift+wheel leafs through, on through books in books | Blueprint book | same | plans: books_hold_prints_that_the_wheel_leafs_through; pasting: the_wheel_goes_on_through_books_in_books |
| How many requests | Logistic network | simplified: 39 to a group and 20 groups, with a message when they are full | |
| What is marked for removal stops at once, but for gun and laser turrets | Deconstruction planner | same; that flamethrowers, artillery and combinators stop too is my reading of "anything" there | combat: turrets_marked_for_removal_go_on_but_flamethrowers_stop |
| Two parameters answered alike leave one request and one filter, not added up | Version history/2.0.0 (2.0.58) | same; that the larger number stays is my reading, the page only says the sum was wrong | pasting: two_parameters_answered_alike_leave_one_request |
| Things marked for removal don't block a blueprint | Blueprint | same | pasting: what_is_marked_for_removal_does_not_block_a_blueprint, robots_build_where_the_marked_thing_was |
| Other plans block a blueprint; Shift goes round them, Ctrl+Shift replaces them | Blueprint | same | pasting: only_super_force_replaces_other_plans |
| An ingredient a recipe hasn't got takes the setting away; links outlive reordering | Blueprint | same; which ingredient is chosen by number | pasting: an_ingredient_that_is_not_there_takes_the_setting_away, links_between_parameters_outlive_changes_to_the_list |
| The text of a blueprint not yet saved | Blueprint | simplified: lacks its description until it is saved | |
| "My blueprints" go along into every game, "Game blueprints" stay | Blueprint library | same | kept: my_blueprints_go_into_every_game_and_those_of_a_game_stay_with_it |
| Blueprints, books and planners are things in inventories, chests and on belts | Blueprint | simplified: at most 40 loose ones of a kind in a game, and a new blueprint is also filed in the library by itself | papers: all |
| Text strings in the real game's own format, in and out: circuit settings, filters, stack sizes, request groups, modules, speakers, panels, colors, floors, wires | Blueprint string format; API: BlueprintEntity | same, in the 2.0 fields; about 760 public blueprints read in, written and read again came back the same | strings: circuit_settings_of_every_building_come_back, what_is_set_on_a_building_comes_back, every_signal_has_its_name_in_strings, modules_lie_in_the_right_inventory, and the tests named real_…; vehicles: a_vehicle_from_a_string_of_the_real_game |
| Rails, signals, stations, trains with schedules, train groups and interrupts in strings | API: BlueprintEntity, BlueprintSchedule | same | strings: track_of_every_shape_lies_as_in_the_real_game, signals_beside_track_face_and_stand_as_in_the_real_game, trains_come_back_with_schedules_groups_and_interrupts, a_real_train_with_its_station |
| What a string holds that the game does not know is named when it is read | none | the message names it: Space Age and modded things, quality, elevated rails, track and wires of version 1, recipes used as signals, parameter placeholders, fuel to be put into buildings, a second condition on a lab | strings: what_is_not_known_here_is_named |
| Parameters of a blueprint in strings | Blueprint parametrisation | differs: kept under a key of our own, so the real game does not see ours, nor we theirs | none |
| Signals as the pictures on a blueprint or book | Blueprint | same | strings: signals_can_be_the_pictures_on_a_sheet |
| Deconstruction planner: marks, Shift takes the mark off, 30 filters, floors, trees and rocks only, right button turned round, Ctrl+Shift floors too | Deconstruction planner | same | planners: the_right_button_turns_the_filters_round_and_control_shift_takes_floors_too, the_deconstruction_planner_has_thirty_slots_for_floors |
| Marked belts and machines stand still | Deconstruction planner | same | standin: belts_marked_for_removal_stand_still_until_the_mark_is_taken_off |
| Upgrade planner: rules of its own, right button backwards, modules, poles, signals, engines | Upgrade planner | same | plans: planners_have_their_own_rules_and_work_backwards, modules_are_exchanged_by_the_upgrade_planner; planners: upgrades_reach_poles_signals_engines_and_undergrounds |
| Modules put in free slots, only in one kind of machine, at most so many in each; undone and redone | Upgrade planner | same; the machine and the number are set in the window that chooses the module | lastround: the_upgrade_planner_puts_modules_in_free_slots, robots_put_in_and_take_out_what_the_planner_says, module_rules_go_through_strings_and_old_saves |
| Copies and blueprints of things marked for upgrade have the new kind | Upgrade planner | same | lastround: copies_follow_an_upgrade_order |
| Plans can be opened and set like the building | Ghost | same | standin: a_plan_opens_like_the_machine_it_stands_for |
| Destroyed buildings leave a plan once construction robots are known | Ghost | simplified: such plans stay for good, in the real game for a week of game time | robots: damage_is_mended_with_packs_and_what_is_destroyed_is_built_again |
| Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z: building, removing, plans, settings, wires, turning | Undo and redo | same | interface: undoing_a_removal_leaves_a_ghost_that_the_item_fills; standin: turning_can_be_undone |

## Map, alerts and numbers

| What | Wiki page | State | Test |
|---|---|---|---|
| Seen from afar the world can be planned, set and marked, not touched | Remote view | same | remote: from_afar_the_hand_plans_and_the_right_button_marks |
| Items asked for from afar: robots put them into slots, or take out what lies there | Logistic network | same in use; a left click asks for a stack, a right click for one | afar: robots_fill_and_empty_a_machine_looked_at_from_afar, a_chest_is_filled_and_emptied_from_afar_and_an_order_can_be_taken_back |
| Changing the recipe of a machine that has things in it, from afar | Logistic network | simplified: refused until it is empty | |
| Wires from afar | Remote view | same | afar: wires_are_tied_from_afar_where_something_sees |
| Ctrl+F searches the map: tags, stops, recipes, ores | Map | same | afar: the_map_is_searched_for_tags_stops_products_and_ores |
| Without radar the picture is the last one seen | Map | same | remote: what_no_radar_sees_shows_as_the_map_has_it |
| Layers of the map are switched one by one | Map | same | standin: the_map_shows_the_layers_asked_for |
| Tags, moved by dragging; pins; zoom of the small map | Map, Controls | same | keys: tags_name_places_on_the_map; afar: a_tag_is_done_with_one_enter_and_given_up_with_escape; keys: a_pin_keeps_a_building_in_sight, shift_alt_wheel_zooms_the_small_map |
| Alerts beside the quickbar for 5 to 30 seconds; a click goes there; kinds are switched off | Alerts | same, but without sound there is nothing to mute | alerts: plans_without_robots_or_material_raise_alerts_that_lead_there, a_speakers_words_show_as_an_alert_for_ten_seconds |
| Production, fluids, buildings, pollution, kills; nine spans of time; click to choose lines | Production statistics | same | alerts: statistics_have_pages_for_fluids_pollution_and_kills, the_graph_over_the_whole_game_keeps_every_count |
| The rows give totals for all time, else how many a minute | Production statistics | same | lastround: all_time_statistics_are_totals |
| Technologies: queue, double click, order, goals several steps away | Research | same | interface: the_research_queue_runs_in_order, control_and_shift_put_a_technology_first; standin: two_clicks_on_a_technology_queue_it |
| Progress is kept when the research is changed | Research | same | details: opened_science_packs_last_through_a_change_of_research |

## Robots and the logistic network

| What | Wiki page | State | Test |
|---|---|---|---|
| Areas, speed, energy, charging, the effect of research | Roboport, Logistic robot, Construction robot | same | robots: robots_fly_and_charge_by_the_numbers |
| Networks join where logistic areas touch | Logistic network | same | robots: networks_join_where_their_logistic_areas_touch |
| Five chests and the order they are served in | Logistic network | same | robots: chests_are_served_in_the_right_order, storage_goes_by_its_filter_and_cargo_research_fills_the_robots |
| Requests with least and most, groups by name, multipliers, on and off | Logistic network | same | personal: groups_of_one_name_are_the_same_everywhere |
| Robots build, remove, upgrade, repair, exchange modules, lay floors and landfill, blow up cliffs, catch fish, pick up from the ground | Construction robot | same | robots: all; plans: robots_blow_up_cliffs_catch_fish_and_dig_out_landfill, things_on_the_ground_are_picked_up_by_robots |
| Without storage, marked things stay and an alert says so | Alerts | same | robots: without_a_storage_chest_marked_things_stay_and_the_player_is_told |
| Requests and trash of the player and of vehicles | Logistic network | same | personal: robots_bring_what_the_player_asks_for_and_take_the_trash, robots_supply_a_tank_and_take_its_trash |
| Shift or Ctrl+click in the inventory fills the trash slots while they are open | Player | same | lastround: quick_transfers_go_to_the_trash_slots_while_they_are_open |
| Shift+drag moves every stack passed over; the inventory is put in order afterwards | Controls | same | lastround: a_sweep_with_shift_moves_every_stack_it_passes |
| A roboport asks for a number of idle robots, by itself or in a named group | Roboport | same | standin: the_roboport_window_sets_how_many_robots_it_keeps, roboports_of_one_name_keep_the_same_number_of_robots |
| Robots are caught in the air with the right button and let go from the hand | Logistic robot | same for those of roboports; the player's own can't be caught | standin: a_robot_is_caught_in_the_air_and_let_go_again |
| L lists the networks, what they hold and what is missing | Logistic network | same | keys: l_shows_what_the_networks_have_and_still_need |

## Starting and keeping games

| What | Wiki page | State | Test |
|---|---|---|---|
| Nine presets, resources, water, cliffs, trees, starting area, enemies, evolution, expansion, pollution, difficulty | Map generator, World generator | same choices; the land is drawn by our own rules, so a seed gives another map than in the real game | menu: every_preset_stands_and_wrong_settings_are_refused, settings_change_the_world_the_way_they_say |
| A map as a line of text | Map exchange string format | simplified: works between our games only, not with strings of the real game | kept: a_map_is_told_by_its_string_and_made_again_from_it |
| Save, load, three saves made by itself | | same; 100 places, and only where the host allows saving | menu: a_game_is_saved_and_loaded_from_the_menu, saves_are_made_by_themselves_and_only_three_are_kept |
| Hints, tooltips and the list of controls name the keys in use | Controls | same | lastround: hints_name_the_keys_in_use |
| Messages while a window is open | | beside the window where there is room; the real game hides them behind it | by hand |
| A loaded game goes on as the saved one | | same | menu: a_loaded_game_goes_on_exactly_as_the_saved_one |
| Esc stops the game and opens the menu | | the menu, yes; whether time stops is up to the host | menu: escape_opens_the_menu_and_a_plain_game_offers_no_saves |
| Several players, controllers, map editor, mods | | missing on purpose | |

Left out because they belong to Space Age: surfaces, quality and its keys, elevated rails, platforms.
- The text of a blueprint exported before it is saved to the inventory or library leaves out its description.
- Statistics count the fuel burned by machines, not by vehicles and trains. Whether the real game counts those was not checked.
