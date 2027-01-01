//! Named live fields for the projectile/effect pool.
//!
//! The layout follows `variables.h`, including the short five-byte scratch
//! arrays: accessing their upper effect slots intentionally aliases later
//! fields. Views never copy, clear, normalize, or compact inactive slots.

use crate::fields as at;
use crate::game_state::GameState;

use crate::ancilla::{Ancilla, AncillaRuntime};

#[derive(Clone, Copy)]
pub struct AncillaRef<'a> {
    bytes: &'a GameState,
    slot: usize,
}

impl<'a> AncillaRef<'a> {
    pub(crate) fn new(bytes: &'a GameState, slot: usize) -> Self {
        Self { bytes, slot }
    }

    /// Carrying an object temporarily stores a word starting at its A byte.
    /// This intentionally includes the next slot (or the first B byte).
    #[must_use]
    pub fn carried_player_y(&self) -> u16 {
        self.bytes.get_u16(at::ANCILLA_A.unbounded() + self.slot)
    }
}

pub struct AncillaMut<'a> {
    bytes: &'a mut GameState,
    slot: usize,
}

impl<'a> AncillaMut<'a> {
    pub(crate) fn new(bytes: &'a mut GameState, slot: usize) -> Self {
        Self { bytes, slot }
    }

    #[must_use]
    pub fn as_read_only(&self) -> AncillaRef<'_> {
        AncillaRef::new(self.bytes, self.slot)
    }

    pub fn set_carried_player_y(&mut self, value: u16) {
        self.bytes
            .set_u16(at::ANCILLA_A.unbounded() + self.slot, value);
    }
}

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    #[must_use]
    pub fn carried_player_y(&self, slot: usize) -> u16 {
        self.game.ancilla(slot).carried_player_y()
    }

    pub fn set_carried_player_y(&mut self, slot: usize, value: u16) {
        self.game.ancilla_mut(slot).set_carried_player_y(value);
    }
}

// Each field retains its original byte width and bits. The forwarding methods
// on Ancilla retain Rust's two-phase borrowing for nested read/modify/write
// expressions, without holding a mutable view across callbacks.
macro_rules! byte_fields {
    ($($get:ident, $set:ident => $field:expr;)*) => {
        impl AncillaRef<'_> {
            $(#[must_use]
            pub fn $get(&self) -> u8 { self.bytes.get_u8(($field).unbounded() + self.slot) })*
        }
        impl AncillaMut<'_> {
            $(#[must_use]
            pub fn $get(&self) -> u8 { self.as_read_only().$get() }
            pub fn $set(&mut self, value: u8) { self.bytes.set_u8(($field).unbounded() + self.slot, value); })*
        }
        impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
            $(#[must_use]
            pub fn $get(&self, slot: usize) -> u8 { self.game.ancilla(slot).$get() }
            pub fn $set(&mut self, slot: usize, value: u8) {
                self.game.ancilla_mut(slot).$set(value);
            })*
        }
    };
}

byte_fields! {
    object_priority, set_object_priority => at::ANCILLA_OBJPRIO;
    state_u, set_state_u => at::ANCILLA_U;
    z_velocity, set_z_velocity => at::ANCILLA_Z_VEL;
    height, set_height => at::ANCILLA_Z;
    z_fraction, set_z_fraction => at::ANCILLA_Z_SUBPIXEL;
    state_k, set_state_k => at::ANCILLA_K;
    state_l, set_state_l => at::ANCILLA_L;
    state_a, set_state_a => at::ANCILLA_A;
    state_b, set_state_b => at::ANCILLA_B;
    state_g, set_state_g => at::ANCILLA_G;
    arr3, set_arr3 => at::ANCILLA_ARR3;
    arr1, set_arr1 => at::ANCILLA_ARR1;
    state_s, set_state_s => at::ANCILLA_S;
    aux_timer, set_aux_timer => at::ANCILLA_AUX_TIMER;
    state_h, set_state_h => at::ANCILLA_H;
    floor2, set_floor2 => at::ANCILLA_FLOOR2;
    arr23, set_arr23 => at::ANCILLA_ARR23;
    state_t, set_state_t => at::ANCILLA_T;
    arr24, set_arr24 => at::ANCILLA_ARR24;
    tile_attribute, set_tile_attribute => at::ANCILLA_TILE_ATTR;
    state_r, set_state_r => at::ANCILLA_R;
    arr26, set_arr26 => at::ANCILLA_ARR26;
    arr25, set_arr25 => at::ANCILLA_ARR25;
    arr22, set_arr22 => at::ANCILLA_ARR22;
    arr4, set_arr4 => at::ANCILLA_ARR4;
    y_low, set_y_low => at::ANCILLA_Y_LO;
    x_low, set_x_low => at::ANCILLA_X_LO;
    y_high, set_y_high => at::ANCILLA_Y_HI;
    x_high, set_x_high => at::ANCILLA_X_HI;
    y_velocity, set_y_velocity => at::ANCILLA_Y_VEL;
    x_velocity, set_x_velocity => at::ANCILLA_X_VEL;
    y_fraction, set_y_fraction => at::ANCILLA_Y_SUBPIXEL;
    x_fraction, set_x_fraction => at::ANCILLA_X_SUBPIXEL;
    kind, set_kind => at::ANCILLA_TYPE;
    step, set_step => at::ANCILLA_STEP;
    item_to_link, set_item_to_link => at::ANCILLA_ITEM_TO_LINK;
    timer, set_timer => at::ANCILLA_TIMER;
    direction, set_direction => at::ANCILLA_DIR;
    floor, set_floor => at::ANCILLA_FLOOR;
    cel_index, set_cel_index => at::ANCILLA_CEL_IDX;
    sprite_count, set_sprite_count => at::ANCILLA_NUMSPR;
}

#[cfg(test)]
mod tests {
    use crate::game::Game;
    use crate::game_state::GameState;
    use crate::z3_mapping::{OriginalAccess, OriginalImage};

    #[test]
    fn short_array_aliases_and_raw_patches_are_immediately_visible() {
        let mut bytes = GameState::filled(0xa5);
        let mut game = Game::new(&mut bytes);
        game.ancilla_mut(9).set_state_k(0x34);
        assert_eq!(game.ancilla(4).state_l(), 0x34);
        game.write_u8(0x385 + 4, 0x56);
        assert_eq!(game.ancilla(9).state_k(), 0x56);
        game.ancilla_mut(5).set_state_a(0x78);
        assert_eq!(game.ancilla(0).state_b(), 0x78);
        game.ancilla_mut(4).set_carried_player_y(0xabcd);
        assert_eq!(game.ancilla(4).state_a(), 0xcd);
        assert_eq!(game.ancilla(0).state_b(), 0xab);
        assert_eq!(game.ancilla(4).carried_player_y(), 0xabcd);
    }

    #[test]
    fn writes_retain_inactive_slots_and_all_neighboring_bytes() {
        let mut bytes = GameState::filled(0xa5);
        let mut expected = bytes.to_image();
        let mut game = Game::new(&mut bytes);
        for slot in [0, 9] {
            game.ancilla_mut(slot).set_kind(0);
            game.ancilla_mut(slot).set_timer(0xff);
            game.ancilla_mut(slot).set_x_velocity(0x80);
            expected[0xc4a + slot] = 0;
            expected[0xc68 + slot] = 0xff;
            expected[0xc2c + slot] = 0x80;
        }
        assert_eq!(game.memory().to_image(), expected);
    }
}
