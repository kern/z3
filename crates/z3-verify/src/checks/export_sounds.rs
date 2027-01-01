//! Records every song and effect of the original as files that `z3-play` can
//! play without any part of the original's sound machine.
//!
//! Each recording is compared with the C version, sample by sample. With a
//! folder, the recordings are also written there.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use z3_game::assets::RuntimeAssets;
use z3_player::sound::{Channel, Recording, Samples, SoundBook, bank_id};
use z3_snes::dsp::SAMPLE_FRAMES;
use z3_verify::console::spc_player::SpcPlayer;

const RATE: u32 = SAMPLE_FRAMES as u32 * 60;
const FRAME: usize = SAMPLE_FRAMES * 2;
const BANKS: usize = 3;
/// Songs of a bank are listed here in the sound machine's memory.
const SONG_LIST: usize = 0xd000;
const EFFECTS: std::ops::Range<u8> = 1..0x40;
/// Nothing in the original goes on for longer without a repeat.
const LONGEST: usize = 60 * 60 * 12;
/// A sound is over when it was silent for so long.
const SILENCE: usize = 60 * 2;
/// The echo never quite dies away. This is far too faint to hear.
const FAINT: u16 = 8;
/// The game asks for an effect in one turn, and for a song until it changes.
const EFFECT_HELD: usize = 1;

#[derive(Clone, Copy, Debug)]
struct Sound {
    bank: usize,
    port: usize,
    number: u8,
}

impl Sound {
    const fn held(self) -> usize {
        if self.port == 0 {
            usize::MAX
        } else {
            EFFECT_HELD
        }
    }
}

struct Take {
    samples: Vec<i16>,
    /// First and last frame of a repeating part.
    repeat: Option<(usize, usize)>,
}

fn new_player(assets: &RuntimeAssets<'_>, bank: usize) -> Result<SpcPlayer, String> {
    let mut player = SpcPlayer::new();
    player.initialize();
    for bank in [Some(0), (bank > 0).then_some(bank)].into_iter().flatten() {
        let uploaded = player.upload(assets.bytes(bank));
        uploaded.map_err(|error| format!("bank {bank}: {error:?}"))?;
    }
    Ok(player)
}

/// How many songs the bank in the machine lists. The first song's own data
/// comes right after the list.
fn songs(player: &SpcPlayer) -> u8 {
    let entry = |song: usize| {
        let at = SONG_LIST + song * 2;
        usize::from(u16::from_le_bytes([player.ram[at], player.ram[at + 1]]))
    };
    let mut end = usize::MAX;
    let mut count = 0;
    while SONG_LIST + usize::from(count) * 2 < end && count < 0x80 {
        let entry = entry(usize::from(count));
        if entry > SONG_LIST {
            end = end.min(entry);
        }
        count += 1;
    }
    count
}

/// Where the machine is in what it plays, if that is a new place.
fn place(player: &SpcPlayer, port: usize) -> Vec<u16> {
    if port == 0 {
        // A song may repeat a single phrase, so the notes count too.
        let phrase = player.music_ptr_toplevel.address();
        let mut place = vec![phrase, u16::from(player.block_count)];
        for channel in &player.channels {
            place.push(channel.pattern_order_ptr_for_chan.address());
            place.push(u16::from(channel.subroutine_num_loops));
        }
        return place;
    }
    let channels = player
        .channels
        .iter()
        .filter(|channel| channel.sfx_which_sound != 0);
    channels
        .flat_map(|channel| {
            let countdown = [channel.sfx_note_length_left, channel.sfx_arr_countdown];
            [
                u16::from(channel.index),
                channel.sfx_sound_ptr.address(),
                u16::from_le_bytes(countdown),
            ]
        })
        .collect()
}

/// Plays a sound until it ends or has repeated.
fn record(assets: &RuntimeAssets<'_>, sound: Sound) -> Result<Take, String> {
    let mut player = new_player(assets, sound.bank)?;
    let mut samples = Vec::new();
    let mut seen: BTreeMap<Vec<u16>, Vec<usize>> = BTreeMap::new();
    let mut last_place = Vec::new();
    let mut silent = 0;
    for frame in 0..LONGEST {
        player.input_ports[sound.port] = if frame < sound.held() {
            sound.number
        } else {
            0
        };
        player.generate_samples();
        let mut moment = [0; FRAME];
        player.dsp.get_samples(&mut moment, SAMPLE_FRAMES, 2);
        samples.extend_from_slice(&moment);
        let quiet = moment.iter().all(|sample| sample.unsigned_abs() <= FAINT);
        silent = if quiet { silent + 1 } else { 0 };
        let place = place(&player, sound.port);
        let plays = if sound.port == 0 {
            player.port_to_snes[0] != 0
        } else {
            !place.is_empty()
        };
        if silent >= SILENCE && (!plays || silent >= SILENCE * 5) {
            let length = samples.len() - (silent - 1) * FRAME;
            samples.truncate(length);
            return Ok(Take {
                samples,
                repeat: None,
            });
        }
        if plays && frame > 2 && place != last_place {
            let visits = seen.entry(place.clone()).or_default();
            visits.push(frame);
            // The first time around may still sound of what came before.
            if let &[_, start, end] = visits.as_slice() {
                return Ok(Take {
                    samples,
                    repeat: Some((start, end)),
                });
            }
            last_place = place;
        }
    }
    // Two parts of a sound that drift apart rarely meet again.
    let met_twice = seen.values().filter(|visits| visits.len() == 2);
    if let Some(visits) = met_twice.min_by_key(|visits| visits[1]) {
        let (start, end) = (visits[0], visits[1]);
        samples.truncate((end + 1) * FRAME);
        return Ok(Take {
            samples,
            repeat: Some((start, end)),
        });
    }
    Err(format!("{sound:?} neither ends nor repeats"))
}

/// The repeat in single samples: where, near the end that was found, the
/// recording continues most like it does after the start.
fn seam(samples: &[i16], (start, end): (usize, usize)) -> (usize, usize) {
    let compared = SAMPLE_FRAMES / 2;
    let start = start * SAMPLE_FRAMES - compared;
    let end = end * SAMPLE_FRAMES - compared;
    let difference = |shift: usize| -> u64 {
        let at =
            |moment: usize| i64::from(samples[moment * 2]) + i64::from(samples[moment * 2 + 1]);
        let pairs = (0..compared).map(|moment| at(start + moment) - at(end + moment - shift));
        pairs.map(i64::unsigned_abs).sum()
    };
    let shifts = 0..SAMPLE_FRAMES.min(end - start - 1);
    let shift = shifts.min_by_key(|&shift| difference(shift)).unwrap_or(0);
    (start, end - shift)
}

fn compare(oracle: &PathBuf, assets: &PathBuf, sound: Sound, ours: &[i16]) -> Result<(), String> {
    let failed = |error: std::io::Error| error.to_string();
    let mut child = Command::new(oracle)
        .arg(assets)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    let frames = ours.len() / FRAME;
    let held = sound.held().min(frames);
    let request = [
        sound.bank,
        sound.port,
        usize::from(sound.number),
        frames,
        held,
    ];
    let request: Vec<u8> = request
        .iter()
        .flat_map(|&field| (field as u32).to_le_bytes())
        .collect();
    let mut input = child.stdin.take().expect("piped");
    input.write_all(&request).map_err(failed)?;
    drop(input);
    let mut theirs = Vec::new();
    let mut output = child.stdout.take().expect("piped");
    output.read_to_end(&mut theirs).map_err(failed)?;
    if !child.wait().map_err(failed)?.success() {
        return Err(format!("{sound:?}: the C version stopped"));
    }
    let theirs = theirs
        .as_chunks()
        .0
        .iter()
        .map(|&bytes| i16::from_le_bytes(bytes));
    if theirs.len() != ours.len() {
        return Err(format!("{sound:?}: the C version answered too little"));
    }
    match theirs.zip(ours).position(|(theirs, &ours)| theirs != ours) {
        Some(sample) => Err(format!("{sound:?}: sample {sample} differs")),
        None => Ok(()),
    }
}

pub fn main(args: &[String]) -> Result<(), Box<dyn Error>> {
    let usage = "usage: verify export-sounds ORACLE ASSETS [FOLDER]";
    let mut arguments = args.iter().cloned().map(PathBuf::from);
    let oracle = arguments.next().ok_or(usage)?;
    let assets_path = arguments.next().ok_or(usage)?;
    let folder = arguments.next();
    let bytes = fs::read(&assets_path)?;
    let assets = RuntimeAssets::parse(&bytes)?;

    let mut wanted = Vec::new();
    for bank in 0..BANKS {
        let count = songs(&new_player(&assets, bank)?);
        wanted.extend((1..=count).map(|number| Sound {
            bank,
            port: 0,
            number,
        }));
    }
    for port in 1..4 {
        wanted.extend(EFFECTS.map(|number| Sound {
            bank: 0,
            port,
            number,
        }));
    }
    let next = AtomicUsize::new(0);
    let done = Mutex::new((SoundBook::default(), Vec::new(), 0_u64, 0_usize, 0_usize));
    let work = || {
        while let Some(&sound) = wanted.get(next.fetch_add(1, Ordering::Relaxed)) {
            let take = record(&assets, sound).and_then(|take| {
                compare(&oracle, &assets_path, sound, &take.samples)?;
                Ok(take)
            });
            let take = match take {
                Ok(take) => take,
                Err(error) => {
                    done.lock().unwrap().1.push(error);
                    continue;
                }
            };
            let compared = take.samples.len() as u64;
            let silent = take
                .samples
                .iter()
                .all(|sample| sample.unsigned_abs() <= FAINT);
            let mut samples = take.samples;
            let repeats_from = take.repeat.map(|repeat| {
                let (start, end) = seam(&samples, repeat);
                samples.truncate(end * 2);
                start
            });
            samples.shrink_to_fit();
            let recording = Arc::new(Recording {
                samples: Samples::Whole(samples),
                channels: 2,
                rate: RATE,
                repeats_from,
            });
            let mut done = done.lock().unwrap();
            done.2 += compared;
            if silent {
                done.4 += 1;
                continue;
            }
            done.3 += usize::from(repeats_from.is_some());
            let effects = [Channel::Ambient, Channel::EffectsA, Channel::EffectsB];
            if sound.port == 0 {
                let bank = done.0.banks.entry(bank_id(assets.bytes(sound.bank)));
                bank.or_default().insert(sound.number, recording);
            } else {
                let key = (effects[sound.port - 1], sound.number);
                done.0.effects.insert(key, recording);
            }
        }
    };
    let workers = std::thread::available_parallelism()
        .map_or(4, usize::from)
        .min(8);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(work);
        }
    });
    let (book, errors, compared, repeating, silent) = done.into_inner().unwrap();
    for error in &errors {
        println!("DIFFERS {error}");
    }
    let songs: usize = book.banks.values().map(BTreeMap::len).sum();
    println!(
        "{songs} songs and {} effects, {repeating} of them repeating, are the same as in C: \
         {compared} samples; {silent} numbers are silent",
        book.effects.len()
    );
    if !errors.is_empty() {
        return Err(format!("{} sounds failed", errors.len()).into());
    }
    if let Some(folder) = folder {
        book.write(&folder)?;
        println!("written to {}", folder.display());
    }
    Ok(())
}
