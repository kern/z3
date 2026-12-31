//! The three dungeons, and what the hero finds in them.

use std::sync::LazyLock;

use z3_engine::game_state::GameState;
use z3_kit::dungeon::{Customs, Treasure, Works, build};
use z3_kit::stage;

use super::hero::GEAR;
use super::maps::DUNGEONS;
use super::{fact, foes, words};

const CUSTOMS: Customs = Customs {
    kind_of: foes::kind_of,
    counts: foes::counts,
    give,
    key_messages: [words::GOT_KEY, words::GOT_GREAT_KEY],
};

/// The land of dungeon 0 is 1, and so on. Land 0 is the island.
pub static WORKS: [LazyLock<Works>; 3] = [
    LazyLock::new(|| build(&DUNGEONS[0], CUSTOMS)),
    LazyLock::new(|| build(&DUNGEONS[1], CUSTOMS)),
    LazyLock::new(|| build(&DUNGEONS[2], CUSTOMS)),
];

/// The dungeon that the hero is in, and its number.
pub fn current(state: &GameState) -> Option<(usize, &'static Works)> {
    let number = usize::try_from(state.current_land()?)
        .ok()?
        .checked_sub(1)?;
    WORKS.get(number).map(|works| (number, &**works))
}

fn give(state: &mut GameState, treasure: Treasure) -> u16 {
    match treasure {
        Treasure::Weapon(weapon) => GEAR.learn(state, weapon),
        Treasure::Heart => {
            stage::grow(state);
            words::GOT_HEART
        }
        Treasure::Coins(coins) => {
            stage::earn(state, coins);
            words::GOT_COINS
        }
        Treasure::Potion => {
            state.add_number(fact::POTIONS, 1);
            words::GOT_POTION
        }
        Treasure::Key | Treasure::GreatKey => unreachable!("the dungeon keeps its keys"),
    }
}
