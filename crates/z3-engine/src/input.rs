//! Controller buttons and per-frame edge detection.

use core::fmt;
use core::ops::{BitAnd, BitOr, Not};

/// One controller button. The discriminant is its bit in [`Buttons`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Button {
    B = 0,
    Y = 1,
    Select = 2,
    Start = 3,
    Up = 4,
    Down = 5,
    Left = 6,
    Right = 7,
    A = 8,
    X = 9,
    L = 10,
    R = 11,
}

impl Button {
    pub const ALL: [Self; 12] = [
        Self::B,
        Self::Y,
        Self::Select,
        Self::Start,
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
        Self::A,
        Self::X,
        Self::L,
        Self::R,
    ];

    #[must_use]
    pub const fn mask(self) -> u16 {
        1 << self as u8
    }
}

/// A set of buttons.
///
/// The four bits above [`Button::R`] name no button. They are kept rather than
/// discarded because gameplay code may set arbitrary bits in the state it
/// shares with the controller, and import/export must be lossless.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Buttons(u16);

impl Buttons {
    pub const NONE: Self = Self(0);

    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    #[must_use]
    pub const fn bits(self) -> u16 {
        self.0
    }

    #[must_use]
    pub const fn contains(self, button: Button) -> bool {
        self.0 & button.mask() != 0
    }

    #[must_use]
    pub const fn with(self, button: Button) -> Self {
        Self(self.0 | button.mask())
    }

    /// Releases both directions of an axis when both are held, as the
    /// original game does before it reads the controller. A D-pad cannot
    /// report both, but keyboards and remapped gamepads can.
    #[must_use]
    pub const fn without_opposing_directions(self) -> Self {
        let mut bits = self.0;
        let vertical = Button::Up.mask() | Button::Down.mask();
        let horizontal = Button::Left.mask() | Button::Right.mask();
        if bits & vertical == vertical {
            bits &= !vertical;
        }
        if bits & horizontal == horizontal {
            bits &= !horizontal;
        }
        Self(bits)
    }
}

impl BitOr for Buttons {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl BitAnd for Buttons {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

impl Not for Buttons {
    type Output = Self;
    fn not(self) -> Self {
        Self(!self.0)
    }
}

impl From<Button> for Buttons {
    fn from(button: Button) -> Self {
        Self(button.mask())
    }
}

impl fmt::Debug for Buttons {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut set = f.debug_set();
        for button in Button::ALL {
            if self.contains(button) {
                set.entry(&button);
            }
        }
        let unnamed = self.0 & 0xf000;
        if unnamed != 0 {
            set.entry(&format_args!("unnamed {unnamed:#06x}"));
        }
        set.finish()
    }
}

/// What gameplay sees of the controller this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controller {
    /// Buttons currently down. Gameplay may override this, for example to
    /// walk the player automatically.
    pub held: Buttons,
    /// Buttons that went down since the previous sample. Gameplay may clear
    /// bits to consume a press.
    pub pressed: Buttons,
    /// The previous raw sample. Edge detection compares against this, never
    /// against `held`, so gameplay overrides do not create phantom presses.
    pub previous_sample: Buttons,
}

impl Controller {
    /// Takes a new hardware sample.
    pub fn sample(&mut self, raw: Buttons) {
        self.held = raw;
        self.pressed = raw & !self.previous_sample;
        self.previous_sample = raw;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presses_are_edges_against_the_previous_sample_not_held_overrides() {
        let mut controller = Controller::default();
        controller.sample(Button::A.into());
        assert!(controller.pressed.contains(Button::A));
        controller.held = Buttons::NONE;
        controller.sample(Buttons::from(Button::A) | Button::B.into());
        assert!(!controller.pressed.contains(Button::A));
        assert!(controller.pressed.contains(Button::B));
    }

    #[test]
    fn opposing_directions_cancel_per_axis() {
        let all = Buttons::from(Button::Up) | Button::Down.into() | Button::Left.into();
        assert_eq!(all.without_opposing_directions(), Button::Left.into());
    }
}
