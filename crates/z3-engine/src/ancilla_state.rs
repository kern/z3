//! The effects: everything thrown, shot or cast, and what it leaves behind.

use crate::ancilla::{ANCILLA_COUNT, Ancilla, AncillaRuntime};
use crate::fields::store::{Stored, part};
use crate::fields::{self as at, Place};
use crate::game::Game;
use crate::game_state::GameState;

#[derive(Clone, Copy)]
pub struct AncillaRef<'a> {
    bytes: &'a GameState,
    slot: usize,
}

impl<'a> AncillaRef<'a> {
    pub(crate) fn new(bytes: &'a GameState, slot: usize) -> Self {
        Self { bytes, slot }
    }

    #[must_use]
    pub fn x(&self) -> u16 {
        u16::from_le_bytes([self.x_low(), self.x_high()])
    }

    #[must_use]
    pub fn y(&self) -> u16 {
        u16::from_le_bytes([self.y_low(), self.y_high()])
    }

    /// The hero's height on the screen when they lifted this. As in the
    /// original, its high half is in the next slot.
    #[must_use]
    pub fn carried_player_y(&self) -> u16 {
        let next = Self::new(self.bytes, self.slot + 1);
        u16::from_le_bytes([self.state_a(), next.state_a()])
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
        let [low, high] = value.to_le_bytes();
        self.set_state_a(low);
        AncillaMut::new(self.bytes, self.slot + 1).set_state_a(high);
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

/// An arrow, a bomb, a spark or anything else that is in the air for a while.
/// An inactive slot keeps what it held, as in the original.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Effect {
    pub object_priority: u8,
    pub state_u: u8,
    pub z_velocity: i8,
    pub height: u8,
    pub z_fraction: u8,
    pub state_k: u8,
    pub state_l: u8,
    pub state_a: u8,
    pub state_b: u8,
    pub state_g: u8,
    pub arr3: u8,
    pub arr1: u8,
    pub state_s: u8,
    pub aux_timer: u8,
    pub state_h: u8,
    pub floor2: u8,
    pub arr23: u8,
    pub state_t: u8,
    pub arr24: u8,
    pub tile_attribute: u8,
    pub state_r: u8,
    pub arr26: u8,
    pub arr25: u8,
    pub arr22: u8,
    pub arr4: u8,
    pub y: u16,
    pub x: u16,
    pub y_velocity: i8,
    pub x_velocity: i8,
    pub y_fraction: u8,
    pub x_fraction: u8,
    pub kind: u8,
    pub step: u8,
    pub item_to_link: u8,
    pub timer: u8,
    pub direction: u8,
    pub floor: u8,
    pub cel_index: u8,
    pub sprite_count: u8,
}

/// Every effect. The original has room for some fields in the first slots
/// only. Rules that use them in a later slot reach the field that follows in
/// its layout, which the accessors keep.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Effects {
    slots: [Effect; ANCILLA_COUNT],
}

impl Effects {
    /// Moves everything back by a distance across and down.
    pub(crate) fn move_places(&mut self, across: u16, down: u16) {
        for effect in &mut self.slots {
            effect.x = effect.x.wrapping_sub(across);
            effect.y = effect.y.wrapping_sub(down);
        }
    }
}

macro_rules! effect_fields {
    ($($get:ident, $set:ident, $write:ident => $part:tt [$slots:literal] = $place:expr;)*) => {
        impl Stored for Effects {
            fn name(&self) -> &'static str {
                "effects"
            }

            fn places(&self) -> &'static [Place] {
                const PLACES: &[Place] = &[$(Place::new($place, $slots),)*];
                PLACES
            }

            fn byte(&self, place: usize, slot: usize) -> u8 {
                const FIELDS: &[fn(&Effect) -> u8] = &[$(|effect| part!(get effect $part),)*];
                FIELDS[place](&self.slots[slot])
            }

            fn set_byte(&mut self, place: usize, slot: usize, value: u8) {
                const FIELDS: &[fn(&mut Effect, u8)] =
                    &[$(|effect, value| part!(set effect $part value),)*];
                FIELDS[place](&mut self.slots[slot], value);
            }
        }

        impl AncillaRef<'_> {
            $(#[must_use]
            pub fn $get(&self) -> u8 {
                match self.bytes.effects.slots[..$slots].get(self.slot) {
                    Some(effect) => part!(get effect $part),
                    None => self.bytes.get_u8(($place).unbounded() + self.slot),
                }
            })*
        }

        impl AncillaMut<'_> {
            $(#[must_use]
            pub fn $get(&self) -> u8 {
                self.as_read_only().$get()
            }

            pub fn $set(&mut self, value: u8) {
                match self.bytes.effects.slots[..$slots].get_mut(self.slot) {
                    Some(effect) => part!(set effect $part value),
                    None => self.bytes.set_u8(($place).unbounded() + self.slot, value),
                }
            })*
        }

        impl Game<'_> {
            $(pub fn $write(&mut self, slot: usize, value: u8) {
                self.ancilla_mut(slot).$set(value);
            })*
        }

        // Forwarding keeps nested expressions that read and then write short,
        // without holding an effect across callbacks.
        impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
            $(#[must_use]
            pub fn $get(&self, slot: usize) -> u8 {
                self.game.ancilla(slot).$get()
            }

            pub fn $set(&mut self, slot: usize, value: u8) {
                self.game.ancilla_mut(slot).$set(value);
            })*
        }
    };
}

effect_fields! {
    object_priority, set_object_priority, set_ancilla_object_priority => (whole object_priority) [10] = at::ANCILLA_OBJPRIO;
    state_u, set_state_u, set_ancilla_state_u => (whole state_u) [10] = at::ANCILLA_U;
    z_velocity, set_z_velocity, set_ancilla_z_velocity => (signed z_velocity) [10] = at::ANCILLA_Z_VEL;
    height, set_height, set_ancilla_height => (whole height) [10] = at::ANCILLA_Z;
    z_fraction, set_z_fraction, set_ancilla_z_fraction => (whole z_fraction) [10] = at::ANCILLA_Z_SUBPIXEL;
    state_k, set_state_k, set_ancilla_state_k => (whole state_k) [5] = at::ANCILLA_K;
    state_l, set_state_l, set_ancilla_state_l => (whole state_l) [5] = at::ANCILLA_L;
    state_a, set_state_a, set_ancilla_state_a => (whole state_a) [5] = at::ANCILLA_A;
    state_b, set_state_b, set_ancilla_state_b => (whole state_b) [5] = at::ANCILLA_B;
    state_g, set_state_g, set_ancilla_state_g => (whole state_g) [5] = at::ANCILLA_G;
    arr3, set_arr3, set_ancilla_arr3 => (whole arr3) [5] = at::ANCILLA_ARR3;
    arr1, set_arr1, set_ancilla_arr1 => (whole arr1) [5] = at::ANCILLA_ARR1;
    state_s, set_state_s, set_ancilla_state_s => (whole state_s) [8] = at::ANCILLA_S;
    aux_timer, set_aux_timer, set_ancilla_aux_timer => (whole aux_timer) [10] = at::ANCILLA_AUX_TIMER;
    state_h, set_state_h, set_ancilla_state_h => (whole state_h) [5] = at::ANCILLA_H;
    floor2, set_floor2, set_ancilla_floor2 => (whole floor2) [5] = at::ANCILLA_FLOOR2;
    arr23, set_arr23, set_ancilla_arr23 => (whole arr23) [6] = at::ANCILLA_ARR23;
    state_t, set_state_t, set_ancilla_state_t => (whole state_t) [6] = at::ANCILLA_T;
    arr24, set_arr24, set_ancilla_arr24 => (whole arr24) [9] = at::ANCILLA_ARR24;
    tile_attribute, set_tile_attribute, set_ancilla_tile_attribute => (whole tile_attribute) [5] = at::ANCILLA_TILE_ATTR;
    state_r, set_state_r, set_ancilla_state_r => (whole state_r) [5] = at::ANCILLA_R;
    arr26, set_arr26, set_ancilla_arr26 => (whole arr26) [5] = at::ANCILLA_ARR26;
    arr25, set_arr25, set_ancilla_arr25 => (whole arr25) [5] = at::ANCILLA_ARR25;
    arr22, set_arr22, set_ancilla_arr22 => (whole arr22) [10] = at::ANCILLA_ARR22;
    arr4, set_arr4, set_ancilla_arr4 => (whole arr4) [10] = at::ANCILLA_ARR4;
    y_low, set_y_low, set_ancilla_y_low => (low y) [10] = at::ANCILLA_Y_LO;
    x_low, set_x_low, set_ancilla_x_low => (low x) [10] = at::ANCILLA_X_LO;
    y_high, set_y_high, set_ancilla_y_high => (high y) [10] = at::ANCILLA_Y_HI;
    x_high, set_x_high, set_ancilla_x_high => (high x) [10] = at::ANCILLA_X_HI;
    y_velocity, set_y_velocity, set_ancilla_y_velocity => (signed y_velocity) [10] = at::ANCILLA_Y_VEL;
    x_velocity, set_x_velocity, set_ancilla_x_velocity => (signed x_velocity) [10] = at::ANCILLA_X_VEL;
    y_fraction, set_y_fraction, set_ancilla_y_fraction => (whole y_fraction) [10] = at::ANCILLA_Y_SUBPIXEL;
    x_fraction, set_x_fraction, set_ancilla_x_fraction => (whole x_fraction) [10] = at::ANCILLA_X_SUBPIXEL;
    kind, set_kind, set_ancilla_kind => (whole kind) [10] = at::ANCILLA_TYPE;
    step, set_step, set_ancilla_step => (whole step) [10] = at::ANCILLA_STEP;
    item_to_link, set_item_to_link, set_ancilla_item_to_link => (whole item_to_link) [10] = at::ANCILLA_ITEM_TO_LINK;
    timer, set_timer, set_ancilla_timer => (whole timer) [10] = at::ANCILLA_TIMER;
    direction, set_direction, set_ancilla_direction => (whole direction) [10] = at::ANCILLA_DIR;
    floor, set_floor, set_ancilla_floor => (whole floor) [10] = at::ANCILLA_FLOOR;
    cel_index, set_cel_index, set_ancilla_cel_index => (whole cel_index) [10] = at::ANCILLA_CEL_IDX;
    sprite_count, set_sprite_count, set_ancilla_sprite_count => (whole sprite_count) [10] = at::ANCILLA_NUMSPR;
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
