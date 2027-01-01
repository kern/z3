//! Whoever goes with the hero.

use crate::fields as at;
use crate::fields::store::{Row, stored};
use crate::game::Game;

/// Who it is, and where on the trail of the hero.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Companion {
    /// 0 is nobody.
    pub kind: u8,
    /// The last of the twenty steps on the trail.
    pub newest_step: u8,
    /// The step that the companion is at.
    pub step: u8,
    /// Whether the hookshot pulls the hero away from them.
    pub is_pulled: u8,
    /// The step where they meet again.
    pub pulled_to: u8,
    pub waits: u8,
    pub rejoins_in: u8,
    /// 128 if they wait somewhere.
    pub was_left: u8,
    pub left_x: u16,
    pub left_y: u16,
    pub left_indoors: u8,
    pub left_on_floor: u8,
    /// When the big bomb goes off.
    pub bomb_seconds: u8,
    pub bomb_frames: u8,
    pub speaks_in: u16,
    pub mark: u8,
    pub trail_mark: u8,
    pub picture: u8,
    /// One bit for each remark that was made.
    pub said: u8,
    /// The lists of the trail, in a row: see [`Game::trail_place`].
    trail: Row<u8, TRAIL_BYTES>,
}

const TRAIL_BYTES: usize = STEPS * 6;
/// How many of the hero's steps are kept.
pub const STEPS: usize = 20;
const Y_LOW: usize = 0;
const Y_HIGH: usize = STEPS;
const X_LOW: usize = STEPS * 2;
const X_HIGH: usize = STEPS * 3;
const HEIGHTS: usize = STEPS * 4;
const LOOKS: usize = STEPS * 5;

/// The trail of the hero. The original also looks at steps that do not exist,
/// and then finds the next list or whatever comes after the lists.
impl Game<'_> {
    fn trail(&self, at: usize) -> u8 {
        match self.companion().trail.get(at) {
            Some(&byte) => byte,
            None => self.get_u8(at::FOLLOWER_Y_LO.unbounded() + at),
        }
    }

    fn set_trail(&mut self, at: usize, byte: u8) {
        match self.companion_mut().trail.get_mut(at) {
            Some(place) => *place = byte,
            None => self.set_u8(at::FOLLOWER_Y_LO.unbounded() + at, byte),
        }
    }

    /// Where the hero was at a step: across and down.
    #[must_use]
    pub fn trail_place(&self, step: usize) -> (u16, u16) {
        let number = |low, high| u16::from_le_bytes([self.trail(low), self.trail(high)]);
        (
            number(X_LOW + step, X_HIGH + step),
            number(Y_LOW + step, Y_HIGH + step),
        )
    }

    pub fn set_trail_place(&mut self, step: usize, x: u16, y: u16) {
        let ([x_low, x_high], [y_low, y_high]) = (x.to_le_bytes(), y.to_le_bytes());
        self.set_trail(Y_LOW + step, y_low);
        self.set_trail(Y_HIGH + step, y_high);
        self.set_trail(X_LOW + step, x_low);
        self.set_trail(X_HIGH + step, x_high);
    }

    /// How high above the ground the hero was.
    #[must_use]
    pub fn trail_height(&self, step: usize) -> u8 {
        self.trail(HEIGHTS + step)
    }

    pub fn set_trail_height(&mut self, step: usize, height: u8) {
        self.set_trail(HEIGHTS + step, height);
    }

    /// Which way the hero looked, on which layer and in what.
    #[must_use]
    pub fn trail_look(&self, step: usize) -> u8 {
        self.trail(LOOKS + step)
    }

    pub fn set_trail_look(&mut self, step: usize, look: u8) {
        self.set_trail(LOOKS + step, look);
    }

    /// Moves the whole trail into the row of rooms that the hero is in.
    pub(crate) fn move_trail_to_hero_row(&mut self) {
        let [_, high] = self.hero().y.to_le_bytes();
        self.companion_mut().trail[Y_HIGH..X_LOW].fill(high);
    }
}

stored! { Companion, "companion";
    FOLLOWER_INDICATOR: kind, u8;
    FOLLOWER_VAR1: newest_step, u8;
    FOLLOWER_VAR2: step, u8;
    FOLLOWER_VAR3: is_pulled, u8;
    FOLLOWER_VAR7: pulled_to, u8;
    FOLLOWER_VAR5: waits, u8;
    TIMER_FOLLOWER_REACQUIRE: rejoins_in, u8;
    FOLLOWER_DROPPED: was_left, u8;
    SAVED_FOLLOWER_X: left_x, u16;
    SAVED_FOLLOWER_Y: left_y, u16;
    SAVED_FOLLOWER_INDOORS: left_indoors, u8;
    SAVED_FOLLOWER_FLOOR: left_on_floor, u8;
    SUPER_BOMB_INDICATOR_UNK2: bomb_seconds, u8;
    SUPER_BOMB_INDICATOR_UNK1: bomb_frames, u8;
    FOLLOWER_MESSAGE_TIMER: speaks_in, u16;
    FOLLOWER_MARK: mark, u8;
    FOLLOWER_VAR4: trail_mark, u8;
    DRAW_STATE: picture, u8;
    FOLLOWER_EVENT_FLAGS: said, u8;
    FOLLOWER_Y_LO: trail, [u8; TRAIL_BYTES];
}
