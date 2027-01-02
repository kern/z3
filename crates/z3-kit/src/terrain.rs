//! Ground that flows from one kind into the next.
//!
//! A tile looks at its four corners. Where two kinds of ground meet in it, one
//! of fourteen pictures has the border run through it, straight, around a
//! corner or across. Large things such as trees and cliffs cover many tiles.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use z3_engine::drawing::artwork::Image;
use z3_engine::overworld::land::{Ground, Land, Tile, TileLook, TilePlace};

use crate::sheet::{picture, pictures};

/// Which corners of a tile have the second kind of ground: a bit each for the
/// top left, the top right, the bottom left and the bottom right.
pub type Corners = usize;
pub const ALL: Corners = 15;
/// The kind of a quarter that the hero can walk on.
const OPEN: u8 = 0;
const WALL: u8 = 1;

/// Asks each corner of a tile at some place.
pub fn corners((column, row): (i64, i64), is_second: impl Fn((i64, i64)) -> bool) -> Corners {
    let places = [(0, 0), (1, 0), (0, 1), (1, 1)];
    let bits = places.map(|(across, down)| is_second((column + across, row + down)));
    (0..4).map(|bit| usize::from(bits[bit]) << bit).sum()
}

/// Something larger than a tile: its size, and the first of its tiles.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub columns: i64,
    pub rows: i64,
    first: Tile,
}

impl Piece {
    /// The tile some way right of and below its corner.
    #[must_use]
    pub const fn tile(&self, (across, down): (i64, i64)) -> Option<Tile> {
        if across < 0 || down < 0 || across >= self.columns || down >= self.rows {
            return None;
        }
        Some(self.first + (down * self.columns + across) as u64)
    }
}

/// Collects how the tiles of a land look. A tile's number is its place here.
#[derive(Debug, Default)]
pub struct Looks {
    looks: Vec<TileLook>,
    names: BTreeMap<u64, Tile>,
    pieces: Vec<(String, Piece)>,
}

/// A number for a name that stays the same for good.
fn code(name: &str) -> u64 {
    let mix = |code: u64, byte: u8| (code ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
    name.bytes().fold(0xcbf2_9ce4_8422_2325, mix)
}

impl Looks {
    #[must_use]
    pub fn get(&self, tile: Tile) -> &TileLook {
        &self.looks[tile as usize]
    }

    /// Gives a tile the name that saved games know it by. Every tile that
    /// something turns into needs one.
    ///
    /// # Panics
    /// Panics if another tile has that name.
    pub fn call(&mut self, name: &str, tile: Tile) -> Tile {
        let other = self.names.insert(code(name), tile);
        assert!(other.is_none(), "two tiles are called {name}");
        tile
    }

    #[must_use]
    pub fn name(&self, tile: Tile) -> Option<u64> {
        let mut names = self.names.iter();
        names.find(|(_, own)| **own == tile).map(|(name, _)| *name)
    }

    #[must_use]
    pub fn named(&self, name: u64) -> Option<Tile> {
        self.names.get(&name).copied()
    }

    /// Adds a tile and returns its number.
    ///
    /// # Panics
    /// Panics if it turns into a tile without a name.
    pub fn add(&mut self, look: TileLook) -> Tile {
        let known = look.becomes.is_none_or(|tile| self.name(tile).is_some());
        assert!(known, "saved games need a name for what a tile turns into");
        self.looks.push(look);
        self.looks.len() as u64 - 1
    }

    /// Adds a tile that always looks the same.
    pub fn still(&mut self, ground: Ground, image: Arc<Image>) -> Tile {
        self.add(TileLook {
            ground,
            images: vec![image],
            ..TileLook::default()
        })
    }

    /// Adds a tile for each picture of a group.
    pub fn each<const COUNT: usize>(&mut self, ground: Ground, group: &str) -> [Tile; COUNT] {
        let images = pictures(group);
        std::array::from_fn(|number| self.still(ground, images[number].clone()))
    }

    /// Adds the fourteen tiles in which two kinds of ground meet, by their
    /// corners. `kinds` are the engine's numbers of both.
    pub fn border(&mut self, group: &str, first: usize, kinds: [u8; 2]) -> [Tile; ALL + 1] {
        let images = pictures(group);
        std::array::from_fn(|corners| {
            // These two are not borders.
            if corners == 0 || corners == ALL {
                return Tile::MAX;
            }
            let kind = |quarter: usize| kinds[corners >> quarter & 1];
            let ground = match kinds {
                [OPEN, OPEN] => Ground::Open,
                [WALL, WALL] => Ground::Wall,
                _ => Ground::Quarters(std::array::from_fn(kind)),
            };
            self.still(ground, images[first + corners - 1].clone())
        })
    }

    /// Adds something large, on top of `ground` where it is see-through.
    /// `solid` has a letter for each tile, `#` where it is in the way.
    pub fn piece(&mut self, name: &str, ground: &Image, solid: &[&str]) -> Piece {
        let mut moments = pictures(name);
        if moments.is_empty() {
            moments.push(picture(name));
        }
        self.piece_of(name, &moments, ground, solid)
    }

    /// The same with pictures that are not in the sheet.
    pub fn piece_of(
        &mut self,
        name: &str,
        moments: &[Arc<Image>],
        ground: &Image,
        solid: &[&str],
    ) -> Piece {
        let (columns, rows) = (solid[0].len(), solid.len());
        let first = self.looks.len() as u64;
        for (row, line) in solid.iter().enumerate() {
            for (column, letter) in line.bytes().enumerate() {
                let part = |image: &Arc<Image>| part(image, (column, row), (columns, rows), ground);
                let images = moments.iter().map(part).collect();
                self.add(TileLook {
                    ground: if letter == b'#' {
                        Ground::Wall
                    } else {
                        Ground::Open
                    },
                    images,
                    ..TileLook::default()
                });
            }
        }
        let piece = Piece {
            columns: columns as i64,
            rows: rows as i64,
            first,
        };
        self.pieces.push((name.to_owned(), piece));
        piece
    }

    /// Where something large is cut off, among some tiles across and down.
    #[must_use]
    pub fn cuts(&self, land: &dyn Land, [columns, rows]: [Range<i64>; 2]) -> Vec<TilePlace> {
        // The name of what a tile belongs to, and which part it is.
        let part_at = |place: TilePlace| {
            let tile = land.tile(place);
            let mut pieces = self.pieces.iter();
            pieces.find_map(|(name, piece)| {
                let part = tile.checked_sub(piece.first)? as i64;
                let part = (part % piece.columns, part / piece.columns);
                (part.1 < piece.rows).then_some((name, piece, part))
            })
        };
        let is_whole = |(column, row): TilePlace| {
            let Some((name, piece, part)) = part_at((column, row)) else {
                return true;
            };
            let mut parts = (0..piece.rows)
                .flat_map(|down| (0..piece.columns).map(move |across| (across, down)));
            parts.all(|other| {
                let place = (column - part.0 + other.0, row - part.1 + other.1);
                part_at(place).is_some_and(|(own, _, part)| own == name && part == other)
            })
        };
        let places = rows.flat_map(|row| columns.clone().map(move |column| (column, row)));
        places.filter(|place| !is_whole(*place)).collect()
    }
}

/// A tile's picture on top of another.
#[must_use]
pub fn over(image: &Arc<Image>, ground: &Image) -> Arc<Image> {
    part(image, (0, 0), (1, 1), ground)
}

/// One tile's part of a large picture, which may have any size.
fn part(
    image: &Image,
    (column, row): (usize, usize),
    (columns, rows): (usize, usize),
    ground: &Image,
) -> Arc<Image> {
    const SIZE: usize = 16;
    let dots = (0..SIZE * SIZE).map(|dot| {
        let (x, y) = (dot % SIZE, dot / SIZE);
        let across = (column * SIZE + x) * image.width() / (columns * SIZE);
        let down = (row * SIZE + y) * image.height() / (rows * SIZE);
        let below = ground.row(y)[x];
        let [red, green, blue, alpha] = image.row(down)[across];
        let mix = |own: u8, below: u8| {
            let alpha = u32::from(alpha);
            ((u32::from(own) * alpha + u32::from(below) * (255 - alpha)) / 255) as u8
        };
        [
            mix(red, below[0]),
            mix(green, below[1]),
            mix(blue, below[2]),
            255,
        ]
    });
    Arc::new(Image::new(SIZE, dots.collect()))
}
