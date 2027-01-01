//! Reading and writing the game's named state.
//!
//! A [`Field`] is a name, not a number: nothing here or in a quest can turn one
//! into the other. Data that only one quest understands has no name of its own;
//! the quest lays it out inside an area ending in `SCRATCH`, using
//! [`Field::at`].

mod field;
pub mod layout;
pub mod store;

pub use field::{Field, Place};
pub use layout::*;

use crate::game::Game;
use crate::game_state::GameState;

macro_rules! accessors {
    ($($get:ident, $set:ident, $kind:ty;)*) => {
        impl GameState {
            $(
                #[inline]
                #[must_use]
                #[track_caller]
                pub fn $get(&self, place: Field) -> $kind {
                    const N: usize = size_of::<$kind>();
                    place.check(N);
                    <$kind>::from_le_bytes(core::array::from_fn(|i| self.stored_byte(place + i)))
                }

                #[inline]
                #[track_caller]
                pub fn $set(&mut self, place: Field, value: $kind) {
                    const N: usize = size_of::<$kind>();
                    place.check(N);
                    for (i, byte) in value.to_le_bytes().into_iter().enumerate() {
                        self.set_stored_byte(place + i, byte);
                    }
                }
            )*
        }

        impl Game<'_> {
            $(
                #[inline]
                #[must_use]
                #[track_caller]
                pub fn $get(&self, place: Field) -> $kind {
                    self.memory().$get(place)
                }

                #[inline]
                #[track_caller]
                pub fn $set(&mut self, place: Field, value: $kind) {
                    self.bytes_mut().$set(place, value);
                }
            )*
        }
    };
}

accessors! {
    get_u8, set_u8, u8;
    get_i8, set_i8, i8;
    get_u16, set_u16, u16;
    get_i16, set_i16, i16;
    get_u32, set_u32, u32;
}

impl GameState {
    pub fn fill_field(&mut self, place: Field, length: usize, value: u8) {
        for offset in 0..length {
            self.set_u8(place + offset, value);
        }
    }

    /// Clears one field and all that follow it, up to but not including another.
    pub fn clear_between(&mut self, first: Field, end: Field) {
        self.fill_field(first.unbounded(), end.offset_from(first), 0);
    }

    /// Copies bytes between two buffers that do not overlap.
    pub fn copy_field(&mut self, source: Field, length: usize, destination: Field) {
        for offset in 0..length {
            let value = self.get_u8(source + offset);
            self.set_u8(destination + offset, value);
        }
    }
}

/// Byte buffers: decoded pictures, tile maps and streams waiting to be shown.
impl GameState {
    #[must_use]
    #[track_caller]
    pub fn bytes_at(&self, place: Field, length: usize) -> &[u8] {
        place.check(length);
        self.buffer(Place::new(place, length))
    }

    #[track_caller]
    pub fn bytes_at_mut(&mut self, place: Field, length: usize) -> &mut [u8] {
        place.check(length);
        self.buffer_mut(Place::new(place, length))
    }

    /// A buffer whose length only its contents tell.
    #[must_use]
    pub fn bytes_from(&self, place: Field) -> &[u8] {
        self.unowned().bytes_from(place)
    }

    pub fn bytes_from_mut(&mut self, place: Field) -> &mut [u8] {
        self.unowned_mut().bytes_from_mut(place)
    }

    /// Runs `operation` on a destination and a source buffer. If they overlap
    /// it is given a copy of the source.
    pub(crate) fn with_buffers<T>(
        &mut self,
        (source, source_length): (Field, usize),
        (destination, destination_length): (Field, usize),
        operation: impl FnOnce(&mut [u8], &[u8]) -> T,
    ) -> T {
        let source = Place::new(source, source_length);
        let destination = Place::new(destination, destination_length);
        self.check_buffer(source);
        self.check_buffer(destination);
        self.unowned_mut()
            .with_buffers(source, destination, operation)
    }

    /// The part a saved game keeps, including state the engine owns.
    pub fn save_block(&self) -> [u8; SAVE_BLOCK_SIZE] {
        let mut block = [0; SAVE_BLOCK_SIZE];
        for (offset, byte) in block.iter_mut().enumerate() {
            *byte = self.stored_byte(SAVE_BLOCK + offset);
        }
        block
    }

    pub fn load_save_block(&mut self, block: &[u8]) {
        assert_eq!(block.len(), SAVE_BLOCK_SIZE);
        for (offset, &byte) in block.iter().enumerate() {
            self.set_stored_byte(SAVE_BLOCK + offset, byte);
        }
    }

    pub fn clear_save_block(&mut self) {
        self.load_save_block(&[0; SAVE_BLOCK_SIZE]);
        self.restore_save(&[0; SAVE_BLOCK_SIZE]);
    }
}

impl Game<'_> {
    /// Borrows `length` bytes. Only for buffers the engine keeps as bytes.
    #[must_use]
    #[track_caller]
    pub fn bytes_at(&self, place: Field, length: usize) -> &[u8] {
        self.memory().bytes_at(place, length)
    }

    #[track_caller]
    pub fn bytes_at_mut(&mut self, place: Field, length: usize) -> &mut [u8] {
        self.bytes_mut().bytes_at_mut(place, length)
    }
}

/// Adds to a number that starts again from 0 after its largest value.
pub fn add(number: &mut u8, step: u8) {
    *number = number.wrapping_add(step);
}

/// Counts a number up, over from 255 to 0, and gives the new one.
pub const fn count(number: &mut u8) -> u8 {
    *number = number.wrapping_add(1);
    *number
}

/// Changes the low half of a number, as some of the original's rules do.
pub const fn put_low(low: u8, number: &mut u16) {
    *number = *number & 0xff00 | low as u16;
}

/// Changes the high half of a number.
pub const fn put_high(high: u8, number: &mut u16) {
    *number = *number & 0xff | (high as u16) << 8;
}

/// Counts the low half of a number up, and gives the new one.
pub const fn count_low(number: &mut u16) -> u8 {
    let [low, high] = number.to_le_bytes();
    *number = u16::from_le_bytes([low.wrapping_add(1), high]);
    low.wrapping_add(1)
}

/// Counts the low half of a number down, and gives the new one.
pub const fn count_low_down(number: &mut u16) -> u8 {
    let [low, high] = number.to_le_bytes();
    *number = u16::from_le_bytes([low.wrapping_sub(1), high]);
    low.wrapping_sub(1)
}

/// Counts a number down, over from 0 to 255, and gives the new one.
pub const fn count_down(number: &mut u8) -> u8 {
    *number = number.wrapping_sub(1);
    *number
}
