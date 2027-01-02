//! Far Shores: seven pearls lie on the islands of a sea without an end.
//!
//! The land is made up from its places' numbers. The hero starts billions of
//! steps from its corner, where 16 or 32 bits could not say where they are.

use std::sync::LazyLock;

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Arrival, Inhabitant, TILE_SIZE, TilePlace};

use z3_kit::adventure::Adventure;
use z3_kit::cast::{Act, Cast, Find, Kind, Lift, find, kind};
use z3_kit::goals::Goal;
use z3_kit::stage::{self, Beginning, standing_on};
use z3_kit::tale::Tale;
use z3_kit::wilds::{Home, Landmark, Nature, Resident, Trail, Wilds};
use z3_kit::{panel, sounds};

pub const PEARLS: u64 = 7;
/// Tiles from the corner of the land.
pub const START: TilePlace = (5_000_000_000, -7_000_000_000);

mod words {
    z3_kit::words! {
        GREETING = "Seven pearls lie on the\n\
    shores of this sea. The\n\
    needle shows you the way.";
        DONE = "All seven pearls! The sea\n\
    goes on forever. Swim as\n\
    far as you like.";
    }
}

/// Their numbers are their places in the cast.
const PEARL: u8 = 0;
const CRAB: u8 = 1;

static CAST: Cast = Cast::new(
    &[
        Kind {
            lift: Lift::Hover {
                high: 1,
                sway: 1,
                pace: 16,
            },
            shadow: true,
            ..find(b'p', "pearl", 13, Find::Beacon)
        },
        kind(b'c', "crab", 16, (2, 1), Act::Scuttle),
    ],
    1,
);

static ADVENTURE: Adventure = Adventure {
    words: words::ALL,
    swims: true,
    goals: &[Goal::All {
        called: "Pearls",
        of: pearls,
    }],
    won: words::DONE,
    ..Adventure::on(
        "Far Shores",
        || &*SEA,
        Beginning {
            arrival: Arrival {
                land: 0,
                place: standing_on(START),
            },
            hearts: 4,
            song: sounds::SHORES_SONG,
            greeting: words::GREETING,
        },
        &CAST,
    )
};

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
static NATURE: Nature = Nature {
    start: START,
    landmarks: &LANDMARKS,
    islands: &ISLANDS,
    residents: &[Resident {
        kind: CRAB,
        apart: 8,
        homes: &[Home::Shore, Home::Earth],
    }],
    trail: Some(Trail {
        kind: PEARL,
        count: PEARLS,
    }),
};
static SEA: LazyLock<Wilds> = LazyLock::new(|| Wilds::new(&NATURE, 0));

#[derive(Debug)]
pub struct FarShores;

impl Tale for FarShores {
    fn adventure() -> &'static Adventure {
        &ADVENTURE
    }
    fn show(state: &mut GameState) {
        let here = stage::hero_tile(state);
        if let Some(goal) = nearest_pearl(state) {
            panel::show_needle(
                state,
                (goal.0.saturating_sub(here.0), goal.1.saturating_sub(here.1)),
            );
        }
        let (column, row) = here;
        stage::write(state, &format!("{column}, {row}"), 8, 210, [190, 214, 236]);
    }
}

#[must_use]
pub fn pearls_found(state: &GameState) -> u64 {
    (0..PEARLS)
        .map(|number| u64::from(state.is_gone(0, number)))
        .sum()
}

fn pearls() -> Vec<Inhabitant> {
    SEA.on_trail()
}

fn nearest_pearl(state: &GameState) -> Option<TilePlace> {
    let here = stage::hero_tile(state);
    let left = pearls()
        .into_iter()
        .filter(|one| !state.is_gone(0, one.number));
    left.map(|one| (one.place.0 / TILE_SIZE, one.place.1 / TILE_SIZE))
        .min_by_key(|place| place.0.abs_diff(here.0).max(place.1.abs_diff(here.1)))
}

#[cfg(test)]
mod tests {
    use z3_engine::overworld::land::Land;

    use super::*;

    #[test]
    fn nothing_large_is_cut_off() {
        for far in [0, 5_000_000_000] {
            let cuts = SEA.looks().cuts(&*SEA, [far - 200..far + 200, -200..200]);
            assert!(cuts.is_empty(), "{cuts:?}");
        }
    }

    /// Everything about some parts of the sea, as one number.
    fn fingerprint((left, top): TilePlace) -> u64 {
        const SIZE: i64 = 300;
        let mut sum = 0xcbf2_9ce4_8422_2325_u64;
        let mut add = |number: u64| sum = (sum ^ number).wrapping_mul(0x0100_0000_01b3);
        for row in top..top + SIZE {
            for column in left..left + SIZE {
                add(SEA.tile((column, row)));
            }
        }
        for one in SEA.inhabitants([left..left + SIZE, top..top + SIZE]) {
            add(one.number);
            add(u64::from(one.kind));
            add(one.place.0.cast_unsigned());
            add(one.place.1.cast_unsigned());
        }
        sum
    }

    /// Saved games are of this sea.
    #[test]
    fn the_sea_is_as_it_was() {
        let corners = [
            (START.0 - 150, START.1 - 150),
            (0, 0),
            (-90_000, 70_000),
            (START.0 + 4000, START.1),
        ];
        let known = [
            0xf607_ef67_1862_b531,
            0x0505_f019_59ed_fee5,
            0x50e3_c45a_48fe_85a7,
            0x7287_918d_f5a7_b94c,
        ];
        assert_eq!(corners.map(fingerprint), known);
    }
}
