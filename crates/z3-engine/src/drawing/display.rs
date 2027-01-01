//! How the picture is put together.

use crate::fields::store::{Row, stored};

/// Layers, blending and what of the picture has to be drawn again.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Display {
    /// 0 to 15; 128 is off.
    pub brightness: u8,
    /// One bit for each layer, and one for the characters.
    pub visible_layers: u8,
    /// What is blended with the visible layers.
    pub blend_layers: u8,
    pub windowed_visible_layers: u8,
    pub windowed_blend_layers: u8,
    pub layer_mode: u8,
    pub mosaic: u8,
    pub mosaic_level: u8,
    pub scenery_window: u8,
    pub text_window: u8,
    pub sprite_window: u8,
    pub blend_control: u8,
    pub blend_mode: u8,
    pub raster_effects: u8,
    pub tint_red: u8,
    pub tint_green: u8,
    pub tint_blue: u8,
    pub colors_changed: u8,
    pub hud_changed: u8,
    /// Whether the picture stays as it is for now.
    pub hold_updates: u8,
    /// Which list of tiles to draw.
    pub pending_map_stripes: u8,
    pub pending_picture_job: u8,
    pub pending_tile_edits: u8,
    pub pending_map_target: u8,
    pub split_line: u8,
    pub split_line_flag: u8,
    pub picture_target: u16,
    pub map_source: u16,
    pub mosaic_falls: u8,
    /// What changes from line to line: how far the picture is to the side, or the two ends of an opening.
    pub lines: Row<u16, 240>,
    /// The opening when it was last shaped. Nothing reads it.
    pub lines_before: Row<u16, 224>,
}

stored! { Display, "display";
    BRIGHTNESS: brightness, u8;
    VISIBLE_LAYERS: visible_layers, u8;
    BLEND_LAYERS: blend_layers, u8;
    WINDOWED_VISIBLE_LAYERS: windowed_visible_layers, u8;
    WINDOWED_BLEND_LAYERS: windowed_blend_layers, u8;
    LAYER_MODE: layer_mode, u8;
    MOSAIC: mosaic, u8;
    MOSAIC_LEVEL: mosaic_level, u8;
    SCENERY_WINDOW: scenery_window, u8;
    TEXT_WINDOW: text_window, u8;
    SPRITE_WINDOW: sprite_window, u8;
    BLEND_CONTROL: blend_control, u8;
    BLEND_MODE: blend_mode, u8;
    RASTER_EFFECTS: raster_effects, u8;
    TINT_RED: tint_red, u8;
    TINT_GREEN: tint_green, u8;
    TINT_BLUE: tint_blue, u8;
    COLORS_CHANGED: colors_changed, u8;
    HUD_CHANGED: hud_changed, u8;
    HOLD_SCREEN_UPDATES: hold_updates, u8;
    PENDING_MAP_STRIPES: pending_map_stripes, u8;
    PENDING_PICTURE_JOB: pending_picture_job, u8;
    PENDING_TILE_EDITS: pending_tile_edits, u8;
    PENDING_MAP_TARGET: pending_map_target, u8;
    SPLIT_LINE: split_line, u8;
    SPLIT_LINE_FLAG: split_line_flag, u8;
    PENDING_PICTURE_TARGET: picture_target, u16;
    PENDING_MAP_SOURCE: map_source, u16;
    MOSAIC_INC_OR_DEC: mosaic_falls, u8;
    RASTER_LINES: lines, [u16; 240];
    RASTER_LINES_SPARE: lines_before, [u16; 224];
}

impl Display {
    /// Changes one line of the picture, unless it is above or below.
    pub fn set_line(&mut self, line: u16, value: u16) {
        if let Some(place) = self.lines.0.get_mut(usize::from(line)) {
            *place = value;
        }
    }
}
