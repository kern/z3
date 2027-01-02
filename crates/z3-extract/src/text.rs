//! What people say. In the ROM each letter, word or command is a number.

use crate::assets::{Assets, pack};
use crate::languages::{AMERICAN, Language, WORDS, Writes, language};
use crate::rom::Rom;
use crate::{Folder, Result, ensure, font};

/// The end of a text.
const STOP: u8 = 0x7f;

/// All texts, one in each line after its number.
pub fn list(rom: &Rom) -> String {
    /// The European versions have one text less, which comes after this one.
    const MISSING: usize = 4;
    const COUNT: usize = 396;
    const TEXT: &str = "[Speed 00]0- [Number 00]. 1- [Number 01][2]2- [Number 02]. 3- [Number 03]";
    let mut texts = read(rom);
    if texts.len() == COUNT {
        texts.insert(MISSING, TEXT.to_string());
    }
    let rows = (1..).zip(texts);
    rows.map(|(number, text)| format!("{number}: {text}\n"))
        .collect()
}

fn read(rom: &Rom) -> Vec<String> {
    /// The Portuguese translation does not say where its texts end.
    const PORTUGUESE: (&str, usize) = ("pt", 397);
    let Language {
        letters,
        words,
        texts,
        escape,
        codes,
        ..
    } = rom.language;
    let [mut at, second] = *texts;
    let next = |at: &mut u32| {
        *at += 1;
        rom.byte(*at - 1)
    };
    let mut all = Vec::new();
    let mut text = String::new();
    loop {
        let code = next(&mut at);
        if code == STOP {
            all.push(std::mem::take(&mut text));
            if (rom.language.name, all.len()) == PORTUGUESE {
                return all;
            }
        } else if code < codes.commands {
            let letter = if Some(code) == *escape {
                next(&mut at)
            } else {
                code
            };
            text += letters[usize::from(letter)];
        } else if code < codes.other_half {
            match codes.names[usize::from(code - codes.commands)] {
                (name, true) => text += &format!("[{name} {:02}]", next(&mut at)),
                (name, false) => text += &format!("[{name}]"),
            }
        } else if code == codes.end {
            return all;
        } else if code == codes.other_half {
            at = second;
            text.clear();
        } else if code >= codes.words {
            text += words[usize::from(code - codes.words)];
        }
    }
}

/// Adds the texts and letters of the American version, and of others if there are
/// files for them.
pub fn build(assets: &mut Assets, folder: &Folder, others: &[&'static Language]) -> Result {
    /// How the game has to read a language.
    const NEW: u8 = 1;
    const TRANSLATED: u8 = 2;
    let (mut texts, mut letters, mut names) = (Vec::new(), Vec::new(), Vec::new());
    for (number, language) in (0..).zip(
        [language(AMERICAN)?]
            .into_iter()
            .chain(others.iter().copied()),
    ) {
        let file = language.file("dialogue", "txt");
        ensure!(
            folder.0.join(&file).is_file(),
            "{file} not found. You need to extract it with --extract-dialogue using the ROM of that language."
        );
        let packed = pack_texts(&folder.text(&file)?, language);
        let packed = packed.map_err(|error| format!("{file}, {error}"))?;
        texts.push(pack(&[pack(&words(language)?), pack(&packed)]));
        letters.push(pack(&font::build(folder, language)?));
        let mut flags = if language.writes == Writes::New {
            NEW
        } else {
            0
        };
        if number != 0 {
            flags |= TRANSLATED;
        }
        names.push(pack(&[language.name.into(), vec![number, number, flags]]));
    }
    assets.add_packed("kDialogue", &texts)?;
    assets.add_packed("kDialogueFont", &letters)?;
    assets.add_packed("kDialogueMap", &names)
}

fn letter(language: &Language, text: &str) -> Option<u8> {
    Some(
        language
            .letters
            .iter()
            .rposition(|letter| *letter == text)? as u8,
    )
}

/// The letters of each word in the dictionary.
fn words(language: &Language) -> Result<Vec<Vec<u8>>> {
    let number = |own: char| {
        let found = letter(language, own.encode_utf8(&mut [0; 4]));
        found.ok_or_else(|| format!("there is no letter {own}"))
    };
    language
        .words
        .iter()
        .map(|word| word.chars().map(number).collect())
        .collect()
}

fn pack_texts(text: &str, language: &Language) -> Result<Vec<Vec<u8>>> {
    let pack_row = |(number, row): (usize, &str)| {
        let text = row
            .split_once(": ")
            .ok_or("there is no number before the text");
        let packed = text
            .map_err(Into::into)
            .and_then(|(_, text)| pack_text(text, language));
        packed.map_err(|error| format!("line {number}: {error}"))
    };
    (1..).zip(text.lines()).map(pack_row).collect()
}

fn pack_text(text: &str, language: &Language) -> Result<Vec<u8>> {
    let mut all = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        // The first word that fits is taken, even if another is longer.
        if let Some(word) = language.words.iter().find(|word| rest.starts_with(**word)) {
            let number = language
                .words
                .iter()
                .rposition(|other| other == word)
                .unwrap_or_default();
            all.push(WORDS + number as u8);
            rest = &rest[word.len()..];
            continue;
        }
        let length = if first == '[' {
            rest.find(']')
                .ok_or_else(|| format!("there is no ] after {rest}"))?
                + 1
        } else {
            first.len_utf8()
        };
        let (own, others) = rest.split_at(length);
        match letter(language, own) {
            Some(number) => all.push(number),
            None if first == '[' => all.extend(command(&own[1..length - 1], language)?),
            None => return Err(format!("there is no letter {own}")),
        }
        rest = others;
    }
    Ok(all)
}

/// A command, with a number after its name or without.
fn command(text: &str, language: &Language) -> Result<Vec<u8>> {
    let (name, number) = match text.split_once(' ') {
        Some((name, number)) => {
            let number = number.trim().parse::<u8>();
            (
                name,
                Some(number.map_err(|_| format!("[{text}] has no number that fits"))?),
            )
        }
        None => (text, None),
    };
    let codes = match language.writes {
        Writes::Original => {
            let names = language.codes.names;
            let found = names
                .iter()
                .position(|own| *own == (name, number.is_some()));
            found.map(|place| {
                let code = language.codes.commands + place as u8;
                [code].into_iter().chain(number).collect()
            })
        }
        Writes::New => new_command(name, number),
    };
    codes.ok_or_else(|| format!("[{text}] is not a command"))
}

fn new_command(name: &str, number: Option<u8>) -> Option<Vec<u8>> {
    /// Comes before what is not needed so often.
    const MORE: u8 = 0x87;
    const PARTS: u8 = 16;
    let after = |first: u8| Some(vec![MORE, first + number.filter(|number| *number < PARTS)?]);
    match (name, number) {
        ("Scroll", None) => Some(vec![0x80]),
        ("Waitkey", None) => Some(vec![0x81]),
        ("1", None) => Some(vec![0x82]),
        ("2", None) => Some(vec![0x83]),
        ("3", None) => Some(vec![0x84]),
        ("Name", None) => Some(vec![0x85]),
        ("Wait", _) => after(0x00),
        ("Color", _) => after(0x10),
        ("Number", _) => after(0x20),
        ("Speed", _) => after(0x30),
        ("Sound", Some(45)) => Some(vec![MORE, 0x40]),
        ("Choose", None) => Some(vec![MORE, 0x80]),
        ("Choose2", None) => Some(vec![MORE, 0x81]),
        ("Choose3", None) => Some(vec![MORE, 0x82]),
        ("Selchg", None) => Some(vec![MORE, 0x83]),
        ("Item", None) => Some(vec![MORE, 0x84]),
        ("NextPic", None) => Some(vec![MORE, 0x85]),
        ("Window", Some(2)) => Some(vec![MORE, 0x86]),
        ("Position", Some(0)) => Some(vec![MORE, 0x87]),
        ("Position", Some(1)) => Some(vec![MORE, 0x88]),
        // The game does these anyway. The Portuguese translation has the sound.
        ("Sound", Some(64)) | ("Window" | "ScrollSpd", Some(0)) => Some(Vec::new()),
        _ => None,
    }
}
