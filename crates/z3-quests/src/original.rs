//! Where the pictures are in the asset file extracted from the original.
//!
//! Only places and numbers are here. The pictures stay in the player's file.

use std::iter::repeat_n;
use std::sync::Arc;

use z3_engine::artwork::Image;
use z3_engine::assets::RuntimeAssets;
use z3_engine::content::{ContentPack, Sheet, Tile};

use crate::sheet::{Hero, POSES, SWORD, colors_of, is_empty};

/// Seven colors in a row: their name below, the entry and the first byte.
const PALETTES: [(&str, usize, usize); 22] = [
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
];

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
}

const fn tile(tiles: &'static str) -> Recipe {
    Recipe {
        behind: "",
        tiles,
        body: "",
        across: 2,
        scale: 1,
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
const SAND: &str = "sand b5.35";
const FLOOR: &str = "hall b8.46 b8.47 b8.62 b8.63";

/// How the named picture is made, if the original has one.
#[must_use]
pub fn recipe(name: &str) -> Option<Recipe> {
    let recipe = match name {
        "grass-1" | "grass-2" => tile("grass b5.35 b5.35 b5.35 b5.35"),
        "grass-3" => on(GRASS, "leaf b62.44 b62.44x b62.44y b62.44xy"),
        "grass-4" => on(GRASS, "leaf b62.12 b62.13 b62.28 b62.29"),
        "flowers-1" => on(GRASS, "flower b90.59 grass b60.11x b60.11 flower b90.59"),
        "flowers-2" => on(GRASS, "flower b91.27 grass b60.11x b60.11 flower b91.27"),
        "flowers-3" => on(GRASS, "flower b90.27 grass b5.35 b60.11 b60.11x"),
        "flowers-4" => on(GRASS, "flower b91.27 grass b5.35 b60.11 b60.11x"),
        "bush" => on(GRASS, "leaf b62.0 b62.0x b62.16 b62.16x"),
        "stubble" => on(GRASS, "leaf b62.15 b62.15x b62.31 b62.31x"),
        "tree" => on(GRASS, "tree b83.36 b83.36x b83.53 b83.53x"),
        "rock" => on(SAND, "flower b62.34 b62.34x b62.50 b62.50x"),
        "sand-1" | "sand-2" | "sand-3" | "sand-4" => tile("sand b5.35 b5.35 b5.35 b5.35"),
        "deep-1" | "deep-2" | "deep-3" | "deep-4" | "ripples-4" | "pond-4" => {
            tile("water b14.45 b14.45 b14.45 b14.45")
        }
        "ripples-1" | "pond-1" => tile("water b14.45 b90.5 b14.45 b14.45"),
        "ripples-2" | "pond-2" => tile("water b14.45 b90.37 b14.45 b14.45"),
        "ripples-3" | "pond-3" => tile("water b14.45 b91.5 b14.45 b14.45"),
        "shallow-1" | "shallow-4" => tile("water b90.23 b5.35 b5.35 b90.23"),
        "shallow-2" => tile("water b90.55 b5.35 b5.35 b90.55"),
        "shallow-3" => tile("water b91.23 b5.35 b5.35 b91.23"),
        "hedge" => on(GRASS, "hedge b77.33 b77.33 b77.49 b77.49"),
        "gate" => on(GRASS, "tree b83.6 b83.7 b83.56 b83.57"),
        "floor" => tile(FLOOR),
        "wall" => tile("brick b16.18 b16.24 b16.18 b16.25"),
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
        _ => return None,
    };
    Some(recipe)
}

/// The pictures in an asset file.
pub struct Original<'a> {
    pack: ContentPack,
    assets: RuntimeAssets<'a>,
}

impl<'a> Original<'a> {
    /// # Errors
    /// Says why this is not an asset file extracted from the original.
    pub fn new(file: &'a [u8]) -> Result<Self, String> {
        let wrong = |error| format!("not an extracted asset file: {error}");
        Ok(Self {
            pack: ContentPack::new(file).map_err(wrong)?,
            assets: RuntimeAssets::parse(file).map_err(wrong)?,
        })
    }

    fn colors(&self, name: &str) -> [[u8; 4]; 8] {
        let (_, entry, start) = PALETTES
            .into_iter()
            .find(|(palette, ..)| *palette == name)
            .expect("a palette of the list");
        let mut colors = [[0; 4]; 8];
        let own = colors_of(&self.assets.bytes(entry)[start..]);
        for (color, own) in colors[1..].iter_mut().zip(own) {
            *color = own;
        }
        colors
    }

    /// Tiles with their colors, from the words of a recipe.
    fn tiles(&self, words: &str) -> Vec<Dots> {
        let mut colors = [[0; 4]; 8];
        let mut tiles = Vec::new();
        for word in words.split_whitespace() {
            let Some((sheet, rest)) = word.split_once('.') else {
                colors = self.colors(word);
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
            let dots: Tile = self.pack.sheet(sheet)[number.parse::<usize>().expect("a tile")];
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
        let tiles = self.tiles(recipe.tiles);
        let behind = self.tiles(recipe.behind);
        let width = recipe.across * 8;
        let body = self.tiles(recipe.body);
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
        let sword = self.pack.sheet(SWORD_SHEET);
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
