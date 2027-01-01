//! Where pictures of characters are drawn next.

pub mod artwork;
pub mod camera;
pub mod canvas;
pub mod cel;
pub mod cels;
pub mod colors;
pub mod display;
pub mod edits;
pub mod load_gfx;
pub mod look;
pub mod motion;
pub mod picture_store;
pub mod poly;
pub mod publish;
pub mod reach;
pub mod screen;
pub mod solid;
pub mod transfers;
pub mod window;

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
    pub hero_picture: u16,
    pub sword_picture: u8,
    pub shield_picture: u8,
    pub item_picture: u8,
    pub shadow_priority: u16,
    /// Where each region of the picture list goes on.
    pub region_ends: [u16; 6],
    pub region_turns: [u16; 6],
}

stored! { Drawing, "drawing";
    CEL_CUR_PTR: cursor, u16;
    CEL_EXT_CUR_PTR: size_cursor, u16;
    CEL_PRIORITY_VALUE: priority, u16;
    SORT_SPRITES_SETTING: sorts, u8;
    SORT_SPRITES_OFFSET_INTO_CEL_BUFFER: hero_start, u16;
    LINK_TRANSFER_GRAPHICS_INDEX: hero_picture, u16;
    LINK_TRANSFER_VAR3: sword_picture, u8;
    LINK_TRANSFER_VAR4: shield_picture, u8;
    LINK_TRANSFER_VAR5: item_picture, u8;
    CEL_PRIORITY_VALUE_2: shadow_priority, u16;
    CEL_REGION_BASE: region_ends, [u16; 6];
    CEL_ALLOC_ARR1: region_turns, [u16; 6];
}
