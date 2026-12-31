//! What the rulers of the dungeons and their captains do, from the moves of
//! [`rulers`](z3_kit::rulers).

use z3_engine::game::Game;
use z3_kit::foes::Foe;
use z3_kit::habits::fights;
use z3_kit::rulers::{
    bounce, chase, crash, heap, is_time, leap, loom, place_of, shoot, spit, spray, swoop, vanish,
    walk_and_stand, watch,
};
use z3_kit::stage::{Host, turns};
use z3_kit::things::What;

use super::Scenes;

pub fn run(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, foe: &Foe) {
    match foe.kind.pictures {
        "cyclops" => cyclops(host, game, foe),
        "bonelord" => bonelord(host, game, foe),
        "moth" => moth(host, game, foe),
        "eye" => eye(host, game, foe),
        "beast" => beast(host, game, foe),
        _ => king(host, game, foe),
    }
}

/// Stands still now and then, opens its eye and stares.
fn cyclops(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, foe: &Foe) {
    const CLOSED: u8 = 6;
    let Some(left) = walk_and_stand(host, game, foe, [110, 90]) else {
        return;
    };
    let pose = match left {
        70.. | 0..8 => CLOSED,
        60.. | 8..16 => CLOSED + 1,
        _ => CLOSED + 2,
    };
    game.set_sprite_graphics(foe.slot, pose);
    if matches!(left, 50 | 30) {
        shoot(game, foe, What::Spell, 36);
    }
}

fn bonelord(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, foe: &Foe) {
    if !heap(host, game, foe, (3, 2)) && leap(host, game, foe, (30, 40, 130)) {
        crash(game, foe, What::Star, 30);
    }
}

fn moth(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, foe: &Foe) {
    fights(host, game, foe.slot);
    let (hurry, count, wait) = if foe.left(game) < 50 {
        (1.4, 8, 100)
    } else {
        (1.0, 5, 130)
    };
    swoop(host, game, foe, (26, hurry));
    let pose = [0, 1, 2, 1][(turns(game.memory()) / 6 % 4) as usize];
    game.set_sprite_graphics(foe.slot, pose);
    if is_time(game, foe, wait) {
        spray(game, foe, What::Fire, count, 26);
    }
}

fn eye(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, foe: &Foe) {
    fights(host, game, foe.slot);
    let (more, count) = if foe.left(game) < 50 { (12, 6) } else { (0, 3) };
    bounce(host, game, foe, i64::from(foe.kind.speed) + more);
    watch(game, foe);
    if is_time(game, foe, 110) {
        spray(game, foe, What::Star, count, 30);
    }
}

/// Twice as fast once its mask is broken.
fn beast(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, foe: &Foe) {
    fights(host, game, foe.slot);
    let bare = !foe.foes.is_masked(game.memory(), foe.slot);
    let (x, y) = place_of(game, foe);
    let step = (turns(game.memory()) / 14 % 2) as u8;
    let (times, pose, wait) = if bare { (2, 2, 90) } else { (1, step, 140) };
    loom(host, game, foe, i64::from(foe.kind.speed) * times);
    game.set_sprite_graphics(foe.slot, pose);
    if is_time(game, foe, wait) {
        spit(game, (x, y + 20), What::Fire, 30);
    }
}

/// Gets angrier twice.
fn king(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, foe: &Foe) {
    fights(host, game, foe.slot);
    let anger = match foe.left(game) {
        60.. => 0,
        30..60 => 1,
        _ => 2,
    };
    let time = game.sprite(foe.slot).main_delay();
    let turn = turns(game.memory());
    let pose = if time > 40 { 0 } else { 1 + turn / 8 % 2 };
    game.set_sprite_graphics(foe.slot, pose as u8);
    let from = place_of(game, foe);
    chase(host, game, foe, 6 + 4 * anger);
    if time == 60 {
        let what = [What::Fire, What::Star][(turn / 100 % 2) as usize];
        spray(game, foe, what, 6 + 2 * anger, 26 + 3 * anger);
    }
    if anger > 0 && matches!(time, 36 | 26) {
        spray(game, foe, What::Spell, 1, 40);
    }
    if time == 0 {
        let wait = if vanish(game, foe, from) {
            130 - 25 * anger as u8
        } else {
            1
        };
        game.set_sprite_main_delay(foe.slot, wait);
    }
}
