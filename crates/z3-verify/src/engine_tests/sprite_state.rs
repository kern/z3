use crate::mapping::{OriginalAccess, OriginalImage};
use z3_engine::characters::sprite_state::*;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;

#[test]
fn action_delay_tick_preserves_other_fields_and_slots() {
    for slot in [0, 15] {
        let mut bytes = GameState::filled(0xa5);
        let mut game = Game::new(&mut bytes);
        game.set_sprite_main_delay(slot, 0);
        game.set_sprite_aux1_delay(slot, 1);
        game.set_sprite_aux2_delay(slot, 0xff);
        game.set_sprite_aux3_delay(slot, 0x80);
        let mut expected = game.memory().to_image();
        expected[0xe00 + slot] = 0;
        expected[0xe10 + slot] = 0xfe;
        expected[0xee0 + slot] = 0x7f;
        game.sprite_mut(slot).tick_action_delays();
        assert_eq!(game.memory().to_image(), expected);
    }
}

#[test]
fn cache_activation_observes_raw_patches_and_restores_only_declared_fields() {
    let mut bytes =
        GameState::from_image(&std::array::from_fn(|index| (index as u8).wrapping_mul(37)));
    let mut game = Game::new(&mut bytes);
    let slot = 15;
    game.set_sprite_state(slot, 9);
    game.set_sprite_pause(slot, 0);
    game.cache_sprite_for_transition(slot);
    // A replay patch to cached X is visible without any synchronization.
    game.write_u8(0x1d20 + slot, 0xee);
    let mut expected = game.memory().to_image();
    let saved = game.activate_cached_sprite(slot);
    assert_eq!(game.sprite(slot).x_low(), 0xee);
    game.set_sprite_x_low(slot, 0xa1);
    game.set_sprite_aux4_delay(slot, 0x77);
    game.set_sprite_unknown3(slot, 0x88);
    expected[0xf10 + slot] = 0x77;
    expected[0x1fa1c + slot] = 0x88;
    game.restore_sprite_transient(slot, saved);
    assert_eq!(game.memory().to_image(), expected);
    assert!(game.cached_sprite_present(slot));
    game.clear_cached_sprite(slot);
    assert!(!game.cached_sprite_present(slot));
}

#[test]
fn slot_identity_reverse_search_and_inactive_bytes_are_preserved() {
    assert_eq!(SpriteSlot::new(15).unwrap().index(), 15);
    assert_eq!(SpriteSlot::new(16), None);
    assert_eq!(SpriteSlot::new(0xff), None);
    assert_eq!(
        SpriteSlot::all()
            .rev()
            .map(SpriteSlot::index)
            .collect::<Vec<_>>(),
        (0..16).rev().collect::<Vec<_>>()
    );
    let mut bytes = GameState::from_image(&std::array::from_fn(|index| index as u8));
    let mut game = Game::new(&mut bytes);
    for slot in SpriteSlot::all() {
        game.sprites_mut().get(slot).set_state(0xff);
    }
    assert_eq!(game.sprites().find_inactive_rev(), None);
    game.set_sprite_state(3, 0);
    game.set_sprite_state(15, 0);
    let before = game.memory().to_image();
    assert_eq!(game.sprites().find_inactive_rev(), SpriteSlot::new(15));
    // Searching and reading an inactive slot must not initialize or clear it.
    let slot = game.sprites().get(SpriteSlot::new(15).unwrap());
    assert_eq!(slot.kind(), before[0xe20 + 15]);
    assert_eq!(slot.scratch_a(), before[0xd90 + 15]);
    assert_eq!(game.memory().to_image(), before);
    game.set_sprite_state(15, 0x80);
    assert_eq!(game.sprites().find_inactive_rev(), SpriteSlot::new(3));
}

#[test]
fn raw_words_alias_adjacent_slots_and_the_next_array() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_scratch_n_word(7, 0xabcd);
    assert_eq!(game.sprite(14).scratch_n(), 0xcd);
    assert_eq!(game.sprite(15).scratch_n(), 0xab);
    assert_eq!(game.sprite(7).scratch_n(), 0);
    assert_eq!(game.sprite(7).scratch_n_word(), 0xabcd);
    game.set_sprite_scratch_n(15, 0x12);
    assert_eq!(game.sprite(7).scratch_n_word(), 0x12cd);
    game.write_u16(0xd1f, 0x5678);
    assert_eq!(game.sprite(15).x_low(), 0x78);
    assert_eq!(game.sprite(0).y_high(), 0x56);
}

#[test]
fn legacy_sentinel_access_keeps_the_original_address_instead_of_clamping() {
    let mut bytes =
        GameState::from_image(&std::array::from_fn(|index| (index ^ (index >> 8)) as u8));
    let mut game = Game::new(&mut bytes);
    assert_eq!(game.sprite(0xff).x_low(), game.read_u8(0xd10 + 0xff));
    assert_eq!(game.sprite(0xff).z(), game.read_u8(0xf70 + 0xff));
    game.set_sprite_floor(0xff, 0xfe);
    assert_eq!(game.read_u8(0xf20 + 0xff), 0xfe);
    assert_ne!(game.sprite(15).floor(), 0xfe);
}

#[test]
fn named_slot_writes_match_the_whole_canonical_image() {
    let mut expected =
        GameState::from_image(&std::array::from_fn(|index| (index.wrapping_mul(37)) as u8));
    let mut actual = expected.clone();
    {
        let mut game = Game::new(&mut expected);
        for slot in [0, 7, 15, 0xff] {
            game.write_u8(0xd10 + slot, 0xfe);
            game.write_u8(0xd30 + slot, 0xff);
            game.write_u8(0xd00 + slot, 0x34);
            game.write_u8(0xd20 + slot, 0x12);
            game.write_u8(0xd70 + slot, 0xff);
            game.write_u8(0xd50 + slot, (-2i8) as u8);
            game.write_u8(0xdd0 + slot, 0xff);
            game.write_u8(0xe40 + slot, 0xa5);
            game.write_u8(0xe50 + slot, 0x80);
            game.write_u8(0xf50 + slot, 0x67);
            game.write_u8(0x1f9c2 + slot, 0x98);
            game.write_u16(0xbc0 + slot * 2, 0xabcd);
        }
    }
    {
        let mut game = Game::new(&mut actual);
        for slot in [0, 7, 15, 0xff] {
            game.set_sprite_x(slot, 0xfffe);
            game.set_sprite_y(slot, 0x1234);
            game.set_sprite_subpixel_x(slot, 0xff);
            game.set_sprite_velocity_x(slot, (-2i8) as u8);
            game.set_sprite_state(slot, 0xff);
            game.set_sprite_flags2(slot, 0xa5);
            game.set_sprite_health(slot, 0x80);
            game.set_sprite_cel_flags(slot, 0x67);
            game.set_sprite_scratch_i(slot, 0x98);
            game.set_sprite_scratch_n_word(slot, 0xabcd);
        }
    }
    assert_eq!(actual, expected);
}
