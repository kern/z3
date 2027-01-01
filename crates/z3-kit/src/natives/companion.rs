//! Someone who goes with the hero: in their steps, some way behind.
//!
//! The hero's last 20 steps are kept. A quest sets the number of who follows,
//! calls [`notes_step`] and then [`follows`] each turn, and shows them at the
//! [`step`]. One who [`waits`] is left behind until the hero comes back.

use z3_engine::characters::bodies::Facing;
use z3_engine::effects::ancilla::Ancilla;
use z3_engine::game::Game;
use z3_engine::scenes::QuestScenes;

use crate::stage::Host;

const FLAGS: [u8; 4] = [0x20, 0x10, 0x30, 0x20];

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
    r.hero().is_held == 0
        && r.scene().step != 10
        && !(r.scene().module == 9 && r.scene().step == 0x23)
        && !(r.scene().module == 14 && matches!(r.scene().step, 1 | 2))
}

/// Whether the hero does nothing that keeps them from listening.
#[must_use]
pub fn can_listen(r: &Game<'_>) -> bool {
    matches!(r.hero().action, 0 | 4 | 17)
        && (r.hero().tool_buttons & 0x80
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
    r.set_trail_look(
        0,
        FLAGS[usize::from(r.hero().layer)] >> 2 | r.hero().facing >> 1,
    );
    r.companion_mut().rejoins_in = 64;
    let hero = r.hero_mut();
    hero.gait = 0;
    let companion = r.companion_mut();
    companion.step = 0;
    companion.newest_step = 0;
    companion.is_pulled = 0;
    r.companion_mut().trail_mark = 0;
    if hooks.enhanced_features0() & 4 != 0 {
        r.hero_mut().action = 0;
        r.hero_mut().is_running = 0;
    }
}

/// Lays a trail from where the companion is to the hero.
pub fn comes_closer<H: CompanionHooks>(r: &mut Game<'_>, hooks: &mut H) {
    loop {
        let (x, y) = r.trail_place(usize::from(r.companion().newest_step));
        let ([x_low, x_high], [y_low, y_high]) = (x.to_le_bytes(), y.to_le_bytes());
        r.set_ancilla_x_low(9, x_low);
        r.set_ancilla_x_high(9, x_high);
        r.set_ancilla_y_low(9, y_low);
        r.set_ancilla_y_high(9, y_high);
        let speed = hooks.project_speed_towards_player(r, 9, 24);
        r.set_ancilla_x_velocity(9, speed.x);
        r.set_ancilla_y_velocity(9, speed.y);
        hooks.ancilla_move_y(r, 9);
        hooks.ancilla_move_x(r, 9);
        let x = r.ancilla(9).x();
        let y = r.ancilla(9).y();
        if ad(x, r.hero().x) < 2 && ad(y, r.hero().y) < 2 {
            return;
        }
        let k = r.companion().newest_step.wrapping_add(1);
        r.companion_mut().newest_step = k;
        if k == 18 {
            return;
        }
        let k = usize::from(k);
        r.set_trail_place(k, x, y);
        r.set_trail_look(k, FLAGS[usize::from(r.hero().layer)] >> 2 | 1);
    }
}

/// A character goes with the hero from now on. The quest puts it away and says
/// who follows.
pub fn joins<H: CompanionHooks>(r: &mut Game<'_>, hooks: &mut H, k: usize) {
    r.companion_mut().waits = 0;
    let y = r.sprite(k).y().wrapping_sub(6);
    let x = r.sprite(k).x().wrapping_add(1);
    r.set_trail_place(0, x, y);
    r.set_trail_look(0, FLAGS[usize::from(r.hero().layer)] >> 2 | 1);
    r.companion_mut().rejoins_in = 64;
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
    let t = r.companion().rejoins_in.wrapping_sub(1);
    r.companion_mut().rejoins_in = t;
    if (t as i8) >= 0 {
        return true;
    }
    r.companion_mut().rejoins_in = 0;
    let y = r.companion().left_y;
    let x = r.companion().left_x;
    y.wrapping_sub(1) >= r.hero().y
        || y.wrapping_add(19) < r.hero().y
        || x.wrapping_sub(1) >= r.hero().x
        || x.wrapping_add(19) < r.hero().x
}

/// Leaves the companion where they are.
pub fn waits(r: &mut Game<'_>) {
    let k = usize::from(r.companion().step);
    r.companion_mut().left_y = r.trail_place(k).1;
    r.companion_mut().left_x = r.trail_place(k).0;
    r.companion_mut().left_on_floor = r.hero().layer;
    r.companion_mut().left_indoors = r.scene().indoors;
    r.companion_mut().was_left = 128
}

/// Notes the step that the hero takes, for the companion to take it later.
pub fn notes_step(r: &mut Game<'_>) {
    if walks_along(r) && (r.hero().step_x | r.hero().step_y) != 0 {
        let mut k = r.companion().newest_step.wrapping_add(1);
        if k == 20 {
            k = 0
        }
        r.companion_mut().newest_step = k;
        let mut z = r.hero().z_low();
        if z >= 0xf0 {
            z = 0
        }
        let i = usize::from(k);
        r.set_trail_height(i, z);
        r.set_trail_place(i, r.hero().x, r.hero().y.wrapping_sub(u16::from(z)));
        let mut l = r.hero().facing >> 1 | FLAGS[usize::from(r.hero().layer)] >> 2;
        if r.hero().action == 4 {
            l |= 0x20
        } else {
            if r.hero().action == 19 && r.hero().is_on_hookshot != 0 {
                l |= 0x10
            }
            let q = r.hero().wades_in;
            if q != 0 {
                l |= if q == 1 { 0x80 } else { 0x40 }
            }
        }
        r.set_trail_look(i, l)
    }
}

/// Takes the next of the hero's steps, some way behind them.
pub fn follows(r: &mut Game<'_>) {
    // A hero on a hookshot alone does not make the companion go on: that
    // only happens once they are far enough behind.
    let mut check_lag = false;
    let mut advance = false;
    if r.companion().is_pulled == 0 {
        if r.hero().action == 19 && r.hero().is_on_hookshot != 0 {
            r.companion_mut().is_pulled = 1;
            check_lag = true;
        }
    } else if r.hero().action == 19 {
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
            && history_minus(r.companion().newest_step, 15) == r.companion().step)
    {
        r.companion_mut().step = next_history(r.companion().step);
    }
}

/// The same for someone slow, who comes closer when the hero stands still.
pub fn follows_slowly(r: &mut Game<'_>) {
    if r.hero().step_x | r.hero().step_y != 0 {
        if history_minus(r.companion().newest_step, 20) == r.companion().step {
            r.companion_mut().step = next_history(r.companion().step);
        }
    } else if r.scene().frame & 3 == 0
        && r.companion().newest_step != r.companion().step
        && history_minus(r.companion().newest_step, 9) != r.companion().step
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
    let k = usize::from(r.companion().newest_step);
    r.trail_place(k)
}

/// The step that the companion takes now.
#[must_use]
pub fn step(r: &Game<'_>) -> Step {
    let raw_k = r.companion().step;
    // Like the original, a negative step counts for the depth but not for
    // the place.
    let priority_k = usize::from(raw_k);
    let k = if (raw_k as i8) < 0 { 0 } else { priority_k };
    let priority = if r.trail_height(priority_k) != 0 && r.scene().indoors == 0 {
        0x20
    } else if r.scene().step == 14 {
        FLAGS[usize::from(r.hero().layer)]
    } else {
        (r.trail_look(priority_k) & 0xc) << 2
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
