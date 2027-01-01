//! The map of a dungeon and the map of the world.

use crate::fields::store::stored;

/// What the maps show, and how far they have moved.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Maps {
    /// Whether the map moves to another floor.
    pub is_scrolling: u8,
    /// Which row of floors the hero is on, counted in twos.
    pub marker_row: u16,
    pub scrolls_to: u16,
    /// Where the map of a dungeon shows the hero.
    pub hero_x: u16,
    pub hero_y: u16,
    pub hero_floor_y: u16,
    pub zoom_step: u8,
    /// Whether the world is shown from near, with 0x80 until the picture follows.
    pub zoom: u8,
    pub zoom_timer: u8,
    /// The point that the tilted map turns around.
    pub center_x: u16,
    pub center_y: u16,
    /// Where the map of the world shows its marks.
    pub mark_x_low: [u8; 16],
    pub mark_x_high: [u8; 16],
    pub mark_y_low: [u8; 16],
    pub mark_y_high: [u8; 16],
    /// How far each mark has blinked. The first is the destination that is chosen.
    pub mark_step: [u8; 16],
}

impl Maps {
    /// The mark of the way back that the mirror leaves in the first world.
    pub const PORTAL: usize = 15;

    /// Where a mark is in the world, across and down.
    #[must_use]
    pub fn mark(&self, index: usize) -> (u16, u16) {
        (
            u16::from_le_bytes([self.mark_x_low[index], self.mark_x_high[index]]),
            u16::from_le_bytes([self.mark_y_low[index], self.mark_y_high[index]]),
        )
    }

    pub fn set_mark(&mut self, index: usize, (x, y): (u16, u16)) {
        [self.mark_x_low[index], self.mark_x_high[index]] = x.to_le_bytes();
        [self.mark_y_low[index], self.mark_y_high[index]] = y.to_le_bytes();
    }

    pub fn forget_portal(&mut self) {
        self.set_mark(Self::PORTAL, (0, 0));
        self.mark_step[Self::PORTAL] = 0;
    }
}

stored! { Maps, "maps";
    DUNGMAP_VAR2: is_scrolling, u8;
    DUNGMAP_IDX: marker_row, u16;
    DUNGMAP_VAR4: scrolls_to, u16;
    DUNGMAP_VAR3: hero_x, u16;
    DUNGMAP_VAR5: hero_y, u16;
    DUNGMAP_VAR6: hero_floor_y, u16;
    MAP_ZOOM_STEP: zoom_step, u8;
    OVERWORLD_MAP_FLAGS: zoom, u8;
    MAP_ZOOM_TIMER: zoom_timer, u8;
    MAP_TILT_CENTER_X: center_x, u16;
    MAP_TILT_CENTER_Y: center_y, u16;
    BIRD_TRAVEL_X_LO: mark_x_low, [u8; 16];
    BIRD_TRAVEL_X_HI: mark_x_high, [u8; 16];
    BIRD_TRAVEL_Y_LO: mark_y_low, [u8; 16];
    BIRD_TRAVEL_Y_HI: mark_y_high, [u8; 16];
    BIRDTRAVEL_VAR1: mark_step, [u8; 16];
}
