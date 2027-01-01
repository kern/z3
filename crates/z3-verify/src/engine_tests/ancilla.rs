use crate::mapping::{OriginalImage, OriginalPlace};
use z3_engine::effects::ancilla::*;
use z3_engine::fields::{self as at};
use z3_engine::game::Game;
use z3_engine::game_state::GameState;

struct Runtime;

impl AncillaRuntime for Runtime {}

fn fixture(f: impl FnOnce(&mut Ancilla<'_, '_, Runtime>)) {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut runtime = Runtime;
    f(&mut Ancilla {
        game: &mut game,
        runtime: &mut runtime,
    });
}

#[test]
fn coordinate_setters_preserve_fractions_and_other_slots() {
    fixture(|a| {
        *a.game.bytes_mut() = GameState::filled(0xa5);
        let mut expected = a.game.memory().to_image();
        a.set_x(4, 0xabcd);
        a.set_y(4, 0x1234);
        expected[(at::ANCILLA_X_LO + 4).address()] = 0xcd;
        expected[(at::ANCILLA_X_HI + 4).address()] = 0xab;
        expected[(at::ANCILLA_Y_LO + 4).address()] = 0x34;
        expected[(at::ANCILLA_Y_HI + 4).address()] = 0x12;
        assert_eq!(a.game.memory().to_image(), expected);
    });
}

#[test]
fn movement_touches_only_the_selected_split_coordinate() {
    fixture(|a| {
        for axis in 0..3 {
            let (fraction, low, high, velocity) = match axis {
                0 => (
                    at::ANCILLA_X_SUBPIXEL,
                    at::ANCILLA_X_LO,
                    Some(at::ANCILLA_X_HI),
                    at::ANCILLA_X_VEL,
                ),
                1 => (
                    at::ANCILLA_Y_SUBPIXEL,
                    at::ANCILLA_Y_LO,
                    Some(at::ANCILLA_Y_HI),
                    at::ANCILLA_Y_VEL,
                ),
                _ => (
                    at::ANCILLA_Z_SUBPIXEL,
                    at::ANCILLA_Z,
                    None,
                    at::ANCILLA_Z_VEL,
                ),
            };
            for speed in [-128i8, -1, 0, 1, 127] {
                for pixels in [0u16, 0xff, 0xffff] {
                    *a.game.bytes_mut() = GameState::filled(0xa5);
                    let slot = 4;
                    a.game.set_u8(fraction + slot, 0xf8);
                    a.game.set_u8(low + slot, pixels as u8);
                    if let Some(high) = high {
                        a.game.set_u8(high + slot, (pixels >> 8) as u8);
                    }
                    a.game.set_i8(velocity + slot, speed);
                    let mut expected = a.game.memory().to_image();
                    let integer = if high.is_some() {
                        pixels
                    } else {
                        pixels & 0xff
                    };
                    let c_sum = (u32::from(integer) << 8 | 0xf8)
                        .wrapping_add((i32::from(speed) << 4) as u32);
                    expected[(fraction + slot).address()] = c_sum as u8;
                    expected[(low + slot).address()] = (c_sum >> 8) as u8;
                    if let Some(high) = high {
                        expected[(high + slot).address()] = (c_sum >> 16) as u8;
                    }
                    match axis {
                        0 => a.move_x(slot),
                        1 => a.move_y(slot),
                        _ => a.move_z(slot),
                    }
                    assert_eq!(a.game.memory().to_image(), expected);
                }
            }
        }
    });
}
