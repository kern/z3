//! The mapping between the legacy WRAM image and [`GameState`].
//!
//! This module is the only place that knows where engine state lives in the
//! original memory map. Sprite fields go through `z3-game`'s reviewed typed
//! views; scalar fields that have no view yet are named in [`layout`].

use z3_engine::{
    Actor, ActorId, Buttons, Controller, GameState, Height, Lifecycle, Profile, Scheduler,
    VBlankLatch, Velocity, WorldCoord,
};
use z3_game::ram::Ram;
use z3_game::sprite_state::SPRITE_CAPACITY;

/// Legacy addresses of the scalar fields the engine models.
pub mod layout {
    /// `nmi_boolean`: zero once game logic has finished the frame.
    pub const VBLANK_LATCH: usize = 0x12;
    /// `frame_counter`.
    pub const FRAME_COUNTER: usize = 0x1a;
    /// `joypad1H_bits`, `joypad1L_bits`: held buttons (high, low byte).
    pub const HELD: (usize, usize) = (0xf0, 0xf2);
    /// `filtered_joypad_H`, `filtered_joypad_L`: newly pressed buttons.
    pub const PRESSED: (usize, usize) = (0xf4, 0xf6);
    /// `joypad1H_last`, `joypad1L_last`: the previous hardware sample.
    pub const PREVIOUS_SAMPLE: (usize, usize) = (0xf8, 0xfa);
    /// `vertical_irq_increment`: the 3D renderer's per-frame share.
    pub const POLY_RATE: usize = 0xff;
    /// `nmi_flag_update_polyhedral`: nonzero while a 3D object is shown.
    pub const POLY_ACTIVE: usize = 0x12a;
    /// `crystal_rotate_counter`.
    pub const POLY_ACCUMULATOR: usize = 0x649;
    /// `g_ram[0x64a]`: recorded bug-fix level.
    pub const COMPATIBILITY_LEVEL: usize = 0x64a;
    /// `animated_tile_data_src`: zero until power-on initialization sets it.
    pub const BOOT_MARKER: usize = 0xadc;
    /// `thread_other_stack`: the 3D renderer's saved stack pointer.
    pub const POLY_RESUME_MARKER: usize = 0x1f0a;
}

/// Converts the two legacy controller bytes into buttons.
///
/// The hardware shifts the controller out most-significant button first, so
/// the legacy bytes hold the buttons bit-reversed relative to [`Buttons`].
#[must_use]
pub fn buttons_from_legacy(high: u8, low: u8) -> Buttons {
    Buttons::from_bits(u16::from_be_bytes([high, low]).reverse_bits())
}

/// Inverse of [`buttons_from_legacy`].
#[must_use]
pub fn buttons_to_legacy(buttons: Buttons) -> (u8, u8) {
    let [high, low] = buttons.bits().reverse_bits().to_be_bytes();
    (high, low)
}

fn read_buttons(ram: &Ram<'_>, (high, low): (usize, usize)) -> Buttons {
    buttons_from_legacy(ram.read_u8(high), ram.read_u8(low))
}

/// Reads a complete [`GameState`] from a legacy image.
///
/// Only the vanilla profile has a legacy representation.
#[must_use]
pub fn import(ram: &Ram<'_>) -> GameState {
    let profile = Profile::VANILLA;
    let mut state = GameState::new(&profile);
    state.booted = ram.read_u16(layout::BOOT_MARKER) != 0;
    state.frame_counter = ram.read_u8(layout::FRAME_COUNTER);
    state.vblank = VBlankLatch(ram.read_u8(layout::VBLANK_LATCH));
    state.controller = Controller {
        held: read_buttons(ram, layout::HELD),
        pressed: read_buttons(ram, layout::PRESSED),
        previous_sample: read_buttons(ram, layout::PREVIOUS_SAMPLE),
    };
    state.scheduler = Scheduler {
        compatibility_level: ram.read_u8(layout::COMPATIBILITY_LEVEL),
        poly_active: ram.read_u8(layout::POLY_ACTIVE),
        poly_resume_marker: ram.read_u16(layout::POLY_RESUME_MARKER),
        poly_accumulator: ram.read_u8(layout::POLY_ACCUMULATOR),
        poly_rate: ram.read_u8(layout::POLY_RATE),
    };
    for slot in 0..SPRITE_CAPACITY {
        let sprite = ram.sprite(slot);
        *state
            .actors
            .get_mut(ActorId(slot))
            .expect("vanilla pool has every legacy slot") = Actor {
            kind: sprite.kind(),
            lifecycle: Lifecycle::from_code(sprite.state()),
            x: WorldCoord::new(i64::from(sprite.x()), sprite.subpixel_x()),
            y: WorldCoord::new(i64::from(sprite.y()), sprite.subpixel_y()),
            z: Height::new(i64::from(sprite.z()), sprite.subpixel_z()),
            velocity_x: Velocity::from(sprite.velocity_x() as i8),
            velocity_y: Velocity::from(sprite.velocity_y() as i8),
            velocity_z: Velocity::from(sprite.velocity_z() as i8),
        };
    }
    state
}

/// Replaces everything in `state` that `ram` holds, keeping the engine's
/// own copy of the fields a phase is not allowed to change.
pub fn adopt(state: &mut GameState, ram: &Ram<'_>, keep: Keep) {
    let imported = import(ram);
    let kept_controller = state.controller;
    let kept_vblank = state.vblank;
    *state = imported;
    if keep == Keep::VBlankOwned {
        state.controller = kept_controller;
        state.vblank = kept_vblank;
    }
}

/// Which engine fields survive [`adopt`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    Nothing,
    /// The controller and vblank latch, which the engine updates in the same
    /// vertical blank as the delegated work.
    VBlankOwned,
}

/// One field that differs between the oracle and the engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDiff {
    pub field: String,
    pub oracle: String,
    pub engine: String,
}

/// Named, printable fields of a state, in a stable order.
#[must_use]
pub fn fields(state: &GameState) -> Vec<(String, String)> {
    let mut out = vec![
        ("booted".to_owned(), format!("{}", state.booted)),
        (
            "frame_counter".to_owned(),
            format!("{}", state.frame_counter),
        ),
        ("vblank".to_owned(), format!("{:?}", state.vblank)),
        (
            "controller.held".to_owned(),
            format!("{:?}", state.controller.held),
        ),
        (
            "controller.pressed".to_owned(),
            format!("{:?}", state.controller.pressed),
        ),
        (
            "controller.previous_sample".to_owned(),
            format!("{:?}", state.controller.previous_sample),
        ),
        ("scheduler".to_owned(), format!("{:?}", state.scheduler)),
    ];
    for (ActorId(slot), actor) in state.actors.iter() {
        out.push((format!("actors[{slot}]"), format!("{actor:?}")));
    }
    out
}

/// Field-level differences, or an empty list when the states are equal.
#[must_use]
pub fn diff(oracle: &GameState, engine: &GameState) -> Vec<FieldDiff> {
    if oracle == engine {
        return Vec::new();
    }
    let engine_fields = fields(engine);
    fields(oracle)
        .into_iter()
        .zip(engine_fields)
        .filter(|(o, e)| o.1 != e.1)
        .map(|((field, oracle), (_, engine))| FieldDiff {
            field,
            oracle,
            engine,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use z3_core::WRAM_SIZE;
    use z3_engine::Button;

    #[test]
    fn legacy_button_bytes_round_trip_and_name_the_right_buttons() {
        for bits in 0..=u16::MAX {
            let buttons = Buttons::from_bits(bits);
            let (high, low) = buttons_to_legacy(buttons);
            assert_eq!(buttons_from_legacy(high, low), buttons);
        }
        // Original layout: high byte B Y Select Start Up Down Left Right,
        // low byte A X L R in its upper nibble.
        assert_eq!(buttons_from_legacy(0x80, 0), Button::B.into());
        assert_eq!(buttons_from_legacy(0x08, 0), Button::Up.into());
        assert_eq!(buttons_from_legacy(0x01, 0), Button::Right.into());
        assert_eq!(buttons_from_legacy(0, 0x80), Button::A.into());
        assert_eq!(buttons_from_legacy(0, 0x10), Button::R.into());
    }

    #[test]
    fn host_input_bits_and_legacy_reads_agree_with_the_translated_joypad_reader() {
        for bits in [1u16, 1 << 4, 1 << 8, 1 << 11, 0x0fff] {
            let mut wram = vec![0u8; WRAM_SIZE].into_boxed_slice();
            let wram: &mut [u8; WRAM_SIZE] = (&mut *wram).try_into().unwrap();
            let mut ram = Ram::new(wram);
            z3_game::nmi::read_joypads(&mut ram, bits);
            let state = import(&ram);
            assert_eq!(state.controller.held, Buttons::from_bits(bits));
            assert_eq!(state.controller.pressed, Buttons::from_bits(bits));
        }
    }

    #[test]
    fn sprite_slots_import_positions_with_fractions_and_signed_velocities() {
        let mut wram = vec![0u8; WRAM_SIZE].into_boxed_slice();
        let wram: &mut [u8; WRAM_SIZE] = (&mut *wram).try_into().unwrap();
        let mut ram = Ram::new(wram);
        ram.set_sprite_x(5, 0x1234);
        ram.set_sprite_subpixel_x(5, 0x80);
        ram.set_sprite_velocity_x(5, 0xff);
        ram.set_sprite_state(5, 9);
        let state = import(&ram);
        let actor = state.actors.get(ActorId(5)).unwrap();
        assert_eq!((actor.x.pixels(), actor.x.fraction()), (0x1234, 0x80));
        assert_eq!(actor.velocity_x, Velocity(-1));
        assert_eq!(actor.lifecycle, Lifecycle::Active);
    }
}
