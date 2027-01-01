use super::*;
use crate::game_state::GameState;

#[test]
fn bit_sum4_matches_the_c_nibble_popcount() {
    for value in 0..=u8::MAX {
        assert_eq!(bit_sum4(value), (value & 0x0f).count_ones() as u8);
    }
}
struct Rt;
impl PlayerRuntime for Rt {}
#[derive(Default)]
struct RecordingRt {
    calls: Vec<&'static str>,
}
struct LandingRt;
impl PlayerRuntime for LandingRt {
    fn tile_detect_movement_y(&mut self, game: &mut Game<'_>, _direction: u8) {
        game.ground_mut().plain = 7
    }
}
#[derive(Default)]
struct SpellRt {
    ether_position: Option<(u16, u16)>,
    bombos_position: Option<(u16, u16)>,
}
impl PlayerRuntime for SpellRt {
    fn ancilla_add_ether_spell(&mut self, game: &mut Game<'_>, _type_: u8, _arg: u8) {
        self.ether_position = Some((game.hero().x, game.hero().y))
    }
    fn ancilla_add_bombos_spell(&mut self, game: &mut Game<'_>, _type_: u8, _arg: u8) {
        self.bombos_position = Some((game.hero().x, game.hero().y))
    }
}
impl PlayerRuntime for RecordingRt {
    fn tile_detect_movement_x(&mut self, _game: &mut Game<'_>, _direction: u8) {
        self.calls.push("x")
    }
    fn tile_detect_movement_y(&mut self, _game: &mut Game<'_>, _direction: u8) {
        self.calls.push("y")
    }
    fn tile_detect_reset_state(&mut self, _game: &mut Game<'_>) {
        self.calls.push("reset")
    }
    fn tile_detection_execute(&mut self, _game: &mut Game<'_>, _x: u16, _y: u16, _bits: u8) {
        self.calls.push("execute")
    }
}
#[test]
fn tables_match_header_contract() {
    assert_eq!(SWIMMING_TAB1, [2, 0, 1, 0]);
    assert_eq!(SWIMMING_TAB2, [32, 8]);
    assert_eq!(LINK_SPIN_GRAPHICS_BY_DIR.len(), 48)
}
#[test]
fn push_block_tile_table_matches_c_payload() {
    let hash = PUSH_BLOCK_TILE_SOLID
        .iter()
        .fold(0x811c_9dc5u32, |hash, &byte| {
            (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
        });
    assert_eq!(PUSH_BLOCK_TILE_SOLID.len(), 256);
    assert_eq!(hash, 0x7be4_20db)
}
#[test]
fn swim_gate_selects_indoor_submodule() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.scene_mut().indoors = 1;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.check_ability_to_swim();
    assert_eq!(p.game.scene().step, 20);
    assert_eq!(p.game.hero().hidden, 12)
}
#[test]
fn double_layer_translation_round_trips_and_adds_velocity() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.room_mut().collision = 2;
    game.hero_mut().y = 0x100;
    game.hero_mut().x = 0x200;
    game.camera_mut().front_y = 0x30;
    game.camera_mut().back_y = 0x10;
    game.camera_mut().front_x = 0x50;
    game.camera_mut().back_x = 0x20;
    game.hero_mut().direction = 1;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    assert!(p.check_if_room_needs_double_layer_check());
    assert_eq!(p.game.hero().y, 0x120);
    assert_eq!(p.game.hero().x, 0x230);
    p.game.hero_mut().x = 0x232;
    p.game.hero_mut().y = 0x123;
    p.create_velocity_from_moving_background();
    assert_eq!(p.game.hero().y, 0x103);
    assert_eq!(p.game.hero().x, 0x202);
    assert_eq!(p.game.hero().step_y, 3);
    assert_eq!(p.game.hero().step_x, 2);
    assert_eq!(p.game.hero().layer, 0)
}
#[test]
fn direction_masks_preserve_facing_axis_priority() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().direction = 5;
    game.hero_mut().facing = 4;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.player_limit_directions_inner();
    assert_eq!(p.game.hero().direction, 5);
    assert_eq!(p.game.hero().slants, 2)
}

#[test]
fn slope_runners_preserve_axis_order_and_skip_masked_axes() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = RecordingRt::default();
    game.hero_mut().step_y = 1;
    game.hero_mut().step_x = 1;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.run_slope_collision_checks_vertical_first();
    assert_eq!(p.runtime.calls, ["y", "x"]);
    p.runtime.calls.clear();
    p.game.hero_mut().slides_along = 0x20;
    p.run_slope_collision_checks_vertical_first();
    assert_eq!(p.runtime.calls, ["x"]);
    p.runtime.calls.clear();
    p.game.hero_mut().slides_along = 0;
    p.run_slope_collision_checks_horizontal_first();
    assert_eq!(p.runtime.calls, ["x", "y"])
}

#[test]
fn tile_main_handler_uses_facing_probe_and_grass_early_return() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = RecordingRt::default();
    game.room_mut().tile_mask = 0xffff;
    game.hero_mut().x = 0x100;
    game.hero_mut().y = 0x200;
    game.ground_mut().grass = 1;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.tile_detect_main_handler(0);
    assert_eq!(p.runtime.calls, ["reset", "execute"]);
    assert_eq!(p.game.hero().wades_in, 2)
}

#[test]
fn cardinal_collision_reconstructs_velocity_and_direction_from_safe_position() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = RecordingRt::default();
    game.room_mut().tile_mask = 0xffff;
    game.hero_mut().y = 0x101;
    game.hero_mut().x = 0x0ff;
    game.hero_mut().safe_y_low = 0;
    game.hero_mut().safe_x_low = 0;
    game.hero_mut().action = PlayerState::Hookshot as u8;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_handle_cardinal_collision();
    assert_eq!(p.game.hero().step_y, 1);
    assert_eq!(p.game.hero().step_x, -1);
    assert_eq!(p.game.hero().direction, 6)
}

#[test]
fn diagonal_kickback_clears_stale_deadlock_without_two_axes() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().step_x = 1;
    game.hero_mut().step_y = 0;
    game.hero_mut().stuck_on_slant = 0xff;
    game.hero_mut().slides_along = 0x3f;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_handle_diagonal_kickback();
    assert_eq!(p.game.hero().stuck_on_slant, 0);
    assert_eq!(p.game.hero().slides_along, 0)
}

#[test]
fn ledge_timer_wraps_and_reports_hop_without_restoring_position() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().ledge_delay = 0;
    game.hero_mut().y = 0x1234;
    game.hero_mut().x = 0x5678;
    game.hero_mut().previous_y = 0xabcd;
    game.hero_mut().previous_x = 0xef01;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    assert!(p.run_ledge_hop_timer());
    assert_eq!(p.game.hero().ledge_delay, 19);
    assert_eq!(p.game.hero().y, 0x1234);
    assert_eq!(p.game.hero().x, 0x5678)
}

#[test]
fn perpendicular_door_x_preserves_original_signed_velocity_quirk() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.work_mut().walls = 1;
    game.hero_mut().y = 0x80;
    game.hero_mut().step_x = 2;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    assert_eq!(p.change_axis_of_perpendicular_door_movement_x(), -2);
    assert_eq!(p.game.hero().y, 0x7e);
    assert_eq!(p.game.hero().facing, 0)
}

#[test]
fn tile_rebound_sets_axis_velocity_and_clears_colliding_input_axis() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().moves_towards = 2;
    game.hero_mut().step_y = 9;
    game.hero_mut().step_x = 7;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_apply_tile_rebound();
    assert_eq!(p.game.hero().speed_x, 24);
    assert_eq!(p.game.hero().speed_y, 0);
    assert_eq!(p.game.hero().step_y, 0);
    assert_eq!(p.game.hero().step_x, 7);
    assert_eq!(p.game.hero().knocked_back_for, 24)
}

#[test]
fn change_z_preserves_negative_landing_sentinels() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().speed_z = -2;
    game.hero_mut().z = 0x8081;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.player_change_z(2);
    assert_eq!(p.game.hero().z, 0xffff);
    assert_eq!(p.game.hero().speed_z, -1);
    p.game.hero_mut().z = 0x8001;
    p.game.hero_mut().speed_z = -2;
    p.player_change_z(2);
    assert_eq!(p.game.hero().z, 0x8001);
    assert_eq!(p.game.hero().speed_z, -4);
    p.game.hero_mut().z = 0;
    p.game.hero_mut().speed_z = -2;
    p.player_change_z(2);
    assert_eq!(p.game.hero().speed_z, -2)
}

#[test]
fn diagonal_north_landing_search_uses_original_distance_tables() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = LandingRt;
    game.hero_mut().y = 100;
    game.hero_mut().x = 200;
    game.hero_mut().safe_y_low = 90;
    game.hero_mut().moves_towards = 2;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_find_valid_landing_tile_diagonal_north();
    assert_eq!(p.game.hero().y, 100);
    assert_eq!(p.game.hero().x, 200);
    assert_eq!(p.game.hero().speed_y, -16);
    assert_eq!(p.game.hero().speed_x, -16);
    assert_eq!(p.game.hero().speed_z, 32);
    assert_eq!(p.game.hero().action, 13)
}

#[test]
fn push_block_timeout_does_not_reset_before_signed_underflow() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.scene_mut().indoors = 1;
    game.ground_mut().replaceable = 1;
    game.hero_mut().grave_push_delay = 3;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.handle_moving_push_blocks(false);
    assert_eq!(p.game.hero().grave_push_delay, 2)
}

#[test]
fn tablet_spells_use_scripted_coordinates_then_restore_link() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = SpellRt::default();
    game.hero_mut().x = 0x1234;
    game.hero_mut().y = 0x5678;
    game.hero_mut().set_medal_timer(161);
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_state_receiving_ether();
    assert_eq!(p.runtime.ether_position, Some((0x6b0, 0x37)));
    assert_eq!(p.game.hero().x, 0x1234);
    assert_eq!(p.game.hero().y, 0x5678);
    p.game.hero_mut().set_medal_timer(161);
    p.link_state_receiving_bombos();
    assert_eq!(p.runtime.bombos_position, Some((0x378, 0xeb0)));
    assert_eq!(p.game.hero().x, 0x1234);
    assert_eq!(p.game.hero().y, 0x5678)
}

#[test]
fn edge_transition_restores_previous_coordinates_and_stops_recoil() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().action = PlayerState::RecoilOther as u8;
    game.hero_mut().knocked_back_for = 1;
    game.hero_mut().speed_y = 9;
    game.hero_mut().speed_x = 7;
    game.hero_mut().previous_y = 0x1111;
    game.hero_mut().previous_x = 0x2222;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    assert!(p.link_check_for_edge_screen_transition());
    assert_eq!(p.game.hero().y, 0x1111);
    assert_eq!(p.game.hero().x, 0x2222);
    assert_eq!(
        p.game.hero().speed_y.cast_unsigned() | p.game.hero().speed_x.cast_unsigned(),
        0
    );
    assert_eq!(p.game.hero().recoil_bounces, 3)
}

#[test]
fn velocity_pipeline_uses_signed_fixed_point_and_saves_unmoved_coordinates() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().x = 0x1200;
    game.hero_mut().y = 0x3400;
    game.hero_mut().direction = 1;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_handle_velocity();
    assert_eq!(p.game.hero().speed_x, 24);
    assert_eq!(p.game.hero().x, 0x1201);
    assert_eq!(p.game.hero().fraction_x, 0x80);
    assert_eq!(p.game.hero().safe_x_low, 0);
    assert_eq!(p.game.hero().safe_x_high, 0x12);
    assert_eq!(p.game.hero().step_x, 1);
    assert_eq!(p.game.hero().z, 0xffff)
}

#[test]
fn move_position_preserves_negative_subpixel_borrow() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().speed_x = -1;
    game.hero_mut().speed_y = 1;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_move_position();
    assert_eq!(p.game.hero().x, 0xffff);
    assert_eq!(p.game.hero().fraction_x, 0xf0);
    assert_eq!(p.game.hero().y, 0);
    assert_eq!(p.game.hero().fraction_y, 0x10);
    assert_eq!(p.game.hero().step_x, -1)
}

#[test]
fn moving_floor_and_conveyor_keep_their_distinct_subpixel_rules() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.room_mut().collision = 1;
    game.hero_mut().move_checks = 3;
    game.hero_mut().z = 0xffff;
    game.room_mut().floor_speed_y = 0x00ff;
    game.room_mut().floor_speed_x = 1;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_handle_moving_floor();
    assert_eq!(p.game.hero().direction, 9);
    assert_eq!(p.game.hero().y, 0x00ff);
    assert_eq!(p.game.hero().x, 1);

    p.game.hero_mut().y = 0x0100;
    p.game.hero_mut().x = 0x0200;
    p.game.hero_mut().on_conveyor_belt = 1;
    p.game.room_mut().floor_fraction[0] = 0;
    p.game.room_mut().floor_fraction[0x1] = 0x55;
    p.game.hero_mut().direction = 0;
    p.link_apply_conveyor();
    assert_eq!(p.game.hero().y, 0x00ff);
    assert_eq!(p.game.room().floor_fraction[0], 0x80);
    assert_eq!(p.game.hero().x, 0x0200);
    assert_eq!(p.game.room().floor_fraction[0x1], 0x55);
    assert_eq!(p.game.hero().direction, 8)
}

#[test]
fn camera_delta_uses_split_safe_coordinate_high_bytes() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().y = 0x1200;
    game.hero_mut().x = 0x34ff;
    game.hero_mut().safe_y_high = 0x13;
    game.hero_mut().safe_x_high = 0x33;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.apply_links_movement_to_camera();
    assert!(p.applied_movement_to_camera);
    assert_eq!(p.game.hero().screen_step_y, 0xff);
    assert_eq!(p.game.hero().screen_step_x, 1)
}

#[test]
fn reset_properties_c_clears_full_width_misc_tile_accumulator() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.ground_mut().misc = 0xffff;
    game.hero_mut().tool_buttons = 0xff;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_reset_properties_c();
    assert_eq!(p.game.ground().misc, 0);
    assert_eq!(p.game.hero().tool_buttons, 0)
}

#[test]
fn sleeping_countdown_does_not_tick_while_a_submodule_is_active() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().bed_state = 1;
    game.hero_mut().dash_delay = 3;
    game.scene_mut().step = 1;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_state_sleeping();
    assert_eq!(p.game.hero().dash_delay, 3)
}

#[test]
fn swim_acceleration_rounds_up_to_the_original_step_table() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.buttons_mut().held = 8;
    game.set_u16(at::SWIMCOLL_VAR7, 225);
    game.set_u16(at::SWIMCOLL_VAR9, 384);
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_handle_swim_accels();
    assert_eq!(p.game.get_u16(at::SWIMCOLL_VAR9), 256)
}

#[test]
fn cape_preserves_original_zero_magic_underflow_without_bugfix_feature() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().wears_cape = 1;
    game.hero_mut().cape_cost_delay = 1;
    game.hero_mut().transforms_for = 1;
    game.pack_mut().magic = 0;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_item_cape();
    assert_eq!(p.game.pack().magic, 0xff);
    assert_eq!(p.game.hero().wears_cape, 1)
}

#[test]
fn gravestone_barrier_pushes_link_to_bottom_edge_and_accumulates_y_velocity() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.set_ancilla_x_low(0, 0x00);
    game.set_ancilla_x_high(0, 0x01);
    game.set_ancilla_y_low(0, 0x00);
    game.set_ancilla_y_high(0, 0x02);
    game.hero_mut().x = 0x100;
    game.hero_mut().y = 0x208;
    game.hero_mut().step_y = 3;
    game.hero_mut().facing = 6;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.gravestone_act_as_barrier(0);
    assert_eq!(p.game.hero().y, 0x210);
    assert_eq!(p.game.hero().step_y, 11);
    assert_eq!(p.game.hero().pushes & 4, 4);
    assert_eq!(p.game.hero().facing, 2)
}

#[test]
fn red_potion_consumption_enters_refill_module_and_replaces_bottle() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.buttons_mut().pressed = 0x40;
    game.pack_mut().bottle = 1;
    game.pack_mut().bottles[0] = 3;
    game.pack_mut().max_health = 0x50;
    game.pack_mut().health = 0x30;
    game.scene_mut().module = 7;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_item_bottle();
    assert_eq!(p.game.pack().bottles[0], 2);
    assert_eq!(p.game.scene().interrupted, 7);
    assert_eq!(p.game.scene().module, 14);
    assert_eq!(p.game.scene().step, 4);
    assert_eq!(p.game.menu().heart_countdown, 7)
}

#[test]
fn recoil_jump_entry_runs_the_shared_landing_cleanup() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    let hero = game.hero_mut();
    hero.recoil = 0xff;
    hero.gait = 0xff;
    hero.keeps_facing = 0xff;
    hero.item_in_hand = 0xff;
    hero.item_pose = 0xff;
    hero.action_step = 0xff;
    hero.untouchable = 0xff;
    hero.electrocuted = 0xff;
    (game.hero_mut().speed_x, game.hero_mut().speed_y) = (-1, -1);
    game.hero_mut().action = PlayerState::RecoilOther as u8;
    game.hero_mut().layer = 2;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_handle_recoil_and_timer(true);
    assert_eq!(p.game.hero().z, 0);
    for address in [
        at::LINK_AUXILIARY_STATE,
        at::LINK_SPEED_SETTING,
        at::LINK_CANT_CHANGE_DIRECTION,
        at::LINK_ITEM_IN_HAND,
        at::LINK_POSITION_MODE,
        at::PLAYER_HANDLER_TIMER,
        at::LINK_DISABLE_SPRITE_DAMAGE,
        at::LINK_ELECTROCUTE_ON_TOUCH,
    ] {
        assert_eq!(p.game.get_u8(address), 0, "{address:?}");
    }
    assert_eq!((p.game.hero().speed_x, p.game.hero().speed_y), (0, 0));
    assert_eq!(p.game.hero().layer, 0);
}

#[test]
fn victory_spin_selects_direction_table_and_enters_first_delay() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().facing = 4;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_animate_victory_spin();
    assert_eq!(p.game.hero().action, PlayerState::SpinAttacking as u8);
    assert_eq!(p.game.hero().spin_pose, 24);
    assert_eq!(p.game.hero().spell_frame, LINK_SPIN_GRAPHICS_BY_DIR[24]);
    assert_eq!(p.game.hero().swing_delay, 2);
    assert_eq!(p.game.hero().tool_buttons, 0x80);
}

#[test]
fn desert_prayer_sets_the_complete_module_and_animation_contract() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.scene_mut().module = 7;
    game.hero_mut().keeps_facing = 0x80;
    game.hero_mut().direction = 0xff;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_perform_prayer();
    assert_eq!(
        (
            p.game.scene().interrupted,
            p.game.scene().module,
            p.game.scene().step
        ),
        (7, 14, 5)
    );
    assert_eq!((p.game.hero().tool_timer, p.game.hero().carries), (22, 2));
    assert_eq!((p.game.sounds().ambient, p.game.sounds().song), (17, 242));
    assert_eq!(p.game.hero().keeps_facing, 0x81);
    assert_eq!(p.game.hero().direction, 0xf0);
}

#[test]
fn exiting_dash_uses_the_dash_countdown_not_the_sword_delay() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().dash_delay = 15;
    game.hero_mut().swing_delay = 7;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_state_exiting_dash();
    assert_eq!(p.game.hero().dash_delay, 16);
    assert_eq!(p.game.hero().swing_delay, 7);
}

#[test]
fn horizontal_hop_selects_direction_from_signed_x_velocity() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().speed_x = -1;
    game.hero_mut().jump_speed_z = 4;
    game.hero_mut().set_jump_z_low(0x20);
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_state_hopping_horizontally_ow();
    assert_eq!(p.game.hero().direction, 6);
    assert_eq!(p.game.hero().keeps_facing, 0);
    assert_eq!(p.game.hero().wades_in, 0);
}

#[test]
fn upward_collision_snap_preserves_signed_c_integer_promotion() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().y = 0x0dca;
    game.ground_mut().probes[0] = 2;
    game.hero_mut().step_y = -2;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_add_in_velocity_y_falling();
    assert_eq!(p.game.hero().y, 0x0dd0);
}

#[test]
fn pending_sprite_damage_is_applied_before_player_dispatch() {
    let mut b = GameState::default();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.hero_mut().damage = 8;
    game.pack_mut().health = 0x88;
    game.hero_mut().action = 22;
    let mut p = Player {
        game: &mut game,
        runtime: &mut rt,
        applied_movement_to_camera: false,
    };
    p.link_control_handler();
    assert_eq!(p.game.hero().damage, 0);
    assert_eq!(p.game.pack().health, 0x80);
    assert_eq!(p.game.hero().blinks_for, 58);
    assert_eq!(p.game.cast().hits_on_hero, 1);
}

#[test]
fn recoil_do_while_shifts_twice_only_for_counter_one() {
    assert_eq!(recoil_z_velocity(36, 1), 9);
    assert_eq!(recoil_z_velocity(36, 2), 18);
    assert_eq!(recoil_z_velocity(36, 3), 18);
}
