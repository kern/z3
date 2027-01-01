use crate::mapping::{OriginalAccess, OriginalImage, OriginalPlace};
use z3_engine::fields::{self as at};
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::hero::swim_state::*;

#[test]
fn all_six_fields_exhaustive_little_endian_codec_and_live_byte_aliases() {
    check_every_field_codec();
}

#[test]
fn exhaustive_mode_codec_and_low_byte_are_live_without_gap_writes() {
    let mut bytes = GameState::filled(0xa5);
    let mut game = Game::new(&mut bytes);
    for axis in SwimAxis::FORWARD {
        let address = 0x32b + axis.index() * 2;
        for value in 0..=u16::MAX {
            game.set_swim_acceleration_mode(axis, value);
            assert_eq!(game.swim_axis(axis).acceleration_mode(), value);
            assert_eq!(game.read_u16(address), value);
            assert_eq!(game.swim_axis(axis).mode_low(), value as u8);
            game.set_swim_mode_low(axis, 0x5a);
            assert_eq!(
                game.swim_axis(axis).acceleration_mode(),
                (value & 0xff00) | 0x5a
            );
        }
    }
    assert_eq!(game.read_u8(0x32a), 0xa5);
    assert_eq!(game.read_u8(0x32e), 0xff);
    assert_eq!(game.read_u8(0x333), 0xa5);
}

#[test]
fn reset_preserves_every_other_memory_byte_including_both_direction_words() {
    let mut bytes = GameState::filled(0xa5);
    let mut expected = bytes.clone();
    for address in [
        0x32f, 0x331, 0x326, 0x328, 0x32b, 0x32d, 0x33c, 0x33e, 0x334, 0x336,
    ] {
        expected.copy_legacy_in(address, &[0; 2]);
    }
    Game::new(&mut bytes).reset_swim_acceleration();
    assert_eq!(bytes, expected);
}

#[test]
fn blocked_axis_reset_changes_only_four_words_and_retains_timer_and_selector() {
    for axis in SwimAxis::FORWARD {
        let mut bytes = GameState::filled(0x5a);
        let mut expected = bytes.clone();
        for base in [0x32f, 0x32b, 0x33c, 0x334] {
            let address = base + axis.index() * 2;
            expected.copy_legacy_in(address, &[0; 2]);
        }
        Game::new(&mut bytes).clear_blocked_swim_axis(axis);
        assert_eq!(bytes, expected);
    }
}

macro_rules! check_codecs {
    ($($get:ident, $set:ident, $ram_set:ident => $base:expr;)*) => {
        fn check_every_field_codec() {
            let mut bytes = z3_engine::game_state::GameState::filled(0xa5);
            let mut game = Game::new(&mut bytes);
            $(for axis in SwimAxis::FORWARD {
                let address = ($base).address() + axis.index() * 2;
                let mut expected = game.memory().to_image();
                for value in 0..=u16::MAX {
                    game.$ram_set(axis, value);
                    assert_eq!(game.swim_axis(axis).$get(), value);
                    assert_eq!(game.read_u8(address), value as u8);
                    assert_eq!(game.read_u8(address + 1), (value >> 8) as u8);
                    // Independent byte writes remain live through each word view.
                    game.write_u8(address, 0x5a);
                    assert_eq!(game.swim_axis(axis).$get(), (value & 0xff00) | 0x5a);
                    game.write_u8(address + 1, 0xa5);
                    assert_eq!(game.swim_axis(axis).$get(), 0xa55a);
                }
                expected[address..address + 2].copy_from_slice(&0xa55au16.to_le_bytes());
                assert_eq!(game.memory().to_image(), expected);
            })*
        }
    };
}

check_codecs! {
    acceleration_latch, set_acceleration_latch, set_swim_acceleration_latch => at::SWIMCOLL_VAR1;
    hold_timer, set_hold_timer, set_swim_hold_timer => at::SWIMCOLL_VAR3;
    acceleration_mode, set_acceleration_mode, set_swim_acceleration_mode => at::SWIMCOLL_VAR5;
    speed, set_speed, set_swim_speed => at::SWIMCOLL_VAR7;
    speed_limit, set_speed_limit, set_swim_speed_limit => at::SWIMCOLL_VAR9;
    direction_selector, set_direction_selector, set_swim_direction_selector => at::SWIMCOLL_VAR11;
}
