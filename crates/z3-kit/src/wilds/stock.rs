//! What can be taken from an endless land, and what can be built on it.

use std::sync::Arc;

use z3_engine::drawing::artwork::Image;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Ground, Land, Tile, TileLook, TilePlace};

use super::Wilds;
use crate::blocks::{Block, BlockTiles};
use crate::sounds;
use crate::stage;
use crate::terrain::Looks;

/// What a [`Build`] is for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shape {
    /// In the way. Those beside each other join.
    Wall,
    /// To walk on, over dry ground.
    Floor,
    /// To walk on, over water.
    Bridge,
    /// Someone can open and close it.
    Door,
}

/// Something that the hero can put on a tile.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    /// Its name is also what saved games know it by.
    pub block: Block,
    pub shape: Shape,
}

/// The tiles of a build.
#[derive(Clone, Copy, Debug)]
pub(super) enum BuildTiles {
    Wall(BlockTiles),
    Flat(Tile),
    /// Closed, and open.
    Door([Tile; 2]),
}

impl BuildTiles {
    pub(super) fn new(looks: &mut Looks, build: &Build) -> Self {
        let Build { block, shape } = build;
        match shape {
            Shape::Wall => Self::Wall(block.tiles(looks)),
            Shape::Floor | Shape::Bridge => {
                let tile = looks.still(Ground::Open, block.floor());
                Self::Flat(looks.call(block.name, tile))
            }
            Shape::Door => Self::Door([false, true].map(|is_open| {
                let (ground, name) = if is_open {
                    (Ground::Open, "open")
                } else {
                    (Ground::Wall, "closed")
                };
                let tile = looks.still(ground, block.door(is_open));
                looks.call(&format!("{} {name}", block.name), tile)
            })),
        }
    }

    fn has(&self, tile: Tile) -> bool {
        match self {
            Self::Wall(tiles) => tiles.has(tile),
            Self::Flat(own) => *own == tile,
            Self::Door(own) => own.contains(&tile),
        }
    }
}

/// Something that stands on the land, and can be taken apart.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Source {
    /// The name of its picture, or of its block.
    pub name: &'static str,
    /// All tiles that it stands on.
    pub tiles: Vec<TilePlace>,
}

/// A tile, and those that share a side with it.
const AROUND: [TilePlace; 5] = [(0, 0), (0, -1), (-1, 0), (1, 0), (0, 1)];

impl Wilds {
    /// What stands at a tile, unless someone took it.
    #[must_use]
    pub fn source_at(&self, state: &GameState, place: TilePlace) -> Option<Source> {
        let now = state.land_tile(place)?;
        let crags = self.nature.biomes.iter().zip(&self.kinds);
        let crag = crags
            .filter_map(|(biome, kinds)| biome.crags.zip(kinds.crags))
            .find(|(_, tiles)| tiles.has(now));
        if let Some((block, _)) = crag {
            return Some(Source {
                name: block.name,
                tiles: vec![place],
            });
        }
        (now == self.tile(place))
            .then(|| self.grown_at(place))
            .flatten()
    }

    /// What the land had at a tile in the beginning, but for crags.
    fn grown_at(&self, place: TilePlace) -> Option<Source> {
        let tile = self.tile(place);
        if self.place_at(place).is_some() {
            return None;
        }
        let single = |name| Source {
            name,
            tiles: vec![place],
        };
        if tile == self.rock {
            return Some(single("rock"));
        }
        if self.landmark(place, false) == Some(tile) {
            let (corner, piece, name) = self.standing_at(place, false)?;
            let tiles = (0..piece.rows).flat_map(|down| {
                (0..piece.columns).map(move |across| (corner.0 + across, corner.1 + down))
            });
            return Some(Source {
                name,
                tiles: tiles.collect(),
            });
        }
        let number = self.biome_of(place)?;
        let plant = self.kinds[number]
            .plants
            .iter()
            .position(|own| *own == tile)?;
        Some(single(self.nature.biomes[number].plants[plant].name))
    }

    /// Takes something away, and leaves bare ground.
    pub fn take_away(&self, state: &mut GameState, source: &Source) {
        for &place in &source.tiles {
            self.put(state, place, self.bare(place));
        }
    }

    fn bare(&self, place: TilePlace) -> Tile {
        self.kinds[self.biome(place)].supplies.bare()
    }

    fn put(&self, state: &mut GameState, place: TilePlace, tile: Tile) {
        if let Some(land) = state.current_land() {
            state.set_land_tile(land, place, tile);
            self.join(state, place);
        }
    }

    /// Makes the blocks around a place fit to each other.
    fn join(&self, state: &mut GameState, (column, row): TilePlace) {
        let Some(land) = state.current_land() else {
            return;
        };
        let crags = self.kinds.iter().filter_map(|kinds| kinds.crags);
        let walls = self.builds.iter().filter_map(|build| match build {
            BuildTiles::Wall(tiles) => Some(*tiles),
            _ => None,
        });
        for tiles in crags.chain(walls) {
            for (across, down) in AROUND {
                let place = (column + across, row + down);
                let has = |state: &GameState, place| {
                    state.land_tile(place).is_some_and(|tile| tiles.has(tile))
                };
                if has(state, place) {
                    let tile = tiles.tile(place, |beside| has(state, beside));
                    state.set_land_tile(land, place, tile);
                }
            }
        }
    }

    /// Which of the land's builds someone put on a tile.
    #[must_use]
    pub fn build_at(&self, state: &GameState, place: TilePlace) -> Option<usize> {
        let tile = state.land_tile(place)?;
        self.builds.iter().position(|build| build.has(tile))
    }

    /// How one of the land's builds looks when it stands alone.
    #[must_use]
    pub fn build_image(&self, build: usize) -> Arc<Image> {
        self.nature.builds[build].image()
    }

    /// Whether there is room for a build on a tile. Nobody builds in places
    /// that belong to others, or where somebody stands.
    #[must_use]
    pub fn has_room(&self, state: &GameState, place: TilePlace, build: usize) -> bool {
        let Some(TileLook { ground, .. }) = state.land_look(place) else {
            return false;
        };
        let fits = match self.nature.builds[build].shape {
            Shape::Bridge => matches!(
                ground,
                Ground::DeepWater | Ground::ShallowWater | Ground::Quarters(_)
            ),
            _ => matches!(ground, Ground::Open | Ground::TallGrass),
        };
        let (column, row) = place;
        let own = [column..column + 1, row..row + 1];
        fits && self.place_at(place).is_none()
            && self.build_at(state, place).is_none()
            && state.occupied_tiles(own).is_empty()
    }

    /// Puts a build on a tile. Nobody comes to live there any more.
    pub fn build(&self, state: &mut GameState, place: TilePlace, build: usize) {
        let tile = match self.builds[build] {
            BuildTiles::Wall(tiles) => tiles.tile(place, |_| false),
            BuildTiles::Flat(tile) => tile,
            BuildTiles::Door([closed, _]) => closed,
        };
        if tile_is_solid(self, tile) {
            stage::stand_back(state);
        }
        self.put(state, place, tile);
        self.let_live(state, place, false);
    }

    /// Takes a build off a tile, and leaves what was below it.
    pub fn raze(&self, state: &mut GameState, place: TilePlace) {
        let before = self.tile(place);
        let is_bare = self.grown_at(place).is_none() && !tile_is_solid(self, before);
        let tile = if is_bare { before } else { self.bare(place) };
        self.put(state, place, tile);
        self.let_live(state, place, true);
    }

    fn let_live(&self, state: &mut GameState, (column, row): TilePlace, lives: bool) {
        let Some(land) = state.current_land() else {
            return;
        };
        for one in self.inhabitants([column..column + 1, row..row + 1]) {
            state.set_gone(land, one.number, !lives);
        }
    }

    /// Opens a closed door, or the other way round. False if there is none.
    pub fn swing_door(&self, state: &mut GameState, place: TilePlace) -> bool {
        let Some(now) = state.land_tile(place) else {
            return false;
        };
        let doors = self.builds.iter().filter_map(|build| match build {
            BuildTiles::Door(tiles) => Some(*tiles),
            _ => None,
        });
        let door = doors.into_iter().find(|tiles| tiles.contains(&now));
        let Some([closed, open]) = door else {
            return false;
        };
        let (next, sound) = if now == closed {
            (open, sounds::OPENED)
        } else {
            stage::stand_back(state);
            (closed, sounds::SHUT)
        };
        self.put(state, place, next);
        stage::play(state, sound);
        true
    }
}

fn tile_is_solid(wilds: &Wilds, tile: Tile) -> bool {
    !matches!(
        wilds.look(tile).ground,
        Ground::Open
            | Ground::Soft
            | Ground::TallGrass
            | Ground::ShallowWater
            | Ground::DeepWater
            | Ground::Quarters(_)
    )
}

/// Makes the tiles of everything that can be built on a land.
pub(super) fn builds_of(looks: &mut Looks, builds: &[Build]) -> Vec<BuildTiles> {
    builds
        .iter()
        .map(|build| BuildTiles::new(looks, build))
        .collect()
}

impl Build {
    /// How it looks when it stands alone.
    fn image(&self) -> Arc<Image> {
        match self.shape {
            Shape::Wall => self.block.alone(),
            Shape::Floor | Shape::Bridge => self.block.floor(),
            Shape::Door => self.block.door(false),
        }
    }
}
