//! Rust-owned, non-compacting Garnish effect pool.
//!
//! [`GarnishPool`] is the only authority for the thirty nominal slots. The
//! `byte_fields!` table maps each field to its place for the C comparison and
//! save states. Raw slot indices can exceed the pool (overwrite
//! cursor 0x80 yields slot 127); those keep addressing whatever the original
//! layout places there, through the stored fields.
use crate::fields::{self as at, Field};

use crate::fields::Place;
use crate::fields::store::Stored;
use crate::game::Game;
use crate::game_state::GameState;

pub const SLOT_COUNT: usize = 30;
pub const LOWER_SLOT_COUNT: usize = 15;
pub const ACTIVE_MARKER: Field = at::GARNISH_ACTIVE;
pub const SHARED_OVERWRITE_CURSOR: Field = at::GARNISH_OVERWRITE_CURSOR;

/// One effect slot. Inactive slots keep their payload, as in the original.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Garnish {
    kind: u8,
    x: u16,
    y: u16,
    x_velocity: u8,
    y_velocity: u8,
    x_fraction: u8,
    y_fraction: u8,
    countdown: u8,
    source_sprite: u8,
    animation5: u8,
    floor: u8,
    cel_flags: u8,
}

macro_rules! whole_byte {
    ($($field:ident, $set:ident;)*) => {
        $(fn $field(&self) -> u8 { self.$field }
        fn $set(&mut self, value: u8) { self.$field = value; })*
    };
}

macro_rules! coordinate_bytes {
    ($($field:ident: $low:ident, $set_low:ident, $high:ident, $set_high:ident;)*) => {
        $(fn $low(&self) -> u8 { self.$field.to_le_bytes()[0] }
        fn $high(&self) -> u8 { self.$field.to_le_bytes()[1] }
        fn $set_low(&mut self, value: u8) {
            self.$field = u16::from_le_bytes([value, self.$high()]);
        }
        fn $set_high(&mut self, value: u8) {
            self.$field = u16::from_le_bytes([self.$low(), value]);
        })*
    };
}

/// Byte-sized access, matching the original's independent field arrays.
impl Garnish {
    whole_byte! {
        kind, set_kind;
        x_velocity, set_x_velocity;
        y_velocity, set_y_velocity;
        x_fraction, set_x_fraction;
        y_fraction, set_y_fraction;
        countdown, set_countdown;
        source_sprite, set_source_sprite;
        animation5, set_animation5;
        floor, set_floor;
        cel_flags, set_cel_flags;
    }
    coordinate_bytes! {
        x: x_low, set_x_low, x_high, set_x_high;
        y: y_low, set_y_low, y_high, set_y_high;
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GarnishPool {
    slots: [Garnish; SLOT_COUNT],
}

impl GarnishPool {
    /// Moves everything back by a distance across and down.
    pub(crate) fn move_places(&mut self, across: u16, down: u16) {
        for garnish in &mut self.slots {
            garnish.x = garnish.x.wrapping_sub(across);
            garnish.y = garnish.y.wrapping_sub(down);
        }
    }
}

struct FieldMapping {
    get: fn(&Garnish) -> u8,
    set: fn(&mut Garnish, u8),
}

impl Stored for GarnishPool {
    fn name(&self) -> &'static str {
        "garnish"
    }

    fn places(&self) -> &'static [Place] {
        &PLACES
    }

    fn byte(&self, place: usize, slot: usize) -> u8 {
        (FIELD_MAPPINGS[place].get)(&self.slots[slot])
    }

    fn set_byte(&mut self, place: usize, slot: usize, value: u8) {
        (FIELD_MAPPINGS[place].set)(&mut self.slots[slot], value);
    }
}

#[derive(Clone, Copy)]
pub struct GarnishRef<'a> {
    memory: &'a GameState,
    slot: usize,
}
pub struct GarnishMut<'a> {
    memory: &'a mut GameState,
    slot: usize,
}
impl<'a> GarnishRef<'a> {
    pub(crate) fn new(memory: &'a GameState, slot: usize) -> Self {
        Self { memory, slot }
    }
    pub fn x(&self) -> u16 {
        u16::from(self.x_low()) | u16::from(self.x_high()) << 8
    }
    pub fn y(&self) -> u16 {
        u16::from(self.y_low()) | u16::from(self.y_high()) << 8
    }
}
impl<'a> GarnishMut<'a> {
    pub(crate) fn new(memory: &'a mut GameState, slot: usize) -> Self {
        Self { memory, slot }
    }
    pub fn as_read_only(&self) -> GarnishRef<'_> {
        GarnishRef::new(self.memory, self.slot)
    }
    pub fn set_x(&mut self, value: u16) {
        self.set_x_low(value as u8);
        self.set_x_high((value >> 8) as u8);
    }
    pub fn set_y(&mut self, value: u16) {
        self.set_y_low(value as u8);
        self.set_y_high((value >> 8) as u8);
    }

    /// A zero lifetime stays live. Expiry clears only the kind byte; inactive
    /// payload and coordinate bytes must survive for subsequent allocations.
    /// Pause/kind policy belongs to the caller, before this live mutation.
    pub fn tick_lifetime(&mut self) -> bool {
        if self.countdown() == 0 {
            return false;
        }
        let remaining = self.countdown().wrapping_sub(1);
        self.set_countdown(remaining);
        if remaining == 0 {
            self.set_kind(0);
            true
        } else {
            false
        }
    }
}

/// A live reverse-allocation view. Scanning never reserves or initializes a
/// slot, so callbacks and later scans still observe the pool directly.
#[derive(Clone, Copy)]
pub struct GarnishPoolRef<'a> {
    memory: &'a GameState,
}

impl<'a> GarnishPoolRef<'a> {
    pub fn slot(&self, index: usize) -> GarnishRef<'a> {
        GarnishRef::new(self.memory, index)
    }
    pub fn find_free(&self, limit: i32) -> i32 {
        // Original C returns a negative limit unchanged after reading the byte
        // before the nominal pool. This interval remains inside the backing
        // memory allocation. Keep the prior Rust fallback outside C's domain.
        // Explicit C-parity correction, separately proved by check_garnish.
        if (-0x1f800..=-1).contains(&limit) {
            return limit;
        }
        (0..=limit)
            .rev()
            .find(|&slot| self.slot(slot as usize).kind() == 0)
            .unwrap_or(-1)
    }
    pub fn find_free_force(&self) -> usize {
        (0..SLOT_COUNT)
            .rev()
            .find(|&slot| self.slot(slot).kind() == 0)
            .unwrap_or(0)
    }
    pub fn find_free_slot(&self) -> Option<usize> {
        (0..SLOT_COUNT)
            .rev()
            .find(|&slot| self.slot(slot).kind() == 0)
    }
}
macro_rules! byte_fields {
    ($($get:ident, $set:ident => $field:expr;)*) => {
        /// The whole legacy layout of this domain, derived from one table.
        static FIELD_MAPPINGS: [FieldMapping; [$($field),*].len()] = [
            $(FieldMapping { get: Garnish::$get, set: Garnish::$set }),*
        ];
        static PLACES: [Place; [$($field),*].len()] = [
            $(Place::new($field, SLOT_COUNT)),*
        ];
        impl GarnishRef<'_> {
            $(pub fn $get(&self) -> u8 {
                match self.memory.garnish.slots.get(self.slot) {
                    Some(garnish) => garnish.$get(),
                    None => self.memory.stored_byte($field.unbounded() + self.slot),
                }
            })*
        }
        impl GarnishMut<'_> {
            $(pub fn $get(&self) -> u8 { self.as_read_only().$get() }
            pub fn $set(&mut self, value: u8) {
                match self.memory.garnish.slots.get_mut(self.slot) {
                    Some(garnish) => garnish.$set(value),
                    None => self.memory.set_stored_byte($field.unbounded() + self.slot, value),
                }
            })*
        }
    };
}
byte_fields! {
    kind, set_kind => at::GARNISH_KIND;
    y_low, set_y_low => at::GARNISH_Y_LOW;
    x_low, set_x_low => at::GARNISH_X_LOW;
    y_high, set_y_high => at::GARNISH_Y_HIGH;
    x_high, set_x_high => at::GARNISH_X_HIGH;
    y_velocity, set_y_velocity => at::GARNISH_Y_VELOCITY;
    x_velocity, set_x_velocity => at::GARNISH_X_VELOCITY;
    y_fraction, set_y_fraction => at::GARNISH_Y_FRACTION;
    x_fraction, set_x_fraction => at::GARNISH_X_FRACTION;
    countdown, set_countdown => at::GARNISH_COUNTDOWN;
    source_sprite, set_source_sprite => at::GARNISH_SOURCE_SPRITE;
    animation5, set_animation5 => at::GARNISH_ANIMATION5;
    floor, set_floor => at::GARNISH_FLOOR;
    cel_flags, set_cel_flags => at::GARNISH_CEL_FLAGS;
}

// This macro expansion deliberately forwards from Game, preserving two-phase
// borrowing for nested read/modify/write expressions with u8 expected types.
// Explicit methods below are generated rather than concatenating identifiers.
impl Game<'_> {
    pub fn garnishes(&self) -> GarnishPoolRef<'_> {
        GarnishPoolRef {
            memory: self.memory(),
        }
    }
    pub fn garnish(&self, slot: usize) -> GarnishRef<'_> {
        GarnishRef::new(self.memory(), slot)
    }
    pub fn garnish_mut(&mut self, slot: usize) -> GarnishMut<'_> {
        GarnishMut::new(self.bytes_mut(), slot)
    }
    pub fn garnish_kind(&self, slot: usize) -> u8 {
        self.garnish(slot).kind()
    }
    pub fn set_garnish_kind(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_kind(value);
    }
    pub fn garnish_y_low(&self, slot: usize) -> u8 {
        self.garnish(slot).y_low()
    }
    pub fn set_garnish_y_low(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_y_low(value);
    }
    pub fn garnish_x_low(&self, slot: usize) -> u8 {
        self.garnish(slot).x_low()
    }
    pub fn set_garnish_x_low(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_x_low(value);
    }
    pub fn garnish_y_high(&self, slot: usize) -> u8 {
        self.garnish(slot).y_high()
    }
    pub fn set_garnish_y_high(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_y_high(value);
    }
    pub fn garnish_x_high(&self, slot: usize) -> u8 {
        self.garnish(slot).x_high()
    }
    pub fn set_garnish_x_high(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_x_high(value);
    }
    pub fn garnish_y_velocity(&self, slot: usize) -> u8 {
        self.garnish(slot).y_velocity()
    }
    pub fn set_garnish_y_velocity(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_y_velocity(value);
    }
    pub fn garnish_x_velocity(&self, slot: usize) -> u8 {
        self.garnish(slot).x_velocity()
    }
    pub fn set_garnish_x_velocity(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_x_velocity(value);
    }
    pub fn garnish_y_fraction(&self, slot: usize) -> u8 {
        self.garnish(slot).y_fraction()
    }
    pub fn set_garnish_y_fraction(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_y_fraction(value);
    }
    pub fn garnish_x_fraction(&self, slot: usize) -> u8 {
        self.garnish(slot).x_fraction()
    }
    pub fn set_garnish_x_fraction(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_x_fraction(value);
    }
    pub fn garnish_countdown(&self, slot: usize) -> u8 {
        self.garnish(slot).countdown()
    }
    pub fn set_garnish_countdown(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_countdown(value);
    }
    pub fn garnish_source_sprite(&self, slot: usize) -> u8 {
        self.garnish(slot).source_sprite()
    }
    pub fn set_garnish_source_sprite(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_source_sprite(value);
    }
    pub fn garnish_animation5(&self, slot: usize) -> u8 {
        self.garnish(slot).animation5()
    }
    pub fn set_garnish_animation5(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_animation5(value);
    }
    pub fn garnish_floor(&self, slot: usize) -> u8 {
        self.garnish(slot).floor()
    }
    pub fn set_garnish_floor(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_floor(value);
    }
    pub fn garnish_cel_flags(&self, slot: usize) -> u8 {
        self.garnish(slot).cel_flags()
    }
    pub fn set_garnish_cel_flags(&mut self, slot: usize, value: u8) {
        self.garnish_mut(slot).set_cel_flags(value);
    }
    /// Shared 0xFB4 marker: NOT a derived live-slot count or a boolean.
    pub fn garnish_active_marker(&self) -> u8 {
        self.get_u8(ACTIVE_MARKER)
    }
    pub fn set_garnish_active_marker(&mut self, value: u8) {
        self.set_u8(ACTIVE_MARKER, value);
    }
    /// Scan only: no reservation, initialization, or active-marker change.
    pub fn garnish_find_free(&self, limit: i32) -> i32 {
        self.garnishes().find_free(limit)
    }
    pub fn garnish_find_free_force(&self) -> usize {
        self.garnishes().find_free_force()
    }
    /// 0xFF8 is a shared memory alias. In particular 0x80 -> 0x7F,
    /// while 0x00 -> 0xFF -> reset. No modulo/clamping is permitted.
    pub fn garnish_advance_overwrite_cursor(&mut self, reset: u8) -> usize {
        let cursor = self.get_u8(SHARED_OVERWRITE_CURSOR).wrapping_sub(1);
        let cursor = if (cursor as i8) < 0 { reset } else { cursor };
        self.set_u8(SHARED_OVERWRITE_CURSOR, cursor);
        usize::from(cursor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::z3_mapping::WRAM_SIZE;
    use crate::z3_mapping::{OriginalAccess, OriginalImage};

    fn seeded() -> Box<[u8; WRAM_SIZE]> {
        let mut image = Box::new(std::array::from_fn(|i| {
            (i.wrapping_mul(37) ^ (i >> 8)) as u8
        }));
        crate::z3_mapping::forget_the_rest(&mut image);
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
}
