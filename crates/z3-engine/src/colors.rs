//! The colors of the picture.

use crate::fields::store::stored;

/// How many colors a picture can have at once.
pub const COUNT: usize = 256;

/// Sixteen rows of sixteen colors. Each has five bits of red, of green and of
/// blue, red being lowest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Colors {
    pub shown: [u16; COUNT],
    /// What a fade leads to.
    pub goal: [u16; COUNT],
    /// What a map, a scene or the end of the game puts aside.
    pub kept: [u16; COUNT],
}

impl Default for Colors {
    fn default() -> Self {
        let black = [0; COUNT];
        Self {
            shown: black,
            goal: black,
            kept: black,
        }
    }
}

impl Colors {
    /// Changes a color at once, without a fade.
    pub fn set(&mut self, index: usize, color: u16) {
        self.shown[index] = color;
        self.goal[index] = color;
    }

    /// Where a loaded color goes: into the goal of a fade, or, counted on from
    /// there, at once into what is shown.
    pub fn loaded_mut(&mut self, index: usize) -> &mut u16 {
        match index.checked_sub(COUNT) {
            None => &mut self.goal[index],
            Some(index) => &mut self.shown[index],
        }
    }

    /// Ends a fade.
    pub fn show_goal(&mut self) {
        self.shown = self.goal;
    }
}

stored! { Colors, "colors";
    MAIN_PALETTE_BUFFER: shown, [u16; COUNT];
    AUX_PALETTE_BUFFER: goal, [u16; COUNT];
    MAPBAK_PALETTE: kept, [u16; COUNT];
}

#[cfg(test)]
mod tests {
    use super::{COUNT, Colors};

    #[test]
    fn loaded_colors_go_to_the_goal_or_are_shown_at_once() {
        let mut colors = Colors::default();
        *colors.loaded_mut(0x31) = 1;
        *colors.loaded_mut(COUNT + 0x31) = 2;
        assert_eq!((colors.goal[0x31], colors.shown[0x31]), (1, 2));
    }
}
