//! The three dungeons, and what the hero finds in them.

use std::sync::LazyLock;

use z3_engine::game_state::GameState;
use z3_kit::dungeon::{Customs, Dungeons, Treasure, Works, build};
use z3_kit::stage;

use super::cast::CAST;
use super::hero::GEAR;
use super::maps;
use super::{fact, words};

const CUSTOMS: Customs = Customs {
    kind_of: |letter| CAST.named(letter),
    counts: |kind| CAST.counts(kind),
    give,
    key_messages: [words::GOT_KEY, words::GOT_GREAT_KEY, words::GOT_MAP],
};

pub static DUNGEONS: Dungeons = Dungeons(&WORKS);
static WORKS: [LazyLock<Works>; 3] = [
    LazyLock::new(|| build(maps::DUNGEONS[0].draw(), CUSTOMS)),
    LazyLock::new(|| build(maps::DUNGEONS[1].draw(), CUSTOMS)),
    LazyLock::new(|| build(maps::DUNGEONS[2].draw(), CUSTOMS)),
];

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
        Treasure::Key | Treasure::GreatKey | Treasure::Map => {
            unreachable!("the dungeon keeps its keys")
        }
    }
}
