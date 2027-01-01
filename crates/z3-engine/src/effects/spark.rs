//! The spark of a blow that is fended off.

use crate::fields::store::stored;

/// There is one at a time, for the sword, shots and shields alike.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Spark {
    /// What is left of it, 0 when there is none.
    pub step: u8,
    /// Until the next step.
    pub delay: u8,
    pub x: u8,
    pub y: u8,
    pub layer: u8,
}

stored! { Spark, "spark";
    REPULSESPARK_TIMER: step, u8;
    REPULSESPARK_ANIM_DELAY: delay, u8;
    REPULSESPARK_X_LO: x, u8;
    REPULSESPARK_Y_LO: y, u8;
    REPULSESPARK_FLOOR_STATUS: layer, u8;
}
