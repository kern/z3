//! Overlord (room-controller) logic, faithfully ported from `c/src/overlord.c`.
//!
//! Calls into the sprite allocator, tile system, random source, garnish allocator,
//! and sound system are represented by [`OverlordHooks`].

use crate::boss_state::*;
use crate::fields::{self as at, Field};
use crate::game::Game;
use z3_kit::natives::orbit::swing;
use z3_kit::natives::rooms;
pub use z3_kit::natives::rooms::{RoomHooks, SpawnInfo};

const K_ARMOS_COORDINATOR_BACK_WALL_X: [u8; 6] = [49, 77, 105, 131, 159, 187];
const K_SPAWN_FLYING_TILE_X: [u8; 22] = [
    0x70, 0x80, 0x60, 0x90, 0x90, 0x60, 0x70, 0x80, 0x80, 0x70, 0x50, 0xa0, 0xa0, 0x50, 0x50, 0xa0,
    0xa0, 0x50, 0x70, 0x80, 0x80, 0x70,
];
const K_SPAWN_FLYING_TILE_Y: [u8; 22] = [
    0x80, 0x80, 0x70, 0x90, 0x70, 0x90, 0x60, 0xa0, 0x60, 0xa0, 0x60, 0xb0, 0x60, 0xb0, 0x80, 0x90,
    0x80, 0x90, 0x70, 0x90, 0x70, 0x90,
];
const K_CRUMBLE_TILE_PATH_DATA: [u8; 109] = [
    2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0, 0, 3, 1, 3, 0, 3, 1,
    3, 0, 3, 1, 3, 0, 3, 1, 3, 0, 3, 1, 3, 0, 3, 1, 3, 0, 3, 1, 3, 0, 3, 1, 3, 0, 3, 1, 3, 0, 3, 1,
    3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 0xff,
];
const K_CRUMBLE_TILE_PATH_OFFS: [u8; 7] = [0, 25, 66, 77, 87, 98, 108];
const K_OVERLORD_IN_RANGE_OFFS: [i16; 2] = [0x130, -0x40];
const K_ARMOS_COORDINATOR_TAB0: [u16; 6] = [0, 425, 340, 255, 170, 85];

pub trait OverlordHooks: RoomHooks {
    fn transmute_to_bomb(&mut self, game: &mut Game<'_>, sprite: usize);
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
        25 => armos_coordinator_bounce(game, k),
        _ => unreachable!("invalid overlord type {kind}"),
    }
}

fn stalfos_factory(k: usize) -> ! {
    panic!("unused Overlord_StalfosFactory invoked for slot {k}")
}

pub fn spawn_boulder(game: &mut Game<'_>, hooks: &mut impl OverlordHooks) {
    rooms::boulders(game, hooks, 0xc2);
}

pub fn armos_coordinator_bounce(game: &mut Game<'_>, k: usize) {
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
                armos_coordinator_rotate_knights(game, k);
            }
        }
        1 => {
            if armos_coordinator_check_knights(game) {
                let value = game.controller_scratch_a(k).wrapping_add(1);
                game.set_controller_scratch_a(k, value);
                game.set_controller_timer(k, 0xff);
            }
        }
        2 | 4 => armos_coordinator_rotate_knights(game, k),
        3 => {
            let radius = game.boss_orbit_radius().wrapping_sub(1);
            game.set_boss_orbit_radius(radius);
            if radius == 32 {
                let state = game.controller_scratch_a(k).wrapping_add(1);
                game.set_controller_scratch_a(k, state);
                game.set_controller_timer(k, 64);
            }
            armos_coordinator_rotate(game, k);
        }
        5 => {
            let radius = game.boss_orbit_radius().wrapping_add(1);
            game.set_boss_orbit_radius(radius);
            if radius == 64 {
                let state = game.controller_scratch_a(k).wrapping_add(1);
                game.set_controller_scratch_a(k, state);
                game.set_controller_timer(k, 64);
            }
            armos_coordinator_rotate(game, k);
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
                    armos_coordinator_rotate(game, k);
                    return;
                }
            }
        }
        _ => {}
    }
}

pub fn invisible_stalfos(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    rooms::ambush(game, hooks, k, 0xa7);
}

pub fn pot_trap(game: &mut Game<'_>, k: usize) {
    rooms::tripwire(game, k);
}

pub fn zoro_spawner(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    rooms::cracks_open(game, hooks, k, 0x9c);
}

pub fn wizzrobe_spawner(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    rooms::casters(game, hooks, k, 0x9b);
}

pub fn tile_room(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    rooms::flying_tiles(
        game,
        hooks,
        k,
        0x94,
        [&K_SPAWN_FLYING_TILE_X, &K_SPAWN_FLYING_TILE_Y],
    );
}

pub fn tile_room_spawn_tile(
    game: &mut Game<'_>,
    hooks: &mut impl OverlordHooks,
    k: usize,
) -> Option<usize> {
    rooms::flying_tile(
        game,
        hooks,
        k,
        0x94,
        [&K_SPAWN_FLYING_TILE_X, &K_SPAWN_FLYING_TILE_Y],
    )
}

pub fn pirogusu_spawner_left(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    let way = game.controller_kind(k).wrapping_sub(16);
    rooms::out_of_the_wall(game, hooks, k, [0x94, 0x10, way]);
}

pub fn falling_square(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    let path = usize::from(game.controller_kind(k).wrapping_sub(10));
    let start = usize::from(K_CRUMBLE_TILE_PATH_OFFS[path]);
    let length = K_CRUMBLE_TILE_PATH_OFFS[path + 1] - K_CRUMBLE_TILE_PATH_OFFS[path];
    rooms::crumbling_floor(game, hooks, k, &K_CRUMBLE_TILE_PATH_DATA[start..], length);
}

pub fn spawn_falling_tile(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    rooms::falling_tile(game, hooks, k);
}

pub fn wallmaster_spawner(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    rooms::from_above(game, hooks, k, 0x90);
}

pub fn blob_spawner(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    rooms::drips(game, hooks, k, 0x8f);
}

pub fn moving_floor(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    rooms::moving_floor(game, hooks, k);
}

pub fn play_falling_sfx(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    hooks.queue_sfx2_with_pan(game, k, 0x20);
}

pub fn falling_stalfos(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    rooms::falls_in(game, hooks, k, 0x85);
}

pub fn bad_switch_snake(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    const BOMBS: u8 = 26;
    let kind = game.controller_kind(k);
    if let Some(j) = rooms::falls_on_switch(game, hooks, k, 0x6e)
        && kind == BOMBS
    {
        write_index(game, at::SPRITE_TYPE, j, 74);
        hooks.transmute_to_bomb(game, j);
        write_index(game, at::SPRITE_DELAY_AUX1, j, 112);
    }
}

pub fn full_room_cannons(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    rooms::cannons_all_around(game, hooks, k, 0x50);
}

pub fn vertical_cannon(game: &mut Game<'_>, hooks: &mut impl OverlordHooks, k: usize) {
    rooms::cannons_above(game, hooks, k, 0x50);
}

pub fn spawn_cannon_ball(
    game: &mut Game<'_>,
    hooks: &mut impl OverlordHooks,
    k: usize,
    x_offset: i16,
) {
    rooms::cannon_ball(game, hooks, k, x_offset, 0x50);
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

pub fn armos_coordinator_rotate_knights(game: &mut Game<'_>, k: usize) {
    if game.controller_timer(k) == 0 {
        let state = game.controller_scratch_a(k).wrapping_add(1);
        game.set_controller_scratch_a(k, state);
    }
    armos_coordinator_rotate(game, k);
}

pub fn armos_coordinator_rotate(game: &mut Game<'_>, k: usize) {
    let angle = game
        .boss_orbit_phase()
        .wrapping_add(game.controller_floor(k) as i8 as i16 as u16);
    game.set_boss_orbit_phase(angle);
    for (i, phase) in K_ARMOS_COORDINATOR_TAB0.iter().copied().enumerate() {
        let theta = angle.wrapping_add(phase);
        let radius = game.boss_orbit_radius();
        let x = add_i8(get_x(game, k), swing(theta, radius));
        game.set_boss_orbit_x_low(i, x as u8);
        game.set_boss_orbit_x_high(i, (x >> 8) as u8);
        let y = add_i8(get_y(game, k), swing(theta.wrapping_add(0x80), radius));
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
    use z3_mapping::OriginalImage;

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
        fn transmute_to_bomb(&mut self, _game: &mut Game<'_>, sprite: usize) {
            self.bombs.push(sprite);
        }
    }

    impl RoomHooks for Hooks {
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
    }

    #[test]
    fn coordinates_and_armos_rounding_preserve_word_layout() {
        use z3_kit::natives::orbit::part;
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        set_x(&mut game, 3, 0xabcd);
        set_y(&mut game, 3, 0x1234);
        assert_eq!(get_x(&game, 3), 0xabcd);
        assert_eq!(get_y(&game, 3), 0x1234);
        assert_eq!(part(256, 19), 19);
        assert_eq!(part(128, 255), 128);
        assert_eq!(part(1, 127), 0);
        assert_eq!(part(1, 128), 1);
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
        expected.legacy_write(0xb00 + 2, 1);
        expected.legacy_write(0xb00 + 7, 1);
        expected.legacy_write(0x11, 1);
        expected.legacy_write(0xb30 + 6, 16);
        expected.legacy_write(0xb28 + 6, 1);
        expected.legacy_write(0xb18 + 6, 16);
        expected.legacy_write(0xfde, 2);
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
        expected.legacy_write(0xb18, 0x44);
        expected.legacy_write(0xb20, 0x33);
        expected.legacy_write(0x12e, 0x9f);
        expected.legacy_write(0x1f81e + 2, 0x54);
        expected.legacy_write(0x1f85a + 2, 0x33);
        expected.legacy_write(0x1f90e + 2, 31);
        expected.legacy_write(0xfb4, 31);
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
