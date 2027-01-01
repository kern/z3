//! Runs game code against a flat WRAM image, as exchanged with the C oracles.

use crate::mapping::OriginalImage;
use crate::memory::WRAM_SIZE;
use z3_game::{game::Game, game_state::GameState};

/// Loads an image into live game memory and writes the resulting image back
/// when dropped, so checkers can keep comparing complete, unmasked images.
///
/// # Panics
///
/// Dropping panics if the code under test wrote WRAM bytes whose authority has
/// moved to a Rust-owned domain, since the image itself cannot show that.
pub struct ImageSession<'a> {
    image: &'a mut [u8; WRAM_SIZE],
    memory: GameState,
}

impl<'a> ImageSession<'a> {
    #[must_use]
    pub fn new(image: &'a mut [u8; WRAM_SIZE]) -> Self {
        let memory = z3_engine::game_state::GameState::from_image_for(z3_game::ORIGINAL, image);
        Self { image, memory }
    }

    pub fn ram(&mut self) -> Game<'_> {
        Game::new(&mut self.memory)
    }
}

impl Drop for ImageSession<'_> {
    fn drop(&mut self) {
        self.memory.write_image(self.image);
        if !std::thread::panicking()
            && let Err(error) = self.memory.check_vacated()
        {
            panic!("{error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapping::OriginalAccess;

    #[test]
    fn owned_and_raw_changes_both_return_to_the_image() {
        let mut image = Box::new([0x5a; WRAM_SIZE]);
        let mut expected = image.clone();
        {
            let mut session = ImageSession::new(&mut image);
            let mut ram = session.ram();
            ram.write_u8(0x22, 1);
            ram.garnish_mut(3).set_kind(2);
        }
        expected[0x22] = 1;
        expected[0x1f803] = 2;
        assert_eq!(image, expected);
    }

    #[test]
    #[should_panic(expected = "owned by the garnish state")]
    fn a_write_that_bypasses_an_owned_domain_is_rejected() {
        let mut image = Box::new([0; WRAM_SIZE]);
        let mut session = ImageSession::new(&mut image);
        session
            .ram()
            .bytes_mut()
            .set_raw_byte(z3_engine::fields::GARNISH_KIND, 1);
    }
}
