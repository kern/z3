//! The bytes behind every [`Field`].
//!
//! State moves out of here one domain at a time. A domain that has moved is
//! ordinary Rust data and the **only** authority for its places; this store
//! keeps everything else.
//!
//! Bytes a domain has taken hold [`VACATED`]. A bypassing write changes the
//! marker and is reported by `Memory::check_vacated`; a bypassing read sees the
//! marker instead of a plausible stale value.

use super::field::{Field, Place};
use super::layout::SIZE;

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

/// A number or a list of them, as the bytes that saved states have.
pub trait Bytes {
    fn byte(&self, offset: usize) -> u8;
    fn set_byte(&mut self, offset: usize, value: u8);
}

macro_rules! numbers {
    ($($kind:ty)*) => {$(
        impl Bytes for $kind {
            fn byte(&self, offset: usize) -> u8 {
                self.to_le_bytes()[offset]
            }

            fn set_byte(&mut self, offset: usize, value: u8) {
                let mut bytes = self.to_le_bytes();
                bytes[offset] = value;
                *self = Self::from_le_bytes(bytes);
            }
        }
    )*};
}

numbers! { u8 i8 u16 i16 u32 }

impl<T: Bytes, const N: usize> Bytes for [T; N] {
    fn byte(&self, offset: usize) -> u8 {
        self[offset / size_of::<T>()].byte(offset % size_of::<T>())
    }

    fn set_byte(&mut self, offset: usize, value: u8) {
        self[offset / size_of::<T>()].set_byte(offset % size_of::<T>(), value);
    }
}

impl<T: Bytes> Bytes for Box<T> {
    fn byte(&self, offset: usize) -> u8 {
        (**self).byte(offset)
    }

    fn set_byte(&mut self, offset: usize, value: u8) {
        (**self).set_byte(offset, value);
    }
}

/// A long list, which the standard library has no default for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Row<T, const N: usize>(pub [T; N]);

impl<T: Copy + Default, const N: usize> Default for Row<T, N> {
    fn default() -> Self {
        Self([T::default(); N])
    }
}

impl<T, const N: usize> std::ops::Deref for Row<T, N> {
    type Target = [T; N];

    fn deref(&self) -> &[T; N] {
        &self.0
    }
}

impl<T, const N: usize> std::ops::DerefMut for Row<T, N> {
    fn deref_mut(&mut self) -> &mut [T; N] {
        &mut self.0
    }
}

impl<T: Bytes, const N: usize> Bytes for Row<T, N> {
    fn byte(&self, offset: usize) -> u8 {
        self.0.byte(offset)
    }

    fn set_byte(&mut self, offset: usize, value: u8) {
        self.0.set_byte(offset, value);
    }
}

/// Pairs each field of a struct with its place in saved states.
macro_rules! stored {
    ($owner:ident, $name:literal; $($place:ident $(+ $offset:literal)?: $($field:ident).+ $([$index:literal])?, $kind:ty;)*) => {
        impl $crate::fields::store::Stored for $owner {
            fn name(&self) -> &'static str {
                $name
            }

            fn places(&self) -> &'static [$crate::fields::Place] {
                const PLACES: &[$crate::fields::Place] = &[
                    $($crate::fields::Place::new($crate::fields::$place$(.at($offset))?, size_of::<$kind>()),)*
                ];
                PLACES
            }

            fn byte(&self, place: usize, offset: usize) -> u8 {
                const FIELDS: &[fn(&$owner) -> &dyn $crate::fields::store::Bytes] =
                    &[$(|owner| &owner.$($field).+ $([$index])?,)*];
                FIELDS[place](self).byte(offset)
            }

            fn set_byte(&mut self, place: usize, offset: usize, value: u8) {
                const FIELDS: &[fn(&mut $owner) -> &mut dyn $crate::fields::store::Bytes] =
                    &[$(|owner| &mut owner.$($field).+ $([$index])?,)*];
                FIELDS[place](self).set_byte(offset, value);
            }
        }
    };
}
pub(crate) use stored;

/// A part of a struct as the byte that the rules use.
macro_rules! part {
    (get $of:ident (whole $field:ident)) => {
        $of.$field
    };
    (get $of:ident (signed $field:ident)) => {
        $of.$field.cast_unsigned()
    };
    (get $of:ident (low $field:ident)) => {
        $of.$field.to_le_bytes()[0]
    };
    (get $of:ident (high $field:ident)) => {
        $of.$field.to_le_bytes()[1]
    };
    (set $of:ident (whole $field:ident) $value:ident) => {
        $of.$field = $value
    };
    (set $of:ident (signed $field:ident) $value:ident) => {
        $of.$field = $value.cast_signed()
    };
    (set $of:ident (low $field:ident) $value:ident) => {
        $of.$field = $of.$field & 0xff00 | u16::from($value)
    };
    (set $of:ident (high $field:ident) $value:ident) => {
        $of.$field = $of.$field & 0xff | u16::from($value) << 8
    };
}
pub(crate) use part;

fn locate(owner: &dyn Stored, position: Field) -> Option<(usize, usize)> {
    let mut places = owner.places().iter().enumerate();
    places.find_map(|(index, place)| Some((index, place.offset_of(position)?)))
}

/// Which owner has each byte, for rules that work with positions.
pub struct Directory {
    spots: Box<[Option<Spot>]>,
}

/// A byte of an owner: `places()[place]` at an offset.
#[derive(Clone, Copy)]
pub struct Spot {
    pub owner: u8,
    pub place: u8,
    pub offset: u16,
}

impl Directory {
    pub fn of<'a>(owners: impl IntoIterator<Item = &'a dyn Stored>) -> Self {
        let mut spots = vec![None; SIZE].into_boxed_slice();
        for (owner, stored) in owners.into_iter().enumerate() {
            for (place, covered) in stored.places().iter().enumerate() {
                for offset in 0..covered.length {
                    spots[covered.field.start() + offset] = Some(Spot {
                        owner: u8::try_from(owner).expect("few owners"),
                        place: u8::try_from(place).expect("few places"),
                        offset: u16::try_from(offset).expect("short places"),
                    });
                }
            }
        }
        Self { spots }
    }

    #[must_use]
    pub fn find(&self, position: Field) -> Option<Spot> {
        self.spots[position.start()]
    }
}

/// Everything that Rust data does not own yet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Memory {
    bytes: Box<[u8]>,
}

impl Memory {
    #[must_use]
    pub fn filled(value: u8) -> Self {
        Self {
            bytes: vec![value; SIZE].into_boxed_slice(),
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

/// A write reached bytes that belong to a Rust-owned domain.
#[cfg(any(test, feature = "layout"))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VacatedWrite {
    pub domain: &'static str,
    pub position: usize,
    pub value: u8,
}

#[cfg(any(test, feature = "layout"))]
impl core::fmt::Display for VacatedWrite {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "raw write of {:#04x} to position {:#07x}, which is owned by the {} state",
            self.value, self.position, self.domain
        )
    }
}

#[cfg(any(test, feature = "layout"))]
impl std::error::Error for VacatedWrite {}

/// All bytes at once, in the order of the layout.
#[cfg(any(test, feature = "layout"))]
impl Memory {
    #[must_use]
    pub fn from_all(bytes: &[u8]) -> Self {
        assert_eq!(bytes.len(), SIZE);
        Self {
            bytes: bytes.into(),
        }
    }

    #[must_use]
    pub fn all<'a>(&self, owners: impl IntoIterator<Item = &'a dyn Stored>) -> Box<[u8]> {
        let mut complete = self.clone();
        complete.take_back(owners);
        complete.bytes
    }

    #[must_use]
    pub fn raw_byte(&self, position: Field) -> u8 {
        self.bytes[position.start()]
    }

    pub fn set_raw_byte(&mut self, position: Field, value: u8) {
        self.bytes[position.start()] = value;
    }

    /// Reports code that bypassed a domain by writing its old bytes. Those are
    /// taken from the domain, so a comparison could miss it.
    pub fn check_vacated<'a>(
        &self,
        owners: impl IntoIterator<Item = &'a dyn Stored>,
    ) -> Result<(), VacatedWrite> {
        for owner in owners {
            for place in owner.places() {
                let start = place.field.start();
                for position in start..start + place.length {
                    let value = self.bytes[position];
                    if value != VACATED {
                        return Err(VacatedWrite {
                            domain: owner.name(),
                            position,
                            value,
                        });
                    }
                }
            }
        }
        Ok(())
    }
}
