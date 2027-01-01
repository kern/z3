//! What each outdoor area sounds like, and which characters it has.

use crate::fields::store::stored;

const SCREENS: usize = 0x80;

/// The lists for the present part of the story, by the number of the area.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Outdoors {
    /// The song in the lower four bits, the constant sound in the upper four.
    /// Special areas and overlays follow the two worlds.
    pub music: [u8; 0xa0],
    /// Which pictures of characters are loaded.
    pub characters: [u8; SCREENS],
    pub character_colors: [u8; 0xc0],
}

impl Outdoors {
    /// The pictures of characters for an area. The original has none of its own
    /// for the special areas, and reads on into the colors.
    #[must_use]
    pub fn characters_in(&self, area: usize) -> u8 {
        match area.checked_sub(SCREENS) {
            Some(special) => self.character_colors[special],
            None => self.characters[area],
        }
    }
}

impl Default for Outdoors {
    fn default() -> Self {
        Self {
            music: [0; 0xa0],
            characters: [0; SCREENS],
            character_colors: [0; 0xc0],
        }
    }
}

stored! { Outdoors, "outdoors";
    OVERWORLD_MUSIC: music, [u8; 0xa0];
    OVERWORLD_SPRITE_GFX: characters, [u8; SCREENS];
    OVERWORLD_SPRITE_PALETTES: character_colors, [u8; 0xc0];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn special_areas_read_on_into_the_colors() {
        let mut outdoors = Outdoors::default();
        outdoors.characters[0x7f] = 1;
        outdoors.character_colors[2] = 7;
        assert_eq!(outdoors.characters_in(0x7f), 1);
        assert_eq!(outdoors.characters_in(0x82), 7);
    }
}
