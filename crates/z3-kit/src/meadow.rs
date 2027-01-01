//! Ground outdoors: grass with flowers, bare earth, bushes, and water that
//! gets deeper away from the shore.
//!
//! A land says how high each corner of a tile lies, [`BED`], [`SHOAL`] or
//! [`DRY`], and where the earth is bare. [`Meadow`] has the tiles for it.

use std::sync::Arc;

use z3_engine::drawing::artwork::Image;
use z3_engine::overworld::land::{Ground, Tile, TileLook, TilePlace};

use crate::art::{self, scatter};
use crate::sheet::{picture, pictures};
use crate::terrain::{ALL, Corners, Looks, corners};

/// How high a corner of a tile lies. No tile may have more than two of these.
pub type Level = u8;
pub const BED: Level = 0;
pub const SHOAL: Level = 1;
pub const DRY: Level = 2;

/// Whether the hero can go into water.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Water {
    Swim,
    /// All of it is in the way.
    Closed,
}

/// The numbers of the tiles.
#[derive(Debug)]
pub struct Meadow {
    pub grass: [Tile; 4],
    pub flowers: [Tile; 4],
    pub dirt: [Tile; 4],
    /// Between grass and bare earth, by the corners that are bare.
    pub path: [Tile; ALL + 1],
    pub bush: Tile,
    /// What is left of a bush.
    pub stubble: Tile,
    pub tall: Tile,
    pub mown: Tile,
    pub shallow: [Tile; 4],
    pub deep: Tile,
    pub ripples: [Tile; 2],
    /// Between grass and shallow water, by the corners that are water.
    pub bank: [Tile; ALL + 1],
    /// Between deep and shallow water, by the corners that are shallow.
    pub shoal: [Tile; ALL + 1],
}

/// One of four pictures of the same, for a number that nobody can guess.
const fn detail(chance: u64) -> usize {
    (chance / 128 % 4) as usize
}

impl Meadow {
    pub fn new(looks: &mut Looks, water: Water) -> Self {
        // The engine's numbers of the ground in a quarter of a tile.
        const OPEN: u8 = 0;
        const WALL: u8 = 1;
        const DEEP: u8 = 8;
        const SHALLOW: u8 = 9;
        let stubble = looks.still(Ground::Open, picture("stubble"));
        looks.call("stubble", stubble);
        let mown = looks.still(Ground::Open, picture("mown"));
        looks.call("mown", mown);
        let mut cut = |ground: Ground, name: &str, becomes: Tile| {
            looks.add(TileLook {
                ground,
                images: vec![picture(name)],
                becomes: Some(becomes),
                ..TileLook::default()
            })
        };
        let bush = cut(Ground::Bush, "bush", stubble);
        let tall = cut(Ground::TallGrass, "tall", mown);
        let (deep, shallow, bank, shoal) = match water {
            Water::Swim => (
                Ground::DeepWater,
                Ground::ShallowWater,
                [OPEN, SHALLOW],
                [DEEP, SHALLOW],
            ),
            Water::Closed => (Ground::Wall, Ground::Wall, [WALL; 2], [WALL; 2]),
        };
        let waves = pictures("ripples");
        Self {
            grass: looks.each(Ground::Open, "grass"),
            flowers: looks.each(Ground::Open, "flowers"),
            dirt: looks.each(Ground::Open, "sand"),
            path: looks.border("path", 0, [OPEN; 2]),
            bush,
            stubble,
            tall,
            mown,
            shallow: looks.each(shallow, "shallow"),
            deep: looks.still(deep, picture("deep")),
            ripples: [0, 3].map(|first| {
                looks.add(TileLook {
                    ground: deep,
                    images: waves[first..first + 3].to_vec(),
                    ..TileLook::default()
                })
            }),
            bank: looks.border("bank", 0, bank),
            shoal: looks.border("shoal", 0, shoal),
        }
    }

    /// Every tile with water in it.
    #[must_use]
    pub fn water(&self) -> Vec<Tile> {
        let borders = self.bank.iter().chain(&self.shoal);
        let mut all = vec![self.deep];
        all.extend(self.shallow);
        all.extend(self.ripples);
        all.extend(borders.filter(|tile| **tile != Tile::MAX));
        all
    }

    /// The tile of a place, unless all of it is dry.
    pub fn water_tile(
        &self,
        place: TilePlace,
        chance: u64,
        level: impl Fn(TilePlace) -> Level,
    ) -> Option<Tile> {
        let dry = corners(place, |corner| level(corner) == DRY);
        let wet = corners(place, |corner| level(corner) > BED);
        Some(match (dry, wet) {
            (ALL, _) => return None,
            (0, 0) => match chance % 100 {
                wave @ 0..8 => self.ripples[usize::from(wave < 3)],
                _ => self.deep,
            },
            (0, ALL) if chance.is_multiple_of(5) => self.shallow[detail(chance)],
            (0, ALL) => self.shallow[0],
            (0, _) => self.shoal[wet],
            // The border is between grass and the water in the other corners.
            _ => self.bank[ALL - dry],
        })
    }

    /// The tile where some corners are bare earth, unless none is.
    #[must_use]
    pub fn earth_tile(&self, bare: Corners, chance: u64) -> Option<Tile> {
        match bare {
            0 => None,
            ALL if chance.is_multiple_of(3) => Some(self.dirt[detail(chance)]),
            ALL => Some(self.dirt[0]),
            mixed => Some(self.path[mixed]),
        }
    }

    /// Grass, with flowers in beds. With a `rock`, one lies there at times.
    #[must_use]
    pub fn lawn(&self, (column, row): TilePlace, chance: u64, rock: Option<Tile>) -> Tile {
        let bed = scatter(column.div_euclid(4), row.div_euclid(3) + 90_000).is_multiple_of(6);
        let first = if rock.is_some() { 2 } else { 0 };
        match (chance % 100, rock) {
            (0..45, _) if bed => self.flowers[detail(chance)],
            (0..2, Some(rock)) => rock,
            (roll, _) if roll < 12 + first => self.grass[detail(chance)],
            _ => self.grass[0],
        }
    }
}

/// Whether a bush grows here: in twos and threes in `often` of 100 places, and
/// now and then one alone.
#[must_use]
pub fn has_bush((column, row): TilePlace, often: u64) -> bool {
    let chance = scatter(column.div_euclid(3), row.div_euclid(2) + 40_000) % 100;
    let single = scatter(column, row + 70_000) % 100;
    chance < often && single < 75 || single < 2
}

/// All places up to some steps away, also across.
pub fn near((column, row): TilePlace, reach: i64) -> impl Iterator<Item = TilePlace> {
    let rows = row - reach..=row + reach;
    rows.flat_map(move |row| (column - reach..=column + reach).map(move |column| (column, row)))
}

/// All places of a rectangle.
pub fn places_in(
    (left, top): TilePlace,
    (columns, rows): (i64, i64),
) -> impl Iterator<Item = TilePlace> {
    (top..top + rows).flat_map(move |row| (left..left + columns).map(move |column| (column, row)))
}

/// A bush full of thorns, on grass.
#[must_use]
pub fn thorns(bush: &Image, grass: &Image) -> Arc<Image> {
    art::paint(16, 16, |x, y| {
        let (own, below) = (bush.row(y as usize), grass.row(y as usize));
        let (own, below) = (own[x as usize], below[x as usize]);
        let [red, green, blue, _] = own;
        let light = (u16::from(red) + u16::from(green) + u16::from(blue)) / 3;
        let spike = (x * 5 + y * 3) % 8 == 0 && (x + y) % 3 != 0;
        if own == below {
            below
        } else if spike {
            [236, 214, 190, 255]
        } else {
            [
                (light + 50).min(255) as u8,
                (light / 2) as u8,
                (light * 2 / 3) as u8,
                255,
            ]
        }
    })
}
