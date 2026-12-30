# Testing & Known Gotchas

## TDD Workflow
Write/update failing test in `tests/engine_tests.rs` before editing `src/engine.rs`. Run `cmd /c build-all.bat` to verify all targets stay synced and warning-free.

## Current Test Suite (`tests/engine_tests.rs` — 50 tests)
- **Ballistics & wind:** `launch_velocity_scales_with_power_and_angles`, `shifting_wind_sine_and_gust_patterns`, `gravity_and_wind_deflect_arrow_in_flight`, `isometric_projection_places_downrange_right_and_down_and_height_up`, `arrow_screen_angle_tracks_climb_apex_and_descent`, `arrow_spawns_at_bow_hand_and_renders_nocked_arrow_behind_bow`.
- **Targets & scoring:** `concentric_ring_scoring_awards_bullseye_inner_outer_and_miss`, `cursor_aim_at_target_center_predicts_target_hit`, `target_hit_records_stuck_arrow_position_and_impact_angle`, `level_2_floating_target_moves_at_constant_speed_within_bounds`.
- **Archer & round flow:** `limited_arrows_decrements_and_ends_round`, `archer_pose_transitions_idle_charging_and_release`, `comic_shake_is_bounded_and_triggers_occasionally`, `hold_stamina_drains_faster_at_high_power_and_auto_releases_at_zero`, `round_timer_counts_down_from_fifteen_and_ends_round_at_zero`.
- **Level 3 seagulls & poles:** `level_3_uses_two_poles_eight_arrows_twenty_five_seconds_and_spawns_every_3s`, `seagull_hit_scoring_and_ground_vanish_free_pole_immediately`, `level_3_cursor_aim_stays_on_seagull_plane_and_arc_renders_in_front`, `level_3_seagulls_alternate_both_directions_and_pick_nearest_pole`.
- **Level 4 knights:** `level_4_knight_spawns_up_to_five_with_twelve_arrows_and_forty_seconds`, `level_4_knight_shield_and_foot_bounce_and_stagger`, `level_4_headshots_pop_helmet_then_kill_and_respawn_after_delay`, `level_4_second_headshot_removes_head_and_triggers_three_squirt_fountain`, `level_4_killed_knight_falls_to_knees_and_splatter_follows_neck`, `level_4_knight_kill_triggers_fixed_archer_head_splatter`, `level_4_knight_strikes_archer_and_ends_game`, `golden_knight_requires_max_power_for_helmet_awards_bonus_and_renders_gold`, `level_4_spawns_five_knights_with_exactly_one_golden`.
- **Level 5 knight summoner pair:** `level_5_spawns_pair_and_praying_knight_summons_then_advances`, `level_5_orbiting_seagull_blocks_arrow_and_resummons_after_5s`, `level_5_killing_normal_knight_keeps_seagull_orbiting_and_praying_knight_attacks`, `level_5_killing_praying_knight_stops_summoning_and_releases_seagull`, `level_5_pair_respawns_after_2_5s_and_renders_praying_sprite`.
- **Menus & parity:** `start_menu_blocks_charging_and_renders_title_card`, `level_select_lists_level_1_and_loads_config_into_playing`, `desktop_menus_match_web_design_and_expose_consistent_hit_rects`, `pause_and_round_over_menus_support_next_level_restart_main_menu_and_quit`.
- **Rendering & WASM/web parity:** `rendered_frame_excludes_sixel_sequences_and_matches_grid_height`, `contact_shadows_render_under_falling_helmet_and_fade_with_altitude`, `wasm_exports_drive_game_loop_and_render_valid_utf8`, `native_and_wasm_renderers_produce_identical_frames_with_arrow`, `native_and_wasm_match_one_to_one_on_both_levels_and_clock`, `web_bundle_matches_levels_and_avoids_stale_cache_first_sw`, `deploy_pages_workflow_separates_upload_and_deploy_jobs`, `web_spacebar_and_settings_modal_guards_are_wired`, `release_fire_blocks_when_paused_menu_or_round_over`, `level_3_preview_trajectory_reaches_seagulls_past_18m`, `tiny_grid_modals_render_without_underflow_panic`, `memory_index_links_resolve_to_existing_files`.

## Known Gotchas
- **No Sixel:** Windows Terminal prints raw DCS bytes; never emit `\x1bP` or `\x1b[?2026`.
- **Frame-rate-independent RNG:** Never hash `self.time` inside spawn logic; breaks native/WASM parity tests at differing tick sizes.
- **Overlapping web modals:** Always keep `draw_modals = false` in `wasm_render_frame()` and no hardcoded `class="modal-btn primary"` on modal buttons.
- **MSVC linker:** `link.exe` requires VS2022 `vcvars64.bat` (`build-all.bat` handles it). Cargo emits one harmless `the_hunter.pdb` filename collision notice between `cdylib` and bin.
- **PowerShell 5.1 baker scripts:** No `[Math]::Clamp` (use `Min`/`Max`). Use `Write-Host` (never `Write-Output`) inside functions that `return` strings.
- **Aim arc cutout:** Overlay `'·'` on Level 3 draws with `#0c0c0e` background, leaving a 1-cell dark dot when crossing bright pole pixels.
- **Web `[ QUIT ]`:** Returns to Main Menu (browsers block closing tabs).
- **GitHub Pages `Found 0` / `Found 2` `github-pages` artifact:** Happens if `upload-pages-artifact` and `deploy-pages` share one job and a failed run is re-run (uploads a second artifact into the same run). Keep `build` and `deploy` split in `.github/workflows/deploy-pages.yml` (enforced by `deploy_pages_workflow_separates_upload_and_deploy_jobs`); recover by triggering a **fresh** run, never re-running a run with duplicate artifacts.
- **Old `Pure%20Code` typo dir:** Stray folder outside workspace from an early write; ignore it.
