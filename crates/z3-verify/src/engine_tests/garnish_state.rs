use crate::mapping::WRAM_SIZE;
use crate::mapping::{OriginalAccess, OriginalImage};
use z3_engine::characters::garnish_state::*;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;

fn seeded() -> Box<[u8; WRAM_SIZE]> {
    let mut image = Box::new(std::array::from_fn(|i| {
        (i.wrapping_mul(37) ^ (i >> 8)) as u8
    }));
    crate::mapping::forget_the_rest(&mut image);
    image
}

#[test]
fn countdown_expiration_clears_only_kind_and_keeps_zero_live() {
    for slot in [0, 14, 15, 29, 127] {
        for remaining in [0u8, 1, 2, 255] {
            let mut bytes = seeded();
            bytes[0x1f800 + slot] = 5;
            bytes[0x1f90e + slot] = remaining;
            let mut expected = bytes.clone();
            if remaining != 0 {
                expected[0x1f90e + slot] = remaining - 1;
            }
            if remaining == 1 {
                expected[0x1f800 + slot] = 0;
            }
            let mut memory = GameState::from_image(&bytes);
            let mut game = Game::new(&mut memory);
            assert_eq!(game.garnish_mut(slot).tick_lifetime(), remaining == 1);
            assert_eq!(memory.to_image(), expected);
        }
    }
}

#[test]
fn all_fourteen_fields_preserve_aliases_and_every_other_byte() {
    macro_rules! field {
        ($get:ident, $set:ident, $address:literal) => {
            for slot in [0, 14, 15, 29, 30, 127, 255] {
                let bytes = seeded();
                let mut expected = bytes.clone();
                let value = bytes[$address + slot] ^ 0xff;
                expected[$address + slot] = value;
                let mut memory = GameState::from_image(&bytes);
                let mut game = Game::new(&mut memory);
                game.garnish_mut(slot).$set(value);
                assert_eq!(game.garnish(slot).$get(), value);
                assert_eq!(memory.to_image(), expected);
            }
        };
    }
    field!(kind, set_kind, 0x1f800);
    field!(y_low, set_y_low, 0x1f81e);
    field!(x_low, set_x_low, 0x1f83c);
    field!(y_high, set_y_high, 0x1f85a);
    field!(x_high, set_x_high, 0x1f878);
    field!(y_velocity, set_y_velocity, 0x1f896);
    field!(x_velocity, set_x_velocity, 0x1f8b4);
    field!(y_fraction, set_y_fraction, 0x1f8d2);
    field!(x_fraction, set_x_fraction, 0x1f8f0);
    field!(countdown, set_countdown, 0x1f90e);
    field!(source_sprite, set_source_sprite, 0x1f92c);
    field!(animation5, set_animation5, 0x1f94a);
    field!(floor, set_floor, 0x1f968);
    field!(cel_flags, set_cel_flags, 0x1f9fe);
    let bytes = seeded();
    let mut memory = GameState::from_image(&bytes);
    let mut game = Game::new(&mut memory);
    game.garnish_mut(30).set_kind(0x42);
    assert_eq!(game.garnish(0).y_low(), 0x42);
    game.garnish_mut(0).set_y_low(0xa7);
    assert_eq!(game.garnish(30).kind(), 0xa7);
}

#[test]
fn raw_slot_and_coordinate_writes_preserve_all_other_memory() {
    for slot in [0, 14, 15, 29, 30, 127, 255] {
        for value in [0, 0xff, 0x100, 0x7fff, 0x8000, 0xffff] {
            let actual = seeded();
            let mut expected = actual.clone();
            expected[0x1f83c + slot] = value as u8;
            expected[0x1f878 + slot] = (value >> 8) as u8;
            expected[0x1f81e + slot] = value as u8;
            expected[0x1f85a + slot] = (value >> 8) as u8;
            let mut memory = GameState::from_image(&actual);
            let mut game = Game::new(&mut memory);
            game.garnish_mut(slot).set_x(value);
            game.garnish_mut(slot).set_y(value);
            assert_eq!(game.garnish(slot).x(), value);
            assert_eq!(game.garnish(slot).y(), value);
            assert_eq!(memory.to_image(), expected);
        }
    }
}

#[test]
fn force_and_signed_limit_scans_do_not_reserve_or_clear_fields() {
    for free in 0..=SLOT_COUNT {
        let mut bytes = seeded();
        bytes[0x1f800..0x1f800 + SLOT_COUNT].fill(1);
        if free < SLOT_COUNT {
            bytes[0x1f800 + free] = 0;
        }
        let original = bytes.clone();
        let mut memory = GameState::from_image(&bytes);
        let game = Game::new(&mut memory);
        for limit in [-0x1f801, -0x1f800, -4, -1, 0, 1, 14, 15, 28, 29] {
            let expected = if (-0x1f800..=-1).contains(&limit) {
                limit
            } else if free < SLOT_COUNT && free as i32 <= limit {
                free as i32
            } else {
                -1
            };
            assert_eq!(game.garnish_find_free(limit), expected);
        }
        assert_eq!(
            game.garnish_find_free_force(),
            if free < SLOT_COUNT { free } else { 0 }
        );
        assert_eq!(memory.to_image(), original);
    }
}

#[test]
fn overwrite_signed_byte_fallback_and_alias_are_exhaustive() {
    for reset in [14, 29] {
        for initial in 0..=u8::MAX {
            let mut bytes = seeded();
            bytes[0xff8] = initial;
            let mut expected = bytes.clone();
            let decremented = initial.wrapping_sub(1);
            let result = if decremented >= 0x80 {
                reset
            } else {
                decremented
            };
            expected[0xff8] = result;
            let mut memory = GameState::from_image(&bytes);
            let mut game = Game::new(&mut memory);
            assert_eq!(
                game.garnish_advance_overwrite_cursor(reset),
                usize::from(result)
            );
            assert_eq!(game.read_u8(0xff8), result);
            assert_eq!(memory.to_image(), expected);
        }
    }
}

#[test]
fn shared_active_marker_is_not_a_slot_count_or_boolean() {
    for marker in [0, 1, 5, 19, 31, 255] {
        let bytes = seeded();
        let mut expected = bytes.clone();
        expected[0xfb4] = marker;
        let mut memory = GameState::from_image(&bytes);
        let mut game = Game::new(&mut memory);
        game.set_garnish_active_marker(marker);
        assert_eq!(game.read_u8(0xfb4), marker);
        game.write_u8(0xfb4, marker ^ 0xff);
        assert_eq!(game.garnish_active_marker(), marker ^ 0xff);
        expected[0xfb4] ^= 0xff;
        assert_eq!(memory.to_image(), expected);
    }
}
