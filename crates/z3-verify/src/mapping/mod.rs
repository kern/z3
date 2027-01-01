//! Where the original keeps what the engine stores.
//!
//! The engine lays its fields out as it likes and knows nothing of this. Here
//! each field is paired with its address, so that a state can be turned into the
//! memory image that the C version holds, and back. Only the console and the
//! comparison with C use it.

pub mod access;
pub mod image;
pub mod places;

/// How many bytes of work memory the original has.
pub const WRAM_SIZE: usize = 0x2_0000;

pub use access::{OriginalAccess, OriginalPlace};
pub use image::{OriginalImage, address_of, field_at, forget_the_rest};
pub use places::{PAIRS, Pair};
