//! An oracle that needs no game assets.
//!
//! It runs the real legacy frame loop: input normalization, the scheduler,
//! power-on initialization, the frame counter, the vblank latch and the real
//! NMI routine with its controller read. Only the gameplay modules and the 3D
//! renderer are replaced, by randomized stand-ins that write the same fields
//! the real modules are known to write:
//!
//! - the frame counter is reset (overworld transitions do this);
//! - held and pressed buttons are overridden or consumed (auto-walk, menus);
//! - the vblank latch is forced to other values (dungeon transitions);
//! - the 3D renderer is switched on and off and its pacing changes;
//! - actors move with the real movement code, change state and kind;
//! - occasionally the machine is reset and boots again.
//!
//! This exercises every rule the engine owns today against legacy code,
//! including the interactions with unported writers, on every run of
//! `cargo test`. Whole-game comparison uses [`IntegratedOracle`] instead.
//!
//! [`IntegratedOracle`]: crate::integrated::IntegratedOracle

use z3_core::{SRAM_SIZE, WRAM_SIZE};
use z3_game::nmi::{NmiAssets, NmiAudio};
use z3_game::ram::Ram;
use z3_game::runtime::{
    FrameCheckpoint, FrameHooks, FrameObserver, ObservedFrameHooks, determine_run_what,
    normalize_inputs, run_frame_internal, startup_initialize_memory,
};
use z3_snes::ppu::Ppu;

use crate::lockstep::{Checkpoints, Oracle};
use crate::schema::layout;

/// Small deterministic generator (SplitMix64).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn byte(&mut self) -> u8 {
        self.next_u64() as u8
    }

    /// True with probability 1/`n`.
    pub fn one_in(&mut self, n: u64) -> bool {
        self.next_u64().is_multiple_of(n)
    }

    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

/// A deliberate defect, to prove the harness notices one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    None,
    /// The vblank routine sets an extra held button after reading input.
    ExtraHeldButton,
    /// The frame loop never runs the 3D renderer, whatever the scheduler says.
    SkipPoly,
}

struct NullAudio;

impl NmiAudio for NullAudio {
    fn is_bugged_music_track(&self, _: u8) -> bool {
        false
    }
    fn play_music_track(&mut self, _: &mut Ram<'_>, _: u8) {}
    fn read_apu_port(&mut self, _: u8) -> u8 {
        0
    }
    fn write_apu_port(&mut self, _: u8, _: u8) {}
}

/// Keeps the real NMI routine on paths that need no graphics assets.
fn quiet_uploads(ram: &mut Ram<'_>) {
    ram.write_u8(0x710, 1); // skip player graphics upload
    for address in [0x14, 0x16, 0x17, 0x18, 0x19, 0x12c] {
        ram.write_u8(address, 0); // stripes, uploads, music request
    }
    ram.write_u8(0x94, 9); // background mode 1 with BG3 priority, as gameplay sets
}

struct StandInHooks<'a> {
    sram: &'a mut [u8; SRAM_SIZE],
    ppu: &'a mut Ppu,
    rng: &'a mut Rng,
    fault: Fault,
    error: &'a mut Option<String>,
}

impl FrameHooks for StandInHooks<'_> {
    fn initialize(&mut self, ram: &mut Ram<'_>) {
        startup_initialize_memory(ram, self.sram);
        ram.write_u16(layout::BOOT_MARKER, 0xa680);
        ram.write_u16(0xae0, 0xb280);
        ram.write_u16(0xae2, 0xb2e0);
        quiet_uploads(ram);
    }

    fn run_poly_loop(&mut self, ram: &mut Ram<'_>) {
        let rng = &mut *self.rng;
        if rng.one_in(3) {
            let marker = if rng.one_in(2) { 0x1f31 } else { 0x1f2 };
            ram.write_u16(layout::POLY_RESUME_MARKER, marker);
        }
        if rng.one_in(20) {
            ram.write_u8(layout::POLY_ACTIVE, 0);
        }
    }

    fn module_main_routing(&mut self, ram: &mut Ram<'_>) {
        let rng = &mut *self.rng;
        if rng.one_in(40) {
            ram.write_u8(layout::FRAME_COUNTER, rng.byte());
        }
        if rng.one_in(10) {
            let held = ram.read_u8(layout::HELD.0);
            ram.write_u8(layout::HELD.0, held | 0x40);
        }
        if rng.one_in(10) {
            ram.write_u8(layout::PRESSED.0, rng.byte());
        }
        if rng.one_in(10) {
            let pressed = ram.read_u8(layout::PRESSED.1);
            ram.write_u8(layout::PRESSED.1, pressed & 0x7f);
        }
        if rng.one_in(25) {
            let forced = [0, 7, 0xff][rng.below(3) as usize];
            ram.write_u8(layout::VBLANK_LATCH, forced);
        }
        if rng.one_in(30) {
            ram.write_u8(layout::POLY_ACTIVE, u8::from(rng.one_in(2)));
        }
        if rng.one_in(30) {
            ram.write_u8(layout::POLY_RATE, rng.byte());
        }
        if rng.one_in(30) {
            ram.write_u16(
                layout::POLY_RESUME_MARKER,
                if rng.one_in(2) { 0x1f31 } else { 0 },
            );
        }
        for slot in 0..16 {
            if rng.one_in(8) {
                ram.set_sprite_velocity_x(slot, rng.byte());
                ram.set_sprite_velocity_y(slot, rng.byte());
                ram.set_sprite_velocity_z(slot, rng.byte());
            }
            if rng.one_in(50) {
                ram.set_sprite_state(slot, rng.byte() % 13);
                ram.set_sprite_kind(slot, rng.byte());
            }
            ram.move_sprite_z(slot);
            ram.move_sprite_x(slot);
            ram.move_sprite_y(slot);
        }
        if rng.one_in(2000) {
            ram.write_u16(layout::BOOT_MARKER, 0); // reset: boot again next frame
        } else {
            quiet_uploads(ram);
        }
    }

    fn prepare_sprites_for_nmi(&mut self, _: &mut Ram<'_>) {}

    fn interrupt_nmi(&mut self, ram: &mut Ram<'_>, input: u16) {
        let assets = NmiAssets {
            link_graphics: &[],
            bg_tilemaps: [&[]; 6],
            light_overworld_tilemap: &[],
        };
        if let Err(error) =
            z3_game::nmi::interrupt_nmi(ram, self.ppu, &assets, &mut NullAudio, input)
        {
            *self.error = Some(format!("NMI failed: {error}"));
        }
        if self.fault == Fault::ExtraHeldButton {
            let low = ram.read_u8(layout::HELD.1);
            ram.write_u8(layout::HELD.1, low | 0x40);
        }
    }
}

/// The legacy frame loop with randomized stand-in gameplay.
pub struct SyntheticOracle {
    wram: Box<[u8; WRAM_SIZE]>,
    sram: Box<[u8; SRAM_SIZE]>,
    ppu: Box<Ppu>,
    rng: Rng,
    pub fault: Fault,
}

impl SyntheticOracle {
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            wram: vec![0; WRAM_SIZE]
                .into_boxed_slice()
                .try_into()
                .expect("size"),
            sram: vec![0; SRAM_SIZE]
                .into_boxed_slice()
                .try_into()
                .expect("size"),
            ppu: Box::new(Ppu::new()),
            rng: Rng::new(seed),
            fault: Fault::None,
        }
    }
}

impl Oracle for SyntheticOracle {
    fn run_frame(&mut self, input: u16, checkpoints: &mut Checkpoints) -> Result<(), String> {
        let input = normalize_inputs(input);
        let mut ram = Ram::new(&mut self.wram);
        // Stand-in for the host's recording patches.
        if self.rng.one_in(200) {
            ram.write_u8(layout::COMPATIBILITY_LEVEL, (self.rng.byte() % 3).min(1));
        }
        checkpoints.frame_input(input);
        checkpoints.observe(FrameCheckpoint::Start, &ram);
        let rate = ram.read_u8(layout::POLY_RATE);
        let mut run_what = determine_run_what(&mut ram, rate);
        if self.fault == Fault::SkipPoly {
            run_what = 1;
        }
        let mut error = None;
        let mut hooks = ObservedFrameHooks {
            inner: StandInHooks {
                sram: &mut self.sram,
                ppu: &mut self.ppu,
                rng: &mut self.rng,
                fault: self.fault,
                error: &mut error,
            },
            observer: checkpoints,
        };
        run_frame_internal(&mut ram, &mut hooks, input, run_what);
        let ObservedFrameHooks { observer, .. } = hooks;
        observer.observe(FrameCheckpoint::End, &ram);
        error.map_or(Ok(()), Err)
    }
}
