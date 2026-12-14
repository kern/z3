//! A game engine with owned, typed state and no emulated hardware.
//!
//! This crate deliberately knows nothing about the SNES memory map, the
//! legacy WRAM image or the translated C modules. Game state lives in ordinary
//! Rust structs ([`GameState`]); hardware-era limits such as the sixteen enemy
//! slots or 16-bit coordinate wrapping are *settings* in a [`Profile`], not
//! properties of the storage.
//!
//! # Faithfulness
//!
//! Under [`Profile::VANILLA`] the engine must reproduce the original game frame
//! for frame. That contract is checked externally by `z3-oracle`, which runs
//! the parity-verified legacy port beside this engine and compares the fields
//! of [`GameState`] at every phase boundary of every frame.
//!
//! # Incremental ownership
//!
//! The engine owns the frame pipeline ([`Engine::run_frame`]). Phases whose
//! gameplay has not yet been ported are delegated through [`Subsystems`]. A
//! subsystem may change any part of [`GameState`]; when a phase is ported, its
//! delegate method disappears and the oracle starts checking its results.

pub mod actor;
pub mod coord;
pub mod frame;
pub mod input;
pub mod profile;
pub mod state;

pub use actor::{Actor, ActorId, ActorPool, Lifecycle};
pub use coord::{Height, Velocity, WorldCoord};
pub use frame::{Engine, FramePlan, Subsystems};
pub use input::{Button, Buttons, Controller};
pub use profile::Profile;
pub use state::{GameState, Scheduler, VBlankLatch};
