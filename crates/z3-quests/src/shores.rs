//! Far Shores: seven pearls lie on the islands of a sea without an end.
//!
//! The land is made up from its places' numbers. The hero starts billions of
//! steps from its corner, where 16 or 32 bits could not say where they are.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use z3_engine::artwork::{Depth, Image};
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::integration::IntegratedGame;
use z3_engine::land::{Arrival, Ground, Inhabitant, Land, TILE_SIZE, Tile, TileLook, TilePlace};
use z3_engine::quest::{ActiveQuest, Quest};
use z3_engine::scenes::QuestScenes;
use z3_engine::sprite_state::SpriteInitialProperties;

use z3_kit::art::{self, scatter};
use z3_kit::sheet::{flashing, picture, pictures};
use z3_kit::stage::{self, Beginning, Host, facts, standing_on};
use z3_kit::terrain::{ALL, Looks, Piece, corners};
use z3_kit::{habits, pilot, sounds};

pub const QUEST: ActiveQuest = ActiveQuest::new(&FarShores);
pub const PEARLS: u64 = 7;
/// Tiles from the corner of the land.
pub const START: TilePlace = (5_000_000_000, -7_000_000_000);

const GREETING: &str = "Seven pearls lie on the\n\
shores of this sea. The\n\
needle shows you the way.";
const DONE: &str = "All seven pearls! The sea\n\
goes on forever. Swim as\n\
far as you like.";

const PEARL: u8 = 0;
const CRAB: u8 = 1;

const BEGINNING: Beginning = Beginning {
    arrival: Arrival {
        land: 0,
        place: standing_on(START),
    },
    hearts: 4,
    song: sounds::SHORES_SONG,
    greeting: 0,
};

#[must_use]
pub fn content() -> Vec<u8> {
    stage::content(&[GREETING, DONE])
}

/// Something large and how it is placed: 1 in `rare` cells of the land has it.
struct Landmark {
    name: &'static str,
    solid: &'static [&'static str],
    rare: u64,
}

/// What stands on grass.
const LANDMARKS: [Landmark; 5] = [
    Landmark {
        name: "big-tree",
        solid: &["####", "####", "####", "####", ".##."],
        rare: 2,
    },
    Landmark {
        name: "round-tree",
        solid: &["##", "##"],
        rare: 3,
    },
    Landmark {
        name: "stone",
        solid: &["##", "##"],
        rare: 7,
    },
    Landmark {
        name: "boulder",
        solid: &["####", "####", "####"],
        rare: 14,
    },
    Landmark {
        name: "statue",
        solid: &["##", "##", "##"],
        rare: 9,
    },
];
/// Islands with cliffs all around, far from every shore.
const ISLANDS: [Landmark; 2] = [
    Landmark {
        name: "cape",
        solid: &[
            ".....#########.....",
            "....###########....",
            "...#############...",
            "..###############..",
            ".#################.",
            "###################",
            "###################",
            "###################",
            "###################",
            "###################",
            "###################",
            "###################",
            "###################",
            "###################",
            "###################",
            ".#################.",
            "..###############..",
            "...####.....####...",
        ],
        rare: 2,
    },
    Landmark {
        name: "isle",
        solid: &[
            "...######...",
            "..########..",
            ".##########.",
            "############",
            "############",
            "############",
            "############",
            "############",
            ".##########.",
            "..########..",
            "...######...",
        ],
        rare: 2,
    },
];
/// Landmarks have cells of so many tiles, at most one in each.
const CELL: i64 = 9;
const ISLAND_CELL: i64 = 26;
/// So many spots in a cell are tried.
const TRIES: i64 = 6;

/// The numbers of the tiles.
#[derive(Debug)]
struct Tiles {
    grass: [Tile; 4],
    flowers: [Tile; 4],
    dirt: [Tile; 4],
    shallow: [Tile; 4],
    deep: Tile,
    ripples: [Tile; 2],
    bank: [Tile; ALL + 1],
    shoal: [Tile; ALL + 1],
    path: [Tile; ALL + 1],
    tall: Tile,
    tufts: [Tile; 4],
    bush: Tile,
    rock: Tile,
    landmarks: Vec<Piece>,
    islands: Vec<Piece>,
}

/// So many columns and rows of tiles are kept.
const KNOWN: i64 = 256;

/// What stands in a cell: where its corner is, and what.
type Standing = Option<(TilePlace, Piece)>;

#[derive(Debug)]
struct Sea {
    looks: Looks,
    tiles: Tiles,
    pearls: Vec<TilePlace>,
    /// Cells that were looked at before.
    cells: [Mutex<HashMap<TilePlace, Standing>>; 2],
    /// Tiles that were looked at last, each at the remainders of its place.
    known: Mutex<Vec<Option<(TilePlace, Tile)>>>,
}

static SEA: LazyLock<Sea> = LazyLock::new(|| {
    let mut looks = Looks::default();
    let tiles = tiles(&mut looks);
    let mut sea = Sea {
        looks,
        tiles,
        pearls: Vec::new(),
        cells: Default::default(),
        known: Mutex::new(vec![None; (KNOWN * KNOWN) as usize]),
    };
    sea.pearls = sea.pearl_places();
    sea
});

fn tiles(looks: &mut Looks) -> Tiles {
    const OPEN: u8 = 0;
    const DEEP: u8 = 8;
    const SHALLOW: u8 = 9;
    let images = pictures("ripples");
    let ripples = |first: usize| TileLook {
        ground: Ground::DeepWater,
        images: images[first..first + 3].to_vec(),
        ..TileLook::default()
    };
    let grass = picture("grass-1");
    let stubble = looks.still(Ground::Open, picture("stubble"));
    looks.call("stubble", stubble);
    let mown = looks.still(Ground::Open, picture("mown"));
    looks.call("mown", mown);
    let cut = |ground: Ground, name: &str, becomes: Tile| TileLook {
        ground,
        images: vec![picture(name)],
        becomes: Some(becomes),
        ..TileLook::default()
    };
    Tiles {
        grass: looks.each(Ground::Open, "grass"),
        flowers: looks.each(Ground::Open, "flowers"),
        dirt: looks.each(Ground::Open, "sand"),
        shallow: looks.each(Ground::ShallowWater, "shallow"),
        deep: looks.still(Ground::DeepWater, picture("deep")),
        ripples: [looks.add(ripples(0)), looks.add(ripples(3))],
        bank: looks.border("bank", 0, [OPEN, SHALLOW]),
        shoal: looks.border("shoal", 0, [DEEP, SHALLOW]),
        path: looks.border("path", 0, [OPEN; 2]),
        tall: looks.add(cut(Ground::TallGrass, "tall", mown)),
        tufts: looks.each(Ground::Open, "tuft"),
        bush: looks.add(cut(Ground::Bush, "bush", stubble)),
        rock: looks.still(Ground::Wall, picture("rock")),
        landmarks: pieces(looks, &LANDMARKS, &grass),
        islands: pieces(looks, &ISLANDS, &grass),
    }
}

fn pieces(looks: &mut Looks, landmarks: &[Landmark], ground: &Image) -> Vec<Piece> {
    let piece = |landmark: &Landmark| looks.piece(landmark.name, ground, landmark.solid);
    landmarks.iter().map(piece).collect()
}

/// Smooth hills and valleys from 0 to 1, as wide as `size` tiles.
fn hills((column, row): TilePlace, size: i64, seed: i64) -> f64 {
    let corner = |across: i64, down: i64| {
        let (x, y) = (
            column.div_euclid(size) + across,
            row.div_euclid(size) + down,
        );
        (scatter(x + seed, y - seed) % 1000) as f64 / 999.0
    };
    let part = |place: i64| {
        let part = place.rem_euclid(size) as f64 / size as f64;
        part * part * (3.0 - 2.0 * part)
    };
    let (x, y) = (part(column), part(row));
    let above = corner(0, 0) * (1.0 - x) + corner(1, 0) * x;
    let below = corner(0, 1) * (1.0 - x) + corner(1, 1) * x;
    above * (1.0 - y) + below * y
}

/// The levels of the land.
const SEA_BED: u8 = 0;
const SHOAL: u8 = 1;
const DRY: u8 = 2;

fn from_start(place: TilePlace) -> u64 {
    place.0.abs_diff(START.0).max(place.1.abs_diff(START.1))
}

fn own_level(corner: TilePlace) -> u8 {
    // The hero starts on an island.
    let home = (0.3 - from_start(corner) as f64 * 0.03).max(0.0);
    let height = hills(corner, 15, 0) * 0.75 + hills(corner, 6, 77) * 0.25 + home;
    match height {
        ..0.42 => SEA_BED,
        ..0.5 => SHOAL,
        _ => DRY,
    }
}

fn around((column, row): TilePlace, reach: i64) -> impl Iterator<Item = TilePlace> {
    let rows = row - reach..=row + reach;
    rows.flat_map(move |row| (column - reach..=column + reach).map(move |column| (column, row)))
}

/// The level at a tile's top left corner. No tile has more than two.
fn level(corner: TilePlace) -> u8 {
    let own = own_level(corner);
    if own < DRY {
        return own;
    }
    let deep_near = around(corner, 1).any(|near| own_level(near) == SEA_BED);
    if deep_near { SHOAL } else { DRY }
}

/// Whether the grass is worn off at a tile's corner. Never next to water.
fn is_dirt(corner: TilePlace) -> bool {
    let worn = hills(corner, 9, 500) * 0.7 + hills(corner, 4, 900) * 0.3;
    let home = from_start(corner) <= 2;
    (home || worn > 0.6) && around(corner, 1).all(|near| level(near) == DRY)
}

fn is_grass(place: TilePlace) -> bool {
    corners(place, |corner| level(corner) == DRY) == ALL && corners(place, is_dirt) == 0
}

fn is_dirt_tile(place: TilePlace) -> bool {
    corners(place, is_dirt) == ALL
}

fn is_tall(place: TilePlace) -> bool {
    hills(place, 8, 3000) > 0.62 && from_start(place) > 5 && is_grass(place)
}

/// Bushes grow in twos and threes.
fn has_bush((column, row): TilePlace) -> bool {
    let chance = scatter(column.div_euclid(3), row.div_euclid(2) + 40_000) % 100;
    let single = scatter(column, row + 70_000) % 100;
    from_start((column, row)) > 3 && (chance < 9 && single < 75 || single < 2)
}

fn cell_of((column, row): TilePlace, size: i64) -> TilePlace {
    (column.div_euclid(size), row.div_euclid(size))
}

impl Sea {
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
            (&ISLANDS[..], &self.tiles.islands)
        } else {
            (&LANDMARKS[..], &self.tiles.landmarks)
        };
        let fits = |place: TilePlace| {
            if island {
                corners(place, |corner| level(corner) == SEA_BED) == ALL
            } else {
                is_grass(place) && from_start(place) > 4
            }
        };
        (0..)
            .zip(kinds.iter().zip(pieces))
            .find_map(|(number, (kind, piece))| {
                let chance = scatter(cell.0 + number * 1000, cell.1 - 9000);
                if !chance.is_multiple_of(kind.rare) {
                    return None;
                }
                let spots = (0..TRIES).map(|attempt| {
                    let chance = scatter(cell.0 * TRIES + attempt, cell.1 + number * 700);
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
        is_tall(place) && !around(place, 1).any(|near| self.landmark(near, false).is_some())
    }

    fn grass_tile(&self, place: TilePlace) -> Tile {
        let tiles = &self.tiles;
        if let Some(tile) = self.landmark(place, false) {
            return tile;
        }
        if has_bush(place) {
            return tiles.bush;
        }
        if self.has_tall(place) {
            return tiles.tall;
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
            return tiles.tufts[corner];
        }
        let chance = scatter(column, row);
        let detail = (chance / 128 % 4) as usize;
        // Flowers grow in beds.
        let bed = scatter(column.div_euclid(4), row.div_euclid(3) + 90_000).is_multiple_of(6);
        match chance % 100 {
            0..45 if bed => tiles.flowers[detail],
            0..2 if from_start(place) > 3 => tiles.rock,
            2..14 => tiles.grass[detail],
            _ => tiles.grass[0],
        }
    }

    /// Each pearl lies some way from the one before, on bare ground.
    fn pearl_places(&self) -> Vec<TilePlace> {
        let mut places = vec![START];
        for number in 0..PEARLS as i64 {
            let from = places[places.len() - 1];
            let turn = scatter(number, 3) % 628;
            let away = 24.0 + (scatter(number, 4) % 10) as f64;
            let (down, across) = (turn as f64 / 100.0).sin_cos();
            let middle = (
                from.0 + (across * away) as i64,
                from.1 + (down * away) as i64,
            );
            let mut near = (0..60).flat_map(|reach| around(middle, reach));
            let place = near.find(|&place| is_dirt_tile(place) && !places.contains(&place));
            places.push(place.expect("there is bare ground on every island"));
        }
        places.split_off(1)
    }
}

impl Sea {
    fn new_tile(&self, place: TilePlace) -> Tile {
        let tiles = &self.tiles;
        let chance = scatter(place.1, place.0);
        let detail = (chance / 128 % 4) as usize;
        let (dry, wet) = (
            corners(place, |corner| level(corner) == DRY),
            corners(place, |corner| level(corner) > SEA_BED),
        );
        match (dry, wet) {
            (0, 0) => match (self.landmark(place, true), chance % 100) {
                (Some(tile), _) => tile,
                (None, wave @ 0..8) => tiles.ripples[usize::from(wave < 3)],
                _ => tiles.deep,
            },
            (0, ALL) => tiles.shallow[if chance.is_multiple_of(5) { detail } else { 0 }],
            (0, _) => tiles.shoal[wet],
            (ALL, _) => match corners(place, is_dirt) {
                0 => self.grass_tile(place),
                ALL => tiles.dirt[if chance.is_multiple_of(3) { detail } else { 0 }],
                mixed => tiles.path[mixed],
            },
            // The border is between grass and the water in the other corners.
            _ => tiles.bank[ALL - dry],
        }
    }
}

impl Land for Sea {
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

    fn inhabitants(&self, [columns, rows]: [Range<i64>; 2]) -> Vec<Inhabitant> {
        const APART: i64 = 8;
        let within = |(column, row)| columns.contains(&column) && rows.contains(&row);
        let pearls = (0..)
            .zip(&self.pearls)
            .map(|(number, &tile)| (number, PEARL, tile));
        let cells =
            |tiles: &Range<i64>| tiles.start.div_euclid(APART)..=tiles.end.div_euclid(APART);
        let crabs = cells(&rows).flat_map(|row| cells(&columns).map(move |column| (column, row)));
        let crabs = crabs.map(|(column, row)| {
            let spot = scatter(column, row);
            let tile = (
                column * APART + (spot % APART as u64) as i64,
                row * APART + (spot / 16 % APART as u64) as i64,
            );
            (spot | 1 << 63, CRAB, tile)
        });
        let crabs = crabs.filter(|&(_, _, tile)| {
            let ground = |tile| self.look(self.tile(tile)).ground;
            let open = ground(tile) == Ground::Open;
            let by_the_sea = around(tile, 4).any(|near| ground(near) == Ground::ShallowWater);
            open && from_start(tile) > 6 && (by_the_sea || is_dirt_tile(tile))
        });
        pearls
            .chain(crabs)
            .filter(|&(_, _, tile)| within(tile))
            .map(|(number, kind, (column, row))| Inhabitant {
                number,
                kind,
                place: (column * TILE_SIZE, row * TILE_SIZE),
                returns: kind == CRAB,
            })
            .collect()
    }
}

#[derive(Debug)]
struct FarShores;

impl Quest for FarShores {
    fn name(&self) -> &'static str {
        "Far Shores"
    }
    fn land(&self, land: u64) -> Option<&'static dyn Land> {
        (land == 0).then(|| &*SEA as &dyn Land)
    }
    fn room_is_lit(&self, _memory: &GameState, _room: u16) -> bool {
        true
    }
    fn sprite_stats(&self, kind: u8) -> SpriteInitialProperties {
        if kind == PEARL {
            stage::thing()
        } else {
            stage::enemy(1)
        }
    }
    fn character_health(&self, kind: u8) -> Option<i64> {
        (kind == CRAB).then_some(2)
    }
    fn hit_strength(&self, _memory: &GameState, _slot: usize, _damage: u8) -> i64 {
        1
    }
    fn character_groups(&self) -> u8 {
        2
    }
    fn on_tile_worked(&self, memory: &mut GameState, _place: Arrival, _tile: Tile) {
        stage::play(memory, sounds::CUT);
    }
}

#[derive(Debug, Default)]
pub struct Scenes;

struct Pictures {
    pearl: Arc<Image>,
    crab: stage::Body,
}

static PICTURES: LazyLock<Pictures> = LazyLock::new(|| Pictures {
    pearl: picture("pearl"),
    crab: flashing("crab"),
});

impl QuestScenes for Scenes {
    type Action = core::convert::Infallible;

    fn run_module(
        runner: &mut IntegratedGame<'_, '_, Host<'_, Self>>,
        game: &mut Game<'_>,
        _module: u8,
    ) {
        stage::begin(runner, game, &BEGINNING);
        // The hero can swim.
        game.set_u8(at::LINK_ITEM_FLIPPERS, 1);
    }

    fn run_sprite(host: &mut Host<'_, Self>, game: &mut Game<'_>, slot: usize, kind: u8) {
        let (x, y) = game.memory().character_place(slot);
        let turn = game.get_u8(at::FRAME_COUNTER);
        let pictures = &*PICTURES;
        if kind == PEARL {
            let height = i64::from(turn / 8 % 4 % 3);
            let state = game.bytes_mut();
            stage::show(state, &art::SHADOW, (x + 1, y + 11), Depth::Characters);
            stage::stand(state, &pictures.pearl, (x + 8, y + 13 - height));
            if stage::is_taken(host, game, slot) {
                let state = game.bytes_mut();
                state.set_return_place(standing_on(stage::hero_tile(state)));
                state.set_flag(facts::SAVE, true);
            }
            return;
        }
        let image = usize::from(game.sprite(slot).graphics() & 1);
        stage::stand_hit(game, slot, &pictures.crab[image], (x + 8, y + 16));
        habits::scuttle(host, game, slot);
    }

    fn end_turn(_host: &mut Host<'_, Self>, game: &mut Game<'_>) {
        stage::end_turn(game, &BEGINNING);
        let state = game.bytes_mut();
        if state.current_land().is_none() {
            return;
        }
        let found = pearls_found(state);
        stage::write(
            state,
            &format!("Pearls {found}/{PEARLS}"),
            8,
            20,
            stage::LIGHT,
        );
        if let Some(goal) = nearest_pearl(state) {
            let here = stage::hero_tile(state);
            show_needle(
                state,
                (goal.0.saturating_sub(here.0), goal.1.saturating_sub(here.1)),
            );
        }
        let (column, row) = stage::hero_tile(state);
        stage::write(state, &format!("{column}, {row}"), 8, 210, [190, 214, 236]);
        if found == PEARLS && !state.flag(facts::WON) && stage::is_playing(state) {
            state.set_flag(facts::WON, true);
            state.set_flag(facts::SAVE, true);
            stage::play(state, sounds::WON);
            stage::say(game, 1);
        }
    }
}

fn show_needle(state: &mut GameState, (across, down): (i64, i64)) {
    const RADIUS: f32 = 10.0;
    let length = (across as f32).hypot(down as f32).max(1.0);
    let way = (across as f32 / length, down as f32 / length);
    let image = art::paint(24, 24, |x, y| {
        let (x, y) = (x as f32 - 11.5, y as f32 - 11.5);
        let along = x * way.0 + y * way.1;
        let beside = (y * way.0 - x * way.1).abs();
        let from_middle = x.hypot(y);
        if along.abs() < RADIUS && beside < (RADIUS - along.abs()) * 0.3 {
            if along > 0.0 {
                [236, 60, 60, 255]
            } else {
                [230, 230, 240, 255]
            }
        } else if from_middle < 11.5 {
            [24, 30, 60, if from_middle > 10.5 { 255 } else { 150 }]
        } else {
            [0; 4]
        }
    });
    stage::show_on_screen(state, &image, 224, 6);
    stage::write(state, &format!("{length:.0}"), 226, 32, stage::LIGHT);
}

#[must_use]
pub fn pearls_found(state: &GameState) -> u64 {
    (0..PEARLS)
        .map(|number| u64::from(state.is_gone(0, number)))
        .sum()
}

fn nearest_pearl(state: &GameState) -> Option<TilePlace> {
    let here = stage::hero_tile(state);
    let left = (0..)
        .zip(&SEA.pearls)
        .filter(|&(number, _)| !state.is_gone(0, number));
    left.map(|(_, &place)| place)
        .min_by_key(|place| place.0.abs_diff(here.0).max(place.1.abs_diff(here.1)))
}

/// The buttons to press now to find all pearls.
#[must_use]
pub fn autopilot(state: &GameState, turn: u64) -> u16 {
    pilot::read_on(state, turn)
        .unwrap_or_else(|| nearest_pearl(state).map_or(0, |goal| pilot::walk_to(state, goal, turn)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_large_is_cut_off() {
        for far in [0, 5_000_000_000] {
            let cuts = SEA.looks.cuts(&*SEA, [far - 200..far + 200, -200..200]);
            assert!(cuts.is_empty(), "{cuts:?}");
        }
    }
}
