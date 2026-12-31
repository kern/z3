//! Overlord (room-controller) logic, faithfully ported from `c/src/overlord.c`.
//!
//! Calls into the sprite allocator, tile system, random source, garnish allocator,
//! and sound system are represented by [`OverlordHooks`].

use crate::boss_state::*;
use crate::fields::{self as at, Field};
use crate::{game::Game, position::SplitCoordinate};

const K_ARMOS_COORDINATOR_BACK_WALL_X: [u8; 6] = [49, 77, 105, 131, 159, 187];
const K_RED_STALFOS_TRAP_X: [i8; 4] = [0, 0, -48, 48];
const K_RED_STALFOS_TRAP_Y: [i8; 4] = [-40, 56, 8, 8];
const K_RED_STALFOS_TRAP_DELAY: [u8; 4] = [0x30, 0x50, 0x70, 0x90];
const K_OVERLORD_ZORO_FACTORY_X: [i8; 8] = [-4, -2, 0, 2, 4, 6, 8, 12];
const K_OVERLORD_WIZZROBE_X: [i8; 4] = [48, -48, 0, 0];
const K_OVERLORD_WIZZROBE_Y: [i8; 4] = [16, 16, 64, -32];
const K_OVERLORD_WIZZROBE_DELAY: [u8; 4] = [0, 16, 32, 48];
const K_SPAWN_FLYING_TILE_X: [u8; 22] = [
    0x70, 0x80, 0x60, 0x90, 0x90, 0x60, 0x70, 0x80, 0x80, 0x70, 0x50, 0xa0, 0xa0, 0x50, 0x50, 0xa0,
    0xa0, 0x50, 0x70, 0x80, 0x80, 0x70,
];
const K_SPAWN_FLYING_TILE_Y: [u8; 22] = [
    0x80, 0x80, 0x70, 0x90, 0x70, 0x90, 0x60, 0xa0, 0x60, 0xa0, 0x60, 0xb0, 0x60, 0xb0, 0x80, 0x90,
    0x80, 0x90, 0x70, 0x90, 0x70, 0x90,
];
const K_OVERLORD_PIROGUSU_A: [u8; 4] = [2, 3, 0, 1];
const K_CRUMBLE_TILE_PATH_DATA: [u8; 109] = [
    2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0, 0, 3, 1, 3, 0, 3, 1,
    3, 0, 3, 1, 3, 0, 3, 1, 3, 0, 3, 1, 3, 0, 3, 1, 3, 0, 3, 1, 3, 0, 3, 1, 3, 0, 3, 1, 3, 0, 3, 1,
    3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 0xff,
];
const K_CRUMBLE_TILE_PATH_OFFS: [u8; 7] = [0, 25, 66, 77, 87, 98, 108];
const K_CRUMBLE_TILE_PATH_X: [i8; 4] = [16, -16, 0, 0];
const K_CRUMBLE_TILE_PATH_Y: [i8; 4] = [0, 0, 16, -16];
const K_OVERLORD_ZOL_X: [i8; 4] = [0, 0, -48, 48];
const K_OVERLORD_ZOL_Y: [i8; 4] = [-40, 56, 8, 8];
const K_STALFOS_TRAP_TRIGGER: [u8; 8] = [255, 224, 192, 160, 128, 96, 64, 32];
const K_SNAKE_TRAP_OVERLORD_TAB1: [u8; 8] = [0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90];
const K_ALL_DIRECTION_METAL_BALL_FACTORY_IDX: [u8; 16] =
    [2, 2, 2, 2, 1, 1, 1, 1, 3, 3, 3, 3, 0, 0, 0, 0];
const K_ALL_DIRECTION_METAL_BALL_FACTORY_X: [u8; 16] = [
    64, 96, 144, 176, 240, 240, 240, 240, 176, 144, 96, 64, 0, 0, 0, 0,
];
const K_ALL_DIRECTION_METAL_BALL_FACTORY_Y: [u8; 16] = [
    16, 16, 16, 16, 64, 96, 160, 192, 240, 240, 240, 240, 192, 160, 96, 64,
];
const K_OVERLORD_SPAWN_BALL_X_VEL: [i8; 4] = [24, -24, 0, 0];
const K_OVERLORD_SPAWN_BALL_Y_VEL: [i8; 4] = [0, 0, 24, -24];
const K_OVERLORD_IN_RANGE_OFFS: [i16; 2] = [0x130, -0x40];
const K_ARMOS_COORDINATOR_TAB0: [u16; 6] = [0, 425, 340, 255, 170, 85];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SpawnInfo {
    pub overlord_x: u16,
    pub overlord_y: u16,
}

pub trait OverlordHooks {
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
    fn transmute_to_bomb(&mut self, game: &mut Game<'_>, sprite: usize);
    fn sinus_lookup(&self, angle: u8) -> u16;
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

#[must_use]
pub fn armos_mult(a: u16, b: u8) -> u8 {
    if a >= 256 {
        b
    } else {
        let product = u32::from(a) * u32::from(b);
        ((product >> 8) + ((product >> 7) & 1)) as u8
    }
}

#[must_use]
pub fn armos_sin(hooks: &impl OverlordHooks, angle: u16, radius: u8) -> i8 {
    let value = armos_mult(hooks.sinus_lookup(angle as u8), radius);
    if angle & 0x100 != 0 {
        value.wrapping_neg() as i8
    } else {
        value as i8
    }
}

fn sprite_set_x(game: &mut Game<'_>, k: usize, value: u16) {
    SplitCoordinate::new(at::SPRITE_X_LO, at::SPRITE_X_HI).set_pixels(game, k, value);
}

fn sprite_set_y(game: &mut Game<'_>, k: usize, value: u16) {
    SplitCoordinate::new(at::SPRITE_Y_LO, at::SPRITE_Y_HI).set_pixels(game, k, value);
}

pub fn main(game: &mut Game<'_>, hooks: &mut impl OverlordHooks) {
    execute_all(game, hooks);
    spawn_boulder(game, hooks);
}

pub fn execute_all(game: &mut Game<'_>, hooks: &mut impl OverlordHooks) {
    if game.get_u8(at::SUBMODULE_INDEX) | game.get_u8(at::FLAG_UNK1) != 0 {
        return;
    }
    for k in (0..8).rev() {
        if game.controller_kind(k) != 0 {
            execute_single(game, hooks, k);
        }
    }
}

pub fn execute_single(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    let kind = game.controller_kind(k);
    check_if_active(game, k);
    match kind {
        1 => position_target(game, k),
        2 => full_room_cannons(game, hooks, k),
        3 => vertical_cannon(game, hooks, k),
        4 => stalfos_factory(k),
        5 => falling_stalfos(game, hooks, k),
        6 | 26 => bad_switch_snake(game, hooks, k),
        7 => moving_floor(game, hooks, k),
        8 => blob_spawner(game, hooks, k),
        9 => wallmaster_spawner(game, hooks, k),
        10..=15 => falling_square(game, hooks, k),
        16..=19 => pirogusu_spawner_left(game, hooks, k),
        20 => tile_room(game, hooks, k),
        21 => wizzrobe_spawner(game, hooks, k),
        22 => zoro_spawner(game, hooks, k),
        23 => pot_trap(game, k),
        24 => invisible_stalfos(game, hooks, k),
        25 => armos_coordinator_bounce(game, hooks, k),
        _ => unreachable!("invalid overlord type {kind}"),
    }
}

fn stalfos_factory(k: usize) -> ! {
    panic!("unused Overlord_StalfosFactory invoked for slot {k}")
}

pub fn spawn_boulder(game: &mut Game<'_>, hooks: &mut impl OverlordHooks) {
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
    if let Some((j, _)) = hooks.spawn_sprite(game, 0, 0xc2, 15) {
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

pub fn armos_coordinator_bounce(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    let timer = game.controller_timer(k);
    if timer != 0 {
        game.set_controller_timer(k, timer - 1);
    }
    match game.controller_scratch_a(k) {
        0 => {
            if read_index(game, at::SPRITE_A, 0) != 0 {
                game.set_controller_x_low(k, 120);
                game.set_controller_floor(k, 255);
                game.set_boss_orbit_radius(64);
                game.set_boss_orbit_phase_low(192);
                game.set_boss_orbit_phase_high(1);
                armos_coordinator_rotate_knights(game, hooks, k);
            }
        }
        1 => {
            if armos_coordinator_check_knights(game) {
                let value = game.controller_scratch_a(k).wrapping_add(1);
                game.set_controller_scratch_a(k, value);
                game.set_controller_timer(k, 0xff);
            }
        }
        2 | 4 => armos_coordinator_rotate_knights(game, hooks, k),
        3 => {
            let radius = game.boss_orbit_radius().wrapping_sub(1);
            game.set_boss_orbit_radius(radius);
            if radius == 32 {
                let state = game.controller_scratch_a(k).wrapping_add(1);
                game.set_controller_scratch_a(k, state);
                game.set_controller_timer(k, 64);
            }
            armos_coordinator_rotate(game, hooks, k);
        }
        5 => {
            let radius = game.boss_orbit_radius().wrapping_add(1);
            game.set_boss_orbit_radius(radius);
            if radius == 64 {
                let state = game.controller_scratch_a(k).wrapping_add(1);
                game.set_controller_scratch_a(k, state);
                game.set_controller_timer(k, 64);
            }
            armos_coordinator_rotate(game, hooks, k);
        }
        6 => {
            if game.controller_timer(k) != 0 {
                return;
            }
            armos_coordinator_disable_coercion(game);
            for j in (0..6).rev() {
                game.set_boss_orbit_x_low(j, K_ARMOS_COORDINATOR_BACK_WALL_X[j]);
                game.set_boss_orbit_y_low(j, 48);
            }
            let state = game.controller_scratch_a(k).wrapping_add(1);
            game.set_controller_scratch_a(k, state);
            game.set_controller_timer(k, 255);
        }
        7 => {
            if game.controller_timer(k) != 0 {
                return;
            }
            for j in (0..6).rev() {
                let value = game.boss_orbit_y_low(j).wrapping_add(1);
                game.set_boss_orbit_y_low(j, value);
                if value == 192 {
                    game.set_controller_scratch_a(k, 1);
                    let direction = game.controller_floor(k).wrapping_neg();
                    game.set_controller_floor(k, direction);
                    armos_coordinator_disable_coercion(game);
                    armos_coordinator_rotate(game, hooks, k);
                    return;
                }
            }
        }
        _ => {}
    }
}

pub fn invisible_stalfos(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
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
        let Some((j, _)) = hooks.spawn_sprite(game, k, 0xa7, 12) else {
            return;
        };
        sprite_set_x(
            game,
            j,
            add_i8(game.get_u16(at::LINK_X_COORD), K_RED_STALFOS_TRAP_X[i]),
        );
        sprite_set_y(
            game,
            j,
            add_i8(game.get_u16(at::LINK_Y_COORD), K_RED_STALFOS_TRAP_Y[i]),
        );
        write_index(game, at::SPRITE_DELAY_MAIN, j, K_RED_STALFOS_TRAP_DELAY[i]);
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

pub fn pot_trap(game: &mut Game<'_>, k: usize) {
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

pub fn zoro_spawner(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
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
    if let Some((j, info)) = hooks.spawn_sprite(game, k, 0x9c, 12) {
        let offset = K_OVERLORD_ZORO_FACTORY_X[usize::from(hooks.random_number(game) & 7)];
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

pub fn wizzrobe_spawner(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    let timer = game.controller_timer(k);
    if timer != 128 {
        if game.get_u8(at::FRAME_COUNTER) & 1 != 0 {
            game.set_controller_timer(k, timer.wrapping_sub(1));
        }
        return;
    }
    game.set_controller_timer(k, 127);
    for i in (0..4).rev() {
        if let Some((j, _)) = hooks.spawn_sprite(game, k, 0x9b, 12) {
            sprite_set_x(
                game,
                j,
                add_i8(game.get_u16(at::LINK_X_COORD), K_OVERLORD_WIZZROBE_X[i]),
            );
            sprite_set_y(
                game,
                j,
                add_i8(game.get_u16(at::LINK_Y_COORD), K_OVERLORD_WIZZROBE_Y[i]),
            );
            write_index(game, at::SPRITE_DELAY_MAIN, j, K_OVERLORD_WIZZROBE_DELAY[i]);
            write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
            write_index(game, at::SPRITE_B, j, 1);
        }
    }
    game.set_u8(at::TMP_COUNTER, 0xff);
}

pub fn tile_room(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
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
    if tile_room_spawn_tile(game, hooks, k).is_none() {
        game.set_controller_timer(k, 0x81);
        return;
    }
    let count = game.controller_scratch_a(k).wrapping_add(1);
    game.set_controller_scratch_a(k, count);
    if count != 22 {
        game.set_controller_timer(k, 0xe0);
    } else {
        game.set_controller_kind(k, 0);
    }
}

pub fn tile_room_spawn_tile(
    game: &mut Game<'_>,
    hooks: &mut impl OverlordHooks,
    k: usize,
) -> Option<usize> {
    let (j, _) = hooks.spawn_sprite(game, k, 0x94, 15)?;
    write_index(game, at::SPRITE_E, j, 1);
    let i = usize::from(game.controller_scratch_a(k));
    write_index(game, at::SPRITE_X_LO, j, K_SPAWN_FLYING_TILE_X[i]);
    write_index(
        game,
        at::SPRITE_Y_LO,
        j,
        K_SPAWN_FLYING_TILE_Y[i].wrapping_sub(8),
    );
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

pub fn pirogusu_spawner_left(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    let subtype = game.controller_kind(k).wrapping_sub(16);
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
                && read_index(game, at::SPRITE_TYPE, i) == 0x10
        })
        .count();
    if count >= 5 {
        return;
    }
    if let Some((j, info)) = hooks.spawn_sprite(game, k, 0x94, 12) {
        sprite_set_x(game, j, info.overlord_x);
        sprite_set_y(game, j, info.overlord_y);
        write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
        write_index(game, at::SPRITE_DELAY_MAIN, j, 32);
        write_index(game, at::SPRITE_D, j, subtype);
        write_index(
            game,
            at::SPRITE_A,
            j,
            K_OVERLORD_PIROGUSU_A[usize::from(subtype)],
        );
    }
}

pub fn falling_square(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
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
    spawn_falling_tile(game, hooks, k);
    let path = usize::from(game.controller_kind(k).wrapping_sub(10));
    let step = game.controller_scratch_a(k);
    game.set_controller_scratch_a(k, step.wrapping_add(1));
    let length = K_CRUMBLE_TILE_PATH_OFFS[path + 1] - K_CRUMBLE_TILE_PATH_OFFS[path];
    if step == length {
        game.set_controller_kind(k, 0);
    }
    let command =
        K_CRUMBLE_TILE_PATH_DATA[usize::from(K_CRUMBLE_TILE_PATH_OFFS[path].wrapping_add(step))];
    if command == 0xff {
        set_x(game, k, get_x(game, k).wrapping_add(0x0c1a));
        set_y(game, k, get_y(game, k).wrapping_add(0xbb66));
    } else {
        set_x(
            game,
            k,
            add_i8(get_x(game, k), K_CRUMBLE_TILE_PATH_X[usize::from(command)]),
        );
        set_y(
            game,
            k,
            add_i8(get_y(game, k), K_CRUMBLE_TILE_PATH_Y[usize::from(command)]),
        );
    }
}

pub fn spawn_falling_tile(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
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

pub fn wallmaster_spawner(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    let timer = game.controller_timer(k);
    if timer != 128 {
        if game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            game.set_controller_timer(k, timer.wrapping_sub(1));
        }
        return;
    }
    game.set_controller_timer(k, 127);
    let Some((j, _)) = hooks.spawn_sprite(game, k, 0x90, 12) else {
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

pub fn blob_spawner(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    let timer = game.controller_timer(k);
    if timer != 0 {
        game.set_controller_timer(k, timer.wrapping_sub(1));
        return;
    }
    game.set_controller_timer(k, 0xa0);
    let count = (0..16)
        .filter(|&i| {
            read_index(game, at::SPRITE_STATE, i) != 0
                && read_index(game, at::SPRITE_TYPE, i) == 0x8f
        })
        .count();
    if count >= 5 {
        return;
    }
    if let Some((j, _)) = hooks.spawn_sprite(game, k, 0x8f, 12) {
        let direction = usize::from(game.get_u8(at::LINK_DIRECTION_FACING) >> 1);
        sprite_set_x(
            game,
            j,
            add_i8(game.get_u16(at::LINK_X_COORD), K_OVERLORD_ZOL_X[direction]),
        );
        sprite_set_y(
            game,
            j,
            add_i8(game.get_u16(at::LINK_Y_COORD), K_OVERLORD_ZOL_Y[direction]),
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

pub fn moving_floor(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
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

pub fn play_falling_sfx(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    hooks.queue_sfx2_with_pan(game, k, 0x20);
}

pub fn falling_stalfos(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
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
    if state != K_STALFOS_TRAP_TRIGGER[k] {
        return;
    }
    game.set_controller_kind(k, 0);
    let Some((j, info)) = hooks.spawn_sprite(game, k, 0x85, 12) else {
        return;
    };
    sprite_set_x(game, j, info.overlord_x);
    sprite_set_y(game, j, info.overlord_y);
    write_index(game, at::SPRITE_Z, j, 224);
    write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
    write_index(game, at::SPRITE_D, j, 0);
    play_falling_sfx(game, hooks, j);
}

pub fn bad_switch_snake(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    let counter = game.controller_scratch_a(k);
    if counter == 0 {
        if game.get_u8(at::ACTIVATE_BOMB_TRAP_OVERLORD) != 0 {
            game.set_controller_scratch_a(k, 1);
        }
        return;
    }
    game.set_controller_scratch_a(k, counter.wrapping_add(1));
    if counter != K_SNAKE_TRAP_OVERLORD_TAB1[k] {
        return;
    }
    let Some((j, info)) = hooks.spawn_sprite(game, k, 0x6e, 15) else {
        return;
    };
    sprite_set_x(game, j, info.overlord_x);
    sprite_set_y(game, j, info.overlord_y);
    write_index(game, at::SPRITE_Z, j, 192);
    write_index(game, at::SPRITE_E, j, 192);
    let flags = read_index(game, at::SPRITE_FLAGS3, j) | 0x10;
    write_index(game, at::SPRITE_FLAGS3, j, flags);
    write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
    hooks.queue_sfx2_with_pan(game, j, 0x20);
    let kind = game.controller_kind(k);
    game.set_controller_kind(k, 0);
    if kind == 26 {
        write_index(game, at::SPRITE_TYPE, j, 74);
        hooks.transmute_to_bomb(game, j);
        write_index(game, at::SPRITE_DELAY_AUX1, j, 112);
    }
}

pub fn full_room_cannons(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    let x = get_x(game, k).wrapping_sub(game.get_u16(at::BACK_SCROLL_X));
    let y = get_y(game, k).wrapping_sub(game.get_u16(at::BACK_SCROLL_Y));
    if (x | y) & 0xff00 != 0 || game.get_u8(at::FRAME_COUNTER) & 0xf != 0 {
        return;
    }
    game.set_u8(at::CHARACTER_TEMP, 0);
    let choice = usize::from(hooks.random_number(game) & 15);
    game.set_u8(
        at::TMP_COUNTER,
        K_ALL_DIRECTION_METAL_BALL_FACTORY_IDX[choice],
    );
    game.set_controller_x_low(k, K_ALL_DIRECTION_METAL_BALL_FACTORY_X[choice]);
    game.set_controller_x_high(k, game.get_u8(at::ROOM_ORIGIN_X_HIGH));
    game.set_controller_y_low(k, K_ALL_DIRECTION_METAL_BALL_FACTORY_Y[choice]);
    game.set_controller_y_high(k, game.get_u8(at::ROOM_ORIGIN_Y_HIGH).wrapping_add(1));
    spawn_cannon_ball(game, hooks, k, 0);
}

pub fn vertical_cannon(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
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
    spawn_cannon_ball(game, hooks, k, x_offset);
}

pub fn spawn_cannon_ball(
    game: &mut Game<'_>,
    hooks: &mut impl OverlordHooks,
    k: usize,
    x_offset: i16,
) {
    let Some((j, info)) = hooks.spawn_sprite(game, k, 0x50, 15) else {
        return;
    };
    sprite_set_x(game, j, info.overlord_x.wrapping_add(x_offset as u16));
    sprite_set_y(game, j, info.overlord_y.wrapping_sub(1));
    let direction = usize::from(game.get_u8(at::TMP_COUNTER));
    write_index(
        game,
        at::SPRITE_X_VEL,
        j,
        K_OVERLORD_SPAWN_BALL_X_VEL[direction] as u8,
    );
    write_index(
        game,
        at::SPRITE_Y_VEL,
        j,
        K_OVERLORD_SPAWN_BALL_Y_VEL[direction] as u8,
    );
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

pub fn position_target(game: &mut Game<'_>, k: usize) {
    game.set_u8(at::CHARACTER_SET_STATE, k as u8);
}

pub fn check_if_active(game: &mut Game<'_>, k: usize) {
    if game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
        return;
    }
    let j = usize::from(game.get_u8(at::FRAME_COUNTER) & 1);
    let x = game
        .get_u16(at::BACK_SCROLL_X)
        .wrapping_add(K_OVERLORD_IN_RANGE_OFFS[j] as u16)
        .wrapping_sub(get_x(game, k));
    let y = game
        .get_u16(at::BACK_SCROLL_Y)
        .wrapping_add(K_OVERLORD_IN_RANGE_OFFS[j] as u16)
        .wrapping_sub(get_y(game, k));
    if usize::from(x >> 15) == j && usize::from(y >> 15) == j {
        return;
    }
    game.set_controller_kind(k, 0);
    let block = game.controller_source_position(k);
    if block != 0xffff {
        let mask = 0x80 >> (block & 7);
        // Like the original, a wrong number clears whatever is stored there.
        let loaded = at::OVERWORLD_SPRITE_WAS_LOADED.unbounded();
        let address = loaded + usize::from(block >> 3);
        game.set_u8(address, game.get_u8(address) & !(mask as u8));
    }
}

pub fn armos_coordinator_rotate_knights(game: &mut Game<'_>, hooks: &impl OverlordHooks, k: usize) {
    if game.controller_timer(k) == 0 {
        let state = game.controller_scratch_a(k).wrapping_add(1);
        game.set_controller_scratch_a(k, state);
    }
    armos_coordinator_rotate(game, hooks, k);
}

pub fn armos_coordinator_rotate(game: &mut Game<'_>, hooks: &impl OverlordHooks, k: usize) {
    let angle = game
        .boss_orbit_phase()
        .wrapping_add(game.controller_floor(k) as i8 as i16 as u16);
    game.set_boss_orbit_phase(angle);
    for (i, phase) in K_ARMOS_COORDINATOR_TAB0.iter().copied().enumerate() {
        let theta = angle.wrapping_add(phase);
        let radius = game.boss_orbit_radius();
        let x = add_i8(get_x(game, k), armos_sin(hooks, theta, radius));
        game.set_boss_orbit_x_low(i, x as u8);
        game.set_boss_orbit_x_high(i, (x >> 8) as u8);
        let y = add_i8(
            get_y(game, k),
            armos_sin(hooks, theta.wrapping_add(0x80), radius),
        );
        game.set_boss_orbit_y_low(i, y as u8);
        game.set_boss_orbit_y_high(i, (y >> 8) as u8);
    }
    game.set_u8(at::TMP_COUNTER, 6);
}

#[must_use]
pub fn armos_coordinator_check_knights(game: &Game<'_>) -> bool {
    (0..6).rev().all(|j| {
        read_index(game, at::SPRITE_STATE, j) == 0 || read_index(game, at::SPRITE_AI_STATE, j) != 0
    })
}

pub fn armos_coordinator_disable_coercion(game: &mut Game<'_>) {
    for j in (0..6).rev() {
        write_index(game, at::SPRITE_AI_STATE, j, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_controller_coordinates_touch_only_selected_low_and_high_bytes() {
        let mut bytes = crate::filled_memory(0xa5);
        let mut game = Game::new(&mut bytes);
        for slot in [0, 7] {
            for value in [0, 0xff, 0x100, 0xffff] {
                let mut expected = game.memory().to_image();
                set_x(&mut game, slot, value);
                set_y(&mut game, slot, value.wrapping_add(1));
                let [x_low, x_high] = value.to_le_bytes();
                let [y_low, y_high] = value.wrapping_add(1).to_le_bytes();
                expected[0xb08 + slot] = x_low;
                expected[0xb10 + slot] = x_high;
                expected[0xb18 + slot] = y_low;
                expected[0xb20 + slot] = y_high;
                assert_eq!(get_x(&game, slot), value);
                assert_eq!(get_y(&game, slot), value.wrapping_add(1));
                assert_eq!(game.memory().to_image(), expected);
            }
        }
    }

    #[derive(Default)]
    struct Hooks {
        random: Vec<u8>,
        random_pos: usize,
        spawn_slots: Vec<usize>,
        spawn_pos: usize,
        tile: u8,
        garnish: Option<usize>,
        garnish_pan_mutation: bool,
        garnish_pan_inputs: Vec<u8>,
        spawn_live_controllers: bool,
        sfx2: Vec<(usize, u8)>,
        sfx3: Vec<(usize, u8)>,
        bombs: Vec<usize>,
    }

    impl OverlordHooks for Hooks {
        fn random_number(&mut self, _game: &mut Game<'_>) -> u8 {
            let result = self.random.get(self.random_pos).copied().unwrap_or(0);
            self.random_pos += 1;
            result
        }

        fn spawn_sprite(
            &mut self,
            game: &mut Game<'_>,
            source: usize,
            sprite_type: u8,
            _highest_slot: usize,
        ) -> Option<(usize, SpawnInfo)> {
            let slot = self.spawn_slots.get(self.spawn_pos).copied()?;
            self.spawn_pos += 1;
            write_index(game, at::SPRITE_STATE, slot, 9);
            write_index(game, at::SPRITE_TYPE, slot, sprite_type);
            Some((
                slot,
                SpawnInfo {
                    overlord_x: get_x(game, source),
                    overlord_y: get_y(game, source),
                },
            ))
        }

        fn tile_attribute(
            &mut self,
            _game: &mut Game<'_>,
            _floor: u8,
            _x: &mut u16,
            _y: u16,
        ) -> u8 {
            self.tile
        }

        fn garnish_alloc(&mut self, game: &mut Game<'_>) -> Option<usize> {
            if self.spawn_live_controllers {
                game.set_controller_kind(2, 1);
                game.set_controller_kind(7, 1);
                // The traversal pause gate is evaluated before the loop, not
                // again for each subsequently live controller slot.
                game.set_u8(at::SUBMODULE_INDEX, 1);
            }
            self.garnish.take()
        }

        fn calculate_sfx_pan(&mut self, game: &mut Game<'_>, x: u8) -> u8 {
            if self.garnish_pan_mutation {
                self.garnish_pan_inputs.push(x);
                game.set_garnish_kind(2, 9);
                game.set_garnish_x_low(2, 0x55);
                game.set_garnish_countdown(2, 0xbb);
                game.set_garnish_active_marker(0xaa);
                set_y(game, 0, 0x3344);
            }
            x & 0xc0
        }

        fn queue_sfx2_with_pan(&mut self, _game: &mut Game<'_>, sprite: usize, sfx: u8) {
            self.sfx2.push((sprite, sfx));
        }

        fn queue_sfx3_with_pan(&mut self, _game: &mut Game<'_>, sprite: usize, sfx: u8) {
            self.sfx3.push((sprite, sfx));
        }

        fn transmute_to_bomb(&mut self, _game: &mut Game<'_>, sprite: usize) {
            self.bombs.push(sprite);
        }

        fn sinus_lookup(&self, angle: u8) -> u16 {
            match angle {
                0 => 0,
                64 => 181,
                128 => 256,
                192 => 181,
                _ => 0,
            }
        }
    }

    #[test]
    fn coordinates_and_armos_rounding_preserve_word_layout() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        set_x(&mut game, 3, 0xabcd);
        set_y(&mut game, 3, 0x1234);
        assert_eq!(get_x(&game, 3), 0xabcd);
        assert_eq!(get_y(&game, 3), 0x1234);
        assert_eq!(armos_mult(256, 19), 19);
        assert_eq!(armos_mult(128, 255), 128);
        assert_eq!(armos_mult(1, 127), 0);
        assert_eq!(armos_mult(1, 128), 1);
    }

    #[test]
    fn execute_single_dispatches_using_type_captured_before_deactivation() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        let mut hooks = Hooks::default();
        game.set_controller_kind(2, 1);
        set_x(&mut game, 2, 0x5000);
        set_y(&mut game, 2, 0x5000);
        game.set_controller_source_position(2, 0xffff);
        execute_single(&mut game, &mut hooks, 2);
        assert_eq!(game.controller_kind(2), 0);
        assert_eq!(game.get_u8(at::CHARACTER_SET_STATE), 2);
    }

    #[test]
    fn pot_trap_uses_wrapping_box_collision_and_arms_stalfos() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        set_x(&mut game, 0, 4);
        set_y(&mut game, 0, 7);
        game.set_u16(at::LINK_X_COORD, 0xfff8);
        game.set_u16(at::LINK_Y_COORD, 0xfffb);
        game.set_controller_kind(0, 23);
        pot_trap(&mut game, 0);
        assert_eq!(game.controller_kind(0), 0);
        assert_eq!(game.get_u8(at::TRAP_TRIGGERED), 1);
    }

    #[test]
    fn moving_floor_transition_consumes_random_values_in_c_order() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        let mut hooks = Hooks {
            random: vec![3, 5],
            ..Hooks::default()
        };
        game.set_controller_timer(1, 31);
        game.set_controller_x_low(1, 1);
        moving_floor(&mut game, &mut hooks, 1);
        assert_eq!(game.get_u8(at::DUNG_FLOOR_MOVE_FLAGS), 6);
        assert_eq!(game.controller_timer(1), 133);
        assert_eq!(game.controller_scratch_a(1), 1);
    }

    #[test]
    fn bomb_snake_preserves_spawn_then_transmute_sequence() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        let mut hooks = Hooks {
            spawn_slots: vec![4],
            ..Hooks::default()
        };
        game.set_controller_kind(0, 26);
        game.set_controller_scratch_a(0, 0x20);
        set_x(&mut game, 0, 0x2345);
        set_y(&mut game, 0, 0x3456);
        bad_switch_snake(&mut game, &mut hooks, 0);
        assert_eq!(read_index(&game, at::SPRITE_TYPE, 4), 74);
        assert_eq!(read_index(&game, at::SPRITE_DELAY_AUX1, 4), 112);
        assert_eq!(hooks.bombs, vec![4]);
        assert_eq!(hooks.sfx2, vec![(4, 0x20)]);
    }

    #[test]
    fn falling_square_executes_first_path_step_and_spawns_garnish() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        let mut hooks = Hooks {
            garnish: Some(2),
            ..Hooks::default()
        };
        game.set_controller_kind(0, 10);
        set_x(&mut game, 0, 0x0180);
        set_y(&mut game, 0, 0x0220);
        falling_square(&mut game, &mut hooks, 0);
        assert_eq!(get_x(&game, 0), 0x0180);
        assert_eq!(get_y(&game, 0), 0x0230);
        assert_eq!(game.controller_timer(0), 16);
        assert_eq!(game.garnish_kind(2), 3);
        assert_eq!(game.garnish_countdown(2), 31);
    }

    #[test]
    fn controller_reverse_pass_keeps_live_spawns_and_one_time_pause_gate() {
        let mut bytes = crate::memory_from_image(&std::array::from_fn(|i| (i * 17) as u8));
        let mut game = Game::new(&mut bytes);
        game.clear_controller_kinds_reverse();
        game.set_u8(at::SUBMODULE_INDEX, 0);
        game.set_u8(at::FLAG_UNK1, 0);
        game.set_u8(at::PLAYER_IS_INDOORS, 1);
        game.set_controller_kind(6, 10);
        game.set_controller_timer(6, 0);
        game.set_controller_scratch_a(6, 0);
        set_x(&mut game, 6, 0);
        set_y(&mut game, 6, 0);
        let mut expected = game.memory().clone();
        expected[0xb00 + 2] = 1;
        expected[0xb00 + 7] = 1;
        expected[0x11] = 1;
        expected[0xb30 + 6] = 16;
        expected[0xb28 + 6] = 1;
        expected[0xb18 + 6] = 16;
        expected[0xfde] = 2;
        let mut hooks = Hooks {
            spawn_live_controllers: true,
            ..Hooks::default()
        };
        execute_all(&mut game, &mut hooks);
        assert_eq!(game.bytes_mut(), &expected);
    }

    #[test]
    fn falling_tile_pan_hook_observes_partial_spawn_and_later_reads_stay_live() {
        let mut bytes = crate::memory_from_image(&std::array::from_fn(|i| (i * 19) as u8));
        let mut game = Game::new(&mut bytes);
        set_x(&mut game, 0, 0x1280);
        set_y(&mut game, 0, 0x2233);
        let mut expected = game.memory().clone();
        expected.legacy_write(0x1f800 + 2, 9);
        expected.legacy_write(0x1f878 + 2, 0x12);
        expected.legacy_write(0x1f83c + 2, 0x55);
        expected[0xb18] = 0x44;
        expected[0xb20] = 0x33;
        expected[0x12e] = 0x9f;
        expected.legacy_write(0x1f81e + 2, 0x54);
        expected.legacy_write(0x1f85a + 2, 0x33);
        expected.legacy_write(0x1f90e + 2, 31);
        expected[0xfb4] = 31;
        let mut hooks = Hooks {
            garnish: Some(2),
            garnish_pan_mutation: true,
            ..Hooks::default()
        };
        spawn_falling_tile(&mut game, &mut hooks, 0);
        assert_eq!(hooks.garnish_pan_inputs, [0x80]);
        assert_eq!(game.bytes_mut(), &mut expected);
    }
}
