//! Plays the original's recordings on `z3-play`, which has no part of the
//! original console, beside the console that is compared with C. Everything in
//! the game's state and every dot of every picture must be the same.

use std::error::Error;
use std::fs;
use z3_mapping::OriginalImage;

use z3_console::driver::run_integrated_core_frame;
use z3_console::runtime::{NativeRuntime, StateRecorder};
use z3_core::SAVE_FILE_SIZE;
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::overworld::{OverworldAssets, area_tile};
use z3_engine::screen::{LayerMap, LineEffect, Margins, View};
use z3_engine::turn::Schedule;
use z3_game::assets::RuntimeAssets;
use z3_game::host::{SaveLoadKind, save_slot_path};
use z3_game::integration::NativeGameServices;
use z3_play::picture::Picture;
use z3_play::player::Player;
use z3_play::sound::SoundBook;
use z3_snes::ppu::{RENDER_HEIGHT_240, RENDER_NEW, RENDER_NO_SPRITE_LIMITS};

const RECORDINGS: u16 = 13;
/// One turn in so many is also drawn in a much larger picture.
const LARGE_EVERY: u32 = 32;
const LARGE: Margins = Margins {
    left: 400,
    right: 368,
    bottom: 256,
    top: 220,
};

/// A player that goes on from where the console is.
fn take_over(native: &NativeRuntime, margins: Margins) -> Player {
    let mut player = Player::new(z3_game::ORIGINAL, SoundBook::default(), margins);
    player.state = native.memory.clone();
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
fn draw_large(player: &Player, assets: &RuntimeAssets<'_>) -> (Picture, Option<(i32, i32)>) {
    const IN_AREA: [u8; 2] = [9, 0];
    let mut painter = player.painter.clone();
    painter.margins = LARGE;
    painter.blocks = assets.map16_to_map8().to_vec();
    let mut state = player.state.clone();
    let picture = painter
        .draw(&player.canvas, &mut Game::new(&mut state))
        .clone();
    let module = [at::MAIN_MODULE_INDEX, at::SUBMODULE_INDEX].map(|place| state.get_u8(place));
    if module != IN_AREA {
        return (picture, None);
    }
    let back = player.canvas.maps[1].start;
    let (left, top) = player.canvas.view.scroll[1];
    let mut places = (0..224).step_by(8).flat_map(|y| {
        let row = (0..256).step_by(8);
        row.map(move |x| (x, y))
    });
    let differs = places.find(|&(x, y)| {
        let (x, y) = (left.wrapping_add(x), top.wrapping_add(y));
        let (column, row) = (usize::from(x >> 3 & 63), usize::from(y >> 3 & 63));
        let cell = (row % 32) * 32 + column % 32 + column / 32 * 0x400 + row / 32 * 0x800;
        let stored = player.canvas.pictures[back + cell];
        let area = area_tile(&state, &painter.blocks, x, y);
        // While Turtle Rock opens, the area has the new entrance already, but
        // the original fades it in on the other layer first.
        let fading = state.get_u16(at::OVERWORLD_SCREEN_INDEX) == 0x47
            && matches!(state.get_u8(at::SUBSUBMODULE_INDEX), 6 | 7)
            && (0xef0..0xf30).contains(&x)
            && (0x130..0x170).contains(&y);
        area != stored && !fading
    });
    let differs = differs.map(|(x, y)| (i32::from(x), i32::from(y)));
    (picture, differs)
}

/// Compares a recording. Odd ones are drawn in the original's size and the
/// others with everything the C version can show beside it.
fn check(asset_bytes: &[u8], recording: u16, limit: u32) -> Result<String, String> {
    let quest = &z3_game::original_quest::OriginalQuest;
    let path = save_slot_path(quest, SaveLoadKind::Replay, 255 + recording).ok_or("no save")?;
    let bytes = fs::read(&path).map_err(|error| error.to_string())?;
    let (recorder, snapshot) = StateRecorder::decode_state_file(&bytes, true)
        .map_err(|error| format!("invalid recording: {error:?}"))?;
    let assets = RuntimeAssets::parse(asset_bytes).map_err(|error| error.to_string())?;
    let messages = assets.messaging(None);
    let messages = messages.as_assets();
    let mut native = NativeRuntime::for_quest(z3_game::ORIGINAL);
    if snapshot.is_empty() {
        native.reset(false);
    } else {
        let loaded = native.load_snes_state(&snapshot);
        loaded.map_err(|error| format!("{error:?}"))?;
    }
    let margins = if recording & 1 != 0 {
        Margins::default()
    } else {
        Margins::new(96, 96, 16)
    };
    native.recorder = recorder.clone();
    native.ppu.extra_left_right = margins.left as u8;
    let mut flags = RENDER_NEW | RENDER_NO_SPRITE_LIMITS;
    if margins.bottom > 0 {
        flags |= RENDER_HEIGHT_240;
    }
    let width = 256 + margins.left + margins.right;
    let mut player = take_over(&native, margins);
    let mut player_input = recorder;
    let mut services = NativeGameServices::new(&assets);
    let mut player_services = NativeGameServices::new(&assets);
    let mut frame = 0;
    while native.recorder.is_replaying() && frame < limit {
        frame += 1;
        let here = |what: &str| format!("recording {recording} frame {frame}: {what}");
        run_integrated_core_frame(
            &mut native,
            0,
            z3_engine::publish::screen_assets(&assets),
            assets.bytes(0),
            &assets,
            &messages,
            &mut services,
            |_| None,
        )
        .map_err(|error| here(&format!("{error:?}")))?;
        native.draw(width * 4, flags, |_| {});
        let mut game = Game::new(&mut player.state);
        let input = player_input.read_next_replay_state(&mut game);
        let input = input.map_err(|error| here(&format!("{error:?}")))?;
        let schedule = Schedule::next(&mut game);
        player.run(&assets, &messages, &mut player_services, input, schedule);
        let large = (frame % LARGE_EVERY == 0).then(|| draw_large(&player, &assets));
        player.draw();
        if let Some((picture, scenery)) = large {
            let ours = &player.painter.picture().dots;
            let inner = (0..ours.len()).position(|dot| {
                let (x, y) = (dot % width, dot / width);
                let x = LARGE.left - margins.left + x;
                ours[dot] != picture.dots[(LARGE.top + y) * picture.width + x]
            });
            if let Some(dot) = inner {
                let (x, y) = (dot % width, dot / width);
                return Err(here(&format!("dot {x},{y} differs in a larger picture")));
            }
            if let Some((x, y)) = scenery {
                return Err(here(&format!("scenery at {x},{y} differs from the area's")));
            }
        }
        if player.state != native.memory {
            let (ours, theirs) = (player.state.to_image(), native.memory.to_image());
            let first = ours.iter().zip(theirs.iter()).position(|(a, b)| a != b);
            return Err(here(&format!("state differs at {first:x?}")));
        }
        if player.save_file != native.sram {
            return Err(here("the save file differs"));
        }
        if let Some(word) = (0..0x8000).find(|&i| player.canvas.pictures[i] != native.ppu.vram[i]) {
            return Err(here(&format!("picture store differs at {word:#x}")));
        }
        let ours = player.painter.picture().dots.iter();
        let theirs = native.ppu.pixels().as_chunks::<4>().0.iter();
        let mut pairs = ours.zip(theirs);
        let differs = |(a, b): (&[u8; 3], &[u8; 4])| *a != [b[2], b[1], b[0]];
        if let Some(dot) = pairs.position(differs) {
            let view = player.canvas.view;
            let (x, y) = (dot % width, dot / width);
            return Err(here(&format!("dot {x},{y} differs; {view:x?}")));
        }
    }
    Ok(format!(
        "recording {recording}: {frame} turns, {width} dots wide, are the same"
    ))
}

fn main() -> Result<(), Box<dyn Error>> {
    let usage = "usage: check_native_player ASSETS [TURNS [RECORDING]]";
    let mut arguments = std::env::args().skip(1);
    let assets = fs::read(arguments.next().ok_or(usage)?)?;
    let turns = arguments
        .next()
        .map_or(Ok(u32::MAX), |turns| turns.parse())?;
    let only: Option<u16> = arguments.next().map(|number| number.parse()).transpose()?;
    const { assert!(SAVE_FILE_SIZE == 0x2000) };
    let recordings = (1..=RECORDINGS).filter(|&number| only.is_none_or(|only| only == number));
    let results: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = recordings
            .map(|number| {
                let assets = &assets;
                scope.spawn(move || check(assets, number, turns))
            })
            .collect();
        let join = |thread: std::thread::ScopedJoinHandle<'_, _>| thread.join();
        threads.into_iter().map(join).collect()
    });
    let mut failed = false;
    for result in results {
        match result {
            Ok(Ok(line)) => println!("{line}"),
            Ok(Err(line)) => {
                failed = true;
                println!("DIFFERS {line}");
            }
            Err(_) => {
                failed = true;
                println!("DIFFERS a recording stopped");
            }
        }
    }
    if failed {
        return Err("the native player differs from the console".into());
    }
    Ok(())
}
