//! What the player presses.

use crate::fields::store::stored;

/// The buttons, in two groups as the original has them.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Buttons {
    /// From the highest bit: B, Y, Select, Start, up, down, left and right.
    pub held: u8,
    /// From the highest bit: A, X, L and R.
    pub held_more: u8,
    /// What was not held a turn ago.
    pub pressed: u8,
    pub pressed_more: u8,
    /// What was held a turn ago.
    pub before: u8,
    pub before_more: u8,
}

stored! { Buttons, "buttons";
    BUTTONS_HELD: held, u8;
    BUTTONS_HELD_2: held_more, u8;
    BUTTONS_PRESSED: pressed, u8;
    BUTTONS_PRESSED_2: pressed_more, u8;
    BUTTONS_BEFORE: before, u8;
    BUTTONS_BEFORE_2: before_more, u8;
}
