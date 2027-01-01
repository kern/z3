//! What a player can choose, from `settings.toml`.

use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;
use std::{fs, io};

use serde::{Deserialize, Deserializer, de};
use toml::{Table, Value};
use z3_core::config as features;

pub const DEFAULTS: &str = include_str!("settings.toml");
pub const FILE: &str = "settings.toml";

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub picture: Picture,
    pub sound: Sound,
    pub original: Original,
    pub keys: BTreeMap<Command, Names>,
    pub controller: BTreeMap<Command, Names>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Picture {
    #[serde(deserialize_with = "size")]
    pub size: (usize, usize),
    pub scale: u8,
    pub fullscreen: bool,
    pub smooth: bool,
    pub keep_shape: bool,
    pub shader: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sound {
    pub on: bool,
    pub volume: u8,
    pub buffer: u16,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(clippy::struct_excessive_bools)]
pub struct Original {
    pub go_on: bool,
    pub language: String,
    pub dim_flashes: bool,
    pub replacement_songs: String,
    pub replacement_songs_by_place: bool,
    pub replacement_songs_volume: u8,
    item_switch_lr: bool,
    item_switch_lr_limit: bool,
    turn_while_dashing: bool,
    mirror_to_darkworld: bool,
    collect_items_with_sword: bool,
    break_pots_with_sword: bool,
    disable_low_health_beep: bool,
    skip_intro_on_keypress: bool,
    show_max_items_in_yellow: bool,
    more_active_bombs: bool,
    carry_more_rupees: bool,
    misc_bug_fixes: bool,
    game_changing_bug_fixes: bool,
    cancel_bird_travel: bool,
}

impl Original {
    /// The improvements that are on, as the game asks for them.
    pub fn features(&self) -> u32 {
        let all = [
            (self.dim_flashes, features::FEATURE_DIM_FLASHES),
            (self.item_switch_lr, features::FEATURE_SWITCH_LR),
            (self.item_switch_lr_limit, features::FEATURE_SWITCH_LR_LIMIT),
            (
                self.turn_while_dashing,
                features::FEATURE_TURN_WHILE_DASHING,
            ),
            (
                self.mirror_to_darkworld,
                features::FEATURE_MIRROR_TO_DARKWORLD,
            ),
            (
                self.collect_items_with_sword,
                features::FEATURE_COLLECT_ITEMS_WITH_SWORD,
            ),
            (
                self.break_pots_with_sword,
                features::FEATURE_BREAK_POTS_WITH_SWORD,
            ),
            (
                self.disable_low_health_beep,
                features::FEATURE_DISABLE_LOW_HEALTH_BEEP,
            ),
            (
                self.skip_intro_on_keypress,
                features::FEATURE_SKIP_INTRO_ON_KEYPRESS,
            ),
            (
                self.show_max_items_in_yellow,
                features::FEATURE_SHOW_MAX_ITEMS_IN_YELLOW,
            ),
            (self.more_active_bombs, features::FEATURE_MORE_ACTIVE_BOMBS),
            (self.carry_more_rupees, features::FEATURE_CARRY_MORE_RUPEES),
            (self.misc_bug_fixes, features::FEATURE_MISC_BUG_FIXES),
            (
                self.game_changing_bug_fixes,
                features::FEATURE_GAME_CHANGING_BUG_FIXES,
            ),
            (
                self.cancel_bird_travel,
                features::FEATURE_CANCEL_BIRD_TRAVEL,
            ),
        ];
        all.iter()
            .filter(|(on, _)| *on)
            .fold(0, |sum, (_, feature)| sum | feature)
    }
}

/// What a key or a button can do.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
pub enum Command {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    X,
    Y,
    L,
    R,
    Start,
    Select,
    Back,
    Fullscreen,
    Pause,
    Reset,
    Turbo,
    Bigger,
    Smaller,
    Louder,
    Quieter,
    /// The place in the list is the number of the snapshot.
    Load,
    Save,
}

/// One name or a list of them.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Names {
    One(String),
    Many(Vec<String>),
}

impl Names {
    pub fn all(&self) -> &[String] {
        match self {
            Self::One(name) => std::slice::from_ref(name),
            Self::Many(names) => names,
        }
    }
}

fn size<'de, D: Deserializer<'de>>(source: D) -> Result<(usize, usize), D::Error> {
    let text = String::deserialize(source)?;
    let sides = text.split_once('x');
    let sides = sides.and_then(|(width, height)| {
        let sides = (width.parse().ok()?, height.parse().ok()?);
        let fits = (256..=4096).contains(&sides.0) && (224..=4096).contains(&sides.1);
        (fits && sides.0 % 2 == 0 && sides.1 % 2 == 0).then_some(sides)
    });
    sides.ok_or_else(|| {
        de::Error::custom(format!(
            "\"{text}\" is no size: two even numbers, from \"256x224\" on"
        ))
    })
}

impl Settings {
    /// The defaults, with what is in `text` in their place.
    fn parse(text: &str) -> Result<Self, toml::de::Error> {
        let mut settings: Table = DEFAULTS.parse().expect("valid defaults");
        for (section, values) in text.parse::<Table>()? {
            match (settings.get_mut(&section), values) {
                (Some(Value::Table(defaults)), Value::Table(values)) => defaults.extend(values),
                (_, values) => {
                    settings.insert(section, values);
                }
            }
        }
        settings.try_into()
    }

    /// Reads the file that was asked for, or the one beside the saved games if
    /// there is one.
    pub fn read(asked: Option<&Path>, saves: &Path) -> Result<Self, Box<dyn Error>> {
        let path = asked.map_or_else(|| saves.join(FILE), Path::to_owned);
        let text = match fs::read_to_string(&path) {
            Err(error) if asked.is_none() && error.kind() == io::ErrorKind::NotFound => {
                String::new()
            }
            read => read.map_err(|error| format!("{}: {error}", path.display()))?,
        };
        Self::parse(&text).map_err(|error| format!("{}: {error}", path.display()).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_settings_replace_only_what_they_name() {
        let defaults = Settings::parse("").unwrap();
        assert_eq!(defaults.picture.size, (400, 224));
        assert_eq!(defaults.original.features(), 0);
        let own = "[picture]\nsize = \"320x240\"\n[original]\nmisc_bug_fixes = true\n\
                   [keys]\na = [\"J\", \"K\"]\n";
        let own = Settings::parse(own).unwrap();
        assert_eq!(own.picture.size, (320, 240));
        assert_eq!(own.picture.scale, defaults.picture.scale);
        assert_eq!(own.original.features(), features::FEATURE_MISC_BUG_FIXES);
        assert_eq!(own.keys[&Command::A].all(), ["J", "K"]);
        assert_eq!(own.keys.len(), defaults.keys.len());
    }

    #[test]
    fn mistakes_are_named() {
        for (text, part) in [
            ("[picture]\nsharpness = 2", "sharpness"),
            ("[music]\nloud = true", "music"),
            ("[keys]\njump = \"J\"", "jump"),
            ("[picture]\nsize = \"big\"", "is no size"),
        ] {
            let error = Settings::parse(text).unwrap_err().to_string();
            assert!(error.contains(part), "{error}");
        }
    }
}
