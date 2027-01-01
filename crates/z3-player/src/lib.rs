//! Runs any quest without the original console or its parity checks.
//!
//! The engine describes each picture and sound in neutral terms. This crate
//! shows and plays them: [`picture`] draws at any size, [`sound`] mixes
//! recordings of any kind, and [`player`] runs the turns and keeps the saves.

pub mod lines;
pub mod picture;
pub mod player;
pub mod snapshot;
pub mod sound;
pub mod sound_files;
