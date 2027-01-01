//! Bounded, table-index-safe whole-memory comparisons against unchanged C.
//! Original C word aliases rely on the pinned target's unaligned accesses.
//! Negative downstream velocity display shifts and invalid table indices are
//! intentionally covered by frozen Rust tests, not claimed as portable C.

use crate::mapping::WRAM_SIZE;
use crate::mapping::{OriginalAccess, OriginalImage};
use std::{
    io::{BufReader, BufWriter, Read, Write},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};
use z3_engine::game_state::GameState;
use z3_engine::{
    game::Game,
    hero::player::{Player, PlayerRuntime},
    hero::swim_state::SwimAxis,
};

struct Runtime;
impl PlayerRuntime for Runtime {}

fn execute(operation: u8, game: &mut Game<'_>) {
    if operation == 0 {
        game.reset_swim_acceleration();
        return;
    }
    let mut runtime = Runtime;
    let mut player = Player {
        game,
        runtime: &mut runtime,
        applied_movement_to_camera: false,
    };
    match operation {
        1 => player.link_reset_swimming_state(),
        2 => player.link_flag_max_accels(),
        3 => player.link_set_ice_max_accel(),
        4 => player.link_set_momentum(),
        5 => player.link_set_the_max_accel(),
        6 => player.link_handle_swim_accels(),
        7 => player.handle_swim_stroke_and_subpixels(),
        _ => unreachable!(),
    }
}

struct Oracle {
    child: Child,
    input: BufWriter<ChildStdin>,
    output: BufReader<ChildStdout>,
    cases: usize,
}

impl Oracle {
    fn new() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut child = Command::new(root.join("build/c-oracle/swim_state_oracle"))
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("build original C swim_state_oracle first");
        Self {
            input: BufWriter::new(child.stdin.take().unwrap()),
            output: BufReader::new(child.stdout.take().unwrap()),
            child,
            cases: 0,
        }
    }

    fn compare(&mut self, operation: u8, mut memory: GameState) {
        self.input.write_all(&[operation]).unwrap();
        self.input.write_all(memory.to_image().as_slice()).unwrap();
        self.input.flush().unwrap();
        let mut expected = Box::new([0; WRAM_SIZE]);
        self.output.read_exact(expected.as_mut_slice()).unwrap();
        execute(operation, &mut Game::new(&mut memory));
        let bytes = memory.to_image();
        if let Some(address) = bytes.iter().zip(expected.iter()).position(|(a, b)| a != b) {
            panic!(
                "C swim case{} operation{} MEMORY{address:#x}: Rust{:02x}, C{:02x}",
                self.cases, operation, bytes[address], expected[address]
            );
        }
        self.cases += 1;
    }

    fn finish(mut self) {
        drop(self.input);
        assert!(self.child.wait().unwrap().success());
        eprintln!(
            "original C swim axes: {} cases, {} compared MEMORY bytes",
            self.cases,
            self.cases * WRAM_SIZE
        );
    }
}

fn image(seed: u8) -> GameState {
    let mut bytes = Box::new([0; WRAM_SIZE]);
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = (index.wrapping_mul(17) ^ (index >> 8)) as u8 ^ seed;
    }
    GameState::from_image(&bytes)
}

#[test]
fn frozen_rust_swim_steps_preserve_negative_velocity_and_invalid_index_panics() {
    // These include deliberately invalid table indices and downstream signed
    // shifts whose C behavior is not claimed. Compare Rust panic timing and
    // every byte already written, rather than masking or validating values.
    for mode in [0, 1, 2, 3, 0x100, 0xffff] {
        for moving in [0, 1, 2, 3, 255] {
            for selector in [0, 1, 2, 3, 0xffff] {
                for timer in [0, 1, 0x8000, 0xffff] {
                    let mut original = image(moving);
                    let mut game = Game::new(&mut original);
                    game.write_u8(0x34a, moving);
                    game.write_u8(0x6a, 1);
                    for axis in SwimAxis::FORWARD {
                        game.set_swim_acceleration_mode(axis, mode);
                        game.set_swim_hold_timer(axis, timer);
                        game.set_swim_direction_selector(axis, selector);
                        game.set_swim_speed(axis, 0x180);
                        game.set_swim_speed_limit(axis, 0x300);
                    }
                    let mut expected = original.clone();
                    let mut actual = original;
                    let old = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        super::swim_state_frozen::execute(7, &mut Game::new(&mut expected))
                    }));
                    let new = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        execute(7, &mut Game::new(&mut actual))
                    }));
                    assert_eq!(
                        new.is_err(),
                        old.is_err(),
                        "mode={mode} moving={moving} selector={selector} timer={timer}"
                    );
                    assert_eq!(
                        actual, expected,
                        "mode={mode} moving={moving} selector={selector} timer={timer}"
                    );
                }
            }
        }
    }
    for operation in 0..=6 {
        for seed in 0..32 {
            let mut actual = image(seed);
            let mut expected = actual.clone();
            let old = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                super::swim_state_frozen::execute(operation, &mut Game::new(&mut expected))
            }));
            let new = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                execute(operation, &mut Game::new(&mut actual))
            }));
            assert_eq!(new.is_err(), old.is_err());
            assert_eq!(actual, expected);
        }
    }
    // Invalid Y must panic only AFTER the valid X step has committed; invalid
    // X must panic before Y is touched. This proves the reverse-axis boundary.
    for invalid_axis in SwimAxis::FORWARD {
        let mut actual = image(7);
        let mut game = Game::new(&mut actual);
        game.write_u8(0x34a, 0);
        for axis in SwimAxis::FORWARD {
            game.set_swim_acceleration_mode(axis, 0);
            game.set_swim_hold_timer(axis, 1);
            game.set_swim_direction_selector(axis, 1);
            game.set_swim_speed(axis, 384);
            game.set_swim_speed_limit(axis, 768);
        }
        game.set_swim_acceleration_mode(invalid_axis, 0x100);
        let mut expected = actual.clone();
        let old = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            super::swim_state_frozen::execute(7, &mut Game::new(&mut expected))
        }));
        let new = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            execute(7, &mut Game::new(&mut actual))
        }));
        assert!(old.is_err() && new.is_err());
        assert_eq!(actual, expected);
    }
}

#[test]
#[ignore = "requires original C swim_state_oracle"]
fn swim_axes_match_original_c_whole_wram() {
    let mut oracle = Oracle::new();
    // Retention, guard and asymmetric input cases for every operation.
    for operation in 0..=6 {
        for seed in 0..16 {
            let mut bytes = image(seed);
            bytes.legacy_write(0x34a, seed % 3);
            bytes.legacy_write(0x34f, seed % 2);
            bytes.legacy_write(0xf0, seed);
            oracle.compare(operation, bytes);
        }
    }
    // Every joypad combination, both axes, moving-table selection and every
    // overlapping-direction condition. Initial word high bits remain arbitrary.
    for joy in 0..16 {
        for moving in 0..=2 {
            for direction in [0, 3, 12, 15] {
                for previous in [0, 3, 12, 15] {
                    let mut bytes = image(joy);
                    bytes.legacy_write(0xf0, joy);
                    bytes.legacy_write(0x34a, moving);
                    bytes.legacy_write(0x67, direction);
                    bytes.legacy_write(0x340, previous);
                    oracle.compare(4, bytes);
                }
            }
        }
    }
    for mode in [0, 1, 2, 3, 0x100, 0xffff] {
        for latch in [0, 1, 0xffff] {
            for speed in [0, 239, 240, 0xffff] {
                for limit in [0, 239, 240, 0xffff] {
                    for joy in [0, 1, 2, 3, 4, 8, 12, 15] {
                        let mut bytes = image(joy);
                        let mut game = Game::new(&mut bytes);
                        game.write_u8(0x34a, 0);
                        game.write_u8(0x34f, 0);
                        game.write_u8(0xf0, joy);
                        for axis in SwimAxis::FORWARD {
                            game.set_swim_acceleration_mode(axis, mode);
                            game.set_swim_acceleration_latch(axis, latch);
                            game.set_swim_speed(axis, speed);
                            game.set_swim_speed_limit(axis, limit);
                        }
                        oracle.compare(5, bytes);
                    }
                }
            }
        }
    }
    let edges = [
        0u16, 1, 127, 128, 239, 240, 383, 384, 0x7fff, 0xff60, 0xffff,
    ];
    for speed in edges {
        for limit in edges {
            for joy in 0..16 {
                let mut bytes = image(joy);
                let mut game = Game::new(&mut bytes);
                game.write_u8(0xf0, joy);
                game.set_swim_speed(SwimAxis::Vertical, speed);
                game.set_swim_speed(SwimAxis::Horizontal, limit);
                game.set_swim_speed_limit(SwimAxis::Vertical, limit);
                game.set_swim_speed_limit(SwimAxis::Horizontal, speed);
                oracle.compare(6, bytes);
            }
        }
    }
    // Reverse-axis stroke step, signed countdown/sum branches, u16 cap and
    // diagonal slowdown. Selectors deliberately preserve non-boolean values
    // 2/3 on Y while staying within C's actual four-entry lookup table.
    for mode in 0..=3 {
        for moving in 0..=2 {
            for timer in [0, 1, 0x7fff, 0x8000, 0xffff] {
                for speed in [0, 1, 7, 8, 12, 239, 240, 383, 384, 0x7fff, 0x8000, 0xffff] {
                    for limit in [0, 1, 240, 384, 0xffff] {
                        for diagonal in [0, 1] {
                            let mut bytes = image(mode as u8);
                            let mut game = Game::new(&mut bytes);
                            game.write_u8(0x34a, moving);
                            game.write_u8(0x6a, diagonal);
                            game.write_u8(0x6b, 0);
                            for axis in SwimAxis::FORWARD {
                                game.set_swim_acceleration_mode(axis, mode);
                                game.set_swim_hold_timer(axis, timer);
                                game.set_swim_speed(axis, speed);
                                game.set_swim_speed_limit(axis, limit);
                            }
                            // Asymmetric axes force mixed signed-sum/countdown
                            // branches and expose shared-direction write order.
                            game.set_swim_acceleration_mode(SwimAxis::Horizontal, 3 - mode);
                            game.set_swim_hold_timer(SwimAxis::Horizontal, timer.wrapping_add(1));
                            game.set_swim_speed(SwimAxis::Horizontal, speed.wrapping_add(17));
                            game.set_swim_speed_limit(SwimAxis::Horizontal, limit ^ 0x100);
                            game.write_u8(0x46c, if diagonal == 0 { 0 } else { 4 });
                            game.set_swim_direction_selector(SwimAxis::Vertical, 1 + mode % 3);
                            game.set_swim_direction_selector(SwimAxis::Horizontal, 1);
                            oracle.compare(7, bytes);
                        }
                    }
                }
            }
        }
    }
    oracle.finish();
}
