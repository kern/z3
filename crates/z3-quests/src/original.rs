//! Where the pictures are in the asset file extracted from the original.
//!
//! Only places and numbers are here. The pictures stay in the player's file.

use std::cell::RefCell;
use std::collections::HashMap;
use std::iter::repeat_n;
use std::rc::Rc;
use std::sync::Arc;

use z3_core::artwork::{AUX_TILESETS, MAIN_TILESETS};
use z3_engine::artwork::Image;
use z3_engine::assets::RuntimeAssets;
use z3_engine::content::{ContentPack, Sheet, Tile};

use crate::sheet::{EFFECTS, Hero, POSES, SWORD, colors_of, is_empty};

/// Seven colors in a row: their name below, the entry and the first byte.
const PALETTES: [(&str, usize, usize); 25] = [
    ("grass", 87, 0),
    ("sand", 87, 14),
    ("flower", 87, 42),
    ("leaf", 87, 56),
    ("water", 89, 98),
    ("wood", 88, 0),
    ("hedge", 88, 336),
    ("tree", 88, 28),
    ("hall", 79, 256),
    ("brick", 79, 196),
    ("brass", 79, 30),
    ("pillar", 79, 210),
    ("roof", 79, 346),
    ("boards", 79, 466),
    ("timber", 79, 376),
    ("heart", 92, 10),
    ("crab", 86, 42),
    ("s0", 80, 0),
    ("s1", 80, 16),
    ("s2", 80, 30),
    ("s3", 80, 46),
    ("s4", 80, 60),
    ("s6", 80, 90),
    ("s7", 80, 106),
    ("leaves", 85, 84),
];

/// The first halves of the eight rows of colors for characters. Someone who
/// is hit is shown with one after the other.
const ROWS: [(usize, usize); 8] = [
    (84, 14),
    (80, 0),
    (80, 30),
    (80, 60),
    (80, 90),
    (86, 42),
    (86, 14),
    (81, 0),
];

/// The color that the original's grass lies on.
const GROUND: [u8; 4] = [74, 156, 74, 255];

type Dots = [[[u8; 4]; 8]; 8];

/// How a picture is put together from tiles of eight dots.
#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    /// A tile that is repeated below, or nothing.
    behind: &'static str,
    /// Names of palettes, each for the tiles after it. A tile is `b` for
    /// scenery or `s` for characters, its sheet and its number there, and `x`
    /// or `y` if it is turned around.
    tiles: &'static str,
    /// Someone's body, eight dots below the head and behind it.
    body: &'static str,
    /// Tiles in each row.
    across: usize,
    /// How much larger it is shown.
    scale: usize,
    /// How far to go in [`ROWS`] from the colors in the recipe.
    flash: usize,
}

const fn tile(tiles: &'static str) -> Recipe {
    Recipe {
        behind: "",
        tiles,
        body: "",
        across: 2,
        scale: 1,
        flash: 0,
    }
}

const fn on(behind: &'static str, tiles: &'static str) -> Recipe {
    Recipe {
        behind,
        ..tile(tiles)
    }
}

const fn person(tiles: &'static str, body: &'static str) -> Recipe {
    Recipe {
        body,
        ..tile(tiles)
    }
}

const GRASS: &str = "grass b5.35";
const FLOOR: &str = "hall b8.46 b8.47 b8.62 b8.63";

impl Recipe {
    /// The same picture as it looks for a moment when someone is hit.
    #[must_use]
    pub const fn flashing(self, flash: usize) -> Self {
        Self { flash, ..self }
    }
}

/// The walls of a hall, in the order of [`crate::art::walls`].
const WALLS: [&str; 18] = [
    "roof b0.21 b0.21 b0.21 b0.21",
    "brick b1.33 b1.32 b1.32 b1.32",
    "brick b1.32y b1.32y b1.33y b1.32y",
    "brick b1.4 b1.20 b1.4 b1.20",
    "brick b1.20x b1.4x b1.20x b1.4x",
    "brick b16.34 b16.35 b1.16 b1.17",
    "brick b1.16y b1.17y b16.34y b16.35y",
    "brick b16.36 b1.3 b16.37 b1.3",
    "brick b1.3x b16.36x b1.3x b16.37x",
    "brick b1.7 b1.33 b1.20 b1.8",
    "brick b1.32 b1.7x b1.8x b1.20x",
    "brick b1.4 b1.8y b1.7y b1.33y",
    "brick b1.8xy b1.4x b1.32y b1.7xy",
    "brick b16.38 b16.35 b16.37 b1.6",
    "brick b16.34 b16.38x b1.6x b16.37x",
    "brick b16.36 b1.6y b16.38y b16.35y",
    "brick b1.6xy b16.36x b16.34y b16.38xy",
    "brick b16.34 b16.35 b1.32 b1.32",
];
const TRIMS: [&str; 4] = [
    "hall b16.44 b16.44x b3.21 b3.21",
    "hall b3.21 b3.21 b16.44y b16.44xy",
    "hall b16.45 b3.21 b16.45y b3.21",
    "hall b3.21 b16.45x b3.21 b16.45xy",
];

/// How the named picture is made, if the original has one.
#[must_use]
pub fn recipe(name: &str) -> Option<Recipe> {
    let recipe = match name {
        "flowers-1" => on(GRASS, "flower b90.59 grass b60.11x b60.11 flower b90.59"),
        "flowers-2" => on(GRASS, "flower b91.27 grass b60.11x b60.11 flower b91.27"),
        "flowers-3" => on(GRASS, "flower b90.27 grass b5.35 b60.11 b60.11x"),
        "flowers-4" => on(GRASS, "flower b91.27 grass b5.35 b60.11 b60.11x"),
        "gate" => on(GRASS, "tree b83.6 b83.7 b83.56 b83.57"),
        "floor" => tile(FLOOR),
        "pillar" => tile("pillar b14.0 b14.0x b14.16 b14.17 b14.18 b14.19 b3.21 b3.21"),
        "pit-edge" => tile("brick b1.33 b1.32 b1.32 b1.32"),
        "bridge" => tile("wood b81.59 b81.59 b81.59 b81.59"),
        "door" => on(FLOOR, "s7 s82.40 s82.41 s82.56 s82.57"),
        "clock" => on(FLOOR, "s7 s96.40 s96.41 s96.56 s96.57"),
        "plate" => on(FLOOR, "brass b13.10 b13.11 b13.26 b13.27"),
        "plate-down" => on(FLOOR, "brick b13.10 b13.11 b13.26 b13.27"),
        "pearl" => tile("s2 s91.12 s91.13 s91.28 s91.29"),
        "crab-1" | "crab-2" => Recipe {
            across: 4,
            ..tile(if name == "crab-1" {
                "crab s12.14 s12.15 s12.15x s12.14x s12.30 s12.31 s12.31x s12.30x"
            } else {
                "crab s12.46 s12.47 s12.47x s12.46x s12.62 s12.63 s12.63x s12.62x"
            })
        },
        "slime-1" => tile("crab s32.2 s32.3 s32.18 s32.19"),
        "slime-2" => tile("crab s32.4 s32.5 s32.20 s32.21"),
        "red-slime-1" => tile("s4 s32.2 s32.3 s32.18 s32.19"),
        "red-slime-2" => tile("s4 s32.4 s32.5 s32.20 s32.21"),
        "queen-1" | "queen-2" => Recipe {
            scale: 3,
            ..tile(if name == "queen-1" {
                "s6 s32.2 s32.3 s32.18 s32.19"
            } else {
                "s6 s32.4 s32.5 s32.20 s32.21"
            })
        },
        "shadow" => tile("s7 s1.44 s1.44x"),
        "gear-1" => tile("s7 s82.38 s82.39 s82.54 s82.55"),
        "gear-2" => tile("s7 s82.54y s82.55y s82.38y s82.39y"),
        "big-heart" => tile("s1 s90.6 s90.7 s90.22 s90.23"),
        "boards" => tile("boards b7.44 b7.45 b7.45 b7.44"),
        "timber" => tile("timber b19.16 b19.17 b19.22 b19.23"),
        "keeper" => person(
            "s4 s52.0 s52.1 s52.16 s52.17",
            "s6 s52.32 s52.33 s52.48 s52.49",
        ),
        "onlooker" => person(
            "s4 s52.4 s52.5 s52.20 s52.21",
            "s6 s52.36 s52.37 s52.52 s52.53",
        ),
        _ => {
            let (group, number) = name.rsplit_once('-')?;
            let list: &[&str] = match group {
                "wall" => &WALLS,
                "trim" => &TRIMS,
                _ => return None,
            };
            tile(list[number.parse::<usize>().ok()? - 1])
        }
    };
    Some(recipe)
}

/// Which sheets and colors the original shows some of its lands with.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    sheets: u8,
    /// Its sets of colors: for the second to fourth row, for the fifth to
    /// seventh, and for the seventh row's first half.
    colors: [usize; 3],
}

/// A village with hedges, large trees and flower beds.
pub const VILLAGE: Theme = Theme {
    sheets: 0x23,
    colors: [0, 8, 7],
};
/// Around a lake, with cliffs and meadows.
pub const LAKE: Theme = Theme {
    sheets: 0x27,
    colors: [0, 4, 7],
};

/// Where the pictures of a group of tiles are among the outdoor blocks. Two
/// kinds of ground that meet have a picture for each choice of corners. The
/// original has none for two opposite corners, which is 0 here.
const BLOCKS: [(&str, Theme, &[u16]); 13] = [
    ("grass", LAKE, &[0x34, 0x34, 0x35, 0xe2]),
    ("sand", LAKE, &[0xc6, 0xc6, 0x385, 0xc6]),
    ("shallow", LAKE, &[0x2c7, 0x2c7, 0x2da, 0x2dd]),
    ("deep", LAKE, &[0x2cd]),
    ("tall", LAKE, &[0x37e]),
    ("tuft", LAKE, &[0x382, 0x384, 0x383, 0x37d]),
    ("mown", LAKE, &[0xdc5]),
    ("bush", LAKE, &[0x36]),
    ("stubble", LAKE, &[0xdc7]),
    ("rock", LAKE, &[0x20f]),
    (
        "bank",
        LAKE,
        &[
            0x2c9, 0xb99, 0x2db, 0x2eb, 0x2d3, 0, 0x2c8, 0xb03, 0, 0xb05, 0xb07, 0x2ea, 0x2e9,
            0xb04,
        ],
    ),
    (
        "path",
        LAKE,
        &[
            0xac, 0xad, 0xa5, 0x17c, 0x179, 0, 0xa4, 0x1e7, 0, 0xa9, 0x170, 0x9f, 0x17b, 0x17d,
            0xa7, 0x1fd, 0xa6, 0xa1, 0x211, 0, 0x215, 0x9e, 0, 0x20d, 0x1c4, 0xa0, 0x1f5, 0x1f4,
        ],
    ),
    ("hedge", VILLAGE, &HEDGE),
];

/// A hedge's parts, in the order of [`crate::art::hedge`].
const HEDGE: [u16; 11] = [
    0x442, 0x427, 0x41f, 0x3cf, 0x3d0, 0x3d1, 0x3f4, 0x3f5, 0x3f6, 0x41e, 0x443,
];

/// Tiles that move, by their three pictures.
const RIPPLES: [u16; 2] = [0x2d6, 0x2e4];

/// Something made of many blocks: its name, blocks in a row, whether the
/// grass around it is left out, and the blocks.
type Large = (&'static str, Theme, usize, bool, &'static [u16]);

const LARGE: [Large; 7] = [
    (
        "big-tree",
        VILLAGE,
        4,
        true,
        &[
            0xae, 0xaf, 0x7e, 0x7f, 0xb0, 0x14, 0x15, 0xa8, 0x89, 0x1c, 0x1d, 0x76, 0xf1, 0x4e,
            0x4f, 0xd9, 0x9a, 0x9b, 0x9c, 0x95,
        ],
    ),
    (
        "round-tree",
        VILLAGE,
        2,
        true,
        &[0x3c3, 0x3c4, 0x3c7, 0x3c8],
    ),
    (
        "statue",
        LAKE,
        2,
        true,
        &[0x67b, 0x67c, 0x680, 0x681, 0x686, 0x687],
    ),
    ("stone", LAKE, 2, true, &[0x36d, 0x36e, 0x374, 0x375]),
    (
        "boulder",
        LAKE,
        4,
        true,
        &[
            0xb85, 0xb86, 0xb86, 0xb87, 0xb93, 0xb92, 0xb89, 0xb8a, 0xc0d, 0xb95, 0xb95, 0xb90,
        ],
    ),
    (
        "isle",
        LAKE,
        12,
        false,
        &[
            0x2cd, 0x2cd, 0x2cd, 0x324, 0x325, 0x325, 0x325, 0x325, 0x326, 0x2cd, 0x2cd, 0x2cd,
            0x2cd, 0x2cd, 0x2ff, 0x300, 0x327, 0x327, 0x327, 0x327, 0x328, 0x2f8, 0x2cd, 0x2cd,
            0x2cd, 0x2ff, 0x304, 0x2e0, 0x2e1, 0x2e1, 0x2e1, 0x2e1, 0x306, 0x2f7, 0x2f8, 0x2cd,
            0x2ff, 0x304, 0x2e0, 0x3c2, 0x2ec, 0x2e6, 0x2ed, 0x2e6, 0x30c, 0x306, 0x2f7, 0x2f8,
            0x2ce, 0x12d, 0x2e5, 0x2e6, 0x2e6, 0x72a, 0x2e6, 0x2ec, 0x2e6, 0x535, 0x131, 0x2c5,
            0x2ce, 0x12d, 0x2e5, 0x2e6, 0x2e6, 0x2e6, 0x2ed, 0x2e6, 0x2e6, 0x535, 0x131, 0x2c5,
            0x2ce, 0x2cf, 0x2f1, 0x2f5, 0x2ed, 0x2e6, 0x2e6, 0x2e6, 0x66a, 0x38b, 0x151, 0x2c5,
            0x2d4, 0x2d5, 0xc8, 0x2f1, 0x2f4, 0x2f4, 0x2f4, 0x2f4, 0x38b, 0x153, 0x2d0, 0x2d1,
            0x2cd, 0x2d4, 0x2d5, 0xc8, 0xc9, 0xc9, 0xc9, 0xc9, 0x153, 0x2d0, 0x2d1, 0x2cd, 0x2cd,
            0x2cd, 0x2d4, 0x2d5, 0x156, 0x156, 0x156, 0x156, 0x2d0, 0x2d1, 0x2cd, 0x2cd, 0x2cd,
            0x2cd, 0x2cd, 0x2d4, 0x2dc, 0x2dc, 0x2dc, 0x2dc, 0x2d1, 0x2cd, 0x2cd, 0x2cd,
        ],
    ),
    (
        "cape",
        LAKE,
        19,
        false,
        &[
            0x2cd, 0x2cd, 0x2cd, 0x2cd, 0x2cd, 0x2ff, 0x74f, 0x74f, 0x74f, 0x74f, 0x74f, 0x74f,
            0x74f, 0x2f8, 0x2cd, 0x2cd, 0x2cd, 0x2cd, 0x2cd, //
            0x2cd, 0x2cd, 0x2cd, 0x2cd, 0x2ff, 0x304, 0x750, 0x751, 0x751, 0x751, 0x751, 0x751,
            0x752, 0x2f7, 0x2f8, 0x2cd, 0x2cd, 0x2cd, 0x2cd, //
            0x2cd, 0x2cd, 0x2cd, 0x2ff, 0x304, 0x105, 0x106, 0x165, 0x165, 0x165, 0x165, 0x165,
            0x166, 0x158, 0x2f7, 0x2f8, 0x2cd, 0x2cd, 0x2cd, //
            0x2cd, 0x2cd, 0x2ff, 0x304, 0x105, 0x106, 0x107, 0xc6, 0x385, 0xc6, 0xc6, 0xc6, 0x171,
            0x166, 0x158, 0x2f7, 0x2f8, 0x2cd, 0x2cd, //
            0x2cd, 0x2ff, 0x304, 0x105, 0x106, 0x107, 0xc6, 0xab, 0x72f, 0x72f, 0xc6, 0x385, 0xc6,
            0x171, 0x166, 0x158, 0x2f7, 0x2f8, 0x2cd, //
            0x2ff, 0x304, 0x105, 0x106, 0x107, 0x640, 0x17e, 0xd1, 0x386, 0x386, 0xd1, 0xd2, 0xc6,
            0xc6, 0x171, 0x166, 0x158, 0x2f7, 0x2f8, //
            0x2ce, 0x12d, 0xc4, 0xc5, 0xab, 0x17e, 0x183, 0xc9, 0xdf, 0xe0, 0xc9, 0xd0, 0xd2, 0xc6,
            0xc6, 0x21c, 0x15b, 0x131, 0x2c5, //
            0x2ce, 0x12d, 0xcf, 0xd0, 0xd1, 0x183, 0x153, 0xe3, 0xe4, 0xe5, 0xe3, 0xc8, 0xd0, 0xd1,
            0xd1, 0x183, 0x175, 0x131, 0x2c5, //
            0x2ce, 0x12d, 0x303, 0xc8, 0xc9, 0x153, 0x186, 0x34, 0x34, 0x34, 0x34, 0xdb, 0xc8,
            0xc9, 0xc9, 0x153, 0x34c, 0x131, 0x2c5, //
            0x2ce, 0x12d, 0x32a, 0xdb, 0xe3, 0x186, 0x35, 0x34, 0x34, 0x36, 0x34, 0x34, 0xdb, 0xe3,
            0xe3, 0x186, 0x355, 0x131, 0x2c5, //
            0x2ce, 0x12d, 0x237, 0x34, 0x34, 0x34, 0x34, 0xe2, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x1ed, 0x131, 0x2c5, //
            0x2ce, 0x12d, 0x237, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x239, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x1ed, 0x131, 0x2c5, //
            0x2ce, 0x12d, 0x237, 0x34, 0x34, 0x34, 0x34, 0x36, 0x34, 0x34, 0x34, 0x36, 0x34, 0x34,
            0x34, 0x34, 0x1ed, 0x131, 0x2c5, //
            0x2ce, 0x2cf, 0x176, 0x16d, 0x34, 0x34, 0x1e7, 0x16c, 0x16c, 0x180, 0x181, 0x16c,
            0x16d, 0x34, 0x34, 0x1e7, 0x1eb, 0x151, 0x2c5, //
            0x2d4, 0x2d5, 0xc8, 0x176, 0x16c, 0x16c, 0x1eb, 0xc9, 0xc9, 0x184, 0x185, 0xc9, 0x176,
            0x16c, 0x16c, 0x1eb, 0x153, 0x2d0, 0x2d1, //
            0x2cd, 0x2d4, 0x2d5, 0xc8, 0xc9, 0xc9, 0x153, 0x156, 0x156, 0x394, 0x395, 0x156, 0xc8,
            0xc9, 0xc9, 0x153, 0x2d0, 0x2d1, 0x2cd, //
            0x2cd, 0x2cd, 0x2d4, 0x2d5, 0x156, 0x156, 0x2d0, 0x2dc, 0x2dc, 0x396, 0x397, 0x2dc,
            0x2d5, 0x156, 0x156, 0x2d0, 0x2d1, 0x2cd, 0x2cd, //
            0x2cd, 0x2cd, 0x2cd, 0x2d4, 0x2dc, 0x2dc, 0x2d1, 0x2cd, 0x2cd, 0x2cd, 0x2cd, 0x2cd,
            0x2d4, 0x2dc, 0x2dc, 0x2d1, 0x2cd, 0x2cd, 0x2cd,
        ],
    ),
];

/// Sheets of tiles, by whether they are for characters and their number.
type Sheets = HashMap<(bool, usize), Rc<Vec<Tile>>>;

/// The pictures in an asset file.
pub struct Original<'a> {
    pack: ContentPack,
    assets: RuntimeAssets<'a>,
    /// The sheets that were unpacked already.
    sheets: RefCell<Sheets>,
}

impl<'a> Original<'a> {
    /// # Errors
    /// Says why this is not an asset file extracted from the original.
    pub fn new(file: &'a [u8]) -> Result<Self, String> {
        let wrong = |error| format!("not an extracted asset file: {error}");
        Ok(Self {
            pack: ContentPack::new(file).map_err(wrong)?,
            assets: RuntimeAssets::parse(file).map_err(wrong)?,
            sheets: RefCell::default(),
        })
    }

    fn sheet(&self, sheet: Sheet) -> Rc<Vec<Tile>> {
        let key = match sheet {
            Sheet::Background(number) => (false, number),
            Sheet::Sprite(number) => (true, number),
        };
        let mut sheets = self.sheets.borrow_mut();
        let unpacked = sheets.entry(key);
        unpacked
            .or_insert_with(|| Rc::new(self.pack.sheet(sheet)))
            .clone()
    }

    fn colors(&self, name: &str, flash: usize) -> [[u8; 4]; 8] {
        let (_, entry, start) = PALETTES
            .into_iter()
            .find(|(palette, ..)| *palette == name)
            .expect("a palette of the list");
        let row = ROWS.iter().position(|&row| row == (entry, start));
        let (entry, start) = row.map_or((entry, start), |row| ROWS[row ^ flash]);
        let mut colors = [[0; 4]; 8];
        let own = colors_of(&self.assets.bytes(entry)[start..]);
        for (color, own) in colors[1..].iter_mut().zip(own) {
            *color = own;
        }
        colors
    }

    /// Tiles with their colors, from the words of a recipe.
    fn tiles(&self, words: &str, flash: usize) -> Vec<Dots> {
        let mut colors = [[0; 4]; 8];
        let mut tiles = Vec::new();
        for word in words.split_whitespace() {
            let Some((sheet, rest)) = word.split_once('.') else {
                colors = self.colors(word, flash);
                continue;
            };
            let (kind, sheet) = sheet.split_at(1);
            let sheet = sheet.parse().expect("a sheet's number");
            let number = rest.trim_end_matches(['x', 'y']);
            let flips = &rest[number.len()..];
            let sheet = match kind {
                "b" => Sheet::Background(sheet),
                _ => Sheet::Sprite(sheet),
            };
            let dots: Tile = self.sheet(sheet)[number.parse::<usize>().expect("a tile")];
            tiles.push(std::array::from_fn(|y| {
                let y = if flips.contains('y') { 7 - y } else { y };
                std::array::from_fn(|x| {
                    let x = if flips.contains('x') { 7 - x } else { x };
                    colors[usize::from(dots[y][x] & 7)]
                })
            }));
        }
        tiles
    }

    /// Makes a picture.
    ///
    /// # Panics
    /// Panics if the file lacks what the recipe wants.
    #[must_use]
    pub fn picture(&self, recipe: Recipe) -> Arc<Image> {
        const NECK: usize = 8;
        let tiles = self.tiles(recipe.tiles, recipe.flash);
        let behind = self.tiles(recipe.behind, 0);
        let width = recipe.across * 8;
        let body = self.tiles(recipe.body, recipe.flash);
        let height = tiles.len() / recipe.across * 8 + if body.is_empty() { 0 } else { NECK };
        let part = |tiles: &[Dots], x: usize, y: usize| {
            let tile = tiles.get(y / 8 * recipe.across + x / 8);
            tile.map_or([0; 4], |tile| tile[y % 8][x % 8])
        };
        let dot = |x: usize, y: usize| {
            let mut own = part(&tiles, x, y);
            if own[3] == 0 && y >= NECK {
                own = part(&body, x, y - NECK);
            }
            if own[3] != 0 || behind.is_empty() {
                return own;
            }
            let part = (y / 8 % 2 * 2 + x / 8 % 2) % behind.len();
            behind[part][y % 8][x % 8]
        };
        let rows = (0..height).flat_map(|y| {
            let row = (0..width).flat_map(|x| repeat_n(dot(x, y), recipe.scale));
            repeat_n(row.collect::<Vec<_>>(), recipe.scale).flatten()
        });
        Arc::new(Image::new(width * recipe.scale, rows.collect()))
    }

    /// The small pictures that effects are made of, sixteen in a row: leaves,
    /// splashes, ripples, shadows, sparks and puffs.
    #[must_use]
    pub fn effects(&self) -> Image {
        const SHEETS: [usize; 4] = [0, 1, 6, 7];
        const ACROSS: usize = EFFECTS.0 / 8;
        let colors = |number: usize| match number {
            0x20..0x40 | 0x6b..0x6e | 0x7b..0x7e => "s7",
            0x46..0x49 | 0x56..0x5a => "leaves",
            // Tall grass around the feet.
            0xc8..0xcc => "s0",
            0xb6 | 0xea | 0xeb | 0xfa | 0xfb => "s6",
            ..0x80 => "s3",
            _ => "s2",
        };
        let tiles: Vec<_> = (0..ACROSS * EFFECTS.1 / 8)
            .map(|number| {
                let dots = self.sheet(Sheet::Sprite(SHEETS[number / 64]))[number % 64];
                (dots, self.colors(colors(number), 0))
            })
            .collect();
        let dots = (0..EFFECTS.1).flat_map(|y| (0..EFFECTS.0).map(move |x| (x, y)));
        let dots = dots.map(|(x, y)| {
            let (tile, colors) = &tiles[y / 8 * ACROSS + x / 8];
            colors[usize::from(tile[y % 8][x % 8] & 7)]
        });
        Image::new(EFFECTS.0, dots.collect())
    }

    /// The named picture, if the original has it outdoors.
    #[must_use]
    pub fn outdoors(&self, name: &str) -> Option<Arc<Image>> {
        const MOMENTS: usize = 3;
        let (group, number) = match name.rsplit_once('-') {
            Some((group, number)) if number.parse::<usize>().is_ok() => {
                (group, number.parse::<usize>().ok()? - 1)
            }
            _ => (name, 0),
        };
        let moment = number % MOMENTS;
        if group == "ripples" {
            return Some(self.block(LAKE, RIPPLES[number / MOMENTS], moment));
        }
        if let Some(&(_, theme, across, apart, blocks)) =
            LARGE.iter().find(|(own, ..)| *own == group)
        {
            return Some(self.large(theme, across, apart, blocks, moment));
        }
        let (_, theme, blocks) = BLOCKS.iter().find(|(own, ..)| *own == group)?;
        let block = |number: usize| self.block(*theme, blocks[number], 0);
        if blocks[number] != 0 {
            return Some(block(number));
        }
        // Two opposite corners: each half is from the picture with one.
        let first = number / 14 * 14;
        let falls = number % 14 + 1 == 9;
        let halves = if falls { [1, 8] } else { [2, 4] };
        let halves = halves.map(|corners| block(first + corners - 1));
        let dots = (0..16 * 16).map(|dot| {
            let (x, y) = (dot % 16, dot / 16);
            let second = if falls { x + y > 15 } else { x < y };
            halves[usize::from(second)].row(y)[x]
        });
        Some(Arc::new(Image::new(16, dots.collect())))
    }

    fn large(
        &self,
        theme: Theme,
        across: usize,
        apart: bool,
        blocks: &[u16],
        moment: usize,
    ) -> Arc<Image> {
        let images = blocks.iter().map(|&block| self.block(theme, block, moment));
        let images: Vec<_> = images.collect();
        let dots = (0..blocks.len() * 16 * 16).map(|dot| {
            let (x, y) = (dot % (across * 16), dot / (across * 16));
            let color = images[y / 16 * across + x / 16].row(y % 16)[x % 16];
            if apart && color == GROUND {
                [0; 4]
            } else {
                color
            }
        });
        Arc::new(Image::new(across * 16, dots.collect()))
    }

    /// One of the original's outdoor blocks: 16 by 16 dots. `moment` is one of
    /// the three pictures that moving tiles have.
    #[must_use]
    pub fn block(&self, theme: Theme, block: u16, moment: usize) -> Arc<Image> {
        const OUTDOORS: usize = 0x20;
        /// Tiles that move, and the sheets with their three pictures.
        const MOVING: std::ops::Range<usize> = 0x1c0..0x1e0;
        const MOVING_SHEET: u8 = 90;
        const SHEET_TILES: usize = 64;
        let main = MAIN_TILESETS[OUTDOORS];
        let own = AUX_TILESETS[usize::from(theme.sheets)];
        let own = |part: usize| {
            let sheet = own[part];
            if sheet == 0 { main[part + 3] } else { sheet }
        };
        let sheets = [
            main[0],
            main[1],
            main[2],
            own(0),
            own(1),
            own(2),
            own(3),
            main[7],
        ];
        // These sheets use the second half of a row of colors.
        const SECOND_HALF: [bool; 8] = [true, false, false, true, true, true, false, false];
        let quarters = self.pack.block(block).map(|word| {
            let mut tile = usize::from(word & 0x1ff);
            let part = tile / SHEET_TILES;
            let mut sheet = sheets[part];
            if MOVING.contains(&tile) {
                tile = tile - MOVING.start + moment * MOVING.len();
                sheet = MOVING_SHEET + (tile / SHEET_TILES) as u8;
            }
            let dots = self.sheet(Sheet::Background(usize::from(sheet)))[tile % SHEET_TILES];
            let colors = self.land_colors(theme, usize::from(word >> 10 & 7), SECOND_HALF[part]);
            let turned = |at: usize, bit: u16| if word & bit != 0 { 7 - at } else { at };
            std::array::from_fn::<[[u8; 4]; 8], 8, _>(|y| {
                std::array::from_fn(|x| {
                    colors[usize::from(dots[turned(y, 0x8000)][turned(x, 0x4000)] & 7)]
                })
            })
        });
        let dots = (0..16 * 16).map(|dot| {
            let (x, y) = (dot % 16, dot / 16);
            quarters[y / 8 * 2 + x / 8][y % 8][x % 8]
        });
        Arc::new(Image::new(16, dots.collect()))
    }

    /// Half a row of the colors that a land is shown with. The first is that
    /// of the ground.
    fn land_colors(&self, theme: Theme, row: usize, second: bool) -> [[u8; 4]; 8] {
        const MAIN: usize = 87;
        const SETS: usize = 88;
        const LAST: usize = 89;
        const SET: usize = 21;
        let [low, high, last] = theme.colors;
        let (entry, start) = match (row, second) {
            (2..=4, true) => (SETS, low * SET + (row - 2) * 7),
            (5..=7, true) => (SETS, high * SET + (row - 5) * 7),
            (2..=6, false) => (MAIN, (row - 2) * 7),
            _ => (LAST, last * 7),
        };
        let mut colors = [GROUND; 8];
        let own = colors_of(&self.assets.bytes(entry)[start * 2..][..14]);
        colors[1..].copy_from_slice(&own);
        colors
    }

    /// The hero's poses and the first sword, if the file has them.
    ///
    /// # Panics
    /// Panics if the file lacks the sword.
    #[must_use]
    pub fn hero(&self) -> Option<Hero> {
        const POSE_TILES: usize = 57;
        const HERO_COLORS: usize = 81;
        const SWORD_COLORS: usize = 82;
        const SWORD_SHEET: Sheet = Sheet::Sprite(94);
        let poses = poses(
            self.assets.bytes(POSE_TILES),
            self.assets.bytes(HERO_COLORS),
        )?;
        if is_empty(&poses) {
            return None;
        }
        let steel = colors_of(self.assets.bytes(SWORD_COLORS));
        let sword = self.sheet(SWORD_SHEET);
        let dots = (0..SWORD.1).flat_map(|y| (0..SWORD.0).map(move |x| (x, y)));
        let dots = dots.map(|(x, y)| {
            // Rows of twelve tiles, from a sheet with sixteen in each.
            let color = usize::from(sword[y / 8 * 16 + x / 8][y % 8][x % 8] & 7);
            match color {
                1..=3 => steel[color - 1],
                _ => [0; 4],
            }
        });
        Some(Hero {
            poses,
            sword: Image::new(SWORD.0, dots.collect()),
        })
    }
}

/// The hero's sheet, from tiles in the original's format with 15 colors.
#[must_use]
pub fn poses(tiles: &[u8], colors: &[u8]) -> Option<Image> {
    const TILE: usize = 32;
    let (width, height) = POSES;
    if tiles.len() != width * height / 2 || colors.len() < 30 {
        return None;
    }
    let colors = colors_of(&colors[..30]);
    let dot = |x: usize, y: usize| {
        let tile = &tiles[(y / 8 * (width / 8) + x / 8) * TILE..][..TILE];
        let bit = |byte: usize| usize::from(tile[byte] >> (7 - x % 8) & 1);
        let row = y % 8 * 2;
        let color = bit(row) | bit(row + 1) << 1 | bit(row + 16) << 2 | bit(row + 17) << 3;
        color.checked_sub(1).map_or([0; 4], |color| colors[color])
    };
    let dots = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    Some(Image::new(width, dots.map(|(x, y)| dot(x, y)).collect()))
}
