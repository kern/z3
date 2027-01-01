//! What the player chose.

use crate::fields::store::stored;

/// What holds for the whole game, wherever the hero is.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Settings {
    /// One bit for each thing that differs from the original.
    pub features: u32,
    pub bugs_fixed: u8,
    pub song_is_playing: u8,
}

stored! { Settings, "settings";
    ENHANCED_FEATURES: features, u32;
    BUGS_FIXED: bugs_fixed, u8;
    MUSIC_PLAYING: song_is_playing, u8;
}
