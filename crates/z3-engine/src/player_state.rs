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

    #[cfg(test)]
    pub(crate) fn hero(&self) -> &crate::hero::Hero {
        self.bytes.hero()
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
    rupees_goal, set_rupees_goal, set_player_rupees_goal => at::LINK_RUPEES_GOAL;
    rupees, set_rupees, set_player_rupees => at::LINK_RUPEES_ACTUAL;
}

byte_fields! {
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
            let hero = game.hero_mut();
            (hero.y, hero.x, hero.z) = (0xfffe, 0xabcd, 0x8000);
            hero.set_x_high(0x12);
            (hero.fraction_y, hero.fraction_x, hero.fraction_z) = (0x78, 0x56, 0x34);
            (hero.facing, hero.step_y, hero.step_x) = (6, -2, 2);
            let mut player = game.player_mut();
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
