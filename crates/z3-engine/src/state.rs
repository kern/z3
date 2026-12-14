//! The engine's owned game state.

use crate::actor::ActorPool;
use crate::input::Controller;
use crate::profile::Profile;

/// Everything the engine tracks between frames.
///
/// Fields are added as the engine takes over more of the game. A field here is
/// either computed by engine code or, while its writers are still unported,
/// written by a [`Subsystems`](crate::Subsystems) delegate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameState {
    /// Whether power-on initialization has run.
    pub booted: bool,
    /// Counts frames in which game logic ran. Wraps at 256; gameplay uses it
    /// for animation phases and some timers, and may reset it.
    pub frame_counter: u8,
    pub vblank: VBlankLatch,
    pub controller: Controller,
    pub scheduler: Scheduler,
    pub actors: ActorPool,
}

impl GameState {
    #[must_use]
    pub fn new(profile: &Profile) -> Self {
        Self {
            booted: false,
            frame_counter: 0,
            vblank: VBlankLatch::default(),
            controller: Controller::default(),
            scheduler: Scheduler::default(),
            actors: ActorPool::new(profile),
        }
    }
}

/// Handshake between game logic and vertical-blank work.
///
/// Game logic marks a frame finished; vertical blank then commits it
/// (graphics uploads and a fresh controller sample) and marks it committed. If
/// logic has not finished in time, vertical blank skips both: that is a lag
/// frame. Some gameplay code writes other nonzero values to force a skip, so
/// the raw value is kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VBlankLatch(pub u8);

impl VBlankLatch {
    #[must_use]
    pub const fn logic_finished(self) -> bool {
        self.0 == 0
    }

    pub fn finish_logic(&mut self) {
        self.0 = 0;
    }

    pub fn commit(&mut self) {
        self.0 = 1;
    }
}

/// What runs this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FramePlan {
    /// The 3D renderer used for the spinning triforce and crystals.
    pub poly: bool,
    /// Gameplay logic.
    pub game: bool,
}

/// Decides which of the two original "threads" run in a frame.
///
/// The original game draws its few 3D objects in a second thread that the main
/// loop yields to. Newer behavior (selected by `compatibility_level`) gives
/// that renderer a fixed share of frames through an accumulator instead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scheduler {
    /// Which recorded-behavior fixes are active; level 1 and above uses the
    /// accumulator. Older recordings start at 0.
    pub compatibility_level: u8,
    /// Nonzero while a 3D object is on screen.
    pub poly_active: u8,
    /// Resume point of the 3D renderer; `POLY_IDLE_MARKER` when it has no
    /// work in progress.
    pub poly_resume_marker: u16,
    pub poly_accumulator: u8,
    /// Added to the accumulator each frame; an overflow grants the renderer
    /// a frame.
    pub poly_rate: u8,
}

impl Scheduler {
    pub const POLY_IDLE_MARKER: u16 = 0x1f31;

    /// Decides this frame's plan, advancing the accumulator.
    pub fn plan(&mut self) -> FramePlan {
        if self.compatibility_level < 1 {
            let poly_only =
                self.poly_active != 0 && self.poly_resume_marker != Self::POLY_IDLE_MARKER;
            return FramePlan {
                poly: poly_only,
                game: !poly_only,
            };
        }
        let (sum, overflowed) = self.poly_accumulator.overflowing_add(self.poly_rate);
        self.poly_accumulator = sum;
        FramePlan {
            poly: self.poly_active != 0 && overflowed,
            game: true,
        }
    }
}
