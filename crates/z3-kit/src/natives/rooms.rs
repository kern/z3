//! Rooms and hills that work against the hero: things that fall, fly, open up
//! or appear.
//!
//! Each of them is one of the game's unseen controllers, `k`, that stands
//! somewhere and counts in its own fields. A quest says who appears. One that
//! is done sets its controller's kind to 0.

use z3_engine::fields::{self as at, Field};
use z3_engine::game::Game;
use z3_engine::position::SplitCoordinate;
use z3_engine::scenes::QuestScenes;
use z3_engine::sprite::{Sprite, SpriteHooks, SpriteSpawnInfo};

use crate::stage::Host;

/// Where the one is who lets something appear.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SpawnInfo {
    pub overlord_x: u16,
    pub overlord_y: u16,
}

/// What the traps ask the game for.
pub trait RoomHooks {
    fn random_number(&mut self, game: &mut Game<'_>) -> u8;

    fn spawn_sprite(
        &mut self,
        game: &mut Game<'_>,
        source: usize,
        sprite_type: u8,
        highest_slot: usize,
    ) -> Option<(usize, SpawnInfo)>;

    fn tile_attribute(&mut self, game: &mut Game<'_>, floor: u8, x: &mut u16, y: u16) -> u8;
    fn garnish_alloc(&mut self, game: &mut Game<'_>) -> Option<usize>;
    fn calculate_sfx_pan(&mut self, game: &mut Game<'_>, x: u8) -> u8;
    fn queue_sfx2_with_pan(&mut self, game: &mut Game<'_>, sprite: usize, sfx: u8);
    fn queue_sfx3_with_pan(&mut self, game: &mut Game<'_>, sprite: usize, sfx: u8);
}

impl<S: QuestScenes> RoomHooks for Host<'_, S> {
    fn random_number(&mut self, game: &mut Game<'_>) -> u8 {
        z3_engine::misc::get_random_number(game)
    }

    fn spawn_sprite(
        &mut self,
        game: &mut Game<'_>,
        source: usize,
        sprite_type: u8,
        highest_slot: usize,
    ) -> Option<(usize, SpawnInfo)> {
        let mut info = SpriteSpawnInfo::default();
        let slot = Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically_ex(
            source,
            sprite_type,
            &mut info,
            highest_slot as i32,
        );
        let place = SpawnInfo {
            overlord_x: info.r5_overlord_x,
            overlord_y: info.r7_overlord_y,
        };
        usize::try_from(slot).ok().map(|slot| (slot, place))
    }

    fn tile_attribute(&mut self, game: &mut Game<'_>, floor: u8, x: &mut u16, y: u16) -> u8 {
        Sprite::new(game.bytes_mut(), self).get_tile_attribute(floor, x, y)
    }

    fn garnish_alloc(&mut self, game: &mut Game<'_>) -> Option<usize> {
        game.garnishes().find_free_slot()
    }

    fn calculate_sfx_pan(&mut self, game: &mut Game<'_>, x: u8) -> u8 {
        z3_engine::misc::calculate_sfx_pan_arbitrary(game, x)
    }

    fn queue_sfx2_with_pan(&mut self, game: &mut Game<'_>, sprite: usize, sfx: u8) {
        self.sprite_sfx2_with_pan(game, sprite, sfx);
    }

    fn queue_sfx3_with_pan(&mut self, game: &mut Game<'_>, sprite: usize, sfx: u8) {
        self.sprite_sfx3_with_pan(game, sprite, sfx);
    }
}

#[inline]
fn read_index(game: &Game<'_>, base: Field, index: usize) -> u8 {
    game.get_u8(base + index)
}

#[inline]
fn write_index(game: &mut Game<'_>, base: Field, index: usize, value: u8) {
    game.set_u8(base + index, value);
}

#[inline]
fn add_i8(value: u16, offset: i8) -> u16 {
    value.wrapping_add(offset as i16 as u16)
}

#[must_use]
pub fn get_x(game: &Game<'_>, k: usize) -> u16 {
    game.controller(k).x()
}

#[must_use]
pub fn get_y(game: &Game<'_>, k: usize) -> u16 {
    game.controller(k).y()
}

pub fn set_x(game: &mut Game<'_>, k: usize, value: u16) {
    game.controller_mut(k).set_x(value);
}

pub fn set_y(game: &mut Game<'_>, k: usize, value: u16) {
    game.controller_mut(k).set_y(value);
}

fn sprite_set_x(game: &mut Game<'_>, k: usize, value: u16) {
    SplitCoordinate::new(at::SPRITE_X_LO, at::SPRITE_X_HI).set_pixels(game, k, value);
}

fn sprite_set_y(game: &mut Game<'_>, k: usize, value: u16) {
    SplitCoordinate::new(at::SPRITE_Y_LO, at::SPRITE_Y_HI).set_pixels(game, k, value);
}

/// Boulders come down a mountain from above, now and then.
pub fn boulders(game: &mut Game<'_>, hooks: &mut impl RoomHooks, kind: u8) {
    if game.get_u8(at::PLAYER_IS_INDOORS) != 0
        || game.get_u8(at::BOULDERS_FALLING) == 0
        || game.get_u8(at::SUBMODULE_INDEX) | game.get_u8(at::FLAG_UNK1) != 0
    {
        return;
    }
    let counter = game.get_u8(at::CONTROLLER_RESULT).wrapping_add(1);
    game.set_u8(at::CONTROLLER_RESULT, counter);
    if counter & 63 != 0 {
        return;
    }
    let vertical_delta = ((game.get_u16(at::BACK_SCROLL_Y) >> 8) as u8)
        .wrapping_sub((game.get_u16(at::SPRCOLL_Y_BASE) >> 8) as u8)
        .wrapping_sub(2);
    if (vertical_delta as i8) < 0 {
        return;
    }
    if let Some((j, _)) = hooks.spawn_sprite(game, 0, kind, 15) {
        let x = game
            .get_u16(at::BACK_SCROLL_X)
            .wrapping_add(u16::from(hooks.random_number(game) & 127))
            .wrapping_add(64);
        sprite_set_x(game, j, x);
        sprite_set_y(game, j, game.get_u16(at::BACK_SCROLL_Y).wrapping_sub(0x30));
        write_index(game, at::SPRITE_FLOOR, j, 0);
        write_index(game, at::SPRITE_D, j, 0);
        write_index(game, at::SPRITE_Z, j, 0);
    }
}

const AMBUSH_X: [i8; 4] = [0, 0, -48, 48];
const AMBUSH_Y: [i8; 4] = [-40, 56, 8, 8];
const AMBUSH_DELAY: [u8; 4] = [0x30, 0x50, 0x70, 0x90];

/// Four come out of nowhere around a hero who steps here.
pub fn ambush(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    if get_x(game, k)
        .wrapping_sub(game.get_u16(at::LINK_X_COORD))
        .wrapping_add(24)
        >= 48
        || get_y(game, k)
            .wrapping_sub(game.get_u16(at::LINK_Y_COORD))
            .wrapping_add(24)
            >= 48
    {
        return;
    }
    game.set_controller_kind(k, 0);
    game.set_u8(at::TMP_COUNTER, 3);
    loop {
        let i = usize::from(game.get_u8(at::TMP_COUNTER));
        let Some((j, _)) = hooks.spawn_sprite(game, k, kind, 12) else {
            return;
        };
        sprite_set_x(game, j, add_i8(game.get_u16(at::LINK_X_COORD), AMBUSH_X[i]));
        sprite_set_y(game, j, add_i8(game.get_u16(at::LINK_Y_COORD), AMBUSH_Y[i]));
        write_index(game, at::SPRITE_DELAY_MAIN, j, AMBUSH_DELAY[i]);
        write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
        write_index(game, at::SPRITE_E, j, 1);
        write_index(game, at::SPRITE_FLAGS2, j, 3);
        write_index(game, at::SPRITE_D, j, 2);
        let next = (i as u8).wrapping_sub(1);
        game.set_u8(at::TMP_COUNTER, next);
        if (next as i8) < 0 {
            break;
        }
    }
}

/// Sets off the traps of a room, such as [`falls_in`], once the hero is near.
pub fn tripwire(game: &mut Game<'_>, k: usize) {
    if get_x(game, k)
        .wrapping_sub(game.get_u16(at::LINK_X_COORD))
        .wrapping_add(32)
        < 64
        && get_y(game, k)
            .wrapping_sub(game.get_u16(at::LINK_Y_COORD))
            .wrapping_add(32)
            < 64
    {
        game.set_controller_kind(k, 0);
        game.set_u8(
            at::TRAP_TRIGGERED,
            game.get_u8(at::TRAP_TRIGGERED).wrapping_add(1),
        );
    }
}

const HOLE_X: [i8; 8] = [-4, -2, 0, 2, 4, 6, 8, 12];

/// Small ones stream out of a hole in the wall, once it is open.
pub fn cracks_open(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    let timer = game.controller_timer(k).wrapping_sub(1);
    game.set_controller_timer(k, timer);
    let mut x = get_x(game, k).wrapping_add(8);
    let y = get_y(game, k).wrapping_add(8);
    if hooks.tile_attribute(game, game.controller_floor(k), &mut x, y) != 0x82
        || timer >= 0x18
        || timer & 3 != 0
    {
        return;
    }
    if let Some((j, info)) = hooks.spawn_sprite(game, k, kind, 12) {
        let offset = HOLE_X[usize::from(hooks.random_number(game) & 7)];
        sprite_set_x(game, j, add_i8(info.overlord_x, offset).wrapping_add(8));
        write_index(
            game,
            at::SPRITE_Y_LO,
            j,
            (info.overlord_y as u8).wrapping_add(8),
        );
        write_index(game, at::SPRITE_Y_HI, j, (info.overlord_y >> 8) as u8);
        write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
        write_index(game, at::SPRITE_FLAGS4, j, 1);
        write_index(game, at::SPRITE_E, j, 1);
        write_index(game, at::SPRITE_IGNORE_PROJECTILE, j, 1);
        write_index(game, at::SPRITE_Y_VEL, j, 16);
        write_index(game, at::SPRITE_FLAGS2, j, 32);
        write_index(game, at::SPRITE_CEL_FLAGS, j, 13);
        let subtype = hooks.random_number(game);
        write_index(game, at::SPRITE_SUBTYPE2, j, subtype);
        write_index(game, at::SPRITE_DELAY_MAIN, j, 48);
        write_index(game, at::SPRITE_BUMP_DAMAGE, j, 3);
    }
}

const CASTERS_X: [i8; 4] = [48, -48, 0, 0];
const CASTERS_Y: [i8; 4] = [16, 16, 64, -32];
const CASTERS_DELAY: [u8; 4] = [0, 16, 32, 48];

/// Four appear around the hero one after the other, again and again.
pub fn casters(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    let timer = game.controller_timer(k);
    if timer != 128 {
        if game.get_u8(at::FRAME_COUNTER) & 1 != 0 {
            game.set_controller_timer(k, timer.wrapping_sub(1));
        }
        return;
    }
    game.set_controller_timer(k, 127);
    for i in (0..4).rev() {
        if let Some((j, _)) = hooks.spawn_sprite(game, k, kind, 12) {
            sprite_set_x(
                game,
                j,
                add_i8(game.get_u16(at::LINK_X_COORD), CASTERS_X[i]),
            );
            sprite_set_y(
                game,
                j,
                add_i8(game.get_u16(at::LINK_Y_COORD), CASTERS_Y[i]),
            );
            write_index(game, at::SPRITE_DELAY_MAIN, j, CASTERS_DELAY[i]);
            write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
            write_index(game, at::SPRITE_B, j, 1);
        }
    }
    game.set_u8(at::TMP_COUNTER, 0xff);
}

/// The next tile of a floor gets up.
pub fn flying_tile(
    game: &mut Game<'_>,
    hooks: &mut impl RoomHooks,
    k: usize,
    kind: u8,
    places: [&[u8]; 2],
) -> Option<usize> {
    let (j, _) = hooks.spawn_sprite(game, k, kind, 15)?;
    write_index(game, at::SPRITE_E, j, 1);
    let i = usize::from(game.controller_scratch_a(k));
    write_index(game, at::SPRITE_X_LO, j, places[0][i]);
    write_index(game, at::SPRITE_Y_LO, j, places[1][i].wrapping_sub(8));
    write_index(game, at::SPRITE_Y_HI, j, game.controller_y_high(k));
    write_index(game, at::SPRITE_X_HI, j, game.controller_x_high(k));
    write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
    write_index(game, at::SPRITE_HEALTH, j, 4);
    write_index(game, at::SPRITE_FLAGS5, j, 0);
    write_index(game, at::SPRITE_HEALTH, j, 0);
    game.set_u8(at::SPRITE_DEFL_BITS + j, 8);
    write_index(game, at::SPRITE_FLAGS2, j, 4);
    write_index(game, at::SPRITE_CEL_FLAGS, j, 1);
    write_index(game, at::SPRITE_BUMP_DAMAGE, j, 4);
    Some(j)
}

/// The tiles of a floor get up one by one and fly at the hero. Their places
/// are within the screen, across and down.
pub fn flying_tiles(
    game: &mut Game<'_>,
    hooks: &mut impl RoomHooks,
    k: usize,
    kind: u8,
    places: [&[u8]; 2],
) {
    let x = get_x(game, k).wrapping_sub(game.get_u16(at::BACK_SCROLL_X));
    let y = get_y(game, k).wrapping_sub(game.get_u16(at::BACK_SCROLL_Y));
    if x & 0xff00 != 0 || y & 0xff00 != 0 {
        return;
    }
    let timer = game.controller_timer(k).wrapping_sub(1);
    game.set_controller_timer(k, timer);
    if timer != 0x80 {
        return;
    }
    if flying_tile(game, hooks, k, kind, places).is_none() {
        game.set_controller_timer(k, 0x81);
        return;
    }
    let count = game.controller_scratch_a(k).wrapping_add(1);
    game.set_controller_scratch_a(k, count);
    if usize::from(count) != places[0].len() {
        game.set_controller_timer(k, 0xe0);
    } else {
        game.set_controller_kind(k, 0);
    }
}

const DIVER_POSES: [u8; 4] = [2, 3, 0, 1];

/// Someone shoots out of the wall now and then, towards `way`, unless there are
/// five of `few` already.
pub fn out_of_the_wall(
    game: &mut Game<'_>,
    hooks: &mut impl RoomHooks,
    k: usize,
    [kind, few, way]: [u8; 3],
) {
    let subtype = way;
    game.set_u8(at::TMP_COUNTER, subtype);
    let timer = game.controller_timer(k);
    if timer != 128 {
        game.set_controller_timer(k, timer.wrapping_sub(1));
        return;
    }
    let delay = (hooks.random_number(game) & 31).wrapping_add(96);
    game.set_controller_timer(k, delay);
    let count = (0..16)
        .filter(|&i| {
            read_index(game, at::SPRITE_STATE, i) != 0
                && read_index(game, at::SPRITE_TYPE, i) == few
        })
        .count();
    if count >= 5 {
        return;
    }
    if let Some((j, info)) = hooks.spawn_sprite(game, k, kind, 12) {
        sprite_set_x(game, j, info.overlord_x);
        sprite_set_y(game, j, info.overlord_y);
        write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
        write_index(game, at::SPRITE_DELAY_MAIN, j, 32);
        write_index(game, at::SPRITE_D, j, subtype);
        write_index(game, at::SPRITE_A, j, DIVER_POSES[usize::from(subtype)]);
    }
}

/// A tile of the floor falls down.
pub fn falling_tile(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize) {
    let Some(j) = hooks.garnish_alloc(game) else {
        return;
    };
    game.set_garnish_kind(j, 3);
    game.set_garnish_x_high(j, game.controller_x_high(k));
    game.set_garnish_x_low(j, game.controller_x_low(k));
    let pan = hooks.calculate_sfx_pan(game, game.garnish_x_low(j));
    game.set_u8(at::SOUND_EFFECT_1, pan | 0x1f);
    let y = get_y(game, k).wrapping_add(16);
    game.set_garnish_y_low(j, y as u8);
    game.set_garnish_y_high(j, (y >> 8) as u8);
    game.set_garnish_countdown(j, 31);
    game.set_garnish_active_marker(31);
}

const STEP_X: [i8; 4] = [16, -16, 0, 0];
const STEP_Y: [i8; 4] = [0, 0, 16, -16];

/// The floor falls away along a path of so many steps: right, left, down and up.
pub fn crumbling_floor(
    game: &mut Game<'_>,
    hooks: &mut impl RoomHooks,
    k: usize,
    path: &[u8],
    length: u8,
) {
    let timer = game.controller_timer(k);
    if timer != 0 {
        if game.controller_scratch_c(k) != 0 {
            game.set_controller_timer(k, timer.wrapping_sub(1));
            return;
        }
        let x = get_x(game, k).wrapping_sub(game.get_u16(at::BACK_SCROLL_X));
        let y = get_y(game, k).wrapping_sub(game.get_u16(at::BACK_SCROLL_Y));
        if x & 0xff00 == 0 && y & 0xff00 == 0 {
            let value = game.controller_scratch_c(k).wrapping_add(1);
            game.set_controller_scratch_c(k, value);
        }
        return;
    }

    game.set_controller_timer(k, 16);
    falling_tile(game, hooks, k);
    let step = game.controller_scratch_a(k);
    game.set_controller_scratch_a(k, step.wrapping_add(1));
    if step == length {
        game.set_controller_kind(k, 0);
    }
    let command = path[usize::from(step)];
    if command == 0xff {
        set_x(game, k, get_x(game, k).wrapping_add(0x0c1a));
        set_y(game, k, get_y(game, k).wrapping_add(0xbb66));
    } else {
        set_x(
            game,
            k,
            add_i8(get_x(game, k), STEP_X[usize::from(command)]),
        );
        set_y(
            game,
            k,
            add_i8(get_y(game, k), STEP_Y[usize::from(command)]),
        );
    }
}

/// Someone drops onto the hero, again and again.
pub fn from_above(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    let timer = game.controller_timer(k);
    if timer != 128 {
        if game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            game.set_controller_timer(k, timer.wrapping_sub(1));
        }
        return;
    }
    game.set_controller_timer(k, 127);
    let Some((j, _)) = hooks.spawn_sprite(game, k, kind, 12) else {
        return;
    };
    sprite_set_x(game, j, game.get_u16(at::LINK_X_COORD));
    sprite_set_y(game, j, game.get_u16(at::LINK_Y_COORD));
    write_index(game, at::SPRITE_Z, j, 208);
    hooks.queue_sfx2_with_pan(game, j, 0x20);
    write_index(
        game,
        at::SPRITE_FLOOR,
        j,
        game.get_u8(at::LINK_IS_ON_LOWER_LEVEL),
    );
}

const DRIP_X: [i8; 4] = [0, 0, -48, 48];
const DRIP_Y: [i8; 4] = [-40, 56, 8, 8];

/// Someone drips down in front of the hero, unless there are five already.
pub fn drips(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    let timer = game.controller_timer(k);
    if timer != 0 {
        game.set_controller_timer(k, timer.wrapping_sub(1));
        return;
    }
    game.set_controller_timer(k, 0xa0);
    let count = (0..16)
        .filter(|&i| {
            read_index(game, at::SPRITE_STATE, i) != 0
                && read_index(game, at::SPRITE_TYPE, i) == kind
        })
        .count();
    if count >= 5 {
        return;
    }
    if let Some((j, _)) = hooks.spawn_sprite(game, k, kind, 12) {
        let direction = usize::from(game.get_u8(at::LINK_DIRECTION_FACING) >> 1);
        sprite_set_x(
            game,
            j,
            add_i8(game.get_u16(at::LINK_X_COORD), DRIP_X[direction]),
        );
        sprite_set_y(
            game,
            j,
            add_i8(game.get_u16(at::LINK_Y_COORD), DRIP_Y[direction]),
        );
        write_index(game, at::SPRITE_Z, j, 192);
        write_index(
            game,
            at::SPRITE_FLOOR,
            j,
            game.get_u8(at::LINK_IS_ON_LOWER_LEVEL),
        );
        write_index(game, at::SPRITE_AI_STATE, j, 2);
        write_index(game, at::SPRITE_E, j, 2);
        write_index(game, at::SPRITE_C, j, 2);
        let heading = (hooks.random_number(game) & 31) | 16;
        write_index(game, at::SPRITE_HEAD_DIR, j, heading);
    }
}

/// The floor moves now one way, now another, until the first one here is gone.
pub fn moving_floor(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize) {
    if read_index(game, at::SPRITE_STATE, 0) == 4 {
        game.set_controller_kind(k, 0);
        game.set_u8(at::DUNG_FLOOR_MOVE_FLAGS, 1);
        return;
    }
    if game.controller_scratch_a(k) == 0 {
        let counter = game.controller_timer(k).wrapping_add(1);
        game.set_controller_timer(k, counter);
        if counter == 32 {
            game.set_controller_timer(k, 0);
            let mask = if game.controller_x_low(k) != 0 { 3 } else { 1 };
            let direction = (hooks.random_number(game) & mask) * 2;
            game.set_u8(at::DUNG_FLOOR_MOVE_FLAGS, direction);
            let delay = (hooks.random_number(game) & 127).wrapping_add(128);
            game.set_controller_timer(k, delay);
            game.set_controller_scratch_a(k, 1);
        } else {
            game.set_u8(at::DUNG_FLOOR_MOVE_FLAGS, 1);
        }
    } else {
        let timer = game.controller_timer(k).wrapping_sub(1);
        game.set_controller_timer(k, timer);
        if timer == 0 {
            game.set_controller_scratch_a(k, 0);
        }
    }
}

const FALL_TURNS: [u8; 8] = [255, 224, 192, 160, 128, 96, 64, 32];

/// Someone falls in once the [`tripwire`] of the room is torn.
pub fn falls_in(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    let x = get_x(game, k).wrapping_sub(game.get_u16(at::BACK_SCROLL_X));
    let y = get_y(game, k).wrapping_sub(game.get_u16(at::BACK_SCROLL_Y));
    if x & 0xff00 != 0 || y & 0xff00 != 0 {
        return;
    }
    let state = game.controller_scratch_a(k);
    if state == 0 {
        if game.get_u8(at::TRAP_TRIGGERED) != 0 {
            game.set_controller_scratch_a(k, 1);
        }
        return;
    }
    game.set_controller_scratch_a(k, state.wrapping_add(1));
    if state != FALL_TURNS[k] {
        return;
    }
    game.set_controller_kind(k, 0);
    let Some((j, info)) = hooks.spawn_sprite(game, k, kind, 12) else {
        return;
    };
    sprite_set_x(game, j, info.overlord_x);
    sprite_set_y(game, j, info.overlord_y);
    write_index(game, at::SPRITE_Z, j, 224);
    write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
    write_index(game, at::SPRITE_D, j, 0);
    hooks.queue_sfx2_with_pan(game, j, 0x20);
}

const BALL_X_VEL: [i8; 4] = [24, -24, 0, 0];
const BALL_Y_VEL: [i8; 4] = [0, 0, 24, -24];

/// A ball flies out of the wall.
pub fn cannon_ball(
    game: &mut Game<'_>,
    hooks: &mut impl RoomHooks,
    k: usize,
    x_offset: i16,
    kind: u8,
) {
    let Some((j, info)) = hooks.spawn_sprite(game, k, kind, 15) else {
        return;
    };
    sprite_set_x(game, j, info.overlord_x.wrapping_add(x_offset as u16));
    sprite_set_y(game, j, info.overlord_y.wrapping_sub(1));
    let direction = usize::from(game.get_u8(at::TMP_COUNTER));
    write_index(game, at::SPRITE_X_VEL, j, BALL_X_VEL[direction] as u8);
    write_index(game, at::SPRITE_Y_VEL, j, BALL_Y_VEL[direction] as u8);
    write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
    let special = game.get_u8(at::CHARACTER_TEMP);
    if special != 0 {
        write_index(game, at::SPRITE_AI_STATE, j, special);
        let y = read_index(game, at::SPRITE_Y_LO, j).wrapping_add(8);
        write_index(game, at::SPRITE_Y_LO, j, y);
        write_index(game, at::SPRITE_FLAGS2, j, 3);
        write_index(game, at::SPRITE_FLAGS4, j, 9);
    }
    write_index(game, at::SPRITE_DELAY_AUX2, j, 64);
    hooks.queue_sfx3_with_pan(game, j, 7);
}

const AROUND_IDX: [u8; 16] = [2, 2, 2, 2, 1, 1, 1, 1, 3, 3, 3, 3, 0, 0, 0, 0];
const AROUND_X: [u8; 16] = [
    64, 96, 144, 176, 240, 240, 240, 240, 176, 144, 96, 64, 0, 0, 0, 0,
];
const AROUND_Y: [u8; 16] = [
    16, 16, 16, 16, 64, 96, 160, 192, 240, 240, 240, 240, 192, 160, 96, 64,
];

/// Balls fly in from all walls.
pub fn cannons_all_around(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    let x = get_x(game, k).wrapping_sub(game.get_u16(at::BACK_SCROLL_X));
    let y = get_y(game, k).wrapping_sub(game.get_u16(at::BACK_SCROLL_Y));
    if (x | y) & 0xff00 != 0 || game.get_u8(at::FRAME_COUNTER) & 0xf != 0 {
        return;
    }
    game.set_u8(at::CHARACTER_TEMP, 0);
    let choice = usize::from(hooks.random_number(game) & 15);
    game.set_u8(at::TMP_COUNTER, AROUND_IDX[choice]);
    game.set_controller_x_low(k, AROUND_X[choice]);
    game.set_controller_x_high(k, game.get_u8(at::ROOM_ORIGIN_X_HIGH));
    game.set_controller_y_low(k, AROUND_Y[choice]);
    game.set_controller_y_high(k, game.get_u8(at::ROOM_ORIGIN_Y_HIGH).wrapping_add(1));
    cannon_ball(game, hooks, k, 0, kind);
}

/// Balls roll down, and a large one at times.
pub fn cannons_above(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    let x = get_x(game, k).wrapping_sub(game.get_u16(at::BACK_SCROLL_X));
    if x & 0xff00 != 0 {
        game.set_controller_timer(k, 255);
        return;
    }
    let timer = game.controller_timer(k);
    if game.get_u8(at::FRAME_COUNTER) & 1 == 0 && timer != 0 {
        game.set_controller_timer(k, timer - 1);
    }
    game.set_u8(at::TMP_COUNTER, 2);
    game.set_u8(at::CHARACTER_TEMP, 0);
    let counter = game.controller_scratch_a(k).wrapping_sub(1);
    game.set_controller_scratch_a(k, counter);
    if counter as i8 >= 0 {
        return;
    }
    game.set_controller_scratch_a(k, 56);
    let x_offset = if game.controller_timer(k) == 0 {
        game.set_controller_timer(k, 160);
        game.set_u8(at::CHARACTER_TEMP, 160);
        8
    } else {
        i16::from((hooks.random_number(game) & 2) * 8)
    };
    cannon_ball(game, hooks, k, x_offset, kind);
}

const SWITCH_TURNS: [u8; 8] = [0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90];

/// Someone falls down once the wrong switch is pulled. Returns who.
pub fn falls_on_switch(
    game: &mut Game<'_>,
    hooks: &mut impl RoomHooks,
    k: usize,
    kind: u8,
) -> Option<usize> {
    let counter = game.controller_scratch_a(k);
    if counter == 0 {
        if game.get_u8(at::ACTIVATE_BOMB_TRAP_OVERLORD) != 0 {
            game.set_controller_scratch_a(k, 1);
        }
        return None;
    }
    game.set_controller_scratch_a(k, counter.wrapping_add(1));
    if counter != SWITCH_TURNS[k] {
        return None;
    }
    let (j, info) = hooks.spawn_sprite(game, k, kind, 15)?;
    sprite_set_x(game, j, info.overlord_x);
    sprite_set_y(game, j, info.overlord_y);
    write_index(game, at::SPRITE_Z, j, 192);
    write_index(game, at::SPRITE_E, j, 192);
    let flags = read_index(game, at::SPRITE_FLAGS3, j) | 0x10;
    write_index(game, at::SPRITE_FLAGS3, j, flags);
    write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
    hooks.queue_sfx2_with_pan(game, j, 0x20);
    game.set_controller_kind(k, 0);
    Some(j)
}
