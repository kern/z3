//! The only place that knows the original console.
//!
//! The engine and the quests describe the game with named fields and draw
//! through [`z3_engine::drawing::screen::Screen`]. This turns that into what the
//! C version has: its memory image, picture memory and chip registers, line
//! transfers, end-of-frame uploads, save states and recordings.

pub mod audio;
pub mod config;
pub mod console_screen;
pub mod driver;
pub mod host;
pub mod opus;
pub mod runtime;
pub mod snapshot;
pub mod text;
pub use z3_synth::spc_player;
