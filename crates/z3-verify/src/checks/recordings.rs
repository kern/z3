//! Plays all recordings, whole, and compares every frame with C: the game's
//! memory, the picture, the sound and the state of the sound chip.
//!
//! What C has is kept as fingerprints, made once by `replay_fingerprints`. Each
//! recording is played in three ways:
//!
//! - in the original's size, on the console;
//! - as wide and high as C can show it, for every other recording, without its
//!   limit of characters on a line. Here `z3-play`, which has no part of the
//!   console, plays along and its picture is compared with C as well;
//! - with the state saved, compared and loaded again at regular frames.
//!
//! One thread plays; the pictures are drawn by all processors.

use std::error::Error;
use std::fs;
use std::iter;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use z3_engine::drawing::canvas::Canvas;
use z3_engine::fields::{self as at, Field};
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::menus::messaging::MessagingAssets;
use z3_engine::overworld::{OverworldAssets, area_tile};
use z3_engine::drawing::screen::{LayerMap, LineEffect, Margins, View};
use z3_engine::turn::Schedule;
use z3_game::assets::RuntimeAssets;
use z3_game::integration::NativeGameServices;
use z3_player::picture::{Painter, Picture};
use z3_player::player::Player;
use z3_player::sound::{Notes, SoundBook};
use z3_snes::dma::Dma;
use z3_snes::dsp::DSP_SAVE_BLOCK_LEN;
use z3_snes::ppu::{
    Ppu, RENDER_HEIGHT_240, RENDER_MODE7_4X, RENDER_NEW, RENDER_NO_SPRITE_LIMITS,
    RENDER_REGISTERS_ONLY,
};
use z3_synth::Synth;
use z3_verify::c_oracle::REPLAY_AUDIO_FRAMES;
use z3_verify::console::driver::run_integrated_core_frame;
use z3_verify::console::host::{SaveLoadKind, save_slot_path};
use z3_verify::console::runtime::{NativeRuntime, StateRecorder, draw_ppu_frame};
use z3_verify::console::snapshot::LEGACY_SNAPSHOT_LEN;
use z3_verify::fingerprint::{fingerprint, together};
use z3_verify::legacy_snapshot;
use z3_verify::mapping::OriginalImage;
use z3_verify::memory::WRAM_SIZE;

const RECORDINGS: u16 = 13;
/// One turn in so many is also drawn in a much larger picture.
const LARGE_EVERY: u32 = 32;
const LARGE: Margins = Margins {
    left: 400,
    right: 368,
    bottom: 256,
    top: 220,
};
const SAVE_EVERY: u32 = 500;
/// With `--quick`, one picture in so many is drawn. All else is compared.
const QUICK: u32 = 16;

/// What C has after a frame, in the order of `replay_fingerprints`.
#[derive(Clone, Copy)]
struct Expected {
    state: u64,
    picture: u64,
    sound: u64,
    sound_chip: u64,
    saved: u64,
}

const EXPECTED_SIZE: usize = 5 * 8;

impl Expected {
    fn read(bytes: &[u8; EXPECTED_SIZE]) -> Self {
        let part = |i: usize| u64::from_le_bytes(bytes.as_chunks().0[i]);
        Self {
            state: part(0),
            picture: part(1),
            sound: part(2),
            sound_chip: part(3),
            saved: part(4),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Way {
    Original,
    Wide,
    Saving,
}

impl Way {
    fn margins(self, recording: u16) -> Margins {
        if self == Self::Wide && recording.is_multiple_of(2) {
            Margins::new(96, 96, 16)
        } else {
            Margins::default()
        }
    }

    fn flags(self, recording: u16) -> u8 {
        if self != Self::Wide {
            return RENDER_NEW | RENDER_MODE7_4X;
        }
        let high = self.margins(recording).bottom > 0;
        RENDER_NEW | RENDER_NO_SPRITE_LIMITS | if high { RENDER_HEIGHT_240 } else { 0 }
    }

    fn save_every(self) -> u32 {
        if self == Self::Saving { SAVE_EVERY } else { 0 }
    }

    /// What `replay_fingerprints` is asked for.
    fn arguments(self, recording: u16, frames: u32) -> [u32; 6] {
        [
            u32::from(recording),
            frames,
            self.margins(recording).left as u32,
            u32::from(self.flags(recording)),
            self.save_every(),
            u32::from(self.exports_sound()),
        ]
    }

    /// The sound chip's variables are written into its memory after each frame,
    /// as saving a state does. The sound must not change.
    fn exports_sound(self) -> bool {
        self == Self::Wide
    }
}

struct Recording {
    number: u16,
    frames: u32,
    bytes: Vec<u8>,
}

fn recording(number: u16) -> Result<Recording, Box<dyn Error + Send + Sync>> {
    let quest = &z3_game::original_quest::OriginalQuest;
    let path = save_slot_path(quest, SaveLoadKind::Replay, 255 + number).ok_or("no recording")?;
    let bytes = fs::read(&path)?;
    let frames = legacy_snapshot::parse(&bytes)
        .map_err(|error| error.to_string())?
        .header
        .total_frames;
    Ok(Recording {
        number,
        frames,
        bytes,
    })
}

/// Where C's answers are kept, by everything they depend on.
struct Answers {
    program: PathBuf,
    assets: PathBuf,
    folder: PathBuf,
    made_from: u64,
}

impl Answers {
    fn new(program: &Path, assets: &Path) -> Result<Self, Box<dyn Error>> {
        let library = program.with_file_name("libz3c_oracle.dylib");
        let library = if library.exists() {
            library
        } else {
            program.with_file_name("libz3c_oracle.so")
        };
        let parts = [program, &library, assets].map(|path| fs::read(path).map(|b| fingerprint(&b)));
        let [program_is, library_is, assets_are] = parts;
        let folder = PathBuf::from("build/c-answers");
        fs::create_dir_all(&folder)?;
        Ok(Self {
            program: program.to_owned(),
            assets: assets.to_owned(),
            folder,
            made_from: together(&[program_is?, library_is?, assets_are?]),
        })
    }

    fn get(&self, of: &Recording, way: Way) -> Result<Vec<u8>, Box<dyn Error + Send + Sync>> {
        let arguments = way.arguments(of.number, of.frames);
        let numbers = arguments.map(u64::from);
        let name = together(&[self.made_from, fingerprint(&of.bytes), together(&numbers)]);
        let about = format!("{:02}-{way:?}-", of.number);
        let path = self.folder.join(format!("{about}{name:016x}"));
        let size = of.frames as usize * EXPECTED_SIZE;
        if let Ok(bytes) = fs::read(&path)
            && bytes.len() == size
        {
            return Ok(bytes);
        }
        let made = Command::new(&self.program)
            .arg(&self.assets)
            .args(arguments.map(|number| number.to_string()))
            .arg("0")
            .stderr(Stdio::null())
            .output()?;
        if !made.status.success() || made.stdout.len() != size {
            return Err(format!("C did not finish recording {} ({way:?})", of.number).into());
        }
        // Answers of an earlier C version are of no use any more.
        for old in fs::read_dir(&self.folder)?.flatten() {
            if old.file_name().to_string_lossy().starts_with(&about) {
                fs::remove_file(old.path())?;
            }
        }
        let new = path.with_extension("new");
        fs::write(&new, &made.stdout)?;
        fs::rename(new, path)?;
        Ok(made.stdout)
    }
}

/// Puts a fresh player in its place, with nothing but what a snapshot has and
/// the saved games.
fn go_on_from_snapshot(player: &mut Player) -> Result<(), String> {
    let snapshot = player.snapshot().ok_or("z3-play made no snapshot")?;
    let mut fresh = start_cold(player.painter.margins);
    if !fresh.restore(&snapshot) {
        return Err("z3-play took back no snapshot".to_owned());
    }
    fresh.save_file.clone_from(&player.save_file);
    *player = fresh;
    Ok(())
}

/// A player as `z3-play` starts it.
fn start_cold(margins: Margins) -> Player {
    let mut player = Player::new(z3_game::ORIGINAL, SoundBook::default(), margins);
    player.mixer.notes = Some(Notes::new(Synth::new()));
    player
}

/// A player that goes on from where the console is.
fn take_over(native: &NativeRuntime, margins: Margins) -> Player {
    let mut player = start_cold(margins);
    player.state = native.memory.clone();
    player.mixer.notes = Some(Notes::new(Synth {
        player: native.audio.player.clone(),
        requests: native.audio.queue.clone(),
    }));
    player.save_file = native.sram.clone();
    let ppu = &native.ppu;
    *player.canvas.pictures = ppu.vram;
    player.canvas.colors = ppu.cgram;
    player.canvas.cels = [&[ppu.oam], &ppu.extra_oam[..]].concat();
    player.canvas.maps = [0, 1, 2].map(|layer| LayerMap {
        start: usize::from(ppu.bg_layer[layer].tilemap_address),
        large: ppu.bg_layer[layer].tilemap_wider,
    });
    player.canvas.view = View::of(&Game::new(&mut player.state));
    let state = &mut player.painter.state;
    state.windows = [
        (ppu.window1_left, ppu.window1_right),
        (ppu.window2_left, ppu.window2_right),
    ];
    state.scale = (ppu.mode7_matrix[0], ppu.mode7_matrix[3]);
    // The last effect the console was told of, by its second line table.
    let table = &native.dma.channels[7];
    let effect = match (table.a_bank, table.a_address, table.b_address) {
        (0, 0xf2fb, 0x0f) => Some(LineEffect::Ripple),
        (0, 0xf2fb, _) => Some(LineEffect::IrisEverywhere),
        (2, _, _) => Some(LineEffect::PrayerLight),
        (0x0a, 0xbdcf, _) => Some(LineEffect::MapFromAfar),
        (0x0a, 0xbdd6, _) => Some(LineEffect::MapUpClose),
        (0x0a, _, _) => Some(LineEffect::MapTilting),
        (0x0c, _, _) => Some(LineEffect::StoryFrame),
        (0x0e, _, _) => Some(LineEffect::CreditsBackdrop),
        _ => None,
    };
    if let Some(effect) = effect {
        player.painter.lines.set(effect);
    }
    player
}

/// Draws the same turn in a picture larger than the console could. Also gives
/// a place, if there is one, where the scenery on the screen is not what the
/// whole area has there.
fn draw_large(
    (painter, canvas, state): (&Painter, &Canvas, &GameState),
    assets: &RuntimeAssets<'_>,
) -> (Picture, Option<(i32, i32)>) {
    const IN_AREA: [u8; 2] = [9, 0];
    let mut painter = painter.clone();
    painter.margins = LARGE;
    painter.blocks = assets.map16_to_map8().to_vec();
    let mut state = state.clone();
    let picture = painter.draw(canvas, &mut Game::new(&mut state)).clone();
    let module = [at::MAIN_MODULE_INDEX, at::SUBMODULE_INDEX].map(|place| state.get_u8(place));
    if module != IN_AREA {
        return (picture, None);
    }
    let back = canvas.maps[1].start;
    let (left, top) = canvas.view.scroll[1];
    let mut places = (0..224).step_by(8).flat_map(|y| {
        let row = (0..256).step_by(8);
        row.map(move |x| (x, y))
    });
    let differs = places.find(|&(x, y)| {
        let (x, y) = (left.wrapping_add(x), top.wrapping_add(y));
        let (column, row) = (usize::from(x >> 3 & 63), usize::from(y >> 3 & 63));
        let cell = (row % 32) * 32 + column % 32 + column / 32 * 0x400 + row / 32 * 0x800;
        let stored = canvas.pictures[back + cell];
        let area = area_tile(&state, &painter.blocks, x, y);
        // While Turtle Rock opens, the area has the new entrance already, but
        // the original fades it in on the other layer first.
        let fading = state.area().number == 0x47
            && matches!(state.scene().substep, 6 | 7)
            && (0xef0..0xf30).contains(&x)
            && (0x130..0x170).contains(&y);
        area != stored && !fading
    });
    let differs = differs.map(|(x, y)| (i32::from(x), i32::from(y)));
    (picture, differs)
}

/// Something to draw, and what C drew there.
struct Drawing {
    of: Arc<Run>,
    /// Another way whose picture is drawn from the same.
    also: Option<Arc<Run>>,
    frame: u32,
    wanted: u64,
    flags: u8,
    margins: Margins,
    state: Box<GameState>,
    ppu: Box<Ppu>,
    dma: Dma,
    player: Option<(Painter, Canvas)>,
    large: bool,
}

/// One recording played one way.
struct Run {
    number: u16,
    way: Way,
    failed: AtomicBool,
    compared: AtomicU32,
    differences: Arc<Mutex<Vec<String>>>,
    program: PathBuf,
    assets: PathBuf,
}

/// The parts of a frame, in the order in which C writes them with all details.
#[derive(Clone, Copy)]
enum Part {
    Memory,
    SaveFile,
    Pictures,
    Sound,
    SoundMemory,
    SoundChip,
    SoundQueue,
    Saved,
    Dots,
}

impl Part {
    const SIZES: [usize; 8] = [
        0x20000,
        0x2000,
        0x10000,
        REPLAY_AUDIO_FRAMES * 4,
        0x10000,
        DSP_SAVE_BLOCK_LEN,
        75,
        LEGACY_SNAPSHOT_LEN,
    ];

    fn of(self, all: &[u8]) -> &[u8] {
        let start = Self::SIZES[..self as usize].iter().sum();
        let size = Self::SIZES.get(self as usize).copied();
        let rest = all.get(start..).unwrap_or_default();
        &rest[..size.unwrap_or(rest.len()).min(rest.len())]
    }
}

impl Run {
    fn differs(&self, frame: u32, what: &str) {
        self.differs_in(frame, what, &[]);
    }

    /// Asks C for the whole frame, to say where the first difference is.
    fn differs_in(&self, frame: u32, what: &str, ours: &[(Part, &str, &[u8])]) {
        if self.failed.swap(true, Ordering::Relaxed) {
            return;
        }
        let mut line = format!(
            "recording {} frame {frame} ({:?}): {what}",
            self.number, self.way
        );
        let all = if ours.is_empty() {
            Vec::new()
        } else {
            Command::new(&self.program)
                .arg(&self.assets)
                .args(
                    self.way
                        .arguments(self.number, frame)
                        .map(|n| n.to_string()),
                )
                .arg("1")
                .stderr(Stdio::null())
                .output()
                .map(|output| output.stdout)
                .unwrap_or_default()
        };
        for (part, name, ours) in ours {
            let theirs = part.of(&all);
            let mut places = ours.iter().zip(theirs).enumerate();
            let count = places.clone().filter(|(_, (a, b))| a != b).count();
            if let Some((place, (a, b))) = places.find(|(_, (a, b))| a != b) {
                line += &format!(
                    "\n    {name}: {count} bytes, first {place:#x}: {a:02x} and not {b:02x}"
                );
            }
            if *ours != theirs {
                // To look at. Each difference replaces the one before.
                let _ = fs::write("build/c-answers/differs-rust", ours);
                let _ = fs::write("build/c-answers/differs-c", theirs);
            }
            if ours.len() != theirs.len() {
                line += &format!(
                    "\n    {name}: {} bytes and not {}",
                    ours.len(),
                    theirs.len()
                );
            }
        }
        self.differences.lock().unwrap().push(line);
    }
}

/// Reused by one drawing thread.
#[derive(Default)]
struct Brushes {
    dots: Vec<u8>,
    ours: Vec<u8>,
}

fn draw(job: Drawing, assets: &RuntimeAssets<'_>, brushes: &mut Brushes) {
    let Drawing {
        of,
        also,
        frame,
        wanted,
        flags,
        margins,
        mut state,
        mut ppu,
        mut dma,
        player,
        large,
    } = job;
    let width = 256 + margins.left + margins.right;
    let scale = ppu.current_render_scale(flags);
    let split = state.display().split_line_flag;
    ppu.render_buffer = std::mem::take(&mut brushes.dots);
    draw_ppu_frame(
        &mut Game::new(&mut state),
        &mut dma,
        &mut ppu,
        width * scale * 4,
        flags,
        |_| {},
    );
    if fingerprint(ppu.pixels()) != wanted {
        let ours = [(Part::Dots, "picture", ppu.pixels())];
        of.differs_in(frame, "the console's picture differs", &ours);
        return;
    }
    brushes.dots = std::mem::take(&mut ppu.render_buffer);
    if let Some((mut painter, canvas)) = player {
        // Drawing takes back a mark that the other one needs as well.
        state.display_mut().split_line_flag = split;
        let larger = large.then(|| draw_large((&painter, &canvas, &state), assets));
        let picture = painter.draw(&canvas, &mut Game::new(&mut state));
        let ours = &mut brushes.ours;
        ours.clear();
        ours.extend(picture.dots.iter().flat_map(|&[r, g, b]| [b, g, r, 0]));
        if fingerprint(ours) != wanted {
            let ours = [(Part::Dots, "picture", ours.as_slice())];
            of.differs_in(frame, "the picture of z3-play differs", &ours);
            return;
        }
        if let Some((larger, scenery)) = larger {
            let different = (0..picture.dots.len()).find(|at| {
                let (x, y) = (at % width, at / width);
                let start = (LARGE.top + y) * larger.width + LARGE.left - margins.left;
                picture.dots[*at] != larger.dots[start + x]
            });
            if let Some(at) = different {
                let place = (at % width, at / width);
                of.differs(frame, &format!("a larger picture differs at {place:?}"));
            }
            if let Some((x, y)) = scenery {
                of.differs(
                    frame,
                    &format!("scenery at {x},{y} differs from the area's"),
                );
            }
        }
    }
    for run in iter::once(&of).chain(&also) {
        run.compared.fetch_add(1, Ordering::Relaxed);
    }
}

/// The parts of a saved state that mean something: the sound's memory and chip,
/// the transfers, the pictures, the colors, where each layer is, the save file and
/// the memory. C fills the rest with zeros and never reads it.
const SAVED_PARTS: [Range<usize>; 11] = [
    27..65_563,
    65_603..68_627,
    68_642..68_834,
    68_834..134_370,
    134_380..134_892,
    135_972..135_976,
    135_984..135_988,
    135_996..136_000,
    136_008..136_012,
    136_139..144_331,
    144_389..275_461,
];

fn of_saved(saved: &[u8]) -> Result<u64, String> {
    let parts: Vec<u64> = SAVED_PARTS
        .iter()
        .map(|part| saved.get(part.clone()).map(fingerprint))
        .collect::<Option<_>>()
        .ok_or("a saved state is too short")?;
    Ok(together(&parts))
}

/// Plays one recording in some ways side by side and hands the pictures out.
fn play(
    recording: &Recording,
    runs: &[(Arc<Run>, Vec<u8>)],
    assets: &RuntimeAssets<'_>,
    pictures: &SyncSender<Drawing>,
    every: u32,
) {
    let fails = |run: &Run, frame, result: Result<(), String>| {
        if let Err(error) = result {
            run.differs(frame, &error);
        }
    };
    let messages = assets.messaging(None);
    let messages = messages.as_assets();
    let mut stages = Vec::new();
    for (run, answers) in runs {
        match Stage::new(recording, run, assets) {
            Ok(stage) => stages.push((stage, answers.as_chunks().0)),
            Err(error) => run.differs(0, &error),
        }
    }
    let frames = stages.iter().map(|(_, answers)| answers.len()).max();
    for place in 0..frames.unwrap_or(0) {
        let frame = place as u32 + 1;
        stages.retain(|(stage, _)| !stage.run.failed.load(Ordering::Relaxed));
        let mut playing: Vec<(&mut Stage<'_>, Expected)> = stages
            .iter_mut()
            .filter_map(|(stage, answers)| Some((stage, Expected::read(answers.get(place)?))))
            .collect();
        for (stage, _) in &mut playing {
            let result = stage.run_game(assets, &messages);
            fails(&stage.run, frame, result);
        }
        if frame.is_multiple_of(every) {
            let mut left: Vec<_> = playing.iter().map(|(stage, e)| (&**stage, e)).collect();
            while let Some((stage, expected)) = left.pop() {
                let same = left.iter().position(|(other, others)| {
                    others.picture == expected.picture && stage.draws_the_same(other)
                });
                let also = same.map(|place| left.swap_remove(place).0.run.clone());
                if pictures.send(stage.drawing(frame, expected, also)).is_err() {
                    return;
                }
            }
        }
        for (stage, expected) in &mut playing {
            let result = stage.compare(frame, expected);
            fails(&stage.run, frame, result);
        }
    }
}

/// A recording being played one way.
struct Stage<'a> {
    run: Arc<Run>,
    margins: Margins,
    flags: u8,
    native: NativeRuntime,
    services: NativeGameServices<'a>,
    replaying: bool,
    player: Option<Player>,
    player_turns: u32,
    player_input: StateRecorder,
    image: Box<[u8; WRAM_SIZE]>,
    video: Vec<u8>,
}

impl<'a> Stage<'a> {
    fn new(
        recording: &Recording,
        run: &Arc<Run>,
        assets: &'a RuntimeAssets<'a>,
    ) -> Result<Self, String> {
        let way = run.way;
        let (recorder, snapshot) = StateRecorder::decode_state_file(&recording.bytes, true)
            .map_err(|error| format!("invalid recording: {error:?}"))?;
        let mut native = NativeRuntime::for_quest(z3_game::ORIGINAL);
        if snapshot.is_empty() {
            native.reset(false);
        } else {
            let loaded = native.load_snes_state(&snapshot);
            loaded.map_err(|error| format!("{error:?}"))?;
        }
        native.recorder = recorder.clone();
        let margins = way.margins(recording.number);
        native.ppu.extra_left_right = margins.left as u8;
        Ok(Self {
            run: run.clone(),
            margins,
            flags: way.flags(recording.number),
            player_turns: 0,
            player: (way == Way::Wide).then(|| {
                if snapshot.is_empty() {
                    start_cold(margins)
                } else {
                    take_over(&native, margins)
                }
            }),
            native,
            services: NativeGameServices::new(assets),
            replaying: false,
            player_input: recorder,
            image: vec![0; WRAM_SIZE].try_into().expect("its size"),
            video: vec![0; 0x10000],
        })
    }

    fn run_game(
        &mut self,
        assets: &RuntimeAssets<'_>,
        messages: &MessagingAssets<'_>,
    ) -> Result<(), String> {
        self.replaying = run_integrated_core_frame(
            &mut self.native,
            0,
            z3_engine::drawing::publish::screen_assets(assets),
            assets.bytes(0),
            assets,
            messages,
            &mut self.services,
            |_| None,
        )
        .map_err(|error| format!("{error:?}"))?;
        if let Some(player) = &mut self.player {
            let mut game = Game::new(&mut player.state);
            let input = self.player_input.read_next_replay_state(&mut game);
            let input = input.map_err(|error| format!("{error:?}"))?;
            let schedule = Schedule::next(&mut game);
            // `z3-play` makes them anew for every turn.
            let mut services = NativeGameServices::new(assets);
            if self.player_turns % SAVE_EVERY == SAVE_EVERY - 1 {
                go_on_from_snapshot(player)?;
            }
            self.player_turns += 1;
            player.run(assets, messages, &mut services, input, schedule);
        }
        Ok(())
    }

    /// Whether all that a picture is drawn from is the same as in another way.
    fn draws_the_same(&self, other: &Self) -> bool {
        // What saving leaves in memory: an old place of the line table and the
        // place in a music file. Drawing reads neither. Its tables are in the first
        // 64 KB, where it takes the old place of the line table for the new one.
        const SAVING_WRITES: [(Field, usize); 2] =
            [(at::RASTER_LINES_EARLY, 0x1d0), (at::MSU_RESUME_INFO, 0x40)];
        let (ours, others) = (&self.native, &other.native);
        if self.player.is_some()
            || other.player.is_some()
            || (self.flags, self.margins) != (other.flags, other.margins)
            || ours.ppu != others.ppu
            || ours.dma != others.dma
        {
            return false;
        }
        if ours.memory == others.memory {
            return true;
        }
        let mut memory = ours.memory.clone();
        for (field, length) in SAVING_WRITES {
            let bytes = others.memory.bytes_at(field, length);
            memory.bytes_at_mut(field, length).copy_from_slice(bytes);
        }
        memory == others.memory
    }

    fn drawing(&self, frame: u32, expected: &Expected, also: Option<Arc<Run>>) -> Drawing {
        let player = self.player.as_ref();
        Drawing {
            of: self.run.clone(),
            also,
            frame,
            wanted: expected.picture,
            flags: self.flags,
            margins: self.margins,
            state: Box::new(self.native.memory.clone()),
            ppu: Box::new(self.native.ppu.clone()),
            dma: self.native.dma.clone(),
            player: player.map(|player| (player.painter.clone(), player.canvas.clone())),
            large: frame.is_multiple_of(LARGE_EVERY),
        }
    }

    /// Goes on to the end of the frame, comparing everything but the picture.
    fn compare(&mut self, frame: u32, expected: &Expected) -> Result<(), String> {
        let Self {
            run,
            native,
            image,
            video,
            player,
            ..
        } = self;
        let way = run.way;
        let mut samples = [0i16; REPLAY_AUDIO_FRAMES * 2];
        native.draw(0, self.flags | RENDER_REGISTERS_ONLY, |_| {});

        if let Err(error) = native.memory.check_vacated() {
            return Err(error.to_string());
        }
        native.memory.write_image(image);
        for (bytes, word) in video.as_chunks_mut::<2>().0.iter_mut().zip(native.ppu.vram) {
            *bytes = word.to_le_bytes();
        }
        let state = together(&[
            fingerprint(&image[..]),
            fingerprint(&native.sram[..]),
            fingerprint(video),
        ]);
        if together(&[state, u64::from(self.replaying)]) != expected.state {
            let ours: [(Part, &str, &[u8]); 3] = [
                (Part::Memory, "memory", &image[..]),
                (Part::SaveFile, "save file", &native.sram[..]),
                (Part::Pictures, "picture store", video),
            ];
            run.differs_in(frame, "the game's memory differs", &ours);
            return Ok(());
        }
        if let Some(player) = player {
            player
                .painter
                .skip(&player.canvas, &mut Game::new(&mut player.state));
            if player.state != native.memory {
                run.differs(frame, "the memory of z3-play differs");
            } else if player.save_file != native.sram {
                run.differs(frame, "the save file of z3-play differs");
            } else if player.canvas.pictures[..] != native.ppu.vram[..] {
                run.differs(frame, "the picture store of z3-play differs");
            }
        }

        native
            .audio
            .render_audio(&mut samples, REPLAY_AUDIO_FRAMES, 2);
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        if fingerprint(&bytes) != expected.sound {
            run.differs_in(
                frame,
                "the sound differs",
                &[(Part::Sound, "sound", &bytes)],
            );
            return Ok(());
        }
        if let Some(player) = &mut self.player {
            let mut heard = [0.0; REPLAY_AUDIO_FRAMES * 2];
            player
                .mixer
                .mix(&mut heard, 2, REPLAY_AUDIO_FRAMES as u32 * 60);
            if heard.map(|sample| (sample * 32_768.0) as i16) != samples {
                run.differs(frame, "the sound of z3-play differs");
            }
        }
        let mapped;
        let sound_memory: &[u8] = if way.exports_sound() {
            native.audio.player.copy_variables_to_ram();
            native.audio.player.ram.as_slice()
        } else {
            mapped = native.audio.player.mapped_ram_snapshot();
            mapped.as_slice()
        };
        let mut dsp = [0; DSP_SAVE_BLOCK_LEN];
        let written = native.audio.player.dsp.write_save_block(&mut dsp);
        written.map_err(|error| format!("{error:?}"))?;
        let ports = &native.audio.player.input_ports;
        let queue = native.audio.queue.oracle_snapshot(ports);
        let chip = [sound_memory, &dsp, &queue].map(fingerprint);
        if together(&chip) != expected.sound_chip {
            let ours: [(Part, &str, &[u8]); 3] = [
                (Part::SoundMemory, "sound memory", sound_memory),
                (Part::SoundChip, "sound chip", &dsp),
                (Part::SoundQueue, "sound queue", &queue),
            ];
            run.differs_in(frame, "the state of the sound chip differs", &ours);
            return Ok(());
        }
        if way.save_every() != 0 && frame.is_multiple_of(way.save_every()) {
            let saved = native.save_snes_state();
            let saved = saved.map_err(|error| format!("{error:?}"))?;
            if of_saved(&saved)? != expected.saved {
                let mut ours = vec![0; saved.len()];
                for part in SAVED_PARTS {
                    ours[part.clone()].copy_from_slice(&saved[part]);
                }
                let ours = [(Part::Saved, "saved state", ours.as_slice())];
                run.differs_in(frame, "the saved state differs", &ours);
                return Ok(());
            }
            let loaded = native.load_snes_state(&saved);
            loaded.map_err(|error| format!("{error:?}"))?;
        }
        Ok(())
    }
}

pub fn main(args: &[String]) -> Result<(), Box<dyn Error>> {
    let usage = "usage: verify recordings FINGERPRINTS_PROGRAM ASSETS [--quick] [--only RECORDING] [--way Original|Wide|Saving] [--frames N]";
    let mut arguments = args.iter().cloned();
    let program = PathBuf::from(arguments.next().ok_or(usage)?);
    let assets_path = PathBuf::from(arguments.next().ok_or(usage)?);
    let (mut every, mut only, mut only_way, mut limit) = (1, None, None, usize::MAX);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--quick" => every = QUICK,
            "--only" => only = Some(arguments.next().ok_or(usage)?.parse::<u16>()?),
            "--way" => only_way = Some(arguments.next().ok_or(usage)?),
            "--frames" => limit = arguments.next().ok_or(usage)?.parse()?,
            _ => return Err(usage.into()),
        }
    }
    let begun = Instant::now();
    let asset_bytes = fs::read(&assets_path)?;
    let assets = &RuntimeAssets::parse(&asset_bytes)?;
    let answers = &Answers::new(&program, &assets_path)?;
    let recordings = (1..=RECORDINGS)
        .filter(|number| only.is_none_or(|only| only == *number))
        .map(recording)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    // Two of the ways nearly always have the same pictures, so they go together.
    let mut runs: Vec<(&Recording, Vec<Way>)> = recordings
        .iter()
        .flat_map(|recording| {
            [vec![Way::Wide], vec![Way::Original, Way::Saving]].map(|ways| (recording, ways))
        })
        .collect();
    for (_, ways) in &mut runs {
        ways.retain(|way| {
            only_way
                .as_ref()
                .is_none_or(|only| *only == format!("{way:?}"))
        });
    }
    runs.retain(|(_, ways)| !ways.is_empty());
    // The longest first, or one of them would be left alone at the end.
    runs.sort_by_key(|(recording, _)| std::cmp::Reverse(recording.frames));

    let cores = thread::available_parallelism()?.get();
    let differences = Arc::new(Mutex::new(Vec::new()));
    let (send, receive) = sync_channel::<Drawing>(cores * 8);
    let receive: &Mutex<Receiver<Drawing>> = &Mutex::new(receive);
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..cores {
            scope.spawn(|| {
                let mut brushes = Brushes::default();
                loop {
                    let job = receive.lock().unwrap().recv();
                    let Ok(job) = job else { break };
                    draw(job, assets, &mut brushes);
                }
            });
        }
        for _ in 0..cores {
            let send = send.clone();
            let (next, runs, done, differences) = (&next, &runs, &done, &differences);
            scope.spawn(move || {
                while let Some((recording, ways)) = runs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let mut ready = Vec::new();
                    for &way in ways {
                        let run = Arc::new(Run {
                            number: recording.number,
                            way,
                            failed: AtomicBool::new(false),
                            compared: AtomicU32::new(0),
                            differences: differences.clone(),
                            program: answers.program.clone(),
                            assets: answers.assets.clone(),
                        });
                        match answers.get(recording, way) {
                            Ok(mut bytes) => {
                                bytes.truncate(limit.saturating_mul(EXPECTED_SIZE));
                                let frames = bytes.len() / EXPECTED_SIZE;
                                done.lock().unwrap().push((run.clone(), frames));
                                ready.push((run, bytes));
                            }
                            Err(error) => run.differs(0, &error.to_string()),
                        }
                    }
                    play(recording, &ready, assets, &send, every);
                }
            });
        }
        drop(send);
    });
    let done = done.into_inner().unwrap();
    let frames: usize = done.iter().map(|(_, frames)| frames).sum();
    let drawn: u32 = done
        .iter()
        .map(|(run, _)| run.compared.load(Ordering::Relaxed))
        .sum();
    let differences = differences.lock().unwrap();
    for line in differences.iter() {
        println!("DIFFERS {line}");
    }
    if !differences.is_empty() {
        return Err(
            "not everything is as in C; build/c-answers/differs-* has the last difference".into(),
        );
    }
    if every == 1 && frames != drawn as usize {
        return Err(format!("only {drawn} of {frames} pictures were compared").into());
    }
    println!(
        "{} recordings, {frames} frames of memory and sound and {drawn} pictures are those of C ({:.0} s)",
        recordings.len(),
        begun.elapsed().as_secs_f32()
    );
    Ok(())
}
