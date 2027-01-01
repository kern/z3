//! The Hollow Crown: an adventure on an isle with a village and three
//! dungeons. The hero finds weapons of its own kind, and each opens a way
//! that was closed before.

mod cast;
mod dungeon;
mod hero;
mod maps;
mod rulers;
mod talk;
#[cfg(test)]
mod tests;
mod words;
mod world;

use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Arrival, Tile, WidePlace};
use z3_engine::state::numbers::Amount;

use cast::CAST;
use dungeon::DUNGEONS;
use world::ISLAND;

use z3_kit::adventure::{Adventure, Below};
use z3_kit::cast::{Actor, Kind, Look};
use z3_kit::gear;
use z3_kit::guide::Guide;
use z3_kit::sounds;
use z3_kit::stage::{self, Beginning, Host, middle_of, standing_on, turns};
use z3_kit::tale::{Tale, Told};

/// The numbers that the quest keeps.
pub(crate) mod fact {
    pub const POTIONS: u64 = 1;
    /// A bit for each weapon.
    pub const WEAPONS: u64 = 2;
    pub const CHOSEN: u64 = 3;
    /// How often the smith worked on the sword.
    pub const EDGE: u64 = 4;
    pub const SHARDS: u64 = 5;
    pub const HEART_SOLD: u64 = 6;
    pub const KING_FELL: u64 = 7;
    /// Whether the penguin goes along.
    pub const PIP: u64 = 15;
    /// A clock that runs while a weapon is used.
    pub const BUSY: u64 = 1;
}

static ADVENTURE: Adventure = Adventure {
    words: words::ALL,
    place: "Hearthome Isle",
    field: Some(|| ISLAND.field()),
    below: Some(Below {
        dungeons: &DUNGEONS,
        doors: world::DOORS,
        song: sounds::HOLLOW_SONG,
        ruler_song: sounds::BOSS_SONG,
    }),
    pit_damage: stage::HEART / 2,
    is_won: |state| state.flag(fact::KING_FELL),
    won: words::WON,
    credits: words::CREDITS,
    ..Adventure::on(
        "The Hollow Crown",
        || &ISLAND.grid,
        Beginning {
            arrival: Arrival {
                land: 0,
                place: standing_on(world::START),
            },
            hearts: 4,
            song: sounds::ISLE_SONG,
            greeting: words::GREETING,
        },
        &CAST,
    )
};

static GUIDE: Guide = Guide {
    adventure: &ADVENTURE,
    errands: world::errands,
};

/// The buttons to press now to win.
#[must_use]
pub fn autopilot(state: &GameState, turn: u64) -> u16 {
    GUIDE.buttons(state, turn)
}

/// How far a game has come, for whoever watches it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Progress {
    pub shards: i64,
    pub weapons: u32,
    pub felled: i64,
    pub hearts: i64,
    pub coins: i64,
    pub land: Option<u64>,
}

#[must_use]
pub fn progress(state: &GameState) -> Progress {
    Progress {
        shards: state.number(fact::SHARDS),
        weapons: state.number(fact::WEAPONS).count_ones(),
        felled: state.number(stage::facts::FELLED),
        hearts: state.amount(Amount::MaxHealth) / stage::HEART,
        coins: state.amount(Amount::Money),
        land: state.current_land(),
    }
}

pub type Scenes = Told<HollowCrown>;

#[derive(Debug)]
pub struct HollowCrown;

impl Tale for HollowCrown {
    fn adventure() -> &'static Adventure {
        &ADVENTURE
    }
    fn act(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, actor: &Actor) -> Option<Look> {
        rulers::run(host, game, actor)
    }
    fn run(game: &mut Game<'_>) {
        ISLAND.run(game);
    }
    fn on_ruler_fallen(state: &mut GameState, ruler: &'static Kind, place: WidePlace) {
        cast::on_ruler_fallen(state, ruler, place);
    }
    /// Bushes hide something now and then.
    fn on_tile_worked(state: &mut GameState, place: Arrival, tile: Tile) {
        if place.land != 0 || tile != ISLAND.meadow.bush {
            return;
        }
        let (column, row) = place.place;
        let chance = z3_kit::art::scatter(turns(state) + column, row) >> 9;
        if chance.is_multiple_of(2) {
            gear::drop_prize(state, middle_of(place.place), chance / 2);
        }
    }
}
