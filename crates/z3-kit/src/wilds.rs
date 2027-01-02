//! An endless land made up from its places' numbers: hills that are islands in
//! a sea, worn paths, woods, large things that stand around, and those who live
//! there.
//!
//! Nothing is kept of it but what was looked at last, so it may go on for
//! billions of tiles. A quest says in a [`Nature`] what there is, and the same
//! [seed](Chance) always makes the same land.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Mutex, PoisonError};

use z3_engine::drawing::artwork::Image;
use z3_engine::overworld::land::{Ground, Inhabitant, Land, TILE_SIZE, Tile, TileLook, TilePlace};

use crate::dice::Chance;
use crate::meadow::{BED, DRY, Level, Meadow, SHOAL, Water, has_bush, near};
use crate::sheet::picture;
use crate::terrain::{ALL, Looks, Piece, corners};

/// Something large and how it is placed: 1 in `rare` cells of the land has it.
#[derive(Clone, Copy, Debug)]
pub struct Landmark {
    /// The name of its picture.
    pub name: &'static str,
    /// A letter for each of its tiles, `#` where it is in the way.
    pub solid: &'static [&'static str],
    pub rare: u64,
}

/// Where someone likes to live. All of it can be walked on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Home {
    /// Not far from shallow water.
    Shore,
    /// On bare earth.
    Earth,
    Grass,
}

/// Those who live all over the land, and come back after they were beaten.
#[derive(Clone, Copy, Debug)]
pub struct Resident {
    /// Their place in the cast.
    pub kind: u8,
    /// A square of so many tiles has room for one.
    pub apart: i64,
    /// Any of these will do.
    pub homes: &'static [Home],
}

/// Things to find that lie one after the other, each some way from the last.
#[derive(Clone, Copy, Debug)]
pub struct Trail {
    /// Their place in the cast. Their own numbers count from 0.
    pub kind: u8,
    pub count: u64,
}

/// What there is on an endless land.
#[derive(Clone, Copy, Debug)]
pub struct Nature {
    /// Where the hero begins, on an island.
    pub start: TilePlace,
    /// What stands on grass.
    pub landmarks: &'static [Landmark],
    /// What lies in deep water, far from every shore.
    pub islands: &'static [Landmark],
    pub residents: &'static [Resident],
    pub trail: Option<Trail>,
}

/// Landmarks have cells of so many tiles, at most one in each.
const CELL: i64 = 9;
const ISLAND_CELL: i64 = 26;
/// So many spots in a cell are tried.
const TRIES: i64 = 6;

/// So many columns and rows of tiles are kept.
const KNOWN: i64 = 256;

/// What stands in a cell: where its corner is, and what.
type Standing = Option<(TilePlace, Piece)>;

#[derive(Debug)]
pub struct Wilds {
    nature: &'static Nature,
    chance: Chance,
    looks: Looks,
    meadow: Meadow,
    tufts: [Tile; 4],
    rock: Tile,
    landmarks: Vec<Piece>,
    islands: Vec<Piece>,
    trail: Vec<TilePlace>,
    /// Cells that were looked at before.
    cells: [Mutex<HashMap<TilePlace, Standing>>; 2],
    /// Tiles that were looked at last, each at the remainders of its place.
    known: Mutex<Vec<Option<(TilePlace, Tile)>>>,
}

fn pieces(looks: &mut Looks, landmarks: &[Landmark], ground: &Image) -> Vec<Piece> {
    let piece = |landmark: &Landmark| looks.piece(landmark.name, ground, landmark.solid);
    landmarks.iter().map(piece).collect()
}

fn cell_of((column, row): TilePlace, size: i64) -> TilePlace {
    (column.div_euclid(size), row.div_euclid(size))
}

impl Wilds {
    /// # Panics
    /// Panics if there is no bare ground for the trail.
    #[must_use]
    pub fn new(nature: &'static Nature, seed: u64) -> Self {
        let mut looks = Looks::default();
        let grass = picture("grass-1");
        let mut wilds = Self {
            nature,
            chance: Chance::new(seed),
            meadow: Meadow::new(&mut looks, Water::Swim),
            tufts: looks.each(Ground::Open, "tuft"),
            rock: looks.still(Ground::Wall, picture("rock")),
            landmarks: pieces(&mut looks, nature.landmarks, &grass),
            islands: pieces(&mut looks, nature.islands, &grass),
            looks,
            trail: Vec::new(),
            cells: Default::default(),
            known: Mutex::new(vec![None; (KNOWN * KNOWN) as usize]),
        };
        if let Some(trail) = nature.trail {
            wilds.trail = wilds.trail_places(trail.count);
        }
        wilds
    }

    #[must_use]
    pub const fn looks(&self) -> &Looks {
        &self.looks
    }

    /// Everything on the trail.
    #[must_use]
    pub fn on_trail(&self) -> Vec<Inhabitant> {
        let kind = self.nature.trail.map_or(0, |trail| trail.kind);
        let all = (0..).zip(&self.trail);
        all.map(|(number, &place)| inhabitant(number, kind, place, false))
            .collect()
    }

    /// Each lies some way from the one before, on bare ground.
    fn trail_places(&self, count: u64) -> Vec<TilePlace> {
        let mut places = vec![self.nature.start];
        for number in 0..count as i64 {
            let from = places[places.len() - 1];
            let turn = self.chance.at(number, 3) % 628;
            let away = 24.0 + (self.chance.at(number, 4) % 10) as f64;
            let (down, across) = (turn as f64 / 100.0).sin_cos();
            let middle = (
                from.0 + (across * away) as i64,
                from.1 + (down * away) as i64,
            );
            let mut near = (0..60).flat_map(|reach| near(middle, reach));
            let place = near.find(|&place| self.is_dirt_tile(place) && !places.contains(&place));
            places.push(place.expect("there is bare ground on every island"));
        }
        places.split_off(1)
    }

    fn lives_well(&self, home: Home, place: TilePlace) -> bool {
        let ground = |place| self.look(self.tile(place)).ground;
        match home {
            Home::Shore => near(place, 4).any(|near| ground(near) == Ground::ShallowWater),
            Home::Earth => self.is_dirt_tile(place),
            Home::Grass => self.is_grass(place),
        }
    }

    /// Those of one kind who live on some tiles.
    fn residents(&self, number: i64, [columns, rows]: &[Range<i64>; 2]) -> Vec<Inhabitant> {
        /// Who returns has a number with this bit, and things to find do not.
        const RETURNS: u64 = 1 << 63;
        /// The hero starts in peace.
        const PEACE: u64 = 6;
        let Resident { kind, apart, homes } = self.nature.residents[number as usize];
        let squares =
            |tiles: &Range<i64>| tiles.start.div_euclid(apart)..=tiles.end.div_euclid(apart);
        let all = squares(rows).flat_map(|row| squares(columns).map(move |column| (column, row)));
        all.filter_map(|(column, row)| {
            let spot = self.chance.at(column + number * 1_000_003, row);
            let place = (
                column * apart + (spot % apart as u64) as i64,
                row * apart + (spot / 16 % apart as u64) as i64,
            );
            let is_here = columns.contains(&place.0)
                && rows.contains(&place.1)
                && self.steps_away(place) > PEACE
                && self.look(self.tile(place)).ground == Ground::Open
                && homes.iter().any(|&home| self.lives_well(home, place));
            is_here.then(|| inhabitant(spot | RETURNS, kind, place, true))
        })
        .collect()
    }

    fn steps_away(&self, place: TilePlace) -> u64 {
        let start = self.nature.start;
        place.0.abs_diff(start.0).max(place.1.abs_diff(start.1))
    }

    fn own_level(&self, corner: TilePlace) -> Level {
        // The hero starts on an island.
        let home = (0.3 - self.steps_away(corner) as f64 * 0.03).max(0.0);
        let height = self.chance.hills(corner, 15, 0) * 0.75
            + self.chance.hills(corner, 6, 77) * 0.25
            + home;
        match height {
            ..0.42 => BED,
            ..0.5 => SHOAL,
            _ => DRY,
        }
    }

    /// The level at a tile's top left corner. No tile has more than two.
    fn level(&self, corner: TilePlace) -> Level {
        let own = self.own_level(corner);
        if own < DRY {
            return own;
        }
        let deep_near = near(corner, 1).any(|near| self.own_level(near) == BED);
        if deep_near { SHOAL } else { DRY }
    }

    /// Whether the grass is worn off at a tile's corner. Never next to water.
    fn is_dirt(&self, corner: TilePlace) -> bool {
        let worn =
            self.chance.hills(corner, 9, 500) * 0.7 + self.chance.hills(corner, 4, 900) * 0.3;
        let home = self.steps_away(corner) <= 2;
        (home || worn > 0.6) && near(corner, 1).all(|near| self.level(near) == DRY)
    }

    fn is_grass(&self, place: TilePlace) -> bool {
        corners(place, |corner| self.level(corner) == DRY) == ALL
            && corners(place, |corner| self.is_dirt(corner)) == 0
    }

    fn is_dirt_tile(&self, place: TilePlace) -> bool {
        corners(place, |corner| self.is_dirt(corner)) == ALL
    }

    fn is_tall(&self, place: TilePlace) -> bool {
        self.chance.hills(place, 8, 3000) > 0.62
            && self.steps_away(place) > 5
            && self.is_grass(place)
    }

    /// The tile of something large, if some is here.
    fn landmark(&self, place: TilePlace, island: bool) -> Option<Tile> {
        let size = if island { ISLAND_CELL } else { CELL };
        let cell = cell_of(place, size);
        let mut cells = self.cells[usize::from(island)]
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let standing = cells
            .entry(cell)
            .or_insert_with(|| self.standing(cell, size, island));
        let ((column, row), piece) = (*standing)?;
        piece.tile((place.0 - column, place.1 - row))
    }

    /// What stands in a cell. It needs room and the right ground around it.
    fn standing(&self, cell: TilePlace, size: i64, island: bool) -> Standing {
        let (kinds, pieces) = if island {
            (self.nature.islands, &self.islands)
        } else {
            (self.nature.landmarks, &self.landmarks)
        };
        let fits = |place: TilePlace| {
            if island {
                corners(place, |corner| self.level(corner) == BED) == ALL
            } else {
                self.is_grass(place) && self.steps_away(place) > 4
            }
        };
        (0..)
            .zip(kinds.iter().zip(pieces))
            .find_map(|(number, (kind, piece))| {
                let chance = self.chance.at(cell.0 + number * 1000, cell.1 - 9000);
                if !chance.is_multiple_of(kind.rare) {
                    return None;
                }
                let spots = (0..TRIES).map(|attempt| {
                    let chance = self
                        .chance
                        .at(cell.0 * TRIES + attempt, cell.1 + number * 700);
                    let within = |chance: u64, room: i64| (chance % room.max(1) as u64) as i64;
                    (
                        cell.0 * size + 1 + within(chance / 64, size - piece.columns - 1),
                        cell.1 * size + 1 + within(chance / 4096, size - piece.rows - 1),
                    )
                });
                let mut free = spots.filter(|corner| {
                    let mut tiles = (0..piece.rows)
                        .flat_map(|down| (0..piece.columns).map(move |across| (across, down)));
                    tiles.all(|(across, down)| fits((corner.0 + across, corner.1 + down)))
                });
                free.next().map(|corner| (corner, *piece))
            })
    }

    /// Tall grass leaves some room around trees and stones.
    fn has_tall(&self, place: TilePlace) -> bool {
        self.is_tall(place) && !near(place, 1).any(|near| self.landmark(near, false).is_some())
    }

    fn grass_tile(&self, place: TilePlace) -> Tile {
        let meadow = &self.meadow;
        if let Some(tile) = self.landmark(place, false) {
            return tile;
        }
        if self.steps_away(place) > 3 && has_bush(place, 9) {
            return meadow.bush;
        }
        if self.has_tall(place) {
            return meadow.tall;
        }
        // Tall grass on two sides reaches into the corner between them.
        let (column, row) = place;
        let tall = [(0, -1), (0, 1), (-1, 0), (1, 0)]
            .map(|(across, down)| self.has_tall((column + across, row + down)));
        let sides = [(0, 2), (0, 3), (1, 2), (1, 3)];
        if let Some(corner) = sides
            .iter()
            .position(|&(one, other)| tall[one] && tall[other])
        {
            return self.tufts[corner];
        }
        let rock = if self.steps_away(place) > 3 {
            self.rock
        } else {
            meadow.grass[0]
        };
        meadow.lawn(place, self.chance.at(column, row), Some(rock))
    }

    fn new_tile(&self, place: TilePlace) -> Tile {
        let meadow = &self.meadow;
        let chance = self.chance.at(place.1, place.0);
        if self.level(place) == BED
            && let Some(tile) = self.landmark(place, true)
        {
            return tile;
        }
        meadow
            .water_tile(place, chance, |corner| self.level(corner))
            .or_else(|| meadow.earth_tile(corners(place, |corner| self.is_dirt(corner)), chance))
            .unwrap_or_else(|| self.grass_tile(place))
    }
}

impl Land for Wilds {
    fn tile(&self, place: TilePlace) -> Tile {
        let cell = place.1.rem_euclid(KNOWN) * KNOWN + place.0.rem_euclid(KNOWN);
        let lock = || self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let known = lock()[cell as usize];
        if let Some((_, tile)) = known.filter(|known| known.0 == place) {
            return tile;
        }
        let tile = self.new_tile(place);
        lock()[cell as usize] = Some((place, tile));
        tile
    }

    fn look(&self, tile: Tile) -> &TileLook {
        self.looks.get(tile)
    }
    fn name(&self, tile: Tile) -> Option<u64> {
        self.looks.name(tile)
    }
    fn named(&self, name: u64) -> Option<Tile> {
        self.looks.named(name)
    }

    fn inhabitants(&self, tiles: [Range<i64>; 2]) -> Vec<Inhabitant> {
        let is_within = |one: &Inhabitant| {
            let (x, y) = one.place;
            tiles[0].contains(&(x / TILE_SIZE)) && tiles[1].contains(&(y / TILE_SIZE))
        };
        let mut all = self.on_trail();
        all.retain(is_within);
        for number in 0..self.nature.residents.len() {
            all.extend(self.residents(number as i64, &tiles));
        }
        all
    }
}

fn inhabitant(number: u64, kind: u8, (column, row): TilePlace, returns: bool) -> Inhabitant {
    Inhabitant {
        number,
        kind,
        place: (column * TILE_SIZE, row * TILE_SIZE),
        returns,
    }
}
