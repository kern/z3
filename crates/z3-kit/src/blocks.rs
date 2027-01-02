//! Solid blocks as large as a tile, such as the rock of a mountain. Seen from
//! above, a block shows its top, and its front where nothing stands before it.

use std::sync::Arc;

use z3_engine::drawing::artwork::Image;
use z3_engine::overworld::land::{Ground, TILE_SIZE, Tile, TilePlace};

use crate::art::{self, Color, Dot, scatter, shade};
use crate::terrain::Looks;

/// What the front of a block is made of.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Grain {
    /// Rough, with cracks.
    Rock,
    Bricks,
    /// Boards, one beside the other.
    Boards,
}

#[derive(Clone, Copy, Debug)]
pub struct Block {
    /// Saved games know it by this name, which must stay.
    pub name: &'static str,
    pub top: Color,
    pub front: Color,
    pub grain: Grain,
}

/// The tiles of a block, by what stands beside it.
#[derive(Clone, Copy, Debug)]
pub struct BlockTiles {
    first: Tile,
}

/// Above, left, right and below. The last says whether the front is seen.
const SIDES: [TilePlace; 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];
const FORMS: u64 = 1 << SIDES.len();

impl Block {
    pub fn tiles(&self, looks: &mut Looks) -> BlockTiles {
        let mut first = None;
        for form in 0..FORMS {
            let is_same = std::array::from_fn(|side| form >> side & 1 != 0);
            let tile = looks.still(Ground::Wall, self.image(is_same));
            looks.call(&format!("{}-{form}", self.name), tile);
            first.get_or_insert(tile);
        }
        BlockTiles {
            first: first.expect("its forms"),
        }
    }

    /// One that stands alone.
    #[must_use]
    pub fn alone(&self) -> Arc<Image> {
        self.image([false; SIDES.len()])
    }

    /// Boards or slabs to walk on, made of the same.
    #[must_use]
    pub fn floor(&self) -> Arc<Image> {
        /// How wide boards and slabs are, and how long.
        const BOARD: (i32, i32) = (16, 4);
        const SLAB: (i32, i32) = (8, 8);
        /// How much darker the gaps are, and how much lighter the edge after.
        const GAP: i32 = -46;
        const LIT: i32 = 18;
        const ROUGH: u64 = 12;
        let (long, wide) = if self.grain == Grain::Boards {
            BOARD
        } else {
            SLAB
        };
        art::paint(SIDE, SIDE, |x, y| {
            // Every other row is moved by half a board.
            let moved = x + y / wide % 2 * long / 2;
            let (along, across) = (moved % long, y % wide);
            let light = match () {
                () if across == wide - 1 || along == long - 1 => GAP,
                () if across == 0 => LIT,
                () => (scatter(i64::from(moved / 2), i64::from(y)) % ROUGH) as i32,
            };
            shade(self.top, light)
        })
    }

    /// A door between two posts. An open one shows the floor behind it.
    #[must_use]
    pub fn door(&self, is_open: bool) -> Arc<Image> {
        const LINE: Dot = [34, 28, 40, u8::MAX];
        /// How wide the posts are, and how high the beam.
        const POST: i32 = 2;
        const BEAM: i32 = 3;
        const KNOB: [i32; 2] = [11, 9];
        const KNOB_COLOR: Dot = [236, 196, 92, u8::MAX];
        const LAST: i32 = SIDE as i32 - 1;
        let floor = self.floor();
        art::paint(SIDE, SIDE, |x, y| {
            let side = x.min(LAST - x);
            let (column, row) = (x as usize, y as usize);
            let is_beam = y < BEAM && !is_open;
            match () {
                () if side == 0 || side == POST || is_beam && y == 0 => LINE,
                () if side < POST || is_beam => shade(self.top, 0),
                () if is_open => floor.row(row)[column],
                () if y == BEAM || y == LAST => LINE,
                () if [x, y] == KNOB || [x - 1, y] == KNOB => KNOB_COLOR,
                () => self.front_dot(column, (row - BEAM as usize) % FRONT),
            }
        })
    }

    fn image(&self, [above, left, right, below]: [bool; SIDES.len()]) -> Arc<Image> {
        /// Rows of the top that are seen above the front.
        const EDGE: usize = SIDE - FRONT;
        const LINE: Dot = [34, 28, 40, u8::MAX];
        const LAST: usize = SIDE - 1;
        /// How much lighter and darker the edges of the top are, and its grain.
        const LIT: i32 = 40;
        const DARK: i32 = -34;
        const ROUGH: i32 = 16;
        art::paint(SIDE, SIDE, |x, y| {
            let (x, y) = (x as usize, y as usize);
            let side = !left && x == 0 || !right && x == LAST;
            if side || !above && y == 0 || !below && y == LAST {
                return LINE;
            }
            if !below && y >= EDGE {
                return self.front_dot(x, y - EDGE);
            }
            let lit = !above && y == 1 || !left && x == 1;
            let dark = !right && x == LAST - 1 || !below && y == EDGE - 1;
            let rough = scatter(x as i64 / 2, y as i64 / 2) % ROUGH as u64;
            let light = match () {
                () if lit => LIT,
                () if dark => DARK,
                () => rough as i32 - ROUGH / 2,
            };
            shade(self.top, light)
        })
    }

    fn front_dot(&self, x: usize, y: usize) -> Dot {
        /// How much lighter each letter is than the one before, and which has
        /// the color itself.
        const STEP: i32 = 14;
        const OWN: u8 = b'f';
        let letter = self.grain.front()[y].as_bytes()[x];
        shade(self.front, (i32::from(letter) - i32::from(OWN)) * STEP)
    }
}

/// Dots along each side of a tile, and rows of the front.
const SIDE: usize = TILE_SIZE as usize;
const FRONT: usize = 11;

/// Each letter is lighter than the one before it in the alphabet.
type Front = [&'static str; FRONT];

impl Grain {
    const fn front(self) -> &'static Front {
        const ROCK: Front = [
            "chhghhgdhghhghdg",
            "ghhghhchhghhgdhg",
            "ghhghdghhghhchhg",
            "ghhghdghhghhchhg",
            "fggfcgfggfgcfggf",
            "fggbggfggfcgfggf",
            "fggbggfggfcgfggf",
            "fgcfggfggbggfggf",
            "ebfeffefbeffeffa",
            "ebfeffefbeffeffa",
            "affeffebfeffefbe",
        ];
        const BRICKS: Front = [
            "hhhhhhhdhhhhhhhd",
            "hhhhhhhdhhhhhhhd",
            "hhhhhhhdhhhhhhhd",
            "dddddddddddddddd",
            "gggcgggggggcgggg",
            "gggcgggggggcgggg",
            "gggcgggggggcgggg",
            "cccccccccccccccc",
            "fffffffbfffffffb",
            "fffffffbfffffffb",
            "fffffffbfffffffb",
        ];
        const BOARDS: Front = [
            "hhgdhhgdhhgdhhgd",
            "hhgdhhgdhhgdhhgd",
            "hhgdhhgdhhgdhhgd",
            "hhgdhhgdhhgdhhgd",
            "ggfcggfcggfcggfc",
            "ggfcggfcggfcggfc",
            "ggfcggfcggfcggfc",
            "ggfcggfcggfcggfc",
            "ffebffebffebffeb",
            "ffebffebffebffeb",
            "ffebffebffebffeb",
        ];
        match self {
            Self::Rock => &ROCK,
            Self::Bricks => &BRICKS,
            Self::Boards => &BOARDS,
        }
    }
}

impl BlockTiles {
    /// The tile of a block, if the same stands at some places beside it.
    pub fn tile(&self, (column, row): TilePlace, is_same: impl Fn(TilePlace) -> bool) -> Tile {
        let bits = (0..)
            .zip(SIDES)
            .map(|(bit, (across, down))| u64::from(is_same((column + across, row + down))) << bit);
        self.first + bits.sum::<u64>()
    }

    #[must_use]
    pub const fn has(&self, tile: Tile) -> bool {
        tile >= self.first && tile < self.first + FORMS
    }
}
