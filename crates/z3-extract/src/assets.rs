//! The file that the game reads: everything that was taken out of the original,
//! each part under its name in C.

use std::fmt::Write;

use sha2::{Digest, Sha256};

use crate::rom::Rom;
use crate::{Result, ensure};

/// What the numbers of a part are, as C calls them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Bytes,
    Signed,
    Words,
    SignedWords,
    /// Several of different lengths.
    Packed,
}

impl Kind {
    const fn name(self) -> &'static str {
        match self {
            Self::Bytes => "uint8",
            Self::Signed => "int8",
            Self::Words => "uint16",
            Self::SignedWords => "int16",
            Self::Packed => "packed",
        }
    }
}

/// Parts that are in the file as they are in the ROM.
type Part = (&'static str, Kind, u32, usize);

pub const ROOMS: [Part; 5] = [
    ("kDungAttrsForTile_Offs", Kind::Words, 0x8e_9000, 21),
    ("kDungAttrsForTile", Kind::Bytes, 0x8e_902a, 1024),
    ("kMovableBlockDataInit", Kind::Words, 0x84_f1de, 198),
    ("kTorchDataInit", Kind::Words, 0x84_f36a, 144),
    ("kTorchDataJunk", Kind::Words, 0x84_f48a, 48),
];

pub const PICTURES: [Part; 28] = [
    ("kOverworldMapGfx", Kind::Bytes, 0x18_c000, 0x4000),
    ("kLightOverworldTilemap", Kind::Bytes, 0x0a_c727, 4096),
    ("kDarkOverworldTilemap", Kind::Bytes, 0x0a_d727, 1024),
    ("kPredefinedTileData", Kind::Words, 0x00_9b52, 6438),
    ("kMap16ToMap8", Kind::Words, 0x8f_8000, 3752 * 4),
    ("kGeneratedWishPondItem", Kind::Bytes, 0x88_8450, 256),
    ("kGeneratedBombosArr", Kind::Bytes, 0x88_90fc, 256),
    ("kGeneratedEndSequence15", Kind::Bytes, 0x8e_ad25, 256),
    ("kEnding_Credits_Text", Kind::Bytes, 0x8e_b178, 1989),
    ("kEnding_Credits_Offs", Kind::Words, 0x8e_b93d, 394),
    ("kEnding_MapData", Kind::Words, 0x8e_b038, 160),
    ("kEnding0_Offs", Kind::Words, 0x8e_c2e1, 17),
    ("kEnding0_Data", Kind::Bytes, 0x8e_bf4c, 917),
    ("kPalette_DungBgMain", Kind::Words, 0x9b_d734, 1800),
    ("kPalette_MainSpr", Kind::Words, 0x9b_d218, 120),
    ("kPalette_ArmorAndGloves", Kind::Words, 0x9b_d308, 75),
    ("kPalette_Sword", Kind::Words, 0x9b_d630, 12),
    ("kPalette_Shield", Kind::Words, 0x9b_d648, 12),
    ("kPalette_SpriteAux3", Kind::Words, 0x9b_d39e, 84),
    ("kPalette_MiscSprite_Indoors", Kind::Words, 0x9b_d446, 77),
    ("kPalette_SpriteAux1", Kind::Words, 0x9b_d4e0, 168),
    ("kPalette_OverworldBgMain", Kind::Words, 0x9b_e6c8, 210),
    ("kPalette_OverworldBgAux12", Kind::Words, 0x9b_e86c, 420),
    ("kPalette_OverworldBgAux3", Kind::Words, 0x9b_e604, 98),
    ("kPalette_PalaceMapBg", Kind::Words, 0x9b_e544, 96),
    ("kPalette_PalaceMapSpr", Kind::Words, 0x9b_d70a, 21),
    ("kHudPalData", Kind::Words, 0x9b_d660, 64),
    ("kOverworldMapPaletteData", Kind::Words, 0x8a_db27, 256),
];

pub const GROUND: [Part; 2] = [
    ("kMap8DataToTileAttr", Kind::Bytes, 0x8e_9459, 512),
    ("kSomeTileAttr", Kind::Bytes, 0x9b_f110, 3824),
];

#[derive(Debug, Default)]
pub struct Assets(Vec<(String, Kind, Vec<u8>)>);

impl Assets {
    fn put(&mut self, name: &str, kind: Kind, bytes: Vec<u8>) -> Result {
        ensure!(
            self.0.iter().all(|part| part.0 != name),
            "{name} is there twice"
        );
        self.0.push((name.to_string(), kind, bytes));
        Ok(())
    }

    /// Adds numbers, which have to fit their kind.
    pub fn add(
        &mut self,
        name: &str,
        kind: Kind,
        numbers: impl IntoIterator<Item = i64>,
    ) -> Result {
        let mut bytes = Vec::new();
        for number in numbers {
            let fits = match kind {
                Kind::Bytes => u8::try_from(number).map(|byte| bytes.push(byte)).is_ok(),
                Kind::Signed => i8::try_from(number)
                    .map(|byte| bytes.push(byte.cast_unsigned()))
                    .is_ok(),
                Kind::Words => u16::try_from(number)
                    .map(|word| bytes.extend(word.to_le_bytes()))
                    .is_ok(),
                Kind::SignedWords => i16::try_from(number)
                    .map(|word| bytes.extend(word.to_le_bytes()))
                    .is_ok(),
                Kind::Packed => false,
            };
            ensure!(fits, "{name}: {number} is too large or too small");
        }
        self.put(name, kind, bytes)
    }

    pub fn add_bytes(&mut self, name: &str, bytes: Vec<u8>) -> Result {
        self.put(name, Kind::Bytes, bytes)
    }

    pub fn add_packed(&mut self, name: &str, parts: &[Vec<u8>]) -> Result {
        self.put(name, Kind::Packed, pack(parts))
    }

    pub fn add_parts(&mut self, rom: &Rom, parts: &[Part]) -> Result {
        for &(name, kind, address, count) in parts {
            match kind {
                Kind::Words => {
                    self.add(
                        name,
                        kind,
                        rom.words(address, count).into_iter().map(i64::from),
                    )?;
                }
                _ => self.put(name, kind, rom.bytes(address, count))?,
            }
        }
        Ok(())
    }

    /// The maps of tiles behind the title, the menus and the ending.
    pub fn add_tile_maps(&mut self, rom: &Rom) -> Result {
        const PLACES: [u32; 6] = [0xc_dd6d, 0xc_e7bf, 0xc_e2a8, 0xc_e63c, 0xc_e456, 0xe_da9c];
        const END: u8 = 0x80;
        /// The same tile over and over.
        const SAME: u8 = 0x40;
        const LENGTH: u32 = 0x3fff;
        for (number, place) in PLACES.into_iter().enumerate() {
            let mut at = place;
            while rom.byte(at) & END == 0 {
                let (high, low) = (rom.byte(at + 2), rom.byte(at + 3));
                let length = (u32::from(u16::from_be_bytes([high, low])) & LENGTH) + 1;
                at += 4 + if high & SAME != 0 { 2 } else { length };
            }
            let bytes = rom.bytes(place, (at - place + 1) as usize);
            self.add_bytes(&format!("kBgTilemap_{number}"), bytes)?;
        }
        Ok(())
    }

    fn names(&self) -> Vec<u8> {
        let names = self
            .0
            .iter()
            .flat_map(|part| [part.0.as_bytes(), b"\0"].concat());
        names.collect()
    }

    /// Says what the file is, and which parts are in it.
    fn signature(&self) -> Vec<u8> {
        const MARK: &[u8] = b"Zelda3_v0     \n\0";
        [MARK, Sha256::digest(self.names()).as_slice()].concat()
    }

    pub fn file(&self) -> Vec<u8> {
        const UNUSED: usize = 32;
        /// Each part starts at a multiple of this.
        const ALIGNMENT: usize = 4;
        let names = self.names();
        let length = |length: usize| (length as u32).to_le_bytes();
        let mut file = self.signature();
        file.resize(file.len() + UNUSED, 0);
        file.extend(length(self.0.len()));
        file.extend(length(names.len()));
        file.extend(self.0.iter().flat_map(|part| length(part.2.len())));
        file.extend(names);
        for (_, _, bytes) in &self.0 {
            file.resize(file.len().next_multiple_of(ALIGNMENT), 0);
            file.extend(bytes);
        }
        file
    }

    /// What C has to know of the file.
    pub fn header(&self) -> String {
        let mut text = format!(
            "#pragma once\n#include \"types.h\"\n\nenum {{\n  kNumberOfAssets = {}\n}};\nextern const uint8 *g_asset_ptrs[kNumberOfAssets];\nextern uint32 g_asset_sizes[kNumberOfAssets];\nextern MemBlk FindInAssetArray(int asset, int idx);\n\n",
            self.0.len()
        );
        for (number, (name, kind, _)) in self.0.iter().enumerate() {
            let row = match kind {
                Kind::Packed => {
                    writeln!(text, "#define {name}(idx) FindInAssetArray({number}, idx)")
                }
                _ => writeln!(
                    text,
                    "#define {name} (({}*)g_asset_ptrs[{number}])\n#define {name}_SIZE (g_asset_sizes[{number}])",
                    kind.name()
                ),
            };
            row.expect("a text takes everything");
        }
        let signature: Vec<_> = self.signature().iter().map(ToString::to_string).collect();
        writeln!(text, "#define kAssets_Sig {}", signature.join(", ")).expect("a text takes all");
        text
    }
}

/// Puts parts of different lengths together: first where each but the first
/// starts, and last how many there are.
pub fn pack(parts: &[Vec<u8>]) -> Vec<u8> {
    /// With more parts or bytes than words can count, places have four bytes,
    /// and this is added to the number of parts.
    const LARGE: usize = 8192;
    let Some((_, first)) = parts.split_last() else {
        return Vec::new();
    };
    let places = first.iter().scan(0, |place, part| {
        *place += part.len();
        Some(*place)
    });
    let places: Vec<_> = places.collect();
    let is_small = places
        .last()
        .is_none_or(|last| *last <= usize::from(u16::MAX))
        && parts.len() <= LARGE;
    let mut all = Vec::new();
    for place in places {
        if is_small {
            all.extend((place as u16).to_le_bytes());
        } else {
            all.extend((place as u32).to_le_bytes());
        }
    }
    all.extend(parts.iter().flatten());
    let count = first.len() + if is_small { 0 } else { LARGE };
    all.extend((count as u16).to_le_bytes());
    all
}
