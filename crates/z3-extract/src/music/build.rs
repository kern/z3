//! Builds the music from its files, as the chip for sounds needs it.

use std::collections::HashMap;

use super::{
    BANKS, CALL, COMMANDS, EFFECT_INSTRUMENTS, EFFECTS_FILE, FIRST_COMMAND, GATES, INFO,
    INSTRUMENTS, MEMORY, NOTE, SAMPLES, VOLUMES, effect, music_file, note,
};
use crate::assets::Assets;
use crate::yaml::{self, Value};
use crate::{Folder, Result, ensure};

pub fn all(assets: &mut Assets, folder: &Folder) -> Result {
    for (bank, _) in BANKS {
        let memory = build(folder, bank)?;
        let original = folder.read(&format!("sound/{bank}.spc"))?;
        let differs = { memory.0.iter().zip(original).enumerate() }
            .find(|(_, (own, original))| own.is_some_and(|own| own != *original));
        if let Some((at, _)) = differs {
            return Err(format!(
                "{}: {at:#x} is not as in the original. Changed music cannot be built.",
                music_file(bank)
            ));
        }
        assets.add_bytes(&format!("kSoundBank_{bank}"), memory.loadable())?;
    }
    Ok(())
}

/// A part with its name, and the lines that come after it.
struct Part<'a> {
    name: &'a str,
    place: usize,
    lines: Vec<&'a str>,
}

fn parts(text: &str) -> Result<Vec<Part<'_>>> {
    let mut all = Vec::<Part<'_>>::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            let name = line
                .trim_matches(['[', ']'])
                .split(' ')
                .next()
                .unwrap_or_default();
            let place = name.split_once("_0x");
            let place = place.and_then(|(_, place)| usize::from_str_radix(place, 16).ok());
            let place = place.ok_or_else(|| format!("{name} does not end with its place"))?;
            all.push(Part {
                name,
                place,
                lines: Vec::new(),
            });
        } else {
            all.last_mut()
                .ok_or_else(|| format!("`{line}` belongs to nothing"))?
                .lines
                .push(line);
        }
    }
    Ok(all)
}

struct Memory(Vec<Option<u8>>);

impl Memory {
    fn set(&mut self, at: usize, bytes: &[u8]) -> Result {
        let own = self.0.get_mut(at..at + bytes.len());
        let own = own.ok_or_else(|| format!("{at:#x} is after the end of the memory"))?;
        own.iter_mut()
            .zip(bytes)
            .for_each(|(own, byte)| *own = Some(*byte));
        Ok(())
    }

    /// All that is set: how much there is without a gap, where, and the bytes.
    fn loadable(&self) -> Vec<u8> {
        let mut all = Vec::new();
        let mut at = 0;
        for run in self.0.chunk_by(|one, next| one.is_some() == next.is_some()) {
            let bytes: Vec<u8> = run.iter().flatten().copied().collect();
            if !bytes.is_empty() {
                all.extend((bytes.len() as u16).to_le_bytes());
                all.extend((at as u16).to_le_bytes());
                all.extend(bytes);
            }
            at += run.len();
        }
        all.extend([0; 2]);
        all
    }
}

/// Writes one thing after the other.
struct Writer<'a> {
    memory: Memory,
    at: Option<usize>,
    places: HashMap<&'a str, usize>,
    /// Where the place of something has to be written as soon as it is known.
    links: Vec<(usize, &'a str)>,
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T> {
    text.trim()
        .parse()
        .map_err(|_| format!("{text} is not a number that fits"))
}

fn build(folder: &Folder, bank: &str) -> Result<Memory> {
    const INTRO: &str = BANKS[0].0;
    /// This song is in all banks, but only the first has it.
    const SHARED: (&str, &str, usize) = ("indoor", "Song_0x2880", 0x2880);
    let mut files = vec![(music_file(bank), folder.text(&music_file(bank))?)];
    let memory = Memory(vec![None; MEMORY]);
    let (places, links) = (HashMap::new(), Vec::new());
    let mut writer = Writer {
        memory,
        at: None,
        places,
        links,
    };
    if bank == INTRO {
        files.push((EFFECTS_FILE.into(), folder.text(EFFECTS_FILE)?));
        instruments(&mut writer.memory, folder).map_err(|error| format!("{INFO}: {error}"))?;
    }
    let mut all = Vec::new();
    for (name, text) in &files {
        all.extend(parts(text).map_err(|error| format!("{name}: {error}"))?);
    }
    all.sort_by_key(|part| part.place);
    for part in &all {
        writer
            .part(part)
            .map_err(|error| format!("{}: {error}", part.name))?;
    }
    if bank == SHARED.0 {
        writer.places.insert(SHARED.1, SHARED.2);
    }
    for (at, name) in writer.links {
        let place = writer
            .places
            .get(name)
            .ok_or_else(|| format!("there is no {name}"))?;
        writer.memory.set(at, &(*place as u16).to_le_bytes())?;
    }
    Ok(writer.memory)
}

impl<'a> Writer<'a> {
    fn put(&mut self, bytes: &[u8]) -> Result {
        let at = self.at.ok_or("this is nowhere")?;
        let is_free = self
            .memory
            .0
            .iter()
            .skip(at)
            .take(bytes.len())
            .all(Option::is_none);
        ensure!(is_free, "there is something at {at:#x} already");
        self.at = Some(at + bytes.len());
        self.memory.set(at, bytes)
    }

    fn link(&mut self, name: &'a str) -> Result {
        if name != "None" {
            self.links.push((self.at.ok_or("this is nowhere")?, name));
        }
        self.put(&[0; 2])
    }

    fn part(&mut self, part: &Part<'a>) -> Result {
        /// Something can start here without following what was before.
        const STARTS: [usize; 3] = [0x2b00, 0x2880, 0xd000];
        if self.at.is_none() || STARTS.contains(&part.place) {
            self.at = Some(part.place);
        }
        let at = self.at.unwrap_or_default();
        ensure!(at == part.place, "this would be at {at:#x}");
        ensure!(
            self.places.insert(part.name, at).is_none(),
            "this is there twice"
        );
        let kind = part.name.split('_').next().unwrap_or_default();
        match kind {
            "SongList" => part.lines.iter().try_for_each(|song| self.link(song)),
            "Song" => self.song(&part.lines),
            "Phrase" => {
                ensure!(part.lines.len() == 8, "there are eight channels");
                part.lines.iter().try_for_each(|pattern| self.link(pattern))
            }
            "Pattern" => self.pattern(&part.lines),
            "Sfx" => self.effect(&part.lines),
            _ if kind.starts_with("SfxPort") => self.effect_list(&part.lines),
            _ => Err("this is not known".into()),
        }
    }

    fn song(&mut self, lines: &[&'a str]) -> Result {
        for line in lines {
            let words: Vec<_> = line.split(' ').collect();
            if let ["PhraseLoop", times, back] = *words {
                let at = self.at.unwrap_or_default() as i64 + number::<i64>(back)? * 2;
                let [low, high] = (at as u16).to_le_bytes();
                self.put(&[number(times)?, 0, low, high])?;
            } else {
                self.link(words[0])?;
            }
        }
        self.put(&[0; 2])
    }

    fn pattern(&mut self, lines: &[&'a str]) -> Result {
        for (place, line) in lines.iter().enumerate() {
            let words: Vec<_> = line.split_whitespace().collect();
            let (name, values) = words.split_first().ok_or("there is nothing in this line")?;
            let command = COMMANDS.iter().position(|command| command.0 == *name);
            if *name == "Fallthrough" {
                ensure!(place + 1 == lines.len(), "nothing comes after Fallthrough");
                return Ok(());
            } else if let (CALL, [pattern, times]) = (*name, values) {
                self.put(&[FIRST_COMMAND + command.unwrap_or_default() as u8])?;
                self.link(pattern)?;
                self.put(&[number(times)?])?;
            } else if let Some(command) = command {
                let values: Result<Vec<u8>> = values.iter().map(|value| number(value)).collect();
                let values = values?;
                ensure!(
                    values.len() == COMMANDS[command].1,
                    "{line}: the numbers are not right"
                );
                self.put(&[FIRST_COMMAND + command as u8])?;
                self.put(&values)?;
            } else if let (Some(note), [length, volume]) = (note(name), values) {
                if *length != "--" {
                    self.put(&[number(length)?])?;
                }
                if *volume != "--" {
                    let volume = u8::from_str_radix(volume, 16);
                    self.put(&[volume.map_err(|_| format!("{line}: the volume is wrong"))?])?;
                }
                self.put(&[NOTE | note])?;
            } else {
                return Err(format!("{line} is not known"));
            }
        }
        self.put(&[0])
    }

    /// The sounds, what comes after each, and how each echoes.
    fn effect_list(&mut self, lines: &[&'a str]) -> Result {
        let (mut next, mut echoes) = (Vec::new(), Vec::new());
        for line in lines {
            let mut words = line.split(',');
            self.link(words.next().unwrap_or_default())?;
            next.push(number(
                words.next().ok_or_else(|| format!("{line} is too short"))?,
            )?);
            if let Some(echo) = words.next() {
                echoes.push(number(echo)?);
            }
        }
        ensure!(
            echoes.is_empty() || echoes.len() == lines.len(),
            "some have no echo"
        );
        self.put(&next)?;
        self.put(&echoes)
    }

    fn effect(&mut self, lines: &[&str]) -> Result {
        for (place, line) in lines.iter().enumerate() {
            let is_last = place + 1 == lines.len();
            let words: Vec<_> = line.split_whitespace().collect();
            match *words {
                ["SetInstrument", instrument] => {
                    self.put(&[effect::INSTRUMENT, number(instrument)?])?;
                }
                ["Restart" | "Fallthrough"] => {
                    ensure!(is_last, "nothing comes after {line}");
                    return if *line == "Restart" {
                        self.put(&[effect::RESTART])
                    } else {
                        Ok(())
                    };
                }
                [name, length, left, right, ref slide @ ..] => {
                    let own = if name == "." {
                        None
                    } else {
                        let note =
                            note(name).ok_or_else(|| format!("{line}: there is no such note"))?;
                        Some(NOTE | note)
                    };
                    // Each of these needs the one before.
                    let before = [(length, "--"), (left, "---"), (right, "---")];
                    for (value, _) in before.into_iter().take_while(|(value, none)| value != none) {
                        self.put(&[number(value)?])?;
                    }
                    match (slide, own) {
                        (["PitchSlide", wait, steps, to], own) => {
                            match own {
                                Some(note) => self.put(&[effect::NOTE_SLIDE, note])?,
                                None => self.put(&[effect::SLIDE])?,
                            }
                            self.put(&[number(wait)?, number(steps)?, number(to)?])?;
                        }
                        ([], Some(note)) => self.put(&[note])?,
                        _ => return Err(format!("{line} is not known")),
                    }
                }
                _ => return Err(format!("{line} is not known")),
            }
        }
        self.put(&[0])
    }
}

/// Writes the sounds of instruments, and how they are played.
fn instruments(memory: &mut Memory, folder: &Folder) -> Result {
    const START: usize = 0x4000;
    const BLOCK: i64 = 9;
    const WAVES: i64 = 16;
    /// Places for samples that are not used.
    const UNUSED: (usize, usize) = (0x3c64, 12);
    let info = yaml::read(&folder.text(INFO)?)?;
    let byte = |value: i64| u8::try_from(value).map_err(|_| format!("{value} does not fit a byte"));
    let word =
        |value: i64| u16::try_from(value).map_err(|_| format!("{value} does not fit a word"));
    let mut at = START;
    let mut samples = HashMap::new();
    for (number, sample) in info.get("samples")?.list()?.iter().enumerate() {
        let file = sample.get("file")?.text()?;
        let start = match samples.get(file) {
            Some(start) => *start,
            None => {
                let packed = folder.read(&format!("{file}.brr"))?;
                memory.set(at, &packed)?;
                samples.insert(file, at);
                at += packed.len();
                at - packed.len()
            }
        };
        let again = match sample.find("repeat") {
            Some(repeat) => start as i64 + repeat.number()? / WAVES * BLOCK,
            None => at as i64,
        };
        let place = SAMPLES + number * 4;
        memory.set(place, &word(start as i64)?.to_le_bytes())?;
        memory.set(place + 2, &word(again)?.to_le_bytes())?;
    }
    memory.set(UNUSED.0, &[u8::MAX; UNUSED.1])?;
    let envelope = |value: &Value| -> Result<[u8; 3]> {
        Ok([
            byte(0x80 | value.of("decay")? << 4 | value.of("attack")?)?,
            byte(value.of("sustain_level")? << 5 | value.of("sustain_rate")?)?,
            byte(value.of("vxgain")?)?,
        ])
    };
    for (number, value) in info.get("instruments")?.list()?.iter().enumerate() {
        let place = INSTRUMENTS + number * 6;
        memory.set(place, &[byte(value.of("sample")?)?])?;
        memory.set(place + 1, &envelope(value)?)?;
        memory.set(place + 4, &word(value.of("pitch_base")?)?.to_be_bytes())?;
    }
    for (name, place) in [("note_gate_off", GATES), ("note_volume", VOLUMES)] {
        let values = info
            .get(name)?
            .list()?
            .iter()
            .map(|value| byte(value.number()?));
        memory.set(place, &values.collect::<Result<Vec<_>>>()?)?;
    }
    for (number, value) in info.get("sfx_instruments")?.list()?.iter().enumerate() {
        let place = EFFECT_INSTRUMENTS + number * 9;
        let [low, high] = word(value.of("pitch")?)?.to_le_bytes();
        let [left, right] = [byte(value.of("voll")?)?, byte(value.of("volr")?)?];
        memory.set(place, &[left, right, low, high, byte(value.of("sample")?)?])?;
        memory.set(place + 5, &envelope(value)?)?;
        memory.set(place + 8, &[byte(value.of("pitch_base")?)?])?;
    }
    Ok(())
}
