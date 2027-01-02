//! What the parts of a world are like.

use z3_engine::overworld::land::Ground;
use z3_kit::blocks::{Block, Grain};
use z3_kit::soils::Soil;
use z3_kit::sounds;
use z3_kit::wilds::{Biome, Climate, Landmark, Plant};

pub const fn landmark(name: &'static str, solid: &'static [&'static str], rare: u64) -> Landmark {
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

pub const BIG: &[&str] = &["####", "####", "####", "####", ".##."];
pub const ROUND: &[&str] = &["##", "##"];
const WIDE: &[&str] = &["####", "####", "####"];
const PINE: &[&str] = &["..", "##", "##"];
const TALL: &[&str] = &[".", "#"];

pub const PLAINS: &str = "Plains";
pub const WOODS: &str = "Deep Woods";
pub const DESERT: &str = "Desert";
pub const MARSH: &str = "Marsh";
pub const SNOW: &str = "Snowfields";
pub const MOUNTAINS: &str = "Mountains";

const ANY: [f64; 2] = [0.0, 1.0];
/// Nothing but the start is here unless nothing else fits.
const NOWHERE: [f64; 2] = [2.0, 2.0];

pub static BIOMES: [Biome; 6] = [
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
