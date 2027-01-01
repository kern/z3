//! Where pictures of characters are drawn next.

use crate::fields::store::stored;

/// The place in the list of pictures, and what they have in common.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Drawing {
    /// Where the next picture goes.
    pub cursor: u16,
    /// Where its size goes.
    pub size_cursor: u16,
    /// In front of which layers pictures are, with their colors.
    pub priority: u16,
    /// Whether pictures are sorted by where they stand.
    pub sorts: u8,
    /// Where the hero's pictures start.
    pub hero_start: u16,
}

stored! { Drawing, "drawing";
    CEL_CUR_PTR: cursor, u16;
    CEL_EXT_CUR_PTR: size_cursor, u16;
    CEL_PRIORITY_VALUE: priority, u16;
    SORT_SPRITES_SETTING: sorts, u8;
    SORT_SPRITES_OFFSET_INTO_CEL_BUFFER: hero_start, u16;
}
