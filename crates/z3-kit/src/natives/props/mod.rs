//! Things that move, open or break, and work with whoever touches them.

mod platforms;
mod splashes;
mod stones;
mod switches;
mod trees;

pub use platforms::{Tube, track};
pub use stones::{Reader, SwordPart};
pub use switches::PULLED_OUT;
