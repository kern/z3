//! The Endless Wilds: a world of its own for each game, with plains, woods,
//! deserts, marshes, snow and mountains, as far as anyone can walk.

mod biomes;
mod cast;
pub mod crafts;
mod sites;
mod words;

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Arrival, TilePlace, WidePlace};

use z3_kit::adventure::{Adventure, Below, Doors, Endless};
use z3_kit::bestiary;
use z3_kit::cast::Kind;
use z3_kit::days::Days;
use z3_kit::dungeon::{Works, fall};
use z3_kit::sounds;
use z3_kit::stage::{Beginning, standing_on};
use z3_kit::tale::Tale;
use z3_kit::things::What;
use z3_kit::wilds::{Clearing, Home, Lie, Nature, Patches, Resident, Wave, Wilds};
use z3_kit::worlds::{self, Made};

use biomes::{BIG, BIOMES, DESERT, MARSH, MOUNTAINS, PLAINS, ROUND, SNOW, WOODS, landmark};
use cast::{CAST, CUSTOMS, DUNGEONS};

/// The world goes on for billions of tiles to every side.
const START: TilePlace = (0, 0);

const fn lives(kind: u8, apart: i64, homes: &'static [Home]) -> Resident {
    Resident { kind, apart, homes }
}

const fn wave(size: i64, layer: i64, part: f64) -> Wave {
    Wave { size, layer, part }
}

/// Wide lands with bays and lakes.
const LIE: Lie = Lie {
    relief: &[wave(70, 0, 0.5), wave(24, 300, 0.38), wave(7, 77, 0.24)],
    deep: 0.4,
    shallow: 0.47,
    home_rise: 0.9,
    home_slope: 0.025,
    worn: Patches {
        waves: &[wave(9, 500, 0.7), wave(4, 900, 0.3)],
        above: 0.6,
    },
    tall_grass: Patches {
        waves: &[wave(8, 3000, 1.0)],
        above: 0.62,
    },
    crags: Patches {
        waves: &[wave(8, 21_000, 0.65), wave(3, 22_000, 0.35)],
        above: 0.5,
    },
    bushes: 9,
    warmth: &[wave(140, 11_000, 0.8), wave(9, 11_050, 0.2)],
    wetness: &[wave(110, 12_000, 0.8), wave(9, 12_050, 0.2)],
    height: &[wave(80, 13_000, 0.8), wave(9, 13_050, 0.2)],
    home_biome: 30.0,
    home_edge: wave(6, 14_000, 14.0),
    room: 9,
    island_room: 26,
};

const EVERYWHERE: &[Home] = &[
    Home::In(PLAINS),
    Home::In(WOODS),
    Home::In(DESERT),
    Home::In(MARSH),
    Home::In(SNOW),
    Home::In(MOUNTAINS),
];

static NATURE: Nature = Nature {
    start: START,
    landmarks: &[
        landmark("big-tree", BIG, 2),
        landmark("round-tree", ROUND, 3),
        landmark("stone", ROUND, 9),
    ],
    islands: &[],
    residents: &[
        lives(0, 9, &[Home::Shore]),
        lives(1, 14, &[Home::In(PLAINS)]),
        lives(2, 12, &[Home::In(WOODS)]),
        lives(3, 14, &[Home::In(WOODS)]),
        lives(4, 13, &[Home::In(MOUNTAINS), Home::In(WOODS)]),
        lives(5, 11, &[Home::In(DESERT)]),
        lives(6, 9, &[Home::In(MARSH)]),
        lives(7, 13, &[Home::In(MARSH), Home::In(DESERT)]),
        lives(8, 10, &[Home::In(SNOW)]),
        lives(9, 16, &[Home::In(MOUNTAINS)]),
        lives(10, 15, &[Home::In(MOUNTAINS)]),
        lives(11, 16, &[Home::In(SNOW)]),
        // Only at night.
        lives(cast::GHOUL, 14, EVERYWHERE),
        lives(cast::SHADE, 19, EVERYWHERE),
    ],
    trail: None,
    lie: LIE,
    clearing: Clearing {
        earth: 2,
        plants: 3,
        landmarks: 4,
        tall_grass: 5,
        residents: 8,
    },
    biomes: &BIOMES,
    sites: sites::SITES,
    builds: &crafts::BUILDS,
};

static WORLDS: Made<Wilds> = Made::new(|seed| Wilds::new(&NATURE, seed));

/// The land of a world.
#[must_use]
pub fn world(seed: u64) -> &'static Wilds {
    WORLDS.get(seed)
}

/// The land of the world that the hero is in.
#[must_use]
pub fn wilds(state: &GameState) -> &'static Wilds {
    WORLDS.get(worlds::seed_of(worlds::home(state)))
}

static BELOW: Made<Option<Works>> =
    Made::new(|land| WORLDS.get(worlds::seed_of(land)).dig(land, CUSTOMS));

/// A day takes ten minutes, and two and a half of them are night.
pub static DAYS: Days = Days {
    length: 36_000,
    dusk: 21_600,
    night: 24_300,
    dawn: 33_300,
    color: [10, 12, 48],
    dark: 178,
    sight: 54,
    prowlers: cast::PROWLERS,
    rests: words::BED,
    wakes: words::MORNING,
};

static ADVENTURE: Adventure = Adventure {
    words: words::ALL,
    swims: true,
    is_won: Some(|state| state.flag(cast::KING_FELL)),
    won: words::WON,
    endless: Some(Endless {
        world,
        trade: Some(&sites::TRADE),
        crafts: Some(&crafts::CRAFTS),
        days: Some(&DAYS),
    }),
    below: Some(Below {
        dungeons: &DUNGEONS,
        doors: Doors::Endless,
        song: sounds::HOLLOW_SONG,
        ruler_song: sounds::BOSS_SONG,
    }),
    ..Adventure::on(
        "The Endless Wilds",
        || WORLDS.get(0),
        Beginning {
            arrival: Arrival {
                land: 0,
                place: standing_on(START),
            },
            hearts: 6,
            song: sounds::ISLE_SONG,
            greeting: words::GREETING,
        },
        &CAST,
    )
};

#[derive(Debug)]
pub struct EndlessWilds;

impl Tale for EndlessWilds {
    fn adventure() -> &'static Adventure {
        &ADVENTURE
    }
    fn on_ruler_fallen(state: &mut GameState, ruler: &'static Kind, place: WidePlace) {
        if ruler.letter == bestiary::KING.letter {
            state.set_flag(cast::KING_FELL, true);
        }
        if let Some(dungeon) = DUNGEONS.current(state) {
            fall(state, &CAST, dungeon, place, &[What::BigHeart]);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use z3_engine::overworld::land::{Ground, Land};

    use z3_kit::meadow::places_in;
    use z3_kit::worlds::Plot;

    use super::*;

    #[test]
    fn nothing_large_is_cut_off() {
        for seed in [0, 5] {
            let land = WORLDS.get(seed);
            let cuts = land.looks().cuts(land, [-150..150, -150..150]);
            assert!(cuts.is_empty(), "{cuts:?}");
        }
    }

    /// The hero begins on the square of a village, where someone sells, someone
    /// knows the way, and a sign does too.
    #[test]
    fn every_world_begins_in_a_village() {
        for seed in 0..40 {
            let land = WORLDS.get(seed);
            let home = land.place_at(START).expect("a place at the start");
            assert_eq!(home.middle, START);
            let kinds: Vec<u8> = home.folk().iter().map(|one| one.1).collect();
            assert!(kinds.contains(&cast::WISE) && kinds.contains(&cast::SELLER));
            let (columns, rows) = home.site.size;
            for place in places_in(home.corner, (columns, rows)) {
                let ground = land.look(land.tile(place)).ground;
                let is_dry = !matches!(
                    ground,
                    Ground::DeepWater | Ground::ShallowWater | Ground::Quarters(_)
                );
                assert!(is_dry, "world {seed} has water at {place:?}");
            }
        }
    }

    /// What is below is different everywhere, can always be made, and the way
    /// to its door is free.
    #[test]
    fn there_is_something_below_every_door() {
        const PLOTS: i16 = 5;
        let mut plans = BTreeSet::new();
        let mut doors = 0;
        for seed in 1..4 {
            let land = WORLDS.get(seed);
            let plots = (-PLOTS..=PLOTS)
                .flat_map(|row| (-PLOTS..=PLOTS).map(move |column| Plot { column, row }));
            for place in plots.filter_map(|plot| land.place_of(plot)) {
                let Some(outside) = place.outside() else {
                    continue;
                };
                let below = worlds::below(seed, place.plot);
                assert_eq!(
                    place.door().and_then(|door| land.land_behind(door)),
                    Some(below)
                );
                assert_eq!(land.outside(below), Some(outside));
                assert_eq!(land.look(land.tile(outside)).ground, Ground::Open);
                let works = DUNGEONS.land(below).expect("something below");
                assert_eq!(works.plan.name, place.name);
                plans.insert(works.plan.edition());
                doors += 1;
            }
        }
        assert!(doors > 30, "only {doors} doors");
        assert_eq!(plans.len(), doors);
    }

    /// Nobody has to walk for an hour to see something else.
    #[test]
    fn every_world_has_every_biome_not_far_away() {
        for seed in 0..12 {
            let land = WORLDS.get(seed);
            let places = (-25..=25).flat_map(|row| (-25..=25).map(move |column| (column, row)));
            let found = places.filter_map(|(column, row)| {
                let place = (column * 16, row * 16);
                let ground = land.look(land.tile(place)).ground;
                let is_dry = !matches!(ground, Ground::DeepWater | Ground::ShallowWater);
                is_dry.then(|| land.biome_at(place))?.map(|found| found.0)
            });
            let found: BTreeSet<_> = found.collect();
            assert!(
                found.len() == BIOMES.len(),
                "world {seed} has only {found:?}"
            );
        }
    }
}
