//! The edge of the outdoor map that comes into view.

use crate::fields::store::stored;

/// Which row or column is drawn next, and where.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Strip {
    pub source: u16,
    pub position: u16,
    pub target: u16,
    /// The same for the other direction, if both come into view.
    pub other_target: u16,
    pub other_position: u16,
}

stored! { Strip, "strip";
    MAP16_LOAD_SRC_OFF: source, u16;
    MAP16_LOAD_VAR2: position, u16;
    MAP16_LOAD_DST_OFF: target, u16;
    MAP16_LOAD_DST_SAVED: other_target, u16;
    MAP16_LOAD_VAR2_SAVED: other_position, u16;
}
