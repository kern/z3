//! An adventure on a land, perhaps with dungeons below it: going in and out,
//! the music of each place, what is said and shown, and the end.
//!
//! A quest fills in an [`Adventure`], and [`tale`](crate::tale) runs it.

use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Arrival, Inhabitant, Land, TILE_SIZE, TilePlace};
use z3_engine::scenes::QuestScenes;
use z3_engine::state::numbers::{Amount, Limits};
use z3_engine::turn::integration::IntegratedGame;

use crate::atlas;
use crate::cast::Cast;
use crate::chart;
use crate::crafts::Crafts;
use crate::days::{self, Days};
use crate::dungeon::{self, Dungeons, Works};
use crate::gear::Field;
use crate::goals::{self, Devices, Goal};
use crate::guide::Guide;
use crate::looks;
use crate::panel;
use crate::places::{self, Trade};
use crate::seeker;
use crate::shop::Errand;
use crate::sounds;
use crate::stage::{self, Beginning, Host, START, facts, hero_tile, standing_on};
use crate::tale::Tale;
use crate::things::{self, What};
use crate::wilds::Wilds;
use crate::worlds;

/// The way into a dungeon.
#[derive(Clone, Copy, Debug)]
pub struct Door {
    /// The tiles that lead into it.
    pub tiles: &'static [TilePlace],
    /// Where the hero comes out again.
    pub outside: TilePlace,
}

/// The ways into the dungeons of a land.
#[derive(Clone, Copy, Debug)]
pub enum Doors {
    /// One for each dungeon.
    Listed(&'static [Door]),
    /// Those of the [`places`] on an endless land.
    Endless,
}

impl Doors {
    /// The dungeon that a tile outdoors leads into.
    fn behind(&self, wilds: Option<&Wilds>, place: TilePlace) -> Option<usize> {
        match self {
            Self::Listed(doors) => doors.iter().position(|door| door.tiles.contains(&place)),
            Self::Endless => {
                let land = wilds?.land_behind(place)?;
                usize::try_from(land).ok()?.checked_sub(1)
            }
        }
    }

    /// Where the hero comes out of a dungeon.
    fn outside(&self, wilds: Option<&Wilds>, number: usize) -> Option<TilePlace> {
        match self {
            Self::Listed(doors) => Some(doors.get(number)?.outside),
            Self::Endless => wilds?.outside(dungeon::land_of(number)),
        }
    }
}

/// A part of the land outdoors with a name and a song of its own.
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub number: i64,
    pub name: &'static str,
    pub song: u64,
}

/// The dungeons below a land.
#[derive(Clone, Copy, Debug)]
pub struct Below {
    pub dungeons: &'static Dungeons,
    pub doors: Doors,
    pub song: u64,
    /// While a ruler fights the hero.
    pub ruler_song: u64,
}

/// A land without an end, where each new game has a world of its own.
#[derive(Clone, Copy, Debug)]
pub struct Endless {
    /// The land of a world, by its seed.
    pub world: fn(u64) -> &'static Wilds,
    /// What the hero finds and buys in its places.
    pub trade: Option<&'static Trade>,
    /// What the hero can gather, make and build.
    pub crafts: Option<&'static Crafts>,
    pub days: Option<&'static Days>,
}

/// What a quest consists of. [`Adventure::on`] has the least that it needs, and
/// a quest adds the parts that it wants:
///
/// ```ignore
/// static ADVENTURE: Adventure = Adventure {
///     swims: true,
///     ..Adventure::on("Far Shores", || &*SEA, BEGINNING, &CAST)
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Adventure {
    pub name: &'static str,
    /// Everything that is said.
    pub words: &'static [&'static str],
    /// The land outdoors, which has the number 0.
    pub land: fn() -> &'static dyn Land,
    /// What that land is if it has no end.
    pub endless: Option<Endless>,
    /// What that land is called when the hero comes to it, if anything.
    pub place: &'static str,
    /// Its song is that of the land outdoors.
    pub beginning: Beginning,
    pub cast: &'static Cast,
    /// The land outdoors as weapons see it, for a hero who has some.
    pub field: Option<fn(&GameState) -> Field<'static>>,
    pub below: Option<Below>,
    /// Whether the hero can swim from the start.
    pub swims: bool,
    pub pit_damage: i64,
    /// What the hero has to do, in order.
    pub goals: &'static [Goal],
    /// What opens and closes on the land outdoors.
    pub devices: Option<fn() -> &'static Devices>,
    /// Whether the quest is won, if its goals do not say so, and what to say then.
    pub is_won: Option<fn(&GameState) -> bool>,
    pub won: u16,
    /// What is worth its coins now.
    pub errands: fn(&GameState) -> Vec<Errand>,
    /// What rises over the land after that, line by line.
    pub credits: &'static [&'static str],
}

impl Adventure {
    /// A land without an end, and who is on it.
    #[must_use]
    pub const fn on(
        name: &'static str,
        land: fn() -> &'static dyn Land,
        beginning: Beginning,
        cast: &'static Cast,
    ) -> Self {
        Self {
            name,
            words: &[],
            land,
            endless: None,
            place: "",
            beginning,
            cast,
            field: None,
            below: None,
            swims: false,
            pit_damage: stage::HEART,
            goals: &[],
            devices: None,
            is_won: None,
            won: 0,
            errands: |_| Vec::new(),
            credits: &[],
        }
    }

    #[must_use]
    pub fn land(&self, land: u64) -> Option<&'static dyn Land> {
        if land == 0 {
            return Some((self.land)());
        }
        let works = self.below.and_then(|below| below.dungeons.land(land));
        if let Some(works) = works {
            return Some(&works.grid);
        }
        let seed = worlds::seed_of(land);
        if seed == 0 || worlds::plot_of(land).is_some() {
            return None;
        }
        Some((self.endless?.world)(seed))
    }

    /// The endless land of the world that the hero is in.
    #[must_use]
    pub fn wilds(&self, state: &GameState) -> Option<&'static Wilds> {
        let world = self.endless?.world;
        Some(world(worlds::seed_of(worlds::home(state))))
    }

    /// The days of the quest, and the endless land, while the hero is outdoors.
    fn outdoors(&self, state: &GameState) -> Option<(&'static Days, &'static Wilds)> {
        if self.dungeon(state).is_some() {
            return None;
        }
        self.endless?.days.zip(self.wilds(state))
    }

    /// Whether someone who lives on a land would be out now.
    #[must_use]
    pub fn is_about(&self, state: &GameState, one: &Inhabitant) -> bool {
        let out = self.outdoors(state);
        out.is_none_or(|(days, wilds)| days.is_about(state, wilds, one))
    }

    /// Whether someone has to go, as the night is over.
    #[must_use]
    pub fn leaves(&self, state: &GameState, kind: u8) -> bool {
        let days = self.endless.and_then(|endless| endless.days);
        days.is_some_and(|days| days.leaves(state, kind))
    }

    /// The dungeon that the hero is in, and its number.
    fn dungeon(&self, state: &GameState) -> Option<(usize, &'static Works)> {
        self.below?.dungeons.current(state)
    }

    /// The land that the hero is on, as weapons see it.
    #[must_use]
    pub fn field(&self, state: &GameState) -> Option<Field<'static>> {
        match self.dungeon(state) {
            Some((number, works)) => Some(Field::of_dungeon(number, works)),
            None => match self.field {
                Some(field) => Some(field(state)),
                None => self.wilds(state).map(Wilds::field),
            },
        }
    }

    /// The most that the hero can have.
    #[must_use]
    pub fn limits(&self) -> Limits {
        const COINS: i64 = 9999;
        const HEARTS: i64 = 24;
        Limits {
            money: COINS,
            health: HEARTS * stage::HEART,
            magic: self.cast.gear.map_or(0, |gear| gear.magic),
            bombs: 0,
            arrows: 0,
        }
    }

    /// Says something as soon as the hero can stop for it.
    pub fn say_next(state: &mut GameState, message: u16) {
        state.set_number(facts::SAY, i64::from(message) + 1);
    }

    /// The first module: starts a new game, or the one that was loaded.
    pub fn begin<S: QuestScenes>(
        &self,
        runner: &mut IntegratedGame<'_, '_, Host<'_, S>>,
        game: &mut Game<'_>,
    ) {
        let mut beginning = self.beginning;
        if self.endless.is_some() {
            let seed = game.memory().number(facts::SEED);
            beginning.arrival.land = worlds::outdoors(seed.cast_unsigned());
        }
        if stage::begin(runner, game, &beginning) {
            game.set_amount(Amount::Magic, self.limits().magic);
        }
        if game.memory().scene().module == stage::LOAD_FILE {
            self.settle(game.bytes_mut());
            game.bytes_mut().set_flag(facts::SATCHEL, false);
            if self.swims {
                game.pack_mut().flippers = 1;
            }
        }
    }

    /// Makes a game that was saved with other dungeons fit those of today.
    fn settle(&self, state: &mut GameState) {
        let Some(below) = self.below else {
            return;
        };
        let inside = self.dungeon(state).map(|(number, _)| number);
        let mut changed = Vec::new();
        match below.dungeons {
            Dungeons::Listed(all) => {
                for (number, works) in all.iter().enumerate() {
                    if dungeon::settle(state, number, works) {
                        changed.push(number);
                    }
                }
            }
            // The others are made when the hero comes there.
            Dungeons::Endless(_) => {
                if let Some((number, works)) = self.dungeon(state)
                    && dungeon::settle(state, number, works)
                {
                    changed.push(number);
                }
            }
        }
        if let Some(number) = inside.filter(|number| changed.contains(number))
            && let Some(outside) = below.doors.outside(self.wilds(state), number)
        {
            place_hero(state, worlds::home(state), outside);
        }
    }

    /// Runs everything that is not alive, and the quest's own rules.
    pub fn end_turn<T: Tale>(&self, game: &mut Game<'_>) {
        arrive(game.bytes_mut());
        self.unfold(game.bytes_mut());
        self.wander(game.bytes_mut());
        if stage::is_playing(game.memory()) {
            self.play::<T>(game);
        }
        let song = self.song(game.memory());
        let state = game.bytes_mut();
        if state.number(facts::PLAYED) != song as i64 {
            state.set_number(facts::PLAYED, song as i64);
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
            T::show(state);
            stage::show_credits(state, self.credits);
        }
        if stage::is_playing(game.memory()) {
            self.speak(game);
        }
    }

    /// The buttons for menus unfold the map, or open what the hero carries.
    fn unfold(&self, state: &mut GameState) {
        let pressed = state.number(facts::MENU);
        state.set_number(facts::MENU, 0);
        let crafts = self.endless.and_then(|endless| endless.crafts);
        let is_open = state.flag(facts::SATCHEL);
        let can_open = stage::is_playing(state) && self.dungeon(state).is_none();
        if pressed == START && crafts.is_some() && (is_open || can_open) {
            state.set_flag(facts::SATCHEL, !is_open);
        } else if pressed != 0 {
            chart::toggle(state);
        }
    }

    fn play<T: Tale>(&self, game: &mut Game<'_>) {
        let state = game.bytes_mut();
        // The hero wakes up there after fainting.
        let [x, y] = facts::ENTRY.map(|part| state.number(part));
        if (x, y) != (0, 0) {
            state.set_return_place((x, y));
        }
        if let Some((days, wilds)) = self.outdoors(state) {
            days.run(state, wilds);
            if let Some(bedside) = days::bedside(state, wilds) {
                state.set_return_place(bedside);
            }
        }
        let dungeon = self.dungeon(state);
        let wilds = self.wilds(state).filter(|_| dungeon.is_none());
        if wilds.is_some() {
            atlas::explore(state);
        }
        let crafts = self.endless.and_then(|endless| endless.crafts);
        let is_busy = match wilds.zip(crafts) {
            Some((wilds, crafts)) => crafts.run(state, wilds, self.cast.gear),
            None => false,
        };
        if let Some((gear, field)) = self.cast.gear.zip(self.field(state)) {
            gear.run(state, &field, !is_busy);
        }
        if dungeon.is_none() {
            if let Some(devices) = self.devices {
                devices().run(game.bytes_mut(), (self.land)());
            }
            let trade = self.endless.and_then(|endless| endless.trade);
            if let Some((wilds, trade)) = wilds.zip(trade) {
                places::run(game, wilds, trade);
            }
            T::run(game);
        }
        let Some(below) = self.below else {
            return;
        };
        let Some((number, works)) = dungeon else {
            let place = hero_tile(game.memory());
            let state = game.bytes_mut();
            if let Some(number) = below.doors.behind(wilds, place) {
                let land = dungeon::land_of(number);
                if let Some(works) = below.dungeons.land(land) {
                    if let Some(plot) = worlds::plot_of(land) {
                        places::note_visit(state, plot);
                        dungeon::settle(state, number, works);
                    }
                    let (column, row) = works.plan.doorway();
                    enter(state, land, (column, row - 1));
                }
            }
            return;
        };
        dungeon::run(game, number, works);
        if stage::is_playing(game.memory()) && dungeon::leaves(game.memory(), works) {
            let state = game.bytes_mut();
            if let Some(outside) = below.doors.outside(self.wilds(state), number) {
                enter(state, worlds::home(state), outside);
            }
        }
    }

    /// The region that the hero is in, and has been for a little while.
    fn region(&self, state: &GameState) -> Option<Region> {
        if self.dungeon(state).is_some() {
            return None;
        }
        let region = self.wilds(state)?.region(state)?;
        (state.number(facts::REGION) == region.number + 1).then_some(region)
    }

    /// Notes when the hero comes to another region. Who only steps over the
    /// border and back does not hear another song.
    fn wander(&self, state: &mut GameState) {
        const SOON: i64 = 90;
        if state.current_land().is_none() || self.dungeon(state).is_some() {
            return;
        }
        let Some(region) = self.wilds(state).and_then(|wilds| wilds.region(state)) else {
            return;
        };
        let (known, turn) = (state.number(facts::REGION), stage::turns(state));
        if known == region.number + 1 {
            state.set_number(facts::ASTRAY, 0);
        } else if known == 0
            || state.number(facts::ASTRAY) != 0 && turn - state.number(facts::ASTRAY) > SOON
        {
            state.set_number(facts::REGION, region.number + 1);
            state.set_number(facts::ASTRAY, 0);
            state.set_number(facts::CAME, turn.max(1));
        } else if state.number(facts::ASTRAY) == 0 {
            state.set_number(facts::ASTRAY, turn.max(1));
        }
    }

    fn song(&self, state: &GameState) -> u64 {
        match self.below {
            Some(below) if below.dungeons.current(state).is_some() => {
                if self.cast.champion(state).is_some() {
                    below.ruler_song
                } else {
                    below.song
                }
            }
            _ => self
                .region(state)
                .map_or(self.beginning.song, |region| region.song),
        }
    }

    /// The panel, and the name of a place that the hero just came to.
    fn show(&self, state: &mut GameState) {
        const NAMED: i64 = 150;
        let dungeon = self.dungeon(state);
        if let Some((number, works)) = dungeon {
            panel::show_dungeon(state, number, works);
        }
        if let Some((days, wilds)) = self.outdoors(state) {
            days.show(state, wilds);
        }
        let crafts = self.endless.and_then(|endless| endless.crafts);
        let crafts = crafts.zip(self.wilds(state).filter(|_| dungeon.is_none()));
        if let Some(gear) = self.cast.gear {
            let held = crafts.and_then(|(crafts, wilds)| crafts.held_picture(state, wilds));
            panel::show_gear(state, gear, held);
        }
        if let Some((crafts, wilds)) = crafts {
            crafts.show(state, wilds, self.cast.gear);
        }
        let wilds = self.wilds(state).filter(|_| dungeon.is_none());
        if let Some(wilds) = wilds.filter(|_| state.flag(facts::MAP)) {
            atlas::show(state, wilds, &self.title(state));
        }
        panel::show_champion(state, self.cast);
        if dungeon.is_none() {
            goals::show_counts(state, self.goals);
            if let Some(devices) = self.devices {
                devices().show_clock(state);
            }
        }
        let came = state.number(facts::CAME);
        let has_map = state.flag(facts::MAP);
        if came != 0 && stage::turns(state) - came <= NAMED && !has_map {
            let place = self.region(state).map_or(self.place, |region| region.name);
            let name = dungeon.map_or(place, |(_, works)| works.plan.name);
            if !name.is_empty() {
                panel::show_title(state, name);
            }
        }
    }

    /// The name of the place around the hero, and which day it is.
    fn title(&self, state: &GameState) -> String {
        let place = self.region(state).map_or(self.place, |region| region.name);
        match self.outdoors(state) {
            Some((days, _)) => format!("{place}, day {}", days.day(state)),
            None => place.to_owned(),
        }
    }

    fn is_won(&self, state: &GameState) -> bool {
        match self.is_won {
            Some(is_won) => is_won(state),
            None => !self.goals.is_empty() && self.goals.iter().all(|goal| goal.is_done(state)),
        }
    }

    /// The buttons to press now to win.
    #[must_use]
    pub fn autopilot(&'static self, state: &GameState, turn: u64) -> u16 {
        if self.below.is_some() && self.cast.gear.is_some() {
            Guide { adventure: self }.buttons(state, turn)
        } else {
            seeker::buttons(self, state, turn)
        }
    }

    /// Says what waits to be said, or that the quest is won.
    fn speak(&self, game: &mut Game<'_>) {
        let state = game.bytes_mut();
        if !state.flag(facts::WON) && self.is_won(state) {
            let all = things::all(state);
            if all.iter().all(|(_, thing)| thing.what != What::Puff) {
                stage::win(game, self.won);
            }
            return;
        }
        let said = state.number(facts::SAY);
        if said > 0 {
            state.set_number(facts::SAY, 0);
            stage::say(game, said as u16 - 1);
        }
    }
}

/// Nothing flies from one land to the other.
fn arrive(state: &mut GameState) {
    let land = state.current_land().map_or(0, |land| land as i64 + 1);
    if state.number(facts::LAND) != land {
        state.set_number(facts::LAND, land);
        things::clear(state);
        let turn = stage::turns(state);
        state.set_number(facts::CAME, turn);
    }
}

fn enter(state: &mut GameState, land: u64, place: TilePlace) {
    place_hero(state, land, place);
    state.set_flag(facts::SAVE, true);
    stage::play(state, sounds::OPENED);
}

fn place_hero(state: &mut GameState, land: u64, place: TilePlace) {
    let (x, y) = standing_on(place);
    // Ways are two tiles wide, and the hero comes in the middle.
    let place = (x + TILE_SIZE / 2, y);
    state.set_number(facts::ENTRY[0], place.0);
    state.set_number(facts::ENTRY[1], place.1);
    state.enter_land(Arrival { land, place });
}
