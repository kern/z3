//! An endless land made up from its places' numbers: hills that are islands in
//! a sea, worn paths, woods, large things that stand around, and those who live
//! there.
//!
//! Nothing is kept of it but what was looked at last, so it may go on for
//! billions of tiles. A quest says in a [`Nature`] what there is, and the same
//! [seed](Chance) always makes the same land.

mod seen;
mod stock;

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::sync::{Arc, Mutex, PoisonError};

use z3_engine::drawing::artwork::Image;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Ground, Inhabitant, Land, TILE_SIZE, Tile, TileLook, TilePlace};

use crate::adventure::Region;
use crate::art::Color;
use crate::blocks::{Block, BlockTiles};
use crate::dice::{Chance, Dice};
use crate::dungeon::{Customs, Works};
use crate::gear::{Field, Fuel};
use crate::meadow::{BED, DRY, Level, Meadow, SHOAL, Water, has_bush, near};
use crate::places::{self, Place, Sites, Supplies};
use crate::sheet::{picture, pictures};
use crate::soils::{Soil, Soils, cut_out, dyed};
use crate::stage;
use crate::terrain::{ALL, Looks, Piece, corners, over};
use crate::worlds::{self, Plot};

use stock::BuildTiles;
pub use stock::{Build, Source};

/// Something large and how it is placed: 1 in `rare` cells of the land has it.
#[derive(Clone, Copy, Debug)]
pub struct Landmark {
    /// The name of its picture.
    pub name: &'static str,
    /// A letter for each of its tiles, `#` where it is in the way.
    pub solid: &'static [&'static str],
    pub rare: u64,
    /// A color laid over the picture.
    pub color: Option<Color>,
}

/// Something as large as a tile that grows or lies here and there.
#[derive(Clone, Copy, Debug)]
pub struct Plant {
    /// The name of its picture, which may show grass around it.
    pub name: &'static str,
    pub color: Option<Color>,
    pub ground: Ground,
    /// It is on so many of 1000 tiles.
    pub often: u64,
}

/// [`Plant::often`] counts in these.
const PLANT_PARTS: u64 = 1000;

/// Where a biome is, each from 0 to 1. Most places are near 0.5.
#[derive(Clone, Copy, Debug)]
pub struct Climate {
    pub warm: [f64; 2],
    pub wet: [f64; 2],
    pub high: [f64; 2],
}

/// Hills and valleys of a size. Each `layer` has others.
#[derive(Clone, Copy, Debug)]
pub struct Wave {
    /// Tiles from one to the next.
    pub size: i64,
    pub layer: i64,
    /// How much they count.
    pub part: f64,
}

/// Places where some waves are high.
#[derive(Clone, Copy, Debug)]
pub struct Patches {
    pub waves: &'static [Wave],
    pub above: f64,
}

/// The heights of an endless land, and what lies on them. The numbers are
/// tiles, or parts from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Lie {
    /// The height of the land. More in all than 1 makes more land.
    pub relief: &'static [Wave],
    /// Water is below these heights.
    pub deep: f64,
    pub shallow: f64,
    /// How much higher the land is where the hero starts, and how much of it
    /// each tile away takes.
    pub home_rise: f64,
    pub home_slope: f64,
    /// Where the grass is worn off.
    pub worn: Patches,
    pub tall_grass: Patches,
    /// Where rocks are, in biomes that have them.
    pub crags: Patches,
    /// Bushes are in so many of 100 places.
    pub bushes: u64,
    /// Which biome is where.
    pub warmth: &'static [Wave],
    pub wetness: &'static [Wave],
    pub height: &'static [Wave],
    /// The first biome reaches so far around the start, and its edge so much
    /// farther in places.
    pub home_biome: f64,
    pub home_edge: Wave,
    /// A square of so many tiles has room for one landmark, or for an island.
    pub room: i64,
    pub island_room: i64,
}

/// How close to the start something may be, in tiles. Nearer, all is open.
#[derive(Clone, Copy, Debug)]
pub struct Clearing {
    pub earth: u64,
    pub plants: u64,
    pub landmarks: u64,
    pub tall_grass: u64,
    pub residents: u64,
}

/// What a part of an endless land is like.
#[derive(Clone, Copy, Debug)]
pub struct Biome {
    pub name: &'static str,
    pub song: u64,
    pub soil: Soil,
    pub climate: Climate,
    pub landmarks: &'static [Landmark],
    pub plants: &'static [Plant],
    /// Rocks that are in the way, with gaps and caves between them.
    pub crags: Option<Block>,
}

/// Where someone likes to live. All of it can be walked on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Home {
    /// Not far from shallow water.
    Shore,
    /// On bare earth.
    Earth,
    Grass,
    /// Anywhere in the biome with this name.
    In(&'static str),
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
    /// The fewest tiles from one to the next, and how many more there may be.
    pub away: u64,
    pub more: u64,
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
    pub lie: Lie,
    pub clearing: Clearing,
    /// The first that fits is taken. A land without any is all meadow; that is
    /// also the first here, around the start. Its landmarks are those above.
    pub biomes: &'static [Biome],
    /// What someone built there.
    pub sites: Sites,
    /// What the hero can build there.
    pub builds: &'static [Build],
}

/// The parts of the numbers by chance that a cell's many choices are made of.
/// Each is used for one of them only.
mod choices {
    /// A landmark's kinds look at places so far apart.
    pub const KIND: i64 = 1000;
    pub const KIND_ROW: i64 = 9000;
    pub const SPOT_ROW: i64 = 700;
    /// What is left of a number after the choice of a column, and of a row.
    pub const COLUMN: u64 = 64;
    pub const ROW: u64 = 4096;
    /// Each kind of resident looks at places so far from the last.
    pub const RESIDENT: i64 = 1_000_003;
    pub const RESIDENT_ROW: u64 = 16;
    pub const PLANT: u64 = 1024;
    /// The rows for the ways of a trail, and for how far they go.
    pub const TRAIL_WAY: i64 = 3;
    pub const TRAIL_LENGTH: i64 = 4;
    /// The columns for the places on the land, and for what is below them.
    pub const PLACE: i64 = 50_000_017;
    pub const BELOW: i64 = 60_000_011;
}

/// What a biome has on a land.
#[derive(Debug)]
struct Kinds {
    landmarks: Vec<Piece>,
    plants: Vec<Tile>,
    crags: Option<BlockTiles>,
    supplies: Supplies,
}

/// A tile has so many.
const CORNERS: usize = 4;

/// So many spots in a cell are tried.
const TRIES: i64 = 6;

/// So many columns and rows of tiles are kept.
const KNOWN: i64 = 256;

/// What stands in a cell: where its corner is, what, and the name of its
/// picture.
type Standing = Option<(TilePlace, Piece, &'static str)>;

#[derive(Debug)]
pub struct Wilds {
    nature: &'static Nature,
    seed: u64,
    chance: Chance,
    looks: Looks,
    meadow: Meadow,
    tufts: [Tile; CORNERS],
    rock: Tile,
    landmarks: Vec<Piece>,
    islands: Vec<Piece>,
    trail: Vec<TilePlace>,
    soils: Option<Soils>,
    kinds: Vec<Kinds>,
    walls: BTreeMap<&'static str, BlockTiles>,
    builds: Vec<BuildTiles>,
    /// What stops walkers but not what flies, and what burns.
    low: Vec<Tile>,
    burns: [Fuel; 2],
    /// What was built on the plots that were looked at before.
    places: Mutex<HashMap<Plot, Option<Arc<Place>>>>,
    /// Cells that were looked at before.
    cells: [Mutex<HashMap<TilePlace, Standing>>; 2],
    /// Squares of the map that were drawn before.
    charts: Mutex<HashMap<TilePlace, seen::Chart>>,
    /// Tiles that were looked at last, each at the remainders of its place.
    known: Mutex<Vec<Option<(TilePlace, Tile)>>>,
}

fn pieces(looks: &mut Looks, landmarks: &[Landmark], ground: &Image) -> Vec<Piece> {
    let piece = |landmark: &Landmark| match landmark.color {
        None => looks.piece(landmark.name, ground, landmark.solid),
        Some(color) => {
            let images = pictures(landmark.name);
            let images: Vec<_> = images.iter().map(|image| dyed(image, color)).collect();
            looks.piece_of(landmark.name, &images, ground, landmark.solid)
        }
    };
    landmarks.iter().map(piece).collect()
}

fn cell_of((column, row): TilePlace, size: i64) -> TilePlace {
    (column.div_euclid(size), row.div_euclid(size))
}

impl Kinds {
    fn new(looks: &mut Looks, biome: &Biome, sites: &Sites) -> Self {
        let grass = picture("grass-1");
        let ground = &biome.soil.images()[0];
        let mut plant = |plant: &Plant| {
            let image = cut_out(&picture(plant.name), &grass);
            let image = plant
                .color
                .map_or(image.clone(), |color| dyed(&image, color));
            looks.still(plant.ground, over(&image, ground))
        };
        Self {
            plants: biome.plants.iter().map(&mut plant).collect(),
            landmarks: pieces(looks, biome.landmarks, ground),
            crags: biome.crags.map(|block| block.tiles(looks)),
            supplies: Supplies::new(looks, sites, biome.name, ground),
        }
    }
}

impl Wilds {
    /// # Panics
    /// Panics if there is no bare ground for the trail.
    #[must_use]
    pub fn new(nature: &'static Nature, seed: u64) -> Self {
        let mut looks = Looks::default();
        let grass = picture("grass-1");
        let meadow = Meadow::new(&mut looks, Water::Swim);
        let burns = [
            (meadow.bush, meadow.stubble, false),
            (meadow.tall, meadow.mown, true),
        ];
        let burns = burns.map(|(tile, ash, spreads)| Fuel { tile, spreads, ash });
        let mut wilds = Self {
            nature,
            seed,
            chance: Chance::new(seed),
            meadow,
            burns,
            tufts: looks.each(Ground::Open, "tuft"),
            rock: looks.still(Ground::Wall, picture("rock")),
            landmarks: pieces(&mut looks, nature.landmarks, &grass),
            islands: pieces(&mut looks, nature.islands, &grass),
            soils: (!nature.biomes.is_empty()).then(|| Soils::new(&mut looks)),
            kinds: nature
                .biomes
                .iter()
                .map(|biome| Kinds::new(&mut looks, biome, &nature.sites))
                .collect(),
            walls: places::walls_of(&mut looks, &nature.sites),
            builds: Vec::new(),
            charts: Mutex::default(),
            low: Vec::new(),
            places: Mutex::default(),
            looks,
            trail: Vec::new(),
            cells: Default::default(),
            known: Mutex::new(vec![None; (KNOWN * KNOWN) as usize]),
        };
        let bare = nature.biomes.iter().zip(&wilds.kinds);
        let bare = bare.map(|(biome, kinds)| (biome.name, kinds.supplies.bare()));
        wilds.builds = stock::builds_of(&mut wilds.looks, nature.builds, bare);
        let kinds = wilds.kinds.iter();
        wilds.low = kinds.flat_map(|kinds| kinds.supplies.low()).collect();
        if let Some(trail) = nature.trail {
            wilds.trail = wilds.trail_places(trail);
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
    fn trail_places(&self, trail: Trail) -> Vec<TilePlace> {
        /// All directions, in parts of the radius.
        const AROUND: u64 = 628;
        const PARTS: f64 = 100.0;
        /// Bare ground is looked for so far around each.
        const FARTHEST: i64 = 60;
        let mut places = vec![self.nature.start];
        for number in 0..trail.count as i64 {
            let from = places[places.len() - 1];
            let turn = self.chance.at(number, choices::TRAIL_WAY) % AROUND;
            let more = self.chance.at(number, choices::TRAIL_LENGTH) % trail.more;
            let away = (trail.away + more) as f64;
            let (down, across) = (turn as f64 / PARTS).sin_cos();
            let middle = (
                from.0 + (across * away) as i64,
                from.1 + (down * away) as i64,
            );
            let mut near = (0..FARTHEST).flat_map(|reach| near(middle, reach));
            let place = near.find(|&place| self.is_dirt_tile(place) && !places.contains(&place));
            places.push(place.expect("there is bare ground on every island"));
        }
        places.split_off(1)
    }

    fn lives_well(&self, home: Home, place: TilePlace) -> bool {
        const SHORE: i64 = 4;
        let ground = |place| self.look(self.tile(place)).ground;
        match home {
            Home::Shore => near(place, SHORE).any(|near| ground(near) == Ground::ShallowWater),
            Home::Earth => self.is_dirt_tile(place),
            Home::Grass => self.is_grass(place),
            Home::In(name) => {
                let is_here = |biome: usize| self.nature.biomes[biome].name == name;
                self.biome_of(place).is_some_and(is_here)
            }
        }
    }

    /// Those of one kind who live on some tiles.
    fn residents(&self, number: i64, [columns, rows]: &[Range<i64>; 2]) -> Vec<Inhabitant> {
        /// Who returns has a number with this bit, and things to find do not.
        const RETURNS: u64 = 1 << 63;
        let Resident { kind, apart, homes } = self.nature.residents[number as usize];
        let squares =
            |tiles: &Range<i64>| tiles.start.div_euclid(apart)..=tiles.end.div_euclid(apart);
        let all = squares(rows).flat_map(|row| squares(columns).map(move |column| (column, row)));
        all.filter_map(|(column, row)| {
            let spot = self.chance.at(column + number * choices::RESIDENT, row);
            let place = (
                column * apart + (spot % apart as u64) as i64,
                row * apart + (spot / choices::RESIDENT_ROW % apart as u64) as i64,
            );
            let is_here = columns.contains(&place.0)
                && rows.contains(&place.1)
                && self.steps_away(place) > self.nature.clearing.residents
                && self.place_at(place).is_none()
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
        let lie = &self.nature.lie;
        let home = (lie.home_rise - self.steps_away(corner) as f64 * lie.home_slope).max(0.0);
        match self.sum(lie.relief, corner) + home {
            height if height < lie.deep => BED,
            height if height < lie.shallow => SHOAL,
            _ => DRY,
        }
    }

    fn sum(&self, waves: &[Wave], place: TilePlace) -> f64 {
        let waves = waves.iter();
        waves
            .map(|wave| self.chance.hills(place, wave.size, wave.layer) * wave.part)
            .sum()
    }

    fn is_in(&self, patches: Patches, place: TilePlace) -> bool {
        self.sum(patches.waves, place) > patches.above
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
        if let Some(place) = self.place_at(corner) {
            return place.is_bare(corner);
        }
        let home = self.steps_away(corner) <= self.nature.clearing.earth;
        (home || self.is_in(self.nature.lie.worn, corner))
            && near(corner, 1).all(|near| self.level(near) == DRY)
    }

    /// The number of the biome around a corner.
    fn biome(&self, corner: TilePlace) -> usize {
        let lie = &self.nature.lie;
        let (across, down) = (
            (corner.0 - self.nature.start.0) as f64,
            (corner.1 - self.nature.start.1) as f64,
        );
        let edge = self.sum(&[lie.home_edge], corner);
        if across.hypot(down) < lie.home_biome + edge {
            return 0;
        }
        let place = [lie.warmth, lie.wetness, lie.height].map(|waves| self.sum(waves, corner));
        let fits = |biome: &Biome| {
            let Climate { warm, wet, high } = biome.climate;
            let mut all = place.iter().zip([warm, wet, high]);
            all.all(|(place, [least, most])| (least..=most).contains(place))
        };
        self.nature.biomes.iter().position(fits).unwrap_or(0)
    }

    /// What lies at a corner.
    fn soil(&self, corner: TilePlace) -> Soil {
        match self.level(corner) {
            BED => Soil::Deep,
            SHOAL => Soil::Shallow,
            _ => match self.nature.biomes.get(self.biome(corner)) {
                _ if self.has_path(corner) => Soil::Dirt,
                Some(biome) if biome.soil != Soil::Grass => biome.soil,
                _ if self.is_dirt(corner) => Soil::Dirt,
                _ => Soil::Grass,
            },
        }
    }

    fn has_path(&self, corner: TilePlace) -> bool {
        let place = self.place_at(corner);
        place.is_some_and(|place| place.is_bare(corner))
    }

    fn soils_around(&self, (column, row): TilePlace) -> [Soil; CORNERS] {
        [(0, 0), (1, 0), (0, 1), (1, 1)]
            .map(|(across, down)| self.soil((column + across, row + down)))
    }

    /// The biome that all of a tile belongs to, unless there is water.
    fn biome_of(&self, place: TilePlace) -> Option<usize> {
        let own = self.biome(place);
        let soil = self.nature.biomes.get(own)?.soil;
        let is_same = |around: Soil| around == soil || soil == Soil::Grass && around == Soil::Dirt;
        self.soils_around(place)
            .into_iter()
            .all(is_same)
            .then_some(own)
    }

    /// The biome around a place, if the land has any.
    #[must_use]
    pub fn biome_at(&self, place: TilePlace) -> Option<(usize, &'static Biome)> {
        let number = self.biome(place);
        Some((number, self.nature.biomes.get(number)?))
    }

    /// Whether a rock of a mountain is here.
    fn is_crag(&self, place: TilePlace) -> bool {
        let Some(biome) = self.biome_of(place) else {
            return false;
        };
        self.nature.biomes[biome].crags.is_some()
            && self.is_in(self.nature.lie.crags, place)
            && self.place_at(place).is_none()
    }

    /// A tile in the middle of a biome that is not a meadow.
    fn biome_tile(&self, place: TilePlace, number: usize) -> Tile {
        let (biome, kinds) = (&self.nature.biomes[number], &self.kinds[number]);
        let chance = self.chance.at(place.0, place.1);
        if let Some(crags) = &kinds.crags
            && self.is_crag(place)
        {
            return crags.tile(place, |beside| self.is_crag(beside));
        }
        let soils = self.soils.as_ref().expect("the soils of its biomes");
        if self.is_clear(place) {
            return soils.ground(biome.soil, chance);
        }
        if let Some(tile) = self.landmark(place, false) {
            return tile;
        }
        let mut roll = chance / choices::PLANT % PLANT_PARTS;
        for (plant, tile) in biome.plants.iter().zip(&kinds.plants) {
            if roll < plant.often {
                return *tile;
            }
            roll -= plant.often;
        }
        soils.ground(biome.soil, chance)
    }

    /// The tile of a place with something else than meadow and water.
    fn wild_tile(&self, place: TilePlace, chance: u64) -> Option<Tile> {
        let soils = self.soils.as_ref()?;
        let around = self.soils_around(place);
        let is_meadow = |soil: &Soil| soil.is_water() || matches!(soil, Soil::Dirt | Soil::Grass);
        if around.iter().all(is_meadow) {
            return None;
        }
        Some(if around.iter().all(|soil| *soil == around[0]) {
            self.biome_tile(place, self.biome(place))
        } else {
            soils.tile(around, chance)
        })
    }

    fn is_grass(&self, place: TilePlace) -> bool {
        if self.soils.is_some() && self.soils_around(place) != [Soil::Grass; CORNERS] {
            return false;
        }
        corners(place, |corner| self.level(corner) == DRY) == ALL
            && corners(place, |corner| self.is_dirt(corner)) == 0
    }

    fn is_dirt_tile(&self, place: TilePlace) -> bool {
        corners(place, |corner| self.is_dirt(corner)) == ALL
    }

    fn is_tall(&self, place: TilePlace) -> bool {
        self.is_in(self.nature.lie.tall_grass, place)
            && self.steps_away(place) > self.nature.clearing.tall_grass
            && self.is_grass(place)
    }

    /// The tile of something large, if some is here.
    fn landmark(&self, place: TilePlace, island: bool) -> Option<Tile> {
        let ((column, row), piece, _) = self.standing_at(place, island)?;
        piece.tile((place.0 - column, place.1 - row))
    }

    /// What stands in the cell around a place.
    fn standing_at(&self, place: TilePlace, island: bool) -> Standing {
        let size = if island {
            self.nature.lie.island_room
        } else {
            self.nature.lie.room
        };
        let cell = cell_of(place, size);
        let mut cells = self.cells[usize::from(island)]
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *cells
            .entry(cell)
            .or_insert_with(|| self.standing(cell, size, island))
    }

    /// What stands in a cell. It needs room and the right ground around it.
    fn standing(&self, cell: TilePlace, size: i64, island: bool) -> Standing {
        let mut biome = None;
        let (kinds, pieces) = if island {
            (self.nature.islands, &self.islands)
        } else {
            let middle = (cell.0 * size + size / 2, cell.1 * size + size / 2);
            match self.biome_of(middle) {
                Some(number) if self.nature.biomes[number].soil != Soil::Grass => {
                    biome = Some(number);
                    let own = &self.nature.biomes[number];
                    (own.landmarks, &self.kinds[number].landmarks)
                }
                _ => (self.nature.landmarks, &self.landmarks),
            }
        };
        let fits = |place: TilePlace| {
            if self.place_at(place).is_some() {
                false
            } else if island {
                corners(place, |corner| self.level(corner) == BED) == ALL
            } else if biome.is_some() {
                self.biome_of(place) == biome && !self.is_crag(place)
            } else {
                self.is_grass(place) && self.steps_away(place) > self.nature.clearing.landmarks
            }
        };
        (0..)
            .zip(kinds.iter().zip(pieces))
            .find_map(|(number, (kind, piece))| {
                let chance = self
                    .chance
                    .at(cell.0 + number * choices::KIND, cell.1 - choices::KIND_ROW);
                if !chance.is_multiple_of(kind.rare) {
                    return None;
                }
                let spots = (0..TRIES).map(|attempt| {
                    let chance = self.chance.at(
                        cell.0 * TRIES + attempt,
                        cell.1 + number * choices::SPOT_ROW,
                    );
                    let within = |chance: u64, room: i64| (chance % room.max(1) as u64) as i64;
                    (
                        cell.0 * size
                            + 1
                            + within(chance / choices::COLUMN, size - piece.columns - 1),
                        cell.1 * size + 1 + within(chance / choices::ROW, size - piece.rows - 1),
                    )
                });
                let mut free = spots.filter(|corner| {
                    let mut tiles = (0..piece.rows)
                        .flat_map(|down| (0..piece.columns).map(move |across| (across, down)));
                    tiles.all(|(across, down)| fits((corner.0 + across, corner.1 + down)))
                });
                free.next().map(|corner| (corner, *piece, kind.name))
            })
    }

    /// Tall grass leaves some room around trees and stones.
    fn has_tall(&self, place: TilePlace) -> bool {
        self.is_tall(place) && !near(place, 1).any(|near| self.landmark(near, false).is_some())
    }

    fn grass_tile(&self, place: TilePlace) -> Tile {
        let meadow = &self.meadow;
        let (column, row) = place;
        if self.is_clear(place) {
            return meadow.lawn(place, self.chance.at(column, row), None);
        }
        if let Some(tile) = self.landmark(place, false) {
            return tile;
        }
        if self.steps_away(place) > self.nature.clearing.plants
            && has_bush(place, self.nature.lie.bushes)
        {
            return meadow.bush;
        }
        if self.has_tall(place) {
            return meadow.tall;
        }
        /// Above, below, left and right, and the two of them at each corner.
        const WAYS: [TilePlace; 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];
        const SIDES: [(usize, usize); 4] = [(0, 2), (0, 3), (1, 2), (1, 3)];
        // Tall grass on two sides reaches into the corner between them.
        let tall = WAYS.map(|(across, down)| self.has_tall((column + across, row + down)));
        let mut sides = SIDES.iter();
        if let Some(corner) = sides.position(|&(one, other)| tall[one] && tall[other]) {
            return self.tufts[corner];
        }
        let rock = if self.steps_away(place) > self.nature.clearing.plants {
            self.rock
        } else {
            meadow.grass[0]
        };
        meadow.lawn(place, self.chance.at(column, row), Some(rock))
    }

    fn new_tile(&self, place: TilePlace) -> Tile {
        let meadow = &self.meadow;
        let chance = self.chance.at(place.1, place.0);
        let built = self.place_at(place).and_then(|own| own.tile(place));
        if let Some(tile) = built {
            return tile;
        }
        if self.level(place) == BED
            && let Some(tile) = self.landmark(place, true)
        {
            return tile;
        }
        if let Some(tile) = self.wild_tile(place, chance) {
            return tile;
        }
        meadow
            .water_tile(place, chance, |corner| self.level(corner))
            .or_else(|| meadow.earth_tile(corners(place, |corner| self.is_dirt(corner)), chance))
            .unwrap_or_else(|| self.grass_tile(place))
    }
}

/// What someone built on the land.
impl Wilds {
    fn plot_at(&self, (column, row): TilePlace) -> Option<Plot> {
        let (start, apart) = (self.nature.start, self.nature.sites.apart);
        // The start is in the middle of a plot.
        let place = |at: i64, start: i64| (at - start + apart / 2).div_euclid(apart);
        Some(Plot {
            column: i16::try_from(place(column, start.0)).ok()?,
            row: i16::try_from(place(row, start.1)).ok()?,
        })
    }

    /// What was built on a plot, if anything.
    #[must_use]
    pub fn place_of(&self, plot: Plot) -> Option<Arc<Place>> {
        let mut places = self.places.lock().unwrap_or_else(PoisonError::into_inner);
        let place = places
            .entry(plot)
            .or_insert_with(|| self.found(plot).map(Arc::new));
        place.clone()
    }

    /// The place that a tile, or a corner of one, belongs to.
    #[must_use]
    pub fn place_at(&self, place: TilePlace) -> Option<Arc<Place>> {
        if self.nature.sites.all.is_empty() {
            return None;
        }
        let own = self.place_of(self.plot_at(place)?)?;
        own.has(place).then_some(own)
    }

    fn is_clear(&self, place: TilePlace) -> bool {
        let own = self.place_at(place);
        own.is_some_and(|own| own.is_clear(place))
    }

    /// Chooses what is on a plot, and lays it out. This must not ask for the
    /// places on the land, or it would wait for itself.
    fn found(&self, plot: Plot) -> Option<Place> {
        /// So many sites are tried, and so many spots for each. Most spots are in
        /// water, or between two biomes.
        const CHOICES: usize = 4;
        const TRIES: usize = 40;
        let sites = &self.nature.sites;
        let (column, row) = (i64::from(plot.column), i64::from(plot.row));
        let mut dice = Dice::new(self.chance.at(column + choices::PLACE, row));
        let lay_out = |number: usize, corner: TilePlace, biome: usize, dice: Dice| {
            let site = (number, &sites.all[number]);
            let supplies = &self.kinds[biome].supplies;
            places::lay_out(site, (plot, corner), supplies, &self.walls, dice)
        };
        let start = self.nature.start;
        if let Some(first) = sites.first.filter(|_| (column, row) == (0, 0)) {
            let size = sites.all[first].size;
            let corner = (start.0 - size.0 / 2, start.1 - size.1 / 2);
            // Something does not fit now and then.
            return (0..).find_map(|number| {
                let chance = self.chance.at(choices::PLACE, number);
                lay_out(first, corner, self.biome(start), Dice::new(chance))
            });
        }
        let left = start.0 + column * sites.apart - sites.apart / 2;
        let top = start.1 + row * sites.apart - sites.apart / 2;
        let far = self.steps_away((left + sites.apart / 2, top + sites.apart / 2));
        let all = sites.all.iter().enumerate();
        let all = all.filter(|(_, site)| site.from <= far);
        let all: Vec<_> = all.map(|(number, site)| (number, site.often)).collect();
        (0..CHOICES).find_map(|_| {
            let number = *dice.weigh(&all)?;
            let site = &sites.all[number];
            (0..TRIES).find_map(|_| {
                // The edge of a plot belongs to nobody.
                let corner = (
                    left + dice.between(1, sites.apart - site.size.0 - 1),
                    top + dice.between(1, sites.apart - site.size.1 - 1),
                );
                let middle = (corner.0 + site.size.0 / 2, corner.1 + site.size.1 / 2);
                let biome = self.biome(middle);
                let name = self.nature.biomes.get(biome)?.name;
                let fits = site.biomes.contains(&name) && self.is_even(corner, site.size, biome);
                fits.then(|| lay_out(number, corner, biome, dice.clone()))?
            })
        })
    }

    /// Whether a rectangle is dry land of a single biome.
    fn is_even(&self, (left, top): TilePlace, (columns, rows): TilePlace, biome: usize) -> bool {
        /// A few corners far from each other tell most of what does not fit.
        const COARSE: usize = 7;
        [COARSE, 1].into_iter().all(|step| {
            let mut all = (top..=top + rows).step_by(step).flat_map(|row| {
                let columns = (left..=left + columns).step_by(step);
                columns.map(move |column| (column, row))
            });
            all.all(|corner| self.level(corner) == DRY && self.biome(corner) == biome)
        })
    }

    /// The places that are at most so many tiles away.
    #[must_use]
    pub fn places_around(&self, (column, row): TilePlace, reach: i64) -> Vec<Arc<Place>> {
        self.places_on(&[column - reach..column + reach, row - reach..row + reach])
    }

    fn places_on(&self, [columns, rows]: &[Range<i64>; 2]) -> Vec<Arc<Place>> {
        if self.nature.sites.all.is_empty() {
            return Vec::new();
        }
        let first = self.plot_at((columns.start, rows.start));
        let last = self.plot_at((columns.end, rows.end));
        let Some((first, last)) = first.zip(last) else {
            return Vec::new();
        };
        let plots = (first.row..=last.row)
            .flat_map(|row| (first.column..=last.column).map(move |column| Plot { column, row }));
        plots.filter_map(|plot| self.place_of(plot)).collect()
    }

    /// The tiles that a place is built from.
    pub(crate) fn supplies_of(&self, place: &Place) -> Option<&Supplies> {
        Some(&self.kinds.get(self.biome(place.middle))?.supplies)
    }

    /// Everyone who is at home in the places on some tiles.
    fn folk(&self, tiles: &[Range<i64>; 2]) -> Vec<Inhabitant> {
        /// Their numbers have this bit, and then those of the plot and their own.
        const FOLK: u64 = 1 << 62;
        const OWN: u32 = 8;
        let places = self.places_on(tiles).into_iter();
        let all = places.flat_map(|place| {
            let first = FOLK | place.plot.code() << OWN;
            let folk = (first..).zip(place.folk());
            let folk = folk
                .map(|(number, &(spot, kind, returns))| inhabitant(number, kind, spot, returns));
            folk.collect::<Vec<_>>()
        });
        all.collect()
    }

    /// The land that a tile leads down to.
    #[must_use]
    pub fn land_behind(&self, place: TilePlace) -> Option<u64> {
        let own = self.place_at(place)?;
        own.leads_down(place)
            .then(|| worlds::below(self.seed, own.plot))
    }

    /// Where the hero comes out of a land below this one.
    #[must_use]
    pub fn outside(&self, land: u64) -> Option<TilePlace> {
        self.place_of(worlds::plot_of(land)?)?.outside()
    }

    /// Makes what is below a place of this world.
    #[must_use]
    pub fn dig(&self, land: u64, customs: Customs) -> Option<Works> {
        let plot = worlds::plot_of(land)?;
        let place = self.place_of(plot)?;
        let far = self.steps_away(place.outside()?);
        let (column, row) = (i64::from(plot.column), i64::from(plot.row));
        place.dig(far, self.chance.at(column + choices::BELOW, row), customs)
    }

    /// Where the closest way down is, among those that are asked for.
    #[must_use]
    pub fn nearest_below(
        &self,
        from: TilePlace,
        is_asked: impl Fn(&Place) -> bool,
    ) -> Option<Arc<Place>> {
        /// So many plots to each side are searched.
        const FARTHEST: i16 = 8;
        let steps = |place: TilePlace| place.0.abs_diff(from.0).max(place.1.abs_diff(from.1));
        let middle = self.plot_at(from)?;
        let mut best: Option<Arc<Place>> = None;
        for reach in 0..=FARTHEST {
            let is_last = best.is_some();
            let sides = -reach..=reach;
            let ring = sides
                .clone()
                .flat_map(|down| sides.clone().map(move |across| (across, down)))
                .filter(|(across, down)| across.abs().max(down.abs()) == reach);
            let ring = ring.filter_map(|(across, down)| {
                let plot = Plot {
                    column: middle.column.checked_add(across)?,
                    row: middle.row.checked_add(down)?,
                };
                let place = self.place_of(plot)?;
                (place.outside().is_some() && is_asked(&place)).then_some(place)
            });
            let far = |place: &Arc<Place>| place.outside().map(steps);
            best = ring.chain(best.take()).min_by_key(far);
            // One in the next ring may still be closer than one in a corner.
            if is_last {
                break;
            }
        }
        best
    }

    /// The place or the biome that the hero is in, with its name and its song.
    #[must_use]
    pub fn region(&self, state: &GameState) -> Option<Region> {
        /// Those of biomes are smaller.
        const PLACES: i64 = 1 << 32;
        let here = stage::hero_tile(state);
        if let Some(place) = self.place_at(here)
            && let Some(song) = place.site.song
        {
            return Some(Region {
                number: PLACES + place.plot.code().cast_signed(),
                name: place.name,
                song,
            });
        }
        let (number, biome) = self.biome_at(here)?;
        Some(Region {
            number: number as i64,
            name: biome.name,
            song: biome.song,
        })
    }

    /// The land as weapons see it. Nobody needs ice where they can swim.
    #[must_use]
    pub fn field(&self) -> Field<'_> {
        Field {
            land: self,
            low: &self.low,
            water: &[],
            ice: self.meadow.deep,
            burns: &self.burns,
            dungeon: None,
        }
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
        all.extend(self.folk(&tiles).into_iter().filter(is_within));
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
