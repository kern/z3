//! Whoever goes with the hero.

use crate::fields::store::stored;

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
}
