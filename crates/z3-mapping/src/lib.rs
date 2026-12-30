//! Where the game's state lives in the original's memory.
//!
//! The engine and quests name a [`Field`]; only this crate knows its address.
//! With the `original` feature, which the parity layer turns on, state can also
//! be exchanged as the memory image that the C version holds.

pub mod field;
pub mod memory;
pub mod places;

pub use field::{Field, Place};
pub use memory::{Memory, Stored, VACATED};
