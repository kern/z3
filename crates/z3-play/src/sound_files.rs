//! Reads and writes a [`SoundBook`] as a folder of WAV files, which any sound
//! editor can change.
//!
//! ```text
//! songs/05.wav                      song 5
//! banks/00112233aabbccdd/05.wav     song 5 where the game loads that bank
//! ambient/01.wav effects-a/01.wav effects-b/01.wav
//! own/123456.wav                    the quest's own recordings
//! ```
//!
//! A file's first loop, which editors keep in a `smpl` chunk, says where the
//! recording goes on after its end.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Error, ErrorKind};
use std::path::Path;
use std::sync::Arc;

use crate::sound::{Channel, Recording, Samples, SoundBook};

const CHANNELS: [(Channel, &str); 3] = [
    (Channel::Ambient, "ambient"),
    (Channel::EffectsA, "effects-a"),
    (Channel::EffectsB, "effects-b"),
];

const WHOLE: u16 = 1;
const REAL: u16 = 3;
/// The real kind is in the first bytes of a longer header.
const EXTENDED: u16 = 0xfffe;

fn invalid(why: &str) -> Error {
    Error::new(ErrorKind::InvalidData, why)
}

fn short(bytes: &[u8], at: usize) -> io::Result<u16> {
    let bytes = bytes.get(at..at + 2).ok_or_else(|| invalid("cut off"))?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn long(bytes: &[u8], at: usize) -> io::Result<u32> {
    Ok(u32::from(short(bytes, at)?) | u32::from(short(bytes, at + 2)?) << 16)
}

impl Recording {
    /// # Errors
    /// Fails for anything but whole 16-bit and real 32-bit samples.
    pub fn from_wav(bytes: &[u8]) -> io::Result<Self> {
        if bytes.get(..4) != Some(b"RIFF") || bytes.get(8..12) != Some(b"WAVE") {
            return Err(invalid("not a WAV file"));
        }
        let (mut format, mut samples, mut repeats) = (None, None, None);
        let mut rest = &bytes[12..];
        while rest.len() >= 8 {
            let size = long(rest, 4)? as usize;
            let chunk = rest[8..].get(..size).ok_or_else(|| invalid("cut off"))?;
            match &rest[..4] {
                b"fmt " => {
                    let kind = match short(chunk, 0)? {
                        EXTENDED => short(chunk, 24)?,
                        kind => kind,
                    };
                    let channels = usize::from(short(chunk, 2)?);
                    format = Some((kind, channels, long(chunk, 4)?, short(chunk, 14)?));
                }
                b"data" => samples = Some(chunk),
                b"smpl" if long(chunk, 28)? > 0 => {
                    let (start, last) = (long(chunk, 44)?, long(chunk, 48)?);
                    repeats = Some((start as usize, last as usize + 1));
                }
                _ => {}
            }
            rest = rest.get(8 + size + size % 2..).unwrap_or_default();
        }
        let (kind, channels, rate, bits) = format.ok_or_else(|| invalid("no format"))?;
        let samples = samples.ok_or_else(|| invalid("no samples"))?;
        if channels == 0 || rate == 0 {
            return Err(invalid("no channels or rate"));
        }
        let mut samples = match (kind, bits) {
            (WHOLE, 16) => {
                let samples = samples.as_chunks().0.iter();
                Samples::Whole(samples.map(|&value| i16::from_le_bytes(value)).collect())
            }
            (REAL, 32) => {
                let samples = samples.as_chunks().0.iter();
                Samples::Real(samples.map(|&value| f32::from_le_bytes(value)).collect())
            }
            _ => return Err(invalid("samples must be 16 bits, or 32 bits with a point")),
        };
        let length = samples.len() / channels;
        let end = repeats.map_or(length, |(_, end)| end);
        if end > length || repeats.is_some_and(|(start, end)| start >= end) {
            return Err(invalid("the loop is outside the recording"));
        }
        match &mut samples {
            Samples::Whole(samples) => samples.truncate(end * channels),
            Samples::Real(samples) => samples.truncate(end * channels),
        }
        Ok(Self {
            samples,
            channels,
            rate,
            repeats_from: repeats.map(|(start, _)| start),
        })
    }

    /// # Panics
    /// Panics for more than 4 GiB of samples or 65,535 channels.
    #[must_use]
    pub fn to_wav(&self) -> Vec<u8> {
        let (kind, data) = match &self.samples {
            Samples::Whole(samples) => {
                let bytes = samples.iter().flat_map(|value| value.to_le_bytes());
                (WHOLE, bytes.collect::<Vec<u8>>())
            }
            Samples::Real(samples) => {
                let bytes = samples.iter().flat_map(|value| value.to_le_bytes());
                (REAL, bytes.collect())
            }
        };
        let bits: u16 = if kind == WHOLE { 16 } else { 32 };
        let channels = u16::try_from(self.channels).expect("too many channels");
        let moment = u32::from(channels) * u32::from(bits / 8);
        let number = |value: usize| u32::try_from(value).expect("too long");
        let mut format = Vec::new();
        format.extend(kind.to_le_bytes());
        format.extend(channels.to_le_bytes());
        format.extend(self.rate.to_le_bytes());
        format.extend((self.rate * moment).to_le_bytes());
        format.extend((moment as u16).to_le_bytes());
        format.extend(bits.to_le_bytes());
        let mut chunks = vec![(b"fmt ", format), (b"data", data)];
        if let Some(start) = self.repeats_from {
            let last = number(self.samples.len() / self.channels - 1);
            let fields = [0, 0, 0, 60, 0, 0, 0, 1, 0, 0, 0, number(start), last, 0, 0];
            let bytes = fields.iter().flat_map(|field: &u32| field.to_le_bytes());
            chunks.push((b"smpl", bytes.collect()));
        }
        let mut body = b"WAVE".to_vec();
        for (name, mut chunk) in chunks {
            body.extend(name);
            body.extend(number(chunk.len()).to_le_bytes());
            body.append(&mut chunk);
            body.resize(body.len().next_multiple_of(2), 0);
        }
        [&b"RIFF"[..], &number(body.len()).to_le_bytes(), &body].concat()
    }
}

/// The recordings in a folder, by the number that is their name.
fn read_folder(
    folder: &Path,
    parse: impl Fn(&str) -> Option<u64>,
) -> io::Result<BTreeMap<u64, Arc<Recording>>> {
    let mut found = BTreeMap::new();
    let entries = match fs::read_dir(folder) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(found),
        entries => entries?,
    };
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_none_or(|kind| kind != "wav") {
            continue;
        }
        let named =
            |error: &dyn std::fmt::Display| invalid(&format!("{}: {error}", path.display()));
        let name = path.file_stem().and_then(|name| name.to_str());
        let number = name.and_then(&parse);
        let number = number.ok_or_else(|| named(&"the name must be a number"))?;
        let recording = Recording::from_wav(&fs::read(&path)?).map_err(|error| named(&error))?;
        found.insert(number, Arc::new(recording));
    }
    Ok(found)
}

/// Recordings the game asks for with one byte.
fn read_numbered(folder: &Path) -> io::Result<BTreeMap<u8, Arc<Recording>>> {
    let byte = |name: &str| name.parse::<u8>().ok().map(u64::from);
    let found = read_folder(folder, byte)?.into_iter();
    Ok(found.map(|(number, sound)| (number as u8, sound)).collect())
}

fn write_folder<'a>(
    folder: &Path,
    recordings: impl Iterator<Item = (u64, &'a Arc<Recording>)>,
) -> io::Result<()> {
    for (number, recording) in recordings {
        fs::create_dir_all(folder)?;
        let path = folder.join(format!("{number:02}.wav"));
        fs::write(path, recording.to_wav())?;
    }
    Ok(())
}

impl SoundBook {
    /// # Errors
    /// Fails if a file cannot be read or is not a recording.
    pub fn read(folder: &Path) -> io::Result<Self> {
        let mut book = Self {
            songs: read_numbered(&folder.join("songs"))?,
            own: read_folder(&folder.join("own"), |name| name.parse().ok())?,
            ..Self::default()
        };
        for (channel, name) in CHANNELS {
            let effects = read_numbered(&folder.join(name))?.into_iter();
            book.effects
                .extend(effects.map(|(number, sound)| ((channel, number), sound)));
        }
        let banks = folder.join("banks");
        if banks.exists() {
            for entry in fs::read_dir(banks)? {
                let path = entry?.path();
                let name = path.file_name().and_then(|name| name.to_str());
                let id = name.and_then(|name| u64::from_str_radix(name, 16).ok());
                if let (Some(id), true) = (id, path.is_dir()) {
                    book.banks.insert(id, read_numbered(&path)?);
                }
            }
        }
        Ok(book)
    }

    /// # Errors
    /// Fails if a file cannot be written.
    pub fn write(&self, folder: &Path) -> io::Result<()> {
        fn wide(
            songs: &BTreeMap<u8, Arc<Recording>>,
        ) -> impl Iterator<Item = (u64, &Arc<Recording>)> {
            songs
                .iter()
                .map(|(&number, song)| (u64::from(number), song))
        }
        write_folder(&folder.join("songs"), wide(&self.songs))?;
        for (id, songs) in &self.banks {
            write_folder(&folder.join(format!("banks/{id:016x}")), wide(songs))?;
        }
        for (channel, name) in CHANNELS {
            let effects = self.effects.iter();
            let effects = effects.filter(|((its_channel, _), _)| *its_channel == channel);
            let effects = effects.map(|(&(_, number), sound)| (u64::from(number), sound));
            write_folder(&folder.join(name), effects)?;
        }
        let own = self.own.iter().map(|(&number, sound)| (number, sound));
        write_folder(&folder.join("own"), own)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_keeps_every_recording() {
        let whole = Arc::new(Recording {
            samples: Samples::Whole(vec![1, -2, 3, i16::MIN, 5, i16::MAX]),
            channels: 2,
            rate: 32_040,
            repeats_from: Some(1),
        });
        let real = Arc::new(Recording {
            samples: Samples::Real(vec![0.5, -0.25, 1.0]),
            channels: 1,
            rate: 192_000,
            repeats_from: None,
        });
        let mut book = SoundBook::default();
        book.songs.insert(5, whole.clone());
        let songs = BTreeMap::from([(5, real.clone())]);
        book.banks.insert(u64::MAX - 1, songs);
        book.effects.insert((Channel::Ambient, 1), whole.clone());
        book.effects.insert((Channel::EffectsB, 63), real);
        book.own.insert(u64::MAX, whole);
        let folder = std::env::temp_dir().join(format!("z3-sounds-{}", std::process::id()));
        book.write(&folder).unwrap();
        let again = SoundBook::read(&folder).unwrap();
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(
            (again.songs, again.banks, again.effects, again.own),
            (book.songs, book.banks, book.effects, book.own)
        );
        assert!(Recording::from_wav(b"RIFF....WAVE").is_err());
    }
}
