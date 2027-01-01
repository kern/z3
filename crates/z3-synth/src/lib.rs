//! Plays songs and effects from notes and instruments.
//!
//! [`spc_player`] follows up to eight voices of notes, and [`dsp`] turns them
//! into samples with the song's own instruments and echo. Effects borrow voices
//! from the song, which recordings cannot do. [`Synth`] is both together.

pub mod dsp;
#[cfg(feature = "layout")]
pub mod dsp_layout;
mod requests;
pub mod spc_player;
mod synth;

pub use requests::Requests;
pub use synth::{Line, Synth};
