//! Going around in circles, as the original reckons it.

/// The sine of the first half of a circle, in 256 steps; 256 is 1.
pub const SINE: [u16; 256] = [
    0, 3, 6, 9, 12, 15, 18, 21, 25, 28, 31, 34, 37, 40, 40, 46, 49, 53, 56, 59, 62, 65, 68, 71, 74,
    77, 80, 83, 86, 89, 92, 95, 97, 100, 103, 106, 109, 112, 115, 117, 120, 123, 126, 128, 131,
    134, 136, 139, 142, 144, 147, 149, 152, 155, 157, 159, 162, 164, 167, 169, 171, 174, 176, 178,
    181, 183, 185, 187, 189, 191, 193, 195, 197, 199, 201, 203, 205, 207, 209, 211, 212, 214, 216,
    217, 219, 221, 222, 224, 225, 227, 228, 230, 231, 232, 234, 235, 236, 237, 238, 239, 241, 242,
    243, 244, 244, 245, 246, 247, 248, 249, 249, 250, 251, 251, 252, 252, 253, 253, 254, 254, 254,
    255, 255, 255, 255, 255, 255, 255, 256, 255, 255, 255, 255, 255, 255, 255, 254, 254, 254, 253,
    253, 252, 252, 251, 251, 250, 249, 249, 248, 247, 246, 245, 244, 244, 243, 242, 241, 239, 238,
    237, 236, 235, 234, 232, 231, 230, 228, 227, 225, 224, 222, 221, 219, 217, 216, 214, 212, 211,
    209, 207, 205, 203, 201, 199, 197, 195, 193, 191, 189, 187, 185, 183, 181, 178, 176, 174, 171,
    169, 167, 164, 162, 159, 157, 155, 152, 149, 147, 144, 142, 139, 136, 134, 131, 128, 126, 123,
    120, 117, 115, 112, 109, 106, 103, 100, 97, 95, 92, 89, 86, 83, 80, 77, 74, 71, 68, 65, 62, 59,
    56, 53, 49, 46, 43, 40, 37, 34, 31, 28, 25, 21, 18, 15, 12, 9, 6, 3,
];

/// A part of a length, where 256 is all of it, rounded.
#[must_use]
pub const fn part(of_256: u16, length: u8) -> u8 {
    const ALL: u16 = 256;
    if of_256 >= ALL {
        length
    } else {
        let product = of_256 * length as u16;
        ((product + ALL / 2) / ALL) as u8
    }
}

/// How far aside someone is on a circle so large. A circle has 512 steps. A
/// quarter of them further, it says how far up or down.
#[must_use]
pub const fn swing(angle: u16, radius: u8) -> i8 {
    /// Steps of half a circle.
    const HALF: u16 = SINE.len() as u16;
    let far = part(SINE[(angle % HALF) as usize], radius).cast_signed();
    if angle & HALF != 0 {
        far.wrapping_neg()
    } else {
        far
    }
}

/// Where several are who go around in a circle, how large it is, and how fast
/// they go. They keep it where the unseen controllers keep theirs, so a room has
/// either these or those.
pub mod ring {
    use z3_engine::fields::CONTROLLER_SCRATCH;
    use z3_engine::game::Game;

    use crate::natives::trails::PARTS;

    const PHASE: usize = 0x08;
    const RADIUS: usize = 0x0a;
    const COUNT: usize = 0x0b;
    const SPEED: usize = 0x0c;
    const PLACES: usize = 0x10;

    #[must_use]
    pub fn phase(game: &Game<'_>) -> u16 {
        game.get_u16(CONTROLLER_SCRATCH + PHASE)
    }
    pub fn set_phase(game: &mut Game<'_>, phase: u16) {
        game.set_u16(CONTROLLER_SCRATCH + PHASE, phase);
    }
    #[must_use]
    pub fn radius(game: &Game<'_>) -> u8 {
        game.get_u8(CONTROLLER_SCRATCH + RADIUS)
    }
    pub fn set_radius(game: &mut Game<'_>, radius: u8) {
        game.set_u8(CONTROLLER_SCRATCH + RADIUS, radius);
    }
    #[must_use]
    pub fn count(game: &Game<'_>) -> u8 {
        game.get_u8(CONTROLLER_SCRATCH + COUNT)
    }
    pub fn set_count(game: &mut Game<'_>, count: u8) {
        game.set_u8(CONTROLLER_SCRATCH + COUNT, count);
    }
    #[must_use]
    pub fn speed(game: &Game<'_>) -> u8 {
        game.get_u8(CONTROLLER_SCRATCH + SPEED)
    }
    pub fn set_speed(game: &mut Game<'_>, speed: u8) {
        game.set_u8(CONTROLLER_SCRATCH + SPEED, speed);
    }

    /// The bytes of the place with a number: across and down, low and high.
    const fn bytes(at: usize) -> [usize; PARTS] {
        const MOST: usize = 16;
        [at, at + MOST, at + 2 * MOST, at + (1 + 2) * MOST]
    }
    fn read(game: &Game<'_>, at: usize) -> (u16, u16) {
        let [x, x_high, y, y_high] = bytes(at).map(|at| game.get_u8(CONTROLLER_SCRATCH + at));
        (
            u16::from_le_bytes([x, x_high]),
            u16::from_le_bytes([y, y_high]),
        )
    }
    #[must_use]
    pub fn place(game: &Game<'_>, number: usize) -> (u16, u16) {
        read(game, PLACES + number)
    }
    /// The place of a character, when the one in the middle has slot 0.
    #[must_use]
    pub fn place_of(game: &Game<'_>, slot: usize) -> (u16, u16) {
        read(game, PLACES - 1 + slot)
    }
    pub fn set_place(game: &mut Game<'_>, number: usize, (x, y): (u16, u16)) {
        let ([x, x_high], [y, y_high]) = (x.to_le_bytes(), y.to_le_bytes());
        for (at, value) in bytes(PLACES + number)
            .into_iter()
            .zip([x, x_high, y, y_high])
        {
            game.set_u8(CONTROLLER_SCRATCH + at, value);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_ring_keeps_every_place_apart() {
        use super::ring;
        let mut state = z3_engine::game_state::GameState::default();
        let mut game = z3_engine::game::Game::new(&mut state);
        let place = |number: usize| (0x0a00 + number as u16 * 0x101, 0x1f00 - number as u16);
        for number in 0..13 {
            ring::set_place(&mut game, number, place(number));
        }
        ring::set_phase(&mut game, 0x1234);
        for number in 0..13 {
            assert_eq!(ring::place(&game, number), place(number));
            assert_eq!(ring::place_of(&game, number + 1), place(number));
        }
        assert_eq!(ring::phase(&game), 0x1234);
    }

    use super::*;

    #[test]
    fn a_circle_comes_back() {
        assert_eq!(
            [0, 0x80, 0x100, 0x180].map(|angle| swing(angle, 16)),
            [0, 16, 0, -16]
        );
        assert_eq!(swing(0x280, 16), 16);
    }
}
