//! Someone who goes with the hero: in their steps, some way behind.
//!
//! The hero's last 20 steps are kept. A quest sets the number of who follows,
//! calls [`notes_step`] and then [`follows`] each turn, and shows them at the
//! [`step`]. One who [`waits`] is left behind until the hero comes back.

use z3_engine::ancilla::Ancilla;
use z3_engine::bodies::Facing;
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::position::SplitCoordinate;
use z3_engine::scenes::QuestScenes;

use crate::stage::Host;

const FLAGS: [u8; 4] = [0x20, 0x10, 0x30, 0x20];
const HISTORY_X: SplitCoordinate = SplitCoordinate::new(at::FOLLOWER_X_LO, at::FOLLOWER_X_HI);
const HISTORY_Y: SplitCoordinate = SplitCoordinate::new(at::FOLLOWER_Y_LO, at::FOLLOWER_Y_HI);
const ANCILLA_X: SplitCoordinate = SplitCoordinate::new(at::ANCILLA_X_LO, at::ANCILLA_X_HI);
const ANCILLA_Y: SplitCoordinate = SplitCoordinate::new(at::ANCILLA_Y_LO, at::ANCILLA_Y_HI);
const SPRITE_X: SplitCoordinate = SplitCoordinate::new(at::SPRITE_X_LO, at::SPRITE_X_HI);
const SPRITE_Y: SplitCoordinate = SplitCoordinate::new(at::SPRITE_Y_LO, at::SPRITE_Y_HI);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ProjectSpeed {
    pub x: u8,
    pub y: u8,
}
/// What following asks the game for.
pub trait CompanionHooks {
    fn enhanced_features0(&self) -> u32;
    fn project_speed_towards_player(
        &mut self,
        game: &mut Game<'_>,
        ancilla: usize,
        speed: u8,
    ) -> ProjectSpeed;
    fn ancilla_move_y(&mut self, game: &mut Game<'_>, ancilla: usize);
    fn ancilla_move_x(&mut self, game: &mut Game<'_>, ancilla: usize);
}

impl<S: QuestScenes> CompanionHooks for Host<'_, S> {
    fn enhanced_features0(&self) -> u32 {
        self.enhanced_features0
    }

    fn project_speed_towards_player(
        &mut self,
        game: &mut Game<'_>,
        ancilla: usize,
        speed: u8,
    ) -> ProjectSpeed {
        let value = Ancilla {
            game,
            runtime: self,
        }
        .project_speed_towards_player(ancilla, speed);
        ProjectSpeed {
            x: value.x,
            y: value.y,
        }
    }

    fn ancilla_move_y(&mut self, game: &mut Game<'_>, ancilla: usize) {
        Ancilla {
            game,
            runtime: self,
        }
        .move_y(ancilla);
    }

    fn ancilla_move_x(&mut self, game: &mut Game<'_>, ancilla: usize) {
        Ancilla {
            game,
            runtime: self,
        }
        .move_x(ancilla);
    }
}

/// Whether the hero is free to be followed now.
#[must_use]
pub fn walks_along(r: &Game<'_>) -> bool {
    r.get_u8(at::FLAG_IS_LINK_IMMOBILIZED) == 0
        && r.get_u8(at::SUBMODULE_INDEX) != 10
        && !(r.get_u8(at::MAIN_MODULE_INDEX) == 9 && r.get_u8(at::SUBMODULE_INDEX) == 0x23)
        && !(r.get_u8(at::MAIN_MODULE_INDEX) == 14
            && matches!(r.get_u8(at::SUBMODULE_INDEX), 1 | 2))
}

/// Whether the hero does nothing that keeps them from listening.
#[must_use]
pub fn can_listen(r: &Game<'_>) -> bool {
    matches!(r.get_u8(at::LINK_PLAYER_HANDLER_STATE), 0 | 4 | 17)
        && (r.get_u8(at::BUTTON_MASK_B_Y) & 0x80
            | r.get_u8(at::SWORD_RAISED_POSE)
            | r.get_u8(at::LINK_ITEM_IN_HAND)
            | r.get_u8(at::LINK_POSITION_MODE)
            | r.get_u8(at::FLAG_IS_ANCILLA_TO_PICK_UP)
            | r.get_u8(at::FLAG_IS_SPRITE_TO_PICK_UP)
            | r.get_u8(at::LINK_STATE_BITS)
            | r.get_u8(at::LINK_GRABBING_WALL))
            == 0
}

/// Puts the companion beside the hero after a change of place.
pub fn begins<H: CompanionHooks>(r: &mut Game<'_>, hooks: &H) {
    let y = r.get_u16(at::LINK_Y_COORD);
    let x = r.get_u16(at::LINK_X_COORD);
    HISTORY_Y.set_pixels(r, 0, y);
    HISTORY_X.set_pixels(r, 0, x);
    r.set_u8(
        at::FOLLOWER_LAYERBITS,
        FLAGS[usize::from(r.get_u8(at::LINK_IS_ON_LOWER_LEVEL))] >> 2
            | r.get_u8(at::LINK_DIRECTION_FACING) >> 1,
    );
    r.set_u8(at::TIMER_FOLLOWER_REACQUIRE, 64);
    for a in [
        at::FOLLOWER_VAR2,
        at::FOLLOWER_VAR1,
        at::FOLLOWER_VAR3,
        at::FOLLOWER_VAR4,
        at::LINK_SPEED_SETTING,
    ] {
        r.set_u8(a, 0)
    }
    if hooks.enhanced_features0() & 4 != 0 {
        r.set_u8(at::LINK_PLAYER_HANDLER_STATE, 0);
        r.set_u8(at::LINK_IS_RUNNING, 0);
    }
}

/// Lays a trail from where the companion is to the hero.
pub fn comes_closer<H: CompanionHooks>(r: &mut Game<'_>, hooks: &mut H) {
    loop {
        let j = usize::from(r.get_u8(at::FOLLOWER_VAR1));
        for (dst, src) in [
            (at::ANCILLA_Y_LO, at::FOLLOWER_Y_LO),
            (at::ANCILLA_Y_HI, at::FOLLOWER_Y_HI),
            (at::ANCILLA_X_LO, at::FOLLOWER_X_LO),
            (at::ANCILLA_X_HI, at::FOLLOWER_X_HI),
        ] {
            r.set_u8(dst + 9, r.get_u8(src + j));
        }
        let speed = hooks.project_speed_towards_player(r, 9, 24);
        r.set_u8(at::ANCILLA_X_VEL + 9, speed.x);
        r.set_u8(at::ANCILLA_Y_VEL + 9, speed.y);
        hooks.ancilla_move_y(r, 9);
        hooks.ancilla_move_x(r, 9);
        let x = ANCILLA_X.pixels(r, 9);
        let y = ANCILLA_Y.pixels(r, 9);
        if ad(x, r.get_u16(at::LINK_X_COORD)) < 2 && ad(y, r.get_u16(at::LINK_Y_COORD)) < 2 {
            return;
        }
        let k = r.get_u8(at::FOLLOWER_VAR1).wrapping_add(1);
        r.set_u8(at::FOLLOWER_VAR1, k);
        if k == 18 {
            return;
        }
        let k = usize::from(k);
        HISTORY_Y.set_pixels(r, k, y);
        HISTORY_X.set_pixels(r, k, x);
        r.set_u8(
            at::FOLLOWER_LAYERBITS + k,
            FLAGS[usize::from(r.get_u8(at::LINK_IS_ON_LOWER_LEVEL))] >> 2 | 1,
        );
    }
}

/// A character goes with the hero from now on. The quest puts it away and says
/// who follows.
pub fn joins<H: CompanionHooks>(r: &mut Game<'_>, hooks: &mut H, k: usize) {
    r.set_u8(at::FOLLOWER_VAR5, 0);
    let y = SPRITE_Y.pixels(r, k).wrapping_sub(6);
    let x = SPRITE_X.pixels(r, k).wrapping_add(1);
    HISTORY_Y.set_pixels(r, 0, y);
    HISTORY_X.set_pixels(r, 0, x);
    r.set_u8(
        at::FOLLOWER_LAYERBITS,
        FLAGS[usize::from(r.get_u8(at::LINK_IS_ON_LOWER_LEVEL))] >> 2 | 1,
    );
    r.set_u8(at::TIMER_FOLLOWER_REACQUIRE, 64);
    for a in [
        at::FOLLOWER_VAR1,
        at::FOLLOWER_VAR2,
        at::FOLLOWER_VAR3,
        at::FOLLOWER_VAR4,
        at::LINK_SPEED_SETTING,
        at::FOLLOWER_VAR5,
        at::FOLLOWER_DROPPED,
    ] {
        r.set_u8(a, 0);
    }
    comes_closer(r, hooks);
}

/// Whether a companion who waits is still apart from the hero.
#[must_use]
pub fn is_apart(r: &mut Game<'_>) -> bool {
    let t = r.get_u8(at::TIMER_FOLLOWER_REACQUIRE).wrapping_sub(1);
    r.set_u8(at::TIMER_FOLLOWER_REACQUIRE, t);
    if (t as i8) >= 0 {
        return true;
    }
    r.set_u8(at::TIMER_FOLLOWER_REACQUIRE, 0);
    let y = r.get_u16(at::SAVED_FOLLOWER_Y);
    let x = r.get_u16(at::SAVED_FOLLOWER_X);
    y.wrapping_sub(1) >= r.get_u16(at::LINK_Y_COORD)
        || y.wrapping_add(19) < r.get_u16(at::LINK_Y_COORD)
        || x.wrapping_sub(1) >= r.get_u16(at::LINK_X_COORD)
        || x.wrapping_add(19) < r.get_u16(at::LINK_X_COORD)
}

/// Leaves the companion where they are.
pub fn waits(r: &mut Game<'_>) {
    let k = usize::from(r.get_u8(at::FOLLOWER_VAR2));
    r.set_u16(at::SAVED_FOLLOWER_Y, HISTORY_Y.pixels(r, k));
    r.set_u16(at::SAVED_FOLLOWER_X, HISTORY_X.pixels(r, k));
    r.set_u8(
        at::SAVED_FOLLOWER_FLOOR,
        r.get_u8(at::LINK_IS_ON_LOWER_LEVEL),
    );
    r.set_u8(at::SAVED_FOLLOWER_INDOORS, r.get_u8(at::PLAYER_IS_INDOORS));
    r.set_u8(at::FOLLOWER_DROPPED, 128)
}

/// Notes the step that the hero takes, for the companion to take it later.
pub fn notes_step(r: &mut Game<'_>) {
    if walks_along(r) && (r.get_u8(at::LINK_X_VEL) | r.get_u8(at::LINK_Y_VEL)) != 0 {
        let mut k = r.get_u8(at::FOLLOWER_VAR1).wrapping_add(1);
        if k == 20 {
            k = 0
        }
        r.set_u8(at::FOLLOWER_VAR1, k);
        let mut z = r.get_u8(at::LINK_Z_COORD);
        if z >= 0xf0 {
            z = 0
        }
        let i = usize::from(k);
        r.set_u8(at::FOLLOWER_Z + i, z);
        HISTORY_Y.set_pixels(r, i, r.get_u16(at::LINK_Y_COORD).wrapping_sub(u16::from(z)));
        HISTORY_X.set_pixels(r, i, r.get_u16(at::LINK_X_COORD));
        let mut l = r.get_u8(at::LINK_DIRECTION_FACING) >> 1
            | FLAGS[usize::from(r.get_u8(at::LINK_IS_ON_LOWER_LEVEL))] >> 2;
        if r.get_u8(at::LINK_PLAYER_HANDLER_STATE) == 4 {
            l |= 0x20
        } else {
            if r.get_u8(at::LINK_PLAYER_HANDLER_STATE) == 19
                && r.get_u8(at::RELATED_TO_HOOKSHOT) != 0
            {
                l |= 0x10
            }
            let q = r.get_u8(at::DRAW_WATER_RIPPLES_OR_GRASS);
            if q != 0 {
                l |= if q == 1 { 0x80 } else { 0x40 }
            }
        }
        r.set_u8(at::FOLLOWER_LAYERBITS + i, l)
    }
}

/// Takes the next of the hero's steps, some way behind them.
pub fn follows(r: &mut Game<'_>) {
    // A hero on a hookshot alone does not make the companion go on: that
    // only happens once they are far enough behind.
    let mut check_lag = false;
    let mut advance = false;
    if r.get_u8(at::FOLLOWER_VAR3) == 0 {
        if r.get_u8(at::LINK_PLAYER_HANDLER_STATE) == 19 && r.get_u8(at::RELATED_TO_HOOKSHOT) != 0 {
            r.set_u8(at::FOLLOWER_VAR3, 1);
            check_lag = true;
        }
    } else if r.get_u8(at::LINK_PLAYER_HANDLER_STATE) == 19 {
        check_lag = true;
    } else if r.get_u8(at::FOLLOWER_VAR7) != r.get_u8(at::FOLLOWER_VAR2) {
        advance = true;
    } else {
        r.set_u8(at::FOLLOWER_VAR3, 0);
    }
    let k = usize::from(r.get_u8(at::FOLLOWER_VAR2));
    if !check_lag && !advance && r.get_i8(at::FOLLOWER_Z + k) > 0 {
        if r.get_u8(at::FOLLOWER_VAR1) != r.get_u8(at::FOLLOWER_VAR2) {
            advance = true;
        } else {
            r.set_u8(at::FOLLOWER_Z + k, 0);
            HISTORY_Y.set_pixels(r, k, r.get_u16(at::LINK_Y_COORD));
            HISTORY_X.set_pixels(r, k, r.get_u16(at::LINK_X_COORD));
        }
    }
    if advance
        || ((check_lag || (r.get_u8(at::LINK_X_VEL) | r.get_u8(at::LINK_Y_VEL)) != 0)
            && history_minus(r.get_u8(at::FOLLOWER_VAR1), 15) == r.get_u8(at::FOLLOWER_VAR2))
    {
        r.set_u8(at::FOLLOWER_VAR2, next_history(r.get_u8(at::FOLLOWER_VAR2)));
    }
}

/// The same for someone slow, who comes closer when the hero stands still.
pub fn follows_slowly(r: &mut Game<'_>) {
    if r.get_u8(at::LINK_X_VEL) | r.get_u8(at::LINK_Y_VEL) != 0 {
        if history_minus(r.get_u8(at::FOLLOWER_VAR1), 20) == r.get_u8(at::FOLLOWER_VAR2) {
            r.set_u8(at::FOLLOWER_VAR2, next_history(r.get_u8(at::FOLLOWER_VAR2)));
        }
    } else if r.get_u8(at::FRAME_COUNTER) & 3 == 0
        && r.get_u8(at::FOLLOWER_VAR1) != r.get_u8(at::FOLLOWER_VAR2)
        && history_minus(r.get_u8(at::FOLLOWER_VAR1), 9) != r.get_u8(at::FOLLOWER_VAR2)
    {
        r.set_u8(at::FOLLOWER_VAR2, next_history(r.get_u8(at::FOLLOWER_VAR2)));
    }
}

/// Where the companion is, and how they walk there: the lowest two bits are the
/// way they look, 32 is for one who swims, 64 and 128 for grass and shallows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Step {
    pub x: u16,
    pub y: u16,
    pub look: u8,
    pub depth: u8,
}

impl Step {
    /// The way they look. The hero's ways are kept in another order than
    /// those of characters: up, down, left, right.
    #[must_use]
    pub const fn facing(&self) -> Facing {
        match self.look & 3 {
            0 => Facing::Up,
            1 => Facing::Down,
            2 => Facing::Left,
            _ => Facing::Right,
        }
    }
}

/// The last of the hero's steps that was noted.
#[must_use]
pub fn last_step(r: &Game<'_>) -> (u16, u16) {
    let k = usize::from(r.get_u8(at::FOLLOWER_VAR1));
    (HISTORY_X.pixels(r, k), HISTORY_Y.pixels(r, k))
}

/// The step that the companion takes now.
#[must_use]
pub fn step(r: &Game<'_>) -> Step {
    let raw_k = r.get_u8(at::FOLLOWER_VAR2);
    // Like the original, a negative step counts for the depth but not for
    // the place.
    let priority_k = usize::from(raw_k);
    let k = if (raw_k as i8) < 0 { 0 } else { priority_k };
    let priority =
        if r.get_u8(at::FOLLOWER_Z + priority_k) != 0 && r.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            0x20
        } else if r.get_u8(at::SUBMODULE_INDEX) == 14 {
            FLAGS[usize::from(r.get_u8(at::LINK_IS_ON_LOWER_LEVEL))]
        } else {
            (r.get_u8(at::FOLLOWER_LAYERBITS + priority_k) & 0xc) << 2
        };
    let x = HISTORY_X.pixels(r, k);
    let y = HISTORY_Y.pixels(r, k);
    Step {
        x,
        y,
        look: r.get_u8(at::FOLLOWER_LAYERBITS + k),
        depth: priority,
    }
}

fn abs(v: u16) -> u16 {
    if (v as i16) < 0 { v.wrapping_neg() } else { v }
}

fn ad(a: u16, b: u16) -> u16 {
    abs(a.wrapping_sub(b))
}

fn next_history(v: u8) -> u8 {
    if v.wrapping_add(1) == 20 {
        0
    } else {
        v.wrapping_add(1)
    }
}

fn history_minus(v: u8, amount: u8) -> u8 {
    let t = v.wrapping_sub(amount);
    if (t as i8) < 0 { t.wrapping_add(20) } else { t }
}
