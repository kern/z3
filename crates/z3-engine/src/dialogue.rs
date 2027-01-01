//! What people say.

use crate::fields::store::{Row, stored};

/// The message on the screen and the answer.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Dialogue {
    /// Which message is shown.
    pub number: u16,
    pub step: u8,
    pub render_step: u8,
    /// What the player chose, counted from 0.
    pub choice: u8,
    pub wait: u16,
    pub line_wait: u8,
    pub read_position: u16,
    pub tile: u16,
    pub speed: u8,
    pub speed_left: u8,
    /// Whether the next letter starts a line.
    pub starts_line: u16,
    /// The line that is written, counted in twos.
    pub line: u16,
    /// The next letter, among those of all lines.
    pub letter: u16,
    /// Where the line begins in the picture of the text.
    pub line_start: u16,
    /// Where the box begins on the screen.
    pub box_corner: u16,
    /// The row of the box that is drawn.
    pub box_row: u16,
    pub border_step: u8,
    pub scrolled: u8,
    pub scroll_speed: u8,
    /// The numbers in a message: two digits each, the lower half first.
    pub digits: [u8; 2],
    pub choice_before: u8,
    /// Where each letter of a line ends.
    pub letter_ends: Row<u8, 200>,
    /// Where each message begins, as the original counts.
    pub places: Row<[u8; 3], 398>,
    /// The same, written again by the last scenes.
    pub last_places: Row<[u8; 3], 398>,
}

stored! { Dialogue, "dialogue";
    DIALOGUE_MESSAGE_INDEX: number, u16;
    MESSAGING_MODULE: step, u8;
    TEXT_RENDER_STATE: render_step, u8;
    CHOICE_IN_MULTISELECT_BOX: choice, u8;
    TEXT_WAIT_COUNTDOWN: wait, u16;
    TEXT_WAIT_COUNTDOWN2: line_wait, u8;
    DIALOGUE_MSG_READ_POS: read_position, u16;
    TEXT_TILEMAP_CUR: tile, u16;
    VWF_LINE_SPEED: speed, u8;
    VWF_LINE_SPEED_CUR: speed_left, u8;
    VWF_FLAG_NEXT_LINE: starts_line, u16;
    VWF_CURLINE: line, u16;
    VWF_VAR1: letter, u16;
    VWF_LINE_PTR: line_start, u16;
    TEXT_MSGBOX_TOPLEFT: box_corner, u16;
    TEXT_MSGBOX_TOPLEFT_COPY: box_row, u16;
    TEXT_INCREMENTAL_STATE: border_step, u8;
    DIALOGUE_STEP: scrolled, u8;
    DIALOGUE_SCROLL_SPEED: scroll_speed, u8;
    DIALOGUE_NUMBER: digits, [u8; 2];
    CHOICE_IN_MULTISELECT_BOX_BAK: choice_before, u8;
    VWF_ARR: letter_ends, [u8; 200];
    DIALOGUE_OFFSETS: places, [[u8; 3]; 398];
    KTEXTDIALOGUEPOINTERS: last_places, [[u8; 3]; 398];
}
