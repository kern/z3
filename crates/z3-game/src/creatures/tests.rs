use super::*;
use z3_verify::mapping::OriginalPlace;

struct FaerieCel;
impl crate::dwellers::DwellersRuntime for FaerieCel {}
impl z3_engine::characters::sprite::SpriteHooks for FaerieCel {}
impl CreaturesRuntime for FaerieCel {
    fn prep_cel_with_flags(&mut self, _: &mut Game<'_>, _: usize) -> Option<(u8, u8, u8)> {
        Some((0x80, 0x40, 0x30))
    }
}
#[test]
fn fairy_queen_draw_uses_local_cel_pointer() {
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    game.drawing_mut().cursor = 0x830;
    game.drawing_mut().size_cursor = 0xa2c;
    let mut runtime = FaerieCel;
    Creatures {
        game: &mut game,
        runtime: &mut runtime,
    }
    .faerie_queen_draw(5);
    assert_eq!(game.drawing().cursor, 0x830);
    assert_eq!(game.drawing().size_cursor, 0xa2c);
    assert_eq!(game.get_u8(at::CEL_BUF + 0x30), 0x90);
}
struct Rt;
impl crate::dwellers::DwellersRuntime for Rt {}
impl z3_engine::characters::sprite::SpriteHooks for Rt {}
impl CreaturesRuntime for Rt {}

struct StatefulCel;
impl crate::dwellers::DwellersRuntime for StatefulCel {}
impl z3_engine::characters::sprite::SpriteHooks for StatefulCel {}
impl CreaturesRuntime for StatefulCel {
    fn prep_cel_with_flags_wide(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
    ) -> Option<(u16, u16, u8)> {
        Some((0x20, 0x30, 0x70))
    }

    fn emit_cel_wide(
        &mut self,
        game: &mut Game<'_>,
        _k: usize,
        x: u16,
        y: u16,
        character: u8,
        flags: u8,
    ) {
        let index = crate::cel::current_index(game);
        crate::cel::set_helper0(game, index, x, y, character, flags, 0);
        game.drawing_mut().cursor = game.drawing().cursor.wrapping_add(4);
        game.drawing_mut().size_cursor = game.drawing().size_cursor.wrapping_add(1);
    }
}

#[test]
fn poe_draw_writes_current_entry_without_advancing_global_cel_cursors() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    let mut rt = StatefulCel;
    game.drawing_mut().cursor = at::CEL_BUF.address() as u16 + 13 * 4;
    game.drawing_mut().size_cursor = at::BYTEWISE_EXTENDED_CEL.address() as u16 + 13;
    game.set_sprite_scratch_d(0, 0);
    game.set_sprite_subtype2(0, 0);
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };

    bank.poe_draw(0);

    assert_eq!(
        bank.game.drawing().cursor,
        at::CEL_BUF.address() as u16 + 13 * 4
    );
    assert_eq!(
        bank.game.drawing().size_cursor,
        at::BYTEWISE_EXTENDED_CEL.address() as u16 + 13
    );
    let entry = crate::cel::read(bank.game, 13);
    assert_eq!(
        (entry.x, entry.y, entry.charnum, entry.flags),
        (0x29, 0x39, 0x7c, 0x72)
    );
}

#[test]
fn book_fall_state_uses_signed_bounce_and_quarter_velocity() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_state(0, 9);
    let mut rt = Rt;
    game.set_sprite_ai_state(0, 2);
    game.set_sprite_z(0, 0xff);
    game.set_sprite_velocity_z(0, 0xf1);
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.sprite_book_of_mudora(0);
    assert_eq!(bank.game.sprite(0).z(), 0);
    assert_eq!(bank.game.sprite(0).velocity_z(), 4);
}

#[test]
fn dark_world_enemy_prep_selects_exact_parallel_stats() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    let mut rt = Rt;
    game.cast_mut().in_second_world = 1;
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.sprite_prep_keese(3);
    assert_eq!(bank.game.sprite(3).bump_damage(), 0x85);
    assert_eq!(bank.game.sprite(3).health(), 4);
    assert_eq!(bank.game.sprite(3).flags5(), 7);
}

#[test]
fn lumberjack_tree_landing_enters_leaf_phase_with_wrapping_velocity() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_state(0, 9);
    let mut rt = Rt;
    game.set_sprite_ai_state(0, 1);
    game.set_sprite_velocity_z(0, 1);
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.sprite_lumberjack_tree(0);
    assert_eq!(bank.game.sprite(0).ai_state(), 2);
    assert_eq!(bank.game.sprite(0).velocity_x(), (-4i8) as u8);
    assert_eq!(bank.game.sounds().effect_b, 0x1b);
}

#[test]
fn roller_prep_preserves_complemented_bit_and_wrapping_flag_increment() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    let mut rt = Rt;
    game.set_sprite_x_low(2, 0);
    game.set_sprite_flags4(2, 0xff);
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.sprite_prep_roller_left_right(2);
    assert_eq!(bank.game.sprite(2).ai_state(), 1);
    assert_eq!(bank.game.sprite(2).flags4(), 0);
    assert_eq!(bank.game.sprite(2).scratch_d(), 1);
}

#[test]
fn nice_bee_is_removed_when_any_bottle_contains_a_good_bee() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    let mut rt = Rt;
    game.set_sprite_state(5, 9);
    game.pack_mut().bottles[0x2] = 8;
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.sprite_prep_nice_bee(5);
    assert_eq!(bank.game.sprite(5).state(), 0);
    assert_eq!(bank.game.sprite(5).scratch_e(), 1);
    assert_eq!(bank.game.sprite(5).ignore_projectile(), 1);
}

#[test]
fn initializer_dispatches_local_prep_after_loading_and_incrementing_state() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    let mut rt = Rt;
    game.set_sprite_kind(4, 0x62);
    game.set_sprite_state(4, 9);
    game.set_sprite_x_low(4, 0xfd);
    game.set_sprite_y_low(4, 0xfe);
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.sprite_module_initialize(4);
    assert_eq!(bank.game.sprite(4).state(), 10);
    assert_eq!(bank.game.sprite(4).x_low(), 3);
    assert_eq!(bank.game.sprite(4).y_low(), 4);
}

#[test]
fn giant_moldorm_death_wait_preserves_aux_timer_quirk() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    let mut rt = Rt;
    game.set_sprite_state(2, 9);
    game.set_sprite_ai_state(2, 3);
    game.set_sprite_aux4_delay(2, 7);
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.sprite_09_giant_moldorm(2);
    assert_eq!(bank.game.sprite(2).hit_timer(), 0xe7);
    assert_eq!(bank.game.sprite(2).state(), 9);
}

#[test]
fn cucco_calm_uses_exact_keese_velocity_ring() {
    struct ZeroRandom;
    impl crate::dwellers::DwellersRuntime for ZeroRandom {}
    impl z3_engine::characters::sprite::SpriteHooks for ZeroRandom {}
    impl CreaturesRuntime for ZeroRandom {}
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    let mut rt = ZeroRandom;
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.cucco_calm(0);
    assert_eq!(bank.game.sprite(0).velocity_x(), 0);
    assert_eq!(bank.game.sprite(0).velocity_y(), (-16i8) as u8);
    assert_eq!(bank.game.sprite(0).main_delay(), 0x10);
    assert_eq!(bank.game.sprite(0).ai_state(), 1);
}

#[test]
fn hint_payment_uses_goal_counter_and_exact_twenty_rupee_threshold() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    let mut rt = Rt;
    game.pack_mut().money = 19;
    let bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    assert!(!bank.game.pay(20));
    assert_eq!(bank.game.pack().money, 19);
    bank.game.pack_mut().money = 20;
    assert!(bank.game.pay(20));
    assert_eq!(bank.game.pack().money, 0);
}

#[test]
fn flute_quaver_uses_wrapping_signed_horizontal_acceleration() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_state(0, 9);
    let mut rt = Rt;
    game.scene_mut().frame = 0x20;
    game.cast_mut().slot = 0;
    game.set_sprite_velocity_x(0, 0);
    game.set_sprite_main_delay(0, 1);
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.sprite_flute_kid_quaver(0);
    assert_eq!(bank.game.sprite(0).velocity_x(), 0xff);
}

#[test]
fn smithy_hammer_cycle_preserves_postdecrement_zero_trigger() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_state(0, 9);
    let mut rt = Rt;
    game.set_sprite_ai_state(0, 7);
    game.set_sprite_scratch_a(0, 4);
    game.set_sprite_scratch_b(0, 0);
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.smithy_main(0);
    assert_eq!(bank.game.sprite(0).scratch_a(), 5);
    assert_eq!(bank.game.sprite(0).graphics(), 3);
    assert_eq!(bank.game.sprite(0).scratch_b(), 16);
}

#[test]
fn hobo_smoke_rotates_only_high_cel_flag_bits() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_state(0, 9);
    let mut rt = Rt;
    game.scene_mut().frame = 0x20;
    game.set_sprite_cel_flags(0, 0x2a);
    game.set_sprite_main_delay(0, 1);
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.sprite_hobo_smoke(0);
    assert_eq!(bank.game.sprite(0).cel_flags(), 0xaa);
}

#[test]
fn happiness_pond_bomb_upgrade_uses_hex_capacity_and_advances_palette_state() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    let mut rt = Rt;
    game.set_sprite_ai_state(0, 8);
    game.pack_mut().bomb_upgrades = 2;
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.sprite_happiness_pond(0);
    assert_eq!(bank.game.pack().bomb_upgrades, 3);
    assert_eq!(bank.game.pack().bomb_refill, 0x25);
    assert_eq!(bank.game.dialogue().digits[0], 0x25);
    assert_eq!(bank.game.sprite(0).ai_state(), 9);
}

#[test]
fn maze_timer_carries_from_low_word_after_exact_sixty_three_ticks() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_state(0, 9);
    let mut rt = Rt;
    game.set_sprite_ai_state(0, 2);
    game.set_sprite_scratch_a(0, 62);
    game.set_u16(at::TRAIL_SCRATCH + 0x3a4, 0xffff);
    let mut bank = Creatures {
        game: &mut game,
        runtime: &mut rt,
    };
    bank.sprite_maze_game_lady(0);
    assert_eq!(bank.game.sprite(0).scratch_a(), 0);
    assert_eq!(bank.game.get_u16(at::TRAIL_SCRATCH + 0x3a4), 0);
    assert_eq!(bank.game.get_u16(at::TRAIL_SCRATCH + 0x3a6), 1);
}
