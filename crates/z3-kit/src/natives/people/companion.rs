//! Someone who goes with the hero: in their steps, some way behind.
//!
//! The hero's last 20 steps are kept. A quest sets the number of who follows,
//! calls [`notes_step`] and then [`follows`] each turn, and shows them at the
//! [`step`]. One who [`waits`] is left behind until the hero comes back.

use z3_engine::characters::bodies::Facing;
use z3_engine::effects::ancilla::Ancilla;
use z3_engine::features::FEATURE_TURN_WHILE_DASHING;
use z3_engine::game::Game;
use z3_engine::scenes::QuestScenes;

use crate::stage::Host;

/// How far to the front they are on each floor, as the engine draws them. Two
/// bits lower it stands in the look of a step.
const DEPTH: [u8; 4] = [0x20, 0x10, 0x30, 0x20];
const DEPTH_IN_LOOK: u32 = 2;
/// So many of the hero's steps are kept.
const STEPS: u8 = 20;
/// Turns until someone who was left comes along again.
const REJOINS_IN: u8 = 64;
/// The effect that the engine lends for finding the way.
const GUIDE: usize = 9;
/// The engine's numbers of a hero who swims, and who throws the hookshot.
const SWIMS: u8 = 4;
const THROWS_HOOKSHOT: u8 = 19;
/// Where the look of a step keeps that someone swims, is pulled, or wades in
/// shallows or grass.
const IN_WATER: u8 = 0x20;
const ON_HOOKSHOT: u8 = 0x10;
const IN_SHALLOWS: u8 = 0x80;
const IN_GRASS: u8 = 0x40;

/// How someone looks who is on a floor.
const fn depth_in_look(floor: u8) -> u8 {
    DEPTH[floor as usize] >> DEPTH_IN_LOOK
}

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
    /// The steps and modules of the engine in which the hero is not free.
    const FALLS_IN: u8 = 10;
    const OUTDOORS: u8 = 9;
    const WARPS: u8 = 0x23;
    const SHOWS_SCREEN: u8 = 14;
    const SCREENS: [u8; 2] = [1, 2];
    r.hero().is_held == 0
        && r.scene().step != FALLS_IN
        && !(r.scene().module == OUTDOORS && r.scene().step == WARPS)
        && !(r.scene().module == SHOWS_SCREEN && SCREENS.contains(&r.scene().step))
}

/// Whether the hero does nothing that keeps them from listening.
#[must_use]
pub fn can_listen(r: &Game<'_>) -> bool {
    /// The engine's numbers of a hero who stands, swims, or begins to dash.
    const IS_FREE: [u8; 3] = [0, 4, 17];
    const USES_TOOL: u8 = 0x80;
    IS_FREE.contains(&r.hero().action)
        && (r.hero().tool_buttons & USES_TOOL
            | r.hero().raised_sword_pose
            | r.hero().item_in_hand
            | r.hero().item_pose
            | r.hero().near_effect
            | r.hero().near_character
            | r.hero().carries
            | r.hero().grabs_wall)
            == 0
}

/// Puts the companion beside the hero after a change of place.
pub fn begins<H: CompanionHooks>(r: &mut Game<'_>, hooks: &H) {
    let y = r.hero().y;
    let x = r.hero().x;
    r.set_trail_place(0, x, y);
    r.set_trail_look(0, depth_in_look(r.hero().layer) | r.hero().facing >> 1);
    r.companion_mut().rejoins_in = REJOINS_IN;
    let hero = r.hero_mut();
    hero.gait = 0;
    let companion = r.companion_mut();
    companion.step = 0;
    companion.newest_step = 0;
    companion.is_pulled = 0;
    r.companion_mut().trail_mark = 0;
    if hooks.enhanced_features0() & FEATURE_TURN_WHILE_DASHING != 0 {
        r.hero_mut().action = 0;
        r.hero_mut().is_running = 0;
    }
}

/// Lays a trail from where the companion is to the hero.
pub fn comes_closer<H: CompanionHooks>(r: &mut Game<'_>, hooks: &mut H) {
    const SPEED: u8 = 24;
    const LAST: u8 = 18;
    loop {
        let (x, y) = r.trail_place(usize::from(r.companion().newest_step));
        let ([x_low, x_high], [y_low, y_high]) = (x.to_le_bytes(), y.to_le_bytes());
        r.set_ancilla_x_low(GUIDE, x_low);
        r.set_ancilla_x_high(GUIDE, x_high);
        r.set_ancilla_y_low(GUIDE, y_low);
        r.set_ancilla_y_high(GUIDE, y_high);
        let speed = hooks.project_speed_towards_player(r, GUIDE, SPEED);
        r.set_ancilla_x_velocity(GUIDE, speed.x);
        r.set_ancilla_y_velocity(GUIDE, speed.y);
        hooks.ancilla_move_y(r, GUIDE);
        hooks.ancilla_move_x(r, GUIDE);
        let x = r.ancilla(GUIDE).x();
        let y = r.ancilla(GUIDE).y();
        if ad(x, r.hero().x) < 2 && ad(y, r.hero().y) < 2 {
            return;
        }
        let k = r.companion().newest_step.wrapping_add(1);
        r.companion_mut().newest_step = k;
        if k == LAST {
            return;
        }
        let k = usize::from(k);
        r.set_trail_place(k, x, y);
        r.set_trail_look(k, depth_in_look(r.hero().layer) | 1);
    }
}

/// A character goes with the hero from now on. The quest puts it away and says
/// who follows.
pub fn joins<H: CompanionHooks>(r: &mut Game<'_>, hooks: &mut H, k: usize) {
    const ABOVE: u16 = 6;
    r.companion_mut().waits = 0;
    let y = r.sprite(k).y().wrapping_sub(ABOVE);
    let x = r.sprite(k).x().wrapping_add(1);
    r.set_trail_place(0, x, y);
    r.set_trail_look(0, depth_in_look(r.hero().layer) | 1);
    r.companion_mut().rejoins_in = REJOINS_IN;
    let hero = r.hero_mut();
    hero.gait = 0;
    let companion = r.companion_mut();
    companion.newest_step = 0;
    companion.step = 0;
    companion.is_pulled = 0;
    companion.waits = 0;
    companion.was_left = 0;
    r.companion_mut().trail_mark = 0;
    comes_closer(r, hooks);
}

/// Whether a companion who waits is still apart from the hero.
#[must_use]
pub fn is_apart(r: &mut Game<'_>) -> bool {
    const NEAR: u16 = 19;
    let t = r.companion().rejoins_in.wrapping_sub(1);
    r.companion_mut().rejoins_in = t;
    if (t as i8) >= 0 {
        return true;
    }
    r.companion_mut().rejoins_in = 0;
    let y = r.companion().left_y;
    let x = r.companion().left_x;
    y.wrapping_sub(1) >= r.hero().y
        || y.wrapping_add(NEAR) < r.hero().y
        || x.wrapping_sub(1) >= r.hero().x
        || x.wrapping_add(NEAR) < r.hero().x
}

/// Leaves the companion where they are.
pub fn waits(r: &mut Game<'_>) {
    const WAS_LEFT: u8 = 128;
    let k = usize::from(r.companion().step);
    r.companion_mut().left_y = r.trail_place(k).1;
    r.companion_mut().left_x = r.trail_place(k).0;
    r.companion_mut().left_on_floor = r.hero().layer;
    r.companion_mut().left_indoors = r.scene().indoors;
    r.companion_mut().was_left = WAS_LEFT
}

/// Notes the step that the hero takes, for the companion to take it later.
pub fn notes_step(r: &mut Game<'_>) {
    /// A height like this is below the ground.
    const IN_A_PIT: u8 = 0xf0;
    if walks_along(r) && (r.hero().step_x | r.hero().step_y) != 0 {
        let mut k = r.companion().newest_step.wrapping_add(1);
        if k == STEPS {
            k = 0
        }
        r.companion_mut().newest_step = k;
        let mut z = r.hero().z_low();
        if z >= IN_A_PIT {
            z = 0
        }
        let i = usize::from(k);
        r.set_trail_height(i, z);
        r.set_trail_place(i, r.hero().x, r.hero().y.wrapping_sub(u16::from(z)));
        let mut l = r.hero().facing >> 1 | depth_in_look(r.hero().layer);
        if r.hero().action == SWIMS {
            l |= IN_WATER
        } else {
            if r.hero().action == THROWS_HOOKSHOT && r.hero().is_on_hookshot != 0 {
                l |= ON_HOOKSHOT
            }
            let q = r.hero().wades_in;
            if q != 0 {
                l |= if q == 1 { IN_SHALLOWS } else { IN_GRASS }
            }
        }
        r.set_trail_look(i, l)
    }
}

/// Takes the next of the hero's steps, some way behind them.
pub fn follows(r: &mut Game<'_>) {
    /// So many steps behind the hero.
    const BEHIND: u8 = 15;
    // A hero on a hookshot alone does not make the companion go on: that
    // only happens once they are far enough behind.
    let mut check_lag = false;
    let mut advance = false;
    if r.companion().is_pulled == 0 {
        if r.hero().action == THROWS_HOOKSHOT && r.hero().is_on_hookshot != 0 {
            r.companion_mut().is_pulled = 1;
            check_lag = true;
        }
    } else if r.hero().action == THROWS_HOOKSHOT {
        check_lag = true;
    } else if r.companion().pulled_to != r.companion().step {
        advance = true;
    } else {
        r.companion_mut().is_pulled = 0;
    }
    let k = usize::from(r.companion().step);
    if !check_lag && !advance && r.trail_height(k).cast_signed() > 0 {
        if r.companion().newest_step != r.companion().step {
            advance = true;
        } else {
            r.set_trail_height(k, 0);
            r.set_trail_place(k, r.hero().x, r.hero().y);
        }
    }
    if advance
        || ((check_lag || (r.hero().step_x | r.hero().step_y) != 0)
            && history_minus(r.companion().newest_step, BEHIND) == r.companion().step)
    {
        r.companion_mut().step = next_history(r.companion().step);
    }
}

/// The same for someone slow, who comes closer when the hero stands still.
pub fn follows_slowly(r: &mut Game<'_>) {
    /// So many steps behind the hero, and behind one who stands.
    const BEHIND: u8 = 20;
    const CLOSER: u8 = 9;
    const PACE: u8 = 4;
    if r.hero().step_x | r.hero().step_y != 0 {
        if history_minus(r.companion().newest_step, BEHIND) == r.companion().step {
            r.companion_mut().step = next_history(r.companion().step);
        }
    } else if r.scene().frame.is_multiple_of(PACE)
        && r.companion().newest_step != r.companion().step
        && history_minus(r.companion().newest_step, CLOSER) != r.companion().step
    {
        r.companion_mut().step = next_history(r.companion().step);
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
        const WAYS: u8 = 4;
        match self.look % WAYS {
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
    let k = usize::from(r.companion().newest_step);
    r.trail_place(k)
}

/// The step that the companion takes now.
#[must_use]
pub fn step(r: &Game<'_>) -> Step {
    /// Where a depth is, and that of someone above the ground outdoors.
    const IN_FRONT: u8 = 0x30;
    const ABOVE_GROUND: u8 = 0x20;
    const ON_STAIRS: u8 = 14;
    let raw_k = r.companion().step;
    // Like the original, a negative step counts for the depth but not for
    // the place.
    let priority_k = usize::from(raw_k);
    let k = if (raw_k as i8) < 0 { 0 } else { priority_k };
    let priority = if r.trail_height(priority_k) != 0 && r.scene().indoors == 0 {
        ABOVE_GROUND
    } else if r.scene().step == ON_STAIRS {
        DEPTH[usize::from(r.hero().layer)]
    } else {
        r.trail_look(priority_k) << DEPTH_IN_LOOK & IN_FRONT
    };
    let (x, y) = r.trail_place(k);
    Step {
        x,
        y,
        look: r.trail_look(k),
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
    if v.wrapping_add(1) == STEPS {
        0
    } else {
        v.wrapping_add(1)
    }
}

fn history_minus(v: u8, amount: u8) -> u8 {
    let t = v.wrapping_sub(amount);
    if (t as i8) < 0 {
        t.wrapping_add(STEPS)
    } else {
        t
    }
}
