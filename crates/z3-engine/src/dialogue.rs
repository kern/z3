//! What people say.

use crate::fields::store::stored;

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
}
