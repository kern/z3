//! Live swimming/momentum axis state in the live game state.
//!
//! Words, byte aliases, gaps and unknown values remain lossless.

use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::game_state::GameState;
#[cfg(test)]
use crate::z3_mapping::{OriginalAccess, OriginalImage, OriginalPlace};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwimAxis {
    Vertical,
    Horizontal,
}

impl SwimAxis {
    pub const FORWARD: [Self; 2] = [Self::Vertical, Self::Horizontal];
    pub const REVERSE: [Self; 2] = [Self::Horizontal, Self::Vertical];
    pub const fn index(self) -> usize {
        match self {
            Self::Vertical => 0,
            Self::Horizontal => 1,
        }
    }
}

const ACCELERATION_MODE: Field = at::SWIMCOLL_VAR5;

#[derive(Clone, Copy)]
pub struct SwimAxisRef<'a> {
    bytes: &'a GameState,
    axis: SwimAxis,
}
pub struct SwimAxisMut<'a> {
    bytes: &'a mut GameState,
    axis: SwimAxis,
}

impl SwimAxisRef<'_> {
    fn word(self, base: Field) -> u16 {
        self.bytes.get_u16(base + self.axis.index() * 2)
    }
    pub fn mode_low(self) -> u8 {
        self.bytes.get_u8(ACCELERATION_MODE + self.axis.index() * 2)
    }
}

impl SwimAxisMut<'_> {
    fn set_word(&mut self, base: Field, value: u16) {
        self.bytes.set_u16(base + self.axis.index() * 2, value);
    }
    pub fn set_mode_low(&mut self, value: u8) {
        self.bytes
            .set_u8(ACCELERATION_MODE + self.axis.index() * 2, value);
    }
}

macro_rules! fields {
    ($($get:ident, $set:ident, $ram_set:ident => $base:expr;)*) => {
        impl SwimAxisRef<'_> { $(pub fn $get(self) -> u16 { self.word($base) })* }
        impl SwimAxisMut<'_> { $(pub fn $set(&mut self, value: u16) { self.set_word($base, value); })* }
        impl Game<'_> { $(pub fn $ram_set(&mut self, axis: SwimAxis, value: u16) {
            self.swim_axis_mut(axis).$set(value);
        })* }

        #[cfg(test)]
        fn check_every_field_codec() {
            let mut bytes = crate::game_state::GameState::filled(0xa5);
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

fields! {
    acceleration_latch, set_acceleration_latch, set_swim_acceleration_latch => at::SWIMCOLL_VAR1;
    hold_timer, set_hold_timer, set_swim_hold_timer => at::SWIMCOLL_VAR3;
    acceleration_mode, set_acceleration_mode, set_swim_acceleration_mode => at::SWIMCOLL_VAR5;
    speed, set_speed, set_swim_speed => at::SWIMCOLL_VAR7;
    speed_limit, set_speed_limit, set_swim_speed_limit => at::SWIMCOLL_VAR9;
    direction_selector, set_direction_selector, set_swim_direction_selector => at::SWIMCOLL_VAR11;
}

impl Game<'_> {
    pub fn swim_axis(&self, axis: SwimAxis) -> SwimAxisRef<'_> {
        SwimAxisRef {
            bytes: self.memory(),
            axis,
        }
    }
    pub fn swim_axis_mut(&mut self, axis: SwimAxis) -> SwimAxisMut<'_> {
        SwimAxisMut {
            bytes: self.bytes_mut(),
            axis,
        }
    }
    pub fn set_swim_mode_low(&mut self, axis: SwimAxis, value: u8) {
        self.swim_axis_mut(axis).set_mode_low(value);
    }

    /// Exact ResetAllAcceleration order; directions and gaps intentionally live.
    pub fn reset_swim_acceleration(&mut self) {
        for axis in SwimAxis::FORWARD {
            self.set_swim_acceleration_latch(axis, 0);
        }
        for axis in SwimAxis::FORWARD {
            self.set_swim_hold_timer(axis, 0);
        }
        for axis in SwimAxis::FORWARD {
            self.set_swim_acceleration_mode(axis, 0);
        }
        for axis in SwimAxis::FORWARD {
            self.set_swim_speed(axis, 0);
        }
        for axis in SwimAxis::FORWARD {
            self.set_swim_speed_limit(axis, 0);
        }
    }

    /// Collision reset is a different four-field operation, not an axis default.
    pub fn clear_blocked_swim_axis(&mut self, axis: SwimAxis) {
        self.set_swim_acceleration_latch(axis, 0);
        self.set_swim_acceleration_mode(axis, 0);
        self.set_swim_speed(axis, 0);
        self.set_swim_speed_limit(axis, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;
    use crate::z3_mapping::{OriginalAccess, OriginalImage};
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

    #[test]
    fn raw_selector_mode_and_latch_are_never_normalized_or_cached() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        for axis in SwimAxis::FORWARD {
            game.set_swim_direction_selector(axis, 0xffff);
            game.set_swim_acceleration_mode(axis, 0xabcd);
            game.set_swim_acceleration_latch(axis, 0x8000);
            assert_eq!(game.swim_axis(axis).direction_selector(), 0xffff);
            assert_eq!(game.swim_axis(axis).acceleration_latch(), 0x8000);
            game.set_swim_mode_low(axis, 0x12);
            assert_eq!(game.swim_axis(axis).acceleration_mode(), 0xab12);
        }
    }
}

#[cfg(test)]
mod frozen;
#[cfg(test)]
mod oracle_tests;
