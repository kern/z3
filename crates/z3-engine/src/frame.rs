//! The frame pipeline.

use crate::input::Buttons;
use crate::profile::Profile;
pub use crate::state::FramePlan;
use crate::state::GameState;

/// Phases of a frame that the engine does not implement yet.
///
/// Each method may change any field of [`GameState`]. Porting a phase means
/// moving its work into [`Engine::run_frame`] and deleting the method here; the
/// oracle then verifies the result instead of supplying it.
pub trait Subsystems {
    /// Host adjustments before anything else runs: replayed state patches and
    /// feature toggles that a recording carries.
    fn begin_frame(&mut self, state: &mut GameState);
    /// Power-on initialization.
    fn boot(&mut self, state: &mut GameState);
    /// One step of the 3D renderer.
    fn poly(&mut self, state: &mut GameState);
    /// All gameplay for one frame.
    fn game_logic(&mut self, state: &mut GameState);
    /// Vertical-blank work: audio, graphics uploads and display registers.
    ///
    /// Must not change [`GameState::controller`] or [`GameState::vblank`]: the
    /// engine handles those itself in the same vertical blank.
    fn vblank(&mut self, state: &mut GameState);
}

/// The engine: a profile and the state it governs.
#[derive(Clone, Debug)]
pub struct Engine {
    pub profile: Profile,
    pub state: GameState,
}

impl Engine {
    #[must_use]
    pub fn new(profile: Profile) -> Self {
        Self {
            state: GameState::new(&profile),
            profile,
        }
    }

    /// Runs one frame with the controller held as `raw`, returning what ran.
    pub fn run_frame(&mut self, raw: Buttons, systems: &mut impl Subsystems) -> FramePlan {
        let input = raw.without_opposing_directions();
        let state = &mut self.state;
        systems.begin_frame(state);
        let plan = state.scheduler.plan();
        if !state.booted {
            systems.boot(state);
            state.booted = true;
        }
        if plan.poly {
            systems.poly(state);
        }
        if plan.game {
            state.frame_counter = state.frame_counter.wrapping_add(1);
            systems.game_logic(state);
            state.vblank.finish_logic();
        }
        systems.vblank(state);
        if state.vblank.logic_finished() {
            state.vblank.commit();
            state.controller.sample(input);
        }
        plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Button;

    #[derive(Default)]
    struct Recorder {
        phases: Vec<&'static str>,
    }

    impl Subsystems for Recorder {
        fn begin_frame(&mut self, _: &mut GameState) {
            self.phases.push("begin");
        }
        fn boot(&mut self, _: &mut GameState) {
            self.phases.push("boot");
        }
        fn poly(&mut self, _: &mut GameState) {
            self.phases.push("poly");
        }
        fn game_logic(&mut self, _: &mut GameState) {
            self.phases.push("game");
        }
        fn vblank(&mut self, _: &mut GameState) {
            self.phases.push("vblank");
        }
    }

    #[test]
    fn first_frame_boots_once_then_runs_logic_and_samples_input() {
        let mut engine = Engine::new(Profile::VANILLA);
        let mut systems = Recorder::default();
        engine.run_frame(Button::Start.into(), &mut systems);
        engine.run_frame(Button::Start.into(), &mut systems);
        assert_eq!(
            systems.phases,
            ["begin", "boot", "game", "vblank", "begin", "game", "vblank"]
        );
        assert_eq!(engine.state.frame_counter, 2);
        assert!(engine.state.controller.held.contains(Button::Start));
        assert!(!engine.state.controller.pressed.contains(Button::Start));
    }

    #[test]
    fn a_frame_without_finished_logic_is_a_lag_frame() {
        struct Stall;
        impl Subsystems for Stall {
            fn begin_frame(&mut self, _: &mut GameState) {}
            fn boot(&mut self, _: &mut GameState) {}
            fn poly(&mut self, _: &mut GameState) {}
            fn game_logic(&mut self, _: &mut GameState) {}
            fn vblank(&mut self, _: &mut GameState) {}
        }
        let mut engine = Engine::new(Profile::VANILLA);
        engine.state.booted = true;
        engine.state.scheduler.poly_active = 1;
        engine.state.vblank.commit();
        let plan = engine.run_frame(Button::A.into(), &mut Stall);
        assert_eq!(
            plan,
            FramePlan {
                poly: true,
                game: false
            }
        );
        assert_eq!(engine.state.controller.held, Buttons::NONE);
    }
}
