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
    /// The original gives only the first six a place to start from.
    pub angles: [u8; 7],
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
    EFFECT_SCRATCH_B: angles, [u8; 7];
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

/// The story that is told before the title, which lies where the hero's state
/// is during play.
#[derive(Clone, Debug, Default)]
pub struct Opening {
    pub scroll_y: u16,
    pub step: u8,
    pub scene: u8,
    /// How long the scene goes on.
    pub time: u8,
    /// Twice the number of the next picture of the legend.
    pub next_picture: u8,
    pub picture_is_due: u8,
    /// Where the next figure is drawn.
    pub x: u8,
    pub y: u8,
    pub x_high: u8,
    /// How many pictures are drawn.
    pub drawn: u8,
    pub prisoner_y: u8,
    pub throne_time: u8,
    unused: u16,
    /// How far the prisoner's guards are, or how high the maiden lies.
    pub moved: u16,
    pub walk_time: u8,
    pub walk_frame: u8,
    pub guard_x: u8,
    pub clock: u8,
    pub warp_time: u8,
    /// Whether the throne room is lit, or the maiden gone.
    pub is_done: u8,
    pub has_ended: u8,
    pub is_lit: u8,
    pub part: u8,
    pub is_raised: u8,
    pub pause: u8,
    pub spell_time: u8,
}

stored! { Opening, "opening";
    PLAYER_SCRATCH: scroll_y, u16;
    PLAYER_SCRATCH + 0x02: step, u8;
    PLAYER_SCRATCH + 0x03: scene, u8;
    PLAYER_SCRATCH + 0x05: time, u8;
    PLAYER_SCRATCH + 0x06: next_picture, u8;
    PLAYER_SCRATCH + 0x07: picture_is_due, u8;
    PLAYER_SCRATCH + 0x08: x, u8;
    PLAYER_SCRATCH + 0x09: y, u8;
    PLAYER_SCRATCH + 0x0a: drawn, u8;
    PLAYER_SCRATCH + 0x0b: prisoner_y, u8;
    PLAYER_SCRATCH + 0x0c: throne_time, u8;
    PLAYER_SCRATCH + 0x0d: unused, u16;
    PLAYER_SCRATCH + 0x10: moved, u16;
    PLAYER_SCRATCH + 0x12: walk_time, u8;
    PLAYER_SCRATCH + 0x13: walk_frame, u8;
    PLAYER_SCRATCH + 0x14: guard_x, u8;
    PLAYER_SCRATCH + 0x20: x_high, u8;
    PLAYER_SCRATCH + 0x30: clock, u8;
    PLAYER_SCRATCH + 0x31: warp_time, u8;
    PLAYER_SCRATCH + 0x32: is_done, u8;
    PLAYER_SCRATCH + 0x3d: has_ended, u8;
    PLAYER_SCRATCH + 0x3f: is_lit, u8;
    PLAYER_SCRATCH + 0x40: part, u8;
    PLAYER_SCRATCH + 0x41: is_raised, u8;
    PLAYER_SCRATCH + 0x42: pause, u8;
    PLAYER_SCRATCH + 0x43: spell_time, u8;
}

impl Opening {
    /// Two bytes that the original sets and never looks at.
    pub(crate) fn unused_mut(&mut self) -> &mut u16 {
        &mut self.unused
    }
}

/// How long the legend goes on.
#[derive(Clone, Debug, Default)]
pub struct Legend {
    pub time: u16,
}

stored! { Legend, "legend"; MAP_SCRATCH: time, u16; }

/// The title, and the figures that fly over it.
#[derive(Clone, Debug, Default)]
pub struct Title {
    pub step: u8,
    pub step_time: u8,
    /// Whether the turn ends here.
    pub ends_turn: u8,
    /// Where the next picture goes in the list.
    pub next_picture: u16,
    pub frame: u8,
    /// How long the pieces stay apart.
    pub wait: u16,
    /// 0 if there is no such figure, 1 if it is new.
    pub stages: [u8; 8],
    pub kinds: [u8; 8],
    pub states: [u8; 8],
    pub x: Course,
    pub y: Course,
}

/// The way that each figure takes along one axis.
#[derive(Clone, Debug, Default)]
pub struct Course {
    pub fraction: [u8; 8],
    pub low: [u8; 8],
    pub high: [u8; 8],
    pub speed: [u8; 8],
}

stored! { Title, "title";
    TITLE_SCRATCH: step, u8;
    TITLE_SCRATCH + 0x01: step_time, u8;
    TITLE_SCRATCH + 0x02: ends_turn, u8;
    TITLE_SCRATCH + 0x08: next_picture, u16;
    TITLE_SCRATCH + 0x0a: frame, u8;
    TITLE_SCRATCH + 0x0c: wait, u16;
    TITLE_SCRATCH + 0x10: stages, [u8; 8];
    TITLE_SCRATCH + 0x18: kinds, [u8; 8];
    TITLE_SCRATCH + 0x20: states, [u8; 8];
    TITLE_SCRATCH + 0x28: x.fraction, [u8; 8];
    TITLE_SCRATCH + 0x30: x.low, [u8; 8];
    TITLE_SCRATCH + 0x38: x.high, [u8; 8];
    TITLE_SCRATCH + 0x40: y.fraction, [u8; 8];
    TITLE_SCRATCH + 0x48: y.low, [u8; 8];
    TITLE_SCRATCH + 0x50: y.high, [u8; 8];
    TITLE_SCRATCH + 0x58: x.speed, [u8; 8];
    TITLE_SCRATCH + 0x60: y.speed, [u8; 8];
}

impl Course {
    #[must_use]
    pub fn place(&self, figure: usize) -> u16 {
        u16::from_le_bytes([self.low[figure], self.high[figure]])
    }

    pub fn set_place(&mut self, figure: usize, place: u16) {
        [self.low[figure], self.high[figure]] = place.to_le_bytes();
    }

    pub fn speed_up(&mut self, figure: usize, by: u8) {
        self.speed[figure] = self.speed[figure].wrapping_add(by);
    }

    /// Goes on by a turn. Speeds are in sixteenths.
    pub fn go_on(&mut self, figure: usize) {
        let [low, high] = self.place(figure).to_le_bytes();
        let place = u32::from_le_bytes([self.fraction[figure], low, high, 0]);
        let step = i32::from(self.speed[figure] as i8) << 4;
        let [fraction, low, high, _] = place.wrapping_add_signed(step).to_le_bytes();
        self.fraction[figure] = fraction;
        self.low[figure] = low;
        self.high[figure] = high;
    }
}

/// The sword that falls into the title.
#[derive(Clone, Debug, Default)]
pub struct TitleSword {
    /// Twice the number of the step.
    pub step: u8,
    pub place: u8,
    pub sparkle: u16,
}

stored! { TitleSword, "title sword";
    SCENE_SCRATCH + 0x15: step, u8;
    SCENE_SCRATCH + 0x16: place, u8;
    SCENE_SCRATCH + 0x19: sparkle, u16;
}

/// The list of palaces and how often the hero died there, at the very end.
#[derive(Clone, Debug, Default)]
pub struct DeathList {
    pub palace: u16,
    pub deaths: u16,
}

stored! { DeathList, "death list";
    SCENE_SCRATCH + 0x15: palace, u16;
    SCENE_SCRATCH + 0x17: deaths, u16;
}

/// The choice of a saved game.
#[derive(Clone, Debug, Default)]
pub struct GameChoice {
    /// Not 0 where there is a saved game.
    pub is_used: [u16; 3],
    pub previous: u8,
}

stored! { GameChoice, "game choice";
    SCENE_SCRATCH + 0x08: is_used, [u16; 3];
    CONTROLLER_SCRATCH + 0x9d: previous, u8;
}

/// The board of letters for the hero's name.
#[derive(Clone, Debug, Default)]
pub struct NameBoard {
    /// Where the name goes in the saved games.
    pub save_place: u16,
    pub scroll_x: u16,
    pub column: u8,
    pub row: u8,
    pub cursor_y: u8,
    /// Which letter of the name is next.
    pub letter: u8,
    /// Not 0 while the cursor glides.
    pub x_motion: u8,
    pub y_motion: u8,
    pub x_direction: u8,
}

stored! { NameBoard, "name board";
    MAP_SCRATCH: save_place, u16;
    NAME_SCRATCH: scroll_x, u16;
    CONTROLLER_SCRATCH + 0x10: column, u8;
    CONTROLLER_SCRATCH + 0x11: cursor_y, u8;
    CONTROLLER_SCRATCH + 0x12: letter, u8;
    CONTROLLER_SCRATCH + 0x13: x_motion, u8;
    CONTROLLER_SCRATCH + 0x14: y_motion, u8;
    CONTROLLER_SCRATCH + 0x15: row, u8;
    CONTROLLER_SCRATCH + 0x16: x_direction, u8;
}

/// How far the priest's tale of the princess is.
#[derive(Clone, Debug, Default)]
pub struct Rescue {
    pub stage: u8,
}

stored! { Rescue, "rescue"; TRAIL_SCRATCH + 0x3a5: stage, u8; }
