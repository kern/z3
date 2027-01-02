//! Packs MSU music for the C version.
//!
//! An `.opuz` file starts with `OPUZ` and its version, 0. Then comes, for each part
//! that is played: where it is in the file, how many waves to play, and how many to
//! leave out at the start, with flags for where to repeat from and for the last
//! part. The packed music follows.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::opus::{Encoder, FRAME};
use crate::resample::{CHANNELS, resample};
use crate::{Result, read, write};

const TRACKS: usize = 114;
/// These are played only once.
const ONCE: [usize; 8] = [1, 8, 10, 15, 19, 29, 33, 34];

/// Packs all tracks that are in a folder.
pub fn all(folder: &Path) -> Result {
    let next = AtomicUsize::new(1);
    let work = || {
        let mut failed = Vec::new();
        loop {
            let track = next.fetch_add(1, Ordering::Relaxed);
            if track > TRACKS {
                return failed;
            }
            let file = folder.join(format!("ALttP-msu-Deluxe-{track}.pcm"));
            failed.extend(convert(&file, !ONCE.contains(&track)).err());
        }
    };
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let failed = std::thread::scope(|scope| {
        let all: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        all.into_iter()
            .flat_map(|own| own.join().expect("no thread fails"))
            .collect::<Vec<_>>()
    });
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("\n"))
    }
}

fn convert(file: &Path, repeats: bool) -> Result {
    let data = read(file)?;
    println!("Converting {}", file.display());
    let packed = pack(&data, repeats).map_err(|error| format!("{}: {error}", file.display()))?;
    let name: PathBuf = file.with_extension("opuz");
    write(&name, packed)
}

fn pack(data: &[u8], repeats: bool) -> Result<Vec<u8>> {
    const MARK: &[u8] = b"MSU1";
    const LOUDEST: f32 = 32768.0;
    let music = data.strip_prefix(MARK).ok_or("this is not MSU music")?;
    let (again, music) = music.split_first_chunk().ok_or("the file is too short")?;
    // The repeat is at a time, which is at another wave after the change of rate.
    let again = (u64::from(u32::from_le_bytes(*again)) * 48000 / 44100) as usize;
    let wave = |bytes: &[u8; 2]| f32::from(i16::from_le_bytes(*bytes)) / LOUDEST;
    let waves: Vec<[f32; CHANNELS]> = music
        .as_chunks::<4>()
        .0
        .iter()
        .map(|[a, b, c, d]| [wave(&[*a, *b]), wave(&[*c, *d])])
        .collect();
    pack_waves(resample(&waves), repeats.then_some(again))
}

/// A part that is played.
struct Part {
    start: usize,
    is_repeat: bool,
}

fn pack_waves(mut waves: Vec<[f32; CHANNELS]>, again: Option<usize>) -> Result<Vec<u8>> {
    const REPEAT: usize = 0x4000;
    const LAST: usize = 0x8000;
    const PART_SIZE: usize = 10;
    let count = waves.len();
    let mut encoder = Encoder::new()?;
    waves.resize(
        (count + encoder.lookahead).next_multiple_of(FRAME),
        [0.0; CHANNELS],
    );
    let (mut places, mut music) = (Vec::new(), Vec::new());
    for frame in waves.as_chunks::<FRAME>().0 {
        places.push(music.len());
        add_frame(&mut music, &encoder.encode(frame)?);
    }
    let mut parts = vec![Part {
        start: 0,
        is_repeat: false,
    }];
    parts.extend(again.map(|start| Part {
        start,
        is_repeat: true,
    }));
    let mut file = b"OPUZ".to_vec();
    file.extend(0_u32.to_le_bytes());
    let before = file.len() + parts.len() * PART_SIZE;
    for (number, Part { start, is_repeat }) in parts.iter().enumerate() {
        let frame = (start / FRAME).min(places.len().saturating_sub(1));
        let place = places.get(frame).ok_or("there is no music in it")?;
        let skip = encoder.lookahead + start - frame * FRAME;
        let length = count
            .checked_sub(*start)
            .ok_or("the repeat is after the end")?;
        let flags =
            if *is_repeat { REPEAT } else { 0 } | if number + 1 == parts.len() { LAST } else { 0 };
        file.extend(((before + place) as u32).to_le_bytes());
        file.extend((length as u32).to_le_bytes());
        file.extend(((skip | flags) as u16).to_le_bytes());
    }
    file.extend(music);
    Ok(file)
}

/// Adds a frame after its length. Nearly all frames start with the same byte, which
/// is left out.
fn add_frame(music: &mut Vec<u8>, frame: &[u8]) {
    const USUAL: u8 = 0xfc;
    const LEFT_OUT: u16 = 0x8000;
    let (frame, flag) = match frame {
        [USUAL, rest @ ..] => (rest, LEFT_OUT),
        _ => (frame, 0),
    };
    music.extend((frame.len() as u16 | flag).to_le_bytes());
    music.extend(frame);
}
