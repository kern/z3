//! Top-level deterministic runtime control translated from `zelda_rtl.c`.

use crate::mapping::{OriginalImage, OriginalPlace};
use z3_engine::drawing::screen::{MAP_MODE_ZOOMS1, MAP_MODE_ZOOMS2, Margins};
use z3_engine::fields::{self as at, Field};
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::turn::{Schedule, TurnSteps, possible_buttons, run_steps};
mod recorder;
pub use crate::console::snapshot::{LEGACY_SNAPSHOT_LEN, LegacySnapshotError};
use crate::console::snapshot::{Snapshot, SnapshotMut, SnapshotRegion, SnapshotTemplate};
use crate::memory::{CanonicalState, SAVE_FILE_SIZE};
pub use recorder::{ReplayError, StateFileError, StateRecorder};
use z3_snes::saveload::SaveLoadError;
use z3_snes::{
    dma::{Dma, DmaChannel},
    ppu::{Ppu, RENDER_HEIGHT_240, RENDER_MODE7_4X},
};

const HDMA_TABLE_LEN: usize = 224 * 2;

pub fn hdma_setup(
    dma: &mut Dma,
    address6: u32,
    address7: u32,
    transfer_unit: u8,
    register6: u8,
    register7: u8,
    indirect_bank: u8,
) {
    fn configure(
        dma: &mut Dma,
        base: u16,
        address: u32,
        transfer_unit: u8,
        register: u8,
        indirect_bank: u8,
    ) {
        dma.write_register(base, transfer_unit);
        dma.write_register(base + 1, register);
        dma.write_register(base + 2, address as u8);
        dma.write_register(base + 3, (address >> 8) as u8);
        dma.write_register(base + 4, (address >> 16) as u8);
        dma.write_register(base + 7, indirect_bank);
    }
    if address6 != 0 {
        configure(dma, 0x60, address6, transfer_unit, register6, indirect_bank);
    }
    configure(dma, 0x70, address7, transfer_unit, register7, indirect_bank);
}

/// Owned native machine state corresponding to `ZeldaEnv` plus `g_ram`.
/// VRAM has one source of truth in the PPU; canonical exports copy it in the
/// same little-endian order as the C oracle process.
#[derive(Debug)]
pub struct NativeRuntime {
    pub memory: GameState,
    pub sram: Box<[u8; SAVE_FILE_SIZE]>,
    pub dma: Dma,
    pub ppu: Ppu,
    pub audio: crate::console::audio::AudioRuntime,
    pub recorder: StateRecorder,
    pub wanted_features: u32,
    pub debug_frame_counter: u32,
    legacy_snapshot_template: SnapshotTemplate,
}

impl Default for NativeRuntime {
    fn default() -> Self {
        Self {
            memory: GameState::default(),
            sram: Box::new([0; SAVE_FILE_SIZE]),
            dma: Dma::new(),
            ppu: Ppu::new(),
            audio: crate::console::audio::AudioRuntime::default(),
            recorder: StateRecorder::default(),
            wanted_features: 0,
            debug_frame_counter: 0,
            legacy_snapshot_template: SnapshotTemplate::default(),
        }
    }
}

impl NativeRuntime {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A new runtime for the given adventure. Resets keep it.
    #[must_use]
    pub fn for_quest(quest: z3_engine::quest::ActiveQuest) -> Self {
        Self {
            memory: GameState::filled_for(quest, 0),
            ..Self::default()
        }
    }

    /// A copy that goes on independently, without music files and without the
    /// history of a loaded save state. It reads the same recording.
    #[must_use]
    pub fn fork(&self) -> Self {
        Self {
            memory: self.memory.clone(),
            sram: self.sram.clone(),
            dma: self.dma.clone(),
            ppu: self.ppu.clone(),
            audio: self.audio.fork(),
            recorder: self.recorder.clone(),
            wanted_features: self.wanted_features,
            debug_frame_counter: self.debug_frame_counter,
            legacy_snapshot_template: SnapshotTemplate::default(),
        }
    }

    pub fn reset(&mut self, preserve_sram: bool) {
        let mut game = Game::new(&mut self.memory);
        reset_runtime(
            &mut game,
            &mut self.sram,
            &mut self.dma,
            &mut self.ppu,
            &mut self.audio,
            preserve_sram,
        );
    }

    /// Host-facing frame entry corresponding to `ZeldaRunFrame`: normalizes
    /// impossible input pairs, records/replays input and deterministic patches,
    /// selects the game/poly schedule, advances the core, then queues APU state.
    pub fn run_frame(
        &mut self,
        hooks: &mut impl TurnSteps,
        input: u16,
    ) -> Result<bool, ReplayError> {
        let (input, replaying) = self.begin_frame(input)?;
        let mut game = Game::new(&mut self.memory);
        let schedule = Schedule::next(&mut game);
        run_steps(&mut game, hooks, input, schedule);
        self.audio.push_apu_state();
        Ok(replaying)
    }

    /// Records the input and patches of a frame, or replays them.
    pub(crate) fn begin_frame(&mut self, input: u16) -> Result<(u16, bool), ReplayError> {
        self.debug_frame_counter = self.debug_frame_counter.wrapping_add(1);
        let mut game = Game::new(&mut self.memory);
        if self.recorder.is_replaying() {
            return Ok((self.recorder.read_next_replay_state(&mut game)?, true));
        }
        let input = possible_buttons(input);
        self.recorder.record(input);
        let music_playing = u8::from(self.audio.is_music_playing());
        if music_playing != game.settings().song_is_playing {
            game.settings_mut().song_is_playing = music_playing;
            self.recorder
                .record_patch(at::MUSIC_PLAYING.address() as u32, &[music_playing]);
        }
        if game.motion().tiles != 0 {
            if game.settings().bugs_fixed < 1 {
                game.settings_mut().bugs_fixed = 1;
                self.recorder
                    .record_patch(at::BUGS_FIXED.address() as u32, &[1]);
            }
            if game.settings().features != self.wanted_features {
                game.settings_mut().features = self.wanted_features;
                self.recorder.record_patch(
                    at::ENHANCED_FEATURES.address() as u32,
                    &self.wanted_features.to_le_bytes(),
                );
            }
        }
        Ok((input, false))
    }

    pub fn draw(&mut self, pitch: usize, render_flags: u8, dummy_nmitimen_write: impl FnMut(u8)) {
        draw_ppu_frame(
            &mut Game::new(&mut self.memory),
            &mut self.dma,
            &mut self.ppu,
            pitch,
            render_flags,
            dummy_nmitimen_write,
        );
    }

    /// The state compared with C. Panics if code bypassed a Rust-owned domain,
    /// because the exported image alone could not show that.
    #[must_use]
    pub fn canonical_state(&self) -> CanonicalState {
        if let Err(error) = self.memory.check_vacated() {
            panic!("{error}");
        }
        CanonicalState {
            wram: self.memory.to_image(),
            sram: self.sram.clone(),
            vram: Box::new(self.ppu.vram),
        }
    }

    pub fn import_canonical_state(&mut self, state: &CanonicalState) {
        self.memory.load_image(&state.wram);
        self.sram.copy_from_slice(state.sram.as_slice());
        self.ppu.vram.copy_from_slice(state.vram.as_slice());
    }

    /// Implements the exact transfer order of C `InternalSaveLoad`. On load,
    /// opaque historical compatibility regions are retained as the template
    /// for the next save; on save, live fields are overlaid on that template.
    pub fn internal_save_load(
        &mut self,
        snapshot: &mut [u8],
        loading: bool,
    ) -> Result<(), LegacySnapshotError> {
        if loading {
            self.load_snapshot(snapshot)
        } else {
            self.write_snapshot(snapshot)
        }
    }

    fn write_snapshot(&mut self, bytes: &mut [u8]) -> Result<(), LegacySnapshotError> {
        let mut snapshot = SnapshotMut::parse(bytes)?;
        self.legacy_snapshot_template.restore_into(&mut snapshot);
        snapshot
            .region_mut(SnapshotRegion::SpcRam)
            .copy_from_slice(self.audio.player.ram.as_slice());
        self.audio
            .player
            .dsp
            .write_save_block(snapshot.region_mut(SnapshotRegion::Dsp))
            .map_err(SaveLoadError::from)?;
        self.dma
            .write_save_block(snapshot.region_mut(SnapshotRegion::Dma))?;
        self.ppu
            .write_save_block(snapshot.region_mut(SnapshotRegion::Ppu))?;
        snapshot
            .region_mut(SnapshotRegion::Sram)
            .copy_from_slice(self.sram.as_slice());
        snapshot
            .region_mut(SnapshotRegion::Wram)
            .copy_from_slice(self.memory.to_image().as_slice());
        Ok(())
    }

    /// Install live regions in C transfer order. The borrowed input remains
    /// immutable; opaque bytes are captured only after every device loads.
    fn load_snapshot(&mut self, bytes: &[u8]) -> Result<(), LegacySnapshotError> {
        let snapshot = Snapshot::parse(bytes)?;
        self.audio.player.ram.copy_from_slice(snapshot.spc_ram());
        self.audio
            .player
            .dsp
            .read_save_block(snapshot.region(SnapshotRegion::Dsp))
            .map_err(SaveLoadError::from)?;
        self.dma
            .read_save_block(snapshot.region(SnapshotRegion::Dma))?;
        self.ppu
            .read_save_block(snapshot.region(SnapshotRegion::Ppu))?;
        self.sram.copy_from_slice(snapshot.sram());
        self.memory.load_image(snapshot.memory());
        self.legacy_snapshot_template.capture(snapshot);
        Ok(())
    }

    /// C `LoadSnesState`: restore every serialized device, repair the moved
    /// HDMA table, then reconstruct translated SPC state from its RAM image.
    pub fn load_snes_state(&mut self, snapshot: &[u8]) -> Result<(), LegacySnapshotError> {
        let (snapshot, beyond) = match snapshot.split_at_checked(LEGACY_SNAPSHOT_LEN) {
            Some(parts) if self.memory.may_go_beyond() => parts,
            _ => (snapshot, &[][..]),
        };
        self.load_snapshot(snapshot)?;
        self.memory.import_beyond(beyond);
        self.memory
            .copy_field(at::RASTER_LINES_EARLY, HDMA_TABLE_LEN, at::RASTER_LINES);
        self.audio.restore_music_after_load(false);
        if let Some(path_prefix) = self.audio.msu_path_prefix.clone() {
            let area = self.memory.area().region.to_le_bytes()[0];
            let entrance = u16::from(self.memory.area().entrance.to_le_bytes()[0]);
            let _ = self.audio.restore_msu_from_memory_from_files(
                &self.memory,
                area,
                entrance,
                path_prefix,
            );
        }
        Ok(())
    }

    /// C `SaveSnesState`: place the relocated HDMA table and translated SPC
    /// variables in their compatibility locations before serializing.
    pub fn save_snes_state(&mut self) -> Result<Vec<u8>, LegacySnapshotError> {
        self.memory
            .copy_field(at::RASTER_LINES, HDMA_TABLE_LEN, at::RASTER_LINES_EARLY);
        self.audio
            .zelda_save_music_state_to_ram_locked(&mut self.memory);
        let mut snapshot = vec![0; LEGACY_SNAPSHOT_LEN];
        self.write_snapshot(&mut snapshot)?;
        // Nothing is added unless the quest has more than C had.
        snapshot.extend(self.memory.export_beyond());
        Ok(snapshot)
    }
}

/// Resets the native machine components in the same order as `ZeldaReset`.
/// PPU reset owns VRAM clearing, while WRAM and optional SRAM clearing happen
/// explicitly here.
pub fn reset_runtime(
    game: &mut Game<'_>,
    sram: &mut [u8; 0x2000],
    dma: &mut Dma,
    ppu: &mut Ppu,
    audio: &mut crate::console::audio::AudioRuntime,
    preserve_sram: bool,
) {
    dma.reset();
    ppu.reset();
    let quest = game.memory().active_quest();
    *game.bytes_mut() = GameState::filled_for(quest, 0);
    if !preserve_sram {
        sram.fill(0);
    }
    audio.restore_music_after_load(true);
}

const B_ADDRESS_OFFSETS: [[u8; 4]; 8] = [
    [0, 0, 0, 0],
    [0, 1, 0, 1],
    [0, 0, 0, 0],
    [0, 0, 1, 1],
    [0, 1, 2, 3],
    [0, 1, 0, 1],
    [0, 0, 0, 0],
    [0, 0, 1, 1],
];
const TRANSFER_LENGTH: [usize; 8] = [1, 2, 2, 4, 4, 4, 2, 4];
const SPOTLIGHT_INDIRECT_HDMA: [u8; 7] = [0xf8, 0, 0x1b, 0xf8, 0xf0, 0x1b, 0];
const MAP_MODE_HDMA0: [u8; 7] = [0xf0, 0x27, 0xdd, 0xf0, 7, 0xde, 0];
const MAP_MODE_HDMA1: [u8; 7] = [0xf0, 0xe7, 0xde, 0xf0, 0xc7, 0xdf, 0];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SimpleHdma {
    table: Option<u32>,
    indirect: Option<u32>,
    repeat_count: u8,
    mode: u8,
    ppu_address: u8,
    indirect_bank: u8,
}

impl SimpleHdma {
    #[must_use]
    pub fn from_channel(channel: &DmaChannel) -> Self {
        if !channel.hdma_active {
            return Self::default();
        }
        Self {
            table: Some(u32::from(channel.a_address) | u32::from(channel.a_bank) << 16),
            indirect: None,
            repeat_count: 0,
            mode: channel.mode | u8::from(channel.indirect) << 6,
            ppu_address: channel.b_address,
            indirect_bank: channel.indirect_bank,
        }
    }

    pub fn do_line(&mut self, game: &Game<'_>, ppu: &mut Ppu) {
        let Some(mut table) = self.table else {
            return;
        };
        let mut transfer = false;
        if self.repeat_count & 0x7f == 0 {
            self.repeat_count = hdma_read(game, table);
            table = table.wrapping_add(1);
            if self.repeat_count == 0 {
                self.table = None;
                return;
            }
            if self.mode & 0x40 != 0 {
                let low = hdma_read(game, table);
                let high = hdma_read(game, table.wrapping_add(1));
                self.indirect = Some(resolve_hdma_pointer(
                    u32::from(self.indirect_bank) << 16 | u32::from(low) | u32::from(high) << 8,
                ));
                table = table.wrapping_add(2);
            }
            transfer = true;
        }
        if transfer || self.repeat_count & 0x80 != 0 {
            let mode = usize::from(self.mode & 7);
            for &register_offset in B_ADDRESS_OFFSETS[mode].iter().take(TRANSFER_LENGTH[mode]) {
                let source = if self.mode & 0x40 != 0 {
                    let source = self.indirect.expect("indirect HDMA pointer");
                    self.indirect = Some(source.wrapping_add(1));
                    source
                } else {
                    let source = table;
                    table = table.wrapping_add(1);
                    source
                };
                let register = self.ppu_address.wrapping_add(register_offset);
                ppu.write(register, hdma_read(game, source));
            }
        }
        self.table = Some(table);
        self.repeat_count = self.repeat_count.wrapping_sub(1);
    }
}

fn static_byte(base: u32, address: u32, bytes: &[u8]) -> Option<u8> {
    let offset = address.checked_sub(base)? as usize;
    bytes.get(offset).copied()
}

fn zoom_byte(address: u32, base: u32, values: &[u16]) -> Option<u8> {
    let offset = address.checked_sub(base)? as usize;
    let value = *values.get(offset / 2)?;
    Some(if offset & 1 == 0 {
        value as u8
    } else {
        (value >> 8) as u8
    })
}

fn resolve_hdma_pointer(address: u32) -> u32 {
    match address {
        0x0a_dd27 => 0x0100_0000,
        0x0a_de07 => 0x0100_00e0,
        0x0a_dee7 => 0x0110_0000,
        0x0a_dfc7 => 0x0110_00e0,
        _ => address,
    }
}

fn hdma_read(game: &Game<'_>, address: u32) -> u8 {
    if (0x0100_0000..0x0100_01e0).contains(&address) {
        return zoom_byte(address, 0x0100_0000, &MAP_MODE_ZOOMS1)
            .expect("mode-7 zoom table 1 byte");
    }
    if (0x0110_0000..0x0110_01e0).contains(&address) {
        return zoom_byte(address, 0x0110_0000, &MAP_MODE_ZOOMS2)
            .expect("mode-7 zoom table 2 byte");
    }
    crate::console::console_screen::LINE_TABLES
        .iter()
        .find_map(|&(start, table)| static_byte(start, address, table))
        .or_else(|| static_byte(0x00_f2fb, address, &SPOTLIGHT_INDIRECT_HDMA))
        .or_else(|| static_byte(0x0a_bdcf, address, &MAP_MODE_HDMA0))
        .or_else(|| static_byte(0x0a_bdd6, address, &MAP_MODE_HDMA1))
        .unwrap_or_else(|| {
            let low = address & 0xffff;
            let translated = if (0x1b00..0x1ce0).contains(&low) {
                at::RASTER_LINES + (low as usize - 0x1b00)
            } else {
                Field::original(low as usize)
            };
            game.get_u8(translated)
        })
}

fn configure_ppu_side_space(game: &Game<'_>, ppu: &mut Ppu) {
    let side = usize::from(ppu.extra_left_right);
    let shown = Margins::shown(game, Margins::new(side, side, 16));
    ppu.set_extra_side_space(shown.left, shown.right, shown.bottom);
}

pub fn draw_ppu_frame(
    game: &mut Game<'_>,
    dma: &mut Dma,
    ppu: &mut Ppu,
    pitch: usize,
    render_flags: u8,
    mut dummy_nmitimen_write: impl FnMut(u8),
) {
    let height = if render_flags & RENDER_HEIGHT_240 != 0 {
        240
    } else {
        224
    };
    ppu.begin_drawing(pitch, height, render_flags);
    dma.start_dma(game.display().raster_effects, true);
    let mut channels = [
        SimpleHdma::from_channel(&dma.channels[6]),
        SimpleHdma::from_channel(&dma.channels[7]),
    ];

    if render_flags & RENDER_MODE7_4X != 0 && ppu.mode == 7 {
        let source = u32::from(dma.channels[6].a_address) | u32::from(dma.channels[6].a_bank) << 16;
        let (low, high) = match source {
            0x0a_bdcf => (
                i32::from(MAP_MODE_ZOOMS1[0]),
                i32::from(MAP_MODE_ZOOMS1[223]),
            ),
            0x0a_bdd6 => (
                i32::from(MAP_MODE_ZOOMS2[0]),
                i32::from(MAP_MODE_ZOOMS2[223]),
            ),
            0x0a_bddd => (
                i32::from(game.display().lines[0]),
                i32::from(game.display().lines[223]),
            ),
            _ => (0, 0),
        };
        ppu.set_mode7_perspective_correction(low, high);
    }
    if ppu.extra_left_right != 0 || render_flags & RENDER_HEIGHT_240 != 0 {
        configure_ppu_side_space(game, ppu);
    }

    for line in 0..=height {
        if line == 128 && game.display().split_line_flag != 0 {
            let scroll = game.camera().text_x_below;
            ppu.write(0x11, scroll as u8);
            ppu.write(0x11, (scroll >> 8) as u8);
            ppu.write(0x12, 0);
            ppu.write(0x12, 0);
            if game.display().split_line_flag & 0x80 != 0 {
                game.display_mut().split_line_flag = 0;
                dummy_nmitimen_write(0x81);
            }
        }
        ppu.run_line(line);
        channels[0].do_line(game, ppu);
        channels[1].do_line(game, ppu);
    }
}

pub struct MultiPatch<'a> {
    recorder: &'a mut StateRecorder,
    start: u32,
    values: Vec<u8>,
}

impl<'a> MultiPatch<'a> {
    pub fn new(recorder: &'a mut StateRecorder) -> Self {
        Self {
            recorder,
            start: 0,
            values: Vec::with_capacity(256),
        }
    }

    pub fn patch(&mut self, game: &mut Game<'_>, field: Field, value: u8) {
        let address = field.address() as u32;
        if self.values.len() >= 256 || address != self.start + self.values.len() as u32 {
            self.commit();
            self.start = address;
        }
        self.values.push(value);
        game.set_u8(field, value);
    }

    pub fn commit(&mut self) {
        if !self.values.is_empty() {
            self.recorder.record_patch(self.start, &self.values);
            self.values.clear();
        }
    }
}

impl Drop for MultiPatch<'_> {
    fn drop(&mut self) {
        self.commit();
    }
}

pub fn apply_patch_command(
    game: &mut Game<'_>,
    recorder: &mut StateRecorder,
    command: char,
    current_snapshot: &[u8],
) {
    if command == 'k' {
        recorder.clear_key_log(current_snapshot);
        return;
    }
    if command == 'l' {
        recorder.stop_replay();
        return;
    }
    let mut patch = MultiPatch::new(recorder);
    match command {
        'w' => {
            patch.patch(game, at::LINK_HEARTS_FILLER, 80);
            patch.patch(game, at::LINK_MAGIC_FILLER, 80);
        }
        'W' => {
            patch.patch(game, at::LINK_BOMB_FILLER, 10);
            patch.patch(game, at::LINK_ARROW_FILLER, 10);
            let rupees = game.pack().money.wrapping_add(100);
            patch.patch(game, at::LINK_RUPEES_GOAL, rupees as u8);
            patch.patch(game, at::LINK_RUPEES_GOAL + 0x1, (rupees >> 8) as u8);
        }
        'o' => patch.patch(game, at::LINK_NUM_KEYS, 1),
        'E' => {
            let value = game.hero().walks_through_walls ^ 1;
            patch.patch(game, at::CHEATWALKTHROUGHWALLS, value);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapping::OriginalImage;

    #[derive(Default)]
    struct Hooks(Vec<&'static str>);
    impl TurnSteps for Hooks {
        fn initialize(&mut self, game: &mut Game<'_>) {
            self.0.push("init");
            game.motion_mut().tiles = 1;
        }
        fn turn_solids(&mut self, _: &mut Game<'_>) {
            self.0.push("poly");
        }
        fn run_module(&mut self, _: &mut Game<'_>) {
            self.0.push("game");
        }
        fn prepare_characters(&mut self, _: &mut Game<'_>) {
            self.0.push("sprites");
        }
        fn finish(&mut self, _: &mut Game<'_>, _: u16) {
            self.0.push("nmi");
        }
    }

    #[test]
    fn reset_clears_wram_and_optionally_preserves_sram() {
        let mut bytes = GameState::filled(0xa5);
        let mut sram = [0x5a; 0x2000];
        let mut dma = Dma::new();
        let mut ppu = Ppu::new();
        let mut audio = crate::console::audio::AudioRuntime::default();
        let mut game = Game::new(&mut bytes);
        reset_runtime(&mut game, &mut sram, &mut dma, &mut ppu, &mut audio, true);
        assert!(game.memory().to_image().iter().all(|&byte| byte == 0));
        assert!(sram.iter().all(|&byte| byte == 0x5a));

        at::put_low(1, &mut game.work_mut().first);
        reset_runtime(&mut game, &mut sram, &mut dma, &mut ppu, &mut audio, false);
        assert!(sram.iter().all(|&byte| byte == 0));
    }

    #[test]
    fn owned_runtime_exports_and_imports_the_canonical_oracle_regions() {
        let mut machine = NativeRuntime::new();
        machine.memory.legacy_write(3, 0x11);
        machine.sram[4] = 0x22;
        machine.ppu.vram[5] = 0x4433;
        let state = machine.canonical_state();
        assert_eq!(state.wram[3], 0x11);
        assert_eq!(state.sram[4], 0x22);
        assert_eq!(state.vram[5], 0x4433);

        machine.memory = GameState::default();
        machine.sram.fill(0);
        machine.ppu.vram.fill(0);
        machine.import_canonical_state(&state);
        assert_eq!(machine.canonical_state(), state);
    }

    #[test]
    fn host_frame_entry_records_feature_patches_runs_core_and_queues_audio() {
        let mut machine = NativeRuntime::new();
        machine
            .memory
            .legacy_write(at::ANIMATED_TILE_DATA_SRC.address(), 1);
        machine.wanted_features = 0x7856_3412;
        let mut hooks = Hooks::default();
        assert_eq!(machine.run_frame(&mut hooks, 0x0031), Ok(false));
        assert_eq!(hooks.0, ["game", "sprites", "nmi"]);
        assert_eq!(machine.memory.legacy_read(at::BUGS_FIXED.address()), 1);
        assert_eq!(
            u32::from_le_bytes(
                machine
                    .memory
                    .legacy_bytes(
                        at::ENHANCED_FEATURES.address()..(at::ENHANCED_FEATURES + 4).address()
                    )
                    .try_into()
                    .unwrap()
            ),
            0x7856_3412
        );
        assert_eq!(machine.audio.queue.queued(), 1);
        // Up+down normalized away, leaving only bit zero.
        assert_eq!(machine.recorder.last_inputs(), 1);
    }

    #[test]
    fn run_mask_and_frame_order_match_both_poly_schedulers() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.solid_mut().is_shown = 1;
        game.solid_mut().resume_point = 0x1234;
        let schedule = |game, solids| Schedule { game, solids };
        assert_eq!(Schedule::next(&mut game), schedule(false, true));
        game.settings_mut().bugs_fixed = 1;
        game.solid_mut().time = 250;
        game.display_mut().split_line = 10;
        let both = Schedule::next(&mut game);
        assert_eq!(both, schedule(true, true));
        let mut hooks = Hooks::default();
        run_steps(&mut game, &mut hooks, 0x1234, both);
        assert_eq!(hooks.0, ["init", "poly", "game", "sprites", "nmi"]);
        assert_eq!(game.scene().frame, 1);
        assert_eq!(game.get_u8(at::CEL_BUF + 1), 0xf0);
    }

    #[test]
    fn opposite_directions_cancel_as_pairs() {
        assert_eq!(possible_buttons(0xf0), 0);
        assert_eq!(possible_buttons(0x31), 1);
        assert_eq!(possible_buttons(0xc2), 2);
    }

    #[test]
    fn multi_patch_groups_only_contiguous_runs_up_to_256_bytes() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        let mut recorder = StateRecorder::default();
        {
            let mut patch = MultiPatch::new(&mut recorder);
            patch.patch(&mut game, at::Field::original(0x100), 7);
            patch.patch(&mut game, at::Field::original(0x101), 8);
            patch.patch(&mut game, at::Field::original(0x200), 9);
        }
        assert_eq!(game.drawing().hero_picture.to_le_bytes(), [7, 8]);
        assert_eq!(game.area().load_step, 9);
        assert_eq!(recorder.log(), [0xc4, 1, 0, 7, 8, 0xc0, 2, 0, 9]);
    }

    #[test]
    fn patch_commands_preserve_c_addresses_widths_and_wrapping() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.pack_mut().money = 0xfff0;
        let mut recorder = StateRecorder::default();
        apply_patch_command(&mut game, &mut recorder, 'W', &[]);
        assert_eq!(
            (game.pack().bomb_refill, game.pack().arrow_refill),
            (10, 10)
        );
        assert_eq!(game.pack().money, 0x0054);
        apply_patch_command(&mut game, &mut recorder, 'E', &[]);
        assert_eq!(game.hero().walks_through_walls, 1);
        apply_patch_command(&mut game, &mut recorder, 'E', &[]);
        assert_eq!(game.hero().walks_through_walls, 0);
    }

    #[test]
    fn simple_hdma_runs_direct_and_relocated_indirect_tables() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        let mut ppu = Ppu::new();
        let mut channel = DmaChannel {
            a_address: 0x600,
            a_bank: 0,
            b_address: 0,
            mode: 0,
            indirect: false,
            hdma_active: true,
            ..DmaChannel::default()
        };
        game.set_u8(at::ROOM_BOUNDS_Y, 1);
        game.set_u8(at::ROOM_BOUNDS_Y + 0x1, 0x0f);
        game.set_u8(at::ROOM_BOUNDS_Y + 0x2, 0);
        let mut hdma = SimpleHdma::from_channel(&channel);
        hdma.do_line(&game, &mut ppu);
        assert_eq!(ppu.brightness, 0x0f);
        hdma.do_line(&game, &mut ppu);
        assert_eq!(hdma.table, None);

        channel.indirect = true;
        game.set_u8(at::ROOM_BOUNDS_Y, 1);
        game.set_u16(at::ROOM_BOUNDS_Y + 0x1, 0x1b00);
        game.set_u8(at::ROOM_BOUNDS_Y + 0x3, 0);
        game.set_u8(at::RASTER_LINES, 7);
        let mut hdma = SimpleHdma::from_channel(&channel);
        hdma.do_line(&game, &mut ppu);
        assert_eq!(ppu.brightness, 7);
    }

    #[test]
    fn hdma_setup_writes_exact_channel_six_and_seven_register_fields() {
        let mut dma = Dma::new();
        hdma_setup(&mut dma, 0x0a_bdcf, 0x02_c80c, 0x42, 0x1b, 0x1c, 0x7e);
        assert_eq!(dma.channels[6].mode, 2);
        assert!(dma.channels[6].indirect);
        assert_eq!(dma.channels[6].b_address, 0x1b);
        assert_eq!(dma.channels[6].a_address, 0xbdcf);
        assert_eq!(dma.channels[6].a_bank, 0x0a);
        assert_eq!(dma.channels[6].indirect_bank, 0x7e);
        assert_eq!(dma.channels[7].b_address, 0x1c);
        assert_eq!(dma.channels[7].a_address, 0xc80c);
        assert_eq!(dma.channels[7].a_bank, 0x02);
    }

    #[test]
    fn ppu_frame_runs_irq_split_and_native_height() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.display_mut().split_line_flag = 0x80;
        game.camera_mut().text_x_below = 0x1234;
        let mut dma = Dma::new();
        let mut ppu = Ppu::new();
        let mut nmitimen = Vec::new();
        draw_ppu_frame(&mut game, &mut dma, &mut ppu, 256 * 4, 0, |value| {
            nmitimen.push(value)
        });
        assert_eq!(ppu.pixels().len(), 256 * 4 * 224);
        assert_eq!(game.display().split_line_flag, 0);
        assert_eq!(nmitimen, [0x81]);
    }

    #[test]
    fn legacy_snapshot_rejects_wrong_length() {
        let mut runtime = NativeRuntime::new();
        assert!(matches!(
            runtime.load_snes_state(&[0; 3]),
            Err(LegacySnapshotError::WrongLength(3))
        ));
    }

    #[test]
    fn save_and_load_restore_every_live_legacy_device_region() {
        let mut runtime = NativeRuntime::new();
        runtime.memory.legacy_write(0x1234, 0x12);
        runtime
            .memory
            .legacy_write((at::RASTER_LINES + 7).address(), 0x34);
        runtime.sram[0x456] = 0x56;
        runtime.audio.player.ram[0x5678] = 0x78;
        runtime.audio.player.dsp.channels[2].pitch = 0x2345;
        runtime.dma.channels[3].table_address = 0x3456;
        runtime.ppu.vram[0x4567] = 0x4567;
        runtime.ppu.cgram[17] = 0x5678;
        runtime.ppu.bg_layer[1].tilemap_address = 0x6789;
        let saved = runtime.save_snes_state().unwrap();

        runtime.memory = GameState::default();
        runtime.sram.fill(0);
        runtime.audio.player.ram.fill(0);
        runtime.audio.player.dsp.reset();
        runtime.dma.reset();
        runtime.ppu.reset();
        runtime.load_snes_state(&saved).unwrap();

        assert_eq!(runtime.memory.legacy_read(0x1234), 0x12);
        assert_eq!(
            runtime.memory.legacy_read((at::RASTER_LINES + 7).address()),
            0x34
        );
        assert_eq!(runtime.sram[0x456], 0x56);
        assert_eq!(runtime.audio.player.ram[0x5678], 0x78);
        assert_eq!(runtime.audio.player.dsp.channels[2].pitch, 0x2345);
        assert_eq!(runtime.dma.channels[3].table_address, 0x3456);
        assert_eq!(runtime.ppu.vram[0x4567], 0x4567);
        assert_eq!(runtime.ppu.cgram[17], 0x5678);
        assert_eq!(runtime.ppu.bg_layer[1].tilemap_address, 0x6789);
        assert_eq!(runtime.save_snes_state().unwrap(), saved);
    }
}
