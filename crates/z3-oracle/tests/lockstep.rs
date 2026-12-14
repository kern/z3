//! Asset-free verification of `z3-engine` against legacy code.

use z3_core::WRAM_SIZE;
use z3_engine::{ActorId, Profile};
use z3_game::ram::Ram;
use z3_game::runtime::FrameCheckpoint;
use z3_game::sprite_state::SPRITE_CAPACITY;
use z3_oracle::schema::{self, layout};
use z3_oracle::synthetic::{Fault, Rng, SyntheticOracle};
use z3_oracle::{DivergenceKind, Lockstep};

/// Controller input as a player produces it: buttons held for a while,
/// occasionally impossible direction pairs from a keyboard.
fn inputs(seed: u64, frames: usize) -> Vec<u16> {
    let mut rng = Rng::new(seed ^ 0x5eed);
    let mut current = 0u16;
    (0..frames)
        .map(|_| {
            if rng.one_in(6) {
                current = (rng.next_u64() as u16) & 0x0fff;
            }
            current
        })
        .collect()
}

fn wram() -> Box<[u8; WRAM_SIZE]> {
    vec![0; WRAM_SIZE].into_boxed_slice().try_into().unwrap()
}

#[test]
fn engine_frame_pipeline_matches_legacy_frame_loop() {
    let mut poly_frames = 0;
    let mut lag_frames = 0;
    let mut boots = 0;
    for seed in 1..=6u64 {
        let mut lockstep = Lockstep::new(SyntheticOracle::new(seed));
        for input in inputs(seed, 20_000) {
            let was_booted = lockstep.engine.state.booted;
            let plan = lockstep.step(input).unwrap_or_else(|divergence| {
                panic!("seed {seed}: {divergence}");
            });
            poly_frames += usize::from(plan.poly);
            lag_frames += usize::from(!plan.game);
            boots += usize::from(!was_booted);
        }
    }
    // The run must reach every scheduling rule the engine owns.
    assert!(poly_frames > 100, "poly frames: {poly_frames}");
    assert!(lag_frames > 100, "lag frames: {lag_frames}");
    assert!(boots > 6, "boots: {boots}");
}

#[test]
fn harness_reports_an_engine_rule_the_oracle_does_not_follow() {
    let mut oracle = SyntheticOracle::new(7);
    oracle.fault = Fault::ExtraHeldButton;
    let mut lockstep = Lockstep::new(oracle);
    let divergence = lockstep.run(inputs(7, 100)).unwrap_err();
    assert_eq!(divergence.frame, 0);
    assert_eq!(divergence.checkpoint, Some(FrameCheckpoint::End));
    let DivergenceKind::Fields(fields) = divergence.kind else {
        panic!("expected field differences, got {divergence}");
    };
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0].field, "controller.held");
}

#[test]
fn harness_reports_a_phase_the_oracle_skips() {
    let mut oracle = SyntheticOracle::new(8);
    oracle.fault = Fault::SkipPoly;
    let mut lockstep = Lockstep::new(oracle);
    let divergence = lockstep.run(inputs(8, 50_000)).unwrap_err();
    assert_eq!(
        divergence.kind,
        DivergenceKind::Phase {
            engine: Some(FrameCheckpoint::BeforePoly),
            oracle: Some(FrameCheckpoint::BeforeGameLogic),
        }
    );
}

#[test]
fn actor_movement_matches_legacy_sprite_movement_for_every_velocity() {
    let profile = Profile::VANILLA;
    let positions = [0u16, 1, 0xff, 0x100, 0x7fff, 0x8000, 0xfff8, 0xffff];
    let fractions = [0u8, 1, 15, 16, 0x7f, 0xf0, 0xff];
    let mut image = wram();
    for velocity in 0..=u8::MAX {
        for (i, &position) in positions.iter().enumerate() {
            for (j, &fraction) in fractions.iter().enumerate() {
                let slot = (i * fractions.len() + j) % SPRITE_CAPACITY;
                let mut ram = Ram::new(&mut image);
                ram.set_sprite_x(slot, position);
                ram.set_sprite_subpixel_x(slot, fraction);
                ram.set_sprite_y(slot, position.wrapping_add(0x123));
                ram.set_sprite_subpixel_y(slot, fraction.wrapping_mul(3));
                ram.set_sprite_z(slot, position as u8);
                ram.set_sprite_subpixel_z(slot, fraction);
                ram.set_sprite_velocity_x(slot, velocity);
                ram.set_sprite_velocity_y(slot, velocity.wrapping_mul(7));
                ram.set_sprite_velocity_z(slot, velocity.wrapping_add(0x40));

                let mut engine = schema::import(&ram);
                engine
                    .actors
                    .get_mut(ActorId(slot))
                    .unwrap()
                    .move_xyz(&profile);
                ram.move_sprite_z(slot);
                ram.move_sprite_x(slot);
                ram.move_sprite_y(slot);
                let expected = schema::import(&ram);
                assert_eq!(
                    expected.actors.get(ActorId(slot)),
                    engine.actors.get(ActorId(slot)),
                    "velocity {velocity:#04x} position {position:#06x}.{fraction:02x}"
                );
            }
        }
    }
}

#[test]
fn actor_slot_search_matches_legacy_for_every_occupancy_pattern() {
    let profile = Profile::VANILLA;
    let mut image = wram();
    for pattern in 0..=u16::MAX {
        let mut ram = Ram::new(&mut image);
        for slot in 0..SPRITE_CAPACITY {
            let state = if pattern & (1 << slot) != 0 { 9 } else { 0 };
            ram.set_sprite_state(slot, state);
        }
        let expected = ram.sprites().find_inactive_rev().map(|slot| slot.index());
        let engine = schema::import(&ram);
        let found = engine.actors.find_free_slot(&profile).map(|id| id.0);
        assert_eq!(found, expected, "occupancy {pattern:#06x}");
    }
}

#[test]
fn import_reads_the_fields_the_legacy_frame_loop_writes() {
    let mut image = wram();
    let mut ram = Ram::new(&mut image);
    ram.write_u8(layout::FRAME_COUNTER, 0x42);
    ram.write_u8(layout::VBLANK_LATCH, 7);
    ram.write_u16(layout::BOOT_MARKER, 0xa680);
    ram.write_u16(layout::POLY_RESUME_MARKER, 0x1f31);
    let state = schema::import(&ram);
    assert!(state.booted);
    assert_eq!(state.frame_counter, 0x42);
    assert_eq!(state.vblank.0, 7);
    assert_eq!(state.scheduler.poly_resume_marker, 0x1f31);
}
