//! What scenes of this quest have in the memory that they take turns to use.

use z3_engine::stored;

/// The weather vane that bursts, and where its twelve pieces fly.
#[derive(Clone, Debug, Default)]
pub struct Weathervane {
    pub y_velocities: [u8; 12],
    pub x_velocities: [u8; 12],
    pub z_velocities: [u8; 12],
    pub y_low: [u8; 12],
    pub y_high: [u8; 12],
    pub x_low: [u8; 12],
    pub x_high: [u8; 12],
    pub heights: [u8; 12],
    pub delays: [u8; 12],
    /// 255 once a piece is gone.
    pub frames: [u8; 12],
    pub slot: u8,
    /// Where the next piece goes in the list of pictures.
    pub next_picture: u8,
    pub time: u16,
    pub has_burst: u8,
}

stored! { Weathervane, "weathervane";
    EFFECT_SCRATCH_B: y_velocities, [u8; 12];
    EFFECT_SCRATCH_B + 0x0c: x_velocities, [u8; 12];
    EFFECT_SCRATCH_B + 0x18: z_velocities, [u8; 12];
    EFFECT_SCRATCH_B + 0x24: y_low, [u8; 12];
    EFFECT_SCRATCH_B + 0x30: y_high, [u8; 12];
    EFFECT_SCRATCH_B + 0x3c: x_low, [u8; 12];
    EFFECT_SCRATCH_B + 0x48: x_high, [u8; 12];
    EFFECT_SCRATCH_B + 0x54: heights, [u8; 12];
    EFFECT_SCRATCH_B + 0x60: delays, [u8; 12];
    EFFECT_SCRATCH_B + 0x6c: frames, [u8; 12];
    EFFECT_SCRATCH_B + 0x78: slot, u8;
    EFFECT_SCRATCH_B + 0x79: next_picture, u8;
    EFFECT_SCRATCH_B + 0xb6: time, u16;
    EFFECT_SCRATCH_B + 0xb8: has_burst, u8;
}

/// The crystals that break the seal of the tower, and their sparkles.
#[derive(Clone, Debug, Default)]
pub struct TowerSeal {
    pub angles: [u8; 6],
    pub radius: u8,
    pub x: u16,
    pub y: u16,
    pub time: u8,
    /// Where each crystal is, and then the one in the middle.
    pub y_low: [u8; 8],
    pub y_high: [u8; 8],
    pub x_low: [u8; 8],
    pub x_high: [u8; 8],
    /// 255 if there is no such sparkle.
    pub sparkle_frames: [u8; 24],
    pub sparkle_y_low: [u8; 24],
    pub sparkle_y_high: [u8; 24],
    pub sparkle_x_low: [u8; 24],
    pub sparkle_x_high: [u8; 24],
    pub sparkle_delays: [u8; 24],
}

stored! { TowerSeal, "tower seal";
    EFFECT_SCRATCH_B: angles, [u8; 6];
    EFFECT_SCRATCH_B + 0x08: radius, u8;
    EFFECT_SCRATCH_B + 0x0e: x, u16;
    EFFECT_SCRATCH_B + 0x10: y, u16;
    EFFECT_SCRATCH_B + 0x12: time, u8;
    EFFECT_SCRATCH_B + 0x17: y_low, [u8; 8];
    EFFECT_SCRATCH_B + 0x1f: y_high, [u8; 8];
    EFFECT_SCRATCH_B + 0x27: x_low, [u8; 8];
    EFFECT_SCRATCH_B + 0x2f: x_high, [u8; 8];
    EFFECT_SCRATCH_B + 0x37: sparkle_frames, [u8; 24];
    EFFECT_SCRATCH_B + 0x4f: sparkle_y_low, [u8; 24];
    EFFECT_SCRATCH_B + 0x67: sparkle_y_high, [u8; 24];
    EFFECT_SCRATCH_B + 0x7f: sparkle_x_low, [u8; 24];
    EFFECT_SCRATCH_B + 0x97: sparkle_x_high, [u8; 24];
    EFFECT_SCRATCH_B + 0xaf: sparkle_delays, [u8; 24];
}

/// The fire that opens the way in the woods.
#[derive(Clone, Debug, Default)]
pub struct WoodsFire {
    /// 128 and more once a flame is out.
    pub frames: [u8; 4],
    pub delays: [u8; 4],
    pub reached_end: u8,
    pub y: u16,
    pub x: u16,
    pub flames_y: [u16; 4],
    pub flames_x: [u16; 4],
}

stored! { WoodsFire, "woods fire";
    EFFECT_SCRATCH_A: frames, [u8; 4];
    EFFECT_SCRATCH_A + 0x08: delays, [u8; 4];
    EFFECT_SCRATCH_A + 0x10: reached_end, u8;
    EFFECT_SCRATCH_A + 0x18: y, u16;
    EFFECT_SCRATCH_A + 0x1a: x, u16;
    EFFECT_SCRATCH_A + 0x20: flames_y, [u16; 4];
    EFFECT_SCRATCH_A + 0x30: flames_x, [u16; 4];
}

/// Up to ten rupees thrown into a pond.
#[derive(Clone, Debug, Default)]
pub struct PondRupees {
    pub y_velocities: [u8; 10],
    pub x_velocities: [u8; 10],
    pub z_velocities: [u8; 10],
    pub y_low: [u8; 10],
    pub y_high: [u8; 10],
    pub x_low: [u8; 10],
    pub x_high: [u8; 10],
    pub heights: [u8; 10],
    pub times: [u8; 10],
    pub are_there: [u8; 10],
    pub items: [u8; 10],
    pub y_fractions: [u8; 10],
    pub x_fractions: [u8; 10],
    pub z_fractions: [u8; 10],
    pub steps: [u8; 10],
}

stored! { PondRupees, "pond rupees";
    EFFECT_SCRATCH_B: y_velocities, [u8; 10];
    EFFECT_SCRATCH_B + 0x0c: x_velocities, [u8; 10];
    EFFECT_SCRATCH_B + 0x18: z_velocities, [u8; 10];
    EFFECT_SCRATCH_B + 0x24: y_low, [u8; 10];
    EFFECT_SCRATCH_B + 0x30: y_high, [u8; 10];
    EFFECT_SCRATCH_B + 0x3c: x_low, [u8; 10];
    EFFECT_SCRATCH_B + 0x48: x_high, [u8; 10];
    EFFECT_SCRATCH_B + 0x54: heights, [u8; 10];
    EFFECT_SCRATCH_B + 0x60: times, [u8; 10];
    EFFECT_SCRATCH_B + 0x6c: are_there, [u8; 10];
    EFFECT_SCRATCH_B + 0x7a: items, [u8; 10];
    EFFECT_SCRATCH_B + 0x86: y_fractions, [u8; 10];
    EFFECT_SCRATCH_B + 0x92: x_fractions, [u8; 10];
    EFFECT_SCRATCH_B + 0x9e: z_fractions, [u8; 10];
    EFFECT_SCRATCH_B + 0xaa: steps, [u8; 10];
}

impl PondRupees {
    /// All that is kept of one rupee.
    #[must_use]
    pub fn rupee(&self, index: usize) -> [u8; 14] {
        self.clone().rupee_mut(index).map(|part| *part)
    }

    pub fn rupee_mut(&mut self, index: usize) -> [&mut u8; 14] {
        [
            &mut self.y_low[index],
            &mut self.y_high[index],
            &mut self.x_low[index],
            &mut self.x_high[index],
            &mut self.heights[index],
            &mut self.y_velocities[index],
            &mut self.x_velocities[index],
            &mut self.z_velocities[index],
            &mut self.y_fractions[index],
            &mut self.x_fractions[index],
            &mut self.z_fractions[index],
            &mut self.items[index],
            &mut self.steps[index],
            &mut self.times[index],
        ]
    }
}
