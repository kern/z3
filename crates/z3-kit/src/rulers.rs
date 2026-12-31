//! Moves of those who rule a dungeon. A quest puts some of them together for
//! each of its rulers, with other numbers as they get weaker. Every move that
//! goes somewhere also keeps to the room.

use z3_engine::game::Game;
use z3_engine::land::WidePlace;
use z3_engine::scenes::QuestScenes;
use z3_engine::sprite::Sprite;

use crate::foes::{COUNT, FACING, Foe};
use crate::habits::{STAGE, chance, fights, go, prowl, set_speed, speed_of};
use crate::sounds;
use crate::stage::{self, Host, around, middle_of_character as middle, play, toward, turns};
use crate::things::{self, What};

/// Someone's middle.
#[must_use]
pub fn place_of(game: &Game<'_>, foe: &Foe) -> WidePlace {
    middle(game.memory().character_place(foe.slot))
}

/// Whether someone has waited long enough. If so, the next wait begins.
pub fn is_time(game: &mut Game<'_>, foe: &Foe, wait: u8) -> bool {
    let done = game.sprite(foe.slot).main_delay() == 0;
    if done {
        game.set_sprite_main_delay(foe.slot, wait);
    }
    done
}

/// Throws something at the hero.
pub fn shoot(game: &mut Game<'_>, foe: &Foe, what: What, speed: i64) {
    let place = place_of(game, foe);
    let speed = toward(place, stage::middle(game.memory()), speed);
    things::add(game.bytes_mut(), what, place, speed);
    play(game.bytes_mut(), sounds::THROWN);
}

/// Throws so many of something in all directions, one of them at the hero.
pub fn spray(game: &mut Game<'_>, foe: &Foe, what: What, count: i64, speed: i64) {
    let place = place_of(game, foe);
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

/// Walks after the hero for some turns, then stands for some. While they
/// stand, returns how many turns of that are left. The stage is 0 while they
/// walk.
pub fn walk_and_stand<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    foe: &Foe,
    [walk, stand]: [u8; 2],
) -> Option<u8> {
    let slot = foe.slot;
    if game.sprite(slot).field(STAGE) == 0 {
        prowl(host, game, slot, foe.kind.nature());
        if is_time(game, foe, stand) {
            game.set_sprite_field(slot, STAGE, 1);
        }
        return None;
    }
    fights(host, game, slot);
    let left = game.sprite(slot).main_delay();
    if left == 0 {
        game.set_sprite_field(slot, STAGE, 0);
        game.set_sprite_main_delay(slot, walk);
    }
    Some(left)
}

/// The stage of someone who fell into a [heap].
pub const HEAP: u8 = 2;

/// Falls into a heap each time that they lose another of so many `parts` of
/// their health, and shows `pose`. Returns whether they lie there now.
pub fn heap<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    foe: &Foe,
    (parts, pose): (i64, u8),
) -> bool {
    const LIES: u8 = 110;
    const RISES: u8 = 60;
    let slot = foe.slot;
    let falls = ((99 - foe.left(game)).max(0) / (100 / parts + 1)) as u8;
    let sprite = game.sprite(slot);
    if sprite.field(STAGE) == HEAP {
        let left = sprite.main_delay();
        Sprite::new(game.bytes_mut(), host).sprite_check_damage_from_link(slot);
        if left == 0 {
            game.set_sprite_field(slot, STAGE, 0);
            game.set_sprite_main_delay(slot, RISES);
        }
        return true;
    }
    if falls <= sprite.field(COUNT) {
        return false;
    }
    game.set_sprite_field(slot, COUNT, falls);
    game.set_sprite_field(slot, STAGE, HEAP);
    game.set_sprite_main_delay(slot, LIES);
    game.set_sprite_aux2_delay(slot, 0);
    game.set_sprite_graphics(slot, pose);
    play(game.bytes_mut(), sounds::SHUT);
    true
}

/// Walks after the hero, and leaps at them every `wait` turns. Returns whether
/// they just came down. The leap itself takes as long as their
/// [`Lift`](crate::foes::Lift) says.
pub fn leap<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    foe: &Foe,
    (speed, turns_up, wait): (i64, u8, u8),
) -> bool {
    let slot = foe.slot;
    if game.sprite(slot).field(STAGE) == 0 {
        let left = game.sprite(slot).main_delay();
        prowl(host, game, slot, foe.kind.nature());
        let step = (turns(game.memory()) / 10 % 2) as u8;
        game.set_sprite_graphics(slot, step);
        if left == 0 {
            let hero = stage::middle(game.memory());
            let speed = toward(place_of(game, foe), hero, speed);
            set_speed(game, slot, speed);
            game.set_sprite_field(slot, STAGE, 1);
            game.set_sprite_aux2_delay(slot, turns_up);
        }
        return false;
    }
    go(host, game, slot);
    foe.stay_in_room(game, 4);
    if game.sprite(slot).aux2_delay() != 0 {
        return false;
    }
    fights(host, game, slot);
    game.set_sprite_field(slot, STAGE, 0);
    game.set_sprite_main_delay(slot, wait);
    true
}

/// Throws four of something straight up, down and aside, with a crash.
pub fn crash(game: &mut Game<'_>, foe: &Foe, what: What, speed: i64) {
    let place = place_of(game, foe);
    for number in 0..4 {
        things::add(game.bytes_mut(), what, place, around(number, 4, speed));
    }
    play(game.bytes_mut(), sounds::QUAKE);
}

/// Flies a figure of eight through the room, faster with more `hurry`.
pub fn swoop<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    foe: &Foe,
    (speed, hurry): (i64, f64),
) {
    let state = game.memory();
    let Some(center) = foe.foes.room_middle(state) else {
        return;
    };
    let time = turns(state) as f64 / 60.0 * hurry;
    let goal = (
        center.0 + (time.sin() * 78.0) as i64,
        center.1 + ((time * 2.0).sin() * 44.0) as i64,
    );
    let own = state.character_place(foe.slot);
    let far = (goal.0 - own.0).abs().max((goal.1 - own.1).abs());
    set_speed(game, foe.slot, toward(own, goal, speed.min(far * 4)));
    go(host, game, foe.slot);
    foe.stay_in_room(game, 8);
}

/// Goes straight on and turns at every wall.
pub fn bounce<S: QuestScenes>(host: &mut Host<'_, S>, game: &mut Game<'_>, foe: &Foe, speed: i64) {
    let (across, down) = speed_of(game, foe.slot);
    let sign = |speed: i64| if speed < 0 { -1 } else { 1 };
    let speed = (sign(across) * speed, sign(down) * speed * 3 / 4);
    set_speed(game, foe.slot, speed);
    go(host, game, foe.slot);
    foe.stay_in_room(game, 14);
}

/// Goes straight for the hero, through everything.
pub fn chase<S: QuestScenes>(host: &mut Host<'_, S>, game: &mut Game<'_>, foe: &Foe, speed: i64) {
    let hero = stage::middle(game.memory());
    let speed = toward(place_of(game, foe), hero, speed);
    set_speed(game, foe.slot, speed);
    go(host, game, foe.slot);
    foe.stay_in_room(game, 14);
}

/// Stays above the hero in the upper half of the room, and comes down now and
/// then.
pub fn loom<S: QuestScenes>(host: &mut Host<'_, S>, game: &mut Game<'_>, foe: &Foe, speed: i64) {
    let state = game.memory();
    let Some(center) = foe.foes.room_middle(state) else {
        return;
    };
    let (own, hero) = (state.character_place(foe.slot), stage::middle(state));
    let comes = turns(state) / 200 % 3 == 2;
    let goal = (hero.0 - 8, center.1 + if comes { 34 } else { -26 });
    let part = |from: i64, to: i64| (to - from).clamp(-1, 1) * speed;
    set_speed(game, foe.slot, (part(own.0, goal.0), part(own.1, goal.1)));
    go(host, game, foe.slot);
    foe.stay_in_room(game, 22);
}

/// Always looks at the hero: three pictures from the front, which take turns,
/// and one from the side.
pub fn watch(game: &mut Game<'_>, foe: &Foe) {
    let state = game.memory();
    let (own, hero) = (place_of(game, foe), stage::middle(state));
    let (across, down) = (hero.0 - own.0, hero.1 - own.1);
    let side = across.abs() > down.abs();
    let pose = if side { 3 } else { turns(state) / 16 % 3 };
    game.set_sprite_graphics(foe.slot, pose as u8);
    game.set_sprite_field(foe.slot, FACING, u8::from(side && across < 0));
}

/// Vanishes from a place and appears somewhere else in the room, not too close
/// to the hero. Returns whether there was such a place; if not, try again.
pub fn vanish(game: &mut Game<'_>, foe: &Foe, from: WidePlace) -> bool {
    let state = game.memory();
    let Some(center) = foe.foes.room_middle(state) else {
        return false;
    };
    let hero = stage::middle(state);
    let spot = around((chance(state, foe.slot) % 12) as i64, 12, 1000);
    let spot = (center.0 + spot.0 * 72 / 1000, center.1 + spot.1 * 42 / 1000);
    if (spot.0 - hero.0).abs().max((spot.1 - hero.1).abs()) < 40 {
        return false;
    }
    let state = game.bytes_mut();
    things::add(state, What::Puff, from, (0, 0));
    state.place_character(foe.slot, spot);
    things::add(state, What::Puff, middle(spot), (0, 0));
    play(state, sounds::DISC);
    true
}
