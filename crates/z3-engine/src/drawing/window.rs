//! The part of the picture that is shown, or that is under water.

use crate::fields::store::stored;

/// A circle of light around the hero, or a pool that fills.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Window {
    /// The middle.
    pub x: u16,
    pub top: u16,
    pub bottom: u16,
    /// The row of the circle that is worked out.
    pub row: u16,
    pub radius: u16,
    pub phase: u16,
    pub flood_rows: u16,
    pub pool_x: u16,
    pub pool_y: u16,
    pub pool_half_height: u16,
    pub pool_half_width: u16,
    pub pool_full_height: u16,
    /// How far water has come down.
    pub stream_length: u16,
}

stored! { Window, "window";
    SPOTLIGHT_VAR3: x, u16;
    SPOTLIGHT_Y_LOWER: top, u16;
    SPOTLIGHT_Y_UPPER: bottom, u16;
    SPOTLIGHT_VAR4: row, u16;
    SPOTLIGHT_VAR1: radius, u16;
    SPOTLIGHT_VAR2: phase, u16;
    WATER_WINDOW_COUNTDOWN: flood_rows, u16;
    WATER_RASTER_VAR0: pool_x, u16;
    WATER_RASTER_VAR1: pool_y, u16;
    WATER_RASTER_VAR2: pool_half_height, u16;
    WATER_RASTER_VAR3: pool_half_width, u16;
    WATER_RASTER_VAR4: pool_full_height, u16;
    WATER_RASTER_VAR5: stream_length, u16;
}
