//! Someone who goes with the hero and picks up what they walk over.
//!
//! A quest says who, lets them [stand](Partner::waits) somewhere until the hero
//! talks to them, and [runs](Partner::run) them from then on.

use z3_engine::characters::bodies::{Facing, Gait};
use z3_engine::drawing::artwork::Image;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::WidePlace;
use z3_engine::scenes::QuestScenes;

use std::sync::{Arc, OnceLock};

use crate::art;
use crate::folk;
use crate::natives::companion;
use crate::sheet::flashing;
use crate::sounds;
use crate::stage::{self, Host, middle_of_character, turns};
use crate::things::{self, FINE, What};

/// How near something is that they pick up, in dots.
const REACH: i64 = 13;
/// Turns that something lies there before they do.
const RESTS: i64 = 24;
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

    fn show(&self, state: &mut GameState, place: WidePlace, facing: Facing, turn: i64) {
        let body = self.body.get_or_init(|| {
            let bodies = flashing(self.pictures).into_iter();
            let own = bodies.map(|colors| colors[self.colors].clone());
            own.map(|image| [image.clone(), art::turned(&image)])
                .collect()
        });
        let pose = usize::from(self.gait.pose(facing, turn as u8)) % body.len();
        let image = &body[pose][usize::from(self.gait.turns == Some(facing))];
        stage::stand_on_shadow(state, image, place);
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
        /// Who waits moves so much slower than who walks.
        const SLOWER: i64 = 4;
        let turn = turns(state) / SLOWER;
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
        let walks = game.hero().step_x | game.hero().step_y != 0;
        let state = game.bytes_mut();
        let hero = state.hero_place();
        let place = (hero.0 + away.0, hero.1 + away.1);
        let turn = if walks { turns(state) } else { 0 };
        // Nobody sees them where they would hide the hero.
        const CLOSE: i64 = 6;
        if far(away) >= CLOSE {
            self.show(state, place, step.facing(), turn);
        }
        if stage::is_playing(state) {
            pick_up(state, middle_of_character(place));
        }
    }
}

/// How far a step is from the hero.
fn from_hero(game: &Game<'_>, (x, y): (u16, u16)) -> (i64, i64) {
    let away = |step: u16, hero| i64::from(step.wrapping_sub(hero).cast_signed());
    (away(x, game.hero().x), away(y, game.hero().y))
}

/// Picks up for the hero what they walk over. What lies apart stays there.
fn pick_up(state: &mut GameState, near: WidePlace) {
    let (x, y) = stage::middle(state);
    for (number, mut thing) in things::all(state) {
        let is_small = matches!(
            thing.what,
            What::Coin | What::RedCoin | What::Heart | What::Jar
        );
        if is_small && thing.age > RESTS && thing.is_near(near, REACH) {
            thing.place = (x * FINE, y * FINE);
            things::set(state, number, Some(thing));
        }
    }
}
