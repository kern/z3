//! The Endless Wilds: a world of its own for each game, with plains, woods,
//! deserts, marshes, snow and mountains, as far as anyone can walk.

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Arrival, Ground, TilePlace};

use z3_kit::adventure::{Adventure, Region};
use z3_kit::blocks::{Block, Grain};
use z3_kit::cast::{Act, Cast, Kind, Lift, kind};
use z3_kit::natives::Native;
use z3_kit::soils::Soil;
use z3_kit::sounds;
use z3_kit::stage::{self, Beginning, standing_on};
use z3_kit::tale::Tale;
use z3_kit::things::What;
use z3_kit::wilds::{
    Biome, Clearing, Climate, Home, Landmark, Lie, Nature, Patches, Plant, Resident, Wave, Wilds,
};
use z3_kit::worlds::{self, Made};

mod words {
    z3_kit::words! {
        GREETING = "This world has no end,\n\
    and nobody has seen it\n\
    before you. Go and look!";
    }
}

/// The world goes on for billions of tiles to every side.
const START: TilePlace = (0, 0);

/// Everyone who lives in the wild. Their numbers are their places here.
static CAST: Cast = Cast::new(
    &[
        kind(b'c', "crab", 16, (2, 1), Act::Scuttle),
        kind(b'e', "beetle", 20, (4, 1), Act::Scuttle),
        kind(b'h', "hopper", 16, (6, 1), Act::Leap),
        kind(b'o', "boar", 22, (8, 1), Act::March(What::Rock)),
        kind(b'b', "bat", 14, (2, 1), Act::Flutter(None)),
        kind(b'm', "mummy", 19, (10, 1), Act::Like(Native::Sandman)),
        kind(b's', "slime", 16, (4, 1), Act::Hop(48)),
        kind(b'r', "spitter", 20, (4, 1), Act::Spit(What::Rock)),
        kind(b'q', "penguin", 24, (8, 1), Act::Slide),
        kind(b'g', "guard", 27, (14, 1), Act::Charge(18)),
        Kind {
            lift: Lift::Hover {
                high: 6,
                sway: 3,
                pace: 8,
            },
            shadow: true,
            ..kind(b'f', "firebat", 14, (6, 1), Act::Flutter(Some(What::Fire)))
        },
        kind(b'k', "skeleton", 19, (8, 1), Act::Dodge),
    ],
    1,
);

const fn lives(kind: u8, apart: i64, homes: &'static [Home]) -> Resident {
    Resident { kind, apart, homes }
}

const fn landmark(name: &'static str, solid: &'static [&'static str], rare: u64) -> Landmark {
    Landmark {
        name,
        solid,
        rare,
        color: None,
    }
}

const fn plant(name: &'static str, ground: Ground, often: u64) -> Plant {
    Plant {
        name,
        color: None,
        ground,
        often,
    }
}

const BIG: &[&str] = &["####", "####", "####", "####", ".##."];
const ROUND: &[&str] = &["##", "##"];
const WIDE: &[&str] = &["####", "####", "####"];
const PINE: &[&str] = &["..", "##", "##"];
const TALL: &[&str] = &[".", "#"];

const PLAINS: &str = "Plains";
const WOODS: &str = "Deep Woods";
const DESERT: &str = "Desert";
const MARSH: &str = "Marsh";
const SNOW: &str = "Snowfields";
const MOUNTAINS: &str = "Mountains";

const ANY: [f64; 2] = [0.0, 1.0];
/// Nothing but the start is here unless nothing else fits.
const NOWHERE: [f64; 2] = [2.0, 2.0];

static BIOMES: [Biome; 6] = [
    Biome {
        name: PLAINS,
        song: sounds::ISLE_SONG,
        soil: Soil::Grass,
        climate: Climate {
            warm: NOWHERE,
            wet: NOWHERE,
            high: NOWHERE,
        },
        landmarks: &[],
        plants: &[],
        crags: None,
    },
    Biome {
        name: MOUNTAINS,
        song: sounds::MOUNTAIN_SONG,
        soil: Soil::Stone,
        climate: Climate {
            warm: ANY,
            wet: ANY,
            high: [0.66, 1.0],
        },
        landmarks: &[landmark("boulder", WIDE, 4)],
        plants: &[plant("rock", Ground::Stone, 30)],
        crags: Some(Block {
            name: "crag",
            top: [164, 152, 156],
            front: [112, 90, 90],
            grain: Grain::Rock,
        }),
    },
    Biome {
        name: SNOW,
        song: sounds::SNOW_SONG,
        soil: Soil::Snow,
        climate: Climate {
            warm: [0.0, 0.38],
            wet: ANY,
            high: ANY,
        },
        landmarks: &[
            landmark("snowy-pine", PINE, 2),
            Landmark {
                color: Some([206, 222, 240]),
                ..landmark("stone", ROUND, 6)
            },
        ],
        plants: &[
            Plant {
                color: Some([190, 208, 232]),
                ..plant("bush", Ground::Wall, 14)
            },
            plant("ice-shard", Ground::Wall, 8),
        ],
        crags: None,
    },
    Biome {
        name: DESERT,
        song: sounds::DESERT_SONG,
        soil: Soil::Sand,
        climate: Climate {
            warm: [0.61, 1.0],
            wet: [0.0, 0.55],
            high: ANY,
        },
        landmarks: &[
            landmark("cactus", TALL, 2),
            Landmark {
                color: Some([206, 150, 96]),
                ..landmark("boulder", WIDE, 8)
            },
        ],
        plants: &[
            plant("bones", Ground::Open, 5),
            plant("small-cactus", Ground::Wall, 14),
            Plant {
                color: Some([186, 150, 90]),
                ..plant("stubble", Ground::Open, 24)
            },
        ],
        crags: None,
    },
    Biome {
        name: MARSH,
        song: sounds::HOLLOW_SONG,
        soil: Soil::Mud,
        climate: Climate {
            warm: [0.52, 1.0],
            wet: [0.58, 1.0],
            high: ANY,
        },
        landmarks: &[landmark("dead-tree", ROUND, 2)],
        plants: &[
            plant("reeds", Ground::Open, 110),
            plant("mushroom", Ground::Open, 18),
        ],
        crags: None,
    },
    Biome {
        name: WOODS,
        song: sounds::WOODS_SONG,
        soil: Soil::Moss,
        climate: Climate {
            warm: ANY,
            wet: [0.5, 1.0],
            high: ANY,
        },
        landmarks: &[landmark("big-tree", BIG, 2), landmark("pine", PINE, 1)],
        plants: &[
            Plant {
                color: Some([58, 128, 66]),
                ..plant("bush", Ground::Wall, 50)
            },
            plant("mushroom", Ground::Open, 22),
        ],
        crags: None,
    },
];

const fn wave(size: i64, layer: i64, part: f64) -> Wave {
    Wave { size, layer, part }
}

/// Wide lands with bays and lakes.
const LIE: Lie = Lie {
    relief: &[wave(70, 0, 0.5), wave(24, 300, 0.38), wave(7, 77, 0.24)],
    deep: 0.42,
    shallow: 0.5,
    home_rise: 0.3,
    home_slope: 0.03,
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
    warmth: &[wave(90, 11_000, 0.8), wave(9, 11_050, 0.2)],
    wetness: &[wave(70, 12_000, 0.8), wave(9, 12_050, 0.2)],
    height: &[wave(48, 13_000, 0.8), wave(9, 13_050, 0.2)],
    home_biome: 12.0,
    home_edge: wave(6, 14_000, 14.0),
    room: 9,
    island_room: 26,
};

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
};

static WORLDS: Made<Wilds> = Made::new(|seed| Wilds::new(&NATURE, seed));

/// The land of the world that the hero is in.
#[must_use]
pub fn wilds(state: &GameState) -> &'static Wilds {
    WORLDS.get(worlds::seed_of(worlds::home(state)))
}

static ADVENTURE: Adventure = Adventure {
    words: words::ALL,
    swims: true,
    worlds: Some(|seed| WORLDS.get(seed)),
    region: Some(|state| {
        let (number, biome) = wilds(state).biome_at(stage::hero_tile(state))?;
        Some(Region {
            number: number as i64,
            name: biome.name,
            song: biome.song,
        })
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
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use z3_engine::overworld::land::Land;

    use super::*;

    #[test]
    fn nothing_large_is_cut_off() {
        for seed in [0, 5] {
            let land = WORLDS.get(seed);
            let cuts = land.looks().cuts(land, [-150..150, -150..150]);
            assert!(cuts.is_empty(), "{cuts:?}");
        }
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
