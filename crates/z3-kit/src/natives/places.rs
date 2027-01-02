//! What the largest creatures note about themselves.
//!
//! They keep it where the unseen controllers keep theirs, like a
//! [`ring`](super::orbit::ring), so a room has one of them and none of those.
//! The original draws from the same places.

use z3_engine::fields::CONTROLLER_SCRATCH;
use z3_engine::game::Game;

macro_rules! places {
    ($($(#[$doc:meta])* $get:ident, $set:ident: $read:ident, $write:ident($($index:ident)?) -> $size:ty; const $at:ident: usize = $place:literal;)*) => {
        $(const $at: usize = $place;)*

        /// Places of one of a kind, by name.
        pub trait Places {
            $($(#[$doc])* fn $get(&self $(, $index: usize)?) -> $size;
            fn $set(&mut self $(, $index: usize)?, value: $size);)*
        }
        impl Places for Game<'_> {
            $(fn $get(&self $(, $index: usize)?) -> $size {
                self.$read(CONTROLLER_SCRATCH + $at $(+ $index)?)
            }
            fn $set(&mut self $(, $index: usize)?, value: $size) {
                self.$write(CONTROLLER_SCRATCH + $at $(+ $index)?, value);
            })*
        }
    };
}

places! {
    /// Which picture each of four legs has.
    tail_leg_frame, set_tail_leg_frame: get_u8, set_u8(leg) -> u8; const TAIL_LEG_FRAME: usize = 0x08;
    tail_animation_clock, set_tail_animation_clock: get_u8, set_u8() -> u8; const TAIL_ANIMATION_CLOCK: usize = 0x0c;
    /// How far each of sixteen parts is from the body.
    tail_x, set_tail_x: get_u8, set_u8(part) -> u8; const TAIL_X: usize = 0x0d;
    tail_y, set_tail_y: get_u8, set_u8(part) -> u8; const TAIL_Y: usize = 0x1d;
    /// The way it points, where 512 is a whole circle; 256 of it are one step.
    tail_phase, set_tail_phase: get_u16, set_u16() -> u16; const TAIL_PHASE: usize = 0x2d;
    /// The half of the circle that it is in: the higher byte of the last.
    tail_turn, set_tail_turn: get_u8, set_u8() -> u8; const TAIL_TURN: usize = 0x2e;
    tail_radius, set_tail_radius: get_u8, set_u8() -> u8; const TAIL_RADIUS: usize = 0x2f;
    tail_swing_state, set_tail_swing_state: get_u8, set_u8() -> u8; const TAIL_SWING_STATE: usize = 0x30;
    /// How far a blow has taken it.
    tail_velocity, set_tail_velocity: get_u16, set_u16() -> u16; const TAIL_VELOCITY: usize = 0x31;
    /// The first part that is still there.
    tail_next, set_tail_next: get_u8, set_u8() -> u8; const TAIL_NEXT: usize = 0x33;

    /// Where the shell goes.
    shell_target_x_low, set_shell_target_x_low: get_u8, set_u8() -> u8; const SHELL_TARGET_X_LOW: usize = 0x08;
    shell_target_y_low, set_shell_target_y_low: get_u8, set_u8() -> u8; const SHELL_TARGET_Y_LOW: usize = 0x09;
    /// How far the tail behind the shell is bent, and what bends it.
    shell_bend, set_shell_bend: get_u8, set_u8() -> u8; const SHELL_BEND: usize = 0x0a;
    shell_direction, set_shell_direction: get_u8, set_u8() -> u8; const SHELL_DIRECTION: usize = 0x0b;
    shell_clock, set_shell_clock: get_u8, set_u8() -> u8; const SHELL_CLOCK: usize = 0x0c;
    shell_delay, set_shell_delay: get_u8, set_u8() -> u8; const SHELL_DELAY: usize = 0x0d;
    shell_startup_delay, set_shell_startup_delay: get_u8, set_u8() -> u8; const SHELL_STARTUP_DELAY: usize = 0x0e;
    shell_tail_phase, set_shell_tail_phase: get_u16, set_u16() -> u16; const SHELL_TAIL_PHASE: usize = 0x0f;
    /// Whether it has left the shell: the higher byte of the last.
    shell_ready, set_shell_ready: get_u8, set_u8() -> u8; const SHELL_READY: usize = 0x10;
}
