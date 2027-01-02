//! Takes the music out of the ROM.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::{
    BANKS, CALL, COMMANDS, EFFECT_INSTRUMENTS, EFFECTS_FILE, FIRST_COMMAND, GATES, INFO,
    INSTRUMENTS, MEMORY, NOTE, REST, SAMPLES, VOLUMES, effect, music_file, note_name,
};
use crate::rom::Rom;
use crate::yaml::{Value, map};
use crate::{Folder, Result, ensure};

/// What the chip for sounds has in its memory.
struct Memory(Vec<Option<u8>>);

impl Memory {
    fn load(rom: &Rom, mut at: u32) -> Self {
        let mut all = vec![None; MEMORY];
        loop {
            let (count, to) = (rom.word(at), rom.word(at + 2));
            if count == 0 {
                return Self(all);
            }
            at += 4;
            for (more, byte) in rom.bytes(at, count.into()).into_iter().enumerate() {
                all[usize::from(to) + more] = Some(byte);
            }
            // The data goes on in the upper half of the next bank.
            let end = (at & 0x7fff) + u32::from(count);
            at = (at & !0x7fff) + (end >> 15 << 16) + (end & 0x7fff);
        }
    }

    fn has(&self, at: usize) -> bool {
        self.0[at].is_some()
    }

    fn byte(&self, at: usize) -> u8 {
        self.0[at].unwrap_or_default()
    }

    fn bytes(&self, at: usize, count: usize) -> Vec<u8> {
        (at..at + count).map(|at| self.byte(at)).collect()
    }

    fn word(&self, at: usize) -> usize {
        usize::from(u16::from_le_bytes([self.byte(at), self.byte(at + 1)]))
    }
}

pub fn all(rom: &Rom, folder: &Folder) -> Result {
    for (bank, place) in BANKS {
        let memory = Memory::load(rom, place);
        folder.write(&format!("sound/{bank}.spc"), memory.bytes(0, MEMORY))?;
        folder.write(&music_file(bank), Music::read(&memory, bank)?.write())?;
        // The sounds are with the first part, and stay.
        if bank == BANKS[0].0 {
            samples(&memory, folder)?;
            folder.write(INFO, info(&memory).write())?;
            folder.write(EFFECTS_FILE, effects(&memory)?)?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Songs,
    Song,
    Phrase,
    Pattern,
}

impl Kind {
    const fn name(self) -> &'static str {
        match self {
            Self::Songs => "SongList",
            Self::Song => "Song",
            Self::Phrase => "Phrase",
            Self::Pattern => "Pattern",
        }
    }
}

/// Everything that was found in a bank, by its place. What is not in the bank itself
/// has no text.
struct Music<'a> {
    memory: &'a Memory,
    found: BTreeMap<usize, (Kind, String)>,
    /// What is still to be read.
    open: BTreeSet<usize>,
    songs: BTreeMap<usize, usize>,
}

impl<'a> Music<'a> {
    fn read(memory: &'a Memory, bank: &str) -> Result<Self> {
        const SONGS: usize = 0xd000;
        /// How many songs there are in the banks that do not say it.
        const COUNT: usize = 35;
        const PHRASES: [(&str, &[usize]); 3] = [
            ("intro", &[0xd878, 0xd8a8, 0xd8b8, 0xdf11, 0xe37c]),
            ("indoor", &[0xdc5e, 0xdc6e, 0xe94a]),
            ("ending", &[0x2a10]),
        ];
        const PATTERNS: [(&str, usize); 1] = [("indoor", 0xe905)];
        let (found, open, songs) = (BTreeMap::new(), BTreeSet::new(), BTreeMap::new());
        let mut music = Self {
            memory,
            found,
            open,
            songs,
        };
        let is_first = bank == BANKS[0].0;
        let count = if is_first {
            (memory.word(SONGS) - SONGS) / 2
        } else {
            COUNT
        };
        music.name(SONGS, Kind::Songs)?;
        music.open.remove(&SONGS);
        let mut list = String::new();
        for number in 0..count {
            let song = memory.word(SONGS + number * 2);
            music.songs.insert(song, number);
            list += &(music.name(song, Kind::Song)? + "\n");
        }
        music.found.insert(SONGS, (Kind::Songs, list));
        // Some parts are in use nowhere.
        for phrase in PHRASES
            .iter()
            .filter(|own| own.0 == bank)
            .flat_map(|own| own.1)
        {
            music.name(*phrase, Kind::Phrase)?;
        }
        for (_, pattern) in PATTERNS.iter().filter(|own| own.0 == bank) {
            music.name(*pattern, Kind::Pattern)?;
        }
        while let Some(at) = music.open.pop_first() {
            let kind = music.found[&at].0;
            let text = match kind {
                Kind::Songs => continue,
                Kind::Song => music.song(at)?,
                Kind::Phrase => music.phrase(at)?,
                Kind::Pattern => music.pattern(at)?,
            };
            music.found.insert(at, (kind, text));
        }
        Ok(music)
    }

    /// The name of what is somewhere. It will be read later.
    fn name(&mut self, at: usize, kind: Kind) -> Result<String> {
        if at == 0 {
            return Ok("None".into());
        }
        match self.found.get(&at) {
            Some((own, _)) => ensure!(*own == kind, "{at:#x} is both a {own:?} and a {kind:?}"),
            None => {
                self.found.insert(at, (kind, String::new()));
                if self.memory.has(at) {
                    self.open.insert(at);
                }
            }
        }
        Ok(format!("{}_{at:#x}", kind.name()))
    }

    fn song(&mut self, start: usize) -> Result<String> {
        /// Lower numbers say how often to go back.
        const PHRASE: usize = 0x100;
        let mut text = String::new();
        let mut at = start;
        loop {
            match self.memory.word(at) {
                0 => return Ok(text),
                phrase @ PHRASE.. => text += &(self.name(phrase, Kind::Phrase)? + "\n"),
                times => {
                    let steps = (self.memory.word(at + 2) as i64 - at as i64) / 2;
                    text += &format!("PhraseLoop {times} {steps}\n");
                    at += 2;
                }
            }
            at += 2;
        }
    }

    fn phrase(&mut self, at: usize) -> Result<String> {
        const CHANNELS: usize = 8;
        let places = (0..CHANNELS).map(|channel| self.memory.word(at + channel * 2));
        let places: Vec<_> = places.collect();
        let names = places
            .into_iter()
            .map(|place| Ok(self.name(place, Kind::Pattern)? + "\n"));
        names.collect()
    }

    fn pattern(&mut self, start: usize) -> Result<String> {
        let memory = self.memory;
        let next = self.open.first().copied();
        let mut text = String::new();
        let mut at = start;
        let mut byte = || {
            at += 1;
            memory.byte(at - 1)
        };
        let mut read = 0;
        loop {
            if read > 0 && next == Some(start + read) {
                return Ok(text + "Fallthrough \n");
            }
            let mut code = byte();
            read += 1;
            if code == 0 {
                return Ok(text);
            }
            let (mut length, mut volume) = (None, None);
            for before in [&mut length, &mut volume] {
                if code & NOTE == 0 {
                    *before = Some(code);
                    code = byte();
                    read += 1;
                }
            }
            if code >= FIRST_COMMAND {
                let (name, count) = COMMANDS[usize::from(code - FIRST_COMMAND)];
                let values: Vec<_> = (0..count).map(|_| byte()).collect();
                read += count;
                let values = if name == CALL {
                    let place = usize::from(u16::from_le_bytes([values[0], values[1]]));
                    vec![self.name(place, Kind::Pattern)?, values[2].to_string()]
                } else {
                    values.iter().map(ToString::to_string).collect()
                };
                text += &format!("{name} {}\n", values.join(" "));
            } else {
                text += &note_name(code & !NOTE);
                text += &length.map_or(" --".into(), |length| format!(" {length:2}"));
                text += &volume.map_or(" --\n".into(), |volume| format!(" {volume:2x}\n"));
            }
        }
    }

    fn write(&self) -> String {
        let own = self.found.iter().filter(|(at, _)| self.memory.has(**at));
        own.map(|(at, (kind, text))| {
            let index = match self.songs.get(at) {
                Some(index) if *kind == Kind::Song => format!("# Song index {index}\n"),
                _ => String::new(),
            };
            format!("{index}[{}_{at:#x}]\n{text}\n", kind.name())
        })
        .collect()
    }
}

const SAMPLE_COUNT: usize = 25;
/// Samples come in blocks of so many bytes, which make so many waves.
const BLOCK: usize = 9;
const WAVES: usize = 16;
/// Flags in the first byte of a block.
const LAST: u8 = 1;
const REPEATS: u8 = 2;

fn samples(memory: &Memory, folder: &Folder) -> Result {
    for number in 0..SAMPLE_COUNT {
        let start = memory.word(SAMPLES + number * 4);
        let blocks = (0..).map(|block| start + block * BLOCK);
        let count = { blocks }
            .take_while(|at| memory.byte(*at) & LAST == 0)
            .count()
            + 1;
        let packed = memory.bytes(start, count * BLOCK);
        let waves = unpack(&packed).into_iter().flat_map(i16::to_le_bytes);
        folder.write(
            &format!("sound/sound{number}.pcm"),
            waves.collect::<Vec<_>>(),
        )?;
        folder.write(&format!("sound/sound{number}.pcm.brr"), packed)?;
    }
    Ok(())
}

/// Each wave is given as how much it differs from what the two before it let
/// expect.
fn unpack(packed: &[u8]) -> Vec<i16> {
    const LOUDEST: u8 = 12;
    let (mut last, mut before) = (0_i32, 0_i32);
    let mut all = Vec::new();
    for block in packed.as_chunks::<BLOCK>().0 {
        let (shift, filter) = (block[0] >> 4, block[0] >> 2 & 3);
        for wave in 0..WAVES {
            let pair = block[1 + wave / 2];
            let four = if wave % 2 == 0 { pair >> 4 } else { pair & 0xf };
            let four = i32::from((four << 4).cast_signed() >> 4);
            let own = if shift <= LOUDEST {
                four << shift >> 1
            } else {
                four >> 3 << LOUDEST
            };
            let expected = match filter {
                0 => 0,
                1 => last + (-last >> 4),
                2 => last * 2 + ((-last * 3) >> 5) - before + (before >> 4),
                _ => last * 2 + ((-last * 13) >> 6) - before + ((before * 3) >> 4),
            };
            let sum = (own + expected).clamp(i16::MIN.into(), i16::MAX.into());
            // Fifteen bits are kept.
            before = last;
            last = (sum & 0x3fff) - (sum & 0x4000);
            all.push((last * 2) as i16);
        }
    }
    all
}

/// How instruments sound.
fn info(memory: &Memory) -> Value {
    /// These are the same sounds as others.
    const SAME: [(usize, usize); 2] = [(10, 9), (20, 19)];
    const COUNT: usize = 25;
    let samples = (0..SAMPLE_COUNT).map(|number| {
        let own = SAME
            .iter()
            .find(|same| same.0 == number)
            .map_or(number, |same| same.1);
        let mut sample = map! { "file": format!("sound/sound{own}.pcm") };
        let at = SAMPLES + number * 4;
        let (start, again) = (memory.word(at), memory.word(at + 2));
        if memory.byte(start) & REPEATS != 0 {
            sample.add("repeat", ((again - start) / BLOCK * WAVES) as i64);
        }
        sample
    });
    let add_envelope = |value: &mut Value, at: usize| {
        let (start, sustain) = (memory.byte(at), memory.byte(at + 1));
        value.add("decay", start >> 4 & 7);
        value.add("attack", start & 0xf);
        value.add("sustain_level", sustain >> 5);
        value.add("sustain_rate", sustain & 0x1f);
        value.add("vxgain", memory.byte(at + 2));
    };
    let instruments = (0..COUNT).map(|number| {
        let at = INSTRUMENTS + number * 6;
        let mut value = map! { "sample": memory.byte(at) };
        add_envelope(&mut value, at + 1);
        value.add(
            "pitch_base",
            u16::from_be_bytes([memory.byte(at + 4), memory.byte(at + 5)]),
        );
        value
    });
    let effect_instruments = (0..COUNT).map(|number| {
        let at = EFFECT_INSTRUMENTS + number * 9;
        let mut value = map! {
            "voll": memory.byte(at),
            "volr": memory.byte(at + 1),
            "pitch": memory.word(at + 2) as i64,
            "sample": memory.byte(at + 4),
        };
        add_envelope(&mut value, at + 5);
        value.add("pitch_base", memory.byte(at + 8));
        value
    });
    map! {
        "samples": samples.collect::<Vec<_>>(),
        "instruments": instruments.collect::<Vec<_>>(),
        "note_gate_off": memory.bytes(GATES, VOLUMES - GATES),
        "note_volume": memory.bytes(VOLUMES, 16),
        "sfx_instruments": effect_instruments.collect::<Vec<_>>(),
    }
}

/// The lists of sounds: their places, names and how many there are.
const LISTS: [(usize, &str, usize); 3] = [
    (0x17c0, "SfxPort1", 32),
    (0x1820, "SfxPort2", 63),
    (0x191c, "SfxPort3", 63),
];

fn effects(memory: &Memory) -> Result<String> {
    /// Sounds that are in no list.
    const OTHERS: [usize; 17] = [
        0x1a5b, 0x1d1c, 0x1ee2, 0x1f13, 0x1f1c, 0x252d, 0x2533, 0x26a2, 0x277e, 0x279d, 0x27c9,
        0x27f6, 0x2807, 0x2818, 0x2829, 0x2831, 0x284a,
    ];
    let mut text = String::new();
    let mut found = BTreeSet::from(OTHERS);
    for (place, name, count) in LISTS {
        text += &format!("[{name}_{place:#x}]\n");
        for number in 0..count {
            let at = memory.word(place + number * 2);
            let next = memory.byte(place + count * 2 + number);
            text += &if at == 0 {
                "None".into()
            } else {
                format!("Sfx_{at:#x}")
            };
            text += &format!(",{next}");
            // The first list says nothing of echoes.
            if name != LISTS[0].1 {
                text += &format!(",{}", memory.byte(place + count * 3 + number));
            }
            text.push('\n');
            if at != 0 {
                found.insert(at);
            }
        }
        text.push('\n');
    }
    let mut all = found.iter().peekable();
    while let Some(at) = all.next() {
        text += &format!(
            "[Sfx_{at:#x}]\n{}\n",
            effect_text(memory, *at, all.peek().copied())?
        );
    }
    Ok(text)
}

fn effect_text(memory: &Memory, mut at: usize, end: Option<&usize>) -> Result<String> {
    let mut text = String::new();
    let mut line = |words: std::fmt::Arguments<'_>| writeln!(text, "{words}").expect("it has room");
    loop {
        if Some(&at) == end {
            line(format_args!("Fallthrough"));
            return Ok(text);
        }
        let mut byte = || {
            at += 1;
            memory.byte(at - 1)
        };
        let mut code = byte();
        if code == 0 {
            return Ok(text);
        }
        // How long it is, and how loud at the left and right.
        let mut before = [None; 3];
        for own in &mut before {
            if code & NOTE == 0 {
                *own = Some(code);
                code = byte();
            } else {
                break;
            }
        }
        let (note, slides) = match code {
            effect::INSTRUMENT | effect::RESTART => {
                ensure!(before == [None; 3], "{at:#x}: this has no length");
                if code == effect::RESTART {
                    line(format_args!("Restart"));
                    return Ok(text);
                }
                line(format_args!("SetInstrument {}", byte()));
                continue;
            }
            effect::SLIDE => (None, true),
            effect::NOTE_SLIDE => (Some(byte()), true),
            _ => (Some(code), false),
        };
        let note = note.map(|note| note & !NOTE);
        ensure!(
            note.is_none_or(|note| note <= REST),
            "{at:#x}: {note:?} is not a note"
        );
        let note = note.map_or(".  ".into(), note_name);
        let length = before[0].map_or("--".into(), |length| format!("{length:2}"));
        let [left, right] =
            [1, 2].map(|own| before[own].map_or("---".into(), |volume| format!("{volume:3}")));
        let slide = if slides {
            format!(" PitchSlide {} {} {}", byte(), byte(), byte())
        } else {
            String::new()
        };
        line(format_args!("{note} {length} {left} {right}{slide}"));
    }
}
