//! Far Shores: seven pearls lie on the islands of a sea without an end.
//!
//! The land is made up from its places' numbers. The hero starts billions of
//! steps from its corner, where 16 or 32 bits could not say where they are.

use std::ops::Range;
use std::sync::{Arc, LazyLock};

use z3_engine::artwork::{Depth, Image};
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::integration::IntegratedGame;
use z3_engine::land::{Arrival, Ground, Inhabitant, Land, TILE_SIZE, Tile, TileLook, TilePlace};
use z3_engine::quest::{ActiveQuest, Quest};
use z3_engine::scenes::QuestScenes;
use z3_engine::sprite_state::SpriteInitialProperties;

use crate::art::{self, scatter};
use crate::kit::{self, Beginning, Host, facts, standing_on};
use crate::sheet::{picture, pictures};
use crate::{pilot, sounds};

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

const DEEP: Tile = 0;
const SHALLOW: Tile = 1;
const SAND: Tile = 2;
const GRASS: Tile = 3;
const FLOWERS: Tile = 4;
const BUSH: Tile = 5;
const TREE: Tile = 6;
const ROCK: Tile = 7;
const STUBBLE: Tile = 8;
const KINDS: usize = 9;
const VARIANTS: u64 = 4;
/// The number of a tile also says how it looks in detail.
const VARIANT: u32 = 40;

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
    kit::content(&[GREETING, DONE])
}

#[derive(Debug)]
struct Sea {
    looks: Vec<TileLook>,
    pearls: Vec<TilePlace>,
}

static SEA: LazyLock<Sea> = LazyLock::new(|| Sea {
    looks: (0..KINDS as u64)
        .flat_map(|kind| (0..VARIANTS).map(move |variant| look(kind, variant as i64)))
        .collect(),
    pearls: pearl_places(),
});

fn look(kind: Tile, variant: i64) -> TileLook {
    let variant = variant as usize;
    let one = |name: &str| vec![picture(name)];
    let some = |name: &str| vec![pictures(name)[variant].clone()];
    let (ground, images) = match kind {
        DEEP if variant == 0 => (Ground::DeepWater, pictures("ripples")),
        DEEP => (Ground::DeepWater, pictures("deep")),
        SHALLOW => (Ground::ShallowWater, pictures("shallow")),
        SAND => (Ground::Open, some("sand")),
        FLOWERS => (Ground::Open, some("flowers")),
        BUSH => (Ground::Bush, one("bush")),
        TREE => (Ground::Wall, one("tree")),
        ROCK => (Ground::Wall, one("rock")),
        STUBBLE => (Ground::Open, one("stubble")),
        _ => (Ground::Open, some("grass")),
    };
    TileLook {
        ground,
        images,
        above: (kind == TREE).then(|| picture("treetop")),
        becomes: (kind == BUSH).then_some(STUBBLE),
        hides: 0,
    }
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

fn kind_at(place: TilePlace) -> Tile {
    let distance = place.0.abs_diff(START.0).max(place.1.abs_diff(START.1));
    // The hero starts on an island.
    let home = (0.3 - distance as f64 * 0.04).max(0.0);
    let height = hills(place, 13, 0) * 0.7 + hills(place, 5, 77) * 0.3 + home;
    let chance = scatter(place.0, place.1) % 100;
    match height {
        ..0.42 => DEEP,
        ..0.48 => SHALLOW,
        ..0.55 if chance < 4 && distance > 3 => ROCK,
        ..0.55 => SAND,
        _ if distance <= 3 => GRASS,
        _ => match chance {
            0..12 => TREE,
            12..24 => BUSH,
            24..34 => FLOWERS,
            _ => GRASS,
        },
    }
}

/// Each pearl lies some way from the one before.
fn pearl_places() -> Vec<TilePlace> {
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
        let around = (0..40i64).flat_map(|reach| {
            (-reach..=reach).flat_map(move |down| (-reach..=reach).map(move |x| (x, down)))
        });
        let mut near = around.map(|(across, down)| (middle.0 + across, middle.1 + down));
        let place = near.find(|&place| kind_at(place) == SAND && !places.contains(&place));
        places.push(place.expect("there is sand on every shore"));
    }
    places.split_off(1)
}

impl Land for Sea {
    fn tile(&self, place: TilePlace) -> Tile {
        kind_at(place) | (scatter(place.1, place.0) % VARIANTS) << VARIANT
    }

    fn look(&self, tile: Tile) -> &TileLook {
        let kind = tile & ((1 << VARIANT) - 1);
        &self.looks[(kind * VARIANTS + (tile >> VARIANT)) as usize]
    }

    fn inhabitants(&self, [columns, rows]: [Range<i64>; 2]) -> Vec<Inhabitant> {
        const APART: i64 = 11;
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
            let distance = tile.0.abs_diff(START.0).max(tile.1.abs_diff(START.1));
            kind_at(tile) == SAND && distance > 6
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
            kit::thing()
        } else {
            kit::enemy(1)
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
        kit::play(memory, sounds::CUT);
    }
}

#[derive(Debug, Default)]
pub struct Scenes;

struct Pictures {
    pearl: Arc<Image>,
    crab: Vec<Arc<Image>>,
}

static PICTURES: LazyLock<Pictures> = LazyLock::new(|| Pictures {
    pearl: picture("pearl"),
    crab: pictures("crab"),
});

impl QuestScenes for Scenes {
    type Action = core::convert::Infallible;

    fn run_module(
        runner: &mut IntegratedGame<'_, '_, Host<'_, Self>>,
        game: &mut Game<'_>,
        _module: u8,
    ) {
        kit::begin(runner, game, &BEGINNING);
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
            kit::show(state, &art::SHADOW, (x + 1, y + 11), Depth::Characters);
            kit::stand(state, &pictures.pearl, (x + 8, y + 13 - height));
            if kit::is_taken(host, game, slot) {
                let state = game.bytes_mut();
                state.set_return_place(standing_on(kit::hero_tile(state)));
                state.set_flag(facts::SAVE, true);
            }
            return;
        }
        let image = &pictures.crab[usize::from(turn / 8 % 2)];
        kit::stand(game.bytes_mut(), image, (x + 8, y + 14));
        kit::prowl(host, game, slot, (10, 56));
    }

    fn end_turn(_host: &mut Host<'_, Self>, game: &mut Game<'_>) {
        kit::end_turn(game, &BEGINNING);
        let state = game.bytes_mut();
        if state.current_land().is_none() {
            return;
        }
        let found = pearls_found(state);
        kit::write(
            state,
            &format!("Pearls {found}/{PEARLS}"),
            8,
            20,
            kit::LIGHT,
        );
        if let Some(goal) = nearest_pearl(state) {
            let here = kit::hero_tile(state);
            show_needle(
                state,
                (goal.0.saturating_sub(here.0), goal.1.saturating_sub(here.1)),
            );
        }
        let (column, row) = kit::hero_tile(state);
        kit::write(state, &format!("{column}, {row}"), 8, 210, [190, 214, 236]);
        if found == PEARLS && !state.flag(facts::WON) && kit::is_playing(state) {
            state.set_flag(facts::WON, true);
            state.set_flag(facts::SAVE, true);
            kit::play(state, sounds::WON);
            kit::say(game, 1);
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
    kit::show_on_screen(state, &image, 224, 6);
    kit::write(state, &format!("{length:.0}"), 226, 32, kit::LIGHT);
}

#[must_use]
pub fn pearls_found(state: &GameState) -> u64 {
    (0..PEARLS)
        .map(|number| u64::from(state.is_gone(0, number)))
        .sum()
}

fn nearest_pearl(state: &GameState) -> Option<TilePlace> {
    let here = kit::hero_tile(state);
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
