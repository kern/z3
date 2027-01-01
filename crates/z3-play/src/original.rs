//! The original adventure as one of the program's quests.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use z3_engine::content::asset_file::AssetFile;
use z3_engine::drawing::load_gfx::GLOVES_COLOR;
use z3_engine::drawing::screen::Margins;
use z3_engine::features::{FEATURE_EXTEND_SCREEN_64, FEATURE_WIDESCREEN_VISUAL_FIXES};
use z3_engine::hero::hero_file::parse_link_graphics;
use z3_game::scenes::OriginalScenes;
use z3_game::{ORIGINAL, soundtrack};
use z3_kit::files::{Wish, find_assets};
use z3_player::sound::{Notes, Recording, Replacements, Samples};
use z3_quests::shelf::{Entry, Keeps, Session, Taste, run};
use z3_synth::Synth;

use crate::settings;

/// The file extracted from the player's own copy of the game.
static CONTENT: OnceLock<Vec<u8>> = OnceLock::new();

/// Where the C version keeps the saved games.
const OLDER_SAVES: &str = "saves/sram.dat";

pub const ENTRY: Entry = Entry {
    name: "original",
    title: "A Link to the Past",
    about: "The original adventure",
    quest: ORIGINAL,
    content: || CONTENT.get().cloned().unwrap_or_default(),
    autopilot: |_, _| 0,
    is_won: |_| false,
    keeps: Keeps::WholeFile,
    run: run::<OriginalScenes>,
};

/// What the player chose for it.
#[derive(Clone, Debug)]
pub struct Original {
    settings: settings::Original,
    taste: Taste,
}

impl Original {
    /// Looks for the extracted file. None without it, as there is no adventure
    /// then.
    pub fn find(
        wish: &Wish,
        saves: &Path,
        settings: &settings::Original,
    ) -> Result<Option<Self>, Box<dyn Error>> {
        let found = wish.assets.clone().or_else(|| find_assets(saves));
        let Some(mut content) = found.and_then(|path| fs::read(path).ok()) else {
            return Ok(None);
        };
        let language = Some(settings.language.clone());
        let mut taste = Taste {
            language: language.filter(|language| !language.is_empty()),
            gloves: None,
        };
        if settings.dim_flashes {
            dim_flashes(&mut content)?;
        }
        if let Some(path) = &wish.hero {
            let hero = fs::read(path)?;
            // A hero from a picture is only for the other quests.
            if hero.starts_with(b"ZSPR") {
                taste.gloves = Some(dress(&mut content, &hero)?);
            }
        }
        let _ = CONTENT.set(content);
        Ok(Some(Self {
            settings: settings.clone(),
            taste,
        }))
    }

    /// The adventure's songs are notes, which it brings with it.
    pub fn session(&self, margins: Margins) -> Session {
        let mut session = Session::new(ENTRY, margins);
        session.taste = self.taste.clone();
        let player = &mut session.player;
        player.features = self.settings.features();
        if margins != Margins::default() {
            player.features |= FEATURE_EXTEND_SCREEN_64 | FEATURE_WIDESCREEN_VISUAL_FIXES;
        }
        player.mixer.notes = Some(Notes::new(Synth::new()));
        if !self.settings.replacement_songs.is_empty() {
            let files = self.settings.replacement_songs.clone();
            let choose = if self.settings.replacement_songs_by_place {
                soundtrack::by_place
            } else {
                soundtrack::one_each
            };
            let loudness = f32::from(self.settings.replacement_songs_volume) / 100.0;
            let load = move |number| {
                let path = PathBuf::from(format!("{files}{number}.pcm"));
                recording(&fs::read(path).ok()?, soundtrack::repeats(number))
            };
            player.mixer.replacements = Some(Replacements::new(choose, load, loudness));
        }
        session
    }
}

/// A file of an orchestral soundtrack: a mark, where it starts over, and the
/// left and right samples in turn.
fn recording(file: &[u8], repeats: bool) -> Option<Recording> {
    let (start, samples) = file.strip_prefix(b"MSU1")?.split_first_chunk()?;
    let samples = samples.as_chunks().0;
    let samples: Vec<_> = samples.iter().map(|&one| i16::from_le_bytes(one)).collect();
    Some(Recording {
        samples: Samples::Whole(samples),
        channels: 2,
        rate: 44_100,
        repeats_from: repeats.then_some(u32::from_le_bytes(*start) as usize),
    })
}

/// A part of the extracted file, to change.
fn part(content: &mut [u8], number: usize) -> Result<&mut [u8], Box<dyn Error>> {
    let range = AssetFile::parse(content)?.source_range(number);
    Ok(&mut content[range.ok_or("the extracted file lacks a part")?])
}

/// Darker colors for lightning.
fn dim_flashes(content: &mut [u8]) -> Result<(), Box<dyn Error>> {
    const DUNGEON_COLORS: usize = 79;
    const COLORS: [(usize, u16); 3] = [(0x484, 0x70), (0x485, 0x95), (0x486, 0x57)];
    let all = part(content, DUNGEON_COLORS)?.as_chunks_mut().0;
    for (place, color) in COLORS {
        *all.get_mut(place)
            .ok_or("the dungeon's colors are cut off")? = color.to_le_bytes();
    }
    Ok(())
}

/// Puts a hero from a ZSPR file in the original's place. Returns the colors of
/// its gloves.
fn dress(content: &mut [u8], hero: &[u8]) -> Result<[u16; 2], Box<dyn Error>> {
    const PICTURES: usize = 57;
    const COLORS: usize = 81;
    let mut pictures = part(content, PICTURES)?.to_vec();
    let mut colors = part(content, COLORS)?.to_vec();
    let mut gloves = GLOVES_COLOR.map(u16::to_le_bytes);
    parse_link_graphics(hero, &mut pictures, &mut colors, gloves.as_flattened_mut())
        .map_err(|error| format!("this hero cannot be used: {error:?}"))?;
    part(content, PICTURES)?.copy_from_slice(&pictures);
    part(content, COLORS)?.copy_from_slice(&colors);
    Ok(gloves.map(u16::from_le_bytes))
}

/// What the C version saved, if this is the folder it ran in.
pub fn older_saves() -> Option<Vec<u8>> {
    fs::read(OLDER_SAVES).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replacement_has_its_place_to_start_over() {
        let mut file = b"MSU1\x01\0\0\0".to_vec();
        file.extend([1i16, -1, 2, -2].iter().flat_map(|one| one.to_le_bytes()));
        let song = recording(&file, true).unwrap();
        assert_eq!(song.samples, Samples::Whole(vec![1, -1, 2, -2]));
        assert_eq!(song.repeats_from, Some(1));
        assert_eq!(recording(&file, false).unwrap().repeats_from, None);
        assert!(recording(b"RIFF", true).is_none());
    }
}
