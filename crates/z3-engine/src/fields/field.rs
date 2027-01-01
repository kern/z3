//! Opaque positions in the game's stored state.

use core::ops::{Add, AddAssign, Sub};

/// A named part of game memory, or a position inside one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Field {
    position: u32,
    end: u32,
}

impl Field {
    pub(super) const fn new(position: usize, length: usize) -> Self {
        Self {
            position: position as u32,
            end: (position + length) as u32,
        }
    }

    /// The position `offset` bytes further. Fails to compile in a constant if
    /// that is outside the place.
    #[must_use]
    pub const fn at(self, offset: usize) -> Self {
        assert!(
            (self.position as usize) + offset < self.end as usize,
            "offset outside the place"
        );
        Self {
            position: self.position + offset as u32,
            end: self.end,
        }
    }

    /// Bytes from `start` to this position, or 0 if it is not after it.
    #[must_use]
    pub const fn offset_from(self, start: Self) -> usize {
        self.position.saturating_sub(start.position) as usize
    }

    /// Checked in debug builds only. The original indexes some lists past their
    /// end and reads their neighbours; a release build does what it did.
    #[inline]
    #[track_caller]
    pub fn check(self, length: usize) {
        debug_assert!(
            self.position as usize + length <= self.end as usize,
            "{length} bytes at {:#x} leave a place that ends at {:#x}",
            self.position,
            self.end
        );
    }

    pub(super) const fn start(self) -> usize {
        self.position as usize
    }

    /// The number that stored state has for this position, if the start of
    /// this place has the number `first`.
    #[must_use]
    pub const fn number(self, start: Self, first: u16) -> u16 {
        first.wrapping_add(self.position.wrapping_sub(start.position) as u16)
    }

    /// The position in this place that has a number, if its start has `first`.
    #[must_use]
    pub const fn numbered(self, first: u16, number: u16) -> Self {
        Self {
            position: self
                .position
                .wrapping_add_signed(number as i32 - first as i32),
            end: self.end,
        }
    }

    /// This position without an end, for the character and effect lists: the
    /// original reads some of them with a "no parent" index such as 255.
    pub const fn unbounded(self) -> Self {
        Self {
            position: self.position,
            end: super::layout::SIZE as u32,
        }
    }

    /// The open-ended place at a position in the engine's layout.
    #[cfg(any(test, feature = "layout"))]
    #[must_use]
    pub const fn at_position(position: usize) -> Self {
        Self::new(position, super::layout::SIZE - position)
    }

    #[cfg(any(test, feature = "layout"))]
    #[must_use]
    pub const fn position(self) -> usize {
        self.position as usize
    }
}

impl Field {
    /// A position a signed number of bytes away.
    #[must_use]
    pub fn offset_by(self, bytes: isize) -> Self {
        Self {
            position: self.position.wrapping_add_signed(bytes as i32),
            end: self.end,
        }
    }
}

impl Add<usize> for Field {
    type Output = Self;

    #[inline]
    fn add(self, offset: usize) -> Self {
        Self {
            position: self.position.wrapping_add(offset as u32),
            end: self.end,
        }
    }
}

impl Sub<usize> for Field {
    type Output = Self;

    /// Lists numbered from one are read at their start minus one.
    #[inline]
    fn sub(self, offset: usize) -> Self {
        Self {
            position: self.position.wrapping_sub(offset as u32),
            end: self.end,
        }
    }
}

impl AddAssign<usize> for Field {
    #[inline]
    fn add_assign(&mut self, offset: usize) {
        *self = *self + offset;
    }
}

/// A field together with how much of it is meant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Place {
    pub field: Field,
    pub length: usize,
}

impl Place {
    #[must_use]
    pub const fn new(field: Field, length: usize) -> Self {
        Self { field, length }
    }

    /// How far into this place a position is, if it is inside.
    #[must_use]
    pub const fn offset_of(self, position: Field) -> Option<usize> {
        let (start, position) = (self.field.start(), position.start());
        if start <= position && position < start + self.length {
            Some(position - start)
        } else {
            None
        }
    }
}
