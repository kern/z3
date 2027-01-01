//! What one rule leaves for the next within a turn.

use crate::fields::store::stored;

/// Results that the original passes on through shared memory.
///
/// Several rules use the same field, some of them long after it was set, so
/// these are kept between turns.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Work {
    /// A place, or the two numbers of a search, as the last rule left them.
    pub first: u16,
    pub second: u16,
    unused: u16,
    /// Which part of the map is scrolled in.
    pub map_part: u16,
    also_unused: u16,
    /// The buttons that move the map.
    pub map_buttons: u16,
    /// The slopes that the hero touches, one bit for each point looked at.
    pub slopes: u16,
    /// The same for walls.
    pub walls: u16,
    /// Where the ground was looked at last.
    pub looked_at: [u16; 2],
    /// Where the last character was drawn, across and down. On the map of a
    /// dungeon both numbers are wider.
    pub drawn_at: [u8; 2],
    /// How far a part of a character is from it, down and across.
    pub part_offset: [u8; 2],
}

stored! { Work, "work";
    WORK: first, u16;
    WORK + 2: second, u16;
    WORK + 4: unused, u16;
    WORK + 6: map_part, u16;
    WORK + 8: also_unused, u16;
    WORK + 10: map_buttons, u16;
    WORK + 12: slopes, u16;
    WORK + 14: walls, u16;
    SCRATCH_B: looked_at[0], u16;
    SCRATCH_C: looked_at[1], u16;
    DUNGMAP_VAR7: drawn_at, [u8; 2];
    DUNGMAP_VAR8: part_offset, [u8; 2];
}
