//! What the engine and quests ask of the screen, without naming any hardware.
//!
//! The parity layer implements [`Screen`] with the original console's picture
//! chip, so that every frame can be compared with C pixel by pixel.

use crate::fields as at;
use crate::game::Game;
use crate::reach::Spot;

/// Size of the store that holds tile pictures and layer maps.
pub const PICTURE_WORDS: usize = 0x8000;

pub const COLORS: usize = 0x100;
/// 128 pictures of characters: two words each, then two more bits each.
pub type CelList = [u16; 0x110];

/// Where the picture store holds the tile pictures of the front and back
/// layers, the text layer and the characters.
pub const SCENERY_PICTURES: usize = 0x2000;
pub const TEXT_PICTURES: usize = 0x7000;
pub const CHARACTER_PICTURES: usize = 0x4000;

pub trait Screen {
    fn pictures(&self) -> &[u16; PICTURE_WORDS];
    fn pictures_mut(&mut self) -> &mut [u16; PICTURE_WORDS];
    /// Chooses where in the picture store a layer's map is.
    fn set_layer_map(&mut self, layer: Layer, map: LayerMap);
    fn set_colors(&mut self, colors: &[u16; COLORS]);
    /// Replaces the characters' pictures. Lists after the first lie behind it.
    fn set_cels(&mut self, first: &CelList, others: Vec<CelList>);
    /// Exact places of the lists' pictures, for pictures larger than the
    /// original can show. Only comes after [`Self::set_cels`] and only if the
    /// [reach](crate::reach) is set.
    fn place_cels(&mut self, spots: Vec<Vec<Option<Spot>>>);
    /// Shows the layers in a new way from the next picture on.
    fn show(&mut self, view: &View);
    /// Text tiles start at the beginning of the picture store again.
    fn reset_text_pictures(&mut self);
    /// Installs an effect that changes the picture from line to line. It shows
    /// while the game's line effect switch is on.
    fn set_line_effect(&mut self, effect: LineEffect);
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Layer {
    Front,
    Back,
    Text,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LayerMap {
    pub start: usize,
    /// Two screens wide and high instead of one.
    pub large: bool,
}

impl LayerMap {
    #[must_use]
    pub const fn large(start: usize) -> Self {
        Self { start, large: true }
    }

    #[must_use]
    pub const fn small(start: usize) -> Self {
        Self {
            start,
            large: false,
        }
    }
}

/// How the layers are shown and mixed. Sets of layers have one bit each: front,
/// back, text, none, characters and backdrop, from the lowest.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct View {
    /// Which windows apply to each layer, four bits per layer.
    pub windows: [u8; 3],
    pub blend_control: u8,
    pub blend_mode: u8,
    /// Changes of the fixed color that is mixed in, each for the primary colors
    /// named in its upper three bits.
    pub tints: [u8; 3],
    pub visible: u8,
    pub blended: u8,
    pub windowed_visible: u8,
    pub windowed_blended: u8,
    /// Of the front, back and text layers.
    pub scroll: [(u16, u16); 3],
    /// Up to 15. The top bit turns the picture off.
    pub brightness: u8,
    /// Size of the coarse dots above the set of layers that have them.
    pub mosaic: u8,
    /// Where the flat map is turned about, if it is shown.
    pub flat_map: Option<(u16, u16)>,
}

impl View {
    #[must_use]
    pub fn of(game: &Game<'_>) -> Self {
        let byte = |place| game.get_u8(place);
        let pair = |x, y| (game.get_u16(x), game.get_u16(y));
        let flat = byte(at::LAYER_MODE) & 7 == 7;
        Self {
            windows: [at::SCENERY_WINDOW, at::TEXT_WINDOW, at::SPRITE_WINDOW].map(byte),
            blend_control: byte(at::BLEND_CONTROL),
            blend_mode: byte(at::BLEND_MODE),
            tints: [at::TINT_RED, at::TINT_GREEN, at::TINT_BLUE].map(byte),
            visible: byte(at::VISIBLE_LAYERS),
            blended: byte(at::BLEND_LAYERS),
            windowed_visible: byte(at::WINDOWED_VISIBLE_LAYERS),
            windowed_blended: byte(at::WINDOWED_BLEND_LAYERS),
            scroll: [
                pair(at::FRONT_SCROLL_X_SHOWN, at::FRONT_SCROLL_Y_SHOWN),
                pair(at::BACK_SCROLL_X_SHOWN, at::BACK_SCROLL_Y_SHOWN),
                pair(at::TEXT_SCROLL_X, at::TEXT_SCROLL_Y),
            ],
            brightness: byte(at::BRIGHTNESS),
            mosaic: byte(at::MOSAIC),
            flat_map: flat.then(|| pair(at::MAP_TILT_CENTER_X, at::MAP_TILT_CENTER_Y)),
        }
    }
}

/// Dots shown beyond the original's 256 by 224.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Margins {
    pub left: usize,
    pub right: usize,
    pub bottom: usize,
    pub top: usize,
}

impl Margins {
    #[must_use]
    pub const fn new(left: usize, right: usize, bottom: usize) -> Self {
        Self {
            left,
            right,
            bottom,
            top: 0,
        }
    }

    /// Whether this is more than the original's numbers are enough for.
    #[must_use]
    pub const fn go_beyond(self, most: Self) -> bool {
        self.left > most.left
            || self.right > most.right
            || self.bottom > most.bottom
            || self.top > most.top
    }

    /// The part of the wanted margins that has something to show now: rooms
    /// and areas end somewhere.
    #[must_use]
    pub fn shown(game: &Game<'_>, wanted: Self) -> Self {
        const MESSAGE: u8 = 14;
        const LARGE_MAP: u8 = 7;
        if game.memory().current_land().is_some() {
            return wanted;
        }
        // A bound that was passed already does not limit the picture.
        let up_to = |end: u16, from: u16| usize::from(end).wrapping_sub(usize::from(from));
        let word = |place| game.get_u16(place);
        let main_module = game.get_u8(at::MAIN_MODULE_INDEX);
        let module = if main_module == MESSAGE {
            game.get_u8(at::SAVED_MODULE_FOR_MENU)
        } else {
            main_module
        };
        let (x, y) = (word(at::BACK_SCROLL_X), word(at::BACK_SCROLL_Y));
        let mut shown = match module {
            9 if main_module == MESSAGE
                && game.get_u8(at::SUBMODULE_INDEX) == LARGE_MAP
                && game.get_u8(at::OVERWORLD_MAP_STATE) >= 4 =>
            {
                wanted
            }
            9 => Self {
                left: up_to(x, word(at::ROOM_BOUNDS_Y + 4)),
                right: up_to(word(at::ROOM_BOUNDS_Y + 6), x),
                bottom: up_to(word(at::ROOM_BOUNDS_Y + 2), y),
                top: up_to(y, word(at::ROOM_BOUNDS_Y)),
            },
            7 => {
                let far = |bounds: at::Field, quadrant: u8, side: usize| {
                    word(bounds + (usize::from(quadrant >> 1) + side) * 2)
                };
                let across = game.get_u8(at::QUADRANT_FULLSIZE_X);
                let down = game.get_u8(at::QUADRANT_FULLSIZE_Y);
                // A lantern lights only the middle.
                let dark = game.get_u8(at::HDR_DUNGEON_DARK_WITH_LANTERN) != 0
                    && game.get_u8(at::BLEND_LAYERS) != 0;
                let side = |dots: u16| if dark { 0 } else { usize::from(dots) };
                Self {
                    left: side(x.saturating_sub(far(at::ROOM_BOUNDS_X, across, 0))),
                    right: side(far(at::ROOM_BOUNDS_X, across, 2).saturating_sub(x)),
                    bottom: usize::from(far(at::ROOM_BOUNDS_Y, down, 2).saturating_sub(y)),
                    top: usize::from(y.saturating_sub(far(at::ROOM_BOUNDS_Y, down, 0))),
                }
            }
            20 | 0 | 1 => wanted,
            _ => Self::default(),
        };
        shown.left = shown.left.min(wanted.left);
        shown.right = shown.right.min(wanted.right);
        shown.bottom = shown.bottom.min(wanted.bottom);
        shown.top = shown.top.min(wanted.top);
        shown
    }
}

/// Effects whose per-line values come from the engine's line table, unless
/// noted otherwise.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineEffect {
    /// Both picture layers sway sideways.
    Ripple,
    /// Everything outside a window is hidden.
    Iris,
    /// [`Self::Iris`] on every channel, as fades between places use it.
    IrisEverywhere,
    /// The window of light over a praying hero.
    PrayerLight,
    /// The map lies flat, seen from far or near. Fixed values.
    MapFromAfar,
    MapUpClose,
    /// The map lies flat, with a changing tilt.
    MapTilting,
    /// The bands around the pictures of a told legend. Fixed values.
    StoryFrame,
    /// The backdrop dims towards the edges behind the credits. Fixed values.
    CreditsBackdrop,
}

/// Scale of each line of the flat map, seen from afar and up close.
pub const MAP_MODE_ZOOMS1: [u16; 240] = [
    375, 374, 373, 373, 372, 371, 371, 370, 369, 369, 368, 367, 367, 366, 365, 365, 364, 363, 363,
    361, 361, 360, 359, 359, 358, 357, 357, 356, 355, 355, 354, 354, 353, 352, 352, 351, 351, 350,
    349, 349, 348, 348, 347, 346, 346, 345, 345, 344, 343, 343, 342, 342, 341, 341, 340, 339, 339,
    338, 338, 337, 337, 336, 335, 335, 334, 334, 333, 333, 332, 332, 331, 331, 330, 330, 328, 327,
    327, 326, 326, 325, 325, 324, 324, 323, 323, 322, 322, 321, 321, 320, 320, 319, 319, 318, 318,
    317, 317, 316, 316, 315, 315, 314, 314, 313, 313, 312, 312, 311, 311, 310, 310, 309, 309, 309,
    308, 308, 307, 307, 306, 306, 305, 305, 304, 304, 303, 303, 303, 302, 302, 301, 301, 300, 300,
    299, 299, 299, 298, 298, 297, 297, 295, 295, 294, 294, 294, 293, 293, 292, 292, 292, 291, 291,
    290, 290, 289, 289, 289, 288, 288, 287, 287, 287, 286, 286, 285, 285, 285, 284, 284, 283, 283,
    283, 282, 282, 281, 281, 281, 280, 280, 279, 279, 279, 278, 278, 278, 277, 277, 276, 276, 276,
    275, 275, 275, 274, 274, 273, 273, 273, 272, 272, 272, 271, 271, 271, 270, 270, 269, 269, 269,
    268, 268, 268, 267, 267, 267, 266, 266, 266, 265, 265, 265, 264, 264, 264, 263, 263, 262, 262,
    262, 261, 261, 261, 260, 260, 260, 259, 259, 259, 258, 258,
];
pub const MAP_MODE_ZOOMS2: [u16; 240] = [
    136, 136, 135, 135, 135, 135, 135, 134, 134, 134, 133, 133, 133, 133, 132, 132, 132, 132, 132,
    131, 131, 131, 130, 130, 130, 130, 130, 129, 129, 129, 129, 129, 128, 128, 128, 127, 127, 127,
    127, 127, 126, 126, 126, 126, 126, 125, 125, 125, 124, 124, 124, 124, 124, 124, 123, 123, 123,
    123, 123, 122, 122, 122, 121, 121, 121, 121, 121, 121, 120, 120, 120, 120, 120, 120, 119, 119,
    119, 118, 118, 118, 118, 118, 118, 117, 117, 117, 117, 117, 117, 116, 116, 116, 116, 115, 115,
    115, 115, 115, 115, 114, 114, 114, 114, 114, 114, 113, 113, 113, 113, 112, 112, 112, 112, 112,
    112, 112, 111, 111, 111, 111, 111, 111, 110, 110, 110, 110, 110, 109, 109, 109, 109, 109, 109,
    108, 108, 108, 108, 108, 108, 108, 107, 107, 107, 107, 107, 106, 106, 106, 106, 106, 106, 106,
    105, 105, 105, 105, 105, 105, 105, 104, 104, 104, 104, 104, 103, 103, 103, 103, 103, 103, 103,
    103, 102, 102, 102, 102, 102, 102, 102, 101, 101, 101, 101, 101, 101, 100, 100, 100, 100, 100,
    100, 100, 100, 99, 99, 99, 99, 99, 99, 99, 99, 98, 98, 98, 98, 98, 97, 97, 97, 97, 97, 97, 97,
    97, 97, 96, 96, 96, 96, 96, 96, 96, 96, 96, 95, 95, 95, 95, 95, 95, 95, 94, 94, 94, 94, 94, 94,
    94, 94, 94,
];
