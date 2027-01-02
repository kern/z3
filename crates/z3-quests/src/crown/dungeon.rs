//! The three dungeons, and what the hero finds in them.

use std::sync::LazyLock;

use z3_engine::game_state::GameState;
use z3_kit::dungeon::{Customs, Dungeons, Treasure, Works, build};
use z3_kit::gear::Spoils;

use super::cast::CAST;
use super::hero::GEAR;
use super::maps;
use super::words;

const CUSTOMS: Customs = Customs {
    kind_of: |letter| CAST.named(letter),
    counts: |kind| CAST.counts(kind),
    give,
    key_messages: [words::GOT_KEY, words::GOT_GREAT_KEY, words::GOT_MAP],
};

pub static DUNGEONS: Dungeons = Dungeons::Listed(&WORKS);
pub static WORKS: [LazyLock<Works>; 3] = [
    LazyLock::new(|| build(maps::DUNGEONS[0].draw(), CUSTOMS)),
    LazyLock::new(|| build(maps::DUNGEONS[1].draw(), CUSTOMS)),
    LazyLock::new(|| build(maps::DUNGEONS[2].draw(), CUSTOMS)),
];

const SPOILS: Spoils = Spoils {
    heart: words::GOT_HEART,
    coins: words::GOT_COINS,
    potion: words::GOT_POTION,
    // Each weapon is in one chest only.
    sharper: words::GOT_COINS,
    most_edge: 0,
    worth: 0,
};

fn give(state: &mut GameState, treasure: Treasure) -> u16 {
    GEAR.take(state, treasure, &SPOILS)
}
