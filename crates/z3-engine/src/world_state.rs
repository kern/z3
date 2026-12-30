//! Which world the player is in and where a loaded game resumes.

use z3_mapping::places::{CURRENT_WORLD, RESUME_POINT};
use z3_mapping::{Place, Stored};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WorldState {
    /// Where a loaded game resumes.
    pub starting_point: u8,
    /// `0x40` in the dark world, otherwise 0.
    pub world: u8,
}

const PLACES: [Place; 2] = [Place::new(RESUME_POINT, 1), Place::new(CURRENT_WORLD, 1)];

impl Stored for WorldState {
    fn name(&self) -> &'static str {
        "world"
    }

    fn places(&self) -> &'static [Place] {
        &PLACES
    }

    fn byte(&self, place: usize, _offset: usize) -> u8 {
        [self.starting_point, self.world][place]
    }

    fn set_byte(&mut self, place: usize, _offset: usize, value: u8) {
        *[&mut self.starting_point, &mut self.world][place] = value;
    }
}
