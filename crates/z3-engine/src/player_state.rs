//! Named, live views of player state in the live game state.
//!
//! These views borrow the existing bytes; they never cache or duplicate state.
//! Byte accessors intentionally overlap the coordinate words, matching the
//! aliases in `c/src/variables.h`. Values retain their original bit patterns:
//! callers choose the signed interpretation or wrapping arithmetic they need.

use crate::fields as at;
use crate::game_state::GameState;

use crate::game::Game;

/// Read-only access to the current player state.
#[derive(Clone, Copy)]
pub struct PlayerRef<'a> {
    bytes: &'a GameState,
}

impl<'a> PlayerRef<'a> {
    pub(crate) fn new(bytes: &'a GameState) -> Self {
        Self { bytes }
    }
}

/// Exclusive access to the current player state, backed by the same memory.
pub struct PlayerMut<'a> {
    bytes: &'a mut GameState,
}

impl<'a> PlayerMut<'a> {
    pub(crate) fn new(bytes: &'a mut GameState) -> Self {
        Self { bytes }
    }

    #[must_use]
    pub fn as_read_only(&self) -> PlayerRef<'_> {
        PlayerRef::new(self.bytes)
    }
}

// Keep each field's legacy location and width in one table. The Game setter
// conveniences preserve two-phase borrowing for read/modify/write expressions
// such as `game.set_player_x(game.player().x().wrapping_add(1))`.
macro_rules! byte_fields {
    ($($get:ident, $set:ident, $ram_set:ident => $field:expr;)*) => {
        impl PlayerRef<'_> {
            $(#[must_use]
            pub fn $get(&self) -> u8 {
                self.bytes.get_u8($field)
            })*
        }

        impl PlayerMut<'_> {
            $(#[must_use]
            pub fn $get(&self) -> u8 {
                self.as_read_only().$get()
            }

            pub fn $set(&mut self, value: u8) {
                self.bytes.set_u8($field, value);
            })*
        }

        impl Game<'_> {
            $(pub fn $ram_set(&mut self, value: u8) {
                self.player_mut().$set(value);
            })*
        }
    };
}

macro_rules! word_fields {
    ($($get:ident, $set:ident, $ram_set:ident => $field:expr;)*) => {
        impl PlayerRef<'_> {
            $(#[must_use]
            pub fn $get(&self) -> u16 {
                self.bytes.get_u16($field)
            })*
        }

        impl PlayerMut<'_> {
            $(#[must_use]
            pub fn $get(&self) -> u16 {
                self.as_read_only().$get()
            }

            pub fn $set(&mut self, value: u16) {
                self.bytes.set_u16($field, value);
            })*
        }

        impl Game<'_> {
            $(pub fn $ram_set(&mut self, value: u16) {
                self.player_mut().$set(value);
            })*
        }
    };
}

// Coordinates and inventory word aliases from variables.h.
word_fields! {
    y, set_y, set_player_y => at::LINK_Y_COORD;
    x, set_x, set_player_x => at::LINK_X_COORD;
    z, set_z, set_player_z => at::LINK_Z_COORD;
    rupees_goal, set_rupees_goal, set_player_rupees_goal => at::LINK_RUPEES_GOAL;
    rupees, set_rupees, set_player_rupees => at::LINK_RUPEES_ACTUAL;
}

byte_fields! {
    y_low, set_y_low, set_player_y_low => at::LINK_Y_COORD;
    y_high, set_y_high, set_player_y_high => at::LINK_Y_COORD + 0x1;
    x_low, set_x_low, set_player_x_low => at::LINK_X_COORD;
    x_high, set_x_high, set_player_x_high => at::LINK_X_COORD + 0x1;
    z_low, set_z_low, set_player_z_low => at::LINK_Z_COORD;
    z_high, set_z_high, set_player_z_high => at::LINK_Z_COORD + 0x1;
    actual_velocity_y, set_actual_velocity_y, set_player_actual_velocity_y => at::LINK_ACTUAL_VEL_Y;
    actual_velocity_x, set_actual_velocity_x, set_player_actual_velocity_x => at::LINK_ACTUAL_VEL_X;
    actual_velocity_z, set_actual_velocity_z, set_player_actual_velocity_z => at::LINK_ACTUAL_VEL_Z;
    subpixel_y, set_subpixel_y, set_player_subpixel_y => at::LINK_SUBPIXEL_Y;
    subpixel_x, set_subpixel_x, set_player_subpixel_x => at::LINK_SUBPIXEL_X;
    subpixel_z, set_subpixel_z, set_player_subpixel_z => at::LINK_SUBPIXEL_Z;
    facing, set_facing, set_player_facing => at::LINK_DIRECTION_FACING;
    velocity_y, set_velocity_y, set_player_velocity_y => at::LINK_Y_VEL;
    velocity_x, set_velocity_x, set_player_velocity_x => at::LINK_X_VEL;
    action_state, set_action_state, set_player_action_state => at::LINK_PLAYER_HANDLER_STATE;
    bow, set_bow, set_player_bow => at::LINK_ITEM_BOW;
    boomerang, set_boomerang, set_player_boomerang => at::LINK_ITEM_BOOMERANG;
    bombs, set_bombs, set_player_bombs => at::LINK_ITEM_BOMBS;
    gloves, set_gloves, set_player_gloves => at::LINK_ITEM_GLOVES;
    boots, set_boots, set_player_boots => at::LINK_ITEM_BOOTS;
    flippers, set_flippers, set_player_flippers => at::LINK_ITEM_FLIPPERS;
    sword, set_sword, set_player_sword => at::LINK_SWORD_TYPE;
    shield, set_shield, set_player_shield => at::LINK_SHIELD_TYPE;
    armor, set_armor, set_player_armor => at::LINK_ARMOR;
    max_health, set_max_health, set_player_max_health => at::LINK_HEALTH_CAPACITY;
    health, set_health, set_player_health => at::LINK_HEALTH_CURRENT;
    magic, set_magic, set_player_magic => at::LINK_MAGIC_POWER;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;
    use crate::z3_mapping::{OriginalAccess, OriginalImage};

    #[test]
    fn coordinate_words_and_bytes_are_live_aliases() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.player_mut().set_x(0xabcd);
        assert_eq!(game.memory().legacy_bytes(0x22..0x24), [0xcd, 0xab]);
        assert_eq!(game.player().x_low(), 0xcd);
        game.player_mut().set_x_high(0x12);
        assert_eq!(game.player().x(), 0x12cd);
        game.write_u8(0x22, 0x34);
        assert_eq!(game.player().x(), 0x1234);
        game.write_u16(0x20, 0x5678);
        assert_eq!(game.player_mut().y(), 0x5678);
        game.player_mut().set_y_low(0xff);
        assert_eq!(game.read_u16(0x20), 0x56ff);
    }

    #[test]
    fn subpixels_and_velocity_preserve_wrapping_and_signed_bits() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_player_x(0xffff);
        game.player_mut().set_subpixel_x(0xfe);
        game.player_mut().set_velocity_x((-2i8) as u8);
        let (subpixel, carry) = game.player().subpixel_x().overflowing_add(3);
        game.set_player_subpixel_x(subpixel);
        game.set_player_x(game.player().x().wrapping_add(u16::from(carry)));
        assert_eq!(game.player().x(), 0);
        assert_eq!(game.player().subpixel_x(), 1);
        assert_eq!(game.player().velocity_x() as i8, -2);
        // Adjacent subpixel and velocity fields retain their word aliases.
        game.write_u16(0x2a, 0x1234);
        assert_eq!(game.player().subpixel_y(), 0x34);
        assert_eq!(game.player().subpixel_x(), 0x12);
        game.write_u16(0x30, 0x80ff);
        assert_eq!(game.player().velocity_y(), 0xff);
        assert_eq!(game.player().velocity_x(), 0x80);
    }

    #[test]
    fn named_writes_match_the_complete_legacy_memory_image() {
        let mut expected = GameState::from_image(&std::array::from_fn(|index| index as u8));
        let mut actual = expected.clone();
        {
            let mut game = Game::new(&mut expected);
            game.write_u16(0x20, 0xfffe);
            game.write_u16(0x22, 0xabcd);
            game.write_u8(0x23, 0x12);
            game.write_u16(0x24, 0x8000);
            game.write_u8(0x2a, 0x78);
            game.write_u8(0x2b, 0x56);
            game.write_u8(0x2c, 0x34);
            game.write_u8(0x2f, 6);
            game.write_u8(0x30, 0xfe);
            game.write_u8(0x31, 2);
            game.write_u8(0x5d, 0xff);
            game.write_u8(0xf359, 4);
            game.write_u8(0xf35a, 3);
            game.write_u8(0xf35b, 2);
            game.write_u8(0xf36c, 160);
            game.write_u8(0xf36d, 152);
            game.write_u8(0xf36e, 128);
            game.write_u16(0xf362, 999);
        }
        {
            let mut game = Game::new(&mut actual);
            let mut player = game.player_mut();
            player.set_y(0xfffe);
            player.set_x(0xabcd);
            player.set_x_high(0x12);
            player.set_z(0x8000);
            player.set_subpixel_y(0x78);
            player.set_subpixel_x(0x56);
            player.set_subpixel_z(0x34);
            player.set_facing(6);
            player.set_velocity_y(0xfe);
            player.set_velocity_x(2);
            player.set_action_state(0xff);
            player.set_sword(4);
            player.set_shield(3);
            player.set_armor(2);
            player.set_max_health(160);
            player.set_health(152);
            player.set_magic(128);
            player.set_rupees(999);
        }
        assert_eq!(actual, expected);
    }
}
