use super::{frozen_boss::FrozenBoss, *};
use crate::game_state::GameState;
use crate::sprite_main_bank2a::{SpriteMainBank2a, SpriteMainBank2aRuntime};
use z3_kit::natives::Mind;
use z3_verify::mapping::{OriginalAccess, OriginalImage};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Hooks {
    mutate: bool,
    events: Vec<(u8, Vec<u8>)>,
}
impl Hooks {
    fn event(&mut self, game: &mut Game<'_>, kind: u8) {
        self.events.push((kind, game.memory().to_image().to_vec()));
        if self.mutate {
            // Real callbacks can modify the overlapping tail state. Reads
            // after them must remain live, not use precomputed typed values.
            game.write_u16(0xb31, 0x4321);
            game.write_u8(0xb2f, 0xf0);
            game.write_u8(0xb2e, 0x81);
        }
    }
}
impl z3_engine::characters::sprite::SpriteHooks for Hooks {
    fn sprite_sfx3_with_pan(&mut self, game: &mut Game<'_>, _: usize, _: u8) {
        self.event(game, 0);
    }
}
// The kit asks the engine itself about the hero and where a sound comes from.
impl SpriteMainBank2aRuntime for Hooks {
    fn sfx3_with_pan(&mut self, game: &mut Game<'_>, _: usize, _: u8) {
        self.event(game, 0);
    }
    fn is_right_of_link(&mut self, game: &mut Game<'_>, slot: usize) -> (u8, i8) {
        let side = Mind::new(game, self).beside_link(slot);
        (side.0, side.1.cast_signed())
    }
    fn calculate_sfx_pan(&mut self, game: &mut Game<'_>, slot: usize) -> u8 {
        Mind::new(game, self).sound_pan(slot)
    }
}
fn image() -> GameState {
    crate::memory_from_image(&std::array::from_fn(|i| {
        (i.wrapping_mul(23) ^ (i >> 8)) as u8
    }))
}
fn compare(initial: GameState, operation: u8, slot: usize, mutate: bool) {
    let mut old = initial.clone();
    let mut new = initial;
    let mut old_hooks = Hooks {
        mutate,
        ..Hooks::default()
    };
    let mut new_hooks = old_hooks.clone();
    {
        let mut game = Game::new(&mut old);
        let mut bank = FrozenBoss {
            ram: &mut game,
            runtime: &mut old_hooks,
        };
        match operation {
            0 => bank.helmasaur_king_initialize(slot),
            1 => bank.helmasaur_king_reinitialize(slot),
            2 => bank.helmasaur_king_swing_tail(slot),
            3 => bank.trinexx_wag_tail(slot),
            _ => unreachable!(),
        }
    }
    {
        let mut game = Game::new(&mut new);
        let mut bank = SpriteMainBank2a {
            game: &mut game,
            runtime: &mut new_hooks,
        };
        match operation {
            0 => bank.helmasaur_king_initialize(slot),
            1 => bank.helmasaur_king_reinitialize(slot),
            2 => bank.helmasaur_king_swing_tail(slot),
            3 => bank.trinexx_wag_tail(slot),
            _ => unreachable!(),
        }
    }
    assert_eq!(new, old, "boss operation{operation} slot{slot}");
    assert_eq!(new_hooks, old_hooks);
}

#[test]
fn frozen_boss_initializers_and_tail_bytes_keep_the_complete_image() {
    for subtype in 0..=255 {
        for slot in [0, 7, 15] {
            for operation in [0, 1] {
                let mut bytes = image();
                Game::new(&mut bytes).set_sprite_subtype2(slot, subtype);
                compare(bytes, operation, slot, false);
            }
        }
    }
    for clock in 0..=255 {
        for direction in [0, 1] {
            for bend in [0, 1, 5, 6, 255] {
                for delay in [0, 1, 8] {
                    let mut bytes = image();
                    bytes.legacy_write(0xb0a, bend);
                    bytes.legacy_write(0xb0b, direction);
                    bytes.legacy_write(0xb0c, clock);
                    bytes.legacy_write(0xb0d, delay);
                    compare(bytes, 3, 0, false);
                }
            }
        }
    }
}

#[test]
fn frozen_helmasaur_swing_keeps_odd_words_and_live_callbacks() {
    for phase in [0, 0xff, 0x100, 0x7fff, 0x8000, 0xffff] {
        for clock in 0..=4 {
            for state in [0, 1, 15, 16, 239, 240, 255] {
                for mutate in [false, true] {
                    let mut bytes = image();
                    let mut game = Game::new(&mut bytes);
                    game.write_u16(0xb2d, phase);
                    game.write_u16(0xb31, phase ^ 0xa55a);
                    game.write_u8(0xb30, state);
                    game.write_u8(0x1a, 0);
                    game.set_sprite_animation_clock(0, clock);
                    game.set_sprite_head_direction(0, (state & 1) ^ 1);
                    game.set_sprite_scratch_d(0, 0);
                    game.set_sprite_aux3_delay(0, 0);
                    compare(bytes, 2, 0, mutate);
                }
            }
        }
    }
}

#[test]
fn the_kit_keeps_the_large_ones_where_the_original_looks() {
    use crate::boss_state::*;
    use z3_kit::natives::orbit::ring;
    use z3_kit::natives::places::Places;
    let mut bytes = image();
    let mut game = Game::new(&mut bytes);
    for i in 0..16 {
        let (x, y) = (0x40 + i as u8, 0x80 + i as u8);
        game.set_tail_x(i, x);
        game.set_tail_y(i, y);
        assert_eq!(game.boss_helmasaur_tail_x(i), x);
        assert_eq!(game.boss_helmasaur_tail_y(i), y);
    }
    game.set_tail_phase(0x1234);
    game.set_tail_next(7);
    assert_eq!(game.boss_helmasaur_phase(), 0x1234);
    assert_eq!(game.boss_helmasaur_next_tail(), 7);
    game.set_shell_tail_phase(0x2345);
    assert_eq!(game.boss_trinexx_tail_phase(), 0x2345);
    // The high byte of the phase says as well whether the shell is ready.
    game.set_shell_ready(9);
    assert_eq!(game.boss_trinexx_ready(), 9);
    assert_eq!(game.boss_trinexx_tail_phase(), 0x0945);
    ring::set_phase(&mut game, 0x3456);
    ring::set_radius(&mut game, 40);
    ring::set_place(&mut game, 3, (0x0123, 0x0456));
    assert_eq!(game.boss_orbit_phase(), 0x3456);
    assert_eq!(game.boss_orbit_radius(), 40);
    assert_eq!(game.boss_orbit_x_low(3), 0x23);
    assert_eq!(game.boss_orbit_x_high(3), 0x01);
    assert_eq!(game.boss_orbit_y_low(3), 0x56);
    assert_eq!(game.boss_orbit_y_high(3), 0x04);
}
