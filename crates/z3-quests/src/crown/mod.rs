//! The Hollow Crown: an adventure on an isle with a village and three
//! dungeons. The hero finds weapons of its own kind, and each opens a way
//! that was closed before.

mod dungeon;
mod foes;
mod guide;
mod hero;
mod hud;
mod maps;
#[cfg(test)]
mod tests;
mod words;
mod world;

use z3_engine::bodies::Gait;
use z3_engine::characters::CharacterRules;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::integration::IntegratedGame;
use z3_engine::land::{Arrival, Land, Tile, WidePlace};
use z3_engine::numbers::{Amount, Limits};
use z3_engine::quest::{ActiveQuest, Quest};
use z3_engine::scenes::QuestScenes;
use z3_engine::sprite_state::SpriteInitialProperties;

pub use guide::autopilot;
use hero::GEAR;

use z3_kit::dungeon as works;
use z3_kit::gear;
use z3_kit::looks;
use z3_kit::sounds;
use z3_kit::stage::{self, Beginning, Host, facts, standing_on};
use z3_kit::things::{self, What};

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
    /// A clock that runs while a weapon is used.
    pub const BUSY: u64 = 1;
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
        if land == 0 {
            return Some(&world::ISLAND.grid);
        }
        let works = dungeon::WORKS.get(usize::try_from(land).ok()? - 1)?;
        Some(&works.grid)
    }
    fn room_is_lit(&self, _memory: &GameState, _room: u16) -> bool {
        true
    }
    fn sprite_stats(&self, kind: u8) -> SpriteInitialProperties {
        foes::stats(kind)
    }
    fn character_rules(&self, kind: u8) -> CharacterRules {
        foes::rules(kind)
    }
    fn pit_damage(&self) -> i64 {
        stage::HEART / 2
    }
    fn is_solid(&self, kind: u8) -> bool {
        kind >= foes::FOLK
    }
    fn gait(&self, kind: u8) -> Option<&'static Gait> {
        foes::gait(kind)
    }
    fn limits(&self, _memory: &GameState) -> Option<Limits> {
        Some(Limits {
            money: 9999,
            health: 24 * stage::HEART,
            magic: GEAR.magic,
            bombs: 0,
            arrows: 0,
        })
    }
    fn character_health(&self, kind: u8) -> Option<i64> {
        foes::health(kind)
    }
    fn hit_strength(&self, memory: &GameState, slot: usize, _damage: u8) -> i64 {
        foes::hit_strength(memory, slot)
    }
    fn on_tile_worked(&self, memory: &mut GameState, place: Arrival, tile: Tile) {
        stage::play(memory, sounds::CUT);
        if place.land != 0 || tile != world::ISLAND.tiles.bush {
            return;
        }
        // Bushes hide something now and then.
        let (column, row) = place.place;
        let chance = z3_kit::art::scatter(memory.number(facts::TURNS) + column, row) >> 9;
        let middle = (column * 16 + 8, row * 16 + 8);
        if chance.is_multiple_of(2) {
            gear::drop_prize(memory, middle, chance / 2);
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
        let begins = game.memory().current_land().is_none();
        stage::begin(runner, game, &beginning(sounds::ISLE_SONG));
        if begins {
            game.set_amount(Amount::Magic, GEAR.magic);
        }
    }

    fn prepare_sprite(_host: &mut Host<'_, Self>, game: &mut Game<'_>, slot: usize, _kind: u8) {
        foes::prepare(game, slot);
    }

    fn run_sprite(host: &mut Host<'_, Self>, game: &mut Game<'_>, slot: usize, kind: u8) {
        if kind >= foes::FOLK {
            world::run_folk(game, slot, kind);
        } else {
            foes::run(host, game, slot, kind);
        }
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
        arrive(game);
        if stage::is_playing(game.memory()) {
            play(game);
        }
        let song = song(game.memory());
        let state = game.bytes_mut();
        if state.number(fact::SONG) != song as i64 {
            state.set_number(fact::SONG, song as i64);
            state.set_flag(facts::SONG, false);
        }
        stage::end_turn(game, &beginning(song));
        let state = game.bytes_mut();
        if state.current_land().is_some() {
            looks::show_things(state);
            hud::show(state);
        }
        if stage::is_playing(game.memory()) {
            speak(game);
        }
    }
}

const fn beginning(song: u64) -> Beginning {
    Beginning {
        arrival: Arrival {
            land: 0,
            place: standing_on(world::START),
        },
        hearts: 4,
        song,
        greeting: words::GREETING,
    }
}

/// Nothing flies from one land to the other.
fn arrive(game: &mut Game<'_>) {
    let state = game.bytes_mut();
    let land = state.current_land().map_or(0, |land| land as i64 + 1);
    if state.number(fact::LAND) != land {
        state.set_number(fact::LAND, land);
        things::clear(state);
        let turn = state.number(facts::TURNS);
        state.set_number(fact::CAME, turn);
    }
}

fn get_place(state: &GameState, facts: [u64; 2]) -> WidePlace {
    let [x, y] = facts.map(|fact| state.number(fact));
    (x, y)
}

fn set_place(state: &mut GameState, facts: [u64; 2], (x, y): WidePlace) {
    state.set_number(facts[0], x);
    state.set_number(facts[1], y);
}

/// Remembers where the hero is after fainting.
fn remember_entry(state: &mut GameState) {
    let entry = get_place(state, fact::ENTRY);
    if entry != (0, 0) {
        state.set_return_place(entry);
    }
}

fn play(game: &mut Game<'_>) {
    remember_entry(game.bytes_mut());
    let field = hero::field(game.memory());
    GEAR.run(game.bytes_mut(), &field);
    let Some((number, works)) = dungeon::current(game.memory()) else {
        world::run(game);
        if let Some(number) = world::enters(game.memory()) {
            let way_in = works_entrance(number);
            go(game.bytes_mut(), number as u64 + 1, way_in);
        }
        return;
    };
    works::run(game, number, works);
    if stage::is_playing(game.memory()) && works::leaves(game.memory(), works) {
        go(game.bytes_mut(), 0, world::outside(number));
    }
}

fn works_entrance(number: usize) -> (i64, i64) {
    let (column, row) = dungeon::WORKS[number].plan.doorway();
    (column, row - 1)
}

fn go(state: &mut GameState, land: u64, place: (i64, i64)) {
    let (x, y) = standing_on(place);
    // Ways are two tiles wide, and the hero comes in the middle.
    let place = (x + 8, y);
    set_place(state, fact::ENTRY, place);
    state.enter_land(Arrival { land, place });
    state.set_flag(facts::SAVE, true);
    stage::play(state, sounds::OPENED);
}

fn song(state: &GameState) -> u64 {
    if dungeon::current(state).is_none() {
        sounds::ISLE_SONG
    } else if hud::boss(state).is_some() {
        sounds::BOSS_SONG
    } else {
        sounds::HOLLOW_SONG
    }
}

/// Says something as soon as the hero can stop for it.
fn say_next(state: &mut GameState, message: u16) {
    state.set_number(fact::SAY, i64::from(message) + 1);
}

/// Says what waits to be said.
fn speak(game: &mut Game<'_>) {
    let state = game.bytes_mut();
    if state.flag(fact::KING_FELL) && !state.flag(facts::WON) {
        let still = things::all(state)
            .iter()
            .all(|(_, thing)| thing.what != What::Puff);
        if still {
            state.set_flag(facts::WON, true);
            state.set_flag(facts::SAVE, true);
            stage::play(state, sounds::WON);
            stage::say(game, words::WON);
        }
        return;
    }
    let said = state.number(fact::SAY);
    if said > 0 {
        state.set_number(fact::SAY, 0);
        stage::say(game, said as u16 - 1);
    }
}
