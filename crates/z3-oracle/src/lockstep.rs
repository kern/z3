//! Phase-level lockstep between [`Engine`] and a legacy oracle.
//!
//! For every frame the oracle runs first and records a WRAM snapshot at each
//! [`FrameCheckpoint`]. The engine then runs the same frame. Each time it hands
//! a phase to [`Subsystems`], the harness:
//!
//! 1. compares every engine field with the oracle's snapshot from just before
//!    that phase, which verifies everything the engine computed itself; then
//! 2. adopts the oracle's snapshot from just after the phase, standing in for
//!    gameplay the engine does not implement yet.
//!
//! The phases the engine visits must match the oracle's exactly, so the
//! engine's scheduling decisions (boot, 3D renderer, lag frames) are verified
//! too. Comparison stops at the first divergence.

use core::fmt;
use z3_core::WRAM_SIZE;
use z3_engine::{Buttons, Engine, FramePlan, GameState, Profile, Subsystems};
use z3_game::ram::Ram;
use z3_game::runtime::{FrameCheckpoint, FrameObserver};

use crate::schema::{self, FieldDiff, Keep};

type Image = Box<[u8; WRAM_SIZE]>;

/// Snapshots the oracle takes during one frame.
#[derive(Default)]
pub struct Checkpoints {
    /// The input the oracle's frame actually used.
    pub input: Option<u16>,
    /// Set by the oracle when that input came from a replay tape rather than
    /// the host. Otherwise the engine gets the raw host input and must apply
    /// the same normalization itself.
    pub replayed: bool,
    pub snapshots: Vec<(FrameCheckpoint, Image)>,
}

impl FrameObserver for Checkpoints {
    fn observe(&mut self, checkpoint: FrameCheckpoint, ram: &Ram<'_>) {
        let image: Image = ram
            .slice(0, WRAM_SIZE)
            .to_vec()
            .into_boxed_slice()
            .try_into()
            .expect("whole WRAM");
        self.snapshots.push((checkpoint, image));
    }

    fn frame_input(&mut self, input: u16) {
        self.input = Some(input);
    }
}

/// A legacy implementation that can run one observed frame.
pub trait Oracle {
    /// Runs one frame with host input `input`, reporting checkpoints.
    fn run_frame(&mut self, input: u16, checkpoints: &mut Checkpoints) -> Result<(), String>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DivergenceKind {
    /// Engine fields differ from the oracle's at a checkpoint.
    Fields(Vec<FieldDiff>),
    /// The engine and the oracle ran different phases.
    Phase {
        engine: Option<FrameCheckpoint>,
        oracle: Option<FrameCheckpoint>,
    },
    /// The oracle itself failed.
    Oracle(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Divergence {
    /// Zero-based frame index since the lockstep started.
    pub frame: u64,
    /// Where the difference was found.
    pub checkpoint: Option<FrameCheckpoint>,
    pub kind: DivergenceKind,
}

impl fmt::Display for Divergence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "frame {}", self.frame)?;
        if let Some(checkpoint) = self.checkpoint {
            write!(f, " at {checkpoint:?}")?;
        }
        match &self.kind {
            DivergenceKind::Fields(fields) => {
                writeln!(f, ": {} field(s) differ", fields.len())?;
                for diff in fields {
                    writeln!(
                        f,
                        "  {}\n    oracle: {}\n    engine: {}",
                        diff.field, diff.oracle, diff.engine
                    )?;
                }
                Ok(())
            }
            DivergenceKind::Phase { engine, oracle } => write!(
                f,
                ": phase mismatch, engine expected {engine:?}, oracle reached {oracle:?}"
            ),
            DivergenceKind::Oracle(message) => write!(f, ": oracle failed: {message}"),
        }
    }
}

impl std::error::Error for Divergence {}

/// Supplies unported phases from the oracle's snapshots while checking the
/// engine at every boundary.
struct Replay {
    frame: u64,
    snapshots: std::vec::IntoIter<(FrameCheckpoint, Image)>,
    /// The `End` snapshot, taken out early because vblank adopts it.
    end: Option<Image>,
    failure: Option<Divergence>,
}

impl Replay {
    fn fail(&mut self, checkpoint: Option<FrameCheckpoint>, kind: DivergenceKind) {
        if self.failure.is_none() {
            self.failure = Some(Divergence {
                frame: self.frame,
                checkpoint,
                kind,
            });
        }
    }

    /// Takes the next snapshot, which must be `expected`.
    fn next(&mut self, expected: FrameCheckpoint) -> Option<Image> {
        if self.failure.is_some() {
            return None;
        }
        match self.snapshots.next() {
            Some((checkpoint, image)) if checkpoint == expected => Some(image),
            other => {
                self.fail(
                    Some(expected),
                    DivergenceKind::Phase {
                        engine: Some(expected),
                        oracle: other.map(|(checkpoint, _)| checkpoint),
                    },
                );
                None
            }
        }
    }

    fn compare(&mut self, checkpoint: FrameCheckpoint, state: &GameState) {
        if let Some(mut image) = self.next(checkpoint) {
            self.compare_image(checkpoint, &mut image, state);
        }
    }

    fn compare_image(&mut self, checkpoint: FrameCheckpoint, image: &mut Image, state: &GameState) {
        let oracle = schema::import(&Ram::new(image));
        let fields = schema::diff(&oracle, state);
        if !fields.is_empty() {
            self.fail(Some(checkpoint), DivergenceKind::Fields(fields));
        }
    }

    fn adopt(&mut self, checkpoint: FrameCheckpoint, state: &mut GameState) {
        if let Some(mut image) = self.next(checkpoint) {
            schema::adopt(state, &Ram::new(&mut image), Keep::Nothing);
        }
    }

    fn delegate(&mut self, before: FrameCheckpoint, after: FrameCheckpoint, state: &mut GameState) {
        self.compare(before, state);
        self.adopt(after, state);
    }
}

impl Subsystems for Replay {
    fn begin_frame(&mut self, state: &mut GameState) {
        self.adopt(FrameCheckpoint::Start, state);
    }

    fn boot(&mut self, state: &mut GameState) {
        self.delegate(
            FrameCheckpoint::BeforeBoot,
            FrameCheckpoint::AfterBoot,
            state,
        );
    }

    fn poly(&mut self, state: &mut GameState) {
        self.delegate(
            FrameCheckpoint::BeforePoly,
            FrameCheckpoint::AfterPoly,
            state,
        );
    }

    fn game_logic(&mut self, state: &mut GameState) {
        self.delegate(
            FrameCheckpoint::BeforeGameLogic,
            FrameCheckpoint::AfterGameLogic,
            state,
        );
    }

    fn vblank(&mut self, state: &mut GameState) {
        self.compare(FrameCheckpoint::BeforeVBlank, state);
        if self.failure.is_some() {
            return;
        }
        if let Some(mut end) = self.end.take() {
            schema::adopt(state, &Ram::new(&mut end), Keep::VBlankOwned);
            self.end = Some(end);
        }
    }
}

/// Runs an engine and an oracle side by side.
pub struct Lockstep<O> {
    pub oracle: O,
    pub engine: Engine,
    frame: u64,
}

impl<O: Oracle> Lockstep<O> {
    /// Starts from whatever state the oracle is in; the first frame adopts it.
    pub fn new(oracle: O) -> Self {
        Self {
            oracle,
            engine: Engine::new(Profile::VANILLA),
            frame: 0,
        }
    }

    /// Frames completed so far.
    #[must_use]
    pub fn frames(&self) -> u64 {
        self.frame
    }

    /// Runs one frame in both and checks every phase boundary.
    pub fn step(&mut self, input: u16) -> Result<FramePlan, Divergence> {
        let frame = self.frame;
        let mut checkpoints = Checkpoints::default();
        self.oracle
            .run_frame(input, &mut checkpoints)
            .map_err(|message| Divergence {
                frame,
                checkpoint: None,
                kind: DivergenceKind::Oracle(message),
            })?;
        let engine_input = if checkpoints.replayed {
            checkpoints.input.unwrap_or(input)
        } else {
            input
        };
        let mut snapshots = checkpoints.snapshots;
        let end = match snapshots.pop() {
            Some((FrameCheckpoint::End, image)) => image,
            other => {
                return Err(Divergence {
                    frame,
                    checkpoint: None,
                    kind: DivergenceKind::Phase {
                        engine: Some(FrameCheckpoint::End),
                        oracle: other.map(|(checkpoint, _)| checkpoint),
                    },
                });
            }
        };
        let mut replay = Replay {
            frame,
            snapshots: snapshots.into_iter(),
            end: Some(end),
            failure: None,
        };
        let plan = self
            .engine
            .run_frame(Buttons::from_bits(engine_input), &mut replay);
        if replay.failure.is_none() {
            if let Some((checkpoint, _)) = replay.snapshots.next() {
                replay.fail(
                    Some(checkpoint),
                    DivergenceKind::Phase {
                        engine: None,
                        oracle: Some(checkpoint),
                    },
                );
            } else if let Some(mut end) = replay.end.take() {
                replay.compare_image(FrameCheckpoint::End, &mut end, &self.engine.state);
            }
        }
        self.frame += 1;
        match replay.failure {
            Some(divergence) => Err(divergence),
            None => Ok(plan),
        }
    }

    /// Runs `inputs` until the first divergence.
    pub fn run(&mut self, inputs: impl IntoIterator<Item = u16>) -> Result<u64, Divergence> {
        for input in inputs {
            self.step(input)?;
        }
        Ok(self.frame)
    }
}
