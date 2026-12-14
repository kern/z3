//! Verifies `z3-engine` frame by frame against the parity-verified legacy port.
//!
//! The legacy port in `z3-game` matches the original C implementation byte for
//! byte across all reference recordings. It is the oracle here: the new engine
//! must reproduce it under [`z3_engine::Profile::VANILLA`].
//!
//! - [`schema`] maps legacy WRAM to engine state and back.
//! - [`lockstep`] runs both and reports the first divergence with field names.
//! - [`synthetic`] is an oracle that needs no game assets.
//! - [`integrated`] runs the complete legacy game.

pub mod integrated;
pub mod lockstep;
pub mod schema;
pub mod synthetic;

pub use lockstep::{Checkpoints, Divergence, DivergenceKind, Lockstep, Oracle};
