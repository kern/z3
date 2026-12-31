//! What characters do besides what the engine makes them do: walking about,
//! hopping, flying, sliding, darting out and haunting.
//!
//! A quest calls one of these each turn for a character, with its own numbers.

use std::ops::Range;

use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::land::{TILE_SIZE, TilePlace, WidePlace};
use z3_engine::scenes::QuestScenes;
use z3_engine::sprite::Sprite;
use z3_engine::sprite_state::SpriteField;

use crate::art::scatter;
use crate::sounds;
use crate::stage::{self, Host, around, middle_of_character as middle, play, toward, turns};
use crate::things::{self, What};

/// Dots across and down where someone belongs.
pub type Area = [Range<i64>; 2];

/// How fast someone is, and from how close they come after the hero.
#[derive(Clone, Copy, Debug)]
pub struct Nature {
    pub speed: u8,
    pub sees: i64,
}

/// The field that habits keep their stage in, from 0.
pub const STAGE: SpriteField = SpriteField::AiState;

/// A number that nobody can guess.
#[must_use]
pub fn chance(state: &GameState, slot: usize) -> u64 {
    scatter(turns(state), slot as i64 * 7919 + 13) >> 7
}

/// Lets someone move at some speed, turn at walls, fight and be thrown back.
pub fn prowl<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    slot: usize,
    Nature { speed, sees }: Nature,
) {
    const THINK: u8 = 48;
    let hit = game.sprite(slot).hit_timer();
    let mut body = Sprite::new(game.bytes_mut(), host);
    if body.sprite_return_if_inactive(slot) || body.sprite_return_if_recoiling(slot) {
        return;
    }
    if body.sprite_check_damage_from_link(slot) != 0 && hit == 0 {
        play(game.bytes_mut(), sounds::HIT);
    }
    let mut body = Sprite::new(game.bytes_mut(), host);
    body.sprite_check_damage_to_link(slot);
    let blocked = body.sprite_check_tile_collision(slot) != 0;
    if game.sprite(slot).aux1_delay() == 0 || blocked {
        let (own, hero) = (
            game.memory().character_place(slot),
            game.memory().hero_place(),
        );
        let near = (own.0 - hero.0).abs().max((own.1 - hero.1).abs()) < sees;
        if near && !blocked {
            let mut body = Sprite::new(game.bytes_mut(), host);
            body.sprite_apply_speed_towards_link(slot, speed);
            game.set_sprite_aux1_delay(slot, THINK / 3);
        } else {
            use z3_engine::sprite::SpriteHooks as _;
            let way = host.random_u8(game);
            let (ahead, back) = (speed / 2, (speed / 2).wrapping_neg());
            let (x, y) = [(ahead, 0), (back, 0), (0, ahead), (0, back)][usize::from(way & 3)];
            game.set_sprite_velocity_x(slot, x);
            game.set_sprite_velocity_y(slot, y);
            game.set_sprite_aux1_delay(slot, THINK + (way >> 3));
        }
        if blocked {
            return;
        }
    }
    Sprite::new(game.bytes_mut(), host).sprite_move_xy(slot);
    game.face_ahead(slot);
}

/// Lets someone run like the original's crabs: fast to the sides, slowly up
/// and down, and another way at every wall.
pub fn scuttle<S: QuestScenes>(host: &mut Host<'_, S>, game: &mut Game<'_>, slot: usize) {
    use z3_engine::sprite::SpriteHooks as _;
    const ACROSS: [i8; 4] = [28, -28, 0, 0];
    const DOWN: [i8; 4] = [0, 0, 12, -12];
    let hit = game.sprite(slot).hit_timer();
    let mut body = Sprite::new(game.bytes_mut(), host);
    if body.sprite_return_if_inactive(slot) || body.sprite_return_if_recoiling(slot) {
        return;
    }
    if body.sprite_check_damage_from_link(slot) != 0 && hit == 0 {
        play(game.bytes_mut(), sounds::HIT);
    }
    let mut body = Sprite::new(game.bytes_mut(), host);
    body.sprite_check_damage_to_link(slot);
    body.sprite_move_xy(slot);
    let blocked = body.sprite_check_tile_collision(slot) != 0;
    if blocked || game.sprite(slot).main_delay() == 0 {
        let delay = (host.random_u8(game) & 63) + 32;
        game.set_sprite_main_delay(slot, delay);
        game.set_sprite_scratch_d(slot, delay & 3);
    }
    let way = usize::from(game.sprite(slot).scratch_d() & 3);
    game.set_sprite_signed_field(slot, SpriteField::VelocityX, ACROSS[way]);
    game.set_sprite_signed_field(slot, SpriteField::VelocityY, DOWN[way]);
    let step = game.sprite(slot).subtype2().wrapping_add(1);
    game.set_sprite_subtype2(slot, step);
    game.set_sprite_graphics(slot, step >> if way < 2 { 1 } else { 3 } & 1);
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
    let part = |speed: i64| speed.clamp(-120, 120) as i8;
    game.set_sprite_signed_field(slot, SpriteField::VelocityX, part(across));
    game.set_sprite_signed_field(slot, SpriteField::VelocityY, part(down));
}

/// Whether the hero is in line with a place and not far: the way there.
#[must_use]
pub fn in_line(state: &GameState, (x, y): WidePlace, far: i64) -> Option<(i64, i64)> {
    let hero = stage::middle(state);
    let (across, down) = (hero.0 - x, hero.1 - y);
    match (across.abs(), down.abs()) {
        (0..10, away) if away < far => Some((0, down.signum())),
        (away, 0..10) if away < far => Some((across.signum(), 0)),
        _ => None,
    }
}

/// Throws something at the hero when they are in line.
pub fn throw(game: &mut Game<'_>, slot: usize, what: What, wait: u8) {
    if game.sprite(slot).main_delay() != 0 {
        return;
    }
    let state = game.memory();
    let place = middle(state.character_place(slot));
    let speed = if what == What::Rock { 34 } else { 28 };
    let Some((across, down)) = in_line(state, place, 120) else {
        return;
    };
    let more = (chance(state, slot) % 40) as u8;
    things::add(
        game.bytes_mut(),
        what,
        place,
        (across * speed, down * speed),
    );
    play(game.bytes_mut(), sounds::THROWN);
    game.set_sprite_main_delay(slot, wait + more);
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

/// Lets someone leap about, and toward a hero they see.
pub fn hop<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    slot: usize,
    nature: Nature,
) {
    const LEAP: u8 = 32;
    if !fights(host, game, slot) {
        return;
    }
    if game.sprite(slot).aux2_delay() > 0 {
        let mut body = Sprite::new(game.bytes_mut(), host);
        if body.sprite_check_tile_collision(slot) == 0 {
            body.sprite_move_xy(slot);
        }
        game.set_sprite_graphics(slot, 1);
        return;
    }
    game.set_sprite_graphics(slot, 0);
    if game.sprite(slot).main_delay() != 0 {
        return;
    }
    let state = game.memory();
    let (own, hero, chance) = (
        middle(state.character_place(slot)),
        stage::middle(state),
        chance(state, slot),
    );
    let near = (own.0 - hero.0).abs().max((own.1 - hero.1).abs()) < nature.sees;
    let speed = i64::from(nature.speed);
    let way = if near {
        toward(own, hero, speed)
    } else {
        around((chance % 8) as i64, 8, speed)
    };
    set_speed(game, slot, way);
    game.set_sprite_aux2_delay(slot, LEAP);
    game.set_sprite_main_delay(slot, LEAP + 24 + (chance / 8 % 30) as u8);
}

/// Lets someone flutter about and after the hero.
pub fn fly<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    slot: usize,
    (nature, home): (Nature, Option<&Area>),
) {
    let state = game.memory();
    let turn = turns(state);
    let own = middle(state.character_place(slot));
    let hero = stage::middle(state);
    let near = (own.0 - hero.0).abs().max((own.1 - hero.1).abs()) < nature.sees;
    let sway = around(turn / 20 + slot as i64 * 3, 7, 40);
    let speed = i64::from(nature.speed);
    let goal = if near {
        toward(own, (hero.0 + sway.0, hero.1 + sway.1), speed)
    } else {
        around(turn / 60 + slot as i64 * 5, 9, speed / 2)
    };
    let (across, down) = speed_of(game, slot);
    set_speed(
        game,
        slot,
        (
            across + (goal.0 - across).signum(),
            down + (goal.1 - down).signum(),
        ),
    );
    go(host, game, slot);
    if let Some(home) = home {
        stay_in(game, slot, home, 0);
    }
    let pose = [0, 1, 2, 1][(turn / 5 % 4) as usize];
    game.set_sprite_graphics(slot, pose);
}

/// Lets someone walk, and slide at a hero who is in line with them.
pub fn slide<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    slot: usize,
    nature: Nature,
) {
    const BELLY: u8 = 6;
    if game.sprite(slot).field(STAGE) == 0 {
        prowl(host, game, slot, nature);
        let state = game.memory();
        let way = in_line(state, middle(state.character_place(slot)), 100);
        if game.sprite(slot).main_delay() == 0
            && let Some((across, down)) = way
        {
            game.set_sprite_field(slot, STAGE, 1);
            game.set_sprite_main_delay(slot, 60);
            set_speed(game, slot, (across * 38, down * 38));
            play(game.bytes_mut(), sounds::THROWN);
        }
        return;
    }
    let slides = fights(host, game, slot);
    let mut body = Sprite::new(game.bytes_mut(), host);
    let blocked = slides && body.sprite_check_tile_collision(slot) != 0;
    if slides && !blocked {
        body.sprite_move_xy(slot);
    }
    game.set_sprite_graphics(slot, BELLY);
    if blocked || game.sprite(slot).main_delay() == 0 {
        game.set_sprite_field(slot, STAGE, 0);
        game.set_sprite_main_delay(slot, 90);
    }
}

/// Lets something wait until the hero is in line, dash at them and return.
pub fn dart<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    slot: usize,
    (nature, home): (Nature, Option<&Area>),
) {
    let mut body = Sprite::new(game.bytes_mut(), host);
    body.sprite_check_damage_to_link(slot);
    let moving = game.sprite(slot).field(STAGE);
    if moving == 0 {
        let state = game.memory();
        let place = middle(state.character_place(slot));
        if let Some((across, down)) = in_line(state, place, 230) {
            let speed = i64::from(nature.speed);
            set_speed(game, slot, (across * speed, down * speed));
            game.set_sprite_field(slot, STAGE, 1);
            play(game.bytes_mut(), sounds::TICK);
        }
        return;
    }
    go(host, game, slot);
    let blocked = Sprite::new(game.bytes_mut(), host).sprite_check_tile_collision(slot) != 0;
    if home.is_some_and(|home| stay_in(game, slot, home, 0)) || blocked {
        // Out fast, back slowly.
        let (across, down) = speed_of(game, slot);
        let blocked_back = moving == 2;
        let back = |speed: i64| speed.signum() * if blocked { -12 } else { 12 };
        set_speed(game, slot, (back(across), back(down)));
        game.set_sprite_field(slot, STAGE, if blocked_back { 0 } else { 2 });
    }
}

/// A phantom's time: gone, coming, there and going.
const PHANTOM: [u8; 4] = [50, 24, 60, 24];

/// Whether someone who [haunts](haunt) can be hit.
#[must_use]
pub fn haunts_now(game: &Game<'_>, slot: usize) -> bool {
    game.sprite(slot).field(STAGE) == 2
}

/// Whether someone who [haunts](haunt) can be seen.
#[must_use]
pub fn haunt_shows(game: &Game<'_>, slot: usize) -> bool {
    match game.sprite(slot).field(STAGE) {
        0 => false,
        2 => true,
        _ => turns(game.memory()) % 4 < 2,
    }
}

/// Lets someone appear beside the hero, cast a spell and vanish again.
pub fn haunt<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    slot: usize,
    is_free: impl Fn(&GameState, TilePlace) -> bool,
) {
    let stage = game.sprite(slot).field(STAGE);
    if stage == 2 && !fights(host, game, slot) {
        return;
    }
    let left = game.sprite(slot).main_delay();
    let state = game.memory();
    let place = state.character_place(slot);
    let hero = stage::middle(state);
    if stage == 2 && left == 36 {
        let speed = toward(middle(place), hero, 34);
        things::add(game.bytes_mut(), What::Spell, middle(place), speed);
        play(game.bytes_mut(), sounds::THROWN);
    }
    if left != 0 {
        return;
    }
    let state = game.memory();
    if stage == 0 {
        // Somewhere in line with the hero, a few steps away.
        let chance = chance(state, slot);
        let tile = stage::hero_tile(state);
        let away = 3 + (chance / 8 % 2) as i64;
        let (across, down) = [(1, 0), (0, 1), (-1, 0), (0, -1)][(chance % 4) as usize];
        let spot = (tile.0 + across * away, tile.1 + down * away);
        if !is_free(state, spot) {
            game.set_sprite_main_delay(slot, 2);
            return;
        }
        let pose = match (across, down) {
            (1, _) => 3,
            (-1, _) => 4,
            (_, 1) => 1,
            _ => 0,
        };
        game.set_sprite_graphics(slot, pose);
        let place = (spot.0 * TILE_SIZE, spot.1 * TILE_SIZE);
        game.bytes_mut().place_character(slot, place);
    }
    let next = (stage + 1) % 4;
    game.set_sprite_field(slot, STAGE, next);
    game.set_sprite_main_delay(slot, PHANTOM[usize::from(next)]);
}
