//! What a quest gives its characters to do: the [natives](crate::natives) with
//! the sounds of a fight, and some steps for those who need more.

use std::ops::Range;

use z3_engine::characters::bodies::Facing;
use z3_engine::characters::sprite::Sprite;
use z3_engine::characters::sprite_state::SpriteField;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{TILE_SIZE, TilePlace, WidePlace};
use z3_engine::scenes::QuestScenes;

use crate::art::scatter;
use crate::natives::Mind;
use crate::sounds;
use crate::stage::{self, Host, middle_of_character as middle, play, turns};
use crate::things::{self, What};

/// Dots across and down where someone belongs.
pub type Area = [Range<i64>; 2];

/// The field that everyone keeps their stage in, from 0.
pub const STAGE: SpriteField = SpriteField::AiState;

/// Lets someone do what one of the natives does.
pub fn live<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    slot: usize,
    turn: impl FnOnce(&mut Mind<'_, '_, Host<'_, S>>),
) {
    let was_hit = game.sprite(slot).hit_timer() != 0;
    turn(&mut Mind::new(game, host));
    if !was_hit && game.sprite(slot).hit_timer() != 0 {
        play(game.bytes_mut(), sounds::HIT);
    }
}

/// A number that nobody can guess.
#[must_use]
pub fn chance(state: &GameState, slot: usize) -> u64 {
    /// Everyone has a row of chances of their own, and the lowest bits of each
    /// are too much alike.
    const APART: i64 = 7919;
    const FIRST: i64 = 13;
    const ALIKE: u32 = 7;
    scatter(turns(state), slot as i64 * APART + FIRST) >> ALIKE
}

/// Lets someone hit and be hit. False while they can do nothing else.
pub fn fights<S: QuestScenes>(host: &mut Host<'_, S>, game: &mut Game<'_>, slot: usize) -> bool {
    let hit = game.sprite(slot).hit_timer();
    let mut body = Sprite::new(game.bytes_mut(), host);
    if body.sprite_return_if_recoiling(slot) {
        return false;
    }
    if body.sprite_check_damage_from_link(slot) != 0 && hit == 0 {
        play(game.bytes_mut(), sounds::HIT);
    }
    Sprite::new(game.bytes_mut(), host).sprite_check_damage_to_link(slot);
    true
}

/// The speed of someone.
#[must_use]
pub fn speed_of(game: &Game<'_>, slot: usize) -> (i64, i64) {
    let sprite = game.sprite(slot);
    (
        i64::from(sprite.signed_field(SpriteField::VelocityX)),
        i64::from(sprite.signed_field(SpriteField::VelocityY)),
    )
}

/// Changes the speed of someone.
pub fn set_speed(game: &mut Game<'_>, slot: usize, (across, down): (i64, i64)) {
    const FASTEST: i64 = 120;
    let part = |speed: i64| speed.clamp(-FASTEST, FASTEST) as i8;
    game.set_sprite_signed_field(slot, SpriteField::VelocityX, part(across));
    game.set_sprite_signed_field(slot, SpriteField::VelocityY, part(down));
}

/// Whether the hero is in line with a place and not far: the way there.
#[must_use]
pub fn in_line(state: &GameState, (x, y): WidePlace, far: i64) -> Option<(i64, i64)> {
    /// So far beside the line still counts.
    const BESIDE: i64 = 10;
    let hero = stage::middle(state);
    let (across, down) = (hero.0 - x, hero.1 - y);
    match (across.abs(), down.abs()) {
        (0..BESIDE, away) if away < far => Some((0, down.signum())),
        (away, 0..BESIDE) if away < far => Some((across.signum(), 0)),
        _ => None,
    }
}

/// Throws something the way that someone looks.
pub fn throw_ahead(game: &mut Game<'_>, slot: usize, what: What) {
    const ROCK: i64 = 34;
    const OTHERS: i64 = 28;
    let speed = if what == What::Rock { ROCK } else { OTHERS };
    let (across, down) = Facing::from_number(game.sprite(slot).scratch_d()).step();
    let state = game.bytes_mut();
    let place = middle(state.character_place(slot));
    things::add(state, what, place, (across * speed, down * speed));
    play(state, sounds::THROWN);
}

/// Throws something at the hero when they are in line, but not again too soon.
pub fn throw_in_line(game: &mut Game<'_>, slot: usize, what: What, wait: u8) {
    const SPEED: i64 = 28;
    const FAR: i64 = 120;
    /// They wait up to so many turns longer.
    const MORE: u64 = 40;
    if game.sprite(slot).aux1_delay() != 0 {
        return;
    }
    let state = game.bytes_mut();
    let place = middle(state.character_place(slot));
    let Some((across, down)) = in_line(state, place, FAR) else {
        return;
    };
    things::add(state, what, place, (across * SPEED, down * SPEED));
    play(state, sounds::THROWN);
    let more = (chance(state, slot) % MORE) as u8;
    game.set_sprite_aux1_delay(slot, wait + more);
}

/// Keeps someone in the part of a land where they belong. Returns whether they
/// were about to leave it.
pub fn stay_in(game: &mut Game<'_>, slot: usize, area: &Area, edge: i64) -> bool {
    let (x, y) = game.memory().character_place(slot);
    let within =
        |place: i64, dots: &Range<i64>| place.clamp(dots.start + edge, dots.end - TILE_SIZE - edge);
    let kept = (within(x, &area[0]), within(y, &area[1]));
    if kept == (x, y) {
        return false;
    }
    let speed = speed_of(game, slot);
    // Back from the wall.
    let turn = |speed: i64, from: i64, to: i64| match to - from {
        0 => speed,
        1.. => speed.abs(),
        _ => -speed.abs(),
    };
    set_speed(
        game,
        slot,
        (turn(speed.0, x, kept.0), turn(speed.1, y, kept.1)),
    );
    game.bytes_mut().place_character(slot, kept);
    true
}

/// Moves someone at their speed, through everything.
pub fn go<S: QuestScenes>(host: &mut Host<'_, S>, game: &mut Game<'_>, slot: usize) {
    Sprite::new(game.bytes_mut(), host).sprite_move_xy(slot);
}

/// Puts someone in line with the hero, a few steps away, where it is free.
/// Returns whether it was.
pub fn appear(
    game: &mut Game<'_>,
    slot: usize,
    is_free: impl Fn(&GameState, TilePlace) -> bool,
) -> bool {
    const CLOSEST: i64 = 3;
    const WAYS: u64 = 4;
    let state = game.bytes_mut();
    let chance = chance(state, slot);
    let tile = stage::hero_tile(state);
    let away = CLOSEST + (chance / (WAYS * 2) % 2) as i64;
    let (across, down) = Facing::from_number((chance % WAYS) as u8).step();
    let spot = (tile.0 + across * away, tile.1 + down * away);
    let found = is_free(state, spot);
    if found {
        state.place_character(slot, (spot.0 * TILE_SIZE, spot.1 * TILE_SIZE));
    }
    found
}
