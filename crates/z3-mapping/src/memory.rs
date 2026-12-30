//! The bytes behind every [`Field`].
//!
//! State moves out of here one domain at a time. A domain that has moved is
//! ordinary Rust data and the **only** authority for its places; this store
//! keeps everything else. The complete image that C would hold is produced from
//! both on demand, never kept as a second live copy.
//!
//! Bytes a domain has taken hold [`VACATED`]. A bypassing write changes the
//! marker and is reported by `Memory::check_vacated`; a bypassing read sees the
//! marker instead of a plausible stale value.

use z3_core::WRAM_SIZE;

use crate::field::{Field, Place};

/// Marker left in bytes whose authority moved to a Rust domain.
pub const VACATED: u8 = 0xc3;

/// Lossless mapping between Rust-owned state and the places it replaces.
///
/// `set_byte` followed by `byte` must return the same value for every offset
/// in `places`. Both are only called with such offsets.
pub trait Stored {
    fn name(&self) -> &'static str;
    /// Everything the domain owns. Places of all domains are disjoint.
    fn places(&self) -> &'static [Place];
    /// A byte of `places()[place]`.
    fn byte(&self, place: usize, offset: usize) -> u8;
    fn set_byte(&mut self, place: usize, offset: usize, value: u8);
}

fn locate(owner: &dyn Stored, position: Field) -> Option<(usize, usize)> {
    let mut places = owner.places().iter().enumerate();
    places.find_map(|(index, place)| Some((index, place.offset_of(position)?)))
}

/// Everything that Rust data does not own yet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Memory {
    bytes: Box<[u8; WRAM_SIZE]>,
}

impl Memory {
    #[must_use]
    pub fn filled(value: u8) -> Self {
        let bytes = vec![value; WRAM_SIZE].into_boxed_slice();
        Self {
            bytes: bytes.try_into().expect("exactly one image"),
        }
    }

    /// Moves each owner's bytes out and marks them vacated.
    pub fn hand_over<'a>(&mut self, owners: impl IntoIterator<Item = &'a mut dyn Stored>) {
        for owner in owners {
            for (index, place) in owner.places().iter().enumerate() {
                for offset in 0..place.length {
                    let byte = &mut self.bytes[place.field.start() + offset];
                    owner.set_byte(index, offset, *byte);
                    *byte = VACATED;
                }
            }
        }
    }

    /// Undoes [`Self::hand_over`].
    pub fn take_back<'a>(&mut self, owners: impl IntoIterator<Item = &'a dyn Stored>) {
        for owner in owners {
            for (index, place) in owner.places().iter().enumerate() {
                for offset in 0..place.length {
                    self.bytes[place.field.start() + offset] = owner.byte(index, offset);
                }
            }
        }
    }

    /// The byte here, or nothing if an owner may have it.
    #[inline]
    #[must_use]
    pub fn byte(&self, position: Field) -> Option<u8> {
        match self.bytes[position.start()] {
            VACATED => None,
            value => Some(value),
        }
    }

    /// Whether the byte could be stored here; if not, an owner may have it.
    #[inline]
    pub fn set_byte(&mut self, position: Field, value: u8) -> bool {
        let byte = &mut self.bytes[position.start()];
        let here = *byte != VACATED;
        if here {
            *byte = value;
        }
        here
    }

    #[must_use]
    pub fn owned_byte<'a>(
        &self,
        owners: impl IntoIterator<Item = &'a dyn Stored>,
        position: Field,
    ) -> u8 {
        for owner in owners {
            if let Some((place, offset)) = locate(owner, position) {
                return owner.byte(place, offset);
            }
        }
        self.bytes[position.start()]
    }

    pub fn set_owned_byte<'a>(
        &mut self,
        owners: impl IntoIterator<Item = &'a mut dyn Stored>,
        position: Field,
        value: u8,
    ) {
        for owner in owners {
            if let Some((place, offset)) = locate(owner, position) {
                owner.set_byte(place, offset, value);
                return;
            }
        }
        self.bytes[position.start()] = value;
    }

    #[must_use]
    pub fn bytes(&self, field: Field, length: usize) -> &[u8] {
        &self.bytes[field.start()..][..length]
    }

    pub fn bytes_mut(&mut self, field: Field, length: usize) -> &mut [u8] {
        &mut self.bytes[field.start()..][..length]
    }

    /// Everything from here on, for data whose length only its contents tell.
    #[must_use]
    pub fn bytes_from(&self, field: Field) -> &[u8] {
        &self.bytes[field.start()..]
    }

    pub fn bytes_from_mut(&mut self, field: Field) -> &mut [u8] {
        &mut self.bytes[field.start()..]
    }

    /// Runs `operation` on a destination and a source buffer. If they overlap
    /// it is given a copy of the source.
    pub fn with_buffers<T>(
        &mut self,
        source: Place,
        destination: Place,
        operation: impl FnOnce(&mut [u8], &[u8]) -> T,
    ) -> T {
        let range = |place: Place| place.field.start()..place.field.start() + place.length;
        let (source, destination) = (range(source), range(destination));
        if source.end <= destination.start {
            let (before, after) = self.bytes.split_at_mut(destination.start);
            operation(&mut after[..destination.len()], &before[source])
        } else if destination.end <= source.start {
            let (before, after) = self.bytes.split_at_mut(source.start);
            operation(&mut before[destination], &after[..source.len()])
        } else {
            let copy = self.bytes[source].to_vec();
            operation(&mut self.bytes[destination], &copy)
        }
    }
}

/// The owner of any part of a place, if one has it.
#[must_use]
pub fn owner_of<'a>(
    owners: impl IntoIterator<Item = &'a dyn Stored>,
    wanted: Place,
) -> Option<&'static str> {
    let overlaps = |place: &Place| {
        wanted.length > 0
            && (place.offset_of(wanted.field).is_some() || wanted.offset_of(place.field).is_some())
    };
    let mut owners = owners.into_iter();
    owners
        .find(|owner| owner.places().iter().any(overlaps))
        .map(Stored::name)
}

#[cfg(feature = "original")]
mod original {
    use super::{Memory, Stored, VACATED};
    use core::fmt;
    use core::ops::{Deref, DerefMut};
    use z3_core::WRAM_SIZE;

    /// A raw write reached bytes that belong to a Rust-owned domain.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct VacatedWrite {
        pub domain: &'static str,
        pub address: usize,
        pub value: u8,
    }

    impl fmt::Display for VacatedWrite {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(
                f,
                "raw write of {:#04x} to WRAM {:#07x}, which is owned by the {} state",
                self.value, self.address, self.domain
            )
        }
    }

    impl std::error::Error for VacatedWrite {}

    impl Memory {
        #[must_use]
        pub fn from_image(image: &[u8; WRAM_SIZE]) -> Self {
            let mut memory = Self::filled(0);
            memory.bytes.copy_from_slice(image);
            memory
        }

        /// The exact bytes C would hold.
        #[must_use]
        pub fn image<'a>(
            &self,
            owners: impl IntoIterator<Item = &'a dyn Stored>,
        ) -> Box<[u8; WRAM_SIZE]> {
            let mut complete = self.clone();
            complete.take_back(owners);
            complete.bytes
        }

        /// Reports code that bypassed a domain by writing its old bytes. The
        /// image takes those from the domain, so a comparison could miss it.
        pub fn check_vacated<'a>(
            &self,
            owners: impl IntoIterator<Item = &'a dyn Stored>,
        ) -> Result<(), VacatedWrite> {
            for owner in owners {
                for place in owner.places() {
                    for address in place.field.start()..place.field.start() + place.length {
                        let value = self.bytes[address];
                        if value != VACATED {
                            return Err(VacatedWrite {
                                domain: owner.name(),
                                address,
                                value,
                            });
                        }
                    }
                }
            }
            Ok(())
        }
    }

    impl Deref for Memory {
        type Target = [u8; WRAM_SIZE];

        fn deref(&self) -> &Self::Target {
            &self.bytes
        }
    }

    impl DerefMut for Memory {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.bytes
        }
    }
}

#[cfg(feature = "original")]
pub use original::VacatedWrite;
