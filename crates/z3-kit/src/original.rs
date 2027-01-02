//! Where the pictures are in the asset file extracted from the original.
//!
//! Only places and numbers are here. The pictures stay in the player's file.

use std::cell::RefCell;
use std::collections::HashMap;
use std::iter::repeat_n;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use z3_engine::content::assets::RuntimeAssets;
use z3_engine::content::tilesets::{AUX_TILESETS, MAIN_TILESETS};
use z3_engine::content::{ContentPack, Sheet, Tile};
use z3_engine::drawing::artwork::Image;

use crate::art::{Dot, NOTHING};
use crate::sheet::{EFFECTS, Hero, POSES, SWORD, colors_of, is_empty};

/// Seven colors in a row: their name below, the entry and the first byte.
const PALETTES: [(&str, usize, usize); 26] = [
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
    ("chest", 79, 300),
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

type Dots = [[Dot; SMALL]; SMALL];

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
    /// Which dungeon's colors its indoor palettes are, instead of the usual.
    set: Option<usize>,
}

const fn tile(tiles: &'static str) -> Recipe {
    Recipe {
        behind: "",
        tiles,
        body: "",
        across: 2,
        scale: 1,
        flash: 0,
        set: None,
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

    /// The same picture in a dungeon's colors.
    #[must_use]
    pub const fn in_colors(self, set: usize) -> Self {
        Self {
            set: Some(set),
            ..self
        }
    }
}

/// The walls of a hall, in the order of [`crate::art::walls`].
const WALLS: [&str; 9] = [
    "roof b0.21 b0.21 b0.21 b0.21",
    "brick b1.33 b1.32 b1.32 b1.32",
    "brick b1.32y b1.32y b1.33y b1.32y",
    "brick b1.4 b1.20 b1.4 b1.20",
    "brick b1.20x b1.4x b1.20x b1.4x",
    "brick b16.34 b16.35 b1.16 b1.17",
    "brick b1.16y b1.17y b16.34y b16.35y",
    "brick b16.36 b1.3 b16.37 b1.3",
    "brick b1.3x b16.36x b1.3x b16.37x",
];
const TRIMS: [&str; 4] = [
    "hall b16.44 b16.44x b3.21 b3.21",
    "hall b3.21 b3.21 b16.44y b16.44xy",
    "hall b16.45 b3.21 b16.45y b3.21",
    "hall b3.21 b16.45x b3.21 b16.45xy",
];

/// The dungeons that have colors of their own: what the names of their pictures
/// begin with, and the original's number for the colors.
pub const DUNGEONS: [(&str, usize); 3] = [("root-", 5), ("tide-", 4), ("keep-", 7)];
/// The palettes above are from this set, and each set has so many bytes.
const USUAL_SET: usize = 1;
const SET_BYTES: usize = 180;
const INDOORS: usize = 79;

/// How the named picture is made, if the original has one.
#[must_use]
pub fn recipe(name: &str) -> Option<Recipe> {
    /// Small tiles across what is twice as large, and how much larger than its
    /// small ones the queen is.
    const WIDE: usize = 4;
    const QUEEN: usize = 3;
    for (prefix, set) in DUNGEONS {
        if let Some(name) = name.strip_prefix(prefix) {
            return recipe(name).map(|recipe| recipe.in_colors(set));
        }
    }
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
        "chest-1" => on(FLOOR, "chest b15.33 b15.33x b15.49 b15.49x"),
        "chest-2" => on(FLOOR, "chest b15.34 b15.34x b15.50 b15.50x"),
        "plate" => on(FLOOR, "brass b13.10 b13.11 b13.26 b13.27"),
        "plate-down" => on(FLOOR, "brick b13.10 b13.11 b13.26 b13.27"),
        "platform" => Recipe {
            across: WIDE,
            ..tile(
                "s2 s39.44 s39.45 s39.45x s39.44x s39.60 s39.61 s39.61x s39.60x \
                 s39.60y s39.61y s39.61xy s39.60xy s39.44y s39.45y s39.45xy s39.44xy",
            )
        },
        "switch-1" => on(
            "s2 s82.14 s82.15 s82.30 s82.31",
            "s2 s82.46 s82.47 s82.62 s82.63",
        ),
        "switch-2" => person(
            "s2 s82.46 s82.47 s82.62 s82.63",
            "s2 s82.14 s82.15 s82.30 s82.31",
        ),
        "pearl" => tile("s2 s91.12 s91.13 s91.28 s91.29"),
        "crab-1" | "crab-2" => Recipe {
            across: WIDE,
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
            scale: QUEEN,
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

const SETS_OF_COLORS: usize = 3;

/// Which sheets and colors the original shows some of its lands with.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    sheets: u8,
    /// Its sets of colors: for the second to fourth row, for the fifth to
    /// seventh, and for the seventh row's first half.
    colors: [usize; SETS_OF_COLORS],
}

/// A village with hedges, large trees and flower beds.
pub const VILLAGE: Theme = Theme {
    sheets: 0x23,
    colors: [0, 8, 7],
};
/// Around a chapel in the woods.
pub const CHAPEL: Theme = Theme {
    sheets: 0x29,
    colors: [0, 1, 7],
};
/// Ruins on a mountain.
pub const TEMPLE: Theme = Theme {
    sheets: 0x25,
    colors: [0, 9, 7],
};
/// Around a lake, with cliffs and meadows.
pub const LAKE: Theme = Theme {
    sheets: 0x27,
    colors: [0, 4, 7],
};

/// Where the pictures of a group of tiles are among the outdoor blocks. Two
/// kinds of ground that meet have a picture for each choice of corners. The
/// original has none for two opposite corners, which is 0 here.
const BLOCKS: [(&str, Theme, &[u16]); 15] = [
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
    ("sign", VILLAGE, &[0x101]),
    ("fence", VILLAGE, &[0x338]),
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

const LARGE: [Large; 13] = [
    (
        "red-house",
        VILLAGE,
        6,
        true,
        &[
            0x3f7, 0x3f8, 0x3f9, 0x3f9, 0x3fa, 0x3fb, 0x3fc, 0x3fd, 0x3fe, 0x3fe, 0x3ff, 0x400,
            0x402, 0x403, 0x404, 0x404, 0x405, 0x406, 0x40a, 0x40b, 0x40c, 0x40d, 0x40b, 0x40e,
            0xf9, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe,
        ],
    ),
    (
        "blue-house",
        VILLAGE,
        6,
        true,
        &[
            0x5ac, 0x5ad, 0x5ae, 0x5ae, 0x5af, 0x5b0, 0x5b1, 0x5b2, 0x5b3, 0x5b3, 0x5b4, 0x5b5,
            0x5b1, 0x5b6, 0x5b3, 0x5b3, 0x5b7, 0x5b5, 0x5b8, 0x5b9, 0x5ba, 0x5ba, 0x5bb, 0x5bc,
            0x5bd, 0x5be, 0x5bf, 0x5c0, 0x5be, 0x5c1, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe,
        ],
    ),
    (
        "hut",
        VILLAGE,
        4,
        true,
        &[
            0xe9, 0xea, 0xea, 0xeb, 0xed, 0xee, 0xee, 0xef, 0xf3, 0xf4, 0xf4, 0xf7, 0x434, 0xdb4,
            0xdb5, 0x5c3,
        ],
    ),
    (
        "cave",
        VILLAGE,
        5,
        true,
        &[
            0x35, 0x34, 0x34, 0x1e7, 0x273, 0x14e, 0x139, 0x1e7, 0x274, 0x275, 0x3e0, 0x393, 0x1eb,
            0x276, 0x34, 0xe0, 0xc9, 0x153, 0x277, 0x34, 0xe5, 0xe3, 0x186, 0x34, 0x34,
        ],
    ),
    (
        "chapel",
        CHAPEL,
        8,
        true,
        &[
            0x33a, 0x33b, 0x33c, 0x33c, 0x33d, 0x33d, 0x33e, 0x33f, 0x33a, 0x33b, 0x341, 0x342,
            0x343, 0x344, 0x33e, 0x33f, 0x33a, 0x346, 0x347, 0x348, 0x349, 0x34a, 0x34b, 0x33f,
            0x34d, 0x34e, 0x34f, 0xdb0, 0xdb1, 0x352, 0x353, 0x354, 0x356, 0x357, 0x358, 0xdb2,
            0xdb3, 0x35b, 0x35c, 0x35d, 0x35e, 0x35f, 0x360, 0x361, 0x362, 0x360, 0x363, 0x364,
        ],
    ),
    (
        "temple",
        TEMPLE,
        15,
        true,
        &[
            0x57a, 0x57b, 0x57b, 0x57b, 0x57b, 0x57b, 0x57b, 0x57b, 0x57b, 0x57b, 0x57b, 0x57b,
            0x57b, 0x57b, 0x57c, 0x57e, 0x57f, 0x57f, 0x580, 0x57f, 0x57f, 0x581, 0x57b, 0x582,
            0x57f, 0x57f, 0x580, 0x57f, 0x57f, 0x583, 0x585, 0x586, 0x587, 0x585, 0x586, 0x587,
            0x588, 0x57f, 0x589, 0x586, 0x587, 0x585, 0x586, 0x587, 0x585, 0x58c, 0x58d, 0x58e,
            0x58c, 0x58d, 0x58e, 0x58c, 0x58f, 0x58c, 0x58d, 0x58e, 0x58c, 0x58d, 0x58e, 0x58c,
            0x591, 0x592, 0x593, 0x594, 0x592, 0x593, 0x591, 0x595, 0x591, 0x592, 0x593, 0x594,
            0x592, 0x593, 0x591, 0x591, 0x56d, 0x56d, 0x56d, 0x56d, 0x56d, 0x591, 0x595, 0x591,
            0x56d, 0x56d, 0x56d, 0x56d, 0x56d, 0x591, 0x599, 0x56d, 0x56d, 0x59a, 0x59a, 0x59a,
            0x591, 0x595, 0x591, 0x59a, 0x59a, 0x59a, 0x56d, 0x56d, 0x599, 0x590, 0x56d, 0x56d,
            0x59a, 0x56d, 0x56d, 0x5a1, 0x530, 0x5a1, 0x56d, 0x56d, 0x59a, 0x56d, 0x56d, 0x584,
            0x590, 0x56d, 0x56d, 0x59a, 0x56d, 0x56d, 0x599, 0x530, 0x599, 0x56d, 0x56d, 0x59a,
            0x56d, 0x56d, 0x584, 0x590, 0x56d, 0x56d, 0x59a, 0x56d, 0x56d, 0x56d, 0x56d, 0x56d,
            0x56d, 0x56d, 0x59a, 0x56d, 0x56d, 0x584, 0x590, 0x56d, 0x56d, 0x59a, 0x59a, 0x59a,
            0x59a, 0x59a, 0x59a, 0x59a, 0x59a, 0x59a, 0x56d, 0x56d, 0x584,
        ],
    ),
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

    fn colors(&self, name: &str, flash: usize, set: Option<usize>) -> Colors {
        let (entry, mut start) = if let Some((entry, start)) = name.split_once('/') {
            let number = |word: &str| word.parse().expect("a number");
            (number(entry), number(start))
        } else {
            let mut palettes = PALETTES.into_iter();
            let palette = palettes.find(|(palette, ..)| *palette == name);
            let (_, entry, start) = palette.expect("a palette of the list");
            (entry, start)
        };
        // The flames and lids that are the same everywhere stay as they are.
        if let Some(set) = set.filter(|_| entry == INDOORS && start >= SET_BYTES) {
            start = start - USUAL_SET * SET_BYTES + set * SET_BYTES;
        }
        let row = ROWS.iter().position(|&row| row == (entry, start));
        let (entry, start) = row.map_or((entry, start), |row| ROWS[row ^ flash]);
        let mut colors = Colors::default();
        let own = colors_of(&self.assets.bytes(entry)[start..]);
        for (color, own) in colors[1..].iter_mut().zip(own) {
            *color = own;
        }
        colors
    }

    /// Tiles with their colors, from the words of a recipe.
    fn tiles(&self, words: &str, flash: usize, set: Option<usize>) -> Vec<Dots> {
        let mut colors = Colors::default();
        let mut tiles = Vec::new();
        for word in words.split_whitespace() {
            let Some((sheet, rest)) = word.split_once('.') else {
                colors = self.colors(word, flash, set);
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
                let y = if flips.contains('y') {
                    SMALL - 1 - y
                } else {
                    y
                };
                std::array::from_fn(|x| {
                    let x = if flips.contains('x') {
                        SMALL - 1 - x
                    } else {
                        x
                    };
                    colors[usize::from(dots[y][x]) % COLORS]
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
        const NECK: usize = SMALL;
        let tiles = self.tiles(recipe.tiles, recipe.flash, recipe.set);
        let behind = self.tiles(recipe.behind, 0, recipe.set);
        let width = recipe.across * SMALL;
        let body = self.tiles(recipe.body, recipe.flash, recipe.set);
        let height = tiles.len() / recipe.across * SMALL + if body.is_empty() { 0 } else { NECK };
        let part = |tiles: &[Dots], x: usize, y: usize| {
            let tile = tiles.get(y / SMALL * recipe.across + x / SMALL);
            tile.map_or(NOTHING, |tile| tile[y % SMALL][x % SMALL])
        };
        let dot = |x: usize, y: usize| {
            let mut own = part(&tiles, x, y);
            if own == NOTHING && y >= NECK {
                own = part(&body, x, y - NECK);
            }
            if own != NOTHING || behind.is_empty() {
                return own;
            }
            let part = (y / SMALL % 2 * 2 + x / SMALL % 2) % behind.len();
            behind[part][y % SMALL][x % SMALL]
        };
        let rows = (0..height).flat_map(|y| {
            let row = (0..width).flat_map(|x| repeat_n(dot(x, y), recipe.scale));
            repeat_n(row.collect::<Vec<_>>(), recipe.scale).flatten()
        });
        Arc::new(Image::new(width * recipe.scale, rows.collect()))
    }

    /// One of the pictures of [`crate::poses::POSES`].
    ///
    /// # Panics
    /// Panics if the words are not as said there.
    #[must_use]
    pub fn pose(&self, words: &str, (width, height): (usize, usize), flash: usize) -> Arc<Image> {
        let mut dots = vec![NOTHING; width * height];
        let mut colors = Colors::default();
        for word in words.split_whitespace() {
            let Some((tile, place)) = word.split_once('@') else {
                colors = self.colors(word, flash, None);
                continue;
            };
            let number = |word: &str| word.parse::<usize>().expect("a number");
            let (kind, tile) = tile.split_at(1);
            let (sheet, tile) = tile.split_once('.').expect("a sheet and a tile");
            let first = tile.trim_end_matches(['x', 'y']);
            let flips = &tile[first.len()..];
            let (left, top) = place.split_once(',').expect("two numbers");
            let size = if kind == "S" { TILE_SIDE } else { SMALL };
            let sheet = self.sheet(Sheet::Sprite(number(sheet)));
            let turned = |at: usize, way: char| {
                if flips.contains(way) {
                    size - 1 - at
                } else {
                    at
                }
            };
            for dot in 0..size * size {
                let (x, y) = (turned(dot % size, 'x'), turned(dot / size, 'y'));
                let tile = sheet[number(first) + y / SMALL * IN_ROW + x / SMALL];
                let color = colors[usize::from(tile[y % SMALL][x % SMALL]) % COLORS];
                let (x, y) = (number(left) + dot % size, number(top) + dot / size);
                if color != NOTHING && x < width && y < height {
                    dots[y * width + x] = color;
                }
            }
        }
        Arc::new(Image::new(width, dots))
    }

    /// The small pictures that effects are made of, sixteen in a row: leaves,
    /// splashes, ripples, shadows, sparks and puffs.
    #[must_use]
    pub fn effects(&self) -> Image {
        const SHEETS: [usize; 4] = [0, 1, 6, 7];
        const ACROSS: usize = EFFECTS.0 / SMALL;
        /// The colors of some, and of all others up to each half.
        const SOME: [(Range<usize>, &str); 9] = [
            (0x20..0x40, "s7"),
            (0x6b..0x6e, "s7"),
            (0x7b..0x7e, "s7"),
            (0x46..0x49, "leaves"),
            (0x56..0x5a, "leaves"),
            // Tall grass around the feet.
            (0xc8..0xcc, "s0"),
            (0xb6..0xb7, "s6"),
            (0xea..0xec, "s6"),
            (0xfa..0xfc, "s6"),
        ];
        const HALVES: [&str; 2] = ["s3", "s2"];
        const HALF: usize = SHEETS.len() * SHEET_TILES / 2;
        let colors = |number: usize| {
            let some = SOME.iter().find(|(numbers, _)| numbers.contains(&number));
            some.map_or(HALVES[number / HALF], |(_, colors)| colors)
        };
        let tiles: Vec<_> = (0..ACROSS * EFFECTS.1 / SMALL)
            .map(|number| {
                let dots =
                    self.sheet(Sheet::Sprite(SHEETS[number / SHEET_TILES]))[number % SHEET_TILES];
                (dots, self.colors(colors(number), 0, None))
            })
            .collect();
        let dots = (0..EFFECTS.1).flat_map(|y| (0..EFFECTS.0).map(move |x| (x, y)));
        let dots = dots.map(|(x, y)| {
            let (tile, colors) = &tiles[y / SMALL * ACROSS + x / SMALL];
            colors[usize::from(tile[y % SMALL][x % SMALL]) % COLORS]
        });
        Image::new(EFFECTS.0, dots.collect())
    }

    /// The named picture, if the original has it outdoors.
    #[must_use]
    pub fn outdoors(&self, name: &str) -> Option<Arc<Image>> {
        const MOMENTS: usize = 3;
        /// How wide the edges of two roofs are.
        const TEMPLE: usize = 5;
        const CHAPEL: usize = 7;
        /// A border has one tile for each way in which some corners differ. In
        /// two of them, opposite corners do. Each is made of two others.
        const BORDER: usize = 14;
        const FALLING: usize = 9;
        const FALLING_HALVES: [usize; 2] = [1, 8];
        const RISING_HALVES: [usize; 2] = [2, 4];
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
            let image = self.large(theme, across, apart, blocks, moment);
            // Only one half of this one stands alone in the original.
            return Some(match group {
                "cave" => both_halves(&image),
                "temple" => with_curb(&with_eaves(&image, TEMPLE)),
                "chapel" => with_eaves(&image, CHAPEL),
                _ => image,
            });
        }
        let (_, theme, blocks) = BLOCKS.iter().find(|(own, ..)| *own == group)?;
        let block = |number: usize| self.block(*theme, blocks[number], 0);
        if blocks[number] != 0 {
            return Some(block(number));
        }
        // Two opposite corners: each half is from the picture with one.
        let first = number / BORDER * BORDER;
        let falls = number % BORDER + 1 == FALLING;
        let halves = if falls { FALLING_HALVES } else { RISING_HALVES };
        let halves = halves.map(|corners| block(first + corners - 1));
        let dots = (0..TILE_SIDE * TILE_SIDE).map(|dot| {
            let (x, y) = (dot % TILE_SIDE, dot / TILE_SIDE);
            let second = if falls { x + y >= TILE_SIDE } else { x < y };
            halves[usize::from(second)].row(y)[x]
        });
        Some(Arc::new(Image::new(TILE_SIDE, dots.collect())))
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
        let width = across * TILE_SIDE;
        let dots = (0..blocks.len() * TILE_SIDE * TILE_SIDE).map(|dot| {
            let (x, y) = (dot % width, dot / width);
            let color =
                images[y / TILE_SIDE * across + x / TILE_SIDE].row(y % TILE_SIDE)[x % TILE_SIDE];
            if apart && color == GROUND {
                NOTHING
            } else {
                color
            }
        });
        Arc::new(Image::new(width, dots.collect()))
    }

    /// One of the original's outdoor blocks: 16 by 16 dots. `moment` is one of
    /// the three pictures that moving tiles have.
    #[must_use]
    pub fn block(&self, theme: Theme, block: u16, moment: usize) -> Arc<Image> {
        const OUTDOORS: usize = 0x20;
        /// Tiles that move, and the sheets with their three pictures.
        const MOVING: std::ops::Range<usize> = 0x1c0..0x1e0;
        const MOVING_SHEET: u8 = 90;
        const SHEETS: usize = 8;
        /// Sheets from here to the last can be the land's own.
        const OWN: usize = 3;
        const LAST: usize = 7;
        /// The parts of the original's word for a tile: its number, its colors,
        /// and how it is turned.
        const NUMBER: u16 = 0x1ff;
        const ROW: u32 = 10;
        const TURNED_ACROSS: u16 = 0x4000;
        const TURNED_DOWN: u16 = 0x8000;
        let main = MAIN_TILESETS[OUTDOORS];
        let own = AUX_TILESETS[usize::from(theme.sheets)];
        let own = |part: usize| {
            let sheet = own[part];
            if sheet == 0 { main[OWN + part] } else { sheet }
        };
        let sheets: [u8; SHEETS] = std::array::from_fn(|part| match part {
            OWN..LAST => own(part - OWN),
            _ => main[part],
        });
        // These sheets use the second half of a row of colors.
        const SECOND_HALF: [bool; SHEETS] = [true, false, false, true, true, true, false, false];
        let quarters = self.pack.block(block).map(|word| {
            let mut tile = usize::from(word & NUMBER);
            let part = tile / SHEET_TILES;
            let mut sheet = sheets[part];
            if MOVING.contains(&tile) {
                tile = tile - MOVING.start + moment * MOVING.len();
                sheet = MOVING_SHEET + (tile / SHEET_TILES) as u8;
            }
            let dots = self.sheet(Sheet::Background(usize::from(sheet)))[tile % SHEET_TILES];
            let colors = self.land_colors(
                theme,
                usize::from(word >> ROW) % COLOR_ROWS,
                SECOND_HALF[part],
            );
            let turned = |at: usize, bit: u16| if word & bit != 0 { SMALL - 1 - at } else { at };
            std::array::from_fn::<Colors, SMALL, _>(|y| {
                std::array::from_fn(|x| {
                    let dot = dots[turned(y, TURNED_DOWN)][turned(x, TURNED_ACROSS)];
                    colors[usize::from(dot) % COLORS]
                })
            })
        });
        let dots = (0..TILE_SIDE * TILE_SIDE).map(|dot| {
            let (x, y) = (dot % TILE_SIDE, dot / TILE_SIDE);
            quarters[y / SMALL * 2 + x / SMALL][y % SMALL][x % SMALL]
        });
        Arc::new(Image::new(TILE_SIDE, dots.collect()))
    }

    /// Half a row of the colors that a land is shown with. The first is that
    /// of the ground.
    fn land_colors(&self, theme: Theme, row: usize, second: bool) -> Colors {
        const MAIN: usize = 87;
        const SETS: usize = 88;
        const LAST: usize = 89;
        const SET: usize = 3 * HALF_ROW;
        /// The rows of the main colors, and of each of the land's sets.
        const MAIN_ROWS: Range<usize> = 2..7;
        const LOW: Range<usize> = 2..5;
        const HIGH: Range<usize> = 5..8;
        let [low, high, last] = theme.colors;
        let (entry, start) = if second && LOW.contains(&row) {
            (SETS, low * SET + (row - LOW.start) * HALF_ROW)
        } else if second && HIGH.contains(&row) {
            (SETS, high * SET + (row - HIGH.start) * HALF_ROW)
        } else if !second && MAIN_ROWS.contains(&row) {
            (MAIN, (row - MAIN_ROWS.start) * HALF_ROW)
        } else {
            (LAST, last * HALF_ROW)
        };
        let mut colors = [GROUND; COLORS];
        let own = colors_of(&self.assets.bytes(entry)[start * 2..][..HALF_ROW * 2]);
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
        /// The first colors of the row are the sword's. The others are those of
        /// the shield.
        const STEEL: usize = 3;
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
            let color =
                usize::from(sword[y / SMALL * IN_ROW + x / SMALL][y % SMALL][x % SMALL]) % COLORS;
            match color {
                1..=STEEL => steel[color - 1],
                _ => NOTHING,
            }
        });
        Some(Hero {
            poses,
            sword: Image::new(SWORD.0, dots.collect()),
        })
    }
}

/// A picture whose right half is given.
fn both_halves(right: &Image) -> Arc<Image> {
    let rows = (0..right.height()).flat_map(|row| {
        let row = right.row(row);
        row.iter().rev().chain(row).copied()
    });
    Arc::new(Image::new(right.width() * 2, rows.collect()))
}

/// A building with an edge along the top of its roof, which goes on beyond the
/// picture in the original. It is the one on the left, turned, and so wide.
fn with_eaves(building: &Image, wide: usize) -> Arc<Image> {
    /// The row that the edge on the left is taken from.
    const PLAIN: usize = 20;
    const CUT: usize = 3;
    let width = building.width();
    let dots = (0..width * building.height()).map(|dot| {
        let (x, y) = (dot % width, dot / width);
        let side = x.min(width - 1 - x);
        match () {
            () if side + y < CUT => NOTHING,
            () if side + y == CUT => building.row(PLAIN)[0],
            () if y < wide && y <= side => building.row(PLAIN)[y],
            () => building.row(y)[x],
        }
    });
    Arc::new(Image::new(width, dots.collect()))
}

/// The temple with an edge around its terrace, which goes on in the original.
fn with_curb(temple: &Image) -> Arc<Image> {
    const TERRACE: usize = 112;
    const CURB: [Dot; 6] = [
        [40, 48, 40, 255],
        [148, 152, 104, 255],
        [226, 230, 184, 255],
        [206, 212, 160, 255],
        [148, 152, 104, 255],
        [96, 104, 72, 255],
    ];
    let (width, height) = (temple.width(), temple.height());
    let dots = (0..width * height).map(|dot| {
        let (x, y) = (dot % width, dot / width);
        let side = x.min(width - 1 - x);
        let edge = side.min(height - 1 - y);
        if y < TERRACE || side >= TILE_SIDE && edge >= CURB.len() {
            return temple.row(y)[x];
        }
        // Its last tiles on both sides are of what lies around it.
        let floor = temple.row(y)[if x < width / 2 {
            TILE_SIDE + x % TILE_SIDE
        } else {
            width - 2 * TILE_SIDE + x % TILE_SIDE
        }];
        CURB.get(edge).copied().unwrap_or(floor)
    });
    Arc::new(Image::new(width, dots.collect()))
}
const TILE_SIDE: usize = 2 * SMALL;
/// Dots across a small tile, and how many of them a row of a sheet has.
const SMALL: usize = 8;
const IN_ROW: usize = 16;
const SHEET_TILES: usize = 64;
/// Half a row of colors. The first is see-through, and not in the file.
const COLORS: usize = 8;
const HALF_ROW: usize = COLORS - 1;
const COLOR_ROWS: usize = 8;
type Colors = [Dot; COLORS];

/// The hero's sheet, from tiles in the original's format with 15 colors.
#[must_use]
pub fn poses(tiles: &[u8], colors: &[u8]) -> Option<Image> {
    /// Bytes of a tile. Its first two bits are in one half, the others in the
    /// other.
    const TILE: usize = 32;
    const HALF: usize = TILE / 2;
    const HERO: usize = 15;
    let (width, height) = POSES;
    if tiles.len() != width * height / 2 || colors.len() < 2 * HERO {
        return None;
    }
    let colors = colors_of(&colors[..2 * HERO]);
    let dot = |x: usize, y: usize| {
        let tile = &tiles[(y / SMALL * (width / SMALL) + x / SMALL) * TILE..][..TILE];
        let bit = |byte: usize| usize::from(tile[byte] >> (SMALL - 1 - x % SMALL) & 1);
        let row = y % SMALL * 2;
        let two = |row: usize| bit(row) | bit(row + 1) << 1;
        let color = two(row) | two(row + HALF) << 2;
        color.checked_sub(1).map_or(NOTHING, |color| colors[color])
    };
    let dots = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    Some(Image::new(width, dots.map(|(x, y)| dot(x, y)).collect()))
}
