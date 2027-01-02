//! Worlds without an end: each new game has one of its own, made from a seed.
//!
//! The number of a land says which world it belongs to. So saved games know
//! their world by themselves, and nothing else has to remember it.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use z3_engine::game_state::GameState;

/// How many worlds there are.
pub const WORLDS: u64 = 1 << 29;
/// The number of a land in a world has this bit, and the lands of other quests
/// do not.
const WORLD: u64 = 1 << 62;
const SEED_BIT: u32 = 33;

/// The lands below a world have this bit, and then the number of their plot.
const BELOW: u64 = 1 << 32;

/// One of the squares that an endless land is divided into. Each has room for
/// one place, and for one land below it.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Plot {
    pub column: i16,
    pub row: i16,
}

impl Plot {
    /// A number for it, which is less than 2 to the power of 32.
    #[must_use]
    pub const fn code(self) -> u64 {
        (self.row.cast_unsigned() as u64) << u16::BITS | self.column.cast_unsigned() as u64
    }

    const fn of_code(code: u64) -> Self {
        Self {
            column: code as i16,
            row: (code >> u16::BITS) as i16,
        }
    }
}

/// The number of the land below a plot of a world.
#[must_use]
pub const fn below(seed: u64, plot: Plot) -> u64 {
    WORLD | (seed % WORLDS) << SEED_BIT | BELOW | plot.code()
}

/// The plot that a land is below, unless it is outdoors or in a quest without
/// an endless land.
#[must_use]
pub const fn plot_of(land: u64) -> Option<Plot> {
    if land & WORLD == 0 || land & BELOW == 0 {
        return None;
    }
    Some(Plot::of_code(land))
}

/// The number of the land outdoors in a world. The world 0 has the land 0, as
/// every quest with a single world.
#[must_use]
pub const fn outdoors(seed: u64) -> u64 {
    match seed % WORLDS {
        0 => 0,
        seed => WORLD | seed << SEED_BIT,
    }
}

/// The world that a land belongs to.
#[must_use]
pub const fn seed_of(land: u64) -> u64 {
    if land & WORLD == 0 {
        0
    } else {
        land >> SEED_BIT & (WORLDS - 1)
    }
}

/// The land outdoors of the world that the hero is in.
#[must_use]
pub fn home(state: &GameState) -> u64 {
    outdoors(state.current_land().map_or(0, seed_of))
}

/// The world that someone asks for with a number or any other word.
#[must_use]
pub fn called(name: &str) -> u64 {
    let code = || {
        let mix = |code: u64, byte: u8| (code ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
        name.bytes().fold(0xcbf2_9ce4_8422_2325, mix)
    };
    let number: u64 = name.parse().unwrap_or_else(|_| code());
    number % WORLDS
}

/// Lands that are made when someone comes there. They stay until the program
/// ends, as the engine keeps looking at them.
#[derive(Debug)]
pub struct Made<T: 'static> {
    make: fn(u64) -> T,
    made: Mutex<BTreeMap<u64, &'static T>>,
}

impl<T> Made<T> {
    /// `make` gets what [`Self::get`] is asked for.
    #[must_use]
    pub const fn new(make: fn(u64) -> T) -> Self {
        Self {
            make,
            made: Mutex::new(BTreeMap::new()),
        }
    }

    pub fn get(&self, number: u64) -> &'static T {
        let mut made = self.made.lock().unwrap_or_else(PoisonError::into_inner);
        let make = || Box::leak(Box::new((self.make)(number)));
        made.entry(number).or_insert_with(|| make())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lands_know_their_world() {
        for seed in [0, 1, 77, WORLDS - 1] {
            assert_eq!(seed_of(outdoors(seed)), seed);
        }
        // The dungeons of a quest with one world.
        assert_eq!(seed_of(3), 0);
        for (column, row) in [(0, 0), (-1, 5), (i16::MIN, i16::MAX)] {
            let plot = Plot { column, row };
            for seed in [0, 1, WORLDS - 1] {
                let land = below(seed, plot);
                assert_eq!((seed_of(land), plot_of(land)), (seed, Some(plot)));
                assert_eq!(plot_of(outdoors(seed)), None);
            }
        }
        assert_eq!(called("77"), 77);
        assert!(called("a green hill") < WORLDS);
    }
}
