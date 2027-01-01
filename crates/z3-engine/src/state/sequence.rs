//! Counters of scenes and menus.

use crate::fields::store::{Stored, stored};

/// What scenes, menus and the drawing of rooms count with. The original has it all
/// at the same place, so one of them can leave something for the next.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Sequence {
    /// Where the first rows of the layer are that a room is drawn on.
    pub rows: [u16; 4],
    /// How fast the hero was thrown up last.
    pub thrown_up: u8,
    /// What a scene counts, or the line of a menu that is chosen.
    pub counter: u16,
    /// What it counts besides, or the slots to choose from.
    pub timer: u16,
    /// The saved game to copy.
    pub source: u16,
    pub rest: [u8; 18],
}

stored! { Sequence, "sequence";
    DUNG_LINE_PTRS_ROW0: rows, [u16; 4];
    DUNG_LINE_PTRS_ROW0 + 8: thrown_up, u8;
    SEQUENCE_COUNTER: counter, u16;
    SEQUENCE_TIMER: timer, u16;
    R20: source, u16;
    DUNG_LINE_PTRS_ROW0 + 15: rest, [u8; 18];
}

impl Sequence {
    /// Overwrites the values from the first on, as the original does when it
    /// draws a room or changes how pictures are stored.
    pub fn overwrite(&mut self, bytes: &[u8]) {
        let places = self.places().iter().enumerate();
        let all = places.flat_map(|(place, at)| (0..at.length).map(move |offset| (place, offset)));
        for ((place, offset), &byte) in all.zip(bytes) {
            self.set_byte(place, offset, byte);
        }
    }
}
