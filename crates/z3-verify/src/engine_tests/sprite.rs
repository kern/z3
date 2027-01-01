use crate::mapping::{OriginalImage, OriginalPlace};
use z3_engine::characters::sprite::*;
use z3_engine::characters::sprite_state::layout::*;
use z3_engine::fields::{self as at};
use z3_engine::game_state::GameState;
use z3_engine::{drawing::cel, game::Game};

struct Hooks;

impl SpriteHooks for Hooks {}

#[derive(Default)]
struct GarnishHooks {
    flash_gate: Option<u8>,
    flashes: usize,
    tile_slots: Vec<u8>,
}

impl SpriteHooks for GarnishHooks {
    fn handle_screen_flash(&mut self, game: &mut Game<'_>) {
        self.flashes += 1;
        if let Some(marker) = self.flash_gate {
            game.set_garnish_active_marker(marker);
            game.set_garnish_kind(29, 5);
            game.set_garnish_countdown(29, 1);
        }
    }

    fn dungeon_update_tilemap_with_common_tile(
        &mut self,
        game: &mut Game<'_>,
        _x: u16,
        _y: u16,
        _tile: u8,
    ) {
        self.tile_slots.push(game.cast().slot);
        game.set_garnish_active_marker(0);
        // Slot14 was already visited; slot4 has not yet been visited.
        for slot in [4, 14] {
            game.set_garnish_kind(slot, 13);
            game.set_garnish_countdown(slot, 2);
        }
        // FallingTile must read coordinates live after this callback.
        game.garnish_mut(10).set_x(12);
        game.garnish_mut(10).set_y(44);
    }
}

#[test]
fn garnish_screen_flash_precedes_gate_and_expiry_keeps_full_memory() {
    for marker in [0, 31] {
        let mut bytes = GameState::default();
        bytes.legacy_write(0xfa0, 0xa5);
        let mut expected = bytes.clone();
        expected.legacy_write(
            z3_engine::characters::garnish_state::ACTIVE_MARKER.address(),
            marker,
        );
        expected.legacy_write(0x1f800 + 29, if marker == 0 { 5 } else { 0 });
        expected.legacy_write(0x1f90e + 29, if marker == 0 { 1 } else { 0 });
        if marker != 0 {
            expected.legacy_write(0xfa0, 15);
        }
        let mut hooks = GarnishHooks {
            flash_gate: Some(marker),
            ..GarnishHooks::default()
        };
        Sprite::new(&mut bytes, &mut hooks).garnish_execute_upper_slots();
        assert_eq!(hooks.flashes, 1);
        assert_eq!(bytes, expected);
    }
}

#[test]
fn initializer_c_state_ten_branch_keeps_special_kinds_before_room_filter() {
    // Original-C RED found state10/EC or D2 was incorrectly filtered by
    // room. Cover exact prefix writes and other states around that fix.
    for slot in [0, 7, 15] {
        for kind in [0, 0x6c, 0xd2, 0xec, 255] {
            for state in [0, 1, 9, 10] {
                for room_differs in [false, true] {
                    let mut bytes = GameState::default();
                    let mut game = Game::new(&mut bytes);
                    game.set_sprite_kind(slot, kind);
                    game.set_sprite_state(slot, state);
                    game.set_sprite_room(slot, if room_differs { 0x35 } else { 0x34 });
                    at::put_low(0x34, &mut game.area_mut().region);
                    game.hero_mut().carries = 0xa5;
                    game.hero_mut().lift_state = 0x5a;
                    let mut expected = game.memory().clone();
                    if state == 10 {
                        if !matches!(kind, 0xec | 0xd2) {
                            expected.legacy_write(0x308, 0);
                            expected.legacy_write(0x309, 0);
                            expected.legacy_write(0xdd0 + slot, 0);
                        }
                    } else if state != 0 && kind != 0x6c && room_differs {
                        expected.legacy_write(0xdd0 + slot, 0);
                    }
                    let mut hooks = Hooks;
                    Sprite::new(game.bytes_mut(), &mut hooks).sprite_initialize_slots();
                    assert_eq!(game.bytes_mut(), &expected);
                }
            }
        }
    }
}

#[derive(Default)]
struct ExecutionHooks {
    random_calls: usize,
}

impl SpriteHooks for ExecutionHooks {
    fn random_u8(&mut self, _: &mut Game<'_>) -> u8 {
        self.random_calls += 1;
        3
    }
}

#[test]
fn coordinate_setters_preserve_fractional_and_neighboring_bytes() {
    let mut bytes = GameState::filled(0xa5);
    let mut expected = bytes.to_image();
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.sprite_set_x(15, 0xabcd);
    sprites.sprite_set_y(15, 0x1234);
    expected[(SPRITE_X_LO + 15).address()] = 0xcd;
    expected[(SPRITE_X_HI + 15).address()] = 0xab;
    expected[(SPRITE_Y_LO + 15).address()] = 0x34;
    expected[(SPRITE_Y_HI + 15).address()] = 0x12;
    assert_eq!(sprites.sprite_get_x(15), 0xabcd);
    assert_eq!(sprites.sprite_get_y(15), 0x1234);
    assert_eq!(sprites.game.memory().to_image(), expected);
}

#[test]
fn movement_preserves_all_bytes_outside_the_selected_coordinate() {
    let mut bytes = GameState::filled(0xa5);
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    for axis in 0..3 {
        let (fraction, low, high, velocity) = match axis {
            0 => (
                SPRITE_X_SUBPIXEL,
                SPRITE_X_LO,
                Some(SPRITE_X_HI),
                SPRITE_X_VEL,
            ),
            1 => (
                SPRITE_Y_SUBPIXEL,
                SPRITE_Y_LO,
                Some(SPRITE_Y_HI),
                SPRITE_Y_VEL,
            ),
            _ => (SPRITE_Z_SUBPOS, SPRITE_Z, None, SPRITE_Z_VEL),
        };
        for slot in [0, 15] {
            for pixels in [0u16, 0xff, 0xffff] {
                for subpixel in [0u8, 0xf8] {
                    for speed in [-128i8, -1, 0, 1, 127] {
                        *sprites.game.bytes_mut() = GameState::filled(0xa5);
                        sprites.game.set_u8(fraction + slot, subpixel);
                        sprites.game.set_u8(low + slot, pixels as u8);
                        if let Some(high) = high {
                            sprites.game.set_u8(high + slot, (pixels >> 8) as u8);
                        }
                        sprites.game.set_u8(velocity + slot, speed as u8);
                        let mut expected = sprites.game.memory().to_image();
                        let integer = if high.is_some() {
                            pixels
                        } else {
                            pixels & 0xff
                        };
                        let sum = ((u32::from(integer) << 8) | u32::from(subpixel))
                            .wrapping_add((i32::from(speed) << 4) as u32);
                        expected[(fraction + slot).address()] = sum as u8;
                        expected[(low + slot).address()] = (sum >> 8) as u8;
                        if let Some(high) = high {
                            expected[(high + slot).address()] = (sum >> 16) as u8;
                        }
                        match axis {
                            0 => sprites.sprite_move_x(slot),
                            1 => sprites.sprite_move_y(slot),
                            _ => sprites.sprite_move_z(slot),
                        }
                        assert_eq!(sprites.game.memory().to_image(), expected);
                    }
                }
            }
        }
    }
}

#[test]
fn cached_execution_restores_all_twenty_four_live_fields() {
    let mut bytes = GameState::default();
    let mut hooks = ExecutionHooks::default();
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    let live = [
        SPRITE_STATE,
        SPRITE_TYPE,
        SPRITE_X_LO,
        SPRITE_X_HI,
        SPRITE_Y_LO,
        SPRITE_Y_HI,
        SPRITE_GRAPHICS,
        SPRITE_A,
        SPRITE_HEAD_DIR,
        SPRITE_CEL_FLAGS,
        SPRITE_OBJ_PRIO,
        SPRITE_D,
        SPRITE_FLAGS2,
        SPRITE_FLOOR,
        SPRITE_AI_STATE,
        SPRITE_FLAGS3,
        SPRITE_B,
        SPRITE_C,
        SPRITE_E,
        SPRITE_SUBTYPE2,
        SPRITE_Z,
        SPRITE_DELAY_MAIN,
        SPRITE_I,
        SPRITE_IGNORE_PROJECTILE,
    ];
    for (i, base) in live.into_iter().enumerate() {
        sprites.game.set_u8(base + 0, i as u8 + 0x40);
    }
    sprites.game.set_u8(at::Field::original(0x1d00) + 0, 9);
    sprites.game.set_u8(at::Field::original(0x1d10) + 0, 1);
    sprites.uncache_and_execute_sprite(0);
    for (i, base) in live.into_iter().enumerate() {
        assert_eq!(sprites.game.get_u8(base + 0), i as u8 + 0x40);
    }
}

#[test]
fn fall_draw_uses_current_cel_pointer_and_corrects_extended_entry() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.cel_reset_region_bases();
    sprites.cel_allocate_from_region_a(4);
    sprites.sprite_set_x(0, 0x0120);
    sprites.sprite_set_y(0, 0x0040);
    sprites.game.camera_mut().back_x = 0x0100;
    sprites.game.camera_mut().back_y = 0;
    sprites.game.set_sprite_main_delay(0, 12);
    sprites.sprite_fall_draw(
        0,
        &PrepCelCoordsRet {
            x: 0x20,
            y: 0x40,
            flags: 0x35,
            r4: 0,
        },
    );
    let entry = cel::read(&sprites.game, sprites.current_cel_index());
    assert_eq!(entry.charnum, 0x80);
    assert_eq!(entry.flags, 0x34);
    assert_eq!(
        sprites.r8(at::Field::original(usize::from(
            sprites.game.drawing().size_cursor
        ))),
        0
    );
}
