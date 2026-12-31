//! Someone who goes with the hero and brings them what lies about.
//!
//! A quest says who, lets them [stand](Partner::waits) somewhere until the hero
//! talks to them, and [runs](Partner::run) them from then on.

use z3_engine::artwork::{Depth, Image};
use z3_engine::bodies::{Facing, Gait};
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::land::WidePlace;
use z3_engine::scenes::QuestScenes;

use std::sync::{Arc, OnceLock};

use crate::art;
use crate::folk;
use crate::natives::companion;
use crate::sheet::{flashing, picture};
use crate::sounds;
use crate::stage::{self, Host, middle_of_character, toward, turns};
use crate::things::{self, FINE, What};

/// How far around them they see what lies about, in dots.
const SIGHT: i64 = 48;
/// How fast they bring it, in dots a turn.
const HASTE: i64 = 2;
/// A hero who is so far from their last step came another way.
const JUMP: i64 = 32;

#[derive(Debug)]
pub struct Partner {
    pictures: &'static str,
    colors: usize,
    gait: &'static Gait,
    joined: u64,
    /// Their pictures, and the same turned around.
    body: OnceLock<Vec<[Arc<Image>; 2]>>,
}

impl Partner {
    /// Someone by the name of their pictures. `colors` says which of the colors
    /// of someone who is hit are theirs, and `joined` is the quest's number for
    /// whether they came along.
    #[must_use]
    pub const fn new(
        (pictures, colors): (&'static str, usize),
        gait: &'static Gait,
        joined: u64,
    ) -> Self {
        Self {
            pictures,
            colors,
            gait,
            joined,
            body: OnceLock::new(),
        }
    }

    #[must_use]
    pub fn is_along(&self, state: &GameState) -> bool {
        state.flag(self.joined)
    }

    fn show(&self, state: &mut GameState, (x, y): WidePlace, facing: Facing, turn: i64) {
        let body = self.body.get_or_init(|| {
            let bodies = flashing(self.pictures).into_iter();
            let own = bodies.map(|colors| colors[self.colors].clone());
            own.map(|image| [image.clone(), art::turned(&image)])
                .collect()
        });
        let pose = usize::from(self.gait.pose(facing, turn as u8)) % body.len();
        let image = &body[pose][usize::from(self.gait.turns == Some(facing))];
        stage::show(state, &picture("shadow"), (x, y + 11), Depth::Characters);
        stage::stand(state, image, (x + 8, y + 17));
    }

    /// Runs them while they stand somewhere. They come along once the hero
    /// talks to them, and are gone from there. True in that turn.
    pub fn waits<S: QuestScenes>(
        &self,
        host: &mut Host<'_, S>,
        game: &mut Game<'_>,
        slot: usize,
    ) -> bool {
        let state = game.bytes_mut();
        let place = state.character_place(slot);
        let turn = turns(state) / 4;
        self.show(state, place, Facing::Down, turn);
        if !folk::is_asked(host, game, slot) {
            return false;
        }
        companion::joins(game, host, slot);
        game.set_sprite_state(slot, 0);
        let state = game.bytes_mut();
        state.set_flag(self.joined, true);
        state.set_flag(stage::facts::SAVE, true);
        stage::play(state, sounds::SECRET);
        true
    }

    /// Runs them while they go with the hero.
    pub fn run<S: QuestScenes>(&self, host: &mut Host<'_, S>, game: &mut Game<'_>) {
        if !self.is_along(game.memory()) {
            return;
        }
        let far = |(x, y): (i64, i64)| x.abs().max(y.abs());
        if far(from_hero(game, companion::last_step(game))) > JUMP {
            companion::begins(game, host);
        }
        if stage::is_playing(game.memory()) {
            companion::notes_step(game);
            companion::follows(game);
        }
        let step = companion::step(game);
        let away = from_hero(game, (step.x, step.y));
        let walks = game.get_u8(at::LINK_X_VEL) | game.get_u8(at::LINK_Y_VEL) != 0;
        let state = game.bytes_mut();
        let hero = state.hero_place();
        let place = (hero.0 + away.0, hero.1 + away.1);
        let turn = if walks { turns(state) } else { 0 };
        // Nobody sees them where they would hide the hero.
        if far(away) >= 6 {
            self.show(state, place, Facing::from_number(step.look & 3), turn);
        }
        if stage::is_playing(state) {
            fetch(state, middle_of_character(place));
        }
    }
}

/// How far a step is from the hero.
fn from_hero(game: &Game<'_>, (x, y): (u16, u16)) -> (i64, i64) {
    let away = |step: u16, hero| i64::from(step.wrapping_sub(game.get_u16(hero)).cast_signed());
    (away(x, at::LINK_X_COORD), away(y, at::LINK_Y_COORD))
}

/// Brings the hero what lies near.
fn fetch(state: &mut GameState, near: WidePlace) {
    const RESTS: i64 = 24;
    let hero = stage::middle(state);
    for (number, mut thing) in things::all(state) {
        let is_small = matches!(
            thing.what,
            What::Coin | What::RedCoin | What::Heart | What::Jar
        );
        if is_small && thing.age > RESTS && thing.is_near(near, SIGHT) {
            let (across, down) = toward(thing.dot(), hero, HASTE * FINE);
            thing.place = (thing.place.0 + across, thing.place.1 + down);
            things::set(state, number, Some(thing));
        }
    }
}
