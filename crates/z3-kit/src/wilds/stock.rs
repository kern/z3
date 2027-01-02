//! What can be taken from an endless land, and what can be built on it.

use std::sync::Arc;

use z3_engine::drawing::artwork::Image;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Ground, Land, Tile, TileLook, TilePlace};

use super::Wilds;
use crate::blocks::{Block, BlockTiles};
use crate::sheet::pictures;
use crate::sounds;
use crate::stage;
use crate::terrain::{Looks, over};

/// Something that the hero can put on a tile. Saved games know it by the name of
/// its block or picture.
#[derive(Clone, Copy, Debug)]
pub enum Build {
    /// In the way. Those beside each other join.
    Wall(Block),
    /// To walk on, over dry ground.
    Floor(Block),
    /// To walk on, over water.
    Bridge(Block),
    /// The hero can open and close it.
    Door(Block),
    /// The hero sleeps in it. It may stand on a floor.
    Bed(&'static str),
    /// It gives light for so many dots around, and may stand on a floor.
    Light(&'static str, i64),
}

/// The tiles of a build.
#[derive(Clone, Debug)]
pub(super) enum BuildTiles {
    Wall(BlockTiles),
    Flat(Tile),
    /// Closed, and open.
    Door([Tile; 2]),
    /// What it can stand on, and its tile there.
    Standing(Vec<(Tile, Tile)>),
}

impl BuildTiles {
    /// `grounds` are all tiles that furniture can stand on, with their names.
    fn new(looks: &mut Looks, build: &Build, grounds: &[(String, Tile)]) -> Self {
        match build {
            Build::Wall(block) => Self::Wall(block.tiles(looks)),
            Build::Floor(block) | Build::Bridge(block) => {
                let tile = looks.still(Ground::Open, block.floor());
                Self::Flat(looks.call(block.name, tile))
            }
            Build::Door(block) => Self::Door([false, true].map(|is_open| {
                let (ground, name) = if is_open {
                    (Ground::Open, "open")
                } else {
                    (Ground::Wall, "closed")
                };
                let tile = looks.still(ground, block.door(is_open));
                looks.call(&format!("{} {name}", block.name), tile)
            })),
            Build::Bed(picture) | Build::Light(picture, _) => {
                let moments = pictures(picture);
                let stand = |(name, below): &(String, Tile)| {
                    let ground = looks.get(*below).images[0].clone();
                    let images = moments.iter().map(|image| over(image, &ground));
                    let look = TileLook {
                        ground: Ground::Wall,
                        images: images.collect(),
                        ..TileLook::default()
                    };
                    let tile = looks.add(look);
                    (*below, looks.call(&format!("{picture} on {name}"), tile))
                };
                Self::Standing(grounds.iter().map(stand).collect())
            }
        }
    }

    fn has(&self, tile: Tile) -> bool {
        match self {
            Self::Wall(tiles) => tiles.has(tile),
            Self::Flat(own) => *own == tile,
            Self::Door(own) => own.contains(&tile),
            Self::Standing(all) => all.iter().any(|(_, own)| *own == tile),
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
        let own = self.nature.builds[build];
        let fits = match own {
            Build::Bridge(_) => matches!(
                ground,
                Ground::DeepWater | Ground::ShallowWater | Ground::Quarters(_)
            ),
            _ => matches!(ground, Ground::Open | Ground::TallGrass),
        };
        let has_floor =
            matches!(own, Build::Bed(_) | Build::Light(..)) && self.has_floor(state, place);
        let (column, row) = place;
        let own = [column..column + 1, row..row + 1];
        fits && self.place_at(place).is_none()
            && (has_floor || self.build_at(state, place).is_none())
            && state.occupied_tiles(own).is_empty()
    }

    /// Whether someone laid a floor on a tile, and nothing stands on it.
    fn has_floor(&self, state: &GameState, place: TilePlace) -> bool {
        let build = self.build_at(state, place);
        build.is_some_and(|build| matches!(self.nature.builds[build], Build::Floor(_)))
    }

    /// Puts a build on a tile. Nobody comes to live there any more.
    pub fn build(&self, state: &mut GameState, place: TilePlace, build: usize) {
        let tile = match &self.builds[build] {
            BuildTiles::Wall(tiles) => tiles.tile(place, |_| false),
            BuildTiles::Flat(tile) => *tile,
            BuildTiles::Door([closed, _]) => *closed,
            BuildTiles::Standing(all) => {
                let floor = state.land_tile(place);
                let floor = floor.filter(|_| self.has_floor(state, place));
                let below = floor.unwrap_or_else(|| self.bare(place));
                let own = all.iter().find(|(ground, _)| *ground == below);
                own.expect("a tile for every ground").1
            }
        };
        if tile_is_solid(self, tile) {
            stage::stand_back(state);
        }
        self.put(state, place, tile);
        self.let_live(state, place, false);
    }

    /// Takes a build off a tile, and leaves what was below it.
    pub fn raze(&self, state: &mut GameState, place: TilePlace) {
        if let Some(floor) = self.floor_below(state, place) {
            self.put(state, place, floor);
            return;
        }
        let before = self.tile(place);
        let is_bare = self.grown_at(place).is_none() && !tile_is_solid(self, before);
        let tile = if is_bare { before } else { self.bare(place) };
        self.put(state, place, tile);
        self.let_live(state, place, true);
    }

    /// The floor that furniture stands on.
    fn floor_below(&self, state: &GameState, place: TilePlace) -> Option<Tile> {
        let now = state.land_tile(place)?;
        let below = self.builds.iter().find_map(|build| match build {
            BuildTiles::Standing(all) => all.iter().find(|(_, own)| *own == now),
            _ => None,
        })?;
        let is_floor =
            |build: &BuildTiles| matches!(build, BuildTiles::Flat(own) if *own == below.0);
        self.builds.iter().any(is_floor).then_some(below.0)
    }

    /// Whether the hero can sleep at a tile.
    #[must_use]
    pub fn is_bed(&self, state: &GameState, place: TilePlace) -> bool {
        let build = self.build_at(state, place);
        build.is_some_and(|build| matches!(self.nature.builds[build], Build::Bed(_)))
    }

    /// How far the light reaches that the hero put on a tile.
    pub(super) fn light_at(&self, state: &GameState, place: TilePlace) -> Option<i64> {
        match self.nature.builds[self.build_at(state, place)?] {
            Build::Light(_, reach) => Some(reach),
            _ => None,
        }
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

/// Makes the tiles of everything that can be built on a land. `bare` is the bare
/// ground of each biome, with its name.
pub(super) fn builds_of(
    looks: &mut Looks,
    builds: &[Build],
    bare: impl Iterator<Item = (&'static str, Tile)>,
) -> Vec<BuildTiles> {
    let mut grounds: Vec<_> = bare.map(|(name, tile)| (name.to_owned(), tile)).collect();
    let mut all: Vec<Option<BuildTiles>> = vec![None; builds.len()];
    let stands = |build: &Build| matches!(build, Build::Bed(_) | Build::Light(..));
    // Floors come first, as furniture stands on them.
    for is_last in [false, true] {
        for (own, build) in all.iter_mut().zip(builds) {
            if stands(build) != is_last {
                continue;
            }
            let tiles = BuildTiles::new(looks, build, &grounds);
            if let (Build::Floor(block), BuildTiles::Flat(tile)) = (build, &tiles) {
                grounds.push((block.name.to_owned(), *tile));
            }
            *own = Some(tiles);
        }
    }
    all.into_iter().flatten().collect()
}

impl Build {
    /// How it looks when it stands alone.
    fn image(&self) -> Arc<Image> {
        match self {
            Self::Wall(block) => block.alone(),
            Self::Floor(block) | Self::Bridge(block) => block.floor(),
            Self::Door(block) => block.door(false),
            Self::Bed(name) | Self::Light(name, _) => pictures(name)[0].clone(),
        }
    }
}
