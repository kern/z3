//! Moves of those who rule a dungeon, for rulers who are not like one of the
//! [natives](crate::natives), or do more. A quest puts some of them together,
//! with other numbers as they get weaker. Every move that
//! goes somewhere also keeps to the room.

use z3_engine::game::Game;
use z3_engine::overworld::land::WidePlace;
use z3_engine::scenes::QuestScenes;

use crate::cast::{Actor, Look};
use crate::habits::{chance, go, set_speed};
use crate::sounds;
use crate::stage::{self, Host, around, middle_of_character as middle, play, toward, turns};
use crate::things::{self, What};

/// Someone's middle.
#[must_use]
pub fn place_of(game: &Game<'_>, actor: &Actor) -> WidePlace {
    middle(game.memory().character_place(actor.slot))
}

/// Whether someone has waited long enough. If so, the next wait begins.
pub fn is_time(game: &mut Game<'_>, actor: &Actor, wait: u8) -> bool {
    let done = game.sprite(actor.slot).main_delay() == 0;
    if done {
        game.set_sprite_main_delay(actor.slot, wait);
    }
    done
}

/// Whether it is one of the turns, `wait` apart, when someone does something.
/// For those whose own clock is in use.
#[must_use]
pub fn comes_round(game: &Game<'_>, actor: &Actor, wait: i64) -> bool {
    (turns(game.memory()) + actor.slot as i64 * 7) % wait == wait - 1
}

/// Throws something at the hero.
pub fn shoot(game: &mut Game<'_>, actor: &Actor, what: What, speed: i64) {
    let place = place_of(game, actor);
    let speed = toward(place, stage::middle(game.memory()), speed);
    things::add(game.bytes_mut(), what, place, speed);
    play(game.bytes_mut(), sounds::THROWN);
}

/// Throws so many of something in all directions, one of them at the hero.
pub fn spray(game: &mut Game<'_>, actor: &Actor, what: What, count: i64, speed: i64) {
    let place = place_of(game, actor);
    let hero = stage::middle(game.memory());
    let first = ((hero.1 - place.1) as f64).atan2((hero.0 - place.0) as f64);
    for number in 0..count {
        let turn = first + std::f64::consts::TAU * number as f64 / count as f64;
        let part = |way: f64| (way * speed as f64).round() as i64;
        let speed = (part(turn.cos()), part(turn.sin()));
        things::add(game.bytes_mut(), what, place, speed);
    }
    play(game.bytes_mut(), sounds::THROWN);
}

/// Spits three of something from a place toward the hero, side by side.
pub fn spit(game: &mut Game<'_>, from: WidePlace, what: What, speed: i64) {
    let first = toward(from, stage::middle(game.memory()), speed);
    for side in [-10, 0, 10] {
        things::add(game.bytes_mut(), what, from, (first.0 + side, first.1));
    }
    play(game.bytes_mut(), sounds::ROAR);
}

/// Throws four of something straight up, down and aside, with a crash.
pub fn crash(game: &mut Game<'_>, actor: &Actor, what: What, speed: i64) {
    let place = place_of(game, actor);
    for number in 0..4 {
        things::add(game.bytes_mut(), what, place, around(number, 4, speed));
    }
    play(game.bytes_mut(), sounds::QUAKE);
}

/// Goes straight for the hero, through everything.
pub fn chase<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    actor: &Actor,
    speed: i64,
) {
    let hero = stage::middle(game.memory());
    let speed = toward(place_of(game, actor), hero, speed);
    set_speed(game, actor.slot, speed);
    go(host, game, actor.slot);
    actor.stay_in_room(game, 14);
}

/// Stays above the hero in the upper half of the room, and comes down now and
/// then.
pub fn loom<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    actor: &Actor,
    speed: i64,
) {
    let state = game.memory();
    let Some(center) = actor.cast.room_middle(state) else {
        return;
    };
    let (own, hero) = (state.character_place(actor.slot), stage::middle(state));
    let comes = turns(state) / 200 % 3 == 2;
    let goal = (hero.0 - 8, center.1 + if comes { 34 } else { -26 });
    let part = |from: i64, to: i64| (to - from).clamp(-1, 1) * speed;
    set_speed(game, actor.slot, (part(own.0, goal.0), part(own.1, goal.1)));
    go(host, game, actor.slot);
    actor.stay_in_room(game, 22);
}

/// Looks at the hero: three pictures from the front, which take turns, and one
/// from the side.
#[must_use]
pub fn watch(game: &Game<'_>, actor: &Actor) -> Look {
    let state = game.memory();
    let (own, hero) = (place_of(game, actor), stage::middle(state));
    let (across, down) = (hero.0 - own.0, hero.1 - own.1);
    let side = across.abs() > down.abs();
    let pose = if side { 3 } else { turns(state) / 16 % 3 };
    Look {
        turned: side && across < 0,
        ..Look::pose(pose as u8)
    }
}

/// Vanishes from a place and appears somewhere else in the room, not too close
/// to the hero. Returns whether there was such a place; if not, try again.
pub fn vanish(game: &mut Game<'_>, actor: &Actor, from: WidePlace) -> bool {
    let state = game.memory();
    let Some(center) = actor.cast.room_middle(state) else {
        return false;
    };
    let hero = stage::middle(state);
    let spot = around((chance(state, actor.slot) % 12) as i64, 12, 1000);
    let spot = (center.0 + spot.0 * 72 / 1000, center.1 + spot.1 * 42 / 1000);
    if (spot.0 - hero.0).abs().max((spot.1 - hero.1).abs()) < 40 {
        return false;
    }
    let state = game.bytes_mut();
    things::add(state, What::Puff, from, (0, 0));
    state.place_character(actor.slot, spot);
    things::add(state, What::Puff, middle(spot), (0, 0));
    play(state, sounds::DISC);
    true
}
