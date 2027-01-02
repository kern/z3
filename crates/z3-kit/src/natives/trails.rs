//! Where the parts of long creatures are, which follow the way of the first.

use z3_engine::fields::{Field, TRAIL_SCRATCH};
use z3_engine::game::Game;

/// A way that is remembered, four bytes for each of its places. The trails lie
/// over each other, so a room has creatures with one of them only.
#[derive(Clone, Copy, Debug)]
pub struct Trail([Field; PARTS]);

/// Bytes that are kept for each place.
pub(super) const PARTS: usize = 4;

const fn trail(places: [usize; PARTS]) -> Trail {
    let [a, b, c, d] = places;
    Trail([
        TRAIL_SCRATCH.at(a),
        TRAIL_SCRATCH.at(b),
        TRAIL_SCRATCH.at(c),
        TRAIL_SCRATCH.at(d),
    ])
}

/// Of the serpents of the swamp, 32 places each.
pub const SERPENTS: Trail = trail([0, 0xc0, 0x180, 0x240]);
/// Of a worm: 128 places for a giant, and 32 for each small one.
pub const WORMS: Trail = trail([0x1a4, 0x224, 0x2a4, 0x324]);
/// Of the beams of statues, 32 places each.
pub const BEAMS: Trail = trail([0x324, 0x3a4, 0x424, 0x4a4]);
/// Of the worms of the desert, 64 places each. They keep the low bytes of where
/// they are, across and down, their height, and the angle.
pub const SAND_WORMS: Trail = trail([0x1a4, 0x2a4, 0x3a4, 0x4a4]);

impl Trail {
    #[must_use]
    pub fn get(self, game: &Game<'_>, place: usize) -> [u8; PARTS] {
        self.0.map(|part| game.get_u8(part + place))
    }

    pub fn keep(self, game: &mut Game<'_>, place: usize, values: [u8; PARTS]) {
        for (part, value) in self.0.into_iter().zip(values) {
            game.set_u8(part + place, value);
        }
    }

    /// Where the creature was, across and down.
    #[must_use]
    pub fn spot(self, game: &Game<'_>, place: usize) -> (u16, u16) {
        let [x, x_high, y, y_high] = self.get(game, place);
        (
            u16::from_le_bytes([x, x_high]),
            u16::from_le_bytes([y, y_high]),
        )
    }

    /// Keeps where a creature is now.
    pub fn keep_sprite(self, game: &mut Game<'_>, place: usize, slot: usize) {
        let sprite = game.sprite(slot);
        let values = [
            sprite.x_low(),
            sprite.x_high(),
            sprite.y_low(),
            sprite.y_high(),
        ];
        self.keep(game, place, values);
    }
}

/// Where the links of every chain are: eight places for each character, the
/// first of them its own.
const CHAIN_X: Field = TRAIL_SCRATCH.at(0x1a4);
const CHAIN_Y: Field = TRAIL_SCRATCH.at(0x2a4);

#[must_use]
pub fn chain_link(game: &Game<'_>, link: usize) -> (u16, u16) {
    (
        game.get_u16(CHAIN_X + link * 2),
        game.get_u16(CHAIN_Y + link * 2),
    )
}

pub fn set_chain_link(game: &mut Game<'_>, link: usize, (x, y): (u16, u16)) {
    game.set_u16(CHAIN_X + link * 2, x);
    game.set_u16(CHAIN_Y + link * 2, y);
}
