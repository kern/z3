//! Those who rule a dungeon. A quest names one of these [`Ruler`]s and says what
//! it throws, or puts some of the moves here together for one of its own, with
//! other numbers as they get weaker. Every move that goes somewhere also keeps
//! to the room.

use z3_engine::game::Game;
use z3_engine::overworld::land::WidePlace;
use z3_engine::scenes::QuestScenes;

use crate::cast::{Actor, Look};
use crate::habits::{STAGE, chance, fights, go, live, set_speed};
use crate::sounds;
use crate::stage::{self, Host, around, middle_of_character as middle, play, toward, turns};
use crate::things::{self, What};

/// What a ruler does, and what it throws.
#[derive(Clone, Copy, Debug)]
pub enum Ruler {
    /// Sleeps behind a shut eye until the hero comes near, and then goes after
    /// them, staring. Hard in its stage [`ASLEEP`].
    Warden(What),
    /// Drops onto the hero, leaps, and lies in a [`HEAP`] after each hit.
    Captain(What),
    /// Swoops and sprays so many at once, whole and weakened.
    Moth(What, [i64; 2]),
    /// Floats and watches, and sprays so many at once, so many turns apart,
    /// whole and weakened.
    Eye(What, [(i64, i64); 2]),
    /// Looms over the hero and spits. Best behind a [mask](crate::cast::Guard).
    Beast(What),
    /// Chases, sprays one of two, aims another, and vanishes.
    King([What; 2], What),
}

/// The [stage](STAGE) of a [`Ruler::Warden`] whose eye is shut.
pub const ASLEEP: u8 = 0;
/// The stage of a [`Ruler::Captain`] whose bones lie in a heap.
pub const HEAP: u8 = 6;

impl Ruler {
    /// Runs someone who is one of these. Says how they look, if not just the way
    /// they go.
    pub fn run<S: QuestScenes>(
        self,
        host: &mut Host<'_, S>,
        game: &mut Game<'_>,
        actor: &Actor,
    ) -> Option<Look> {
        match self {
            Self::Warden(throws) => return stares(host, game, actor, throws),
            Self::Captain(throws) => return Some(drops(host, game, actor, throws)),
            Self::Moth(throws, counts) => swoops(host, game, actor, (throws, counts)),
            Self::Eye(throws, sprays) => {
                return Some(watches(host, game, actor, (throws, sprays)));
            }
            Self::Beast(throws) => tramples(host, game, actor, throws),
            Self::King(sprays, aims) => haunts(host, game, actor, (sprays, aims)),
        }
        None
    }
}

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

/// Opens its eye when the hero comes near, stares, and goes after them.
fn stares<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    actor: &Actor,
    throws: What,
) -> Option<Look> {
    const WALKS: u8 = 2;
    const SHUT: u8 = 6;
    let slot = actor.slot;
    live(host, game, slot, |mind| mind.cyclops(slot, false));
    let sprite = game.sprite(slot);
    if sprite.field(STAGE) != WALKS {
        return Some(Look::pose(SHUT + sprite.graphics()));
    }
    if matches!(sprite.main_delay(), 80 | 50) {
        shoot(game, actor, throws, 36);
    }
    None
}

/// Drops from the ceiling onto the hero, and leaps at them. A hit breaks it
/// into a heap, which every weapon hurts more. Out of that it leaps at once.
fn drops<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    actor: &Actor,
    throws: What,
) -> Look {
    const WAITS: u8 = 0;
    const LEAPS: u8 = 5;
    const LIES: u8 = 120;
    const POSES: [u8; 5] = [0, 1, 0, 2, 1];
    let slot = actor.slot;
    let before = game.sprite(slot);
    let (stage, left, was_up) = (before.field(STAGE), before.main_delay(), before.z() != 0);
    if stage == WAITS && left == 0 {
        // It drops once the hero is right below.
        let state = game.bytes_mut();
        let (x, y) = state.hero_place();
        state.place_character(slot, (x, y + 8));
    }
    live(host, game, slot, |mind| {
        if stage == HEAP {
            mind.check_damage_from_link(slot);
        }
        mind.bone_knight(slot);
    });
    let now = game.sprite(slot).field(STAGE);
    if now == WAITS {
        return Look::HIDDEN;
    }
    if now == HEAP {
        // Another hit does not keep it down.
        let left = if stage == HEAP { left } else { LIES };
        let next = game.sprite(slot).main_delay().min(left);
        game.set_sprite_main_delay(slot, next);
    } else if stage == HEAP {
        game.set_sprite_field(slot, STAGE, LEAPS);
        game.set_sprite_main_delay(slot, 255);
        game.set_sprite_aux1_delay(slot, 2);
    } else if was_up && game.sprite(slot).z() == 0 {
        crash(game, actor, throws, 30);
    }
    let pose = usize::from(game.sprite(slot).graphics());
    Look::pose(POSES[pose % POSES.len()])
}

/// Swoops about like a moth and sprays.
fn swoops<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    actor: &Actor,
    (throws, [whole, weak]): (What, [i64; 2]),
) {
    let slot = actor.slot;
    let count = if actor.left(game) < 50 { weak } else { whole };
    live(host, game, slot, |mind| {
        mind.moth(slot, &mut |mind, _| {
            spray(mind.game, actor, throws, count, 26)
        });
    });
}

/// Floats about, watches the hero and sprays.
fn watches<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    actor: &Actor,
    (throws, [whole, weak]): (What, [(i64, i64); 2]),
) -> Look {
    let slot = actor.slot;
    let (count, wait) = if actor.left(game) < 50 { weak } else { whole };
    live(host, game, slot, |mind| {
        mind.ice_eye(slot, &mut |_, _| {}, &mut |_, _| {});
    });
    if comes_round(game, actor, wait) {
        spray(game, actor, throws, count, 30);
    }
    watch(game, actor)
}

/// Looms over the hero and spits. Twice as fast once its mask is broken.
fn tramples<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    actor: &Actor,
    throws: What,
) {
    fights(host, game, actor.slot);
    let bare = !actor.cast.is_masked(game.memory(), actor.slot);
    let (x, y) = place_of(game, actor);
    let step = (turns(game.memory()) / 14 % 2) as u8;
    let (times, pose, wait) = if bare { (2, 2, 90) } else { (1, step, 140) };
    loom(host, game, actor, 8 * times);
    game.set_sprite_graphics(actor.slot, pose);
    if is_time(game, actor, wait) {
        spit(game, (x, y + 20), throws, 30);
    }
}

/// Chases the hero, sprays, vanishes and appears elsewhere. Gets angrier twice.
fn haunts<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    actor: &Actor,
    (sprays, aims): ([What; 2], What),
) {
    fights(host, game, actor.slot);
    let anger = match actor.left(game) {
        60.. => 0,
        30..60 => 1,
        _ => 2,
    };
    let time = game.sprite(actor.slot).main_delay();
    let turn = turns(game.memory());
    let pose = if time > 40 { 0 } else { 1 + turn / 8 % 2 };
    game.set_sprite_graphics(actor.slot, pose as u8);
    let from = place_of(game, actor);
    chase(host, game, actor, 6 + 4 * anger);
    if time == 60 {
        let what = sprays[(turn / 100 % 2) as usize];
        spray(game, actor, what, 6 + 2 * anger, 26 + 3 * anger);
    }
    if anger > 0 && matches!(time, 36 | 26) {
        spray(game, actor, aims, 1, 40);
    }
    if time == 0 {
        let wait = if vanish(game, actor, from) {
            130 - 25 * anger as u8
        } else {
            1
        };
        game.set_sprite_main_delay(actor.slot, wait);
    }
}
