//! Opaque positions in the game's stored state.

use core::ops::{Add, AddAssign, Sub};

/// A named part of game memory, or a position inside one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Field {
    address: u32,
    end: u32,
}

impl Field {
    pub(crate) const fn new(address: usize, length: usize) -> Self {
        Self {
            address: address as u32,
            end: (address + length) as u32,
        }
    }

    /// The position `offset` bytes further. Fails to compile in a constant if
    /// that is outside the place.
    #[must_use]
    pub const fn at(self, offset: usize) -> Self {
        assert!(
            (self.address as usize) + offset < self.end as usize,
            "offset outside the place"
        );
        Self {
            address: self.address + offset as u32,
            end: self.end,
        }
    }

    /// Bytes from `start` to this position, or 0 if it is not after it.
    #[must_use]
    pub const fn offset_from(self, start: Self) -> usize {
        self.address.saturating_sub(start.address) as usize
    }

    /// Checked in debug builds only. The original indexes some lists past their
    /// end and reads their neighbours; a release build does what it did.
    #[inline]
    #[track_caller]
    pub fn check(self, length: usize) {
        debug_assert!(
            self.address as usize + length <= self.end as usize,
            "{length} bytes at {:#x} leave a place that ends at {:#x}",
            self.address,
            self.end
        );
    }

    pub(crate) const fn start(self) -> usize {
        self.address as usize
    }

    /// The value C stores for a pointer to this position. Such values are part
    /// of the compared state, so they keep the original's form.
    #[must_use]
    pub const fn pointer(self) -> u16 {
        self.address as u16
    }

    /// The position a stored pointer into this place refers to.
    #[must_use]
    pub const fn follow(self, pointer: u16) -> Self {
        Self {
            address: pointer as u32,
            end: self.end,
        }
    }

    /// This position without an end, for the character and effect lists: the
    /// original reads some of them with a "no parent" index such as 255.
    pub const fn unbounded(self) -> Self {
        Self {
            address: self.address,
            end: z3_core::WRAM_SIZE as u32,
        }
    }

    /// The place at an original address, open-ended.
    #[cfg(feature = "original")]
    #[must_use]
    pub const fn original(address: usize) -> Self {
        Self::new(address, z3_core::WRAM_SIZE - address)
    }

    #[cfg(feature = "original")]
    #[must_use]
    pub const fn address(self) -> usize {
        self.address as usize
    }
}

impl Field {
    /// A position a signed number of bytes away.
    #[must_use]
    pub fn offset_by(self, bytes: isize) -> Self {
        Self {
            address: self.address.wrapping_add_signed(bytes as i32),
            end: self.end,
        }
    }
}

impl Add<usize> for Field {
    type Output = Self;

    #[inline]
    fn add(self, offset: usize) -> Self {
        Self {
            address: self.address.wrapping_add(offset as u32),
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
            address: self.address.wrapping_sub(offset as u32),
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
