//! What the game is busy with.

use crate::fields::store::stored;

/// The module that runs and how far it is.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Scene {
    /// What goes on: a room, an area, a menu and so on.
    pub module: u8,
    /// Which part of it. 0 is ordinary play.
    pub step: u8,
    pub substep: u8,
    /// The module that a menu or a message returns to.
    pub interrupted: u8,
    pub turn_finished: u8,
    /// Counts turns and starts again after 255.
    pub frame: u8,
    pub indoors: u8,
}

stored! { Scene, "scene";
    MAIN_MODULE_INDEX: module, u8;
    SUBMODULE_INDEX: step, u8;
    SUBSUBMODULE_INDEX: substep, u8;
    SAVED_MODULE_FOR_MENU: interrupted, u8;
    TURN_FINISHED: turn_finished, u8;
    FRAME_COUNTER: frame, u8;
    PLAYER_IS_INDOORS: indoors, u8;
}
