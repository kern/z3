//! The list of small pictures that are shown this turn.

use crate::drawing::cel::CEL_ENTRY_COUNT;
use crate::drawing::cel::CelEnt;
use crate::fields::store::{Bytes, Row, stored};

/// The small pictures of all characters and effects, the nearest first.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Cels {
    pub entries: Row<CelEnt, CEL_ENTRY_COUNT>,
    /// The sizes, four to a byte, as they are shown.
    pub(crate) packed_sizes: [u8; CEL_ENTRY_COUNT / 4],
    /// For each picture 2 if it is large, and 1 if it is beyond the left edge.
    pub sizes: Row<u8, CEL_ENTRY_COUNT>,
}

stored! { Cels, "cels";
    CEL_BUF: entries, [CelEnt; CEL_ENTRY_COUNT];
    EXTENDED_CEL: packed_sizes, [u8; CEL_ENTRY_COUNT / 4];
    BYTEWISE_EXTENDED_CEL: sizes, [u8; CEL_ENTRY_COUNT];
}

impl Bytes for CelEnt {
    fn byte(&self, offset: usize) -> u8 {
        [self.x, self.y, self.charnum, self.flags][offset]
    }

    fn set_byte(&mut self, offset: usize, value: u8) {
        let fields = [&mut self.x, &mut self.y, &mut self.charnum, &mut self.flags];
        for (_, field) in fields.into_iter().enumerate().filter(|f| f.0 == offset) {
            *field = value;
        }
    }
}

impl Cels {
    const HIDDEN: u8 = crate::drawing::cel::GONE;

    /// Moves every picture off the screen.
    pub fn hide_all(&mut self) {
        for entry in &mut self.entries.0 {
            entry.y = Self::HIDDEN;
        }
    }

    /// Puts four sizes into each byte.
    pub(crate) fn pack_sizes(&mut self) {
        let (sizes, _) = self.sizes.0.as_chunks::<4>();
        for (packed, sizes) in self.packed_sizes.iter_mut().zip(sizes) {
            let places = sizes.iter().enumerate();
            *packed = places.fold(0, |all, (place, size)| all | size << (2 * place));
        }
    }

    /// The pictures in the format that they are shown in.
    fn words(&self, sizes: impl Fn(usize) -> u16) -> [u16; 0x110] {
        core::array::from_fn(|word| match word.checked_sub(CEL_ENTRY_COUNT * 2) {
            Some(place) => sizes(place),
            None => {
                let entry = self.entries.0[word / 2];
                u16::from_le_bytes(if word % 2 == 0 {
                    [entry.x, entry.y]
                } else {
                    [entry.charnum, entry.flags]
                })
            }
        })
    }

    /// The same, with the sizes that were packed last.
    #[must_use]
    pub(crate) fn shown_words(&self) -> [u16; 0x110] {
        let (pairs, _) = self.packed_sizes.as_chunks::<2>();
        self.words(|place| u16::from_le_bytes(pairs[place]))
    }

    /// The same, with the sizes as they are now.
    #[must_use]
    pub(crate) fn current_words(&self) -> [u16; 0x110] {
        let (eights, _) = self.sizes.0.as_chunks::<8>();
        self.words(|place| {
            let sizes = eights[place].iter().enumerate();
            sizes.fold(0, |all, (size, bits)| {
                all | u16::from(bits & 3) << (size * 2)
            })
        })
    }
}
