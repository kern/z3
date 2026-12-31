//! Pictures in full color and of any size, which the original has none of.
//!
//! A quest places them anew every turn, with [`GameState::place_artwork`]. A
//! machine that cannot show them, like the original console, leaves them out.

use std::sync::Arc;

use crate::game_state::GameState;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Image {
    width: usize,
    /// Red, green, blue and opacity of each dot, row by row.
    dots: Vec<[u8; 4]>,
}

impl Image {
    /// # Panics
    /// Panics if the dots do not fill whole rows.
    #[must_use]
    pub fn new(width: usize, dots: Vec<[u8; 4]>) -> Self {
        assert!(width > 0 && dots.len().is_multiple_of(width));
        Self { width, dots }
    }

    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }

    #[must_use]
    pub fn height(&self) -> usize {
        self.dots.len() / self.width
    }

    #[must_use]
    pub fn row(&self, row: usize) -> &[[u8; 4]] {
        &self.dots[row * self.width..][..self.width]
    }
}

/// What a picture lies behind.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Depth {
    /// Nothing at all.
    Front,
    /// The text layer and the scenery's raised parts, like characters.
    Characters,
    /// The same, everything of [`Self::Characters`], and whoever stands further
    /// down. The number is where the feet are, down from the picture's origin.
    Standing(i64),
    /// Everything but the backdrop.
    Backdrop,
}

impl Depth {
    /// Of shadows, which lie under everyone who stands.
    pub const SHADOW: Self = Self::Standing(i64::MIN);

    /// Pictures with a lower one are shown first.
    #[must_use]
    pub const fn order(self) -> (u8, i64) {
        match self {
            Self::Backdrop => (0, 0),
            Self::Standing(feet) => (1, feet),
            Self::Characters => (2, 0),
            Self::Front => (3, 0),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Origin {
    /// The top left corner of the original's part of the picture.
    Screen,
    /// The corner of the world or room, so that it moves with the scenery.
    World,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Placed {
    pub image: Arc<Image>,
    pub origin: Origin,
    pub x: i64,
    pub y: i64,
    pub depth: Depth,
}

impl GameState {
    /// Shows a picture this turn, in front of those of the same depth.
    pub fn place_artwork(&mut self, picture: Placed) {
        self.artwork.push(picture);
    }

    #[must_use]
    pub fn artwork(&self) -> &[Placed] {
        &self.artwork
    }
}
