//! What of the world is in view.

use crate::fields::store::stored;

/// The view of a room or an area.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Camera {
    /// How far the layer with the hero has scrolled.
    pub back_x: u16,
    pub back_y: u16,
    /// How far the layer above or below has scrolled.
    pub front_x: u16,
    pub front_y: u16,
    pub text_x: u16,
    pub text_y: u16,
    /// What the picture uses, with the shaking.
    pub shown_back_x: u16,
    pub shown_back_y: u16,
    pub shown_front_x: u16,
    pub shown_front_y: u16,
    /// How far everything is shaken from its place.
    pub shake_x: u16,
    pub shake_y: u16,
    /// In 65536ths of a pixel.
    pub front_x_fraction: u16,
    pub front_y_fraction: u16,
    /// Whether the view rises with a hero in the air.
    pub follows_height: u8,
    /// Where the view stops. In a room: up and down, in a quadrant and in the whole room. In an area: top, bottom, left and right.
    pub bounds_y: [u16; 4],
    /// In a room: left and right, in a quadrant and in the whole room.
    pub bounds_x: [u16; 4],
    /// Where the view goes when the hero leaves up, down, left or right.
    pub targets: [u16; 4],
    /// The hero moves the view when they pass this line or the next one.
    pub follow_y_low: u16,
    pub follow_y_high: u16,
    pub follow_x_low: u16,
    pub follow_x_high: u16,
    /// How far the view has moved since the map was last extended: up, down, left and right.
    pub since_strip: [u16; 4],
    /// How far the camera moved this turn: down, then across.
    pub last_step: [u8; 2],
    /// How far the text is moved across in the lower half of a split picture.
    pub text_x_below: u16,
}

impl Camera {
    /// Both steps as one number: what the original adds where it means the step down.
    #[must_use]
    pub fn last_steps(&self) -> u16 {
        u16::from_le_bytes(self.last_step)
    }
}

stored! { Camera, "camera";
    BACK_SCROLL_X: back_x, u16;
    BACK_SCROLL_Y: back_y, u16;
    FRONT_SCROLL_X: front_x, u16;
    FRONT_SCROLL_Y: front_y, u16;
    TEXT_SCROLL_X: text_x, u16;
    TEXT_SCROLL_Y: text_y, u16;
    BACK_SCROLL_X_SHOWN: shown_back_x, u16;
    BACK_SCROLL_Y_SHOWN: shown_back_y, u16;
    FRONT_SCROLL_X_SHOWN: shown_front_x, u16;
    FRONT_SCROLL_Y_SHOWN: shown_front_y, u16;
    BG1_X_OFFSET: shake_x, u16;
    BG1_Y_OFFSET: shake_y, u16;
    FRONT_SCROLL_X_FRACTION: front_x_fraction, u16;
    FRONT_SCROLL_Y_FRACTION: front_y_fraction, u16;
    ALLOW_SCROLL_Z: follows_height, u8;
    ROOM_BOUNDS_Y: bounds_y, [u16; 4];
    ROOM_BOUNDS_X: bounds_x, [u16; 4];
    UP_DOWN_SCROLL_TARGET: targets, [u16; 4];
    CAMERA_Y_COORD_SCROLL_LOW: follow_y_low, u16;
    CAMERA_Y_COORD_SCROLL_HI: follow_y_high, u16;
    CAMERA_X_COORD_SCROLL_LOW: follow_x_low, u16;
    CAMERA_X_COORD_SCROLL_HI: follow_x_high, u16;
    OVERWORLD_UNK1: since_strip, [u16; 4];
    CAMERA_STEP: last_step, [u8; 2];
    SCENE_MARK_A: text_x_below, u16;
}

impl Camera {
    /// Scrolls both layers to the same place at once.
    pub fn show_all_at(&mut self, x: u16, y: u16) {
        (self.back_x, self.shown_back_x) = (x, x);
        (self.front_x, self.shown_front_x) = (x, x);
        (self.back_y, self.shown_back_y) = (y, y);
        (self.front_y, self.shown_front_y) = (y, y);
    }

    /// Moves the two sides of the quadrant (from 0) or of the room (from 1).
    pub(crate) fn move_sides(bounds: &mut [u16; 4], from: usize, distance: u16) {
        for side in [from, from + 2] {
            bounds[side] = bounds[side].wrapping_add(distance);
        }
    }

    /// Moves the view back by a distance across and down, without its bounds.
    pub(crate) fn move_back(&mut self, across: u16, down: u16) {
        for x in [
            &mut self.back_x,
            &mut self.front_x,
            &mut self.shown_back_x,
            &mut self.shown_front_x,
            &mut self.follow_x_low,
        ] {
            *x = x.wrapping_sub(across);
        }
        for y in [
            &mut self.back_y,
            &mut self.front_y,
            &mut self.shown_back_y,
            &mut self.shown_front_y,
            &mut self.follow_y_low,
        ] {
            *y = y.wrapping_sub(down);
        }
    }
}
