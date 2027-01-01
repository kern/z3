//! What the rulers of the dungeons and their captains do: like some of the
//! [`natives`](z3_kit::natives), or with the moves of [`rulers`](z3_kit::rulers).

use z3_engine::game::Game;
use z3_kit::cast::{Actor, Look};
use z3_kit::habits::{STAGE, fights, live};
use z3_kit::rulers::{
    chase, comes_round, crash, is_time, loom, place_of, shoot, spit, spray, vanish, watch,
};
use z3_kit::stage::{Host, turns};
use z3_kit::things::What;

use super::Scenes;

/// The warden's stage while its eye is shut.
pub const ASLEEP: u8 = 0;
/// The captain's stage while its bones lie in a heap.
pub const HEAP: u8 = 6;

pub fn run(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, actor: &Actor) -> Option<Look> {
    match actor.kind.pictures {
        "cyclops" => return cyclops(host, game, actor),
        "bonelord" => return Some(bonelord(host, game, actor)),
        "moth" => moth(host, game, actor),
        "eye" => return Some(eye(host, game, actor)),
        "beast" => beast(host, game, actor),
        _ => king(host, game, actor),
    }
    None
}

/// Opens its eye when the hero comes near, stares, and goes after them.
fn cyclops(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, actor: &Actor) -> Option<Look> {
    const WALKS: u8 = 2;
    const SHUT: u8 = 6;
    let slot = actor.slot;
    live(host, game, slot, |mind| mind.cyclops(slot, false));
    let sprite = game.sprite(slot);
    if sprite.field(STAGE) != WALKS {
        return Some(Look::pose(SHUT + sprite.graphics()));
    }
    if matches!(sprite.main_delay(), 80 | 50) {
        shoot(game, actor, What::Spell, 36);
    }
    None
}

/// Drops from the ceiling onto the hero, and leaps at them. A hit breaks it
/// into a heap, which every weapon hurts more. Out of that it leaps at once.
fn bonelord(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, actor: &Actor) -> Look {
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
        crash(game, actor, What::Star, 30);
    }
    let pose = usize::from(game.sprite(slot).graphics());
    Look::pose(POSES[pose % POSES.len()])
}

fn moth(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, actor: &Actor) {
    let slot = actor.slot;
    let count = if actor.left(game) < 50 { 8 } else { 5 };
    live(host, game, slot, |mind| {
        mind.moth(slot, &mut |mind, _| {
            spray(mind.game, actor, What::Fire, count, 26)
        });
    });
}

fn eye(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, actor: &Actor) -> Look {
    let slot = actor.slot;
    let (count, wait) = if actor.left(game) < 50 {
        (6, 90)
    } else {
        (3, 120)
    };
    live(host, game, slot, |mind| {
        mind.ice_eye(slot, &mut |_, _| {}, &mut |_, _| {});
    });
    if comes_round(game, actor, wait) {
        spray(game, actor, What::Star, count, 30);
    }
    watch(game, actor)
}

/// Twice as fast once its mask is broken.
fn beast(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, actor: &Actor) {
    fights(host, game, actor.slot);
    let bare = !actor.cast.is_masked(game.memory(), actor.slot);
    let (x, y) = place_of(game, actor);
    let step = (turns(game.memory()) / 14 % 2) as u8;
    let (times, pose, wait) = if bare { (2, 2, 90) } else { (1, step, 140) };
    loom(host, game, actor, 8 * times);
    game.set_sprite_graphics(actor.slot, pose);
    if is_time(game, actor, wait) {
        spit(game, (x, y + 20), What::Fire, 30);
    }
}

/// Gets angrier twice.
fn king(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, actor: &Actor) {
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
        let what = [What::Fire, What::Star][(turn / 100 % 2) as usize];
        spray(game, actor, what, 6 + 2 * anger, 26 + 3 * anger);
    }
    if anger > 0 && matches!(time, 36 | 26) {
        spray(game, actor, What::Spell, 1, 40);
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
