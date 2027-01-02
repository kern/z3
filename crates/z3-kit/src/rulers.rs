//! Those who rule a dungeon. A quest names one of these [`Ruler`]s and says what
//! it throws, or puts some of the moves here together for one of its own, with
//! other numbers as they get weaker. Every move that goes somewhere also keeps
//! to the room.

use z3_engine::game::Game;
use z3_engine::overworld::land::{TILE_SIZE, WidePlace};
use z3_engine::scenes::QuestScenes;

use crate::cast::{Actor, Look, WHOLE};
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
    /// So that no two do it together.
    const APART: i64 = 7;
    (turns(game.memory()) + actor.slot as i64 * APART) % wait == wait - 1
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
    const ASIDE: i64 = 10;
    for side in [-ASIDE, 0, ASIDE] {
        things::add(game.bytes_mut(), what, from, (first.0 + side, first.1));
    }
    play(game.bytes_mut(), sounds::ROAR);
}

/// Throws four of something straight up, down and aside, with a crash.
pub fn crash(game: &mut Game<'_>, actor: &Actor, what: What, speed: i64) {
    const WAYS: i64 = 4;
    let place = place_of(game, actor);
    for number in 0..WAYS {
        things::add(game.bytes_mut(), what, place, around(number, WAYS, speed));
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
    /// So far from the walls.
    const EDGE: i64 = 14;
    let hero = stage::middle(game.memory());
    let speed = toward(place_of(game, actor), hero, speed);
    set_speed(game, actor.slot, speed);
    go(host, game, actor.slot);
    actor.stay_in_room(game, EDGE);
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
    /// It comes down for so many turns, one time of three.
    const WHILE: i64 = 200;
    const TIMES: i64 = 3;
    /// How far below and above the middle of the room it is.
    const BELOW: i64 = 34;
    const ABOVE: i64 = -26;
    /// So far from the walls.
    const EDGE: i64 = 22;
    let comes = turns(state) / WHILE % TIMES == TIMES - 1;
    let high = if comes { BELOW } else { ABOVE };
    let goal = (hero.0 - TILE_SIZE / 2, center.1 + high);
    let part = |from: i64, to: i64| (to - from).clamp(-1, 1) * speed;
    set_speed(game, actor.slot, (part(own.0, goal.0), part(own.1, goal.1)));
    go(host, game, actor.slot);
    actor.stay_in_room(game, EDGE);
}

/// Looks at the hero: three pictures from the front, which take turns, and one
/// from the side.
#[must_use]
pub fn watch(game: &Game<'_>, actor: &Actor) -> Look {
    let state = game.memory();
    let (own, hero) = (place_of(game, actor), stage::middle(state));
    let (across, down) = (hero.0 - own.0, hero.1 - own.1);
    let side = across.abs() > down.abs();
    /// So many pictures from the front, before the one from the side. Each stays
    /// for so many turns.
    const FRONT: i64 = 3;
    const STAYS: i64 = 16;
    let pose = if side {
        FRONT
    } else {
        turns(state) / STAYS % FRONT
    };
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
    /// There are so many places, in an oval that is so wide and high.
    const PLACES: i64 = 12;
    const WIDE: i64 = 72;
    const HIGH: i64 = 42;
    const WHOLE: i64 = 1000;
    const TOO_CLOSE: i64 = 40;
    let number = chance(state, actor.slot) % PLACES as u64;
    let spot = around(number as i64, PLACES, WHOLE);
    let spot = (
        center.0 + spot.0 * WIDE / WHOLE,
        center.1 + spot.1 * HIGH / WHOLE,
    );
    if (spot.0 - hero.0).abs().max((spot.1 - hero.1).abs()) < TOO_CLOSE {
        return false;
    }
    let state = game.bytes_mut();
    things::add(state, What::Puff, from, (0, 0));
    state.place_character(actor.slot, spot);
    things::add(state, What::Puff, middle(spot), (0, 0));
    play(state, sounds::DISC);
    true
}

/// With less health than this they try harder.
const HALF: i64 = WHOLE / 2;

/// Opens its eye when the hero comes near, stares, and goes after them.
fn stares<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    actor: &Actor,
    throws: What,
) -> Option<Look> {
    const WALKS: u8 = 2;
    const SHUT: u8 = 6;
    /// It throws twice, with so many turns left to walk.
    const ONCE: u8 = 80;
    const TWICE: u8 = 50;
    const SPEED: i64 = 36;
    let slot = actor.slot;
    live(host, game, slot, |mind| mind.cyclops(slot, false));
    let sprite = game.sprite(slot);
    if sprite.field(STAGE) != WALKS {
        return Some(Look::pose(SHUT + sprite.graphics()));
    }
    if matches!(sprite.main_delay(), ONCE | TWICE) {
        shoot(game, actor, throws, SPEED);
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
    /// It gets ready for a leap as long as it likes.
    const LONG: u8 = u8::MAX;
    const SPEED: i64 = 30;
    const POSES: [u8; 5] = [0, 1, 0, 2, 1];
    let slot = actor.slot;
    let before = game.sprite(slot);
    let (stage, left, was_up) = (before.field(STAGE), before.main_delay(), before.z() != 0);
    if stage == WAITS && left == 0 {
        // It drops once the hero is right below.
        let state = game.bytes_mut();
        let (x, y) = state.hero_place();
        state.place_character(slot, (x, y + TILE_SIZE / 2));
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
        game.set_sprite_main_delay(slot, LONG);
        game.set_sprite_aux1_delay(slot, 2);
    } else if was_up && game.sprite(slot).z() == 0 {
        crash(game, actor, throws, SPEED);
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
    const SPEED: i64 = 26;
    let slot = actor.slot;
    let count = if actor.left(game) < HALF { weak } else { whole };
    live(host, game, slot, |mind| {
        mind.moth(slot, &mut |mind, _| {
            spray(mind.game, actor, throws, count, SPEED)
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
    const SPEED: i64 = 30;
    let slot = actor.slot;
    let (count, wait) = if actor.left(game) < HALF { weak } else { whole };
    live(host, game, slot, |mind| {
        mind.ice_eye(slot, &mut |_, _| {}, &mut |_, _| {});
    });
    if comes_round(game, actor, wait) {
        spray(game, actor, throws, count, SPEED);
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
    /// Turns from one time to the next, with and without its mask.
    const WAIT: u8 = 140;
    const WAIT_BARE: u8 = 90;
    const WALK: i64 = 8;
    const STEP: i64 = 14;
    const MOUTH: i64 = 20;
    const SPEED: i64 = 30;
    fights(host, game, actor.slot);
    let bare = !actor.cast.is_masked(game.memory(), actor.slot);
    let (x, y) = place_of(game, actor);
    let step = (turns(game.memory()) / STEP % 2) as u8;
    let (times, pose, wait) = if bare {
        (2, 2, WAIT_BARE)
    } else {
        (1, step, WAIT)
    };
    loom(host, game, actor, WALK * times);
    game.set_sprite_graphics(actor.slot, pose);
    if is_time(game, actor, wait) {
        spit(game, (x, y + MOUTH), throws, SPEED);
    }
}

/// Chases the hero, sprays, vanishes and appears elsewhere. Gets angrier twice.
fn haunts<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    actor: &Actor,
    (sprays, aims): ([What; 2], What),
) {
    /// It is angry with less health than this, and then furious.
    const ANGRY: i64 = WHOLE * 3 / 5;
    const FURIOUS: i64 = WHOLE * 3 / 10;
    /// Turns before it vanishes: when it sprays, when it aims, and until when it
    /// moves its arms, for so many turns each.
    const SPRAYS: u8 = 60;
    const AIMS: [u8; 2] = [36, 26];
    const WAVES: u8 = 40;
    const WAVE: i64 = 8;
    /// Each spray is the same as all others for so long.
    const SAME: i64 = 100;
    const AIMED: i64 = 40;
    /// What it does as it is, and how much more or less for each anger.
    const WALK: (i64, i64) = (6, 4);
    const COUNT: (i64, i64) = (6, 2);
    const SPEED: (i64, i64) = (26, 3);
    const WAIT: (u8, u8) = (130, 25);
    fights(host, game, actor.slot);
    let anger = match actor.left(game) {
        ANGRY.. => 0,
        FURIOUS..ANGRY => 1,
        _ => 2,
    };
    let time = game.sprite(actor.slot).main_delay();
    let turn = turns(game.memory());
    let pose = if time > WAVES { 0 } else { 1 + turn / WAVE % 2 };
    game.set_sprite_graphics(actor.slot, pose as u8);
    let from = place_of(game, actor);
    chase(host, game, actor, WALK.0 + WALK.1 * anger);
    if time == SPRAYS {
        let what = sprays[(turn / SAME % 2) as usize];
        let (count, speed) = (COUNT.0 + COUNT.1 * anger, SPEED.0 + SPEED.1 * anger);
        spray(game, actor, what, count, speed);
    }
    if anger > 0 && AIMS.contains(&time) {
        spray(game, actor, aims, 1, AIMED);
    }
    if time == 0 {
        let wait = if vanish(game, actor, from) {
            WAIT.0 - WAIT.1 * anger as u8
        } else {
            1
        };
        game.set_sprite_main_delay(actor.slot, wait);
    }
}
