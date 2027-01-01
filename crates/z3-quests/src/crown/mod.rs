//! The Hollow Crown: an adventure on an isle with a village and three
//! dungeons. The hero finds weapons of its own kind, and each opens a way
//! that was closed before.

mod dungeon;
mod foes;
mod hero;
mod maps;
mod rulers;
#[cfg(test)]
mod tests;
mod words;
mod world;

use z3_engine::characters::CharacterRules;
use z3_engine::characters::bodies::Gait;
use z3_engine::characters::sprite_state::SpriteInitialProperties;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Arrival, Land, Tile};
use z3_engine::quest::{ActiveQuest, Quest};
use z3_engine::scenes::QuestScenes;
use z3_engine::state::numbers::{Amount, Limits};
use z3_engine::turn::integration::IntegratedGame;

use dungeon::DUNGEONS;
use foes::{FOES, FOLK};
use hero::GEAR;
use world::ISLAND;

use z3_kit::adventure::{Adventure, Numbers};
use z3_kit::gear;
use z3_kit::guide::Guide;
use z3_kit::sounds;
use z3_kit::stage::{self, Beginning, Host, middle_of, standing_on, turns};

pub const QUEST: ActiveQuest = ActiveQuest::new(&HollowCrown);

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
    pub const FELLED: u64 = 8;
    /// A message to show next, and one more.
    pub const SAY: u64 = 9;
    pub const SONG: u64 = 10;
    /// The land of the turn before, and one more.
    pub const LAND: u64 = 11;
    /// The turn in which the hero came to it.
    pub const CAME: u64 = 12;
    /// Where the hero came to this land, across and down.
    pub const ENTRY: [u64; 2] = [13, 14];
    /// Whether the penguin goes along.
    pub const PIP: u64 = 15;
    /// A clock that runs while a weapon is used.
    pub const BUSY: u64 = 1;
}

static ADVENTURE: Adventure = Adventure {
    name: "Hearthome Isle",
    outdoors: || ISLAND.field(),
    beginning: Beginning {
        arrival: Arrival {
            land: 0,
            place: standing_on(world::START),
        },
        hearts: 4,
        song: sounds::ISLE_SONG,
        greeting: words::GREETING,
    },
    dungeon_song: sounds::HOLLOW_SONG,
    ruler_song: sounds::BOSS_SONG,
    dungeons: &DUNGEONS,
    doors: world::DOORS,
    gear: &GEAR,
    foes: &FOES,
    is_won: |state| state.flag(fact::KING_FELL),
    won: words::WON,
    credits: words::CREDITS,
    numbers: Numbers {
        say: fact::SAY,
        song: fact::SONG,
        land: fact::LAND,
        came: fact::CAME,
        entry: fact::ENTRY,
    },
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

#[must_use]
pub fn content() -> Vec<u8> {
    let texts: Vec<_> = words::ALL.iter().map(|text| stage::lines(text)).collect();
    let texts: Vec<_> = texts.iter().map(String::as_str).collect();
    stage::content(&texts)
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
        felled: state.number(fact::FELLED),
        hearts: state.amount(Amount::MaxHealth) / stage::HEART,
        coins: state.amount(Amount::Money),
        land: state.current_land(),
    }
}

#[derive(Debug)]
struct HollowCrown;

impl Quest for HollowCrown {
    fn name(&self) -> &'static str {
        "The Hollow Crown"
    }
    fn land(&self, land: u64) -> Option<&'static dyn Land> {
        ADVENTURE.land(land)
    }
    fn room_is_lit(&self, _memory: &GameState, _room: u16) -> bool {
        true
    }
    fn sprite_stats(&self, kind: u8) -> SpriteInitialProperties {
        FOES.stats(kind)
    }
    fn character_rules(&self, kind: u8) -> CharacterRules {
        FOES.rules(kind)
    }
    fn pit_damage(&self) -> i64 {
        stage::HEART / 2
    }
    fn is_solid(&self, kind: u8) -> bool {
        kind >= FOLK
    }
    fn gait(&self, kind: u8) -> Option<&'static Gait> {
        FOES.get(kind)?.gait()
    }
    fn limits(&self, _memory: &GameState) -> Option<Limits> {
        Some(ADVENTURE.limits())
    }
    fn character_health(&self, kind: u8) -> Option<i64> {
        FOES.health(kind)
    }
    fn hit_strength(&self, memory: &GameState, slot: usize, _damage: u8) -> i64 {
        FOES.hit_strength(memory, slot)
    }
    fn on_tile_worked(&self, memory: &mut GameState, place: Arrival, tile: Tile) {
        stage::play(memory, sounds::CUT);
        if place.land != 0 || tile != ISLAND.meadow.bush {
            return;
        }
        // Bushes hide something now and then.
        let (column, row) = place.place;
        let chance = z3_kit::art::scatter(turns(memory) + column, row) >> 9;
        if chance.is_multiple_of(2) {
            gear::drop_prize(memory, middle_of(place.place), chance / 2);
        }
    }
}

#[derive(Debug, Default)]
pub struct Scenes;

impl QuestScenes for Scenes {
    type Action = core::convert::Infallible;

    fn run_module(
        runner: &mut IntegratedGame<'_, '_, Host<'_, Self>>,
        game: &mut Game<'_>,
        _module: u8,
    ) {
        ADVENTURE.begin(runner, game);
    }

    fn prepare_sprite(_host: &mut Host<'_, Self>, game: &mut Game<'_>, slot: usize, _kind: u8) {
        FOES.prepare(game, slot);
    }

    fn run_sprite(host: &mut Host<'_, Self>, game: &mut Game<'_>, slot: usize, kind: u8) {
        if kind >= FOLK {
            world::run_folk(host, game, (slot, kind));
        } else {
            FOES.run(host, game, (slot, kind), rulers::run);
        }
    }

    fn run_follower(host: &mut Host<'_, Self>, game: &mut Game<'_>) {
        world::PIP.run(host, game);
    }

    fn finish_sprite_death(
        _host: &mut Host<'_, Self>,
        game: &mut Game<'_>,
        slot: usize,
        kind: u8,
    ) -> bool {
        foes::fall(game, slot, kind);
        false
    }

    fn end_turn(_host: &mut Host<'_, Self>, game: &mut Game<'_>) {
        ADVENTURE.end_turn(game, |game| ISLAND.run(game));
    }
}
