//! An adventure on a land with dungeons below it: going in and out, the music
//! of each place, what is said and shown, and the end.
//!
//! A quest fills in an [`Adventure`] and calls [`begin`](Adventure::begin),
//! [`end_turn`](Adventure::end_turn) and [`land`](Adventure::land) for it.

use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Arrival, Land, TilePlace};
use z3_engine::scenes::QuestScenes;
use z3_engine::state::numbers::{Amount, Limits};
use z3_engine::turn::integration::IntegratedGame;

use crate::dungeon::{self, Dungeons};
use crate::foes::Foes;
use crate::gear::{Field, Gear};
use crate::looks;
use crate::panel;
use crate::sounds;
use crate::stage::{self, Beginning, Host, facts, hero_tile, standing_on};
use crate::things::{self, What};

/// The way into a dungeon.
#[derive(Clone, Copy, Debug)]
pub struct Door {
    /// The tiles that lead into it.
    pub tiles: &'static [TilePlace],
    /// Where the hero comes out again.
    pub outside: TilePlace,
}

/// Which of the quest's numbers keep what an adventure needs to know.
#[derive(Clone, Copy, Debug)]
pub struct Numbers {
    /// A message to show next, and one more.
    pub say: u64,
    pub song: u64,
    /// The land of the turn before, and one more.
    pub land: u64,
    /// The turn in which the hero came to it.
    pub came: u64,
    /// Where the hero came to this land, across and down.
    pub entry: [u64; 2],
}

#[derive(Debug)]
pub struct Adventure {
    /// The name of the land outdoors, which has the number 0.
    pub name: &'static str,
    pub outdoors: fn() -> Field<'static>,
    /// Its song is that of the land outdoors.
    pub beginning: Beginning,
    pub dungeon_song: u64,
    pub ruler_song: u64,
    pub dungeons: &'static Dungeons,
    /// One for each dungeon.
    pub doors: &'static [Door],
    pub gear: &'static Gear,
    pub foes: &'static Foes,
    /// Whether the quest is won, and what to say then.
    pub is_won: fn(&GameState) -> bool,
    pub won: u16,
    /// What rises over the land after that, line by line.
    pub credits: &'static [&'static str],
    pub numbers: Numbers,
}

impl Adventure {
    #[must_use]
    pub fn land(&self, land: u64) -> Option<&'static dyn Land> {
        if land == 0 {
            return Some((self.outdoors)().grid);
        }
        Some(&self.dungeons.land(land)?.grid)
    }

    /// The land that the hero is on, as weapons see it.
    #[must_use]
    pub fn field(&self, state: &GameState) -> Field<'static> {
        self.dungeons.current(state).map_or_else(
            || (self.outdoors)(),
            |(number, works)| Field::of_dungeon(number, works),
        )
    }

    /// The most that the hero can have.
    #[must_use]
    pub const fn limits(&self) -> Limits {
        Limits {
            money: 9999,
            health: 24 * stage::HEART,
            magic: self.gear.magic,
            bombs: 0,
            arrows: 0,
        }
    }

    /// Says something as soon as the hero can stop for it.
    pub fn say_next(&self, state: &mut GameState, message: u16) {
        state.set_number(self.numbers.say, i64::from(message) + 1);
    }

    /// The first module: starts a new game, or the one that was loaded.
    pub fn begin<S: QuestScenes>(
        &self,
        runner: &mut IntegratedGame<'_, '_, Host<'_, S>>,
        game: &mut Game<'_>,
    ) {
        if stage::begin(runner, game, &self.beginning) {
            game.set_amount(Amount::Magic, self.gear.magic);
        }
        if game.memory().scene().module == stage::LOAD_FILE {
            self.settle(game.bytes_mut());
        }
    }

    /// Makes a game that was saved with other dungeons fit those of today.
    fn settle(&self, state: &mut GameState) {
        let inside = self.dungeons.current(state).map(|(number, _)| number);
        for (number, works) in self.dungeons.0.iter().enumerate() {
            let changed = dungeon::settle(state, number, works);
            if changed && inside == Some(number) {
                self.place(state, 0, self.doors[number].outside);
            }
        }
    }

    /// Runs everything that is not alive. `outdoors` does what there is on
    /// the land above, such as signs.
    pub fn end_turn(&self, game: &mut Game<'_>, outdoors: impl FnOnce(&mut Game<'_>)) {
        self.arrive(game.bytes_mut());
        if stage::is_playing(game.memory()) {
            self.play(game, outdoors);
        }
        let song = self.song(game.memory());
        let state = game.bytes_mut();
        if state.number(self.numbers.song) != song as i64 {
            state.set_number(self.numbers.song, song as i64);
            state.set_flag(facts::SONG, false);
        }
        let beginning = Beginning {
            song,
            ..self.beginning
        };
        stage::end_turn(game, &beginning);
        let state = game.bytes_mut();
        if state.current_land().is_some() {
            looks::show_things(state);
            self.show(state);
            stage::show_credits(state, self.credits);
        }
        if stage::is_playing(game.memory()) {
            self.speak(game);
        }
    }

    /// Nothing flies from one land to the other.
    fn arrive(&self, state: &mut GameState) {
        let land = state.current_land().map_or(0, |land| land as i64 + 1);
        if state.number(self.numbers.land) != land {
            state.set_number(self.numbers.land, land);
            things::clear(state);
            let turn = stage::turns(state);
            state.set_number(self.numbers.came, turn);
        }
    }

    fn play(&self, game: &mut Game<'_>, outdoors: impl FnOnce(&mut Game<'_>)) {
        let state = game.bytes_mut();
        // The hero wakes up there after fainting.
        let [x, y] = self.numbers.entry.map(|part| state.number(part));
        if (x, y) != (0, 0) {
            state.set_return_place((x, y));
        }
        self.gear.run(state, &self.field(state));
        let Some((number, works)) = self.dungeons.current(state) else {
            outdoors(game);
            let place = hero_tile(game.memory());
            let mut doors = self.doors.iter();
            if let Some(number) = doors.position(|door| door.tiles.contains(&place)) {
                let (column, row) = self.dungeons.0[number].plan.doorway();
                self.enter(game.bytes_mut(), number as u64 + 1, (column, row - 1));
            }
            return;
        };
        dungeon::run(game, number, works);
        if stage::is_playing(game.memory()) && dungeon::leaves(game.memory(), works) {
            self.enter(game.bytes_mut(), 0, self.doors[number].outside);
        }
    }

    fn enter(&self, state: &mut GameState, land: u64, place: TilePlace) {
        self.place(state, land, place);
        state.set_flag(facts::SAVE, true);
        stage::play(state, sounds::OPENED);
    }

    fn place(&self, state: &mut GameState, land: u64, place: TilePlace) {
        let (x, y) = standing_on(place);
        // Ways are two tiles wide, and the hero comes in the middle.
        let place = (x + 8, y);
        state.set_number(self.numbers.entry[0], place.0);
        state.set_number(self.numbers.entry[1], place.1);
        state.enter_land(Arrival { land, place });
    }

    fn song(&self, state: &GameState) -> u64 {
        if self.dungeons.current(state).is_none() {
            self.beginning.song
        } else if self.foes.champion(state).is_some() {
            self.ruler_song
        } else {
            self.dungeon_song
        }
    }

    /// The panel, and the name of a place that the hero just came to.
    fn show(&self, state: &mut GameState) {
        const NAMED: i64 = 150;
        let dungeon = self.dungeons.current(state);
        if let Some((number, works)) = dungeon {
            panel::show_dungeon(state, number, works);
        }
        panel::show_gear(state, self.gear);
        panel::show_champion(state, self.foes);
        let came = state.number(self.numbers.came);
        if came != 0 && stage::turns(state) - came <= NAMED {
            let name = dungeon.map_or(self.name, |(_, works)| works.plan.name);
            panel::show_title(state, name);
        }
    }

    /// Says what waits to be said, or that the quest is won.
    fn speak(&self, game: &mut Game<'_>) {
        let state = game.bytes_mut();
        if (self.is_won)(state) && !state.flag(facts::WON) {
            let all = things::all(state);
            if all.iter().all(|(_, thing)| thing.what != What::Puff) {
                stage::win(game, self.won);
            }
            return;
        }
        let said = state.number(self.numbers.say);
        if said > 0 {
            state.set_number(self.numbers.say, 0);
            stage::say(game, said as u16 - 1);
        }
    }
}
